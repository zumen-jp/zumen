//! 決定的な四分木・八分木空間分割と、ボトムアップの境界体積・`geometricError` 構築。

use core::f64::consts::PI;

use crate::building::{Bounds, reserve, union};
use crate::export::geometry::clean_f64;
use crate::export::tiles3d::glb_tile::{
    EncodedGlbTile, EnuPoint, EnuTriangle, encode_mesh_tile, encode_points_tile,
};
use crate::export::tiles3d::tileset_json::{TileBoundingVolume, TileNode};
use crate::export::tiles3d::{Tiles3dBoundingVolume, Tiles3dCounts, Tiles3dPartition, Tiles3dTile};
use crate::{Color, Element, Error};
use zumen_base::{Cx, Kind};
use zumen_crs::{EcefPoint, GeodeticPosition, ecef_to_geodetic, enu_to_ecef};

const IDENTITY_4X4: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, // col 0
    0.0, 1.0, 0.0, 0.0, // col 1
    0.0, 0.0, 1.0, 0.0, // col 2
    0.0, 0.0, 0.0, 1.0, // col 3
];

/// 退化した薄い箱や単一点で 0 軸にならない最小の半辺長（メートル）。
const MIN_HALF_EXTENT_M: f64 = 1e-3;
/// 境界箱と子領域の包含を丸め誤差に対して保つ微小余白（メートル）。
const BOX_EPSILON_M: f64 = 1e-4;
/// 経緯度領域（ラジアン）の微小余白。
const REGION_RAD_EPS: f64 = 1e-9;

fn translation_matrix(t: [f64; 3]) -> [f64; 16] {
    [
        1.0,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
        0.0,
        clean_f64(t[0]),
        clean_f64(t[1]),
        clean_f64(t[2]),
        1.0,
    ]
}

fn is_identity(m: [f64; 16]) -> bool {
    m.iter()
        .zip(IDENTITY_4X4)
        .all(|(a, b)| clean_f64(*a).to_bits() == b.to_bits())
}

fn box_from_bounds([lo, hi]: Bounds) -> [f64; 12] {
    let cx = clean_f64(lo[0] * 0.5 + hi[0] * 0.5);
    let cy = clean_f64(lo[1] * 0.5 + hi[1] * 0.5);
    let cz = clean_f64(lo[2] * 0.5 + hi[2] * 0.5);
    let hx = clean_f64(((hi[0] - lo[0]) * 0.5 + BOX_EPSILON_M).max(MIN_HALF_EXTENT_M));
    let hy = clean_f64(((hi[1] - lo[1]) * 0.5 + BOX_EPSILON_M).max(MIN_HALF_EXTENT_M));
    let hz = clean_f64(((hi[2] - lo[2]) * 0.5 + BOX_EPSILON_M).max(MIN_HALF_EXTENT_M));
    [cx, cy, cz, hx, 0.0, 0.0, 0.0, hy, 0.0, 0.0, 0.0, hz]
}

fn padded_world_bounds(center: [f64; 3], [lo, hi]: Bounds) -> Bounds {
    let bx = box_from_bounds([lo, hi]);
    let c = [center[0] + bx[0], center[1] + bx[1], center[2] + bx[2]];
    let h = [bx[3], bx[7], bx[11]];
    [
        [c[0] - h[0], c[1] - h[1], c[2] - h[2]],
        [c[0] + h[0], c[1] + h[1], c[2] + h[2]],
    ]
}

fn diagonal([lo, hi]: Bounds) -> f64 {
    let dx = hi[0] - lo[0];
    let dy = hi[1] - lo[1];
    let dz = hi[2] - lo[2];
    libm::sqrt(dx * dx + dy * dy + dz * dz)
}

