//! glTF 2.0 バイナリ（`.glb`）の書き出し。
//!
//! glTF 2.0 仕様（Section 3.4・3.6・3.7・3.9・4.4）に従い、4 バイト境界へ整列した
//! JSON チャンクと BIN チャンクを単一のバイト列に組み立てる。

use crate::building::reserve;
use crate::export::geometry::{JsonWriter, PreparedScene, clean_f32, to_y_up_f64};
use crate::export::{ExportCounts, ExportOutput};
use crate::{Data, Element, Error, MAX_BYTES};
use std::collections::BTreeMap;
use zumen_base::{Cx, Kind};

const GLB_MAGIC: [u8; 4] = *b"glTF";
const GLB_VERSION: u32 = 2;
const CHUNK_JSON: [u8; 4] = *b"JSON";
const CHUNK_BIN: [u8; 4] = *b"BIN\0";

const TARGET_ARRAY_BUFFER: u64 = 34962;
const TARGET_ELEMENT_ARRAY_BUFFER: u64 = 34963;
const COMPONENT_UNSIGNED_SHORT: u64 = 5123;
const COMPONENT_UNSIGNED_INT: u64 = 5125;
const COMPONENT_FLOAT: u64 = 5126;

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
    min_max: Option<([f32; 3], [f32; 3])>,
}

struct PrimitiveSpec {
    position_accessor: u64,
    normal_accessor: u64,
    indices_accessor: u64,
    material: Option<u64>,
}

struct MeshSpec {
    element_index: u32,
    primitives: Vec<PrimitiveSpec>,
}

fn node_name(element: &Element) -> String {
    if element.class.is_empty() {
        element.id.clone()
    } else {
        format!("{} ({})", element.id, element.class)
    }
}

fn write_asset(json: &mut JsonWriter, prepared: &PreparedScene) -> Result<(), Error> {
    let origin_gltf = to_y_up_f64(prepared.origin);
    json.key("asset");
    json.begin_object();
    json.key("version");
    json.string("2.0");
    json.key("generator");
    json.string("zumen-scene3d");
    json.key("extras");
    json.begin_object();
    json.key("zumen");
    json.begin_object();
    json.key("coordinateSystem");
    json.string("glTF-Y-up");
    json.key("sourceCoordinateSystem");
    json.string("Z-up");
    json.key("unit");
    json.string("meter");
    json.key("originShifted");
    json.bool_val(prepared.origin_shifted);
    json.key("originShift");
    json.begin_array();
    for v in prepared.origin {
        json.f64_val(v)?;
    }
    json.end_array();
    json.key("originShiftGltf");
    json.begin_array();
    for v in origin_gltf {
        json.f64_val(v)?;
    }
    json.end_array();
    json.end_object();
    json.end_object();
    json.end_object();
    Ok(())
}

