//! 合成の LAS・LAZ を読み、点群の領域モデルに移す（#371・#510）。

#![cfg(test)]

use zumen_base::{Budget, CancelToken, Code, Cx, Diagnostics, Limits, codes};
use zumen_crs::{Crs, VerticalCrs, Zone};
use zumen_las::{Las, LasFile};
use zumen_pointcloud::{PointCloud, Query, select};
use zumen_sdk::ranged::{Missing, Ranged, Source};
use zumen_sdk::{Codec, Error, Lift};

/// 1 つの VLR
fn vlr(user: &str, record: u16, data: &[u8]) -> Vec<u8> {
    let mut out = vec![0, 0];
    let mut name = user.as_bytes().to_vec();
    name.resize(16, 0);
    out.extend(name);
    out.extend(record.to_le_bytes());
    out.extend((data.len() as u16).to_le_bytes());
    out.extend([0; 32]);
    out.extend(data);
    out
}

/// GeoTIFF のキーの表（投影の座標系と高さの座標系）
fn geo_keys(projected: u16, vertical: u16) -> Vec<u8> {
    [1, 1, 0, 2, 3072, 0, 1, projected, 4096, 0, 1, vertical]
        .iter()
        .flat_map(|value: &u16| value.to_le_bytes())
        .collect()
}

/// 点の形式 3 のレコード。倍率 0.01、ずれ（X 1000・Y 2000・Z 0）
fn record(point: [i32; 3], intensity: u16, class: u8, color: [u16; 3]) -> Vec<u8> {
    let mut out = Vec::new();
    for value in point {
        out.extend(value.to_le_bytes());
    }
    out.extend(intensity.to_le_bytes());
    // 1 番目の反射、反射の数 2
    out.push(1 | (2 << 3));
    out.push(class);
    out.extend([0, 0, 0, 0]);
    out.extend(12.5f64.to_le_bytes());
    for value in color {
        out.extend(value.to_le_bytes());
    }
    out
}

/// ヘッダー。`minor` が 4 なら 1.4 のヘッダーにする
fn header(minor: u8, format: u8, length: u16, count: u32, vlrs: &[Vec<u8>], wkt: bool) -> Vec<u8> {
    let size: u16 = if minor >= 4 { 375 } else { 227 };
    let vlr_bytes: usize = vlrs.iter().map(Vec::len).sum();
    let mut out = b"LASF".to_vec();
    out.extend([0, 0]);
    out.extend((if wkt { 0x10u16 } else { 0 }).to_le_bytes());
    out.extend([0; 16]);
    out.extend([1, minor]);
    out.extend([0; 64]);
    out.extend([0; 4]);
    out.extend(size.to_le_bytes());
    out.extend((u32::from(size) + vlr_bytes as u32).to_le_bytes());
    out.extend((vlrs.len() as u32).to_le_bytes());
    out.push(format);
    out.extend(length.to_le_bytes());
    out.extend(count.to_le_bytes());
    out.extend([0; 20]);
    for value in [
        0.01, 0.01, 0.01, 1000.0, 2000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    ] {
        out.extend(f64::to_le_bytes(value));
    }
    if minor >= 4 {
        out.extend([0; 8]);
        out.extend([0; 8]);
        out.extend([0; 4]);
        out.extend(u64::from(count).to_le_bytes());
        out.extend([0; 120]);
    }
    assert_eq!(out.len(), usize::from(size));
    for v in vlrs {
        out.extend(v);
    }
    out
}

#[cfg(test)]
fn records() -> Vec<u8> {
    (0..100)
        .flat_map(|i: i32| {
            record(
                [i * 10, i * 20, i],
                u16::try_from(i).unwrap(),
                if i % 2 == 0 { 2 } else { 6 },
                [256, 512, 1024],
            )
        })
        .collect()
}

fn las(minor: u8, vlrs: &[Vec<u8>], wkt: bool) -> Vec<u8> {
    let mut out = header(minor, 3, 34, 100, vlrs, wkt);
    out.extend(records());
    out
}

fn decode_hex(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let s = std::str::from_utf8(pair).unwrap();
            u8::from_str_radix(s, 16).unwrap()
        })
        .collect()
}