fn region_from_enu_points(
    enu_origin: GeodeticPosition,
    tile_center_enu: [f64; 3],
    local_z_up_points: &[[f64; 3]],
    cx: &mut Cx,
) -> Result<Option<[f64; 6]>, Error> {
    if local_z_up_points.is_empty() {
        return Ok(None);
    }
    let mut west = f64::INFINITY;
    let mut south = f64::INFINITY;
    let mut east = f64::NEG_INFINITY;
    let mut north = f64::NEG_INFINITY;
    let mut min_h = f64::INFINITY;
    let mut max_h = f64::NEG_INFINITY;

    for &local in local_z_up_points {
        cx.check(Kind::Work, 1)?;
        let enu = [
            tile_center_enu[0] + local[0],
            tile_center_enu[1] + local[1],
            tile_center_enu[2] + local[2],
        ];
        let ecef: EcefPoint = enu_to_ecef(enu_origin, enu).ok_or(Error::Invalid("coordinate"))?;
        let geo = ecef_to_geodetic(ecef).ok_or(Error::Invalid("coordinate"))?;
        let lat_rad = geo.point.latitude * (PI / 180.0);
        let lon_rad = geo.point.longitude * (PI / 180.0);
        west = west.min(lon_rad);
        east = east.max(lon_rad);
        south = south.min(lat_rad);
        north = north.max(lat_rad);
        min_h = min_h.min(geo.height);
        max_h = max_h.max(geo.height);
    }

    let west = (west - REGION_RAD_EPS).max(-PI);
    let east = (east + REGION_RAD_EPS).min(PI);
    let south = (south - REGION_RAD_EPS).max(-PI / 2.0);
    let north = (north + REGION_RAD_EPS).min(PI / 2.0);
    let (west, east) = if west >= east {
        (
            (west - REGION_RAD_EPS).max(-PI),
            (east + REGION_RAD_EPS).min(PI),
        )
    } else {
        (west, east)
    };
    let (south, north) = if south >= north {
        (
            (south - REGION_RAD_EPS).max(-PI / 2.0),
            (north + REGION_RAD_EPS).min(PI / 2.0),
        )
    } else {
        (south, north)
    };
    let min_h = min_h - MIN_HALF_EXTENT_M;
    let max_h = max_h + MIN_HALF_EXTENT_M;
    Ok(Some([
        clean_f64(west),
        clean_f64(south),
        clean_f64(east),
        clean_f64(north),
        clean_f64(min_h),
        clean_f64(max_h),
    ]))
}

fn union_region(acc: &mut Option<[f64; 6]>, next: [f64; 6]) {
    match acc {
        None => *acc = Some(next),
        Some(r) => {
            r[0] = r[0].min(next[0]);
            r[1] = r[1].min(next[1]);
            r[2] = r[2].max(next[2]);
            r[3] = r[3].max(next[3]);
            r[4] = r[4].min(next[4]);
            r[5] = r[5].max(next[5]);
        }
    }
}

/// 分割中の空間木ノード（インデックスで管理し、再帰スタックを浅く保つ）。
struct PartitionNode {
    depth: u32,
    path: Vec<u8>,
    bounds: Bounds,
    /// このノードに属するアイテムの添字一覧（葉のときのみ非空）
    items: Vec<usize>,
    /// 子ノードの番号（内部ノードのときのみ非空）
    children: Vec<usize>,
}

/// 空間分割の設定。
#[derive(Clone, Copy, Debug)]
pub(super) struct PartitionConfig {
    pub partition: Tiles3dPartition,
    pub max_depth: u32,
    pub max_tiles: u32,
    pub max_items_per_tile: u32,
}

