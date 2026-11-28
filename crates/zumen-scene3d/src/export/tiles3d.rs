//! OGC 3D Tiles 1.1 タイルセット（`tileset.json` と GLB タイル群）の決定的な書き出し（#941）。
//!
//! 既知の座標参照系を持つ建物（地図変換付き IFC）・地物（CityGML など）・点群（LAS・LAZ など）・
//! 地形（TIN・DEM）を WGS 84 ECEF（局所 ENU 接平面 + 4×4 列優先 `tile.transform`）へ変換し、
//! 四分木・八分木で決定的に空間分割して `tileset.json` と各タイルの `.glb` を生成する。

mod glb_tile;
mod tileset_json;
mod tree;

use crate::building::{Bounds, reserve, union};
use crate::export::geometry::{
    apply_transform_rel, clean_f64, determinant_3x3, reader_to_data, validate_data,
};
use crate::export::tiles3d::glb_tile::{EnuPoint, EnuTriangle};
use crate::export::tiles3d::tileset_json::write_tileset_json;
use crate::export::tiles3d::tree::{
    PartitionConfig, build_mesh_tiles, build_point_tiles, empty_tree,
};
use crate::{Data, Error};
use zumen_base::{Cx, Diagnostic, Kind, codes};
use zumen_crs::{
    EcefPoint, GeoPoint, GeodeticPosition, Grid, MapConversion, MapPoint, ProjectPoint, UtmZone,
    Zone, ecef_to_enu, ecef_to_geodetic, enu_to_ecef, enu_to_ecef_matrix, geodetic_to_ecef,
    to_geographic, utm_to_geographic,
};

const IDENTITY_4X4: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, // col 0
    0.0, 1.0, 0.0, 0.0, // col 1
    0.0, 0.0, 1.0, 0.0, // col 2
    0.0, 0.0, 0.0, 1.0, // col 3
];

/// 既定の最大分割深さ。
pub const DEFAULT_MAX_DEPTH: u32 = 8;
/// 既定のコンテンツタイル数上限。
pub const DEFAULT_MAX_TILES: u32 = 256;
/// 既定のメッシュ 1 タイルあたり目標最大三角形数。
pub const DEFAULT_MAX_TRIANGLES_PER_TILE: u32 = 10_000;
/// 既定の点群 1 タイルあたり目標最大点数。
pub const DEFAULT_MAX_POINTS_PER_TILE: u32 = 50_000;
/// 局所座標モードで平行移動を行う最大絶対値しきい値（メートル）。
const LOCAL_SHIFT_THRESHOLD_M: f64 = 1000.0;

/// 3D Tiles 1.1 の出力座標空間。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tiles3dCoordinateMode {
    /// WGS 84 地心直交座標（ECEF）へ変換し、根タイルへ ENU → ECEF 変換行列を置く。
    Ecef,
    /// 座標参照系を変換せず局所 Z 上座標（単位行列または平行移動）で出力する。
    Local,
}

impl Tiles3dCoordinateMode {
    /// 診断・メタデータ用の固定キー。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ecef => "ecef",
            Self::Local => "local",
        }
    }
}

/// 3D Tiles 1.1 の空間分割方式。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tiles3dPartition {
    /// 水平 4 分割（X/Y 軸）。
    Quadtree,
    /// 3 次元 8 分割（X/Y/Z 軸）。
    Octree,
}

impl Tiles3dPartition {
    /// メタデータ用の固定キー。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Quadtree => "quadtree",
            Self::Octree => "octree",
        }
    }
}

/// 3D Tiles 1.1 の境界体積の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tiles3dBoundingVolume {
    /// 有向境界箱（`boundingVolume.box`）。
    Box,
    /// WGS 84 経緯度・楕円体高の領域（`boundingVolume.region`、ECEF 時のみ）。
    Region,
}

/// 入力の水平座標参照系（ECEF 変換用）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tiles3dSourceCrs {
    /// JGD2011 / JGD2024 平面直角座標系 I〜XIX（EPSG:6669〜6687）。
    /// `map` が `Some` のときは、メートル換算後のプロジェクト座標へ `IfcMapConversion` を当ててから換算する。
    Plane {
        /// 平面直角座標系の系
        zone: Zone,
        /// IFC などの地図変換（プロジェクト座標 \[m\] → 地図座標 \[m\]）。なければ座標が直接 (E, N, H)
        map: Option<MapConversion>,
    },
    /// UTM ゾーン（WGS 84: EPSG:32601〜32760、JGD2011: EPSG:6688〜6692）。
    Utm {
        /// UTM ゾーン
        utm: UtmZone,
        /// IFC などの地図変換。なければ座標が直接 (E, N, H)
        map: Option<MapConversion>,
    },
    /// 入力座標がすでに指定測地原点における WGS 84 局所 ENU（東・北・上、メートル）である場合。
    Enu {
        /// 局所 ENU の測地原点（楕円体高）
        origin: GeodeticPosition,
    },
}

