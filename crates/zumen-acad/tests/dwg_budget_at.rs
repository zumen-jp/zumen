//! DWG のヘッダー・クラス・オブジェクト位置表・R2004 コンテナーの各段で予算停止・中断したとき、
//! 診断の `at` に扱っていた元バイト範囲が記録されることを確かめる（#943）。
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use core::ops::Range;
use std::path::Path;

use zumen_acad::Dwg;
use zumen_base::{Budget, CancelToken, Code, Cx, Diagnostics, Kind, Limit, Limits, Stop, codes};
use zumen_sdk::{Codec, Error};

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

/// 3 ロケーター・2 クラス・2 オブジェクトを持つ最小の R2000 合成 DWG と、各部の正確なバイト範囲
struct R2000Fixture {
    bytes: Vec<u8>,
    locators: Range<u64>,
    classes_data: Range<u64>,
    map_entries: [Range<u64>; 2],
    map_body_end: u64,
}

fn r2000_fixture() -> R2000Fixture {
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
    let mut entry_spans_rel = Vec::new();
    let (mut last_handle, mut last_location) = (0u64, 0i64);
    for (handle, bytes) in &objs {
        let location = (header_size + body.len()) as i64;
        let entry_start = map_body.len();
        map_body.extend(modular_char((*handle - last_handle) as i64, false));
        map_body.extend(modular_char(location - last_location, true));
        entry_spans_rel.push(entry_start..map_body.len());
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
    let map_body_start = (map_at + 2) as u64;
    let map_body_end = map_body_start + map_body.len() as u64;
    let map_entries = [
        (map_body_start + entry_spans_rel[0].start as u64)
            ..(map_body_start + entry_spans_rel[0].end as u64),
        (map_body_start + entry_spans_rel[1].start as u64)
            ..(map_body_start + entry_spans_rel[1].end as u64),
    ];

    // 2 つのクラスを含むクラスセクション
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
    let classes_data = (classes_at + 20) as u64..(classes_at + 20 + class_data.len()) as u64;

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
    assert_eq!(out.len(), header_size);
    out.extend(body);
    out.extend(sections);
    out.extend(class_section);

    R2000Fixture {
        bytes: out,
        locators: 0x19..(0x19 + 27),
        classes_data,
        map_entries,
        map_body_end,
    }
}

fn read_stop_bytes(src: &[u8], limits: Limits, expected_code: Code) -> Range<u64> {
    let mut budget = Budget::new(limits);
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let err = Dwg::read(src, &mut Cx::new(&mut budget, &mut diag, &cancel)).unwrap_err();
    assert!(
        matches!(err, Error::Stopped(_)),
        "expected Stopped, got {err:?}"
    );
    let stop_diag = diag
        .iter()
        .find(|d| d.code() == expected_code)
        .unwrap_or_else(|| panic!("missing {expected_code:?} in {diag:?}"));
    let places = stop_diag.places();
    assert_eq!(places.len(), 1, "expected 1 place in {stop_diag:?}");
    let range = places[0]
        .bytes()
        .unwrap_or_else(|| panic!("expected bytes in place: {stop_diag:?}"));
    assert!(range.start < range.end, "empty byte range: {range:?}");
    range.start..range.end
}

fn read_stop_requested(src: &[u8], limits: Limits) -> u64 {
    let mut b = Budget::new(limits);
    let mut d = Diagnostics::new();
    let _ = Dwg::read(src, &mut Cx::new(&mut b, &mut d, &CancelToken::new()));
    let Some(zumen_base::Value::UInt(req)) = d.iter().next().unwrap().param("requested") else {
        panic!("missing requested in {d:?}");
    };
    *req
}

#[test]
fn r2000_header_classes_and_object_map_budget_stops_record_byte_ranges() {
    let fixture = r2000_fixture();
    // 予算十分なら診断なしで読める
    let mut full_budget = Budget::default();
    let mut full_diag = Diagnostics::new();
    let file = Dwg::read(
        &fixture.bytes,
        &mut Cx::new(&mut full_budget, &mut full_diag, &CancelToken::new()),
    )
    .unwrap();
    assert!(full_diag.is_empty(), "{full_diag:?}");
    assert_eq!(file.entry_count(), 2);

    // 1. ヘッダー（ロケーター 3 件を Records=2 で停止）
    let at_header = read_stop_bytes(
        &fixture.bytes,
        Limits::default().with(Kind::Records, Limit::Finite(2)),
        codes::BUDGET_RECORDS_EXCEEDED,
    );
    assert_eq!(at_header, fixture.locators);

    // 2. クラス（1 件目で停止: Records=3、2 件目で停止: Records=4）
    let at_class0 = read_stop_bytes(
        &fixture.bytes,
        Limits::default().with(Kind::Records, Limit::Finite(3)),
        codes::BUDGET_RECORDS_EXCEEDED,
    );
    assert_eq!(at_class0, fixture.classes_data);

    let at_class1 = read_stop_bytes(
        &fixture.bytes,
        Limits::default().with(Kind::Records, Limit::Finite(4)),
        codes::BUDGET_RECORDS_EXCEEDED,
    );
    assert!(at_class1.start > at_class0.start);
    assert_eq!(at_class1.end, fixture.classes_data.end);

    // 3. オブジェクト位置表（Work で 1 件目・2 件目停止）
    let at_map_work0 = read_stop_bytes(
        &fixture.bytes,
        Limits::default().with(Kind::Work, Limit::Finite(0)),
        codes::BUDGET_WORK_EXCEEDED,
    );
    assert_eq!(
        at_map_work0,
        fixture.map_entries[0].start..fixture.map_body_end
    );

    let at_map_work1 = read_stop_bytes(
        &fixture.bytes,
        Limits::default().with(Kind::Work, Limit::Finite(1)),
        codes::BUDGET_WORK_EXCEEDED,
    );
    assert_eq!(
        at_map_work1,
        fixture.map_entries[1].start..fixture.map_body_end
    );

    // 4. オブジェクト位置表（Records で 1 件目・2 件目停止）
    let at_map_rec0 = read_stop_bytes(
        &fixture.bytes,
        Limits::default().with(Kind::Records, Limit::Finite(5)),
        codes::BUDGET_RECORDS_EXCEEDED,
    );
    assert_eq!(at_map_rec0, fixture.map_entries[0]);

    let at_map_rec1 = read_stop_bytes(
        &fixture.bytes,
        Limits::default().with(Kind::Records, Limit::Finite(6)),
        codes::BUDGET_RECORDS_EXCEEDED,
    );
    assert_eq!(at_map_rec1, fixture.map_entries[1]);

    // 5. objects() のクラス走査で中断したときもクラスセクションの範囲を返す
    let cancel = CancelToken::new();
    cancel.cancel();
    let mut diag = Diagnostics::new();
    let err = file
        .objects(&mut Cx::new(&mut Budget::default(), &mut diag, &cancel))
        .unwrap_err();
    assert_eq!(err, Error::Stopped(Stop::Cancelled));
    let cancel_diag = diag
        .iter()
        .find(|d| d.code() == codes::CALL_REQUEST_CANCELLED)
        .unwrap();
    let cancel_range = cancel_diag.places()[0].bytes().unwrap();
    assert!(cancel_range.start < cancel_range.end);
    assert!(cancel_range.start <= fixture.classes_data.start);
    assert!(cancel_range.end >= fixture.classes_data.end);
}

#[test]
fn r2004_and_r2018_container_stages_record_byte_ranges_on_budget_stop() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/dwg");
    for name in ["zumen-layout-r2004.dwg", "zumen-layout-r2018.dwg"] {
        let bytes = std::fs::read(root.join(name)).unwrap();
        let file_len = bytes.len() as u64;

        // 完走時の消費量を測る
        let mut full_budget = Budget::default();
        let mut full_diag = Diagnostics::new();
        let file = Dwg::read(
            &bytes,
            &mut Cx::new(&mut full_budget, &mut full_diag, &CancelToken::new()),
        )
        .unwrap();
        assert!(file.entry_count() > 0);

        // 1. ページマップのシステムページ展開（DecodedBytes = 0）
        let pm_decomp = read_stop_bytes(
            &bytes,
            Limits::default().with(Kind::DecodedBytes, Limit::Finite(0)),
            codes::BUDGET_DECODED_BYTES_EXCEEDED,
        );
        assert!(
            pm_decomp.start >= 0x100 && pm_decomp.end <= file_len,
            "{name}: {pm_decomp:?}"
        );

        // ページマップの展開量を確認し、ちょうど通過してセクションマップ展開で止める
        let pm_size = read_stop_requested(
            &bytes,
            Limits::default().with(Kind::DecodedBytes, Limit::Finite(0)),
        );

        // 2. ページマップのレコード数（Records = 0）
        let pm_records = read_stop_bytes(
            &bytes,
            Limits::default().with(Kind::Records, Limit::Finite(0)),
            codes::BUDGET_RECORDS_EXCEEDED,
        );
        assert_eq!(pm_records, pm_decomp, "{name}");

        let pm_count = read_stop_requested(
            &bytes,
            Limits::default().with(Kind::Records, Limit::Finite(0)),
        );

        // 3. セクションマップのシステムページ展開（DecodedBytes = pm_size）
        let sm_decomp = read_stop_bytes(
            &bytes,
            Limits::default().with(Kind::DecodedBytes, Limit::Finite(pm_size)),
            codes::BUDGET_DECODED_BYTES_EXCEEDED,
        );
        assert!(
            sm_decomp.start >= 0x100 && sm_decomp.end <= file_len,
            "{name}: {sm_decomp:?}"
        );
        assert_ne!(sm_decomp, pm_decomp, "{name}");

        let sm_total = read_stop_requested(
            &bytes,
            Limits::default().with(Kind::DecodedBytes, Limit::Finite(pm_size)),
        );

        // 4. セクションマップのセクション数（Records = pm_count）
        let sm_records = read_stop_bytes(
            &bytes,
            Limits::default().with(Kind::Records, Limit::Finite(pm_count)),
            codes::BUDGET_RECORDS_EXCEEDED,
        );
        assert_eq!(sm_records, sm_decomp, "{name}");

        let sm_rec_total = read_stop_requested(
            &bytes,
            Limits::default().with(Kind::Records, Limit::Finite(pm_count)),
        );

        // 5. データセクションの展開（DecodedBytes = sm_total）
        let data_sec = read_stop_bytes(
            &bytes,
            Limits::default().with(Kind::DecodedBytes, Limit::Finite(sm_total)),
            codes::BUDGET_DECODED_BYTES_EXCEEDED,
        );
        assert!(
            data_sec.start >= 0x100 && data_sec.end <= file_len,
            "{name}: {data_sec:?}"
        );
        assert_ne!(data_sec, sm_decomp, "{name}");

        // 6. R2004 のクラスセクション（Records = sm_rec_total）
        let cls_rec = read_stop_bytes(
            &bytes,
            Limits::default().with(Kind::Records, Limit::Finite(sm_rec_total)),
            codes::BUDGET_RECORDS_EXCEEDED,
        );
        assert!(cls_rec.start < cls_rec.end, "{name}: {cls_rec:?}");

        // 7. R2004 のオブジェクト位置表（Work = 0）
        let obj_map_work = read_stop_bytes(
            &bytes,
            Limits::default().with(Kind::Work, Limit::Finite(0)),
            codes::BUDGET_WORK_EXCEEDED,
        );
        assert!(
            obj_map_work.start < obj_map_work.end,
            "{name}: {obj_map_work:?}"
        );
    }
}