/// 重心と重み（三角形数や点数）を持つ分割対象の配列を、最良優先で決定的に分割する。
///
/// 常に `leaf_count <= config.max_tiles` かつ `depth <= config.max_depth` を満たし、
/// 単一子への退化分割は行わない。
fn build_partition_tree(
    centroids: &[[f64; 3]],
    weights: &[u64],
    config: PartitionConfig,
    cx: &mut Cx,
) -> Result<Vec<PartitionNode>, Error> {
    if centroids.is_empty() {
        return Ok(Vec::new());
    }
    let mut root_bounds: Option<Bounds> = None;
    for &c in centroids {
        cx.check(Kind::Work, 1)?;
        union(&mut root_bounds, [c, c]);
    }
    let Some(root_bounds) = root_bounds else {
        return Ok(Vec::new());
    };

    let mut all_items = Vec::new();
    reserve(&mut all_items, centroids.len(), 8, cx)?;
    all_items.extend(0..centroids.len());

    let mut nodes = vec![PartitionNode {
        depth: 0,
        path: Vec::new(),
        bounds: root_bounds,
        items: all_items,
        children: Vec::new(),
    }];
    let mut leaf_count = 1usize;
    let max_tiles = config.max_tiles.max(1) as usize;
    let max_weight = u64::from(config.max_items_per_tile.max(1));

    // 分割不能と分かった葉は再候補にしない。
    let mut unsplittable: Vec<bool> = vec![false];

    loop {
        cx.check(Kind::Work, 1)?;
        // 最大重み（同率なら浅い深さ・辞書順最小パス）の分割候補葉を選ぶ。
        let mut best: Option<(usize, u64)> = None;
        for (idx, node) in nodes.iter().enumerate() {
            if !node.children.is_empty()
                || unsplittable.get(idx).copied().unwrap_or(true)
                || node.depth >= config.max_depth
                || node.items.len() < 2
            {
                continue;
            }
            let total_w: u64 = node
                .items
                .iter()
                .map(|&i| weights.get(i).copied().unwrap_or(1))
                .fold(0, u64::saturating_add);
            if total_w <= max_weight {
                continue;
            }
            let better = match best {
                None => true,
                Some((b_idx, b_w)) => {
                    let b_node = nodes.get(b_idx);
                    total_w > b_w
                        || (total_w == b_w
                            && b_node
                                .is_some_and(|bn| (node.depth, &node.path) < (bn.depth, &bn.path)))
                }
            };
            if better {
                best = Some((idx, total_w));
            }
        }
        let Some((target_idx, _)) = best else {
            break;
        };

        let (depth, path, bounds, items_snapshot) = {
            let Some(node) = nodes.get(target_idx) else {
                break;
            };
            (
                node.depth,
                node.path.clone(),
                node.bounds,
                node.items.clone(),
            )
        };
        let mid = [
            bounds[0][0] * 0.5 + bounds[1][0] * 0.5,
            bounds[0][1] * 0.5 + bounds[1][1] * 0.5,
            bounds[0][2] * 0.5 + bounds[1][2] * 0.5,
        ];
        let bucket_count = match config.partition {
            Tiles3dPartition::Quadtree => 4usize,
            Tiles3dPartition::Octree => 8usize,
        };
        let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); bucket_count];
        let mut bucket_bounds: Vec<Option<Bounds>> = vec![None; bucket_count];

        for item_idx in items_snapshot {
            cx.check(Kind::Work, 1)?;
            let c = centroids
                .get(item_idx)
                .copied()
                .ok_or(Error::Invalid("size"))?;
            let ix = usize::from(c[0] >= mid[0]);
            let iy = usize::from(c[1] >= mid[1]);
            let slot = match config.partition {
                Tiles3dPartition::Quadtree => (iy << 1) | ix,
                Tiles3dPartition::Octree => {
                    let iz = usize::from(c[2] >= mid[2]);
                    (iz << 2) | (iy << 1) | ix
                }
            };
            if let (Some(bucket), Some(bb)) = (buckets.get_mut(slot), bucket_bounds.get_mut(slot)) {
                reserve(bucket, 1, 8, cx)?;
                bucket.push(item_idx);
                union(bb, [c, c]);
            }
        }

        let non_empty = buckets.iter().filter(|b| !b.is_empty()).count();
        if non_empty < 2 || leaf_count - 1 + non_empty > max_tiles {
            if let Some(flag) = unsplittable.get_mut(target_idx) {
                *flag = true;
            }
            continue;
        }

        let mut child_indices = Vec::new();
        reserve(&mut child_indices, non_empty, 8, cx)?;
        for (slot, (bucket, bb)) in buckets.into_iter().zip(bucket_bounds).enumerate() {
            if bucket.is_empty() {
                continue;
            }
            let Some(cb) = bb else {
                continue;
            };
            let mut child_path = Vec::new();
            reserve(&mut child_path, path.len() + 1, 1, cx)?;
            child_path.extend_from_slice(&path);
            child_path.push(slot as u8);
            let child_idx = nodes.len();
            reserve(&mut nodes, 1, 128, cx)?;
            reserve(&mut unsplittable, 1, 1, cx)?;
            nodes.push(PartitionNode {
                depth: depth + 1,
                path: child_path,
                bounds: cb,
                items: bucket,
                children: Vec::new(),
            });
            unsplittable.push(false);
            child_indices.push(child_idx);
        }
        if let Some(parent) = nodes.get_mut(target_idx) {
            parent.items.clear();
            parent.children = child_indices;
        }
        leaf_count = leaf_count - 1 + non_empty;
    }

    Ok(nodes)
}

fn tile_uri(path: &[u8]) -> String {
    if path.is_empty() {
        return "tiles/r.glb".to_owned();
    }
    let mut uri = String::from("tiles/r");
    for &step in path {
        uri.push('_');
        uri.push(char::from(b'0' + step));
    }
    uri.push_str(".glb");
    uri
}