/// `las(2, &[vlr("LASF_Projection", 34735, &geo_keys(6677, 6695))], false)` と同じ 100 点を圧縮した LAZ
fn laz() -> Vec<u8> {
    decode_hex(concat!(
        "4c415346000000000000000000000000000000000000000001024f5448455200000000000000000000000000000000000000",
        "00000000000000006c6173707920322e372e300000000000000000000000000000000000000000003d01ea07e3009b010000",
        "020000008322006400000064000000000000000000000000000000000000007b14ae47e17a843f7b14ae47e17a843f7b14ae",
        "47e17a843f0000000000408f400000000000409f40000000000000000033333333338f8f400000000000408f403333333333",
        "8f9f400000000000409f40ae47e17a14aeef3f000000000000000000004c4153465f50726f6a656374696f6e00af87180000",
        "000000000000000000000000000000000000000000000000000000000000000100010000000200000c00000100151a001000",
        "000100271a00006c61737a697020656e636f6465640000bc563400687474703a2f2f6c61737a69702e6f7267000000000000",
        "00000000000000000002000000020200000000000050c30000ffffffffffffffffffffffffffffffff030006001400020007",
        "0008000200080006000200eb0200000000000000000000000000000000000000001102000000000000000000002940000100",
        "020004601ea0eb6802b8968a75e9a3d9c953829bf0fbc56dfaa68002c14597ddce63903f40daf91cd99befdb153da1b195fa",
        "36641764d71a5e53d82434300d63df01328ab0936a7f28846f6e321ccdc90a67f23ce609b33e740db20e1ce6b85679ecb446",
        "dba8da19a64b4efbb49fd7cddedfe62f53e89f40cfc2aef7dd4529484fd3e038a728170d7cf20d301c9aa35f31fc86810ad8",
        "c2a8f1e8c95f698c3dbb7c87bb739b3ead930af3cb02e8c6a95df6054d3b340ce26fe440b0d27f08976eb7945ad9e49d967e",
        "7a9ec29aa233124cdf7e3f154db328406c99a6871a73896fd034d118b0876e2c7f24c861f8b688dbfac98bace8045863f928",
        "638d80a999ab9ada1358d1a3f45b2514e2092ce507bfda71a6304241982f9e47c53fe5b02bd0d850760f6483980000000000",
        "00010000004ac4000000",
    ))
}

fn open(bytes: &[u8]) -> Result<(LasFile, PointCloud, Vec<Code>), Error> {
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let file = Las::read(bytes, &mut cx)?;
    let cloud = file.lift(&mut cx)?;
    Ok((file, cloud, diag.iter().map(|d| d.code()).collect()))
}

fn dropped() -> [Code; 4] {
    [codes::LAS_ATTRIBUTE_DROPPED; 4]
}

#[test]
fn reads_points_with_scale_offset_and_attributes() {
    let bytes = las(
        2,
        &[vlr("LASF_Projection", 34735, &geo_keys(6677, 6695))],
        false,
    );
    let (file, cloud, codes) = open(&bytes).unwrap();
    assert_eq!(file.header.version, (1, 2));
    assert_eq!(cloud.points.len(), 100);
    assert_eq!(codes, dropped());
    assert_eq!(cloud.crs, Some(Crs::Plane(Zone::new(9).unwrap())));
    assert_eq!(cloud.vertical, Some(VerticalCrs::Jgd2011));
    // X を東、Y を北にする
    assert!((cloud.points.easting[3] - 1000.3).abs() < 1e-9);
    assert!((cloud.points.northing[3] - 2000.6).abs() < 1e-9);
    assert!((cloud.points.height[3] - 0.03).abs() < 1e-9);
    assert_eq!(cloud.points.classification.as_ref().unwrap()[3], 6);
    assert_eq!(cloud.points.returns.as_ref().unwrap()[3], [1, 2]);
    assert_eq!(cloud.points.color.as_ref().unwrap()[3], [256, 512, 1024]);
    assert_eq!(cloud.points.time.as_ref().unwrap()[3], 12.5);
    assert_eq!(
        cloud.points.attributes(),
        [
            "position",
            "intensity",
            "classification",
            "color",
            "returns",
            "time"
        ]
    );
    // 八分木のノードは、どの点も 1 度ずつ持つ
    let mut all: Vec<u32> = cloud
        .octree
        .nodes
        .iter()
        .flat_map(|node| node.points.clone())
        .collect();
    all.sort_unstable();
    assert_eq!(all, (0..100).collect::<Vec<_>>());
}

#[test]
fn reads_laz_like_las() {
    let (file, cloud, codes) = open(&laz()).unwrap();
    assert!(file.header.compressed);
    let (_, plain, _) = open(&las(
        2,
        &[vlr("LASF_Projection", 34735, &geo_keys(6677, 6695))],
        false,
    ))
    .unwrap();
    assert_eq!(cloud.points, plain.points);
    assert_eq!(codes, dropped());
}

#[test]
fn reads_the_crs_from_wkt() {
    let wkt = br#"COMPD_CS["JGD2011 / Japan Plane Rectangular CS IX + JGD2011 (vertical) height",PROJCS["JGD2011 / Japan Plane Rectangular CS IX",GEOGCS["JGD2011",AUTHORITY["EPSG","6668"]],AUTHORITY["EPSG","6677"]],VERT_CS["JGD2011 (vertical) height",VERT_DATUM["Japanese Standard Levelling Datum 2011",2005,AUTHORITY["EPSG","1131"]],AUTHORITY["EPSG","6695"]]]"#;
    let bytes = las(4, &[vlr("LASF_Projection", 2112, wkt)], true);
    let (file, cloud, codes) = open(&bytes).unwrap();
    assert_eq!(file.header.version, (1, 4));
    assert_eq!(cloud.points.len(), 100);
    assert_eq!(codes, dropped());
    assert_eq!(cloud.crs, Some(Crs::Plane(Zone::new(9).unwrap())));
    assert_eq!(cloud.vertical, Some(VerticalCrs::Jgd2011));
}

