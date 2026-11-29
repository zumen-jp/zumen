//! 非圧縮 LAS 1.4。ヘッダーは LAS 1.4-R15 §2.1、点は §2.6 の形式 6・7、座標系は §3.2。

use zumen_base::{Cx, Diagnostic, Kind, codes};
use zumen_crs::Crs;
use zumen_pointcloud::{
    PointCloud,
    export::{Changes, valid_columns},
};
use zumen_sdk::Error;

/// 軸の順は東・北・高さ。原点を省略すると最初の点を使う。
pub struct Options {
    /// 正の有限な倍率
    pub scale: [f64; 3],
    /// 整数のゼロに対応する座標
    pub offset: Option<[f64; 3]>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            scale: [0.001; 3],
            offset: None,
        }
    }
}

// 点群の水平座標系として受ける平面直角座標系と、座標系が特定できないローカル座標。
fn crs_wkt(cloud: &PointCloud) -> Option<String> {
    let horizontal = match cloud.crs {
        None => r#"LOCAL_CS["Unknown local coordinate system",LOCAL_DATUM["Unknown",0],UNIT["metre",1],AXIS["Easting",EAST],AXIS["Northing",NORTH]]"#.to_owned(),
        Some(Crs::Plane(zone)) => {
            let origin = zone.origin();
            format!(r#"PROJCS["JGD2011 / Japan Plane Rectangular CS {}",GEOGCS["JGD2011",DATUM["Japanese Geodetic Datum 2011",SPHEROID["GRS 1980",6378137,298.257222101]],PRIMEM["Greenwich",0],UNIT["degree",0.0174532925199433]],PROJECTION["Transverse_Mercator"],PARAMETER["latitude_of_origin",{}],PARAMETER["central_meridian",{}],PARAMETER["scale_factor",0.9999],PARAMETER["false_easting",0],PARAMETER["false_northing",0],UNIT["metre",1],AXIS["Northing",NORTH],AXIS["Easting",EAST],AUTHORITY["EPSG","{}"]]"#,zone.numeral(),origin.latitude,origin.longitude,zone.epsg())
        }
        Some(_) => return None,
    };
    Some(match cloud.vertical {
        Some(v) => {
            let year = match v {
                zumen_crs::VerticalCrs::Jgd2011 => 2011,
                zumen_crs::VerticalCrs::Jgd2024 => 2024,
            };
            format!(
                r#"COMPD_CS["Horizontal and vertical",{},VERT_CS["JGD{year} (vertical) height",VERT_DATUM["Japanese Geodetic Datum {year} (vertical)",2005],UNIT["metre",1],AXIS["Gravity-related height",UP],AUTHORITY["EPSG","{}"]]]"#,
                horizontal,
                v.epsg()
            )
        }
        None => horizontal,
    })
}

fn put(out: &mut [u8], at: usize, bytes: &[u8]) -> Result<(), Error> {
    out.get_mut(at..at.checked_add(bytes.len()).ok_or(Error::Invalid)?)
        .ok_or(Error::Invalid)?
        .copy_from_slice(bytes);
    Ok(())
}

/// 倍率・原点を当てて点を量子化し、書けた座標からヘッダーの範囲を求める。
pub fn write(
    cloud: &PointCloud,
    options: &Options,
    cx: &mut Cx<'_>,
) -> Result<(Vec<u8>, Changes), Error> {
    let invalid = |reason: &'static str, cx: &mut Cx<'_>| {
        cx.report(
            Diagnostic::new(codes::POINTCLOUD_WRITE_INVALID)
                .with("reason", reason)
                .at(cloud.source.clone()),
        );
        Error::Invalid
    };
    let p = &cloud.points;
    let scale = options.scale;
    let offset = options.offset.unwrap_or_else(|| {
        [&p.easting, &p.northing, &p.height].map(|v| v.first().copied().unwrap_or(0.0))
    });
    if !valid_columns(p)
        || !scale.iter().all(|v| v.is_finite() && *v > 0.0)
        || !offset.iter().all(|v| v.is_finite())
    {
        return Err(invalid("las-options", cx));
    }
    let wkt = crs_wkt(cloud).ok_or_else(|| invalid("crs", cx))?;
    let wkt_len = u16::try_from(wkt.len() + 1).map_err(|_| Error::Invalid)?;
    let point_start = 375 + 54 + usize::from(wkt_len);
    let record_len: u16 = if p.color.is_some() { 36 } else { 30 };
    let size = (p.len() as u64)
        .saturating_mul(u64::from(record_len))
        .saturating_add(point_start as u64);
    cx.check(Kind::DecodedBytes, size)?;
    let mut out = Vec::new();
    out.try_reserve_exact(usize::try_from(size).map_err(|_| invalid("size", cx))?)
        .map_err(|_| invalid("size", cx))?;
    out.resize(point_start, 0);
    put(&mut out, 0, b"LASF")?;
    let encoding = 16 | u16::from(cloud.las_adjusted_time.unwrap_or(true));
    put(&mut out, 6, &encoding.to_le_bytes())?;
    put(&mut out, 24, &[1, 4])?;
    put(&mut out, 26, b"zumen")?;
    put(&mut out, 58, b"zumen")?;
    put(&mut out, 94, &375u16.to_le_bytes())?;
    put(
        &mut out,
        96,
        &u32::try_from(point_start)
            .map_err(|_| Error::Invalid)?
            .to_le_bytes(),
    )?;
    put(&mut out, 100, &1u32.to_le_bytes())?;
    put(&mut out, 104, &[if p.color.is_some() { 7 } else { 6 }])?;
    put(&mut out, 105, &record_len.to_le_bytes())?;
    for (axis, (s, o)) in scale.iter().zip(offset).enumerate() {
        put(&mut out, 131 + axis * 8, &s.to_le_bytes())?;
        put(&mut out, 155 + axis * 8, &o.to_le_bytes())?;
    }
    put(&mut out, 247, &(p.len() as u64).to_le_bytes())?;
    put(&mut out, 377, b"LASF_Projection")?;
    put(&mut out, 393, &2112u16.to_le_bytes())?;
    put(&mut out, 395, &wkt_len.to_le_bytes())?;
    put(&mut out, 429, wkt.as_bytes())?;

    let mut changes = Changes::default();
    if cloud.unsupported_vertical_epsg.is_some() {
        changes.dropped.push(("vertical-crs", 1));
    }
    if p.time.is_some() && cloud.las_adjusted_time.is_none() {
        changes.dropped.push(("time", p.len() as u64));
    }
    let mut returns = [0u64; 15];
    let mut bounds = [(f64::INFINITY, f64::NEG_INFINITY); 3];
    for (i, ((&x, &y), &z)) in p.easting.iter().zip(&p.northing).zip(&p.height).enumerate() {
        cx.check(Kind::Work, 1)?;
        let input = [x, y, z];
        let mut restored = [0.0; 3];
        let mut record = [0u8; 36];
        for (axis, ((((v, s), o), bound), actual)) in input
            .into_iter()
            .zip(scale)
            .zip(offset)
            .zip(&mut bounds)
            .zip(&mut restored)
            .enumerate()
        {
            let integer = libm::round((v - o) / s);
            if !integer.is_finite()
                || integer < f64::from(i32::MIN)
                || integer > f64::from(i32::MAX)
            {
                return Err(invalid("coordinate-range", cx));
            }
            *actual = integer * s + o;
            if !actual.is_finite() {
                return Err(invalid("coordinate-range", cx));
            }
            bound.0 = bound.0.min(*actual);
            bound.1 = bound.1.max(*actual);
            put(&mut record, axis * 4, &(integer as i32).to_le_bytes())?;
        }
        changes.position(input, restored);
        let intensity = p
            .intensity
            .as_ref()
            .and_then(|v| v.get(i))
            .copied()
            .unwrap_or(0);
        let classification = p
            .classification
            .as_ref()
            .and_then(|v| v.get(i))
            .copied()
            .unwrap_or(0);
        let [number, count] = p
            .returns
            .as_ref()
            .and_then(|v| v.get(i))
            .copied()
            .unwrap_or([1, 1]);
        if number > 15 || count > 15 || number > count {
            return Err(invalid("returns", cx));
        }
        if let Some(slot) = number
            .checked_sub(1)
            .and_then(|n| returns.get_mut(usize::from(n)))
        {
            *slot += 1;
        }
        put(&mut record, 12, &intensity.to_le_bytes())?;
        put(&mut record, 14, &[number | (count << 4), 0, classification])?;
        let time = cloud
            .las_adjusted_time
            .and_then(|_| p.time.as_ref()?.get(i))
            .copied()
            .unwrap_or(0.0);
        if !time.is_finite() {
            return Err(invalid("gps-time", cx));
        }
        put(&mut record, 22, &time.to_le_bytes())?;
        if let Some(rgb) = p.color.as_ref().and_then(|v| v.get(i)) {
            for (j, c) in rgb.iter().enumerate() {
                put(&mut record, 30 + j * 2, &c.to_le_bytes())?;
            }
        }
        out.extend_from_slice(
            record
                .get(..usize::from(record_len))
                .ok_or(Error::Invalid)?,
        );
    }
    if p.is_empty() {
        bounds.fill((0.0, 0.0));
    }
    for (axis, (min, max)) in bounds.into_iter().enumerate() {
        put(&mut out, 179 + axis * 16, &max.to_le_bytes())?;
        put(&mut out, 187 + axis * 16, &min.to_le_bytes())?;
    }
    for (i, n) in returns.into_iter().enumerate() {
        put(&mut out, 255 + i * 8, &n.to_le_bytes())?;
    }
    Ok((out, changes))
}
