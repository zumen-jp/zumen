//! 点のレコードを、点群の領域モデルの列にする（決定 0232）。
//!
//! X を東（`easting`）、Y を北（`northing`）、Z を標高にし、倍率とずれを当てる。座標系は、WKT のフラグがあれば WKT の
//! レコード（`LASF_Projection` の 2112）、なければ GeoTIFF のキーのレコード（同じく 34735）から EPSG のコードを読む。

use zumen_base::{Diagnostic, Kind, Ref, codes};
use zumen_crs::{Crs, VerticalCrs};
use zumen_pointcloud::export::Omission;
use zumen_pointcloud::{Octree, PointCloud, Points};
use zumen_sdk::{Cx, Error};

use crate::{LasFile, base_length, f64_at, u16_at};

/// 座標系のレコードの利用者の ID
const PROJECTION: &str = "LASF_Projection";
/// GeoTIFF のキーの表のレコード
const GEO_KEYS: u16 = 34735;
/// 座標系の WKT のレコード
const WKT: u16 = 2112;

/// GeoTIFF のキー: 投影の座標系・経緯度の座標系・高さの座標系
const PROJECTED_KEY: u16 = 3072;
const GEOGRAPHIC_KEY: u16 = 2048;
const VERTICAL_KEY: u16 = 4096;

pub(crate) fn lift(file: &LasFile, cx: &mut Cx<'_>) -> Result<PointCloud, Error> {
    let (points, mut omissions) = parts(file, cx)?;
    let (crs, vertical, unsupported_vertical_epsg) = crs(file, &mut omissions, cx)?;
    let octree = Octree::build(&points, cx)?;
    Ok(PointCloud {
        omissions,
        las_adjusted_time: Some(file.header.global_encoding & 1 != 0),
        crs,
        vertical,
        unsupported_vertical_epsg,
        points,
        octree,
        source: Ref::at_bytes(
            u64::from(file.header.point_offset),
            u64::from(file.header.point_offset) + file.points.len() as u64,
        ),
    })
}

/// 点の列。八分木は作らない
pub(crate) fn parts(file: &LasFile, cx: &mut Cx<'_>) -> Result<(Points, Vec<Omission>), Error> {
    let header = &file.header;
    let format = header.point_format;
    let length = usize::from(header.record_length);
    let count = file.points.len() / length.max(1);
    cx.check(Kind::Elements, count as u64)?;
    let legacy = format <= 5;
    let time_at = match format {
        1 | 3..=5 => Some(20),
        6..=10 => Some(22),
        _ => None,
    };
    let color_at = match format {
        2 => Some(20),
        3 | 5 => Some(28),
        7 | 8 | 10 => Some(30),
        _ => None,
    };
    let mut points = Points {
        intensity: Some(Vec::with_capacity(count)),
        classification: Some(Vec::with_capacity(count)),
        returns: Some(Vec::with_capacity(count)),
        time: time_at.map(|_| Vec::with_capacity(count)),
        color: color_at.map(|_| Vec::with_capacity(count)),
        ..Points::default()
    };
    let mut lost_counts = [0u64; 4];
    let [sx, sy, sz] = header.scale;
    let [ox, oy, oz] = header.offset;
    for record in file.points.chunks_exact(length.max(1)) {
        cx.check(Kind::Work, 1)?;
        let i32_at = |offset| crate::at(record, offset).map(i32::from_le_bytes);
        let (Some(x), Some(y), Some(z)) = (i32_at(0), i32_at(4), i32_at(8)) else {
            continue;
        };
        points.easting.push(f64::from(x) * sx + ox);
        points.northing.push(f64::from(y) * sy + oy);
        points.height.push(f64::from(z) * sz + oz);
        let byte = |offset: usize| record.get(offset).copied().unwrap_or(0);
        if let Some(column) = &mut points.intensity {
            column.push(u16_at(record, 12).unwrap_or(0));
        }
        let flags = byte(14);
        // どの点形式にもある属性は、変換先の既定値（ゼロ）に変わる点だけを数える。
        let changed = if legacy {
            [
                byte(16) != 0,
                byte(17) != 0,
                u16_at(record, 18) != Some(0),
                flags & 0xc0 != 0 || byte(15) & 0xe0 != 0,
            ]
        } else {
            [
                u16_at(record, 18) != Some(0),
                byte(17) != 0,
                u16_at(record, 20) != Some(0),
                byte(15) != 0,
            ]
        };
        for (n, changed) in lost_counts.iter_mut().zip(changed) {
            *n += u64::from(changed);
        }
        if let Some(column) = &mut points.returns {
            column.push(if legacy {
                [flags & 0x07, (flags >> 3) & 0x07]
            } else {
                [flags & 0x0f, flags >> 4]
            });
        }
        if let Some(column) = &mut points.classification {
            column.push(if legacy { byte(15) & 0x1f } else { byte(16) });
        }
        if let (Some(column), Some(offset)) = (&mut points.time, time_at) {
            column.push(f64_at(record, offset).unwrap_or(0.0));
        }
        if let (Some(column), Some(offset)) = (&mut points.color, color_at) {
            column.push([0, 2, 4].map(|step| u16_at(record, offset + step).unwrap_or(0)));
        }
    }
    dropped(file, cx);
    let mut omissions = Vec::new();
    let source = if header.compressed {
        Ref::default()
    } else {
        let start = u64::from(header.point_offset);
        Ref::at_bytes(start, start + file.points.len() as u64)
    };
    for (name, n) in ["scan-angle", "user-data", "point-source", "flags"]
        .into_iter()
        .zip(lost_counts)
    {
        Omission::record(&mut omissions, name, n, source.clone(), cx)?;
    }
    for (name, present) in [
        ("near-infrared", matches!(format, 8 | 10)),
        ("waveform", matches!(format, 4 | 5 | 9 | 10)),
        (
            "extra-bytes",
            base_length(format).is_some_and(|base| header.record_length > base),
        ),
    ] {
        if present {
            Omission::record(&mut omissions, name, count as u64, source.clone(), cx)?;
        }
    }
    for vlr in &file.vlrs {
        if !matches!(
            vlr.user.as_str(),
            "LASF_Projection" | "laszip encoded" | "copc"
        ) {
            Omission::record(
                &mut omissions,
                "vlr",
                1,
                Ref::at_bytes(vlr.span.start, vlr.span.end),
                cx,
            )?;
        }
    }
    Ok((points, omissions))
}

