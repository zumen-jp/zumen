//! #156: DWG「推定した扱い」の実機照合に基づく回帰テストと書き戻し往復検証。
//!
//! 通常の `cargo test` では最小の合成 DWG バイナリだけを用いて決定的に検証する。
//! 環境変数 `ZUMEN_DWG156_VERIFY_DIR` を設定した場合に限り、
//! `xtask/verify/dwg156/verify_inferred.py` がリポジトリ外へ生成した
//! AutoCAD 2027 の DWG/DXF 組との全項目照合と R2000〜R2018 書き戻し出力の生成を行う。
#![cfg(feature = "drawing")]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use zumen_acad::{AcadDb, Data, Dwg, DwgFile, Dxf, Object, Origin, Section, Value};
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, codes};
use zumen_drawing::{Boundary, Drawing2D, Edge, Shape};
use zumen_sdk::{Codec, Lift};

// ── 最小の合成 DWG ビルダー（R2000 / R2004 / R2010〜R2018） ──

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
    fn rs(&mut self, value: i16) {
        self.bytes(&value.to_le_bytes());
    }
    fn rl(&mut self, value: u32) {
        self.bytes(&value.to_le_bytes());
    }
    fn rd(&mut self, value: f64) {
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
    fn bl(&mut self, value: i32) {
        if value == 0 {
            self.bits(2, 2);
        } else if (0..=255).contains(&value) {
            self.bits(1, 2);
            self.bits(value as u64, 8);
        } else {
            self.bits(0, 2);
            self.bytes(&value.to_le_bytes());
        }
    }
    fn bd(&mut self, value: f64) {
        if value.to_bits() == 1.0_f64.to_bits() {
            self.bits(1, 2);
        } else if value.to_bits() == 0.0_f64.to_bits() {
            self.bits(2, 2);
        } else {
            self.bits(0, 2);
            self.rd(value);
        }
    }
    fn dd(&mut self, value: f64, default: f64) {
        if value.to_bits() == default.to_bits() {
            self.bits(0, 2);
        } else {
            self.bits(3, 2);
            self.rd(value);
        }
    }
    fn bot(&mut self, value: u16) {
        if value <= 0xFF {
            self.bits(0, 2);
            self.bytes(&[value as u8]);
        } else if (0x1F0..=0x2EF).contains(&value) {
            self.bits(1, 2);
            self.bytes(&[(value - 0x1F0) as u8]);
        } else {
            self.bits(2, 2);
            self.bytes(&value.to_le_bytes());
        }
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
    fn text_ascii(&mut self, text: &[u8]) {
        self.bs(text.len() as u16 + 1);
        self.bytes(text);
        self.bytes(&[0]);
    }
    fn tu_ascii(&mut self, text: &[u8]) {
        self.bs(text.len() as u16);
        for &b in text {
            self.bytes(&u16::from(b).to_le_bytes());
        }
    }
    fn rd2(&mut self, x: f64, y: f64) {
        self.rd(x);
        self.rd(y);
    }
    fn bd3(&mut self, p: [f64; 3]) {
        for v in p {
            self.bd(v);
        }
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

fn adler(seed: u32, data: &[u8]) -> u32 {
    let mut s1 = seed & 0xFFFF;
    let mut s2 = seed >> 16;
    for &b in data {
        s1 = (s1 + u32::from(b)) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    (s2 << 16) | s1
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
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

fn r2000_object(
    type_code: u16,
    handle: u64,
    body: impl Fn(&mut BitWriter),
    handles: impl Fn(&mut BitWriter),
) -> Vec<u8> {
    let mut w = BitWriter::default();
    w.bs(type_code);
    let rl_at = w.bits.len();
    w.rl(0);
    w.handle(0, handle);
    w.bs(0); // EED なし
    body(&mut w);
    let handles_at = w.bits.len();
    w.patch_rl(rl_at, handles_at as u32);
    handles(&mut w);
    let data = w.finish();
    let mut out = (data.len() as u16).to_le_bytes().to_vec();
    out.extend(&data);
    out.extend(crc16(0xC0C1, &out).to_le_bytes());
    out
}

fn r2000_entity_common(w: &mut BitWriter, entmode: u8) {
    w.bit(false); // 画像なし
    w.bits(u64::from(entmode), 2);
    w.bl(0); // リアクターなし
    w.bit(true); // リンクなし
    w.bs(256); // ByLayer
    w.bd(1.0); // 線種尺度
    w.bits(0, 2); // 線種 ByLayer
    w.bits(0, 2); // 印刷スタイル ByLayer
    w.bs(0); // 表示
    w.bytes(&[0x1D]); // ByLayer 線幅
}

fn r2000_classes_section(classes: &[(u16, &[u8], u16)]) -> Vec<u8> {
    let mut w = BitWriter::default();
    for &(number, dxf_name, item_class_id) in classes {
        w.bs(number);
        w.bs(0); // proxy flags
        w.text_ascii(b"App");
        w.text_ascii(b"Cpp");
        w.text_ascii(dxf_name);
        w.bit(false); // zombie
        w.bs(item_class_id);
    }
    let data = w.finish();
    let mut out = vec![
        0x8D, 0xA1, 0xC4, 0xB8, 0xC4, 0xA9, 0xF8, 0xC5, 0xC0, 0xDC, 0xF4, 0x5F, 0xE7, 0xCF, 0xB6,
        0x8A,
    ];
    let mut sized = (data.len() as u32).to_le_bytes().to_vec();
    sized.extend(&data);
    out.extend(&sized);
    out.extend(crc16(0xC0C1, &sized).to_le_bytes());
    out.extend([
        0x72, 0x5E, 0x3B, 0x47, 0x3B, 0x56, 0x07, 0x3A, 0x3F, 0x23, 0x0B, 0xA0, 0x18, 0x30, 0x49,
        0x75,
    ]);
    out
}

#[cfg(test)]
fn r2000_header_section(seed: u64) -> Vec<u8> {
    let space = "d9 r4 d10 h2 s1 h1 d18";
    let layout = format!(
        "d4 t4 l2 h1 b20 s7 s1 s19 d7 d1 d13 t1 l8 s1 S1 h5 d1 d9 r4 d10 h2 s1 h1 d18 {space} \
         t2 d9 b6 s3 d9 b1 s1 b4 s3 s11 b2 s4 b1 s1 h5 s2 h13 s2 t2 h3 l1 s1"
    );
    let mut w = BitWriter::default();
    for item in layout.split_whitespace() {
        let (kind, count) = item.split_at_checked(1).unwrap();
        let count: usize = count.parse().unwrap();
        for _ in 0..count {
            match kind {
                "b" => w.bit(false),
                "s" | "t" => w.bs(0),
                "l" => w.bl(0),
                "d" => w.bd(0.0),
                "r" => w.rd(0.0),
                "S" => w.handle(0, seed),
                _ => w.handle(5, 0),
            }
        }
    }
    w.bs(3);
    w.handle(5, 0);
    w.bs(0);
    w.bs(0);
    w.handle(5, 0);
    w.handle(5, 0);
    let data = w.finish();
    let mut out = vec![
        0xCF, 0x7B, 0x1F, 0x23, 0xFD, 0xDE, 0x38, 0xA9, 0x5F, 0x7C, 0x68, 0xB8, 0x4E, 0x6D, 0x33,
        0x5F,
    ];
    let mut sized = (data.len() as u32).to_le_bytes().to_vec();
    sized.extend(&data);
    out.extend(&sized);
    out.extend(crc16(0xC0C1, &sized).to_le_bytes());
    out.extend([
        0x30, 0x84, 0xE0, 0xDC, 0x02, 0x21, 0xC7, 0x56, 0xA0, 0x83, 0x97, 0x47, 0xB1, 0x92, 0xCC,
        0xA0,
    ]);
    out
}

#[cfg(test)]
fn build_r2000_dwg(classes: &[(u16, &[u8], u16)], objects: &[(u64, Vec<u8>)]) -> Vec<u8> {
    let mut out = vec![0u8; 0x100];
    out[..6].copy_from_slice(b"AC1015");
    out[0x13] = 30; // ANSI_1252
    // セクション記録 3 件（0: Header, 1: Classes, 2: Handles）
    out[0x15..0x19].copy_from_slice(&3u32.to_le_bytes());

    let header_at = out.len() as u32;
    let header_bytes = r2000_header_section(0x400);
    out.extend(&header_bytes);

    let classes_at = out.len() as u32;
    let classes_bytes = r2000_classes_section(classes);
    out.extend(&classes_bytes);

    let mut pairs = Vec::new();
    let mut prev_h = 0u64;
    let mut prev_loc = 0i64;
    for (h, obj) in objects {
        let loc = out.len() as i64;
        pairs.extend(modular_char((*h - prev_h) as i64, false));
        pairs.extend(modular_char(loc - prev_loc, true));
        prev_h = *h;
        prev_loc = loc;
        out.extend(obj);
    }
    let map_at = out.len() as u32;
    let mut map = ((pairs.len() + 2) as u16).to_be_bytes().to_vec();
    map.extend(&pairs);
    map.extend(crc16(0xC0C1, &map).to_be_bytes());
    let mut end = vec![0x00, 0x02];
    end.extend(crc16(0xC0C1, &end).to_be_bytes());
    map.extend(end);
    out.extend(&map);

    let locators = [
        (0u8, header_at, header_bytes.len() as u32),
        (1u8, classes_at, classes_bytes.len() as u32),
        (2u8, map_at, map.len() as u32),
    ];
    for (idx, (num, at, size)) in locators.into_iter().enumerate() {
        let pos = 0x19 + idx * 9;
        out[pos] = num;
        out[pos + 1..pos + 5].copy_from_slice(&at.to_le_bytes());
        out[pos + 5..pos + 9].copy_from_slice(&size.to_le_bytes());
    }
    let crc_at = 0x19 + 3 * 9;
    let crc = crc16(0, &out[..crc_at]) ^ 0xA598;
    out[crc_at..crc_at + 2].copy_from_slice(&crc.to_le_bytes());
    out[crc_at + 2..crc_at + 18].copy_from_slice(&[
        0x95, 0xA0, 0x4E, 0x28, 0x99, 0x82, 0x1A, 0xE5, 0x5E, 0x41, 0xE0, 0x5F, 0x9D, 0x3A, 0x4D,
        0x00,
    ]);
    out
}

fn literal_stream(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let len = data.len();
    assert!(len >= 4);
    if len <= 0x12 {
        out.push((len - 3) as u8);
    } else {
        out.push(0);
        let mut rest = len - 0x12;
        while rest > 0xFF {
            out.push(0);
            rest -= 0xFF;
        }
        out.push(rest as u8);
    }
    out.extend_from_slice(data);
    out.push(0x11);
    out
}

fn system_page(kind: u32, data: &[u8]) -> Vec<u8> {
    let stream = literal_stream(data);
    let mut header = Vec::new();
    for v in [kind, data.len() as u32, stream.len() as u32, 2u32, 0u32] {
        header.extend_from_slice(&v.to_le_bytes());
    }
    let mut out = header;
    out.extend(&stream);
    out
}

#[cfg(test)]
fn build_r2004_container(version: &[u8; 6], sections: &[(&[u8], Vec<u8>, u64)]) -> Vec<u8> {
    let mut src = vec![0; 0x100];
    src[..6].copy_from_slice(version);
    src[0x13] = 30;
    let mut page_map = Vec::new();
    let mut map = Vec::new();
    let count = sections.len() as i32;
    for value in [count, 2, 0x7400, 0, count] {
        map.extend_from_slice(&value.to_le_bytes());
    }
    for (i, (name, stream, size)) in sections.iter().enumerate() {
        let number = i as i32 + 1;
        let address = src.len() as u32;
        let mask = 0x4164_536B ^ address;
        let checksum = adler(0, stream);
        let mut fields = [
            0x4163_043B,
            number as u32,
            stream.len() as u32,
            0,
            0,
            0,
            0,
            checksum,
        ];
        let plain: Vec<u8> = fields.iter().flat_map(|v| v.to_le_bytes()).collect();
        fields[6] = adler(checksum, &plain);
        for value in fields {
            src.extend_from_slice(&(value ^ mask).to_le_bytes());
        }
        src.extend_from_slice(stream);
        page_map.extend_from_slice(&number.to_le_bytes());
        page_map.extend_from_slice(&(0x20 + stream.len() as i32).to_le_bytes());
        map.extend_from_slice(&size.to_le_bytes());
        for value in [1, 0x7400, 1, 2, number, 0] {
            map.extend_from_slice(&value.to_le_bytes());
        }
        let mut field = [0; 64];
        field[..name.len()].copy_from_slice(name);
        map.extend_from_slice(&field);
        map.extend_from_slice(&number.to_le_bytes());
        map.extend_from_slice(&(stream.len() as i32).to_le_bytes());
        map.extend_from_slice(&0u64.to_le_bytes());
    }
    let section_map_id = count + 1;
    let page = system_page(0x4163_003B, &map);
    page_map.extend_from_slice(&section_map_id.to_le_bytes());
    page_map.extend_from_slice(&(page.len() as i32).to_le_bytes());
    src.extend_from_slice(&page);
    let page_map_id = count + 2;
    page_map.extend_from_slice(&page_map_id.to_le_bytes());
    page_map.extend_from_slice(&0x400i32.to_le_bytes());
    let page_map_at = src.len() as u64 - 0x100;
    src.extend_from_slice(&system_page(0x4163_0E3B, &page_map));

    let mut header = vec![0; 0x6C];
    header[..12].copy_from_slice(b"AcFssFcAJMB\0");
    header[0x10..0x14].copy_from_slice(&0x6Cu32.to_le_bytes());
    header[0x50..0x54].copy_from_slice(&page_map_id.to_le_bytes());
    header[0x54..0x5C].copy_from_slice(&page_map_at.to_le_bytes());
    header[0x5C..0x60].copy_from_slice(&section_map_id.to_le_bytes());
    let crc = crc32(&header);
    header[0x68..].copy_from_slice(&crc.to_le_bytes());
    let mut seed: u32 = 1;
    for (i, byte) in header.iter().enumerate() {
        seed = seed.wrapping_mul(0x343FD).wrapping_add(0x0026_9EC3);
        src[0x80 + i] = byte ^ (seed >> 16) as u8;
    }
    src
}

fn r2010_classes_section(classes: &[(u16, &[u8], u16)]) -> Vec<u8> {
    let mut main = BitWriter::default();
    let mut strings = BitWriter::default();
    let max_num = classes.iter().map(|c| c.0).max().unwrap_or(499);
    main.bs(max_num);
    main.bytes(&[0, 0]);
    main.bit(true);
    for &(number, dxf_name, item_class_id) in classes {
        main.bs(number);
        main.bs(0);
        strings.tu_ascii(b"App");
        strings.tu_ascii(b"Cpp");
        strings.tu_ascii(dxf_name);
        main.bit(false);
        main.bs(item_class_id);
        main.bl(0); // instance count
        main.bl(0); // dwg version
        main.bl(0); // maintenance
        main.bl(0); // unknown1
        main.bl(0); // unknown2
    }
    let mut w = BitWriter::default();
    let total_bits =
        32 + main.bits.len() + strings.bits.len() + if strings.bits.is_empty() { 1 } else { 17 };
    w.rl(total_bits as u32);
    w.bits.extend(&main.bits);
    if !strings.bits.is_empty() {
        w.bits.extend(&strings.bits);
        w.rs(strings.bits.len() as i16);
        w.bit(true);
    } else {
        w.bit(false);
    }
    let data = w.finish();
    let mut out = vec![
        0x8D, 0xA1, 0xC4, 0xB8, 0xC4, 0xA9, 0xF8, 0xC5, 0xC0, 0xDC, 0xF4, 0x5F, 0xE7, 0xCF, 0xB6,
        0x8A,
    ];
    let mut sized = (data.len() as u32).to_le_bytes().to_vec();
    sized.extend(&data);
    out.extend(&sized);
    out.extend(crc16(0xC0C1, &sized).to_le_bytes());
    out.extend([
        0x72, 0x5E, 0x3B, 0x47, 0x3B, 0x56, 0x07, 0x3A, 0x3F, 0x23, 0x0B, 0xA0, 0x18, 0x30, 0x49,
        0x75,
    ]);
    out
}

fn r2010_object(
    version: &[u8; 6],
    type_code: u16,
    handle: u64,
    main_fn: impl Fn(&mut BitWriter),
    strings_fn: impl Fn(&mut BitWriter),
    handles_fn: impl Fn(&mut BitWriter),
) -> Vec<u8> {
    let mut w = BitWriter::default();
    w.bot(type_code);
    w.handle(0, handle);
    w.bs(0); // EED なし
    main_fn(&mut w);
    let mut strings = BitWriter::default();
    strings_fn(&mut strings);
    if strings.bits.is_empty() {
        w.bit(false);
    } else {
        let slen = strings.bits.len();
        w.bits.extend(&strings.bits);
        w.rs(slen as i16);
        w.bit(true);
    }
    let handles_at = w.bits.len();
    handles_fn(&mut w);
    let body = w.finish();
    let handle_bits = (body.len() * 8 - handles_at) as i64;
    let mut payload = modular_char(handle_bits, false);
    payload.extend(&body);
    let _ = version;
    let mut record = modular_char(body.len() as i64, false);
    // R2010+ オブジェクトのレコードは MS(body_len) + MC(handle_bits) + body + CRC16
    record.clear();
    let ms = body.len();
    assert!(ms < 0x8000);
    record.extend((ms as u16).to_le_bytes());
    record.extend(&payload);
    record.extend(crc16(0xC0C1, &record).to_le_bytes());
    record
}

fn build_r2010_dwg(
    version: &[u8; 6],
    classes: &[(u16, &[u8], u16)],
    objects: &[(u64, Vec<u8>)],
) -> Vec<u8> {
    let mut body = 0x0DCAu32.to_le_bytes().to_vec();
    let mut pairs = Vec::new();
    let (mut prev_h, mut prev_loc) = (0u64, 0i64);
    for (h, obj) in objects {
        let offset = body.len() as i64;
        pairs.extend(modular_char((*h - prev_h) as i64, false));
        pairs.extend(modular_char(offset - prev_loc, true));
        prev_h = *h;
        prev_loc = offset;
        body.extend(obj);
    }
    let mut map = ((pairs.len() + 2) as u16).to_be_bytes().to_vec();
    map.extend(&pairs);
    map.extend(crc16(0xC0C1, &map).to_be_bytes());
    let mut end = vec![0x00, 0x02];
    end.extend(crc16(0xC0C1, &end).to_be_bytes());
    map.extend(end);
    let classes_bytes = r2010_classes_section(classes);
    let filler: Vec<u8> = (0..40).map(|i| i as u8).collect();
    let sections: Vec<(&[u8], Vec<u8>, u64)> = [
        (&b"AcDb:Header"[..], filler),
        (b"AcDb:Classes", classes_bytes),
        (b"AcDb:Handles", map),
        (b"AcDb:AcDbObjects", body),
    ]
    .into_iter()
    .map(|(name, data)| (name, literal_stream(&data), data.len() as u64))
    .collect();
    build_r2004_container(version, &sections)
}

#[cfg(test)]
fn read_dwg_bytes(src: &[u8]) -> (DwgFile, AcadDb, Diagnostics) {
    let mut diag = Diagnostics::new();
    let mut budget = Budget::default();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let file = Dwg::read(src, &mut cx).unwrap();
    let db = file.objects(&mut cx).unwrap();
    (file, db, diag)
}

#[cfg(test)]
fn write_back_dwg(file: &mut DwgFile, db: &AcadDb) -> Vec<u8> {
    let mut diag = Diagnostics::new();
    let mut budget = Budget::default();
    let cancel = CancelToken::new();
    let mut out = Vec::new();
    {
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        if let Err(err) = file.write_back(db, &mut cx) {
            panic!("write_back failed ({err:?}): {diag:?}");
        }
        Dwg::write(file, &mut out, &mut cx).unwrap();
    }
    assert!(diag.is_empty(), "write_back diag: {diag:?}");
    out
}

fn polar_deg_to_param_rad(deg: f64, ratio: f64) -> f64 {
    let rad = deg.to_radians();
    let s = libm::sin(rad);
    let c = libm::cos(rad);
    rad + libm::atan2((1.0 - ratio) * s * c, ratio * c * c + s * s)
}

fn assert_real_near(actual: f64, expected: f64, tol: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= tol * actual.abs().max(expected.abs()).max(1.0),
        "{label}: actual={actual}, expected={expected}"
    );
}

fn layer_zero_r2000() -> Vec<u8> {
    r2000_object(
        0x33,
        0x10,
        |w| {
            w.bl(0); // reactors
            w.text_ascii(b"0");
            w.bit(false);
            w.bs(0);
            w.bit(false);
            w.bs(0x03A0); // flags (plot + default lineweight)
            w.bs(7); // color 7
        },
        |w| {
            w.handle(4, 2);
            w.handle(3, 0);
            w.handle(5, 0);
            w.handle(5, 0);
            w.handle(5, 0x16);
        },
    )
}

fn ltype_cont_r2000() -> Vec<u8> {
    r2000_object(
        0x39,
        0x16,
        |w| {
            w.bl(0);
            w.text_ascii(b"Continuous");
            w.bit(false);
            w.bs(0);
            w.bit(false);
            w.text_ascii(b"Solid line");
            w.bd(0.0);
            w.bytes(&[65, 0]);
            for _ in 0..256 {
                w.bytes(&[0]);
            }
        },
        |w| {
            w.handle(4, 5);
            w.handle(3, 0);
            w.handle(5, 0);
        },
    )
}

fn style_std_r2000() -> Vec<u8> {
    r2000_object(
        0x35,
        0x11,
        |w| {
            w.bl(0);
            w.text_ascii(b"Standard");
            w.bit(false);
            w.bs(0);
            w.bit(false);
            w.bit(false);
            w.bit(false);
            w.bd(0.0);
            w.bd(1.0);
            w.bd(0.0);
            w.bytes(&[0]);
            w.bd(2.5);
            w.text_ascii(b"arial.ttf");
            w.text_ascii(b"");
        },
        |w| {
            w.handle(4, 3);
            w.handle(3, 0);
            w.handle(5, 0);
        },
    )
}

// ── 1. HATCH 楕円弧の離心角 ↔ 極角変換（全象限・CCW/CW・全周・負角・折り返し・傾斜）──

#[test]
fn hatch_elliptic_arc_param_polar_roundtrip_all_quadrants_and_winding() {
    type EllipticCase = (u64, [f64; 2], f64, f64, f64, bool);
    let cases: &[EllipticCase] = &[
        (0x101, [20.0, 0.0], 0.5, 30.0, 150.0, true),
        (0x102, [20.0, 0.0], 0.5, 30.0, 150.0, false),
        (0x103, [20.0, 0.0], 0.5, 0.0, 360.0, true),
        (0x104, [20.0, 0.0], 0.5, 0.0, 360.0, false),
        (0x105, [20.0, 0.0], 0.5, 330.0, 390.0, true),
        (0x106, [20.0, 0.0], 0.5, -30.0, 60.0, true),
        (0x107, [20.0, 0.0], 0.5, 30.0, 240.0, false),
        (0x108, [16.0, 12.0], 0.5, 30.0, 150.0, true),
    ];

    let mut objs = vec![(0x10, layer_zero_r2000()), (0x16, ltype_cont_r2000())];
    for &(handle, major, ratio, start_deg, end_deg, ccw) in cases {
        let t0 = polar_deg_to_param_rad(start_deg, ratio);
        let t1 = polar_deg_to_param_rad(end_deg, ratio);
        let hatch = r2000_object(
            500,
            handle,
            |w| {
                r2000_entity_common(w, 0);
                w.bd(0.0); // elevation
                w.bd3([0.0, 0.0, 1.0]); // extrusion
                w.text_ascii(b"SOLID");
                w.bit(true); // solid
                w.bit(false); // associative
                w.bl(1); // 1 path
                w.bl(1); // flags = external
                w.bl(1); // 1 edge
                w.bytes(&[3]); // elliptic arc
                w.rd2(0.0, 0.0); // center
                w.rd2(major[0], major[1]); // major axis
                w.bd(ratio);
                w.bd(t0);
                w.bd(t1);
                w.bit(ccw);
                w.bl(0); // 0 boundary source objects
                w.bs(0); // style
                w.bs(1); // pattern type
                w.bl(1); // 1 seed point
                w.rd2(0.0, 0.0);
            },
            |w| {
                w.handle(4, 0x1F); // owner
                w.handle(3, 0); // xdic
                w.handle(5, 0x10); // layer
            },
        );
        objs.push((handle, hatch));
    }

    let src = build_r2000_dwg(&[(500, b"HATCH", 0x1F2)], &objs);
    let (mut file, mut db, diag) = read_dwg_bytes(&src);
    assert!(diag.is_empty(), "{diag:?}");

    for &(handle, _, ratio, start_deg, end_deg, ccw) in cases {
        let obj = db.get(handle).unwrap();
        let got_ratio = match obj.first(40) {
            Some(Data::Real(v)) => *v,
            other => panic!("0x{handle:X} 40: {other:?}"),
        };
        let got_50 = match obj.first(50) {
            Some(Data::Real(v)) => *v,
            other => panic!("0x{handle:X} 50: {other:?}"),
        };
        let got_51 = match obj.first(51) {
            Some(Data::Real(v)) => *v,
            other => panic!("0x{handle:X} 51: {other:?}"),
        };
        assert_real_near(got_ratio, ratio, 1e-12, "ratio");
        assert_real_near(got_50, start_deg, 1e-12, &format!("0x{handle:X} start"));
        assert_real_near(got_51, end_deg, 1e-12, &format!("0x{handle:X} end"));
        assert_eq!(obj.first(73), Some(&Data::Int(i64::from(ccw))));
    }

    // 0x101 の極角を 45°..135° に書き戻し、DWG に離心角 atan(2)..pi-atan(2) が書かれて再読で戻ることを確かめる
    let pos = db.position(0x101).unwrap();
    for v in &mut db.object_mut(pos).unwrap().values {
        if v.code == 50 {
            v.data = Data::Real(45.0);
        } else if v.code == 51 {
            v.data = Data::Real(135.0);
        }
    }
    let written = write_back_dwg(&mut file, &db);
    let (_, db2, diag2) = read_dwg_bytes(&written);
    assert!(diag2.is_empty(), "{diag2:?}");
    let edited = db2.get(0x101).unwrap();
    let Data::Real(s) = edited.first(50).unwrap() else {
        panic!();
    };
    let Data::Real(e) = edited.first(51).unwrap() else {
        panic!();
    };
    assert_real_near(*s, 45.0, 1e-12, "roundtrip 50");
    assert_real_near(*e, 135.0, 1e-12, "roundtrip 51");
}

// ── 2. R2010+ HATCH SPLINE 辺のフィット点・接線、境界元図形（330）との非衝突、異常件数の防御 ──

fn make_r2010_spline_hatch(
    version: &[u8; 6],
    handle: u64,
    fit_count_override: Option<i32>,
    boundary_source: Option<u64>,
) -> Vec<u8> {
    r2010_object(
        version,
        500,
        handle,
        |w| {
            // R2010+ common entity data
            w.bit(false); // preview
            w.bits(0, 2); // entmode = 0 (owner handle present)
            w.bl(0); // reactors
            w.bit(true); // xdic missing
            if version != b"AC1024" {
                w.bit(false); // no ds data
            }
            w.bs(256); // ENC ByLayer
            w.bd(1.0); // ltype scale
            w.bits(0, 2); // ltype ByLayer
            w.bits(0, 2); // plotstyle ByLayer
            w.bits(0, 2); // material
            w.bytes(&[0]); // shadow
            w.bit(false);
            w.bit(false);
            w.bit(false);
            w.bs(0); // invisible
            w.bytes(&[0x1D]); // lineweight ByLayer

            // R2004+ gradient header (non-gradient)
            w.bl(0);
            w.bl(0);
            w.bd(0.0);
            w.bd(0.0);
            w.bl(0);
            w.bd(0.0);
            w.bl(0);
            // gradient name は文字列ストリームに置く

            // HATCH body
            w.bd(0.0); // elevation
            w.bd3([0.0, 0.0, 1.0]); // extrusion
            // pattern name は文字列ストリームに置く
            w.bit(true); // solid
            w.bit(boundary_source.is_some()); // associative
            w.bl(1); // 1 path
            w.bl(1); // flags = external
            w.bl(2); // 2 edges: spline + closing line

            // Edge 1: cubic spline with 2 fit points + tangents
            w.bytes(&[4]);
            w.bl(3); // degree
            w.bit(false); // rational
            w.bit(false); // periodic
            w.bl(8); // knots
            w.bl(4); // controls
            for k in [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0] {
                w.bd(k);
            }
            for [x, y] in [[0.0, 0.0], [5.0, 10.0], [15.0, 10.0], [20.0, 0.0]] {
                w.rd2(x, y);
            }
            if let Some(bad_nfit) = fit_count_override {
                w.bl(bad_nfit);
            } else {
                w.bl(2); // num_fit_points = 2 (group 97!)
                w.rd2(0.0, 0.0);
                w.rd2(20.0, 0.0);
                w.rd2(15.0, 30.0); // start tangent (12, 22)
                w.rd2(15.0, -30.0); // end tangent (13, 23)
            }

            // Edge 2: closing line
            w.bytes(&[1]);
            w.rd2(20.0, 0.0);
            w.rd2(0.0, 0.0);

            // Loop boundary source objects count (別の group 97!)
            w.bl(i32::from(boundary_source.is_some()));
            w.bs(0); // style
            w.bs(1); // pattern type
            w.bl(1); // 1 seed point
            w.rd2(10.0, 3.0);
        },
        |s| {
            s.tu_ascii(b""); // gradient name
            s.tu_ascii(b"SOLID"); // pattern name
        },
        |h| {
            h.handle(4, 0x1F); // owner
            h.handle(5, 0x10); // layer
            if let Some(src_handle) = boundary_source {
                h.handle(4, src_handle);
            }
        },
    )
}

fn make_r2010_layer_and_line(version: &[u8; 6]) -> Vec<(u64, Vec<u8>)> {
    let layer = r2010_object(
        version,
        0x33,
        0x10,
        |w| {
            w.bl(0);
            w.bit(true);
            if version != b"AC1024" {
                w.bit(false);
            }
            w.bit(false); // xref_ref
            w.bit(false); // xdep
            w.bs(0x03A0);
            w.bs(7);
            w.bl(0xC300_0007_u32 as i32);
            w.bytes(&[0]);
        },
        |s| s.tu_ascii(b"0"),
        |h| {
            h.handle(4, 2);
            h.handle(5, 0);
            h.handle(5, 0);
            h.handle(5, 0);
            h.handle(5, 0x16);
        },
    );
    let ltype = r2010_object(
        version,
        0x39,
        0x16,
        |w| {
            w.bl(0);
            w.bit(true);
            if version != b"AC1024" {
                w.bit(false);
            }
            w.bit(false);
            w.bit(false);
            w.bd(0.0);
            w.bytes(&[65, 0]);
        },
        |s| {
            s.tu_ascii(b"Continuous");
            s.tu_ascii(b"Solid line");
        },
        |h| {
            h.handle(4, 5);
            h.handle(5, 0);
        },
    );
    let line = r2010_object(
        version,
        0x13,
        0x50,
        |w| {
            w.bit(false);
            w.bits(0, 2);
            w.bl(0);
            w.bit(true);
            if version != b"AC1024" {
                w.bit(false);
            }
            w.bs(256);
            w.bd(1.0);
            w.bits(0, 2);
            w.bits(0, 2);
            w.bits(0, 2);
            w.bytes(&[0]);
            w.bit(false);
            w.bit(false);
            w.bit(false);
            w.bs(0);
            w.bytes(&[0x1D]);
            w.bit(true); // z=0
            w.rd(20.0);
            w.dd(0.0, 20.0);
            w.rd(0.0);
            w.dd(0.0, 0.0);
            w.bit(true); // thickness=0
            w.bit(true); // extrusion=(0,0,1)
        },
        |_| {},
        |h| {
            h.handle(4, 0x1F);
            h.handle(5, 0x10);
        },
    );
    vec![(0x10, layer), (0x16, ltype), (0x50, line)]
}

#[test]
fn hatch_spline_edge_r2010_fit_points_and_boundary_sources_do_not_collide() {
    for version in [b"AC1024", b"AC1032"] {
        let mut objs = make_r2010_layer_and_line(version);
        objs.push((
            0x60,
            make_r2010_spline_hatch(version, 0x60, None, Some(0x50)),
        ));
        let src = build_r2010_dwg(version, &[(500, b"HATCH", 0x1F2)], &objs);
        let (mut file, mut db, diag) = read_dwg_bytes(&src);
        // 合成ヘッダーの警告だけ除き、HATCH 自体はエラーなく読めること
        assert!(
            !diag.iter().any(|d| d.code() == codes::DWG_OBJECT_INVALID),
            "{version:?}: {diag:?}"
        );
        let hatch = db.get(0x60).unwrap();
        // 97 が 2 回（SPLINE フィット点数 2 と、輪の境界元図形数 1）出現し、330=0x50 は 2 回目の直後にだけ置かれる
        let n97: Vec<i64> = hatch
            .values
            .iter()
            .filter_map(|v| match (v.code, &v.data) {
                (97, Data::Int(n)) => Some(*n),
                _ => None,
            })
            .collect();
        assert_eq!(n97, [2, 1], "{version:?}");
        let idx_second_97 = hatch.values.iter().rposition(|v| v.code == 97).unwrap();
        assert_eq!(
            hatch.values.get(idx_second_97 + 1),
            Some(&Value {
                code: 330,
                data: Data::Handle(0x50),
            })
        );
        assert_eq!(hatch.first(12), Some(&Data::Real(15.0)));
        assert_eq!(hatch.first(22), Some(&Data::Real(30.0)));
        assert_eq!(hatch.first(13), Some(&Data::Real(15.0)));
        assert_eq!(hatch.first(23), Some(&Data::Real(-30.0)));

        // Drawing2D へのリフトでフィット点・接線・元図形参照がすべて移ることを確かめる
        let mut ldiag = Diagnostics::new();
        let mut lbudget = Budget::default();
        let lcancel = CancelToken::new();
        let mut lcx = Cx::new(&mut lbudget, &mut ldiag, &lcancel);
        let drawing: Drawing2D = file.lift(&mut lcx).unwrap();
        let lifted_hatch = drawing
            .spaces
            .iter()
            .flat_map(|s| &s.elements)
            .find_map(|el| match &el.shape {
                Shape::Hatch(h) => Some(h),
                _ => None,
            })
            .expect("R2010+ DWG HATCH with spline fit points must lift");
        assert_eq!(lifted_hatch.loops.len(), 1);
        assert_eq!(lifted_hatch.loops[0].sources.len(), 1);
        let Boundary::Edges(edges) = &lifted_hatch.loops[0].boundary else {
            panic!();
        };
        let Edge::Spline(sp) = &edges[0] else {
            panic!();
        };
        assert_eq!(sp.fit.len(), 2);
        assert_eq!(sp.start_tangent, Some([15.0, 30.0]));
        assert_eq!(sp.end_tangent, Some([15.0, -30.0]));

        // フィット点の接線（12/22）を書き戻して R2010/R2018 で往復する
        let pos = db.position(0x60).unwrap();
        for v in &mut db.object_mut(pos).unwrap().values {
            if v.code == 12 {
                v.data = Data::Real(18.5);
            } else if v.code == 22 {
                v.data = Data::Real(25.0);
            }
        }
        let written = write_back_dwg(&mut file, &db);
        let (_, db2, diag2) = read_dwg_bytes(&written);
        assert!(!diag2.iter().any(|d| d.code() == codes::DWG_OBJECT_INVALID));
        let h2 = db2.get(0x60).unwrap();
        assert_eq!(h2.first(12), Some(&Data::Real(18.5)));
        assert_eq!(h2.first(22), Some(&Data::Real(25.0)));

        // 異常に大きいフィット点数（i32::MAX）は確保せず dwg.object.invalid で拒むこと
        let mut bad_objs = make_r2010_layer_and_line(version);
        bad_objs.push((
            0x60,
            make_r2010_spline_hatch(version, 0x60, Some(i32::MAX), None),
        ));
        let bad_src = build_r2010_dwg(version, &[(500, b"HATCH", 0x1F2)], &bad_objs);
        let (_, _, bad_diag) = read_dwg_bytes(&bad_src);
        assert!(
            bad_diag
                .iter()
                .any(|d| d.code() == codes::DWG_OBJECT_INVALID),
            "malformed num_fit_points must report dwg.object.invalid"
        );
    }
}

// ── 3. LAYOUT・VIEW・VPORT・UCS の 345/346 ハンドル順と VIEW/VPORT 71 フラグ ──

#[test]
fn layout_view_vport_and_ucs_handle_order_matches_autocad() {
    let view_ctrl = r2000_object(
        0x3C,
        6,
        |w| {
            w.bl(0);
            w.bl(1);
        },
        |w| {
            w.handle(4, 0);
            w.handle(3, 0);
            w.handle(2, 0x221);
        },
    );
    let ucs_ctrl = r2000_object(
        0x3E,
        7,
        |w| {
            w.bl(0);
            w.bl(3);
        },
        |w| {
            w.handle(4, 0);
            w.handle(3, 0);
            w.handle(2, 0x201);
            w.handle(2, 0x202);
            w.handle(2, 0x203);
        },
    );
    let vport_ctrl = r2000_object(
        0x40,
        8,
        |w| {
            w.bl(0);
            w.bl(1);
        },
        |w| {
            w.handle(4, 0);
            w.handle(3, 0);
            w.handle(2, 0x211);
        },
    );
    let make_ucs = |handle: u64, name: &[u8], base_ucs: u64| {
        r2000_object(
            0x3F,
            handle,
            |w| {
                w.bl(0);
                w.text_ascii(name);
                w.bit(false);
                w.bs(0);
                w.bit(false);
                w.bd3([1.0, 2.0, 3.0]);
                w.bd3([1.0, 0.0, 0.0]);
                w.bd3([0.0, 1.0, 0.0]);
                w.bd(12.5);
                w.bs(0);
                w.bs(0);
            },
            |w| {
                w.handle(4, 7);
                w.handle(3, 0);
                w.handle(5, 0); // xref block
                w.handle(5, 0); // unknown slot 1
                w.handle(5, base_ucs); // 346 base UCS (slot 2!)
            },
        )
    };
    let view = r2000_object(
        0x3D,
        0x221,
        |w| {
            w.bl(0);
            w.text_ascii(b"V_ALL");
            w.bit(false);
            w.bs(0);
            w.bit(false);
            w.bd(80.0);
            w.bd(120.0);
            w.rd2(10.0, 20.0);
            w.bd3([5.0, 6.0, 7.0]);
            w.bd3([0.0, 0.0, 1.0]);
            w.bd(25.0_f64.to_radians());
            w.bd(50.0);
            w.bd(12.0);
            w.bd(-8.0);
            // 71 = 1|2|4|16 = 23 (front_clip_at_eye = false -> bit 16 set!)
            for b in [true, true, true, false] {
                w.bit(b);
            }
            w.bytes(&[0]);
            w.bit(false); // model space
            w.bit(true); // associated UCS
            w.bd3([100.0, 200.0, 15.0]);
            w.bd3([0.0, 1.0, 0.0]);
            w.bd3([-1.0, 0.0, 0.0]);
            w.bd(2.5);
            w.bs(0);
        },
        |w| {
            w.handle(4, 6);
            w.handle(3, 0);
            w.handle(5, 0); // xref block
            w.handle(5, 0x202); // 345 named UCS FIRST
            w.handle(5, 0x201); // 346 base UCS SECOND
        },
    );
    let vport = r2000_object(
        0x41,
        0x211,
        |w| {
            w.bl(0);
            w.text_ascii(b"VP_UCS");
            w.bit(false);
            w.bs(0);
            w.bit(false);
            w.bd(100.0);
            w.bd(150.0);
            w.rd2(50.0, 40.0);
            w.bd3([0.0, 0.0, 0.0]);
            w.bd3([0.0, 0.0, 1.0]);
            w.bd(30.0_f64.to_radians());
            w.bd(50.0);
            w.bd(5.0);
            w.bd(-5.0);
            // 71 = 2|4|16 (= 22), + UCS follow bit 8 = 30
            for b in [false, true, true, false] {
                w.bit(b);
            }
            w.bytes(&[0]);
            w.rd2(0.0, 0.0);
            w.rd2(1.0, 1.0);
            w.bit(true); // UCS follow (bit 8)
            w.bs(1000);
            w.bit(true);
            w.bits(3, 2);
            w.bit(false);
            w.rd2(10.0, 10.0);
            w.bit(false);
            w.bit(false);
            w.bs(0);
            w.bd(15.0_f64.to_radians());
            w.rd2(0.0, 0.0);
            w.rd2(10.0, 10.0);
            w.bit(false);
            w.bit(true);
            w.bd3([100.0, 200.0, 15.0]);
            w.bd3([0.0, 1.0, 0.0]);
            w.bd3([-1.0, 0.0, 0.0]);
            w.bd(2.5);
            w.bs(0);
        },
        |w| {
            w.handle(4, 8);
            w.handle(3, 0);
            w.handle(5, 0);
            w.handle(5, 0x202); // 345
            w.handle(5, 0x201); // 346
        },
    );
    let layout = r2000_object(
        501,
        0x23,
        |w| {
            w.bl(0); // reactors
            // PlotSettings (R2000)
            w.text_ascii(b"");
            w.text_ascii(b"none_device");
            w.bs(688);
            for v in [0.0, 0.0, 0.0, 0.0, 215.9, 279.4] {
                w.bd(v);
            }
            w.text_ascii(b"Letter");
            w.bd(0.0);
            w.bd(0.0);
            w.bs(0);
            w.bs(0);
            w.bs(0);
            for v in [0.0, 0.0, 0.0, 0.0] {
                w.bd(v);
            }
            w.text_ascii(b""); // plot view name (R2000)
            w.bd(1.0);
            w.bd(1.0);
            w.text_ascii(b"");
            w.bs(0);
            w.bd(1.0);
            w.bd(0.0);
            w.bd(0.0);
            // Layout
            w.text_ascii(b"Layout1");
            w.bs(1);
            w.bs(1);
            w.bd3([1.0, 2.0, 3.0]); // INSBASE (12)
            w.rd2(0.0, 0.0);
            w.rd2(12.0, 9.0);
            w.bd3([100.0, 200.0, 15.0]); // UCSORG (13)
            w.bd3([0.0, 1.0, 0.0]);
            w.bd3([-1.0, 0.0, 0.0]);
            w.bd(0.0);
            w.bs(0);
            w.bd3([0.0, 0.0, 0.0]);
            w.bd3([0.0, 0.0, 0.0]);
        },
        |w| {
            w.handle(4, 0x1A); // owner
            w.handle(3, 0); // xdic
            w.handle(4, 0x1B); // 330 block record
            w.handle(4, 0x331); // 331 last viewport
            w.handle(5, 0x202); // 345 named UCS FIRST
            w.handle(5, 0x201); // 346 base UCS SECOND
        },
    );

    let objs = vec![
        (6, view_ctrl),
        (7, ucs_ctrl),
        (8, vport_ctrl),
        (0x23, layout),
        (0x201, make_ucs(0x201, b"UCS_BASE", 0)),
        (0x202, make_ucs(0x202, b"UCS_NAMED", 0)),
        (0x203, make_ucs(0x203, b"UCS_ORTHO", 0x201)),
        (0x211, vport),
        (0x221, view),
    ];
    let src = build_r2000_dwg(&[(501, b"LAYOUT", 0x1F3)], &objs);
    let (mut file, mut db, diag) = read_dwg_bytes(&src);
    assert!(diag.is_empty(), "{diag:?}");

    assert_eq!(
        db.get(0x203).unwrap().first(346),
        Some(&Data::Handle(0x201))
    );
    assert_eq!(db.get(0x221).unwrap().first(71), Some(&Data::Int(23)));
    assert_eq!(
        db.get(0x221).unwrap().first(345),
        Some(&Data::Handle(0x202))
    );
    assert_eq!(
        db.get(0x221).unwrap().first(346),
        Some(&Data::Handle(0x201))
    );
    assert_eq!(db.get(0x211).unwrap().first(71), Some(&Data::Int(30)));
    assert_eq!(
        db.get(0x211).unwrap().first(345),
        Some(&Data::Handle(0x202))
    );
    assert_eq!(
        db.get(0x211).unwrap().first(346),
        Some(&Data::Handle(0x201))
    );
    assert_eq!(db.get(0x23).unwrap().first(12), Some(&Data::Real(1.0)));
    assert_eq!(db.get(0x23).unwrap().first(22), Some(&Data::Real(2.0)));
    assert_eq!(db.get(0x23).unwrap().first(32), Some(&Data::Real(3.0)));
    assert_eq!(db.get(0x23).unwrap().first(13), Some(&Data::Real(100.0)));
    assert_eq!(db.get(0x23).unwrap().first(23), Some(&Data::Real(200.0)));
    assert_eq!(db.get(0x23).unwrap().first(33), Some(&Data::Real(15.0)));
    assert_eq!(db.get(0x23).unwrap().first(345), Some(&Data::Handle(0x202)));
    assert_eq!(db.get(0x23).unwrap().first(346), Some(&Data::Handle(0x201)));

    // LAYOUT の 12（挿入基点）と 13（UCS 原点）を独立に書き戻しても取り違えないことを確かめる
    let p_layout = db.position(0x23).unwrap();
    for v in &mut db.object_mut(p_layout).unwrap().values {
        if v.code == 12 {
            v.data = Data::Real(7.0);
        } else if v.code == 13 {
            v.data = Data::Real(123.0);
        }
    }

    // VIEW の新規追加（345 のみと 346 のみ）が [345, 346] の順で書かれて戻ることを確かめる
    let mut added_named = db.get(0x221).unwrap().clone();
    added_named.origin = Origin::New;
    added_named.values.retain(|v| v.code != 346);
    for v in &mut added_named.values {
        if v.code == 5 {
            v.data = Data::Handle(0x401);
        } else if v.code == 2 {
            v.data = Data::Text(b"V_ADD_NAMED".to_vec());
        }
    }
    let mut added_base = db.get(0x221).unwrap().clone();
    added_base.origin = Origin::New;
    added_base.values.retain(|v| v.code != 345);
    for v in &mut added_base.values {
        if v.code == 5 {
            v.data = Data::Handle(0x402);
        } else if v.code == 2 {
            v.data = Data::Text(b"V_ADD_BASE".to_vec());
        }
    }
    db.push(added_named);
    db.push(added_base);

    let written = write_back_dwg(&mut file, &db);
    let (_, db2, diag2) = read_dwg_bytes(&written);
    assert!(diag2.is_empty(), "{diag2:?}");
    assert_eq!(db2.get(0x23).unwrap().first(12), Some(&Data::Real(7.0)));
    assert_eq!(db2.get(0x23).unwrap().first(22), Some(&Data::Real(2.0)));
    assert_eq!(db2.get(0x23).unwrap().first(13), Some(&Data::Real(123.0)));
    assert_eq!(db2.get(0x23).unwrap().first(23), Some(&Data::Real(200.0)));
    assert_eq!(
        db2.get(0x401).unwrap().first(345),
        Some(&Data::Handle(0x202))
    );
    assert_eq!(db2.get(0x401).unwrap().first(346), None);
    assert_eq!(db2.get(0x402).unwrap().first(345), None);
    assert_eq!(
        db2.get(0x402).unwrap().first(346),
        Some(&Data::Handle(0x201))
    );
}

#[test]
fn xrecord_write_back_preserves_unchanged_eed_and_rejects_eed_edit() {
    // APPID "ACAD" (0x12)
    let appid = r2000_object(
        0x43,
        0x12,
        |w| {
            w.bl(0);
            w.text_ascii(b"ACAD");
            w.bit(false);
            w.bs(0);
            w.bit(false);
            w.bytes(&[0]);
        },
        |w| {
            w.handle(4, 9);
            w.handle(3, 0);
            w.handle(5, 0);
        },
    );
    // EED（1001 "ACAD" + 1070 42）付き XRECORD（0x250）
    let mut w = BitWriter::default();
    w.bs(502);
    let rl_at = w.bits.len();
    w.rl(0);
    w.handle(0, 0x250);
    // EED ブロック: 1070 (種別 70) + i16(42) = 3 バイト
    let eed = [70u8, 42, 0];
    w.bs(eed.len() as u16);
    w.handle(5, 0x12);
    w.bytes(&eed);
    w.bs(0); // EED 終端
    w.bl(0); // reactors
    let mut data = BitWriter::default();
    data.rs(1010);
    data.rd(1.25);
    data.rd(2.5);
    data.rd(3.75);
    let raw = data.finish();
    w.bl(raw.len() as i32);
    w.bytes(&raw);
    w.bs(1); // cloning
    let handles_at = w.bits.len();
    w.patch_rl(rl_at, handles_at as u32);
    w.handle(4, 0x249);
    w.handle(3, 0);
    let obj_data = w.finish();
    let mut xrec = (obj_data.len() as u16).to_le_bytes().to_vec();
    xrec.extend(&obj_data);
    xrec.extend(crc16(0xC0C1, &xrec).to_le_bytes());

    let src = build_r2000_dwg(&[(502, b"XRECORD", 0x1F3)], &[(0x12, appid), (0x250, xrec)]);
    let (mut file, mut db, diag) = read_dwg_bytes(&src);
    assert!(diag.is_empty(), "{diag:?}");
    assert_eq!(
        db.get(0x250).unwrap().first(1001),
        Some(&Data::Text(b"ACAD".to_vec()))
    );
    assert_eq!(db.get(0x250).unwrap().first(1070), Some(&Data::Int(42)));

    // 本体の 1010 を変更し、EED はそのままにする -> 書き戻し成功・EED 保持
    let p = db.position(0x250).unwrap();
    for v in &mut db.object_mut(p).unwrap().values {
        if v.code == 1010 {
            v.data = Data::Real(9.5);
        }
    }
    let written = write_back_dwg(&mut file, &db);
    let (mut file2, mut db2, diag2) = read_dwg_bytes(&written);
    assert!(diag2.is_empty(), "{diag2:?}");
    assert_eq!(db2.get(0x250).unwrap().first(1010), Some(&Data::Real(9.5)));
    assert_eq!(
        db2.get(0x250).unwrap().first(1001),
        Some(&Data::Text(b"ACAD".to_vec()))
    );
    assert_eq!(db2.get(0x250).unwrap().first(1070), Some(&Data::Int(42)));

    // EED 側（1070）を変えると dwg.change.unsupported で拒む
    let p2 = db2.position(0x250).unwrap();
    for v in &mut db2.object_mut(p2).unwrap().values {
        if v.code == 1070 {
            v.data = Data::Int(99);
        }
    }
    let mut diag3 = Diagnostics::new();
    let mut budget3 = Budget::default();
    let cancel3 = CancelToken::new();
    let mut cx3 = Cx::new(&mut budget3, &mut diag3, &cancel3);
    assert!(file2.write_back(&db2, &mut cx3).is_err());
    assert!(
        diag3
            .iter()
            .any(|d| d.code() == codes::DWG_CHANGE_UNSUPPORTED)
    );
}

// ── 4. TEXT DataFlags・TRACE・MLINESTYLE・VIEWPORT・2D POLYLINE/3D Mesh・POINT・XRECORD ──

#[test]
fn inferred_entities_read_and_write_back_roundtrip() {
    // TEXT: DataFlags = 0x00（全フィールド非省略）
    let text = r2000_object(
        0x01,
        0x301,
        |w| {
            r2000_entity_common(w, 0);
            w.bytes(&[0x00]); // DataFlags: すべて記録
            w.rd(7.5); // elevation
            w.rd2(10.0, 20.0); // insertion
            w.dd(15.0, 10.0); // alignment x
            w.dd(25.0, 20.0); // alignment y
            w.bit(false);
            w.bd3([0.6, 0.0, 0.8]); // extrusion
            w.bit(false);
            w.bd(3.25); // thickness
            w.rd(15.0_f64.to_radians()); // oblique
            w.rd(30.0_f64.to_radians()); // rotation
            w.rd(5.0); // height
            w.rd(0.85); // width factor
            w.text_ascii(b"ALL_FLAGS");
            w.bs(6); // generation mirror X+Y
            w.bs(1); // halign
            w.bs(2); // valign
        },
        |w| {
            w.handle(4, 0x1F);
            w.handle(3, 0);
            w.handle(5, 0x10);
            w.handle(5, 0x11); // STYLE
        },
    );

    // TRACE (0x20)
    let trace = r2000_object(
        0x20,
        0x312,
        |w| {
            r2000_entity_common(w, 0);
            w.bit(false);
            w.bd(2.25); // thickness
            w.bd(4.5); // elevation
            w.rd2(20.0, 5.0);
            w.rd2(30.0, 5.0);
            w.rd2(20.0, 15.0);
            w.rd2(30.0, 15.0);
            w.bit(false);
            w.bd3([0.0, 0.6, 0.8]);
        },
        |w| {
            w.handle(4, 0x1F);
            w.handle(3, 0);
            w.handle(5, 0x10);
        },
    );

    // POINT (0x1B) with non-zero X-axis angle 50
    let point = r2000_object(
        0x1B,
        0x321,
        |w| {
            r2000_entity_common(w, 0);
            w.bd3([1.0, 2.0, 3.0]);
            w.bit(false);
            w.bd(1.25); // thickness
            w.bit(false);
            w.bd3([0.0, 0.6, 0.8]);
            w.bd(142.25_f64.to_radians());
        },
        |w| {
            w.handle(4, 0x1F);
            w.handle(3, 0);
            w.handle(5, 0x10);
        },
    );

    // VIEWPORT (0x22) with non-zero snap (50) and twist (51)
    let viewport = r2000_object(
        0x22,
        0x332,
        |w| {
            r2000_entity_common(w, 0);
            w.bd3([60.0, 60.0, 0.0]);
            w.bd(80.0);
            w.bd(60.0);
            w.bd3([0.0, 0.0, 0.0]); // target
            w.bd3([0.0, 0.0, 1.0]); // dir
            w.bd(37.5_f64.to_radians()); // twist 51
            w.bd(100.0); // view height 45
            w.bd(50.0); // lens 42
            w.bd(0.0);
            w.bd(0.0);
            w.bd(22.5_f64.to_radians()); // snap angle 50
            w.rd2(0.0, 0.0); // view center
            w.rd2(0.0, 0.0); // snap base
            w.rd2(10.0, 10.0); // snap spacing
            w.rd2(10.0, 10.0); // grid spacing
            w.bs(1000); // circle zoom 72
            w.bl(0); // frozen layers
            w.bl(32864); // status flags 90
            w.text_ascii(b""); // stylesheet
            w.bytes(&[0]); // render mode 281
            w.bit(true); // ucs per viewport 71
            w.bit(false); // ucs at origin 74
            w.bd3([0.0, 0.0, 0.0]);
            w.bd3([1.0, 0.0, 0.0]);
            w.bd3([0.0, 1.0, 0.0]);
            w.bd(0.0);
            w.bs(0);
        },
        |w| {
            w.handle(4, 0x1B);
            w.handle(3, 0);
            w.handle(5, 0x10);
        },
    );

    // MLINESTYLE (0x49): DWG ビット配置で 1(JOINTS) | 32(S_OUTARC) | 512(E_OUTARC) -> DXF 2 | 64 | 1024 = 1090
    let mlinestyle = r2000_object(
        0x49,
        0x230,
        |w| {
            w.bl(0);
            w.text_ascii(b"MLS_TEST");
            w.text_ascii(b"desc");
            w.bs(1 | 32 | 512); // DWG flags -> DXF 2 | 64 | 1024 = 1090
            w.bs(1); // fill color
            w.bd(45.0_f64.to_radians());
            w.bd(135.0_f64.to_radians());
            w.bytes(&[2]); // 2 elements
            w.bd(0.5);
            w.bs(1);
            w.bs(0x7FFF);
            w.bd(-0.5);
            w.bs(5);
            w.bs(0x7FFF);
        },
        |w| {
            w.handle(4, 0x18);
            w.handle(3, 0);
        },
    );

    // XRECORD (502): 64-bit 整数（160, 169）と 3D 点（1010, 1013）
    let xrecord = r2000_object(
        502,
        0x250,
        |w| {
            w.bl(0);
            let mut data = BitWriter::default();
            data.rs(160);
            data.bytes(&5_000_000_000_i64.to_le_bytes());
            data.rs(169);
            data.bytes(&(-9_000_000_000_i64).to_le_bytes());
            data.rs(1010);
            data.rd(1.25);
            data.rd(2.5);
            data.rd(3.75);
            data.rs(1013);
            data.rd(10.5);
            data.rd(-11.5);
            data.rd(12.5);
            let raw = data.finish();
            w.bl(raw.len() as i32);
            w.bytes(&raw);
            w.bs(1); // cloning
        },
        |w| {
            w.handle(4, 0x249);
            w.handle(3, 0);
        },
    );

    // 2D POLYLINE (0x0F) + 2D VERTEX (0x0A, 負の始点幅符号化 + 標高 Z) + 3D Mesh (0x1E) + Mesh VERTEX (0x0C)
    let pline2d = r2000_object(
        0x0F,
        0x350,
        |w| {
            r2000_entity_common(w, 0);
            w.bs(129); // closed | ltgen
            w.bs(0);
            w.bd(0.5);
            w.bd(1.0);
            w.bit(false);
            w.bd(1.25); // thickness
            w.bd(5.5); // elevation
            w.bit(false);
            w.bd3([0.0, 0.0, -1.0]);
        },
        |w| {
            w.handle(4, 0x1F);
            w.handle(3, 0);
            w.handle(5, 0x10);
            w.handle(4, 0x351);
            w.handle(4, 0x351);
            w.handle(3, 0x354);
        },
    );
    let vertex2d = r2000_object(
        0x0A,
        0x351,
        |w| {
            r2000_entity_common(w, 0);
            w.bytes(&[2]); // tangent flag
            w.bd3([10.0, 30.0, 5.5]); // Z = elevation!
            w.bd(-2.0); // equal start/end width = 2.0
            w.bd(0.5); // bulge
            w.bd(35.0_f64.to_radians()); // tangent 50
        },
        |w| {
            w.handle(4, 0x350);
            w.handle(3, 0);
            w.handle(5, 0x10);
        },
    );
    let mesh = r2000_object(
        0x1E,
        0x360,
        |w| {
            r2000_entity_common(w, 0);
            w.bs(49); // 16 | 1 | 32
            w.bs(0);
            w.bs(2);
            w.bs(3);
            w.bs(0);
            w.bs(0);
        },
        |w| {
            w.handle(4, 0x1F);
            w.handle(3, 0);
            w.handle(5, 0x10);
            w.handle(4, 0x361);
            w.handle(4, 0x361);
            w.handle(3, 0x367);
        },
    );
    let vertex_mesh = r2000_object(
        0x0C,
        0x361,
        |w| {
            r2000_entity_common(w, 0);
            w.bytes(&[64]);
            w.bd3([5.0, 60.0, 2.0]);
        },
        |w| {
            w.handle(4, 0x360);
            w.handle(3, 0);
            w.handle(5, 0x10);
        },
    );

    let objs = vec![
        (0x10, layer_zero_r2000()),
        (0x11, style_std_r2000()),
        (0x16, ltype_cont_r2000()),
        (0x230, mlinestyle),
        (0x250, xrecord),
        (0x301, text),
        (0x312, trace),
        (0x321, point),
        (0x332, viewport),
        (0x350, pline2d),
        (0x351, vertex2d),
        (0x360, mesh),
        (0x361, vertex_mesh),
    ];
    let src = build_r2000_dwg(&[(502, b"XRECORD", 0x1F3)], &objs);
    let (mut file, mut db, diag) = read_dwg_bytes(&src);
    assert!(diag.is_empty(), "{diag:?}");

    // 読み取り検証
    let t = db.get(0x301).unwrap();
    assert_eq!(t.first(30), Some(&Data::Real(7.5)));
    assert_eq!(t.first(31), Some(&Data::Real(7.5)));
    assert_eq!(t.first(41), Some(&Data::Real(0.85)));
    assert_real_near(
        match t.first(50) {
            Some(Data::Real(v)) => *v,
            _ => panic!(),
        },
        30.0,
        1e-12,
        "TEXT 50",
    );
    assert_real_near(
        match t.first(51) {
            Some(Data::Real(v)) => *v,
            _ => panic!(),
        },
        15.0,
        1e-12,
        "TEXT 51",
    );
    assert_eq!(t.first(71), Some(&Data::Int(6)));
    assert_eq!(t.first(72), Some(&Data::Int(1)));
    assert_eq!(t.first(73), Some(&Data::Int(2)));

    let tr = db.get(0x312).unwrap();
    assert_eq!(tr.first(30), Some(&Data::Real(4.5)));
    assert_eq!(tr.first(33), Some(&Data::Real(4.5)));
    assert_eq!(tr.first(39), Some(&Data::Real(2.25)));
    assert_eq!(tr.first(220), Some(&Data::Real(0.6)));

    assert_real_near(
        match db.get(0x321).unwrap().first(50) {
            Some(Data::Real(v)) => *v,
            _ => panic!(),
        },
        142.25,
        1e-12,
        "POINT 50",
    );
    assert_real_near(
        match db.get(0x332).unwrap().first(50) {
            Some(Data::Real(v)) => *v,
            _ => panic!(),
        },
        22.5,
        1e-12,
        "VIEWPORT 50",
    );
    assert_real_near(
        match db.get(0x332).unwrap().first(51) {
            Some(Data::Real(v)) => *v,
            _ => panic!(),
        },
        37.5,
        1e-12,
        "VIEWPORT 51",
    );

    assert_eq!(
        db.get(0x230).unwrap().first(70),
        Some(&Data::Int(2 | 64 | 1024))
    );
    assert_eq!(
        db.get(0x250).unwrap().first(160),
        Some(&Data::Int(5_000_000_000))
    );
    assert_eq!(
        db.get(0x250).unwrap().first(169),
        Some(&Data::Int(-9_000_000_000))
    );
    assert_eq!(db.get(0x250).unwrap().first(1010), Some(&Data::Real(1.25)));
    assert_eq!(db.get(0x250).unwrap().first(1020), Some(&Data::Real(2.5)));
    assert_eq!(db.get(0x250).unwrap().first(1030), Some(&Data::Real(3.75)));
    assert_eq!(db.get(0x250).unwrap().first(1033), Some(&Data::Real(12.5)));

    let v2d = db.get(0x351).unwrap();
    assert_eq!(v2d.first(30), Some(&Data::Real(5.5)));
    assert_eq!(v2d.first(40), Some(&Data::Real(2.0)));
    assert_eq!(v2d.first(41), Some(&Data::Real(2.0)));
    assert_eq!(v2d.first(42), Some(&Data::Real(0.5)));
    assert_real_near(
        match v2d.first(50) {
            Some(Data::Real(v)) => *v,
            _ => panic!(),
        },
        35.0,
        1e-12,
        "VERTEX 50",
    );
    assert_eq!(db.get(0x360).unwrap().first(70), Some(&Data::Int(49)));
    assert_eq!(db.get(0x361).unwrap().first(70), Some(&Data::Int(64)));

    // 全項目の書き戻し往復検証
    let set = |db: &mut AcadDb, h: u64, code: i16, data: Data| {
        let p = db.position(h).unwrap();
        for v in &mut db.object_mut(p).unwrap().values {
            if v.code == code {
                v.data = data.clone();
                return;
            }
        }
        panic!("0x{h:X} missing code {code}");
    };
    set(&mut db, 0x301, 50, Data::Real(45.0));
    set(&mut db, 0x301, 71, Data::Int(4));
    set(&mut db, 0x312, 39, Data::Real(3.5));
    set(&mut db, 0x321, 50, Data::Real(82.5));
    set(&mut db, 0x332, 50, Data::Real(35.0));
    set(&mut db, 0x332, 51, Data::Real(125.0));
    // MLINESTYLE: 逆のビット組（1|32|512 = 545）に反転
    set(&mut db, 0x230, 70, Data::Int(1 | 32 | 512));
    set(&mut db, 0x250, 160, Data::Int(7_777_777_777));
    set(&mut db, 0x250, 1010, Data::Real(11.25));
    set(&mut db, 0x351, 40, Data::Real(2.5));
    set(&mut db, 0x351, 41, Data::Real(2.5));
    set(&mut db, 0x351, 50, Data::Real(55.0));
    set(&mut db, 0x361, 30, Data::Real(6.5));

    let written = write_back_dwg(&mut file, &db);
    let (_, db2, diag2) = read_dwg_bytes(&written);
    assert!(diag2.is_empty(), "{diag2:?}");
    assert_eq!(db2.get(0x301).unwrap().first(71), Some(&Data::Int(4)));
    assert_eq!(db2.get(0x312).unwrap().first(39), Some(&Data::Real(3.5)));
    assert_real_near(
        match db2.get(0x321).unwrap().first(50) {
            Some(Data::Real(v)) => *v,
            _ => panic!(),
        },
        82.5,
        1e-12,
        "POINT rt 50",
    );
    assert_real_near(
        match db2.get(0x332).unwrap().first(50) {
            Some(Data::Real(v)) => *v,
            _ => panic!(),
        },
        35.0,
        1e-12,
        "VIEWPORT rt 50",
    );
    assert_real_near(
        match db2.get(0x332).unwrap().first(51) {
            Some(Data::Real(v)) => *v,
            _ => panic!(),
        },
        125.0,
        1e-12,
        "VIEWPORT rt 51",
    );
    assert_eq!(
        db2.get(0x230).unwrap().first(70),
        Some(&Data::Int(1 | 32 | 512))
    );
    assert_eq!(
        db2.get(0x250).unwrap().first(160),
        Some(&Data::Int(7_777_777_777))
    );
    assert_eq!(
        db2.get(0x250).unwrap().first(1010),
        Some(&Data::Real(11.25))
    );
    assert_eq!(db2.get(0x351).unwrap().first(40), Some(&Data::Real(2.5)));
    assert_eq!(db2.get(0x351).unwrap().first(41), Some(&Data::Real(2.5)));
    assert_eq!(db2.get(0x361).unwrap().first(30), Some(&Data::Real(6.5)));
}

// ── 5. 環境変数ゲート付き AutoCAD 2027 実機照合 + 5 版書き戻し生成 ──

#[cfg(test)]
fn read_dwg_path(path: &Path) -> (DwgFile, AcadDb, Diagnostics) {
    let src = std::fs::read(path).unwrap();
    read_dwg_bytes(&src)
}

#[cfg(test)]
fn read_dxf_path(path: &Path) -> (zumen_acad::DxfFile, AcadDb, Diagnostics) {
    let src = std::fs::read(path).unwrap();
    let mut diag = Diagnostics::new();
    let mut budget = Budget::default();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let file = Dxf::read(&src, &mut cx).unwrap();
    let db = file.objects(&mut cx).unwrap();
    (file, db, diag)
}

fn by_handle(db: &AcadDb) -> BTreeMap<u64, &Object> {
    db.objects()
        .iter()
        .filter_map(|o| Some((o.handle()?, o)))
        .collect()
}

fn same_data(a: &Data, b: &Data) -> bool {
    match (a, b) {
        (Data::Real(a), Data::Real(b)) => (a - b).abs() <= 1e-10 * a.abs().max(b.abs()).max(1.0),
        _ => a == b,
    }
}

fn strip_meta(values: &[Value]) -> Vec<&Value> {
    let mut out = Vec::new();
    let mut in_xdic = false;
    for v in values {
        if v.code == 1001 {
            break;
        }
        if v.code == 102 && matches!(&v.data, Data::Text(t) if t == b"{ACAD_XDICTIONARY") {
            in_xdic = true;
            continue;
        }
        if in_xdic {
            if v.code == 102 && matches!(&v.data, Data::Text(t) if t == b"}") {
                in_xdic = false;
            }
            continue;
        }
        if v.code < 0 || matches!(v.code, 5 | 105 | 100 | 330) {
            continue;
        }
        out.push(v);
    }
    out
}

fn is_expected_format_diff(
    ver: &str,
    kind: &[u8],
    code: i16,
    dwg: &[&Data],
    dxf: &[&Data],
) -> bool {
    // 仕様・形式差として確認済みの項目のみ許容する
    match (kind, code) {
        // TEXT の BE=0 + (0,0,1)（DXF 入力経由で AutoCAD が既定向きを明示記録）
        (b"TEXT", 210 | 220) if dwg == [&Data::Real(0.0)] && dxf.is_empty() => true,
        (b"TEXT", 230) if dwg == [&Data::Real(1.0)] && dxf.is_empty() => true,
        // HATCH の既定押し出し向きと非勾配の空グラデーションヘッダー
        (b"HATCH", 210 | 220) if dwg.is_empty() && dxf == [&Data::Real(0.0)] => true,
        (b"HATCH", 230) if dwg.is_empty() && dxf == [&Data::Real(1.0)] => true,
        (b"HATCH", 450..=453 | 460..=462 | 470) if dwg.is_empty() => true,
        // MLINESTYLE の要素線種（DWG 番号未出力）
        (b"MLINESTYLE", 6) if dwg.is_empty() => true,
        // VIEWPORT の状態 68 や R2004+ 以降の照明・表示スタイル・UCS ハンドル（DWG 側未出力）
        (b"VIEWPORT", 61 | 63 | 68 | 141 | 142 | 170 | 282 | 292 | 345 | 346 | 348 | 421)
            if dwg.is_empty() =>
        {
            true
        }
        (b"LAYOUT", 6) if dwg.is_empty() && dxf == [&Data::Text(Vec::new())] => true,
        // VIEW の R2004+ ライブセクション・照明・表示スタイル未出力と、R2000/R2004 DXFOUT の透視ビット 1 落ち
        (b"VIEW", 63 | 73 | 141 | 142 | 282 | 292 | 348 | 421) if dwg.is_empty() => true,
        (b"VIEW", 71) if matches!(ver, "r2000" | "r2004") => match (dwg, dxf) {
            ([Data::Int(a)], [Data::Int(b)]) => (*a & !1) == *b && (*a & 1) == 1,
            _ => false,
        },
        // VPORT の R2004+ グリッド・照明・表示スタイルなどの未出力フィールド
        (b"VPORT", 60 | 61 | 63 | 141 | 142 | 282 | 292 | 332 | 333 | 348 | 421)
            if dwg.is_empty() =>
        {
            true
        }
        // POLYLINE/VERTEX の DXF 省略 0 フラグと、AutoCAD が DWG 頂点へ継承した既定幅
        (b"POLYLINE", 70 | 73 | 74) if dwg == [&Data::Int(0)] && dxf.is_empty() => true,
        (b"VERTEX", 70) if dwg == [&Data::Int(0)] && dxf.is_empty() => true,
        (b"VERTEX", 40 | 41) if dxf.is_empty() => true,
        // R2000/R2004 では AutoCAD が XRECORD 160..169 を ACAD XDATA へ退避する
        (b"XRECORD", 160..=169) if matches!(ver, "r2000" | "r2004") => true,
        _ => false,
    }
}

#[test]
#[allow(
    clippy::disallowed_methods,
    reason = "環境変数を読むのはテストだけで、コアは読まない（AGENTS.md の図面と秘密）"
)]
fn autocad_live_verify_and_roundtrip() {
    let Ok(dir) = std::env::var("ZUMEN_DWG156_VERIFY_DIR") else {
        return;
    };
    let root = PathBuf::from(dir);
    let saved = root.join("saved");
    let roundtrip = root.join("roundtrip");
    std::fs::create_dir_all(&roundtrip).unwrap();

    let target_handles: &[u64] = &[
        0x22, 0x23, 0x24, // LAYOUT (345 & 346)
        0x201, 0x202, 0x203, // UCS (346)
        0x210, 0x211, 0x212, // VPORT (71 bit 8, 345, 346)
        0x220, 0x221, 0x222, 0x223, 0x224, // VIEW (71 bits 1/2/4/16, 345, 346)
        0x230, 0x231, 0x232, 0x233, 0x234, 0x235, 0x236, 0x237, 0x238, // MLINESTYLE
        0x250, // XRECORD (160..169, 1010..1013)
        0x301, 0x302, 0x303, 0x304, 0x305, // TEXT DataFlags
        0x311, 0x312, 0x313, // TRACE
        0x321, 0x322, 0x323, // POINT 50
        0x331, 0x332, 0x333, // VIEWPORT 50/51
        0x341, 0x342, 0x343, 0x344, 0x345, 0x346, 0x347, 0x348, 0x349, 0x34A, 0x34B, // HATCH
        0x350, 0x351, 0x352, 0x353, 0x354, 0x355, 0x356, 0x357, 0x358, 0x359, // 2D POLYLINE
        0x360, 0x361, 0x362, 0x363, 0x364, 0x365, 0x366, 0x367, // 3D Mesh 1
        0x370, 0x371, 0x372, 0x373, 0x374, 0x375, // 3D Mesh 2
    ];

    // Phase A: 全 6 版（R2000・R2004・R2007・R2010・R2013・R2018）の読み取り照合
    for ver in ["r2000", "r2004", "r2007", "r2010", "r2013", "r2018"] {
        let (mut dwg_file, mut dwg_db, dwg_diag) =
            read_dwg_path(&saved.join(format!("all156_{ver}.dwg")));
        let (dxf_file, dxf_db, _) = read_dxf_path(&saved.join(format!("all156_{ver}_ascii.dxf")));
        if ver != "r2007" {
            assert!(
                dwg_diag.is_empty(),
                "{ver} unexpected DWG diags: {dwg_diag:?}"
            );
        }

        let dm = by_handle(&dwg_db);
        let xm = by_handle(&dxf_db);
        for &h in target_handles {
            let a = dm
                .get(&h)
                .unwrap_or_else(|| panic!("{ver} DWG missing 0x{h:X}"));
            let b = xm
                .get(&h)
                .unwrap_or_else(|| panic!("{ver} DXF missing 0x{h:X}"));
            assert_eq!(a.kind, b.kind, "{ver} 0x{h:X} kind mismatch");

            let mut a_by: BTreeMap<i16, Vec<&Data>> = BTreeMap::new();
            let mut b_by: BTreeMap<i16, Vec<&Data>> = BTreeMap::new();
            for v in strip_meta(&a.values) {
                a_by.entry(v.code).or_default().push(&v.data);
            }
            for v in strip_meta(&b.values) {
                b_by.entry(v.code).or_default().push(&v.data);
            }
            let codes: BTreeSet<i16> = a_by.keys().chain(b_by.keys()).copied().collect();
            for code in codes {
                let da = a_by.get(&code).map(Vec::as_slice).unwrap_or(&[]);
                let dbv = b_by.get(&code).map(Vec::as_slice).unwrap_or(&[]);
                let same = da.len() == dbv.len()
                    && da.iter().zip(dbv.iter()).all(|(x, y)| same_data(x, y));
                if !same && !is_expected_format_diff(ver, &a.kind, code, da, dbv) {
                    panic!(
                        "{ver} 0x{h:X} ({}) code {code}: dwg={da:?} vs dxf={dbv:?}",
                        String::from_utf8_lossy(&a.kind)
                    );
                }
            }
        }

        // Layout1 (0x23) に名前付き UCS (345=0x202)、Layout2 (0x24) に基準 UCS (346=0x201)
        assert_eq!(
            dm[&0x23].first(345),
            Some(&Data::Handle(0x202)),
            "{ver} Layout1 345"
        );
        assert_eq!(
            dm[&0x24].first(346),
            Some(&Data::Handle(0x201)),
            "{ver} Layout2 346"
        );
        // UCS (0x203) に 346=0x201、VIEW (0x221/0x222) に 345/346
        assert_eq!(
            dm[&0x203].first(346),
            Some(&Data::Handle(0x201)),
            "{ver} UCS 346"
        );
        assert_eq!(
            dm[&0x221].first(345),
            Some(&Data::Handle(0x202)),
            "{ver} VIEW 345"
        );
        assert_eq!(
            dm[&0x222].first(346),
            Some(&Data::Handle(0x201)),
            "{ver} VIEW 346"
        );

        // Drawing2D リフトで全 11 個の HATCH（円弧・楕円弧・有理スプライン・R2010+ フィット点含む）が一致する
        let lift_hatches = |dwg: &DwgFile, dxf: &zumen_acad::DxfFile| {
            let (mut d1, mut b1, c1) = (Diagnostics::new(), Budget::default(), CancelToken::new());
            let mut cx1 = Cx::new(&mut b1, &mut d1, &c1);
            let dr1: Drawing2D = dwg.lift(&mut cx1).unwrap();
            let (mut d2, mut b2, c2) = (Diagnostics::new(), Budget::default(), CancelToken::new());
            let mut cx2 = Cx::new(&mut b2, &mut d2, &c2);
            let dr2: Drawing2D = dxf.lift(&mut cx2).unwrap();
            let h1 = dr1.spaces[0]
                .elements
                .iter()
                .filter(|e| matches!(e.shape, Shape::Hatch(_)))
                .count();
            let h2 = dr2.spaces[0]
                .elements
                .iter()
                .filter(|e| matches!(e.shape, Shape::Hatch(_)))
                .count();
            // 11 個の HATCH + 平らな TRACE 1 個（0x311）が Shape::Hatch に移る
            assert_eq!((h1, h2), (12, 12), "{ver} lifted hatch count mismatch");
        };
        lift_hatches(&dwg_file, &dxf_file);

        // Phase B: 書き込み可能な 5 版（R2000・R2004・R2010・R2013・R2018）で全項目の書き戻し出力を作る
        if ver == "r2007" {
            continue;
        }
        let set_first = |db: &mut AcadDb, h: u64, code: i16, data: Data| {
            let p = db.position(h).unwrap();
            for v in &mut db.object_mut(p).unwrap().values {
                if v.code == code {
                    v.data = data.clone();
                    return;
                }
            }
            panic!("{ver} 0x{h:X} missing code {code}");
        };

        // 1. TEXT 0x301
        set_first(&mut dwg_db, 0x301, 1, Data::Text(b"EDITED_TXT".to_vec()));
        set_first(&mut dwg_db, 0x301, 50, Data::Real(45.0));
        set_first(&mut dwg_db, 0x301, 51, Data::Real(20.0));
        set_first(&mut dwg_db, 0x301, 41, Data::Real(1.25));
        set_first(&mut dwg_db, 0x301, 71, Data::Int(6));
        set_first(&mut dwg_db, 0x301, 30, Data::Real(9.5));
        set_first(&mut dwg_db, 0x301, 31, Data::Real(9.5));

        // 2. TRACE 0x312
        set_first(&mut dwg_db, 0x312, 10, Data::Real(22.0));
        for zc in [30, 31, 32, 33] {
            set_first(&mut dwg_db, 0x312, zc, Data::Real(6.5));
        }
        set_first(&mut dwg_db, 0x312, 39, Data::Real(3.5));

        // 3. MLINESTYLE 0x230
        set_first(&mut dwg_db, 0x230, 70, Data::Int(1635));
        set_first(&mut dwg_db, 0x230, 51, Data::Real(60.0));
        set_first(&mut dwg_db, 0x230, 52, Data::Real(120.0));

        // 4. VIEWPORT 0x332
        set_first(&mut dwg_db, 0x332, 50, Data::Real(35.0));
        set_first(&mut dwg_db, 0x332, 51, Data::Real(125.0));

        // 5. HATCH 0x343（楕円弧 45..135° と閉じる弦）および 0x346（画素の大きさ 47 = 0.5）
        let t45 = polar_deg_to_param_rad(45.0, 0.5);
        let t135 = polar_deg_to_param_rad(135.0, 0.5);
        let x0 = 100.0 + 20.0 * libm::cos(t45);
        let y0 = 10.0 * libm::sin(t45);
        let x1 = 100.0 + 20.0 * libm::cos(t135);
        let y1 = 10.0 * libm::sin(t135);
        let p343 = dwg_db.position(0x343).unwrap();
        let vals = &mut dwg_db.object_mut(p343).unwrap().values;
        // 楕円弧の 50/51 と、続く線分の 10/20 -> 11/21 を更新する
        let mut seen_line = false;
        for v in vals.iter_mut() {
            match v.code {
                50 => v.data = Data::Real(45.0),
                51 => v.data = Data::Real(135.0),
                72 if v.data == Data::Int(1) => seen_line = true,
                10 if seen_line => v.data = Data::Real(x1),
                20 if seen_line => v.data = Data::Real(y1),
                11 if seen_line => v.data = Data::Real(x0),
                21 if seen_line => {
                    v.data = Data::Real(y0);
                    seen_line = false;
                }
                _ => {}
            }
        }
        set_first(&mut dwg_db, 0x346, 47, Data::Real(0.5));

        // 6. 2D VERTEX 0x351/0x352 と 3D Mesh VERTEX 0x365
        set_first(&mut dwg_db, 0x351, 40, Data::Real(2.5));
        set_first(&mut dwg_db, 0x351, 41, Data::Real(2.5));
        set_first(&mut dwg_db, 0x351, 42, Data::Real(0.75));
        set_first(&mut dwg_db, 0x352, 50, Data::Real(55.0));
        set_first(&mut dwg_db, 0x365, 30, Data::Real(6.5));

        // 7. POINT 0x321
        set_first(&mut dwg_db, 0x321, 50, Data::Real(82.5));

        // 9. XRECORD 0x250
        set_first(&mut dwg_db, 0x250, 1010, Data::Real(11.25));
        set_first(&mut dwg_db, 0x250, 1020, Data::Real(22.5));
        set_first(&mut dwg_db, 0x250, 1030, Data::Real(33.75));
        if matches!(ver, "r2010" | "r2013" | "r2018") {
            set_first(&mut dwg_db, 0x250, 160, Data::Int(7_777_777_777));
        }

        // 10. VIEW 0x220 (71=23) / VPORT 0x210 (71=14) と新規 VIEW 2 件（345=0x202 と 346=0x201）
        set_first(&mut dwg_db, 0x220, 71, Data::Int(23));
        set_first(&mut dwg_db, 0x210, 71, Data::Int(14));

        let next_handle = (dwg_db
            .objects()
            .iter()
            .filter_map(Object::handle)
            .max()
            .unwrap()
            + 1)
        .max(0x4000);
        let view_owner = dwg_db.get(0x221).unwrap().owner().unwrap();
        let make_new_view =
            |h: u64, name: &[u8], ucs_code: i16, ucs_handle: u64, ortho: i64| Object {
                kind: b"VIEW".to_vec(),
                section: Section::Tables,
                origin: Origin::New,
                values: vec![
                    Value {
                        code: 5,
                        data: Data::Handle(h),
                    },
                    Value {
                        code: 330,
                        data: Data::Handle(view_owner),
                    },
                    Value {
                        code: 2,
                        data: Data::Text(name.to_vec()),
                    },
                    Value {
                        code: 70,
                        data: Data::Int(0),
                    },
                    Value {
                        code: 40,
                        data: Data::Real(80.0),
                    },
                    Value {
                        code: 10,
                        data: Data::Real(10.0),
                    },
                    Value {
                        code: 20,
                        data: Data::Real(20.0),
                    },
                    Value {
                        code: 41,
                        data: Data::Real(120.0),
                    },
                    Value {
                        code: 11,
                        data: Data::Real(0.0),
                    },
                    Value {
                        code: 21,
                        data: Data::Real(0.0),
                    },
                    Value {
                        code: 31,
                        data: Data::Real(1.0),
                    },
                    Value {
                        code: 12,
                        data: Data::Real(5.0),
                    },
                    Value {
                        code: 22,
                        data: Data::Real(6.0),
                    },
                    Value {
                        code: 32,
                        data: Data::Real(7.0),
                    },
                    Value {
                        code: 42,
                        data: Data::Real(50.0),
                    },
                    Value {
                        code: 43,
                        data: Data::Real(12.0),
                    },
                    Value {
                        code: 44,
                        data: Data::Real(-8.0),
                    },
                    Value {
                        code: 50,
                        data: Data::Real(25.0),
                    },
                    Value {
                        code: 71,
                        data: Data::Int(6),
                    },
                    Value {
                        code: 281,
                        data: Data::Int(0),
                    },
                    Value {
                        code: 72,
                        data: Data::Int(1),
                    },
                    Value {
                        code: 110,
                        data: Data::Real(100.0),
                    },
                    Value {
                        code: 120,
                        data: Data::Real(200.0),
                    },
                    Value {
                        code: 130,
                        data: Data::Real(15.0),
                    },
                    Value {
                        code: 111,
                        data: Data::Real(0.0),
                    },
                    Value {
                        code: 121,
                        data: Data::Real(1.0),
                    },
                    Value {
                        code: 131,
                        data: Data::Real(0.0),
                    },
                    Value {
                        code: 112,
                        data: Data::Real(-1.0),
                    },
                    Value {
                        code: 122,
                        data: Data::Real(0.0),
                    },
                    Value {
                        code: 132,
                        data: Data::Real(0.0),
                    },
                    Value {
                        code: 79,
                        data: Data::Int(ortho),
                    },
                    Value {
                        code: 146,
                        data: Data::Real(2.5),
                    },
                    Value {
                        code: ucs_code,
                        data: Data::Handle(ucs_handle),
                    },
                ],
            };
        dwg_db.push(make_new_view(next_handle, b"V_ADD_NAMED", 345, 0x202, 0));
        dwg_db.push(make_new_view(next_handle + 1, b"V_ADD_BASE", 346, 0x201, 1));

        let out_bytes = write_back_dwg(&mut dwg_file, &dwg_db);
        std::fs::write(roundtrip.join(format!("rt_{ver}.dwg")), &out_bytes).unwrap();
    }
}
