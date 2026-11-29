//! TIFF 6.0 と OGC GeoTIFF 1.1（`19-008r4`）の読み取り、領域モデル（`Drawing2D`・`GeoModel`・`PointCloud`）への持ち上げ、
//! ならびに指定ページの RGBA8 PNG 復号（#877）。
//!
//! 選んだページの画素窓を無圧縮 TIFF と TFW、標高格子を Float32 GeoTIFF に書き出せる。
//! 仕様の詳細は `docs/formats/tiff.md` にある。
//!
//! # 安定性と互換方針
//!
//! この crate は `zumen`・`zumen-cli` の内部実装の依存として公開している。
//! 直接依存する Rust API は安定化の対象外であり、マイナーバージョン間で互換性なく変更することがある。
//! Rust からは `zumen`（プラグインは `zumen-sdk`・`zumen-abi`）を使う。

mod decompress;
mod geotiff;
mod ifd;
mod lift;
mod raster;
mod write;

use zumen_base::{ByteRange, Diagnostic, Kind, Ref, Stop, codes};
use zumen_crs::{Crs, VerticalCrs};
use zumen_drawing::Drawing2D;
use zumen_geo::GeoModel;
use zumen_pointcloud::PointCloud;
use zumen_sdk::{Codec, Cx, Error, FileModel, Lift, RecordInfo, Signature};

pub use geotiff::{GeoInfo, GeoTransform, RasterType};
pub use ifd::{Endian, PageInfo, Photometric, PlanarConfig, ResolutionUnit, SampleFormat};
pub use raster::RasterPng;
pub use write::{RasterWindow, TiffExport, TiffOutput};

/// 1 回の確保で許す最大バイト数（32 ビット環境での再確保倍増でも `isize::MAX` を超えない 1 GiB − 1）
pub(crate) const MAX_ALLOC: u64 = (i32::MAX as u64) / 2;

/// PNG 出力で許す最大画素数（`zumen-render` と同じ 16,777,216 画素）
pub const MAX_PNG_PIXELS: u64 = 16 * 1024 * 1024;

pub(crate) fn stopped(cx: &mut Cx<'_>, stop: Stop, at: Option<Ref>) -> Error {
    let diag = stop.to_diagnostic();
    cx.report(match at {
        Some(r) => diag.at(r),
        None => diag,
    });
    Error::Stopped(stop)
}

pub(crate) fn invalid(cx: &mut Cx<'_>, offset: usize) -> Error {
    let end = (offset as u64).saturating_add(1);
    cx.report(
        Diagnostic::new(codes::TIFF_FILE_INVALID)
            .with("offset", offset as u64)
            .at(Ref::at_bytes(offset as u64, end)),
    );
    Error::Invalid
}

#[derive(Clone, Debug)]
pub(crate) struct Record {
    pub kind: &'static [u8],
    pub bytes: ByteRange,
}

/// TIFF・GeoTIFF の L1 ファイルモデル
#[derive(Clone, Debug)]
pub struct TiffFile {
    records: Vec<Record>,
    endian: Endian,
    pages: Vec<ifd::DecodedIfd>,
    /// 先頭ページの地理参照を TFW から指定したか。単位が不明でも図面の座標を保つ。
    has_world_file: bool,
}

impl TiffFile {
    /// 明示した TFW を先頭ページの表示座標に適用する。EPSG と欠損値は元のタグから保つ。
    pub fn apply_world_file(
        &mut self,
        bytes: &[u8],
        crs: Option<Crs>,
        cx: &mut Cx<'_>,
    ) -> Result<(), Error> {
        let transform = GeoTransform::from_world_file(bytes, cx)?;
        let page = self.pages.first_mut().ok_or_else(|| invalid(cx, 0))?;
        let raster_type = page
            .info
            .geo
            .as_ref()
            .map_or(RasterType::PixelIsArea, |geo| geo.raster_type);
        // TFW の座標は画素中心。PixelIsArea の原点は左上の隅なので半画素戻す。
        let mut matrix = transform.matrix;
        if raster_type == RasterType::PixelIsArea {
            let (x, y) = transform.apply(-0.5, -0.5).ok_or_else(|| invalid(cx, 0))?;
            matrix[0] = x;
            matrix[3] = y;
        }
        let geo = page.info.geo.get_or_insert(GeoInfo {
            crs: None,
            unsupported_epsg: None,
            vertical_crs: None,
            unsupported_vertical_epsg: None,
            raster_type,
            transform: None,
            nodata: None,
        });
        geo.transform = Some(GeoTransform { matrix });
        if let Some(crs) = crs {
            geo.crs = Some(crs);
            geo.unsupported_epsg = None;
        }
        self.has_world_file = true;
        Ok(())
    }

    /// バイト順
    pub fn endian(&self) -> Endian {
        self.endian
    }

