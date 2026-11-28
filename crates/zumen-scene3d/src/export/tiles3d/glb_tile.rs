//! 3D Tiles 1.1 の 1 タイル分の GLB（メッシュおよび `POINTS` 点群）符号化。
//!
//! 既存の `export/glb.rs` の GLB コンテナー組み立て（`assemble_glb`）と決定的な
//! `JsonWriter` を共用し、メッシュでは要素属性（`EXT_mesh_features` + `EXT_structural_metadata`）、
//! 点群では glTF 2.0 の `POINTS` プリミティブ（`mode = 0`・`COLOR_0`・暗黙の feature ID による
//! `EXT_structural_metadata`）を書き出す。

use crate::building::{Bounds, reserve, union};
use crate::export::geometry::{
    JsonWriter, clean_f32, f32_point_eq, report_degenerate, to_f32_point, to_y_up_f64, unit_normal,
};
use crate::export::glb::assemble_glb;
use crate::{Color, Element, Error, MAX_BYTES};
use std::collections::BTreeMap;
use zumen_base::{Cx, Kind};

const TARGET_ARRAY_BUFFER: u64 = 34962;
const TARGET_ELEMENT_ARRAY_BUFFER: u64 = 34963;
const COMPONENT_UNSIGNED_SHORT: u64 = 5123;
const COMPONENT_UNSIGNED_INT: u64 = 5125;
const COMPONENT_FLOAT: u64 = 5126;
const MODE_POINTS: u64 = 0;

/// タイル内の三角形 1 つ（根タイル局所 ENU/Z 上座標、メートル）。
#[derive(Clone, Copy, Debug)]
pub(super) struct EnuTriangle {
    pub element_index: u32,
    pub color_index: u32,
    pub positions: [[f64; 3]; 3],
}

/// タイル内の点 1 つ（根タイル局所 ENU/Z 上座標、メートル）。
#[derive(Clone, Copy, Debug)]
pub(super) struct EnuPoint {
    pub position: [f64; 3],
    pub color: Option<[u16; 3]>,
    pub intensity: Option<u16>,
    pub classification: Option<u8>,
}

/// 符号化済みの 1 タイル GLB と、実際の量子化後 `f32` 頂点から求めた局所 Z 上範囲。
pub(super) struct EncodedGlbTile {
    pub bytes: Vec<u8>,
    /// タイル局所座標（Z 上・メートル、`tile_center` からの相対）の実際の量子化後範囲
    pub local_bounds: Bounds,
    /// タイル局所座標（Z 上・メートル）の全量子化後頂点（region 算出用）
    pub decoded_z_up_points: Vec<[f64; 3]>,
    pub elements: u64,
    pub materials: u64,
    pub vertices: u64,
    pub triangles: u64,
    pub points: u64,
}

struct MaterialSpec {
    base_color: [f32; 4],
    blend: bool,
    unresolved: bool,
}

struct AccessorSpec {
    buffer_view: u64,
    byte_offset: u64,
    component_type: u64,
    count: u64,
    accessor_type: &'static str,
    normalized: bool,
    min_max: Option<([f32; 3], [f32; 3])>,
}

struct BufferViewSpec {
    byte_offset: u64,
    byte_length: u64,
    byte_stride: Option<u64>,
    target: Option<u64>,
}

struct MeshPrimitiveSpec {
    position_accessor: u64,
    normal_accessor: u64,
    indices_accessor: u64,
    feature_id_accessor: Option<u64>,
    material: Option<u64>,
}

struct StringColumn {
    name: &'static str,
    values: Vec<u8>,
    offsets: Vec<u8>,
}

fn pad4(bytes: &mut Vec<u8>, cx: &mut Cx) -> Result<(), Error> {
    let rem = bytes.len() % 4;
    if rem != 0 {
        let pad = 4 - rem;
        reserve(bytes, pad, 1, cx)?;
        bytes.extend(std::iter::repeat_n(0u8, pad));
    }
    Ok(())
}

fn build_string_column(
    name: &'static str,
    rows: &[&str],
    cx: &mut Cx,
) -> Result<Option<StringColumn>, Error> {
    let total_bytes: usize = rows.iter().map(|s| s.len()).sum();
    if total_bytes == 0 {
        return Ok(None);
    }
    if u32::try_from(total_bytes).is_err() {
        return Err(Error::Invalid("size"));
    }
    let mut values = Vec::new();
    reserve(&mut values, total_bytes, 1, cx)?;
    let mut offsets = Vec::new();
    let offsets_len = (rows.len() + 1)
        .checked_mul(4)
        .ok_or(Error::Invalid("size"))?;
    reserve(&mut offsets, offsets_len, 1, cx)?;
    let mut cursor = 0u32;
    offsets.extend_from_slice(&cursor.to_le_bytes());
    for s in rows {
        cx.check(Kind::Work, 1)?;
        values.extend_from_slice(s.as_bytes());
        cursor = u32::try_from(values.len()).map_err(|_| Error::Invalid("size"))?;
        offsets.extend_from_slice(&cursor.to_le_bytes());
    }
    Ok(Some(StringColumn {
        name,
        values,
        offsets,
    }))
}