/// 入力の高さを WGS 84 楕円体高へ換算する方法。
#[derive(Clone, Copy, Debug)]
pub enum Tiles3dHeightTransform<'a> {
    /// 入力の高さがそのまま楕円体高。
    Ellipsoidal,
    /// 入力の標高（T.P.）へ ISG 2.0 ジオイド格子でジオイド高を足す。
    GeoidGrid(&'a Grid),
    /// 入力の標高へ一定のジオイド高オフセット（メートル）を足す（診断を記録する）。
    ConstantOffset(f64),
    /// ジオイド格子なしで標高を楕円体高として近似する（診断を記録する）。
    OrthometricUnadjusted,
}

/// 3D Tiles 1.1 出力の座標参照設定。
#[derive(Clone, Copy, Debug)]
pub enum Tiles3dGeoref<'a> {
    /// 既知の座標参照系・高さ換算で WGS 84 ECEF へ変換する。
    Ecef {
        /// 入力の水平座標参照系
        source: Tiles3dSourceCrs,
        /// 高さの換算方法
        height: Tiles3dHeightTransform<'a>,
    },
    /// 明示指定の局所座標モード（診断 `tiles3d.crs.assumed` を記録する）。
    Local,
}

/// 3D Tiles 1.1 書き出しの共通条件。
#[derive(Clone, Copy, Debug)]
pub struct Tiles3dOptions<'a> {
    /// 入力 `Data` の 1 単位あたりのメートル数（点群では 1.0）。正の有限値
    pub unit_scale: f64,
    /// 座標参照・高さ換算の設定
    pub georef: Tiles3dGeoref<'a>,
    /// 空間分割方式
    pub partition: Tiles3dPartition,
    /// 境界体積の種類（`Local` では `Box` のみ有効）
    pub bounding_volume: Tiles3dBoundingVolume,
    /// 最大分割深さ（0〜16）
    pub max_depth: u32,
    /// コンテンツタイル数上限（1〜4096）
    pub max_tiles: u32,
    /// メッシュ 1 タイルあたりの目標最大三角形数
    pub max_triangles_per_tile: u32,
    /// 点群 1 タイルあたりの目標最大点数
    pub max_points_per_tile: u32,
    /// `EXT_mesh_features` と `EXT_structural_metadata` を GLB へ埋め込むか
    pub include_metadata: bool,
}

impl<'a> Tiles3dOptions<'a> {
    /// メッシュ用の既定条件（四分木・境界箱・メタデータ付き）。
    pub fn mesh_default(georef: Tiles3dGeoref<'a>) -> Self {
        Self {
            unit_scale: 1.0,
            georef,
            partition: Tiles3dPartition::Quadtree,
            bounding_volume: Tiles3dBoundingVolume::Box,
            max_depth: DEFAULT_MAX_DEPTH,
            max_tiles: DEFAULT_MAX_TILES,
            max_triangles_per_tile: DEFAULT_MAX_TRIANGLES_PER_TILE,
            max_points_per_tile: DEFAULT_MAX_POINTS_PER_TILE,
            include_metadata: true,
        }
    }

    /// 点群用の既定条件（八分木・境界箱・メタデータ付き）。
    pub fn points_default(georef: Tiles3dGeoref<'a>) -> Self {
        Self {
            unit_scale: 1.0,
            georef,
            partition: Tiles3dPartition::Octree,
            bounding_volume: Tiles3dBoundingVolume::Box,
            max_depth: DEFAULT_MAX_DEPTH,
            max_tiles: DEFAULT_MAX_TILES,
            max_triangles_per_tile: DEFAULT_MAX_TRIANGLES_PER_TILE,
            max_points_per_tile: DEFAULT_MAX_POINTS_PER_TILE,
            include_metadata: true,
        }
    }
}