/// 点群の領域モデルに持たない属性を知らせる
fn dropped(file: &LasFile, cx: &mut Cx<'_>) {
    let format = file.header.point_format;
    if file.points.is_empty() {
        return;
    }
    let mut names = vec!["scan-angle", "user-data", "point-source", "flags"];
    if matches!(format, 8 | 10) {
        names.push("near-infrared");
    }
    if matches!(format, 4 | 5 | 9 | 10) {
        names.push("waveform");
    }
    if base_length(format).is_some_and(|base| file.header.record_length > base) {
        names.push("extra-bytes");
    }
    for name in names {
        cx.report(Diagnostic::new(codes::LAS_ATTRIBUTE_DROPPED).with("attribute", name));
    }
}

/// 水平と高さの座標系。扱えなければ知らせて `None` にする
type ResolvedCrs = (Option<Crs>, Option<VerticalCrs>, Option<u32>);

pub(crate) fn crs(
    file: &LasFile,
    omissions: &mut Vec<Omission>,
    cx: &mut Cx<'_>,
) -> Result<ResolvedCrs, Error> {
    let Some(vlr) = file.vlr(PROJECTION, if file.header.wkt() { WKT } else { GEO_KEYS }) else {
        cx.report(Diagnostic::new(codes::LAS_CRS_MISSING));
        return Ok((None, None, None));
    };
    let (horizontal, vertical) = if file.header.wkt() {
        zumen_crs::wkt_codes(&String::from_utf8_lossy(&vlr.data))
    } else {
        key_codes(&vlr.data)
    };
    // 点は地図の空間に置くので、経緯度の座標系は受けない
    let plane = horizontal
        .iter()
        .find_map(|code| Crs::from_epsg(*code).filter(|crs| matches!(crs, Crs::Plane(_))));
    let crs = match (plane, horizontal.first()) {
        (Some(crs), _) => Some(crs),
        (None, Some(code)) => {
            Omission::record(
                omissions,
                "crs",
                1,
                Ref::at_bytes(vlr.span.start, vlr.span.end),
                cx,
            )?;
            cx.report(Diagnostic::new(codes::LAS_CRS_UNSUPPORTED).with("epsg", u64::from(*code)));
            None
        }
        (None, None) => {
            cx.report(Diagnostic::new(codes::LAS_CRS_MISSING));
            None
        }
    };
    let height = vertical
        .iter()
        .find_map(|code| VerticalCrs::from_epsg(*code));
    if let (None, Some(code)) = (height, vertical.first()) {
        cx.report(
            Diagnostic::new(codes::LAS_VERTICAL_CRS_UNSUPPORTED).with("epsg", u64::from(*code)),
        );
    }
    Ok((
        crs,
        height,
        vertical.first().copied().filter(|_| height.is_none()),
    ))
}

/// GeoTIFF のキーの表から、水平と高さの EPSG のコード
fn key_codes(data: &[u8]) -> (Vec<u32>, Vec<u32>) {
    let (mut horizontal, mut vertical) = (Vec::new(), Vec::new());
    let keys = u16_at(data, 6).unwrap_or(0);
    for index in 0..usize::from(keys) {
        let at = 8 + index * 8;
        let (Some(id), Some(location), Some(value)) =
            (u16_at(data, at), u16_at(data, at + 2), u16_at(data, at + 6))
        else {
            break;
        };
        // 値がキーの中にあるもの（位置が 0）だけを読む。32767 は利用者が決めた値
        if location != 0 || value == 0 || value == 32767 {
            continue;
        }
        match id {
            PROJECTED_KEY | GEOGRAPHIC_KEY => horizontal.push(u32::from(value)),
            VERTICAL_KEY => vertical.push(u32::from(value)),
            _ => {}
        }
    }
    // 投影の座標系を、経緯度の座標系より先にする
    horizontal.sort_by_key(|code| Crs::from_epsg(*code).is_some_and(|crs| crs.zone().is_none()));
    (horizontal, vertical)
}