/// メッシュ三角形群から 1 タイル分の GLB（Y 上・タイル中心相対）を組み立てる。
///
/// すべての三角形が退化または `f32` で潰れた場合は `Ok(None)` を返す。
#[allow(clippy::too_many_arguments)]
pub(super) fn encode_mesh_tile(
    tile_center_enu: [f64; 3],
    triangles: &[EnuTriangle],
    elements: &[Element],
    colors: &[Color],
    include_metadata: bool,
    collect_decoded_points: bool,
    cx: &mut Cx,
) -> Result<Option<EncodedGlbTile>, Error> {
    if triangles.is_empty() {
        return Ok(None);
    }

    // 1. 各三角形をタイル中心相対の glTF Y 上座標へ変換し、有効な三角形だけを集める。
    struct ReadyTri {
        element_index: u32,
        color_index: u32,
        positions: [[f32; 3]; 3],
        normal: [f32; 3],
    }

    let mut ready = Vec::new();
    let mut degenerate = 0u64;
    let mut local_bounds: Option<Bounds> = None;
    let mut decoded_z_up_points = Vec::new();

    for tri in triangles {
        cx.check(Kind::Work, 3)?;
        cx.check(Kind::Segments, 1)?;
        let l0 = [
            tri.positions[0][0] - tile_center_enu[0],
            tri.positions[0][1] - tile_center_enu[1],
            tri.positions[0][2] - tile_center_enu[2],
        ];
        let l1 = [
            tri.positions[1][0] - tile_center_enu[0],
            tri.positions[1][1] - tile_center_enu[1],
            tri.positions[1][2] - tile_center_enu[2],
        ];
        let l2 = [
            tri.positions[2][0] - tile_center_enu[0],
            tri.positions[2][1] - tile_center_enu[1],
            tri.positions[2][2] - tile_center_enu[2],
        ];
        let g0 = to_y_up_f64(l0);
        let g1 = to_y_up_f64(l1);
        let g2 = to_y_up_f64(l2);
        let Some(normal) = unit_normal(g0, g1, g2) else {
            degenerate = degenerate.saturating_add(1);
            continue;
        };
        let f0 = to_f32_point(g0)?;
        let f1 = to_f32_point(g1)?;
        let f2 = to_f32_point(g2)?;
        if f32_point_eq(f0, f1) || f32_point_eq(f1, f2) || f32_point_eq(f2, f0) {
            degenerate = degenerate.saturating_add(1);
            continue;
        }
        // glTF Y 上 -> 3D Tiles Z 上: (x, y, z) -> (x, -z, y)
        for gf in [f0, f1, f2] {
            let z_up = [f64::from(gf[0]), -f64::from(gf[2]), f64::from(gf[1])];
            union(&mut local_bounds, [z_up, z_up]);
            if collect_decoded_points {
                reserve(&mut decoded_z_up_points, 1, 24, cx)?;
                decoded_z_up_points.push(z_up);
            }
        }
        reserve(&mut ready, 1, 56, cx)?;
        ready.push(ReadyTri {
            element_index: tri.element_index,
            color_index: tri.color_index,
            positions: [f0, f1, f2],
            normal,
        });
    }
    report_degenerate(degenerate, cx)?;
    let Some(local_bounds) = local_bounds else {
        return Ok(None);
    };

    // 2. このタイルに出現する要素を元のインデックス順で密な feature ID（0..M-1）へ割り当てる。
    let mut elem_to_fid: BTreeMap<u32, u32> = BTreeMap::new();
    for tri in &ready {
        cx.check(Kind::Work, 1)?;
        elem_to_fid.entry(tri.element_index).or_insert(0);
    }
    let mut tile_elements: Vec<u32> = Vec::new();
    reserve(&mut tile_elements, elem_to_fid.len(), 4, cx)?;
    for (local_id, (&orig_elem_idx, slot)) in elem_to_fid.iter_mut().enumerate() {
        let fid = u32::try_from(local_id).map_err(|_| Error::Invalid("size"))?;
        *slot = fid;
        tile_elements.push(orig_elem_idx);
    }
    let feature_count = tile_elements.len() as u64;

    // 3. メタデータ列（id / class / name / storeyId / storeyName）を構築。
    let mut string_columns: Vec<StringColumn> = Vec::new();
    if include_metadata && feature_count > 0 && feature_count <= (1u64 << 24) {
        let mut ids: Vec<&str> = Vec::new();
        let mut classes: Vec<&str> = Vec::new();
        let mut names: Vec<&str> = Vec::new();
        let mut storey_ids: Vec<&str> = Vec::new();
        let mut storey_names: Vec<&str> = Vec::new();
        reserve(&mut ids, tile_elements.len(), 16, cx)?;
        reserve(&mut classes, tile_elements.len(), 16, cx)?;
        reserve(&mut names, tile_elements.len(), 16, cx)?;
        reserve(&mut storey_ids, tile_elements.len(), 16, cx)?;
        reserve(&mut storey_names, tile_elements.len(), 16, cx)?;
        for &orig_idx in &tile_elements {
            cx.check(Kind::Work, 1)?;
            let elem = elements
                .get(orig_idx as usize)
                .ok_or(Error::Invalid("element"))?;
            ids.push(elem.id.as_str());
            classes.push(elem.class.as_str());
            names.push(elem.name.as_str());
            if let Some(storey_idx) = elem.storey
                && let Some(storey) = elements.get(storey_idx as usize)
            {
                storey_ids.push(storey.id.as_str());
                storey_names.push(storey.name.as_str());
            } else {
                storey_ids.push("");
                storey_names.push("");
            }
        }
        for (col_name, rows) in [
            ("id", ids.as_slice()),
            ("class", classes.as_slice()),
            ("name", names.as_slice()),
            ("storeyId", storey_ids.as_slice()),
            ("storeyName", storey_names.as_slice()),
        ] {
            if let Some(col) = build_string_column(col_name, rows, cx)? {
                string_columns.push(col);
            }
        }
    }
    let emit_metadata = !string_columns.is_empty();

    // 4. マテリアルごとに三角形をまとめる（決定的な BTreeMap 順）。
    let mut materials: Vec<MaterialSpec> = Vec::new();
    let mut material_map: BTreeMap<([u32; 4], bool), u64> = BTreeMap::new();
    let mut by_material: BTreeMap<Option<u64>, Vec<&ReadyTri>> = BTreeMap::new();

    for tri in &ready {
        cx.check(Kind::Work, 1)?;
        let color = colors
            .get(tri.color_index as usize)
            .ok_or(Error::Invalid("instance_reference"))?;
        let mat_id = if color.unresolved && color.rgba[3] >= 1.0 {
            None
        } else {
            let base_color = if color.unresolved {
                [0.8, 0.8, 0.8, clean_f32(color.rgba[3])]
            } else {
                color.rgba.map(clean_f32)
            };
            let key = (base_color.map(f32::to_bits), color.unresolved);
            let id = match material_map.get(&key) {
                Some(&existing) => existing,
                None => {
                    let next = materials.len() as u64;
                    reserve(&mut materials, 1, 32, cx)?;
                    cx.check(Kind::DecodedBytes, 64)?;
                    materials.push(MaterialSpec {
                        base_color,
                        blend: base_color[3] < 1.0,
                        unresolved: color.unresolved,
                    });
                    material_map.insert(key, next);
                    next
                }
            };
            Some(id)
        };
        let bucket = by_material.entry(mat_id).or_default();
        reserve(bucket, 1, 8, cx)?;
        bucket.push(tri);
    }

    // 5. プリミティブごとの頂点・法線・feature ID・索引を構築する。
    let mut pos_bytes: Vec<u8> = Vec::new();
    let mut norm_bytes: Vec<u8> = Vec::new();
    let mut fid_bytes: Vec<u8> = Vec::new();
    let mut idx_bytes: Vec<u8> = Vec::new();
    let mut accessors: Vec<AccessorSpec> = Vec::new();
    let mut primitives: Vec<MeshPrimitiveSpec> = Vec::new();
    let mut total_vertices = 0u64;

    // バッファービュー番号の割り当て:
    // 0: POSITION, 1: NORMAL, 2: INDICES, (3: _FEATURE_ID_0 if emit_metadata)
    let fid_bv = 3u64;

    for (mat_id, tris) in by_material {
        cx.check(Kind::Work, 1)?;
        let mut vertex_map: BTreeMap<([u32; 3], [u32; 3], u32), u32> = BTreeMap::new();
        let mut vertices: Vec<([f32; 3], [f32; 3], u32)> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();
        reserve(&mut indices, tris.len().saturating_mul(3), 4, cx)?;

        let mut pos_min = [f32::INFINITY; 3];
        let mut pos_max = [f32::NEG_INFINITY; 3];

        for tri in tris {
            cx.check(Kind::Work, 3)?;
            let fid = if emit_metadata {
                *elem_to_fid
                    .get(&tri.element_index)
                    .ok_or(Error::Invalid("element"))?
            } else {
                0
            };
            let n_bits = tri.normal.map(f32::to_bits);
            for &pos in &tri.positions {
                let p_bits = pos.map(f32::to_bits);
                let key = (p_bits, n_bits, fid);
                let idx = match vertex_map.get(&key) {
                    Some(&existing) => existing,
                    None => {
                        let next =
                            u32::try_from(vertices.len()).map_err(|_| Error::Invalid("size"))?;
                        if next == u32::MAX {
                            return Err(Error::Invalid("size"));
                        }
                        reserve(&mut vertices, 1, 28, cx)?;
                        cx.check(Kind::DecodedBytes, 64)?;
                        vertices.push((pos, tri.normal, fid));
                        vertex_map.insert(key, next);
                        for axis in 0..3 {
                            if let (Some(lo), Some(hi), Some(&val)) =
                                (pos_min.get_mut(axis), pos_max.get_mut(axis), pos.get(axis))
                            {
                                *lo = lo.min(val);
                                *hi = hi.max(val);
                            }
                        }
                        next
                    }
                };
                indices.push(idx);
            }
        }

        let v_count = vertices.len() as u64;
        let i_count = indices.len() as u64;
        total_vertices = total_vertices
            .checked_add(v_count)
            .ok_or(Error::Invalid("size"))?;

        let pos_offset = pos_bytes.len() as u64;
        let norm_offset = norm_bytes.len() as u64;
        let fid_offset = fid_bytes.len() as u64;
        let idx_offset = idx_bytes.len() as u64;

        let v_byte_len = vertices
            .len()
            .checked_mul(12)
            .ok_or(Error::Invalid("size"))?;
        reserve(&mut pos_bytes, v_byte_len, 1, cx)?;
        reserve(&mut norm_bytes, v_byte_len, 1, cx)?;
        if emit_metadata {
            let f_byte_len = vertices
                .len()
                .checked_mul(4)
                .ok_or(Error::Invalid("size"))?;
            reserve(&mut fid_bytes, f_byte_len, 1, cx)?;
        }
        for &(pos, norm, fid) in &vertices {
            cx.check(Kind::Work, 1)?;
            for v in pos {
                pos_bytes.extend_from_slice(&v.to_le_bytes());
            }
            for n in norm {
                norm_bytes.extend_from_slice(&n.to_le_bytes());
            }
            if emit_metadata {
                fid_bytes.extend_from_slice(&(fid as f32).to_le_bytes());
            }
        }

        let use_u16 = vertices.len() <= u16::MAX as usize;
        let component_type = if use_u16 {
            let raw_bytes = indices.len().checked_mul(2).ok_or(Error::Invalid("size"))?;
            let padded = (raw_bytes + 3) & !3;
            reserve(&mut idx_bytes, padded, 1, cx)?;
            for &idx in &indices {
                let short = u16::try_from(idx).map_err(|_| Error::Invalid("size"))?;
                idx_bytes.extend_from_slice(&short.to_le_bytes());
            }
            while !idx_bytes.len().is_multiple_of(4) {
                idx_bytes.push(0);
            }
            COMPONENT_UNSIGNED_SHORT
        } else {
            let raw_bytes = indices.len().checked_mul(4).ok_or(Error::Invalid("size"))?;
            reserve(&mut idx_bytes, raw_bytes, 1, cx)?;
            for &idx in &indices {
                idx_bytes.extend_from_slice(&idx.to_le_bytes());
            }
            COMPONENT_UNSIGNED_INT
        };

        reserve(&mut accessors, 4, 64, cx)?;
        let position_accessor = accessors.len() as u64;
        accessors.push(AccessorSpec {
            buffer_view: 0,
            byte_offset: pos_offset,
            component_type: COMPONENT_FLOAT,
            count: v_count,
            accessor_type: "VEC3",
            normalized: false,
            min_max: Some((pos_min.map(clean_f32), pos_max.map(clean_f32))),
        });
        let normal_accessor = accessors.len() as u64;
        accessors.push(AccessorSpec {
            buffer_view: 1,
            byte_offset: norm_offset,
            component_type: COMPONENT_FLOAT,
            count: v_count,
            accessor_type: "VEC3",
            normalized: false,
            min_max: None,
        });
        let indices_accessor = accessors.len() as u64;
        accessors.push(AccessorSpec {
            buffer_view: 2,
            byte_offset: idx_offset,
            component_type,
            count: i_count,
            accessor_type: "SCALAR",
            normalized: false,
            min_max: None,
        });
        let feature_id_accessor = if emit_metadata {
            let acc = accessors.len() as u64;
            accessors.push(AccessorSpec {
                buffer_view: fid_bv,
                byte_offset: fid_offset,
                component_type: COMPONENT_FLOAT,
                count: v_count,
                accessor_type: "SCALAR",
                normalized: false,
                min_max: None,
            });
            Some(acc)
        } else {
            None
        };

        reserve(&mut primitives, 1, 48, cx)?;
        primitives.push(MeshPrimitiveSpec {
            position_accessor,
            normal_accessor,
            indices_accessor,
            feature_id_accessor,
            material: mat_id,
        });
    }

    // 6. BIN バッファーと bufferViews を組み立てる。
    let mut bin_bytes: Vec<u8> = Vec::new();
    let mut buffer_views: Vec<BufferViewSpec> = Vec::new();
    let push_bv = |bin: &mut Vec<u8>,
                   bvs: &mut Vec<BufferViewSpec>,
                   raw: &[u8],
                   stride: Option<u64>,
                   target: Option<u64>,
                   cx: &mut Cx|
     -> Result<u64, Error> {
        pad4(bin, cx)?;
        let byte_offset = bin.len() as u64;
        let byte_length = raw.len() as u64;
        if byte_length == 0 {
            return Err(Error::Invalid("size"));
        }
        let next_total = byte_offset
            .checked_add(byte_length)
            .filter(|&v| v <= MAX_BYTES)
            .ok_or(Error::Invalid("size"))?;
        let _ = next_total;
        reserve(bin, raw.len(), 1, cx)?;
        bin.extend_from_slice(raw);
        let id = bvs.len() as u64;
        reserve(bvs, 1, 32, cx)?;
        bvs.push(BufferViewSpec {
            byte_offset,
            byte_length,
            byte_stride: stride,
            target,
        });
        Ok(id)
    };

    let multi_prim = primitives.len() > 1;
    let _ = push_bv(
        &mut bin_bytes,
        &mut buffer_views,
        &pos_bytes,
        multi_prim.then_some(12),
        Some(TARGET_ARRAY_BUFFER),
        cx,
    )?;
    let _ = push_bv(
        &mut bin_bytes,
        &mut buffer_views,
        &norm_bytes,
        multi_prim.then_some(12),
        Some(TARGET_ARRAY_BUFFER),
        cx,
    )?;
    let _ = push_bv(
        &mut bin_bytes,
        &mut buffer_views,
        &idx_bytes,
        None,
        Some(TARGET_ELEMENT_ARRAY_BUFFER),
        cx,
    )?;
    if emit_metadata {
        let _ = push_bv(
            &mut bin_bytes,
            &mut buffer_views,
            &fid_bytes,
            multi_prim.then_some(4),
            Some(TARGET_ARRAY_BUFFER),
            cx,
        )?;
    }

    struct StringColumnBv {
        name: &'static str,
        values_bv: u64,
        offsets_bv: u64,
    }
    let mut meta_bvs: Vec<StringColumnBv> = Vec::new();
    if emit_metadata {
        for col in &string_columns {
            let values_bv = push_bv(
                &mut bin_bytes,
                &mut buffer_views,
                &col.values,
                None,
                None,
                cx,
            )?;
            let offsets_bv = push_bv(
                &mut bin_bytes,
                &mut buffer_views,
                &col.offsets,
                None,
                None,
                cx,
            )?;
            meta_bvs.push(StringColumnBv {
                name: col.name,
                values_bv,
                offsets_bv,
            });
        }
    }
    pad4(&mut bin_bytes, cx)?;
    let bin_len = bin_bytes.len() as u64;
    if bin_len > MAX_BYTES {
        return Err(Error::Invalid("size"));
    }

    // 7. glTF 2.0 JSON チャンクを書き出す。
    let mut json = JsonWriter::new();
    json.begin_object();
    json.key("asset");
    json.begin_object();
    json.key("version");
    json.string("2.0");
    json.key("generator");
    json.string("zumen-scene3d");
    json.end_object();

    if emit_metadata {
        json.key("extensionsUsed");
        json.begin_array();
        json.string("EXT_mesh_features");
        json.string("EXT_structural_metadata");
        json.end_array();
    }

    json.key("scene");
    json.uint(0);
    json.key("scenes");
    json.begin_array();
    json.begin_object();
    json.key("nodes");
    json.begin_array();
    json.uint(0);
    json.end_array();
    json.end_object();
    json.end_array();

    json.key("nodes");
    json.begin_array();
    json.begin_object();
    json.key("mesh");
    json.uint(0);
    json.key("name");
    json.string("tile");
    json.end_object();
    json.end_array();

    json.key("meshes");
    json.begin_array();
    json.begin_object();
    json.key("primitives");
    json.begin_array();
    for prim in &primitives {
        json.check_budget(cx)?;
        json.begin_object();
        json.key("attributes");
        json.begin_object();
        json.key("POSITION");
        json.uint(prim.position_accessor);
        json.key("NORMAL");
        json.uint(prim.normal_accessor);
        if let Some(fid_acc) = prim.feature_id_accessor {
            json.key("_FEATURE_ID_0");
            json.uint(fid_acc);
        }
        json.end_object();
        json.key("indices");
        json.uint(prim.indices_accessor);
        if let Some(mat) = prim.material {
            json.key("material");
            json.uint(mat);
        }
        if emit_metadata {
            json.key("extensions");
            json.begin_object();
            json.key("EXT_mesh_features");
            json.begin_object();
            json.key("featureIds");
            json.begin_array();
            json.begin_object();
            json.key("featureCount");
            json.uint(feature_count);
            json.key("attribute");
            json.uint(0);
            json.key("propertyTable");
            json.uint(0);
            json.end_object();
            json.end_array();
            json.end_object();
            json.end_object();
        }
        json.end_object();
    }
    json.end_array();
    json.end_object();
    json.end_array();

    if !materials.is_empty() {
        json.key("materials");
        json.begin_array();
        for mat in &materials {
            json.check_budget(cx)?;
            json.begin_object();
            json.key("pbrMetallicRoughness");
            json.begin_object();
            json.key("baseColorFactor");
            json.begin_array();
            for c in mat.base_color {
                json.f32_val(c)?;
            }
            json.end_array();
            json.key("metallicFactor");
            json.f32_val(0.0)?;
            json.key("roughnessFactor");
            json.f32_val(0.8)?;
            json.end_object();
            if mat.blend {
                json.key("alphaMode");
                json.string("BLEND");
                json.key("doubleSided");
                json.bool_val(true);
            }
            if mat.unresolved {
                json.key("extras");
                json.begin_object();
                json.key("zumen");
                json.begin_object();
                json.key("colorUnresolved");
                json.bool_val(true);
                json.end_object();
                json.end_object();
            }
            json.end_object();
        }
        json.end_array();
    }

    write_accessors(&mut json, &accessors, cx)?;
    write_buffer_views(&mut json, &buffer_views, cx)?;

    json.key("buffers");
    json.begin_array();
    json.begin_object();
    json.key("byteLength");
    json.uint(bin_len);
    json.end_object();
    json.end_array();

    if emit_metadata {
        json.key("extensions");
        json.begin_object();
        json.key("EXT_structural_metadata");
        json.begin_object();
        json.key("schema");
        json.begin_object();
        json.key("id");
        json.string("zumen_elements");
        json.key("classes");
        json.begin_object();
        json.key("element");
        json.begin_object();
        json.key("properties");
        json.begin_object();
        for col in &meta_bvs {
            json.key(col.name);
            json.begin_object();
            json.key("type");
            json.string("STRING");
            json.end_object();
        }
        json.end_object();
        json.end_object();
        json.end_object();
        json.end_object();

        json.key("propertyTables");
        json.begin_array();
        json.begin_object();
        json.key("class");
        json.string("element");
        json.key("count");
        json.uint(feature_count);
        json.key("properties");
        json.begin_object();
        for col in &meta_bvs {
            json.key(col.name);
            json.begin_object();
            json.key("values");
            json.uint(col.values_bv);
            json.key("stringOffsets");
            json.uint(col.offsets_bv);
            json.key("stringOffsetType");
            json.string("UINT32");
            json.end_object();
        }
        json.end_object();
        json.end_object();
        json.end_array();

        json.end_object();
        json.end_object();
    }

    json.end_object();

    let bytes = assemble_glb(json.out.as_bytes(), &bin_bytes, cx)?;
    Ok(Some(EncodedGlbTile {
        bytes,
        local_bounds,
        decoded_z_up_points,
        elements: feature_count,
        materials: materials.len() as u64,
        vertices: total_vertices,
        triangles: ready.len() as u64,
        points: 0,
    }))
}

