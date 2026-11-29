//! TIFF 6.0 §2・§8 の無圧縮ストリップ、OGC 19-008r4 §7 の地理参照タグの書き出し。

use zumen_base::{Cx, Diagnostic, Kind, codes};
use zumen_sdk::Error;

use crate::geotiff::{GeoInfo, RasterType};
use crate::ifd::{AlphaKind, DecodedIfd, PagePixels, get_packed_sample, set_packed_sample};
use crate::raster::{map_display_to_raw, raw_dem_value};
use crate::{Endian, MAX_ALLOC, Photometric, SampleFormat, TiffFile, invalid, stopped};

/// 表示向きを反映した、左上からのピクセル範囲。
#[derive(Clone, Copy, Debug)]
pub struct RasterWindow {
    /// 左端の列（0 始まり）
    pub column: u32,
    /// 上端の行（0 始まり）
    pub row: u32,
    /// 取り出す列数
    pub width: u32,
    /// 取り出す行数
    pub height: u32,
}

/// 元の画素値とワールドファイル、または Float32 標高格子と GeoTIFF タグ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TiffOutput {
    /// 入力の標本、色表現、アルファを保つ TIFF と TFW
    Image,
    /// EPSG とアフィン変換を格納する Float32 GeoTIFF
    Elevation,
}

/// 指定したページの切り出し。画像の場合は付随する TFW も返す。
pub struct TiffExport {
    /// 1 ページの TIFF ファイル
    pub bytes: Vec<u8>,
    /// 画像の左上の画素中心を基準にした 6 行のアフィン変換
    pub world_file: Option<String>,
    /// 出力の列数
    pub width: u32,
    /// 出力の行数
    pub height: u32,
}

fn unsupported(cx: &mut Cx<'_>, page: &DecodedIfd, reason: &'static str) -> Error {
    cx.report(
        Diagnostic::new(codes::TIFF_FORMAT_UNSUPPORTED)
            .with("reason", reason)
            .at(page.info.source.clone()),
    );
    Error::Unsupported
}

struct Tag {
    id: u16,
    ty: u16,
    count: u32,
    bytes: Vec<u8>,
}

impl Tag {
    fn shorts(id: u16, values: &[u16]) -> Self {
        Self {
            id,
            ty: 3,
            count: values.len() as u32,
            bytes: values.iter().flat_map(|v| v.to_le_bytes()).collect(),
        }
    }

    fn long(id: u16, value: u32) -> Self {
        Self {
            id,
            ty: 4,
            count: 1,
            bytes: value.to_le_bytes().to_vec(),
        }
    }

    fn nodata(value: &str) -> Self {
        let mut bytes = value.as_bytes().to_vec();
        bytes.push(0);
        Self {
            id: 42113,
            ty: 2,
            count: bytes.len() as u32,
            bytes,
        }
    }

    fn doubles(id: u16, values: &[f64]) -> Self {
        Self {
            id,
            ty: 12,
            count: values.len() as u32,
            bytes: values.iter().flat_map(|v| v.to_le_bytes()).collect(),
        }
    }
}

fn geo_tags(
    geo: &GeoInfo,
    window: RasterWindow,
    page: &DecodedIfd,
    cx: &mut Cx<'_>,
) -> Result<Vec<Tag>, Error> {
    let crs = geo
        .crs
        .ok_or_else(|| unsupported(cx, page, "dem-crs-missing"))?;
    if geo.unsupported_vertical_epsg.is_some() {
        return Err(unsupported(cx, page, "dem-vertical-crs"));
    }
    let transform = geo
        .transform
        .ok_or_else(|| unsupported(cx, page, "transform-missing"))?;
    let (x, y) = transform
        .apply(f64::from(window.column), f64::from(window.row))
        .ok_or_else(|| invalid(cx, 0))?;
    let [_, a, b, _, d, e] = transform.matrix;
    let projected = crs.zone().is_some();
    let raster = match geo.raster_type {
        RasterType::PixelIsArea => 1,
        RasterType::PixelIsPoint => 2,
    };
    let mut keys = vec![
        1,
        1,
        1,
        3 + u16::from(geo.vertical_crs.is_some()),
        1024,
        0,
        1,
        if projected { 1 } else { 2 },
        1025,
        0,
        1,
        raster,
        if projected { 3072 } else { 2048 },
        0,
        1,
        crs.epsg() as u16,
    ];
    if let Some(vertical) = geo.vertical_crs {
        keys.extend_from_slice(&[4096, 0, 1, vertical.epsg() as u16]);
    }
    // OGC 19-008r4 §7.3.3: 回転やせん断を持つ格子も ModelTransformationTag 1 個で表す。
    Ok(vec![
        Tag::doubles(
            34264,
            &[a, b, 0., x, d, e, 0., y, 0., 0., 0., 0., 0., 0., 0., 1.],
        ),
        Tag::shorts(34735, &keys),
        Tag::nodata("nan"),
    ])
}