pub(super) fn write(
    data: &Data,
    prepared: &PreparedScene,
    cx: &mut Cx,
) -> Result<ExportOutput, Error> {
    if prepared.elements.is_empty() {
        let mut json = JsonWriter::new();
        json.begin_object();
        write_asset(&mut json, prepared)?;
        json.end_object();
        let bytes = assemble_glb(json.out.as_bytes(), &[], cx)?;
        return Ok(ExportOutput {
            bytes,
            coordinate_system: prepared.coordinate_system,
            origin_shifted: prepared.origin_shifted,
            origin: prepared.origin,
            extent: prepared.extent,
            exported_extent: prepared.exported_extent,
            counts: ExportCounts::default(),
        });
    }

    let mut pos_bytes: Vec<u8> = Vec::new();
    let mut norm_bytes: Vec<u8> = Vec::new();
    let mut idx_bytes: Vec<u8> = Vec::new();
    let mut accessors: Vec<AccessorSpec> = Vec::new();
    let mut materials: Vec<MaterialSpec> = Vec::new();
    let mut material_map: BTreeMap<([u32; 4], bool), u64> = BTreeMap::new();
    let mut meshes: Vec<MeshSpec> = Vec::new();
    let mut total_vertices = 0u64;

    for elem in &prepared.elements {
        cx.check(Kind::Work, 1)?;
        let mut primitives: Vec<PrimitiveSpec> = Vec::new();
        for group in &elem.groups {
            cx.check(Kind::Work, 1)?;
            let color = data
                .colors
                .get(group.color_index as usize)
                .ok_or(Error::Invalid("instance_reference"))?;
            let material = if color.unresolved && color.rgba[3] >= 1.0 {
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

            // (位置, 法線) の組で重複を除き、共有頂点と鋭い稜線を両立する。
            let mut vertex_map: BTreeMap<([u32; 3], [u32; 3]), u32> = BTreeMap::new();
            let mut vertices: Vec<([f32; 3], [f32; 3])> = Vec::new();
            let mut indices: Vec<u32> = Vec::new();
            reserve(&mut indices, group.triangles.len().saturating_mul(3), 4, cx)?;

            let mut pos_min = [f32::INFINITY; 3];
            let mut pos_max = [f32::NEG_INFINITY; 3];

            for tri in &group.triangles {
                cx.check(Kind::Work, 3)?;
                let n_bits = tri.normal.map(f32::to_bits);
                for &pos in &tri.positions {
                    let p_bits = pos.map(f32::to_bits);
                    let key = (p_bits, n_bits);
                    let idx = match vertex_map.get(&key) {
                        Some(&existing) => existing,
                        None => {
                            let next = u32::try_from(vertices.len())
                                .map_err(|_| Error::Invalid("size"))?;
                            // glTF 2.0 3.7.2.1: 0xFFFF_FFFF は再起動索引として使えない。
                            if next == u32::MAX {
                                return Err(Error::Invalid("size"));
                            }
                            reserve(&mut vertices, 1, 24, cx)?;
                            cx.check(Kind::DecodedBytes, 64)?;
                            vertices.push((pos, tri.normal));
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
            let idx_offset = idx_bytes.len() as u64;

            let v_byte_len = vertices
                .len()
                .checked_mul(12)
                .ok_or(Error::Invalid("size"))?;
            reserve(&mut pos_bytes, v_byte_len, 1, cx)?;
            reserve(&mut norm_bytes, v_byte_len, 1, cx)?;
            for &(pos, norm) in &vertices {
                cx.check(Kind::Work, 1)?;
                for v in pos {
                    pos_bytes.extend_from_slice(&v.to_le_bytes());
                }
                for n in norm {
                    norm_bytes.extend_from_slice(&n.to_le_bytes());
                }
            }

            // glTF 2.0 3.7.2.1: 0xFFFF は UNSIGNED_SHORT の再起動索引のため、頂点数 65535 以下（最大索引 65534）だけ u16 を使う。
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

            let position_accessor = accessors.len() as u64;
            reserve(&mut accessors, 3, 64, cx)?;
            accessors.push(AccessorSpec {
                buffer_view: 0,
                byte_offset: pos_offset,
                component_type: COMPONENT_FLOAT,
                count: v_count,
                accessor_type: "VEC3",
                min_max: Some((pos_min.map(clean_f32), pos_max.map(clean_f32))),
            });
            let normal_accessor = accessors.len() as u64;
            accessors.push(AccessorSpec {
                buffer_view: 1,
                byte_offset: norm_offset,
                component_type: COMPONENT_FLOAT,
                count: v_count,
                accessor_type: "VEC3",
                min_max: None,
            });
            let indices_accessor = accessors.len() as u64;
            accessors.push(AccessorSpec {
                buffer_view: 2,
                byte_offset: idx_offset,
                component_type,
                count: i_count,
                accessor_type: "SCALAR",
                min_max: None,
            });

            reserve(&mut primitives, 1, 32, cx)?;
            primitives.push(PrimitiveSpec {
                position_accessor,
                normal_accessor,
                indices_accessor,
                material,
            });
        }
        reserve(&mut meshes, 1, 32, cx)?;
        meshes.push(MeshSpec {
            element_index: elem.element_index,
            primitives,
        });
    }

    let pos_len = pos_bytes.len() as u64;
    let norm_len = norm_bytes.len() as u64;
    let idx_len = idx_bytes.len() as u64;
    let bin_len = pos_len
        .checked_add(norm_len)
        .and_then(|v| v.checked_add(idx_len))
        .filter(|&v| v <= MAX_BYTES)
        .ok_or(Error::Invalid("size"))?;

    let mut json = JsonWriter::new();
    json.begin_object();
    write_asset(&mut json, prepared)?;

    json.key("scene");
    json.uint(0);
    json.key("scenes");
    json.begin_array();
    json.begin_object();
    json.key("nodes");
    json.begin_array();
    for node_idx in 0..meshes.len() as u64 {
        json.uint(node_idx);
    }
    json.end_array();
    json.end_object();
    json.end_array();

    json.key("nodes");
    json.begin_array();
    for (mesh_idx, spec) in meshes.iter().enumerate() {
        json.check_budget(cx)?;
        let elem = data
            .elements
            .get(spec.element_index as usize)
            .ok_or(Error::Invalid("element"))?;
        json.begin_object();
        json.key("mesh");
        json.uint(mesh_idx as u64);
        json.key("name");
        json.string(&node_name(elem));
        json.key("extras");
        json.begin_object();
        json.key("zumen");
        json.begin_object();
        json.key("id");
        json.string(&elem.id);
        if !elem.class.is_empty() {
            json.key("class");
            json.string(&elem.class);
        }
        if !elem.name.is_empty() {
            json.key("name");
            json.string(&elem.name);
        }
        if let Some(storey_idx) = elem.storey
            && let Some(storey) = data.elements.get(storey_idx as usize)
        {
            json.key("storeyId");
            json.string(&storey.id);
            if !storey.name.is_empty() {
                json.key("storeyName");
                json.string(&storey.name);
            }
        }
        json.end_object();
        json.end_object();
        json.end_object();
    }
    json.end_array();

    json.key("meshes");
    json.begin_array();
    for spec in &meshes {
        json.check_budget(cx)?;
        json.begin_object();
        json.key("primitives");
        json.begin_array();
        for prim in &spec.primitives {
            json.begin_object();
            json.key("attributes");
            json.begin_object();
            json.key("POSITION");
            json.uint(prim.position_accessor);
            json.key("NORMAL");
            json.uint(prim.normal_accessor);
            json.end_object();
            json.key("indices");
            json.uint(prim.indices_accessor);
            if let Some(mat) = prim.material {
                json.key("material");
                json.uint(mat);
            }
            json.end_object();
        }
        json.end_array();
        json.end_object();
    }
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

    json.key("accessors");
    json.begin_array();
    for acc in &accessors {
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

    json.key("bufferViews");
    json.begin_array();
    // 0: POSITION
    json.begin_object();
    json.key("buffer");
    json.uint(0);
    json.key("byteLength");
    json.uint(pos_len);
    json.key("byteStride");
    json.uint(12);
    json.key("target");
    json.uint(TARGET_ARRAY_BUFFER);
    json.end_object();
    // 1: NORMAL
    json.begin_object();
    json.key("buffer");
    json.uint(0);
    json.key("byteOffset");
    json.uint(pos_len);
    json.key("byteLength");
    json.uint(norm_len);
    json.key("byteStride");
    json.uint(12);
    json.key("target");
    json.uint(TARGET_ARRAY_BUFFER);
    json.end_object();
    // 2: INDICES
    json.begin_object();
    json.key("buffer");
    json.uint(0);
    json.key("byteOffset");
    json.uint(pos_len + norm_len);
    json.key("byteLength");
    json.uint(idx_len);
    json.key("target");
    json.uint(TARGET_ELEMENT_ARRAY_BUFFER);
    json.end_object();
    json.end_array();

    json.key("buffers");
    json.begin_array();
    json.begin_object();
    json.key("byteLength");
    json.uint(bin_len);
    json.end_object();
    json.end_array();

    json.end_object();

    let mut bin_bytes = Vec::new();
    reserve(&mut bin_bytes, bin_len as usize, 1, cx)?;
    bin_bytes.extend_from_slice(&pos_bytes);
    bin_bytes.extend_from_slice(&norm_bytes);
    bin_bytes.extend_from_slice(&idx_bytes);

    let bytes = assemble_glb(json.out.as_bytes(), &bin_bytes, cx)?;

    Ok(ExportOutput {
        bytes,
        coordinate_system: prepared.coordinate_system,
        origin_shifted: prepared.origin_shifted,
        origin: prepared.origin,
        extent: prepared.extent,
        exported_extent: prepared.exported_extent,
        counts: ExportCounts {
            elements: meshes.len() as u64,
            meshes: meshes.len() as u64,
            materials: materials.len() as u64,
            vertices: total_vertices,
            triangles: prepared.total_triangles,
        },
    })
}

pub(super) fn assemble_glb(json_raw: &[u8], bin_raw: &[u8], cx: &mut Cx) -> Result<Vec<u8>, Error> {
    let json_len = (json_raw.len() as u64 + 3) & !3;
    let bin_len = (bin_raw.len() as u64 + 3) & !3;
    let total_len = 12u64
        .checked_add(8)
        .and_then(|v| v.checked_add(json_len))
        .and_then(|v| {
            if bin_raw.is_empty() {
                Some(v)
            } else {
                v.checked_add(8)?.checked_add(bin_len)
            }
        })
        .filter(|&v| v <= MAX_BYTES)
        .ok_or(Error::Invalid("size"))?;
    let total_u32 = u32::try_from(total_len).map_err(|_| Error::Invalid("size"))?;
    let json_u32 = u32::try_from(json_len).map_err(|_| Error::Invalid("size"))?;
    let bin_u32 = u32::try_from(bin_len).map_err(|_| Error::Invalid("size"))?;

    cx.check(Kind::Work, total_len / 64 + 1)?;
    cx.check(Kind::DecodedBytes, total_len)?;

    let mut out = Vec::new();
    out.try_reserve_exact(total_len as usize)
        .map_err(|_| Error::Invalid("allocation"))?;

    // GLB ヘッダー（12 バイト）
    out.extend_from_slice(&GLB_MAGIC);
    out.extend_from_slice(&GLB_VERSION.to_le_bytes());
    out.extend_from_slice(&total_u32.to_le_bytes());

    // JSON チャンク（0x20 で 4 バイト整列）
    out.extend_from_slice(&json_u32.to_le_bytes());
    out.extend_from_slice(&CHUNK_JSON);
    out.extend_from_slice(json_raw);
    out.extend(std::iter::repeat_n(
        b' ',
        (json_len as usize).saturating_sub(json_raw.len()),
    ));

    // BIN チャンク（非空時のみ。0x00 で 4 バイト整列）
    if !bin_raw.is_empty() {
        out.extend_from_slice(&bin_u32.to_le_bytes());
        out.extend_from_slice(&CHUNK_BIN);
        out.extend_from_slice(bin_raw);
        out.extend(std::iter::repeat_n(
            0u8,
            (bin_len as usize).saturating_sub(bin_raw.len()),
        ));
    }

    Ok(out)
}
