//! DWG のヘッダー・クラス・オブジェクト位置表・R2004 コンテナー各段で予算停止したときの `at` バイト範囲を確かめる適合入力の生成器（#943）。
#![cfg_attr(test, allow(dead_code))]

use core::ops::Range;

#[derive(Default)]
struct BitWriter {
    bits: Vec<bool>,
}

impl BitWriter {
    fn bits(&mut self, value: u64, n: u32) {
        for i in (0..n).rev() {
            self.bits.push((value >> i) & 1 == 1);
        }
    }
    fn bit(&mut self, value: bool) {
        self.bits.push(value);
    }
    fn bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.bits(u64::from(b), 8);
        }
    }
    fn rl(&mut self, value: u32) {
        self.bytes(&value.to_le_bytes());
    }
    fn bs(&mut self, value: u16) {
        match value {
            0 => self.bits(2, 2),
            256 => self.bits(3, 2),
            1..=255 => {
                self.bits(1, 2);
                self.bits(u64::from(value), 8);
            }
            _ => {
                self.bits(0, 2);
                self.bytes(&value.to_le_bytes());
            }
        }
    }
    fn bl_zero(&mut self) {
        self.bits(2, 2);
    }
    fn handle(&mut self, code: u8, value: u64) {
        let bytes: Vec<u8> = value
            .to_be_bytes()
            .into_iter()
            .skip_while(|b| *b == 0)
            .collect();
        self.bits(u64::from(code), 4);
        self.bits(bytes.len() as u64, 4);
        self.bytes(&bytes);
    }
    fn patch_rl(&mut self, at: usize, value: u32) {
        let mut patch = BitWriter::default();
        patch.rl(value);
        self.bits.splice(at..at + 32, patch.bits);
    }
    fn finish(&self) -> Vec<u8> {
        self.bits
            .chunks(8)
            .map(|chunk| {
                chunk
                    .iter()
                    .enumerate()
                    .fold(0u8, |byte, (i, bit)| byte | (u8::from(*bit) << (7 - i)))
            })
            .collect()
    }
}

fn crc16(seed: u16, bytes: &[u8]) -> u16 {
    bytes.iter().fold(seed, |mut crc, &byte| {
        crc ^= u16::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xA001
            } else {
                crc >> 1
            };
        }
        crc
    })
}

fn modular_char(value: i64, signed: bool) -> Vec<u8> {
    let mut rest = value.unsigned_abs();
    let mut out = Vec::new();
    loop {
        let group = (rest & 0x7F) as u8;
        rest >>= 7;
        let last = rest == 0 && !(signed && group & 0x40 != 0);
        if last {
            out.push(if value < 0 { group | 0x40 } else { group });
            return out;
        }
        out.push(group | 0x80);
    }
}

fn minimal_object(type_code: u16, handle: u64) -> Vec<u8> {
    let mut w = BitWriter::default();
    w.bs(type_code);
    let rl_at = w.bits.len();
    w.rl(0);
    w.handle(0, handle);
    w.bs(0);
    w.bl_zero();
    let handles_at = w.bits.len();
    w.patch_rl(rl_at, handles_at as u32);
    w.handle(4, 0);
    let data = w.finish();
    let mut out = (data.len() as u16).to_le_bytes().to_vec();
    out.extend(&data);
    let crc = crc16(0xC0C1, &out);
    out.extend(crc.to_le_bytes());
    out
}