/// 書き出した 1 つのコンテンツタイル（`.glb`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tiles3dTile {
    /// `tileset.json` 内の `content.uri` と同じ相対 URI
    pub uri: String,
    /// タイル木での深さ（根は 0）
    pub depth: u32,
    /// GLB のメッシュ頂点数（点群は 0）
    pub vertices: u64,
    /// GLB の三角形数（点群は 0）
    pub triangles: u64,
    /// GLB の点数（メッシュは 0）
    pub points: u64,
    /// GLB バイト列
    pub bytes: Vec<u8>,
}

/// 書き出した 3D Tiles 1.1 タイルセットの件数。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tiles3dCounts {
    /// コンテンツタイルの数
    pub tiles: u64,
    /// 生成されたタイル木の最大深さ
    pub max_depth: u64,
    /// 三角形を書き出した要素の総数
    pub elements: u64,
    /// 全タイル合計のマテリアル数
    pub materials: u64,
    /// 全タイル合計のメッシュ頂点数
    pub vertices: u64,
    /// 全タイル合計の三角形数
    pub triangles: u64,
    /// 全タイル合計の点数
    pub points: u64,
}

/// 書き出した 3D Tiles 1.1 タイルセットの結果。
#[derive(Clone, Debug, PartialEq)]
pub struct Tiles3dOutput {
    /// `tileset.json` の UTF-8 バイト列
    pub tileset_json: Vec<u8>,
    /// コンテンツタイル（`.glb`）の一覧（決定的な順）
    pub tiles: Vec<Tiles3dTile>,
    /// 出力座標空間
    pub coordinate_mode: Tiles3dCoordinateMode,
    /// 空間分割方式
    pub partition: Tiles3dPartition,
    /// 境界体積の種類
    pub bounding_volume: Tiles3dBoundingVolume,
    /// 根タイルの 4×4 列優先変換行列（16 要素）
    pub root_transform: [f64; 16],
    /// 根タイル局所座標（Z 上・メートル）の範囲。空なら `None`
    pub extent: Option<Bounds>,
    /// WGS 84 領域 `[west, south, east, north, min_height, max_height]`。ECEF で非空時のみ `Some`
    pub region: Option<[f64; 6]>,
    /// 件数
    pub counts: Tiles3dCounts,
}

/// 点群の 3D Tiles 1.1 書き出し用入力（東・北・高さはメートル、`f64`）。
#[derive(Clone, Copy, Debug)]
pub struct Tiles3dPointsInput<'a> {
    /// 東の座標（m）
    pub easting: &'a [f64],
    /// 北の座標（m）
    pub northing: &'a [f64],
    /// 高さ（m）
    pub height: &'a [f64],
    /// 選択する点の添字。`None` なら全点
    pub indices: Option<&'a [u32]>,
    /// 16 ビット RGB 色
    pub color: Option<&'a [[u16; 3]]>,
    /// 強度
    pub intensity: Option<&'a [u16]>,
    /// 分類
    pub classification: Option<&'a [u8]>,
}

fn validate_options(options: &Tiles3dOptions<'_>) -> Result<(), Error> {
    if !options.unit_scale.is_finite() || options.unit_scale <= 0.0 {
        return Err(Error::Invalid("unit_scale"));
    }
    if options.max_depth > 16 || options.max_tiles == 0 || options.max_tiles > 4096 {
        return Err(Error::Invalid("tile_limits"));
    }
    if options.max_triangles_per_tile == 0 || options.max_points_per_tile == 0 {
        return Err(Error::Invalid("tile_limits"));
    }
    if matches!(options.georef, Tiles3dGeoref::Local)
        && options.bounding_volume == Tiles3dBoundingVolume::Region
    {
        return Err(Error::Invalid("bounding_volume"));
    }
    if let Tiles3dGeoref::Ecef {
        height: Tiles3dHeightTransform::ConstantOffset(offset),
        ..
    } = options.georef
        && !offset.is_finite()
    {
        return Err(Error::Invalid("geoid_offset"));
    }
    Ok(())
}