/// 空間分割と全タイル GLB の生成結果。
pub(super) struct BuiltTilesetTree {
    pub root: TileNode,
    pub tileset_geometric_error: f64,
    pub tiles: Vec<Tiles3dTile>,
    pub extent: Option<Bounds>,
    pub region: Option<[f64; 6]>,
    pub counts: Tiles3dCounts,
}

/// 空のシーン用の有効な 3D Tiles 1.1 タイル木を作る。
pub(super) fn empty_tree(
    root_transform: [f64; 16],
    bounding_volume: Tiles3dBoundingVolume,
) -> BuiltTilesetTree {
    let bv = match bounding_volume {
        Tiles3dBoundingVolume::Box => TileBoundingVolume::Box([
            0.0,
            0.0,
            0.0,
            MIN_HALF_EXTENT_M,
            0.0,
            0.0,
            0.0,
            MIN_HALF_EXTENT_M,
            0.0,
            0.0,
            0.0,
            MIN_HALF_EXTENT_M,
        ]),
        Tiles3dBoundingVolume::Region => TileBoundingVolume::Region([
            0.0,
            0.0,
            REGION_RAD_EPS * 100.0,
            REGION_RAD_EPS * 100.0,
            0.0,
            MIN_HALF_EXTENT_M,
        ]),
    };
    BuiltTilesetTree {
        root: TileNode {
            transform: (!is_identity(root_transform)).then_some(root_transform),
            bounding_volume: bv,
            geometric_error: 0.0,
            refine: Some("REPLACE"),
            content_uri: None,
            children: Vec::new(),
        },
        tileset_geometric_error: 0.0,
        tiles: Vec::new(),
        extent: None,
        region: None,
        counts: Tiles3dCounts::default(),
    }
}