fn r2000_fixture() -> Vec<u8> {
    const SENTINEL: [u8; 16] = [
        0x95, 0xA0, 0x4E, 0x28, 0x99, 0x82, 0x1A, 0xE5, 0x5E, 0x41, 0xE0, 0x5F, 0x9D, 0x3A, 0x4D,
        0x00,
    ];
    let header_size = 0x19 + 3 * 9 + 2 + 16;
    let objs = [
        (0x02u64, minimal_object(0x32, 0x02)),
        (0x10u64, minimal_object(0x32, 0x10)),
    ];
    let mut body: Vec<u8> = Vec::new();
    let mut map_body = Vec::new();
    let (mut last_handle, mut last_location) = (0u64, 0i64);
    for (handle, bytes) in &objs {
        let location = (header_size + body.len()) as i64;
        map_body.extend(modular_char((*handle - last_handle) as i64, false));
        map_body.extend(modular_char(location - last_location, true));
        (last_handle, last_location) = (*handle, location);
        body.extend(bytes);
    }

    let mut sections: Vec<u8> = Vec::new();
    let mut section1 = ((map_body.len() + 2) as u16).to_be_bytes().to_vec();
    section1.extend(&map_body);
    let crc1 = crc16(0xC0C1, &section1);
    section1.extend(crc1.to_be_bytes());
    sections.extend(&section1);
    let mut end_section = 2u16.to_be_bytes().to_vec();
    let crc_end = crc16(0xC0C1, &end_section);
    end_section.extend(crc_end.to_be_bytes());
    sections.extend(&end_section);

    let map_at = header_size + body.len();

    let mut cw = BitWriter::default();
    for (number, name) in [
        (500u16, &b"ZUMEN_TEST_A"[..]),
        (501u16, &b"ZUMEN_TEST_B"[..]),
    ] {
        cw.bs(number);
        cw.bs(0);
        for text in [&b"ZumenApp"[..], b"AcDbTest", name] {
            cw.bs(text.len() as u16 + 1);
            cw.bytes(text);
            cw.bytes(&[0]);
        }
        cw.bit(false);
        cw.bs(0x1F3);
    }
    let class_data = cw.finish();
    let mut class_section = vec![
        0x8D, 0xA1, 0xC4, 0xB8, 0xC4, 0xA9, 0xF8, 0xC5, 0xC0, 0xDC, 0xF4, 0x5F, 0xE7, 0xCF, 0xB6,
        0x8A,
    ];
    let mut sized = (class_data.len() as u32).to_le_bytes().to_vec();
    sized.extend(&class_data);
    class_section.extend(&sized);
    class_section.extend(crc16(0xC0C1, &sized).to_le_bytes());
    class_section.extend([
        0x72, 0x5E, 0x3B, 0x47, 0x3B, 0x56, 0x07, 0x3A, 0x3F, 0x23, 0x0B, 0xA0, 0x18, 0x30, 0x49,
        0x75,
    ]);
    let classes_at = map_at + sections.len();

    let mut out = b"AC1015".to_vec();
    out.resize(0x13, 0);
    out.extend(30u16.to_le_bytes());
    out.extend(3u32.to_le_bytes());
    for (number, seeker, size) in [
        (0u8, 0u32, 0u32),
        (1, classes_at as u32, class_section.len() as u32),
        (2, map_at as u32, sections.len() as u32),
    ] {
        out.push(number);
        out.extend(seeker.to_le_bytes());
        out.extend(size.to_le_bytes());
    }
    let crc = crc16(0, &out) ^ 0xA598;
    out.extend(crc.to_le_bytes());
    out.extend(SENTINEL);
    out.extend(body);
    out.extend(sections);
    out.extend(class_section);
    out
}

#[cfg(not(test))]
fn probe(src: &[u8], limits: zumen_base::Limits) -> Result<(Range<u64>, u64), String> {
    use zumen_acad::Dwg;
    use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Value};
    use zumen_sdk::Codec;
    let mut budget = Budget::new(limits);
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let _ = Dwg::read(src, &mut Cx::new(&mut budget, &mut diag, &cancel));
    let first = diag.iter().next().ok_or("停止診断がない")?;
    let range = first
        .places()
        .first()
        .and_then(|p| p.bytes())
        .ok_or("停止診断に bytes 範囲がない")?;
    let Some(Value::UInt(requested)) = first.param("requested") else {
        return Err("停止診断に requested がない".into());
    };
    Ok((range.start..range.end, *requested))
}

