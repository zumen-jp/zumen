//! XYZ の行の書き出し（国土交通データプラットフォームの付属ファイル要件 3.2）。

use std::fmt::Write;
use zumen_base::{Cx, Diagnostic, Kind, codes};
use zumen_pointcloud::{
    PointCloud,
    export::{Changes, valid_columns},
};
use zumen_sdk::Error;

/// 列の組。座標は常に東・北・高さで並べる。
#[derive(Clone, Copy)]
pub enum Columns {
    /// 座標
    Xyz,
    /// 座標・強度
    Xyzi,
    /// 座標・色
    Xyzrgb,
    /// 座標・強度・色
    Xyzirgb,
}

/// テキストの書式。
pub struct Options {
    /// 区切り文字
    pub delimiter: char,
    /// 列の組。省略時は強度と色をどちらも持てば XYZIRGB、それ以外は XYZ
    pub columns: Option<Columns>,
    /// 座標の小数点以下の桁数。省略時は往復できる最短の表示
    pub precision: Option<usize>,
    /// 列名を先頭行に書く
    pub header: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            delimiter: ',',
            columns: None,
            precision: None,
            header: false,
        }
    }
}

/// 領域モデルから XYZ を作る。戻り値に座標の丸めと省いた値を集計する。
pub fn write(
    cloud: &PointCloud,
    options: &Options,
    cx: &mut Cx<'_>,
) -> Result<(Vec<u8>, Changes), Error> {
    let p = &cloud.points;
    let columns = options
        .columns
        .unwrap_or(if p.color.is_some() && p.intensity.is_some() {
            Columns::Xyzirgb
        } else {
            Columns::Xyz
        });
    let intensity = matches!(columns, Columns::Xyzi | Columns::Xyzirgb);
    let color = matches!(columns, Columns::Xyzrgb | Columns::Xyzirgb);
    let invalid = |reason: &'static str, cx: &mut Cx<'_>| {
        cx.report(
            Diagnostic::new(codes::POINTCLOUD_WRITE_INVALID)
                .with("reason", reason)
                .at(cloud.source.clone()),
        );
        Error::Invalid
    };
    if !valid_columns(p)
        || p.is_empty()
        || (intensity && p.intensity.is_none())
        || (color && p.color.is_none())
    {
        return Err(invalid("columns", cx));
    }
    if options.precision.is_some_and(|v| v > 17)
        || !matches!(options.delimiter, ',' | ' ' | '\t' | ';')
    {
        return Err(invalid("xyz-options", cx));
    }
    let mut changes = Changes::default();
    for (attr, present) in [
        ("intensity", p.intensity.is_some() && !intensity),
        ("color", p.color.is_some() && !color),
        ("classification", p.classification.is_some()),
        ("returns", p.returns.is_some()),
        ("time", p.time.is_some()),
    ] {
        if present {
            changes.dropped.push((attr, p.len() as u64));
        }
    }
    if cloud.crs.is_some() {
        changes.dropped.push(("crs", 1));
    }
    if cloud.vertical.is_some() || cloud.unsupported_vertical_epsg.is_some() {
        changes.dropped.push(("vertical-crs", 1));
    }
    // 8 ビット色に由来する列は 8 ビット整数、ほかは 16 ビット整数のまま渡す。
    let byte_colors = if let Some(rgb) = p.color.as_ref().filter(|_| color) {
        cx.check(Kind::Work, rgb.len() as u64)?;
        rgb.iter().flatten().all(|v| *v % 257 == 0) || rgb.iter().flatten().all(|v| *v <= 255)
    } else {
        false
    };
    let sep = options.delimiter;
    let mut out = Vec::new();
    let mut row = String::new();
    if options.header {
        row.push_str("# X");
        for label in ["Y", "Z"]
            .into_iter()
            .chain(intensity.then_some("I"))
            .chain(["R", "G", "B"].into_iter().filter(|_| color))
        {
            row.push(sep);
            row.push_str(label);
        }
        row.push('\n');
        cx.check(Kind::DecodedBytes, row.len() as u64)?;
        out.extend_from_slice(row.as_bytes());
    }
    for (index, ((&x, &y), &z)) in p.easting.iter().zip(&p.northing).zip(&p.height).enumerate() {
        cx.check(Kind::Work, 1)?;
        row.clear();
        let input = [x, y, z];
        let mut rounded = input;
        for (axis, coordinate) in rounded.iter_mut().enumerate() {
            if !coordinate.is_finite() {
                return Err(invalid("position", cx));
            }
            if axis != 0 {
                row.push(sep);
            }
            let at = row.len();
            if let Some(digits) = options.precision {
                write!(row, "{coordinate:.digits$}").map_err(|_| Error::Invalid)?;
                *coordinate = row
                    .get(at..)
                    .and_then(|s| s.parse().ok())
                    .ok_or(Error::Invalid)?;
            } else {
                write!(row, "{coordinate}").map_err(|_| Error::Invalid)?;
            }
        }
        changes.position(input, rounded);
        if intensity {
            let value = p
                .intensity
                .as_ref()
                .and_then(|v| v.get(index))
                .ok_or(Error::Invalid)?;
            write!(row, "{sep}{value}").map_err(|_| Error::Invalid)?;
        }
        if color {
            let rgb = p
                .color
                .as_ref()
                .and_then(|v| v.get(index))
                .ok_or(Error::Invalid)?;
            if byte_colors && rgb.iter().any(|v| v % 257 != 0) {
                changes.rounded_colors += 1;
            }
            for &channel in rgb {
                let value = if byte_colors {
                    ((u32::from(channel) + 128) / 257) as u16
                } else {
                    channel
                };
                write!(row, "{sep}{value}").map_err(|_| Error::Invalid)?;
            }
        }
        row.push('\n');
        cx.check(Kind::DecodedBytes, row.len() as u64)?;
        out.extend_from_slice(row.as_bytes());
    }
    Ok((out, changes))
}