impl TiffFile {
    /// 指定ページ（1 始まり）の表示画素を切り出す。参照系は元のタグ、または明示した TFW から得る。
    pub fn export_page(
        &self,
        page: usize,
        window: Option<RasterWindow>,
        output: TiffOutput,
        cx: &mut Cx<'_>,
    ) -> Result<TiffExport, Error> {
        let page = page
            .checked_sub(1)
            .and_then(|i| self.pages.get(i))
            .ok_or_else(|| invalid(cx, 0))?;
        let PagePixels::Native(native) = &page.data else {
            return Err(unsupported(cx, page, "page-unsupported"));
        };
        let info = &page.info;
        let window = window.unwrap_or(RasterWindow {
            column: 0,
            row: 0,
            width: info.width,
            height: info.height,
        });
        if window.width == 0
            || window.height == 0
            || window
                .column
                .checked_add(window.width)
                .is_none_or(|n| n > info.width)
            || window
                .row
                .checked_add(window.height)
                .is_none_or(|n| n > info.height)
        {
            return Err(unsupported(cx, page, "window"));
        }
        let geo = info
            .geo
            .as_ref()
            .ok_or_else(|| unsupported(cx, page, "transform-missing"))?;
        let tf = geo
            .transform
            .ok_or_else(|| unsupported(cx, page, "transform-missing"))?;
        let dem = output == TiffOutput::Elevation;
        if dem && !page.is_dem_candidate() {
            return Err(unsupported(cx, page, "dem-required"));
        }
        let (bps, spp, photo, sample) = if dem {
            (32, 1, 1, 3)
        } else {
            let photo = match info.photometric {
                Some(Photometric::WhiteIsZero) => 0,
                Some(Photometric::BlackIsZero) => 1,
                Some(Photometric::Rgb) => 2,
                Some(Photometric::Palette) => 3,
                None => return Err(unsupported(cx, page, "photometric")),
            };
            let sample = match info.sample_format {
                SampleFormat::UInt => 1,
                SampleFormat::Int => 2,
                SampleFormat::Float => 3,
            };
            (info.bits_per_sample, info.samples_per_pixel, photo, sample)
        };
        let stride = (u64::from(window.width) * u64::from(bps) * u64::from(spp)).div_ceil(8);
        let count = stride.saturating_mul(u64::from(window.height));
        if count > MAX_ALLOC - 8192 {
            return Err(unsupported(cx, page, "output-size"));
        }
        // 一つの IFD のディレクトリ・タグ値（最大は 8 ビットパレット）と TFW の一時領域。
        cx.check(Kind::DecodedBytes, 8192)
            .map_err(|s| stopped(cx, s, Some(info.source.clone())))?;
        let world_file = if dem {
            None
        } else {
            Some(
                tf.world_file(geo.raster_type, window.column, window.row)
                    .ok_or_else(|| invalid(cx, 0))?,
            )
        };
        let mut tags = vec![
            Tag::long(256, window.width),
            Tag::long(257, window.height),
            Tag::shorts(258, &vec![bps; usize::from(spp)]),
            Tag::shorts(259, &[1]),
            Tag::shorts(262, &[photo]),
            Tag::long(273, 8),
            Tag::shorts(277, &[spp]),
            Tag::long(278, window.height),
            Tag::long(279, count as u32),
            Tag::shorts(284, &[1]),
            Tag::shorts(339, &vec![sample; usize::from(spp)]),
        ];
        if dem {
            tags.extend(geo_tags(geo, window, page, cx)?);
        } else {
            if let Some(nodata) = geo.nodata {
                tags.push(Tag::nodata(&nodata.to_string()));
            }
            if photo == 3 {
                let length = 3 * (1usize << bps);
                let values = page
                    .color_map
                    .as_ref()
                    .and_then(|map| map.get(..length))
                    .ok_or_else(|| invalid(cx, 0))?;
                tags.push(Tag::shorts(320, values));
            }
            match page.alpha {
                AlphaKind::Associated => tags.push(Tag::shorts(338, &[1])),
                AlphaKind::Unassociated => tags.push(Tag::shorts(338, &[2])),
                AlphaKind::None => {}
            }
        }
        tags.sort_unstable_by_key(|tag| tag.id);
        let ifd = 8 + (count as usize).next_multiple_of(2);
        let values = ifd + 2 + 12 * tags.len() + 4;
        let total = values
            + tags
                .iter()
                .filter(|t| t.bytes.len() > 4)
                .map(|t| t.bytes.len().next_multiple_of(2))
                .sum::<usize>();
        cx.check(Kind::DecodedBytes, total as u64)
            .and_then(|()| {
                cx.check(
                    Kind::Work,
                    u64::from(window.width) * u64::from(window.height),
                )
            })
            .map_err(|s| stopped(cx, s, Some(info.source.clone())))?;
        let mut bytes = Vec::with_capacity(total);
        bytes.extend_from_slice(b"II*\0");
        bytes.extend_from_slice(&(ifd as u32).to_le_bytes());
        bytes.resize(ifd, 0);
        bytes.extend_from_slice(&(tags.len() as u16).to_le_bytes());
        let mut offset = values;
        for tag in &tags {
            bytes.extend_from_slice(&tag.id.to_le_bytes());
            bytes.extend_from_slice(&tag.ty.to_le_bytes());
            bytes.extend_from_slice(&tag.count.to_le_bytes());
            if tag.bytes.len() > 4 {
                bytes.extend_from_slice(&(offset as u32).to_le_bytes());
                offset += tag.bytes.len().next_multiple_of(2);
            } else {
                bytes.extend_from_slice(&tag.bytes);
                bytes.resize(bytes.len() + 4 - tag.bytes.len(), 0);
            }
        }
        bytes.extend_from_slice(&0u32.to_le_bytes());
        for tag in tags.iter().filter(|t| t.bytes.len() > 4) {
            bytes.extend_from_slice(&tag.bytes);
            bytes.resize(bytes.len().next_multiple_of(2), 0);
        }
        let raw_stride = (u64::from(page.raw_width)
            * u64::from(info.bits_per_sample)
            * u64::from(info.samples_per_pixel))
        .div_ceil(8) as usize;
        for (r, row) in bytes
            .get_mut(8..8 + count as usize)
            .ok_or_else(|| invalid(cx, 0))?
            .chunks_exact_mut(stride as usize)
            .enumerate()
        {
            let y = window.row + r as u32;
            for col in 0..window.width {
                if col.is_multiple_of(4096) {
                    cx.check(Kind::Work, 0)
                        .map_err(|s| stopped(cx, s, Some(info.source.clone())))?;
                }
                let x = window.column + col;
                if dem {
                    let value = raw_dem_value(self.endian, page, native, x, y)
                        .ok_or_else(|| invalid(cx, 0))?;
                    let v = if !value.is_finite() || Some(value) == geo.nodata {
                        f32::NAN
                    } else {
                        let v = value as f32;
                        if !v.is_finite() {
                            return Err(unsupported(cx, page, "dem-float32-range"));
                        }
                        v
                    };
                    row.get_mut(col as usize * 4..col as usize * 4 + 4)
                        .ok_or_else(|| invalid(cx, 0))?
                        .copy_from_slice(&v.to_le_bytes());
                } else {
                    let (rx, ry) =
                        map_display_to_raw(page.orientation, page.raw_width, page.raw_height, x, y);
                    let source = native
                        .get(ry * raw_stride..(ry + 1) * raw_stride)
                        .ok_or_else(|| invalid(cx, 0))?;
                    if bps < 8 {
                        set_packed_sample(
                            row,
                            col as usize,
                            bps,
                            get_packed_sample(source, rx, bps),
                        );
                    } else {
                        let width = usize::from(bps / 8) * usize::from(spp);
                        let pixel = row
                            .get_mut(col as usize * width..(col as usize + 1) * width)
                            .ok_or_else(|| invalid(cx, 0))?;
                        pixel.copy_from_slice(
                            source
                                .get(rx * width..(rx + 1) * width)
                                .ok_or_else(|| invalid(cx, 0))?,
                        );
                        if self.endian == Endian::Big && bps > 8 {
                            for sample in pixel.chunks_exact_mut(usize::from(bps / 8)) {
                                sample.reverse();
                            }
                        }
                    }
                }
            }
        }
        Ok(TiffExport {
            bytes,
            world_file,
            width: window.width,
            height: window.height,
        })
    }
}