/// 点群から 1 タイル分の GLB（`POINTS` プリミティブ・Y 上・タイル中心相対）を組み立てる。
#[allow(clippy::too_many_arguments)]
pub(super) fn encode_points_tile(
    tile_center_enu: [f64; 3],
    points: &[EnuPoint],
    has_color: bool,
    has_intensity: bool,
    has_classification: bool,
    include_metadata: bool,
    collect_decoded_points: bool,
    cx: &mut Cx,
) -> Result<Option<EncodedGlbTile>, Error> {
    if points.is_empty() {
        return Ok(None);
    }

    let n = points.len();
    let mut pos_bytes = Vec::new();
    reserve(
        &mut pos_bytes,
        n.checked_mul(12).ok_or(Error::Invalid("size"))?,
        1,
        cx,
    )?;

    let mut color_bytes = Vec::new();
    if has_color {
        reserve(
            &mut color_bytes,
            n.checked_mul(8).ok_or(Error::Invalid("size"))?,
            1,
            cx,
        )?;
    }

    let emit_intensity = include_metadata && has_intensity;
    let emit_classification = include_metadata && has_classification;
    let emit_metadata = emit_intensity || emit_classification;

    let mut intensity_bytes = Vec::new();
    if emit_intensity {
        reserve(
            &mut intensity_bytes,
            n.checked_mul(2).ok_or(Error::Invalid("size"))?,
            1,
            cx,
        )?;
    }
    let mut class_bytes = Vec::new();
    if emit_classification {
        reserve(&mut class_bytes, n, 1, cx)?;
    }

    let mut pos_min = [f32::INFINITY; 3];
    let mut pos_max = [f32::NEG_INFINITY; 3];
    let mut local_bounds: Option<Bounds> = None;
    let mut decoded_z_up_points = Vec::new();

    for pt in points {
        cx.check(Kind::Work, 1)?;
        cx.check(Kind::Elements, 1)?;
        let local = [
            pt.position[0] - tile_center_enu[0],
            pt.position[1] - tile_center_enu[1],
            pt.position[2] - tile_center_enu[2],
        ];
        let g = to_y_up_f64(local);
        let f = to_f32_point(g)?;
        for axis in 0..3 {
            if let (Some(lo), Some(hi), Some(&val)) =
                (pos_min.get_mut(axis), pos_max.get_mut(axis), f.get(axis))
            {
                *lo = lo.min(val);
                *hi = hi.max(val);
            }
        }
        let z_up = [f64::from(f[0]), -f64::from(f[2]), f64::from(f[1])];
        union(&mut local_bounds, [z_up, z_up]);
        if collect_decoded_points {
            reserve(&mut decoded_z_up_points, 1, 24, cx)?;
            decoded_z_up_points.push(z_up);
        }
        for v in f {
            pos_bytes.extend_from_slice(&v.to_le_bytes());
        }
        if has_color {
            let [r, g, b] = pt.color.unwrap_or([u16::MAX, u16::MAX, u16::MAX]);
            color_bytes.extend_from_slice(&r.to_le_bytes());
            color_bytes.extend_from_slice(&g.to_le_bytes());
            color_bytes.extend_from_slice(&b.to_le_bytes());
            color_bytes.extend_from_slice(&u16::MAX.to_le_bytes());
        }
        if emit_intensity {
            let val = pt.intensity.unwrap_or(0);
            intensity_bytes.extend_from_slice(&val.to_le_bytes());
        }
        if emit_classification {
            class_bytes.push(pt.classification.unwrap_or(0));
        }
    }

    let Some(local_bounds) = local_bounds else {
        return Ok(None);
    };

    let mut bin_bytes = Vec::new();
    let mut buffer_views = Vec::new();
    let mut accessors = Vec::new();

    let push_bv = |bin: &mut Vec<u8>,
                   bvs: &mut Vec<BufferViewSpec>,
                   raw: &[u8],
                   target: Option<u64>,
                   cx: &mut Cx|
     -> Result<u64, Error> {
        pad4(bin, cx)?;
        let byte_offset = bin.len() as u64;
        let byte_length = raw.len() as u64;
        if byte_length == 0 {
            return Err(Error::Invalid("size"));
        }
        if byte_offset
            .checked_add(byte_length)
            .is_none_or(|v| v > MAX_BYTES)
        {
            return Err(Error::Invalid("size"));
        }
        reserve(bin, raw.len(), 1, cx)?;
        bin.extend_from_slice(raw);
        let id = bvs.len() as u64;
        reserve(bvs, 1, 32, cx)?;
        bvs.push(BufferViewSpec {
            byte_offset,
            byte_length,
            byte_stride: None,
            target,
        });
        Ok(id)
    };

    let pos_bv = push_bv(
        &mut bin_bytes,
        &mut buffer_views,
        &pos_bytes,
        Some(TARGET_ARRAY_BUFFER),
        cx,
    )?;
    let pos_acc = accessors.len() as u64;
    accessors.push(AccessorSpec {
        buffer_view: pos_bv,
        byte_offset: 0,
        component_type: COMPONENT_FLOAT,
        count: n as u64,
        accessor_type: "VEC3",
        normalized: false,
        min_max: Some((pos_min.map(clean_f32), pos_max.map(clean_f32))),
    });

    let color_acc = if has_color {
        let color_bv = push_bv(
            &mut bin_bytes,
            &mut buffer_views,
            &color_bytes,
            Some(TARGET_ARRAY_BUFFER),
            cx,
        )?;
        let acc = accessors.len() as u64;
        accessors.push(AccessorSpec {
            buffer_view: color_bv,
            byte_offset: 0,
            component_type: COMPONENT_UNSIGNED_SHORT,
            count: n as u64,
            accessor_type: "VEC4",
            normalized: true,
            min_max: None,
        });
        Some(acc)
    } else {
        None
    };

    let intensity_bv = if emit_intensity {
        Some(push_bv(
            &mut bin_bytes,
            &mut buffer_views,
            &intensity_bytes,
            None,
            cx,
        )?)
    } else {
        None
    };
    let class_bv = if emit_classification {
        Some(push_bv(
            &mut bin_bytes,
            &mut buffer_views,
            &class_bytes,
            None,
            cx,
        )?)
    } else {
        None
    };

    pad4(&mut bin_bytes, cx)?;
    let bin_len = bin_bytes.len() as u64;
    if bin_len > MAX_BYTES {
        return Err(Error::Invalid("size"));
    }

    let mut json = JsonWriter::new();
    json.begin_object();
    json.key("asset");
    json.begin_object();
    json.key("version");
    json.string("2.0");
    json.key("generator");
    json.string("zumen-scene3d");
    json.end_object();

    if emit_metadata {
        json.key("extensionsUsed");
        json.begin_array();
        json.string("EXT_mesh_features");
        json.string("EXT_structural_metadata");
        json.end_array();
    }

    json.key("scene");
    json.uint(0);
    json.key("scenes");
    json.begin_array();
    json.begin_object();
    json.key("nodes");
    json.begin_array();
    json.uint(0);
    json.end_array();
    json.end_object();
    json.end_array();

    json.key("nodes");
    json.begin_array();
    json.begin_object();
    json.key("mesh");
    json.uint(0);
    json.key("name");
    json.string("points");
    json.end_object();
    json.end_array();

    json.key("meshes");
    json.begin_array();
    json.begin_object();
    json.key("primitives");
    json.begin_array();
    json.begin_object();
    json.key("mode");
    json.uint(MODE_POINTS);
    json.key("attributes");
    json.begin_object();
    json.key("POSITION");
    json.uint(pos_acc);
    if let Some(c_acc) = color_acc {
        json.key("COLOR_0");
        json.uint(c_acc);
    }
    json.end_object();
    if emit_metadata {
        json.key("extensions");
        json.begin_object();
        json.key("EXT_mesh_features");
        json.begin_object();
        json.key("featureIds");
        json.begin_array();
        json.begin_object();
        json.key("featureCount");
        json.uint(n as u64);
        json.key("propertyTable");
        json.uint(0);
        json.end_object();
        json.end_array();
        json.end_object();
        json.end_object();
    }
    json.end_object();
    json.end_array();
    json.end_object();
    json.end_array();

    write_accessors(&mut json, &accessors, cx)?;
    write_buffer_views(&mut json, &buffer_views, cx)?;

    json.key("buffers");
    json.begin_array();
    json.begin_object();
    json.key("byteLength");
    json.uint(bin_len);
    json.end_object();
    json.end_array();

    if emit_metadata {
        json.key("extensions");
        json.begin_object();
        json.key("EXT_structural_metadata");
        json.begin_object();
        json.key("schema");
        json.begin_object();
        json.key("id");
        json.string("zumen_points");
        json.key("classes");
        json.begin_object();
        json.key("point");
        json.begin_object();
        json.key("properties");
        json.begin_object();
        if intensity_bv.is_some() {
            json.key("intensity");
            json.begin_object();
            json.key("type");
            json.string("SCALAR");
            json.key("componentType");
            json.string("UINT16");
            json.end_object();
        }
        if class_bv.is_some() {
            json.key("classification");
            json.begin_object();
            json.key("type");
            json.string("SCALAR");
            json.key("componentType");
            json.string("UINT8");
            json.end_object();
        }
        json.end_object();
        json.end_object();
        json.end_object();
        json.end_object();

        json.key("propertyTables");
        json.begin_array();
        json.begin_object();
        json.key("class");
        json.string("point");
        json.key("count");
        json.uint(n as u64);
        json.key("properties");
        json.begin_object();
        if let Some(bv) = intensity_bv {
            json.key("intensity");
            json.begin_object();
            json.key("values");
            json.uint(bv);
            json.end_object();
        }
        if let Some(bv) = class_bv {
            json.key("classification");
            json.begin_object();
            json.key("values");
            json.uint(bv);
            json.end_object();
        }
        json.end_object();
        json.end_object();
        json.end_array();

        json.end_object();
        json.end_object();
    }

    json.end_object();

    let bytes = assemble_glb(json.out.as_bytes(), &bin_bytes, cx)?;
    Ok(Some(EncodedGlbTile {
        bytes,
        local_bounds,
        decoded_z_up_points,
        elements: 0,
        materials: 0,
        vertices: 0,
        triangles: 0,
        points: n as u64,
    }))
}