/// 三角形群を空間分割してタイル木と GLB タイル群を生成する。
#[allow(clippy::too_many_arguments)]
pub(super) fn build_mesh_tiles(
    triangles: &[EnuTriangle],
    elements: &[Element],
    colors: &[Color],
    root_transform: [f64; 16],
    enu_origin: Option<GeodeticPosition>,
    bounding_volume: Tiles3dBoundingVolume,
    config: PartitionConfig,
    include_metadata: bool,
    cx: &mut Cx,
) -> Result<BuiltTilesetTree, Error> {
    if triangles.is_empty() {
        return Ok(empty_tree(root_transform, bounding_volume));
    }

    // 要素単位でまとめる。1 要素で目標上限を超える場合は三角形単位へフォールバックする。
    let mut elem_groups: std::collections::BTreeMap<u32, Vec<usize>> =
        std::collections::BTreeMap::new();
    for (ti, tri) in triangles.iter().enumerate() {
        cx.check(Kind::Work, 1)?;
        let entry = elem_groups.entry(tri.element_index).or_default();
        reserve(entry, 1, 8, cx)?;
        entry.push(ti);
    }

    let split_by_element = elem_groups.len() > 1
        && elem_groups
            .values()
            .all(|list| list.len() as u64 <= u64::from(config.max_items_per_tile.max(1)));

    // 分割対象アイテム: (重心, 重み, 元の三角形インデックス列)
    let mut centroids: Vec<[f64; 3]> = Vec::new();
    let mut weights: Vec<u64> = Vec::new();
    let mut item_tris: Vec<Vec<usize>> = Vec::new();

    if split_by_element {
        reserve(&mut centroids, elem_groups.len(), 24, cx)?;
        reserve(&mut weights, elem_groups.len(), 8, cx)?;
        reserve(&mut item_tris, elem_groups.len(), 32, cx)?;
        for tri_indices in elem_groups.into_values() {
            cx.check(Kind::Work, 1)?;
            let mut b: Option<Bounds> = None;
            for &ti in &tri_indices {
                if let Some(t) = triangles.get(ti) {
                    for p in t.positions {
                        union(&mut b, [p, p]);
                    }
                }
            }
            if let Some([lo, hi]) = b {
                centroids.push([
                    lo[0] * 0.5 + hi[0] * 0.5,
                    lo[1] * 0.5 + hi[1] * 0.5,
                    lo[2] * 0.5 + hi[2] * 0.5,
                ]);
                weights.push(tri_indices.len() as u64);
                item_tris.push(tri_indices);
            }
        }
    } else {
        reserve(&mut centroids, triangles.len(), 24, cx)?;
        reserve(&mut weights, triangles.len(), 8, cx)?;
        reserve(&mut item_tris, triangles.len(), 32, cx)?;
        for (ti, tri) in triangles.iter().enumerate() {
            cx.check(Kind::Work, 1)?;
            centroids.push([
                (tri.positions[0][0] + tri.positions[1][0] + tri.positions[2][0]) / 3.0,
                (tri.positions[0][1] + tri.positions[1][1] + tri.positions[2][1]) / 3.0,
                (tri.positions[0][2] + tri.positions[1][2] + tri.positions[2][2]) / 3.0,
            ]);
            weights.push(1);
            item_tris.push(vec![ti]);
        }
    }

    let nodes = build_partition_tree(&centroids, &weights, config, cx)?;
    if nodes.is_empty() {
        return Ok(empty_tree(root_transform, bounding_volume));
    }

    let collect_decoded = enu_origin.is_some();
    let mut encoded_leaves: Vec<Option<LeafResult>> = Vec::new();
    reserve(&mut encoded_leaves, nodes.len(), 64, cx)?;
    encoded_leaves.resize_with(nodes.len(), || None);

    for (idx, node) in nodes.iter().enumerate() {
        if !node.children.is_empty() || node.items.is_empty() {
            continue;
        }
        let mut tile_tris: Vec<EnuTriangle> = Vec::new();
        let mut raw_bounds: Option<Bounds> = None;
        for &item_id in &node.items {
            if let Some(tri_ids) = item_tris.get(item_id) {
                for &ti in tri_ids {
                    cx.check(Kind::Work, 1)?;
                    if let Some(&t) = triangles.get(ti) {
                        for p in t.positions {
                            union(&mut raw_bounds, [p, p]);
                        }
                        reserve(&mut tile_tris, 1, 80, cx)?;
                        tile_tris.push(t);
                    }
                }
            }
        }
        let Some([lo, hi]) = raw_bounds else {
            continue;
        };
        let tile_center_enu = if idx == 0 {
            [0.0, 0.0, 0.0]
        } else {
            [
                clean_f64(lo[0] * 0.5 + hi[0] * 0.5),
                clean_f64(lo[1] * 0.5 + hi[1] * 0.5),
                clean_f64(lo[2] * 0.5 + hi[2] * 0.5),
            ]
        };
        let Some(encoded) = encode_mesh_tile(
            tile_center_enu,
            &tile_tris,
            elements,
            colors,
            include_metadata,
            collect_decoded,
            cx,
        )?
        else {
            continue;
        };
        let region = match enu_origin {
            Some(origin) => {
                region_from_enu_points(origin, tile_center_enu, &encoded.decoded_z_up_points, cx)?
            }
            None => None,
        };
        if let Some(slot) = encoded_leaves.get_mut(idx) {
            *slot = Some(LeafResult {
                uri: tile_uri(&node.path),
                depth: node.depth,
                tile_center_enu,
                encoded,
                region,
            });
        }
    }

    assemble_tree(
        &nodes,
        &mut encoded_leaves,
        root_transform,
        bounding_volume,
        cx,
    )
}