#[cfg(not(test))]
fn main() -> Result<(), String> {
    use zumen_base::{Kind, Limit, Limits};
    let r2000 = r2000_fixture();
    let r2000_hex = r2000.iter().map(|b| format!("{b:02x}")).collect::<String>();

    let (hdr, _) = probe(
        &r2000,
        Limits::default().with(Kind::Records, Limit::Finite(2)),
    )?;
    let (cls, _) = probe(
        &r2000,
        Limits::default().with(Kind::Records, Limit::Finite(3)),
    )?;
    let (map_w, _) = probe(&r2000, Limits::default().with(Kind::Work, Limit::Finite(0)))?;
    let (map_r, _) = probe(
        &r2000,
        Limits::default().with(Kind::Records, Limit::Finite(5)),
    )?;

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let r2004 = std::fs::read(root.join("samples/dwg/zumen-layout-r2004.dwg"))
        .map_err(|e| e.to_string())?;
    let (pm, pm_size) = probe(
        &r2004,
        Limits::default().with(Kind::DecodedBytes, Limit::Finite(0)),
    )?;
    let (_, pm_count) = probe(
        &r2004,
        Limits::default().with(Kind::Records, Limit::Finite(0)),
    )?;
    let (sm, sm_total) = probe(
        &r2004,
        Limits::default().with(Kind::DecodedBytes, Limit::Finite(pm_size)),
    )?;
    let (_, sm_rec_total) = probe(
        &r2004,
        Limits::default().with(Kind::Records, Limit::Finite(pm_count)),
    )?;
    let (data, _) = probe(
        &r2004,
        Limits::default().with(Kind::DecodedBytes, Limit::Finite(sm_total)),
    )?;
    let (r2004_cls, _) = probe(
        &r2004,
        Limits::default().with(Kind::Records, Limit::Finite(sm_rec_total)),
    )?;
    let (r2004_map, _) = probe(&r2004, Limits::default().with(Kind::Work, Limit::Finite(0)))?;

    let mut result = include_str!("dwg_budget_at_case.json").to_owned();
    for (key, value) in [
        ("$R2000_HEX", r2000_hex),
        ("$R2000_HDR_START", hdr.start.to_string()),
        ("$R2000_HDR_END", hdr.end.to_string()),
        ("$R2000_CLS_START", cls.start.to_string()),
        ("$R2000_CLS_END", cls.end.to_string()),
        ("$R2000_MAP_START", map_w.start.to_string()),
        ("$R2000_MAP_END", map_w.end.to_string()),
        ("$R2000_MAP_REC0_START", map_r.start.to_string()),
        ("$R2000_MAP_REC0_END", map_r.end.to_string()),
        ("$R2004_PM_SIZE", pm_size.to_string()),
        ("$R2004_PM_COUNT", pm_count.to_string()),
        ("$R2004_SM_TOTAL", sm_total.to_string()),
        ("$R2004_SM_REC_TOTAL", sm_rec_total.to_string()),
        ("$R2004_PM_START", pm.start.to_string()),
        ("$R2004_PM_END", pm.end.to_string()),
        ("$R2004_SM_START", sm.start.to_string()),
        ("$R2004_SM_END", sm.end.to_string()),
        ("$R2004_DATA_START", data.start.to_string()),
        ("$R2004_DATA_END", data.end.to_string()),
        ("$R2004_CLS_START", r2004_cls.start.to_string()),
        ("$R2004_CLS_END", r2004_cls.end.to_string()),
        ("$R2004_OBJMAP_START", r2004_map.start.to_string()),
        ("$R2004_OBJMAP_END", r2004_map.end.to_string()),
    ] {
        result = result.replace(key, &value);
    }

    let output = root.join("bindings/conformance/cases/dwg_budget_at.json");
    if std::env::args().nth(1).as_deref() == Some("--check") {
        if std::fs::read_to_string(output)
            .map_err(|e| e.to_string())?
            .replace("\r\n", "\n")
            != result.replace("\r\n", "\n")
        {
            return Err("DWG 予算停止位置の適合入力が古い".into());
        }
    } else {
        std::fs::write(output, result).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
fn main() {}