/// 1 点（メートル、Z 上）を WGS 84 ECEF へ変換する。
fn point_to_ecef(
    p_m: [f64; 3],
    source: Tiles3dSourceCrs,
    height_tx: Tiles3dHeightTransform<'_>,
    cx: &mut Cx,
) -> Result<EcefPoint, Error> {
    if !p_m.iter().all(|v| v.is_finite()) {
        return Err(Error::Invalid("coordinate"));
    }
    match source {
        Tiles3dSourceCrs::Enu { origin } => {
            // ENU 入力はすでに楕円体高またはオフセット適用済みで渡すか、ここで高さを補正する。
            let base_ecef = enu_to_ecef(origin, p_m).ok_or(Error::Invalid("coordinate"))?;
            match height_tx {
                Tiles3dHeightTransform::Ellipsoidal
                | Tiles3dHeightTransform::OrthometricUnadjusted => Ok(base_ecef),
                Tiles3dHeightTransform::ConstantOffset(offset) => {
                    let mut geo =
                        ecef_to_geodetic(base_ecef).ok_or(Error::Invalid("coordinate"))?;
                    geo.height += offset;
                    geodetic_to_ecef(geo).ok_or(Error::Invalid("coordinate"))
                }
                Tiles3dHeightTransform::GeoidGrid(grid) => {
                    let mut geo =
                        ecef_to_geodetic(base_ecef).ok_or(Error::Invalid("coordinate"))?;
                    let Some(und) = grid.interpolate(geo.point) else {
                        cx.report(Diagnostic::new(codes::TILES3D_GEOID_MISSING));
                        return Err(Error::Invalid("geoid_missing"));
                    };
                    geo.height += und.value;
                    geodetic_to_ecef(geo).ok_or(Error::Invalid("coordinate"))
                }
            }
        }
        Tiles3dSourceCrs::Plane { zone, map } => {
            let (easting, northing, height) = apply_optional_map(p_m, map)?;
            let geo: GeoPoint = to_geographic(zone, MapPoint { northing, easting })
                .ok_or(Error::Invalid("projection"))?
                .point;
            let h_ellip = resolve_height(geo, height, height_tx, cx)?;
            geodetic_to_ecef(GeodeticPosition {
                point: geo,
                height: h_ellip,
            })
            .ok_or(Error::Invalid("coordinate"))
        }
        Tiles3dSourceCrs::Utm { utm, map } => {
            let (easting, northing, height) = apply_optional_map(p_m, map)?;
            let geo: GeoPoint = utm_to_geographic(utm, MapPoint { northing, easting })
                .ok_or(Error::Invalid("projection"))?
                .point;
            let h_ellip = resolve_height(geo, height, height_tx, cx)?;
            geodetic_to_ecef(GeodeticPosition {
                point: geo,
                height: h_ellip,
            })
            .ok_or(Error::Invalid("coordinate"))
        }
    }
}

fn apply_optional_map(p_m: [f64; 3], map: Option<MapConversion>) -> Result<(f64, f64, f64), Error> {
    if let Some(conv) = map {
        let mapped = conv
            .to_map(ProjectPoint {
                x: p_m[0],
                y: p_m[1],
                z: p_m[2],
            })
            .ok_or(Error::Invalid("map"))?;
        Ok((mapped.point.easting, mapped.point.northing, mapped.height))
    } else {
        Ok((p_m[0], p_m[1], p_m[2]))
    }
}

fn resolve_height(
    geo: GeoPoint,
    height: f64,
    height_tx: Tiles3dHeightTransform<'_>,
    cx: &mut Cx,
) -> Result<f64, Error> {
    if !height.is_finite() {
        return Err(Error::Invalid("coordinate"));
    }
    let out = match height_tx {
        Tiles3dHeightTransform::Ellipsoidal | Tiles3dHeightTransform::OrthometricUnadjusted => {
            height
        }
        Tiles3dHeightTransform::ConstantOffset(offset) => height + offset,
        Tiles3dHeightTransform::GeoidGrid(grid) => {
            let Some(und) = grid.interpolate(geo) else {
                cx.report(Diagnostic::new(codes::TILES3D_GEOID_MISSING));
                return Err(Error::Invalid("geoid_missing"));
            };
            height + und.value
        }
    };
    if !out.is_finite() {
        return Err(Error::Invalid("coordinate"));
    }
    Ok(out)
}

fn report_georef_diagnostics(georef: Tiles3dGeoref<'_>, cx: &mut Cx) {
    match georef {
        Tiles3dGeoref::Local => {
            cx.report(Diagnostic::new(codes::TILES3D_CRS_ASSUMED).with("mode", "local"));
        }
        Tiles3dGeoref::Ecef { height, .. } => match height {
            Tiles3dHeightTransform::OrthometricUnadjusted => {
                cx.report(
                    Diagnostic::new(codes::TILES3D_HEIGHT_APPROXIMATED)
                        .with("reason", "orthometric_without_geoid"),
                );
            }
            Tiles3dHeightTransform::ConstantOffset(_) => {
                cx.report(
                    Diagnostic::new(codes::TILES3D_HEIGHT_APPROXIMATED)
                        .with("reason", "constant_geoid_offset"),
                );
            }
            Tiles3dHeightTransform::Ellipsoidal | Tiles3dHeightTransform::GeoidGrid(_) => {}
        },
    }
}