/// 点群を空間分割してタイル木と GLB タイル群を生成する。
#[allow(clippy::too_many_arguments)]
pub(super) fn build_point_tiles(
    points: &[EnuPoint],
    has_color: bool,
    has_intensity: bool,
    has_classification: bool,
    root_transform: [f64; 16],
    enu_origin: Option<GeodeticPosition>,
    bounding_volume: Tiles3dBoundingVolume,
    config: PartitionConfig,
    include_metadata: bool,
    cx: &mut Cx,
) -> Result<BuiltTilesetTree, Error> {
    if points.is_empty() {
        return Ok(empty_tree(root_transform, bounding_volume));
    }

    let mut centroids: Vec<[f64; 3]> = Vec::new();
    let mut weights: Vec<u64> = Vec::new();
    reserve(&mut centroids, points.len(), 24, cx)?;
    reserve(&mut weights, points.len(), 8, cx)?;
    for pt in points {
        cx.check(Kind::Work, 1)?;
        centroids.push(pt.position);
        weights.push(1);
    }

    let nodes = build_partition_tree(&centroids, &weights, config, cx)?;
    if nodes.is_empty() {
        return Ok(empty_tree(root_transform, bounding_volume));
    }

    let collect_decoded = enu_origin.is_some();
    let mut encoded_leaves: Vec<Option<LeafResult>> = Vec::new();
    reserve(&mut encoded_leaves, nodes.len(), 64, cx)?;
    encoded_leaves.resize_with(nodes.len(), || None);

    for (idx, node) in nodes.iter().enumerate() {
        if !node.children.is_empty() || node.items.is_empty() {
            continue;
        }
        let mut tile_pts: Vec<EnuPoint> = Vec::new();
        reserve(&mut tile_pts, node.items.len(), 40, cx)?;
        let mut raw_bounds: Option<Bounds> = None;
        for &pi in &node.items {
            cx.check(Kind::Work, 1)?;
            if let Some(&pt) = points.get(pi) {
                union(&mut raw_bounds, [pt.position, pt.position]);
                tile_pts.push(pt);
            }
        }
        let Some([lo, hi]) = raw_bounds else {
            continue;
        };
        let tile_center_enu = if idx == 0 {
            [0.0, 0.0, 0.0]
        } else {
            [
                clean_f64(lo[0] * 0.5 + hi[0] * 0.5),
                clean_f64(lo[1] * 0.5 + hi[1] * 0.5),
                clean_f64(lo[2] * 0.5 + hi[2] * 0.5),
            ]
        };
        let Some(encoded) = encode_points_tile(
            tile_center_enu,
            &tile_pts,
            has_color,
            has_intensity,
            has_classification,
            include_metadata,
            collect_decoded,
            cx,
        )?
        else {
            continue;
        };
        let region = match enu_origin {
            Some(origin) => {
                region_from_enu_points(origin, tile_center_enu, &encoded.decoded_z_up_points, cx)?
            }
            None => None,
        };
        if let Some(slot) = encoded_leaves.get_mut(idx) {
            *slot = Some(LeafResult {
                uri: tile_uri(&node.path),
                depth: node.depth,
                tile_center_enu,
                encoded,
                region,
            });
        }
    }

    assemble_tree(
        &nodes,
        &mut encoded_leaves,
        root_transform,
        bounding_volume,
        cx,
    )
}

struct LeafResult {
    uri: String,
    depth: u32,
    tile_center_enu: [f64; 3],
    encoded: EncodedGlbTile,
    region: Option<[f64; 6]>,
}

struct BuiltNode {
    tile: TileNode,
    world_enu_bounds: Bounds,
    region: Option<[f64; 6]>,
}

/// ボトムアップで親子境界体積の完全包含と単調な `geometricError` を組み立てる。
fn assemble_tree(
    nodes: &[PartitionNode],
    leaves: &mut [Option<LeafResult>],
    root_transform: [f64; 16],
    bounding_volume: Tiles3dBoundingVolume,
    cx: &mut Cx,
) -> Result<BuiltTilesetTree, Error> {
    let mut tiles: Vec<Tiles3dTile> = Vec::new();
    let mut counts = Tiles3dCounts::default();

    let built = build_node_recursive(
        0,
        nodes,
        leaves,
        root_transform,
        bounding_volume,
        &mut tiles,
        &mut counts,
        cx,
    )?;

    let Some(mut root_built) = built else {
        return Ok(empty_tree(root_transform, bounding_volume));
    };

    root_built.tile.refine = Some("REPLACE");
    if !is_identity(root_transform) {
        root_built.tile.transform = Some(root_transform);
    }

    let root_diag = diagonal(root_built.world_enu_bounds);
    let tileset_ge = if tiles.len() <= 1 {
        clean_f64((root_diag * 0.5).max(1.0))
    } else {
        clean_f64((root_built.tile.geometric_error * 2.0).max(root_diag * 0.25))
    };

    // URI の辞書順ではなく木の前順（決定的）で揃っていることを明示。
    counts.tiles = tiles.len() as u64;

    Ok(BuiltTilesetTree {
        root: root_built.tile,
        tileset_geometric_error: tileset_ge,
        tiles,
        extent: Some(root_built.world_enu_bounds),
        region: root_built.region,
        counts,
    })
}

