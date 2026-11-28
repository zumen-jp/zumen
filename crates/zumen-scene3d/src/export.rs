//! 評価済み 3D メッシュの汎用形式（glTF 2.0 GLB・Wavefront OBJ・バイナリ STL）への書き出し（#940）。
//!
//! 入力の [`Data`]（または ZMS3 バイト列）をメートル単位へ換算し、大きな座標では `f64` のまま
//! 原点移動を行って `f32` の桁落ちを防ぎつつ、ネイティブと wasm で完全に同じバイト列を返す。

mod geometry;
mod glb;
mod obj;
mod stl;
mod style;
pub mod tiles3d;

pub use style::resolve_building_styles;
pub use tiles3d::{
    DEFAULT_MAX_DEPTH, DEFAULT_MAX_POINTS_PER_TILE, DEFAULT_MAX_TILES,
    DEFAULT_MAX_TRIANGLES_PER_TILE, Tiles3dBoundingVolume, Tiles3dCoordinateMode, Tiles3dCounts,
    Tiles3dGeoref, Tiles3dHeightTransform, Tiles3dOptions, Tiles3dOutput, Tiles3dPartition,
    Tiles3dPointsInput, Tiles3dSourceCrs, Tiles3dTile, export_tiles3d_mesh, export_tiles3d_points,
    export_tiles3d_zms3,
};

use crate::building::Bounds;
use crate::{Data, Error};
use zumen_base::{Cx, Kind};

/// `origin_shift` が有効なときに原点移動を行うプロジェクト座標の最大絶対値のしきい値（メートル）。
pub const ORIGIN_SHIFT_THRESHOLD_M: f64 = 1000.0;

/// 3D メッシュの書き出し形式。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    /// glTF 2.0 バイナリ（`.glb`、Y が上・メートル）
    Glb,
    /// Wavefront OBJ（`.obj`、Z が上・メートル）
    Obj,
    /// バイナリ STL（`.stl`、Z が上・メートル）
    Stl,
}

impl ExportFormat {
    /// 診断や識別子に使う固定のキー
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Glb => "glb",
            Self::Obj => "obj",
            Self::Stl => "stl",
        }
    }
}

/// 書き出したファイルの座標軸の向き。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoordinateSystem {
    /// glTF の右手系（+Y が上、`(x, y, z) -> (x, z, -y)`）
    YUp,
    /// プロジェクト座標の右手系（+Z が上）
    ZUp,
}

/// 3D メッシュの書き出し条件。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExportOptions {
    /// 出力形式
    pub format: ExportFormat,
    /// `Data` の 1 単位あたりのメートル数（正の有限値）。mm なら `0.001`、m なら `1.0`
    pub unit_scale: f64,
    /// 最大絶対値が [`ORIGIN_SHIFT_THRESHOLD_M`] を超えるときに原点移動するか
    pub origin_shift: bool,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            format: ExportFormat::Glb,
            unit_scale: 1.0,
            origin_shift: true,
        }
    }
}

/// 書き出した 3D メッシュの件数。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExportCounts {
    /// 三角形を書き出した要素の数（GLB のノード・OBJ のオブジェクト数）
    pub elements: u64,
    /// 書き出したメッシュの数
    pub meshes: u64,
    /// 書き出したマテリアルの数（OBJ・STL は 0）
    pub materials: u64,
    /// ファイルに書いた頂点の数
    pub vertices: u64,
    /// ファイルに書いた三角形の数
    pub triangles: u64,
}

/// 書き出した 3D メッシュの結果。
#[derive(Clone, Debug, PartialEq)]
pub struct ExportOutput {
    /// 書き出したファイルのバイト列
    pub bytes: Vec<u8>,
    /// ファイルの座標軸の向き
    pub coordinate_system: CoordinateSystem,
    /// 大きな座標のため原点移動を行ったか
    pub origin_shifted: bool,
    /// 各頂点から差し引いたプロジェクト座標の原点（Z が上・メートル）。移動しないときは `[0.0, 0.0, 0.0]`
    pub origin: [f64; 3],
    /// 書き出した三角形のプロジェクト座標の範囲（Z が上・メートル）。三角形がなければ `None`
    pub extent: Option<Bounds>,
    /// ファイルに書いた頂点座標の範囲（メートル・原点移動後・GLB は Y が上）。三角形がなければ `None`
    pub exported_extent: Option<Bounds>,
    /// 書き出した件数
    pub counts: ExportCounts,
}

/// 型を持つ 3D シーン [`Data`] から、指定した形式の 3D メッシュを書き出す。
///
/// 予算超過・中断・不正な入力では失敗し、部分的なバイト列を返さない。
pub fn export_data(
    data: &Data,
    options: ExportOptions,
    cx: &mut Cx,
) -> Result<ExportOutput, Error> {
    cx.check(Kind::Work, 1)?;
    let prepared = geometry::prepare(data, options, cx)?;
    match options.format {
        ExportFormat::Glb => glb::write(data, &prepared, cx),
        ExportFormat::Obj => obj::write(data, &prepared, cx),
        ExportFormat::Stl => stl::write(data, &prepared, cx),
    }
}

/// ZMS3 のバイト列を検査して読み、指定した形式の 3D メッシュを書き出す。
///
/// 予算超過・中断・不正な ZMS3 では失敗し、部分的なバイト列を返さない。
pub fn export_zms3(
    bytes: &[u8],
    options: ExportOptions,
    cx: &mut Cx,
) -> Result<ExportOutput, Error> {
    let reader = crate::read(bytes, cx)?;
    let data = geometry::reader_to_data(&reader, cx)?;
    export_data(&data, options, cx)
}