#[test]
fn tells_unknown_crs_and_short_records() {
    let mut bytes = las(
        2,
        &[vlr("LASF_Projection", 34735, &geo_keys(32654, 5773))],
        false,
    );
    bytes.truncate(bytes.len() - 34 * 10 - 5);
    let (_, cloud, codes) = open(&bytes).unwrap();
    assert_eq!(cloud.points.len(), 89);
    let loss = cloud
        .omissions
        .iter()
        .find(|o| o.attribute == "crs")
        .unwrap();
    assert_eq!(loss.values, 1);
    assert!(loss.source.bytes().is_some());
    assert_eq!(cloud.crs, None);
    let mut expected = vec![codes::LAS_POINTS_INVALID];
    expected.extend(dropped());
    expected.extend([
        codes::LAS_CRS_UNSUPPORTED,
        codes::LAS_VERTICAL_CRS_UNSUPPORTED,
    ]);
    assert_eq!(codes, expected);
    let (_, _, codes) = open(&las(2, &[], false)).unwrap();
    assert_eq!(codes.last(), Some(&codes::LAS_CRS_MISSING));
    assert!(matches!(
        open(b"LASF but not a header"),
        Err(Error::Invalid)
    ));
}

#[test]
fn asks_for_ranges_and_reads_them() {
    let bytes = laz();
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let size = bytes.len() as u64;
    // 初めの 100 バイトだけでは、ヘッダーが足りない
    let first = (0, &bytes[..100]);
    let Err(Missing::Need(needs)) = Las::read_ranged(
        &Source {
            size,
            parts: &[first],
        },
        &mut cx,
    ) else {
        panic!("ヘッダーを求めない");
    };
    assert_eq!((needs[0].start, needs[0].end), (0, 375.min(size)));
    let head = (0, &bytes[..400]);
    let Err(Missing::Need(needs)) = Las::read_ranged(
        &Source {
            size,
            parts: &[head],
        },
        &mut cx,
    ) else {
        panic!("点の範囲を求めない");
    };
    let parts: Vec<(u64, &[u8])> = std::iter::once(head)
        .chain(needs.iter().map(|range| {
            (
                range.start,
                &bytes[range.start as usize..range.end as usize],
            )
        }))
        .collect();
    let file = Las::read_ranged(
        &Source {
            size,
            parts: &parts,
        },
        &mut cx,
    )
    .unwrap();
    assert_eq!(file.points.len(), 3400);
}

#[test]
fn refuses_headers_that_point_past_the_input() {
    // #517 の fuzz で見つけた形を縮めたもの。点のレコードの始まり（Offset to point data、表 3 の 96 バイト目）が、
    // 全体の大きさより後ろを指す。範囲で読むと、渡せない範囲を求め続けていた
    let mut bytes = las(2, &[], false);
    bytes[96..100].copy_from_slice(&58_112u32.to_le_bytes());
    let size = bytes.len() as u64;
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    // ヘッダー（1.4 の大きさまで）を渡す
    let head = (0, &bytes[..375]);
    let read = Las::read_ranged(
        &Source {
            size,
            parts: &[head],
        },
        &mut cx,
    );
    assert!(
        matches!(read, Err(Missing::Failed(Error::Invalid))),
        "{read:?}"
    );
    let codes: Vec<Code> = diag.iter().map(|d| d.code()).collect();
    assert_eq!(codes, [codes::LAS_FILE_INVALID]);
    // 全体を渡しても、同じく断る
    assert!(matches!(open(&bytes), Err(Error::Invalid)));
}

#[test]
fn selects_points_by_box_and_limit() {
    let (_, cloud, _) = open(&las(2, &[], false)).unwrap();
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let all = select(
        &cloud,
        &Query {
            limit: 1000,
            ..Query::default()
        },
        &mut cx,
    )
    .unwrap();
    assert_eq!(all.points.len(), 100);
    assert!(!all.truncated);
    // 北 2000〜2010.05・東 1000〜1100 の箱は、0〜50 番の点
    let boxed = select(
        &cloud,
        &Query {
            bounds: Some([[2000.0, 1000.0, -1.0], [2010.05, 1100.0, 10.0]]),
            limit: 1000,
            ..Query::default()
        },
        &mut cx,
    )
    .unwrap();
    let mut points = boxed.points.clone();
    points.sort_unstable();
    assert_eq!(points, (0..=50).collect::<Vec<_>>());
    let few = select(
        &cloud,
        &Query {
            limit: 10,
            ..Query::default()
        },
        &mut cx,
    )
    .unwrap();
    assert_eq!(few.points.len(), 10);
    assert!(few.truncated);
}