#[allow(clippy::too_many_arguments)]
fn build_node_recursive(
    idx: usize,
    nodes: &[PartitionNode],
    leaves: &mut [Option<LeafResult>],
    root_transform: [f64; 16],
    bounding_volume: Tiles3dBoundingVolume,
    tiles: &mut Vec<Tiles3dTile>,
    counts: &mut Tiles3dCounts,
    cx: &mut Cx,
) -> Result<Option<BuiltNode>, Error> {
    cx.check(Kind::Work, 1)?;
    cx.enter()?;
    let res = (|| -> Result<Option<BuiltNode>, Error> {
        let Some(node) = nodes.get(idx) else {
            return Ok(None);
        };
        if node.children.is_empty() {
            let Some(leaf) = leaves.get_mut(idx).and_then(Option::take) else {
                return Ok(None);
            };
            let world_enu_bounds =
                padded_world_bounds(leaf.tile_center_enu, leaf.encoded.local_bounds);
            let bv = match bounding_volume {
                Tiles3dBoundingVolume::Box => {
                    TileBoundingVolume::Box(box_from_bounds(leaf.encoded.local_bounds))
                }
                Tiles3dBoundingVolume::Region => {
                    let r = leaf.region.ok_or(Error::Invalid("coordinate"))?;
                    TileBoundingVolume::Region(r)
                }
            };
            let transform = if idx == 0 {
                (!is_identity(root_transform)).then_some(root_transform)
            } else {
                let m = translation_matrix(leaf.tile_center_enu);
                (!is_identity(m)).then_some(m)
            };

            counts.max_depth = counts.max_depth.max(u64::from(leaf.depth));
            counts.elements = counts.elements.saturating_add(leaf.encoded.elements);
            counts.materials = counts.materials.saturating_add(leaf.encoded.materials);
            counts.vertices = counts.vertices.saturating_add(leaf.encoded.vertices);
            counts.triangles = counts.triangles.saturating_add(leaf.encoded.triangles);
            counts.points = counts.points.saturating_add(leaf.encoded.points);

            let uri = leaf.uri.clone();
            reserve(tiles, 1, 96, cx)?;
            tiles.push(Tiles3dTile {
                uri: leaf.uri,
                depth: leaf.depth,
                vertices: leaf.encoded.vertices,
                triangles: leaf.encoded.triangles,
                points: leaf.encoded.points,
                bytes: leaf.encoded.bytes,
            });

            return Ok(Some(BuiltNode {
                tile: TileNode {
                    transform,
                    bounding_volume: bv,
                    geometric_error: 0.0,
                    refine: None,
                    content_uri: Some(uri),
                    children: Vec::new(),
                },
                world_enu_bounds,
                region: leaf.region,
            }));
        }

        let mut built_children: Vec<BuiltNode> = Vec::new();
        for &child_idx in &node.children {
            if let Some(child) = build_node_recursive(
                child_idx,
                nodes,
                leaves,
                root_transform,
                bounding_volume,
                tiles,
                counts,
                cx,
            )? {
                built_children.push(child);
            }
        }
        if built_children.is_empty() {
            return Ok(None);
        }

        let mut world_bounds: Option<Bounds> = None;
        let mut merged_region: Option<[f64; 6]> = None;
        let mut max_child_ge = 0.0_f64;
        let mut child_tiles = Vec::new();
        reserve(&mut child_tiles, built_children.len(), 128, cx)?;
        for child in built_children {
            union(&mut world_bounds, child.world_enu_bounds);
            if let Some(r) = child.region {
                union_region(&mut merged_region, r);
            }
            max_child_ge = max_child_ge.max(child.tile.geometric_error);
            child_tiles.push(child.tile);
        }
        let Some(world_bounds) = world_bounds else {
            return Ok(None);
        };
        let parent_diag = diagonal(world_bounds);
        // 親の geometricError は子より大きく、正の有限値にする。
        let geometric_error = clean_f64((max_child_ge * 2.0).max(parent_diag * 0.1).max(0.01));
        let bv = match bounding_volume {
            Tiles3dBoundingVolume::Box => TileBoundingVolume::Box(box_from_bounds(world_bounds)),
            Tiles3dBoundingVolume::Region => {
                let r = merged_region.ok_or(Error::Invalid("coordinate"))?;
                TileBoundingVolume::Region(r)
            }
        };
        let padded = padded_world_bounds([0.0, 0.0, 0.0], world_bounds);
        Ok(Some(BuiltNode {
            tile: TileNode {
                transform: None,
                bounding_volume: bv,
                geometric_error,
                refine: None,
                content_uri: None,
                children: child_tiles,
            },
            world_enu_bounds: padded,
            region: merged_region,
        }))
    })();
    cx.leave();
    res
}