/// 3D シーン [`Data`]（メッシュ）から OGC 3D Tiles 1.1 のタイルセットを書き出す。
pub fn export_tiles3d_mesh(
    data: &Data,
    options: Tiles3dOptions<'_>,
    cx: &mut Cx,
) -> Result<Tiles3dOutput, Error> {
    cx.check(Kind::Work, 1)?;
    validate_options(&options)?;
    validate_data(data, options.unit_scale, cx)?;

    let coordinate_mode = match options.georef {
        Tiles3dGeoref::Ecef { .. } => Tiles3dCoordinateMode::Ecef,
        Tiles3dGeoref::Local => Tiles3dCoordinateMode::Local,
    };

    // 1. 入力メッシュの全三角形をメートル（プロジェクト / 地図空間、f64）で展開する。
    struct RawTri {
        element_index: u32,
        color_index: u32,
        positions_m: [[f64; 3]; 3],
    }

    let mut raw_tris: Vec<RawTri> = Vec::new();
    for (ci, chunk) in data.chunks.iter().enumerate() {
        let begin = chunk.instances as usize;
        let end = data
            .chunks
            .get(ci + 1)
            .map_or(data.instances.len(), |next| next.instances as usize);
        let chunk_origin_m = [
            chunk.origin[0] * options.unit_scale,
            chunk.origin[1] * options.unit_scale,
            chunk.origin[2] * options.unit_scale,
        ];
        if !chunk_origin_m.iter().all(|v| v.is_finite()) {
            return Err(Error::Invalid("coordinate"));
        }
        for inst_idx in begin..end {
            cx.check(Kind::Work, 1)?;
            let inst = data
                .instances
                .get(inst_idx)
                .ok_or(Error::Invalid("instance"))?;
            let mesh = data
                .meshes
                .get(inst.mesh as usize)
                .ok_or(Error::Invalid("mesh"))?;
            if mesh.triangles.is_empty() {
                continue;
            }
            let m = inst.transform.map(f64::from);
            let flip = determinant_3x3(m) < 0.0;
            for &[a, b, c] in &mesh.triangles {
                cx.check(Kind::Work, 1)?;
                cx.check(Kind::Segments, 1)?;
                let [i0, i1, i2] = if flip { [a, c, b] } else { [a, b, c] };
                let v0 = *mesh
                    .vertices
                    .get(i0 as usize)
                    .ok_or(Error::Invalid("vertex_reference"))?;
                let v1 = *mesh
                    .vertices
                    .get(i1 as usize)
                    .ok_or(Error::Invalid("vertex_reference"))?;
                let v2 = *mesh
                    .vertices
                    .get(i2 as usize)
                    .ok_or(Error::Invalid("vertex_reference"))?;
                let p0 = apply_transform_rel(m, v0, options.unit_scale, chunk_origin_m)?;
                let p1 = apply_transform_rel(m, v1, options.unit_scale, chunk_origin_m)?;
                let p2 = apply_transform_rel(m, v2, options.unit_scale, chunk_origin_m)?;
                reserve(&mut raw_tris, 1, 80, cx)?;
                raw_tris.push(RawTri {
                    element_index: inst.element,
                    color_index: inst.color,
                    positions_m: [p0, p1, p2],
                });
            }
        }
    }

    report_georef_diagnostics(options.georef, cx);

    if raw_tris.is_empty() {
        let built = empty_tree(IDENTITY_4X4, options.bounding_volume);
        let tileset_json = write_tileset_json(
            &built.root,
            built.tileset_geometric_error,
            coordinate_mode,
            options.partition,
            cx,
        )?;
        return Ok(Tiles3dOutput {
            tileset_json,
            tiles: built.tiles,
            coordinate_mode,
            partition: options.partition,
            bounding_volume: options.bounding_volume,
            root_transform: IDENTITY_4X4,
            extent: built.extent,
            region: built.region,
            counts: built.counts,
        });
    }

    // 2. ECEF 変換と根 ENU 座標系（または局所座標系）の決定。
    let (enu_tris, root_transform, enu_origin) = match options.georef {
        Tiles3dGeoref::Ecef { source, height } => {
            let mut ecef_tris: Vec<(u32, u32, [EcefPoint; 3])> = Vec::new();
            reserve(&mut ecef_tris, raw_tris.len(), 80, cx)?;
            let mut ecef_bounds: Option<Bounds> = None;
            for rt in &raw_tris {
                cx.check(Kind::Work, 3)?;
                let e0 = point_to_ecef(rt.positions_m[0], source, height, cx)?;
                let e1 = point_to_ecef(rt.positions_m[1], source, height, cx)?;
                let e2 = point_to_ecef(rt.positions_m[2], source, height, cx)?;
                union(&mut ecef_bounds, [e0.to_array(), e0.to_array()]);
                union(&mut ecef_bounds, [e1.to_array(), e1.to_array()]);
                union(&mut ecef_bounds, [e2.to_array(), e2.to_array()]);
                ecef_tris.push((rt.element_index, rt.color_index, [e0, e1, e2]));
            }
            let [lo, hi] = ecef_bounds.ok_or(Error::Invalid("bounds"))?;
            let center_ecef = EcefPoint {
                x: lo[0] * 0.5 + hi[0] * 0.5,
                y: lo[1] * 0.5 + hi[1] * 0.5,
                z: lo[2] * 0.5 + hi[2] * 0.5,
            };
            let origin = ecef_to_geodetic(center_ecef).ok_or(Error::Invalid("coordinate"))?;
            let root_m = enu_to_ecef_matrix(origin).ok_or(Error::Invalid("coordinate"))?;
            let mut out_tris = Vec::new();
            reserve(&mut out_tris, ecef_tris.len(), 80, cx)?;
            for (elem, color, [e0, e1, e2]) in ecef_tris {
                cx.check(Kind::Work, 3)?;
                let p0 = ecef_to_enu(origin, e0).ok_or(Error::Invalid("coordinate"))?;
                let p1 = ecef_to_enu(origin, e1).ok_or(Error::Invalid("coordinate"))?;
                let p2 = ecef_to_enu(origin, e2).ok_or(Error::Invalid("coordinate"))?;
                out_tris.push(EnuTriangle {
                    element_index: elem,
                    color_index: color,
                    positions: [p0, p1, p2],
                });
            }
            (out_tris, root_m, Some(origin))
        }
        Tiles3dGeoref::Local => {
            let mut raw_bounds: Option<Bounds> = None;
            for rt in &raw_tris {
                cx.check(Kind::Work, 1)?;
                for p in rt.positions_m {
                    union(&mut raw_bounds, [p, p]);
                }
            }
            let [lo, hi] = raw_bounds.ok_or(Error::Invalid("bounds"))?;
            let max_abs = lo
                .into_iter()
                .chain(hi)
                .map(f64::abs)
                .fold(0.0_f64, f64::max);
            let shift = if max_abs > LOCAL_SHIFT_THRESHOLD_M {
                [
                    clean_f64(lo[0] * 0.5 + hi[0] * 0.5),
                    clean_f64(lo[1] * 0.5 + hi[1] * 0.5),
                    clean_f64(lo[2] * 0.5 + hi[2] * 0.5),
                ]
            } else {
                [0.0, 0.0, 0.0]
            };
            let root_m = [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, shift[0], shift[1],
                shift[2], 1.0,
            ];
            let mut out_tris = Vec::new();
            reserve(&mut out_tris, raw_tris.len(), 80, cx)?;
            for rt in raw_tris {
                cx.check(Kind::Work, 1)?;
                let s = |p: [f64; 3]| [p[0] - shift[0], p[1] - shift[1], p[2] - shift[2]];
                out_tris.push(EnuTriangle {
                    element_index: rt.element_index,
                    color_index: rt.color_index,
                    positions: [
                        s(rt.positions_m[0]),
                        s(rt.positions_m[1]),
                        s(rt.positions_m[2]),
                    ],
                });
            }
            (out_tris, root_m, None)
        }
    };

    let built = build_mesh_tiles(
        &enu_tris,
        &data.elements,
        &data.colors,
        root_transform,
        enu_origin,
        options.bounding_volume,
        PartitionConfig {
            partition: options.partition,
            max_depth: options.max_depth,
            max_tiles: options.max_tiles,
            max_items_per_tile: options.max_triangles_per_tile,
        },
        options.include_metadata,
        cx,
    )?;

    let tileset_json = write_tileset_json(
        &built.root,
        built.tileset_geometric_error,
        coordinate_mode,
        options.partition,
        cx,
    )?;

    Ok(Tiles3dOutput {
        tileset_json,
        tiles: built.tiles,
        coordinate_mode,
        partition: options.partition,
        bounding_volume: options.bounding_volume,
        root_transform,
        extent: built.extent,
        region: built.region,
        counts: built.counts,
    })
}