    /// 総ページ（IFD）数
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// 0 始まりのページ情報
    pub fn page(&self, index: usize) -> Option<&PageInfo> {
        self.pages.get(index).map(|p| &p.info)
    }

    /// 点群（DEM 標高格子）として持ち上げ可能な IFD を持つか
    pub fn has_dem_grid(&self) -> bool {
        self.pages.iter().any(ifd::DecodedIfd::is_dem_candidate)
    }

    /// 点群モデルに持ち上げる DEM 標高格子を持つか。最初の DEM 候補の IFD が、平面直角座標系の
    /// 座標参照系を持つときに限る。3D のシーンは、このとき標高格子を点群として返す（#896）
    pub fn has_projected_dem_grid(&self) -> bool {
        self.pages
            .iter()
            .find(|p| p.is_dem_candidate())
            .and_then(|p| p.info.geo.as_ref())
            .and_then(|g| g.crs)
            .is_some_and(|crs| crs.zone().is_some())
    }

    /// 1 始まりの指定ページを RGBA8・非インターレースの PNG に符号化する。
    ///
    /// `max_side` を指定すると、元の長辺が `max_side` を超えるときだけ縦横比を保って縮小する。
    pub fn encode_raster_png(
        &self,
        page_1based: usize,
        max_side: Option<u32>,
        cx: &mut Cx<'_>,
    ) -> Result<RasterPng, Error> {
        raster::encode_page_png(self, page_1based, max_side, cx)
    }
}

impl FileModel for TiffFile {
    fn record_count(&self) -> usize {
        self.records.len()
    }

    fn record(&self, index: usize) -> Option<RecordInfo<'_>> {
        let rec = self.records.get(index)?;
        Some(RecordInfo::new(rec.kind, Some(rec.bytes)))
    }
}

/// TIFF・GeoTIFF のコーデック
pub struct Tiff;

impl Codec for Tiff {
    type File = TiffFile;

    const FORMAT: &'static str = "tiff";
    const SIGNATURES: &'static [Signature] = &[
        Signature::Bytes {
            offset: 0,
            bytes: b"II*\0",
        },
        Signature::Bytes {
            offset: 0,
            bytes: b"MM\0*",
        },
    ];

    fn read(src: &[u8], cx: &mut Cx<'_>) -> Result<Self::File, Error> {
        cx.check(Kind::InputBytes, src.len() as u64)
            .map_err(|s| stopped(cx, s, None))?;
        if src.len() as u64 > MAX_ALLOC {
            return Err(invalid(cx, 0));
        }
        ifd::read_tiff(src, cx)
    }

    fn write(_file: &Self::File, _out: &mut Vec<u8>, _cx: &mut Cx<'_>) -> Result<(), Error> {
        Err(Error::Unsupported)
    }
}

impl Lift<Drawing2D> for TiffFile {
    fn lift(&self, cx: &mut Cx<'_>) -> Result<Drawing2D, Error> {
        lift::lift_drawing(self, cx)
    }
}

impl Lift<GeoModel> for TiffFile {
    fn lift(&self, cx: &mut Cx<'_>) -> Result<GeoModel, Error> {
        lift::lift_geo(self, cx)
    }
}

impl Lift<PointCloud> for TiffFile {
    fn lift(&self, cx: &mut Cx<'_>) -> Result<PointCloud, Error> {
        lift::lift_pointcloud(self, cx)
    }
}

/// 平面直角座標系の DEM の標高格子（#896）。`PointCloud` と同じ IFD を同じ規則で読み、セルの並びを保つ
#[derive(Clone, Debug, PartialEq)]
pub struct DemGrid {
    /// 列の数
    pub columns: u32,
    /// 行の数
    pub rows: u32,
    /// 行（画素行 0 から）・列の順のセル代表点の東・北・標高（メートル）。点にしないセルは標高が NaN
    pub cells: Vec<[f64; 3]>,
    /// 隣り合うセル代表点の水平の距離の短いほう（メートル）
    pub spacing: f64,
    /// 地図の座標系
    pub crs: Crs,
    /// 高さの基準
    pub vertical: Option<VerticalCrs>,
    /// 元の IFD
    pub source: Ref,
}

impl DemGrid {
    /// 点にするセルの東・北・標高。範囲の外と、点にしないセルは `None`
    pub fn cell(&self, column: u32, row: u32) -> Option<[f64; 3]> {
        if column >= self.columns || row >= self.rows {
            return None;
        }
        let index = (row as usize)
            .checked_mul(self.columns as usize)?
            .checked_add(column as usize)?;
        self.cells.get(index).copied().filter(|c| c[2].is_finite())
    }
}

impl Lift<DemGrid> for TiffFile {
    /// `Lift<PointCloud>` と同じ IFD と診断で、標高格子をセルの並びのまま返す
    fn lift(&self, cx: &mut Cx<'_>) -> Result<DemGrid, Error> {
        lift::lift_dem_grid(self, cx)
    }
}