fn write_accessors(
    json: &mut JsonWriter,
    accessors: &[AccessorSpec],
    cx: &mut Cx,
) -> Result<(), Error> {
    json.key("accessors");
    json.begin_array();
    for acc in accessors {
        json.check_budget(cx)?;
        json.begin_object();
        json.key("bufferView");
        json.uint(acc.buffer_view);
        if acc.byte_offset > 0 {
            json.key("byteOffset");
            json.uint(acc.byte_offset);
        }
        json.key("componentType");
        json.uint(acc.component_type);
        if acc.normalized {
            json.key("normalized");
            json.bool_val(true);
        }
        json.key("count");
        json.uint(acc.count);
        json.key("type");
        json.string(acc.accessor_type);
        if let Some((min, max)) = acc.min_max {
            json.key("min");
            json.begin_array();
            for v in min {
                json.f32_val(v)?;
            }
            json.end_array();
            json.key("max");
            json.begin_array();
            for v in max {
                json.f32_val(v)?;
            }
            json.end_array();
        }
        json.end_object();
    }
    json.end_array();
    Ok(())
}

fn write_buffer_views(
    json: &mut JsonWriter,
    buffer_views: &[BufferViewSpec],
    cx: &mut Cx,
) -> Result<(), Error> {
    json.key("bufferViews");
    json.begin_array();
    for bv in buffer_views {
        json.check_budget(cx)?;
        json.begin_object();
        json.key("buffer");
        json.uint(0);
        if bv.byte_offset > 0 {
            json.key("byteOffset");
            json.uint(bv.byte_offset);
        }
        json.key("byteLength");
        json.uint(bv.byte_length);
        if let Some(stride) = bv.byte_stride {
            json.key("byteStride");
            json.uint(stride);
        }
        if let Some(target) = bv.target {
            json.key("target");
            json.uint(target);
        }
        json.end_object();
    }
    json.end_array();
    Ok(())
}