/// 点群（`f64` メートル）から OGC 3D Tiles 1.1 のタイルセット（`POINTS` GLB 群）を書き出す。
pub fn export_tiles3d_points(
    input: Tiles3dPointsInput<'_>,
    options: Tiles3dOptions<'_>,
    cx: &mut Cx,
) -> Result<Tiles3dOutput, Error> {
    cx.check(Kind::Work, 1)?;
    validate_options(&options)?;

    let n = input.easting.len();
    if input.northing.len() != n
        || input.height.len() != n
        || input.color.is_some_and(|c| c.len() != n)
        || input.intensity.is_some_and(|i| i.len() != n)
        || input.classification.is_some_and(|c| c.len() != n)
    {
        return Err(Error::Invalid("point_columns"));
    }

    let coordinate_mode = match options.georef {
        Tiles3dGeoref::Ecef { .. } => Tiles3dCoordinateMode::Ecef,
        Tiles3dGeoref::Local => Tiles3dCoordinateMode::Local,
    };

    report_georef_diagnostics(options.georef, cx);

    let selected_len = input.indices.map_or(n, |ids| ids.len());
    if selected_len == 0 {
        let built = empty_tree(IDENTITY_4X4, options.bounding_volume);
        let tileset_json = write_tileset_json(
            &built.root,
            built.tileset_geometric_error,
            coordinate_mode,
            options.partition,
            cx,
        )?;
        return Ok(Tiles3dOutput {
            tileset_json,
            tiles: built.tiles,
            coordinate_mode,
            partition: options.partition,
            bounding_volume: options.bounding_volume,
            root_transform: IDENTITY_4X4,
            extent: built.extent,
            region: built.region,
            counts: built.counts,
        });
    }

    struct RawPoint {
        position: [f64; 3],
        color: Option<[u16; 3]>,
        intensity: Option<u16>,
        classification: Option<u8>,
    }

    struct EcefPointWithAttrs {
        ecef: EcefPoint,
        color: Option<[u16; 3]>,
        intensity: Option<u16>,
        classification: Option<u8>,
    }

    let get_point = |idx: usize| -> Result<RawPoint, Error> {
        let e = *input
            .easting
            .get(idx)
            .ok_or(Error::Invalid("point_reference"))?;
        let no = *input
            .northing
            .get(idx)
            .ok_or(Error::Invalid("point_reference"))?;
        let h = *input
            .height
            .get(idx)
            .ok_or(Error::Invalid("point_reference"))?;
        let p = [
            e * options.unit_scale,
            no * options.unit_scale,
            h * options.unit_scale,
        ];
        if !p.iter().all(|v| v.is_finite()) {
            return Err(Error::Invalid("coordinate"));
        }
        let color = input
            .color
            .map(|c| c.get(idx).copied().ok_or(Error::Invalid("point_reference")))
            .transpose()?;
        let intensity = input
            .intensity
            .map(|i| i.get(idx).copied().ok_or(Error::Invalid("point_reference")))
            .transpose()?;
        let classification = input
            .classification
            .map(|c| c.get(idx).copied().ok_or(Error::Invalid("point_reference")))
            .transpose()?;
        Ok(RawPoint {
            position: p,
            color,
            intensity,
            classification,
        })
    };

    let mut raw_points: Vec<RawPoint> = Vec::new();
    reserve(&mut raw_points, selected_len, 40, cx)?;
    if let Some(indices) = input.indices {
        for &raw_idx in indices {
            cx.check(Kind::Work, 1)?;
            raw_points.push(get_point(raw_idx as usize)?);
        }
    } else {
        for idx in 0..n {
            cx.check(Kind::Work, 1)?;
            raw_points.push(get_point(idx)?);
        }
    }

    let (enu_points, root_transform, enu_origin) = match options.georef {
        Tiles3dGeoref::Ecef { source, height } => {
            let mut ecef_pts: Vec<EcefPointWithAttrs> = Vec::new();
            reserve(&mut ecef_pts, raw_points.len(), 40, cx)?;
            let mut ecef_bounds: Option<Bounds> = None;
            for rp in raw_points {
                cx.check(Kind::Work, 1)?;
                let ecef = point_to_ecef(rp.position, source, height, cx)?;
                union(&mut ecef_bounds, [ecef.to_array(), ecef.to_array()]);
                ecef_pts.push(EcefPointWithAttrs {
                    ecef,
                    color: rp.color,
                    intensity: rp.intensity,
                    classification: rp.classification,
                });
            }
            let [lo, hi] = ecef_bounds.ok_or(Error::Invalid("bounds"))?;
            let center_ecef = EcefPoint {
                x: lo[0] * 0.5 + hi[0] * 0.5,
                y: lo[1] * 0.5 + hi[1] * 0.5,
                z: lo[2] * 0.5 + hi[2] * 0.5,
            };
            let origin = ecef_to_geodetic(center_ecef).ok_or(Error::Invalid("coordinate"))?;
            let root_m = enu_to_ecef_matrix(origin).ok_or(Error::Invalid("coordinate"))?;
            let mut out_pts = Vec::new();
            reserve(&mut out_pts, ecef_pts.len(), 40, cx)?;
            for ep in ecef_pts {
                cx.check(Kind::Work, 1)?;
                let pos = ecef_to_enu(origin, ep.ecef).ok_or(Error::Invalid("coordinate"))?;
                out_pts.push(EnuPoint {
                    position: pos,
                    color: ep.color,
                    intensity: ep.intensity,
                    classification: ep.classification,
                });
            }
            (out_pts, root_m, Some(origin))
        }
        Tiles3dGeoref::Local => {
            let mut raw_bounds: Option<Bounds> = None;
            for rp in &raw_points {
                cx.check(Kind::Work, 1)?;
                union(&mut raw_bounds, [rp.position, rp.position]);
            }
            let [lo, hi] = raw_bounds.ok_or(Error::Invalid("bounds"))?;
            let max_abs = lo
                .into_iter()
                .chain(hi)
                .map(f64::abs)
                .fold(0.0_f64, f64::max);
            let shift = if max_abs > LOCAL_SHIFT_THRESHOLD_M {
                [
                    clean_f64(lo[0] * 0.5 + hi[0] * 0.5),
                    clean_f64(lo[1] * 0.5 + hi[1] * 0.5),
                    clean_f64(lo[2] * 0.5 + hi[2] * 0.5),
                ]
            } else {
                [0.0, 0.0, 0.0]
            };
            let root_m = [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, shift[0], shift[1],
                shift[2], 1.0,
            ];
            let mut out_pts = Vec::new();
            reserve(&mut out_pts, raw_points.len(), 40, cx)?;
            for rp in raw_points {
                cx.check(Kind::Work, 1)?;
                out_pts.push(EnuPoint {
                    position: [
                        rp.position[0] - shift[0],
                        rp.position[1] - shift[1],
                        rp.position[2] - shift[2],
                    ],
                    color: rp.color,
                    intensity: rp.intensity,
                    classification: rp.classification,
                });
            }
            (out_pts, root_m, None)
        }
    };

    let built = build_point_tiles(
        &enu_points,
        input.color.is_some(),
        input.intensity.is_some(),
        input.classification.is_some(),
        root_transform,
        enu_origin,
        options.bounding_volume,
        PartitionConfig {
            partition: options.partition,
            max_depth: options.max_depth,
            max_tiles: options.max_tiles,
            max_items_per_tile: options.max_points_per_tile,
        },
        options.include_metadata,
        cx,
    )?;

    let tileset_json = write_tileset_json(
        &built.root,
        built.tileset_geometric_error,
        coordinate_mode,
        options.partition,
        cx,
    )?;

    Ok(Tiles3dOutput {
        tileset_json,
        tiles: built.tiles,
        coordinate_mode,
        partition: options.partition,
        bounding_volume: options.bounding_volume,
        root_transform,
        extent: built.extent,
        region: built.region,
        counts: built.counts,
    })
}

/// ZMS3 のバイト列を検査して読み、3D Tiles 1.1 のタイルセットを書き出す（fuzz および直接利用向け）。
pub fn export_tiles3d_zms3(
    bytes: &[u8],
    options: Tiles3dOptions<'_>,
    cx: &mut Cx,
) -> Result<Tiles3dOutput, Error> {
    let reader = crate::read(bytes, cx)?;
    let data = reader_to_data(&reader, cx)?;
    export_tiles3d_mesh(&data, options, cx)
}
