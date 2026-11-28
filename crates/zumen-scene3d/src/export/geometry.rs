//! 書き出しに共通する検証・メートル換算・原点移動・法線計算・JSON 書式化。

use crate::building::{Bounds, reserve, union};
use crate::export::{CoordinateSystem, ExportFormat, ExportOptions, ORIGIN_SHIFT_THRESHOLD_M};
use crate::{Chunk, Color, Data, Element, Error, Instance, MAX_BYTES, Mesh, Reader, layout as l};
use core::fmt::Write as _;
use zumen_base::{Cx, Diagnostic, Kind, codes};

/// 出力座標系へ変換・原点移動済みの三角形 1 つ。
#[derive(Clone, Copy, Debug)]
pub(super) struct PreparedTriangle {
    pub positions: [[f32; 3]; 3],
    pub normal: [f32; 3],
}

/// 1 要素内の同じ色を持つ三角形のまとまり。
#[derive(Clone, Debug)]
pub(super) struct PreparedGroup {
    pub color_index: u32,
    pub triangles: Vec<PreparedTriangle>,
}

/// 三角形を持つ 1 要素の書き出し準備済みデータ。
#[derive(Clone, Debug)]
pub(super) struct PreparedElement {
    pub element_index: u32,
    pub groups: Vec<PreparedGroup>,
}

/// 3 形式の書き手が共有する評価済みシーン。
#[derive(Clone, Debug)]
pub(super) struct PreparedScene {
    pub coordinate_system: CoordinateSystem,
    pub origin_shifted: bool,
    pub origin: [f64; 3],
    pub extent: Option<Bounds>,
    pub exported_extent: Option<Bounds>,
    pub elements: Vec<PreparedElement>,
    pub total_triangles: u64,
    pub resolved_color_instances: u64,
    pub transparent_instances: u64,
}

#[inline]
pub(super) fn clean_f64(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

#[inline]
pub(super) fn clean_f32(v: f32) -> f32 {
    if v == 0.0 { 0.0 } else { v }
}

/// プロジェクト座標（Z が上）から glTF 右手系（Y が上）への回転 `(x, y, z) -> (x, z, -y)`。
#[inline]
pub(super) fn to_y_up_f64([x, y, z]: [f64; 3]) -> [f64; 3] {
    [clean_f64(x), clean_f64(z), clean_f64(-y)]
}

#[inline]
pub(super) fn to_f32_point([x, y, z]: [f64; 3]) -> Result<[f32; 3], Error> {
    let px = x as f32;
    let py = y as f32;
    let pz = z as f32;
    if !px.is_finite() || !py.is_finite() || !pz.is_finite() {
        return Err(Error::Invalid("f32_range"));
    }
    Ok([clean_f32(px), clean_f32(py), clean_f32(pz)])
}

#[inline]
pub(super) fn determinant_3x3(m: [f64; 12]) -> f64 {
    let [a, b, c, _, d, e, f, _, g, h, i, _] = m;
    a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
}

#[inline]
pub(super) fn apply_transform_rel(
    m: [f64; 12],
    v: [f32; 3],
    unit_scale: f64,
    chunk_delta_m: [f64; 3],
) -> Result<[f64; 3], Error> {
    let [lx, ly, lz] = v.map(f64::from);
    let [a, b, c, tx, d, e, f, ty, g, h, i, tz] = m;
    let rx = (a * lx + b * ly + c * lz + tx) * unit_scale;
    let ry = (d * lx + e * ly + f * lz + ty) * unit_scale;
    let rz = (g * lx + h * ly + i * lz + tz) * unit_scale;
    let out = [
        chunk_delta_m[0] + rx,
        chunk_delta_m[1] + ry,
        chunk_delta_m[2] + rz,
    ];
    if !out[0].is_finite() || !out[1].is_finite() || !out[2].is_finite() {
        return Err(Error::Invalid("coordinate"));
    }
    Ok(out)
}

/// 三角形の 3 頂点（出力座標系・`f64`）から正規化された単位法線を `libm::sqrt` で求める。
pub(super) fn unit_normal(p0: [f64; 3], p1: [f64; 3], p2: [f64; 3]) -> Option<[f32; 3]> {
    let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    let cx = e1[1] * e2[2] - e1[2] * e2[1];
    let cy = e1[2] * e2[0] - e1[0] * e2[2];
    let cz = e1[0] * e2[1] - e1[1] * e2[0];
    let len_sq = cx * cx + cy * cy + cz * cz;
    if !len_sq.is_finite() || len_sq == 0.0 {
        return None;
    }
    let len = libm::sqrt(len_sq);
    if !len.is_finite() || len == 0.0 {
        return None;
    }
    let nx = (cx / len) as f32;
    let ny = (cy / len) as f32;
    let nz = (cz / len) as f32;
    if !nx.is_finite() || !ny.is_finite() || !nz.is_finite() {
        return None;
    }
    let n = [clean_f32(nx), clean_f32(ny), clean_f32(nz)];
    let n_len = libm::sqrt(
        f64::from(n[0]) * f64::from(n[0])
            + f64::from(n[1]) * f64::from(n[1])
            + f64::from(n[2]) * f64::from(n[2]),
    );
    if !n_len.is_finite() || n_len == 0.0 {
        return None;
    }
    if (n_len - 1.0).abs() > 1e-4 {
        let rx = (f64::from(n[0]) / n_len) as f32;
        let ry = (f64::from(n[1]) / n_len) as f32;
        let rz = (f64::from(n[2]) / n_len) as f32;
        if !rx.is_finite() || !ry.is_finite() || !rz.is_finite() {
            return None;
        }
        return Some([clean_f32(rx), clean_f32(ry), clean_f32(rz)]);
    }
    Some(n)
}

#[inline]
pub(super) fn f32_point_eq(a: [f32; 3], b: [f32; 3]) -> bool {
    a[0].to_bits() == b[0].to_bits()
        && a[1].to_bits() == b[1].to_bits()
        && a[2].to_bits() == b[2].to_bits()
}

pub(super) fn validate_data(data: &Data, unit_scale: f64, cx: &mut Cx) -> Result<(), Error> {
    if !unit_scale.is_finite() || unit_scale <= 0.0 {
        return Err(Error::Invalid("unit_scale"));
    }
    if data.chunks.is_empty() && !data.instances.is_empty() {
        return Err(Error::Invalid("chunk"));
    }
    let mut last_start = 0u32;
    for (ci, chunk) in data.chunks.iter().enumerate() {
        cx.check(Kind::Work, 1)?;
        if ci == 0 && chunk.instances != 0 {
            return Err(Error::Invalid("starts"));
        }
        if chunk.instances < last_start || chunk.instances as usize > data.instances.len() {
            return Err(Error::Invalid("starts"));
        }
        last_start = chunk.instances;
        for v in chunk.origin {
            if !v.is_finite() || !(v * unit_scale).is_finite() {
                return Err(Error::Invalid("coordinate"));
            }
        }
    }
    for color in &data.colors {
        cx.check(Kind::Work, 1)?;
        for v in color.rgba {
            if !v.is_finite() || !(0.0..=1.0).contains(&v) {
                return Err(Error::Invalid("color"));
            }
        }
    }
    for mesh in &data.meshes {
        cx.check(
            Kind::Work,
            mesh.vertices.len() as u64 + mesh.triangles.len() as u64 + 1,
        )?;
        for &[x, y, z] in &mesh.vertices {
            if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                return Err(Error::Invalid("finite"));
            }
        }
        let vlen = mesh.vertices.len();
        for &[a, b, c] in &mesh.triangles {
            if a as usize >= vlen || b as usize >= vlen || c as usize >= vlen {
                return Err(Error::Invalid("vertex_reference"));
            }
        }
    }
    for inst in &data.instances {
        cx.check(Kind::Work, 1)?;
        if inst.mesh as usize >= data.meshes.len() || inst.color as usize >= data.colors.len() {
            return Err(Error::Invalid("instance_reference"));
        }
        if inst.element as usize >= data.elements.len() {
            return Err(Error::Invalid("element_reference"));
        }
        if !inst.transform.iter().all(|v| v.is_finite()) {
            return Err(Error::Invalid("finite"));
        }
        let det = determinant_3x3(inst.transform.map(f64::from));
        if !det.is_finite() || det == 0.0 {
            return Err(Error::Invalid("transform"));
        }
    }
    Ok(())
}

/// 入力 [`Data`] を検証し、メートル換算・原点移動・座標系変換・法線計算を行って要素ごとにまとめる。
pub(super) fn prepare(
    data: &Data,
    options: ExportOptions,
    cx: &mut Cx,
) -> Result<PreparedScene, Error> {
    validate_data(data, options.unit_scale, cx)?;
    let coordinate_system = match options.format {
        ExportFormat::Glb => CoordinateSystem::YUp,
        ExportFormat::Obj | ExportFormat::Stl => CoordinateSystem::ZUp,
    };

    // 要素ごとの (chunk_idx, inst_idx) を入力順に集める。
    let mut by_element: Vec<Vec<(usize, usize)>> = Vec::new();
    reserve(&mut by_element, data.elements.len(), 24, cx)?;
    by_element.resize_with(data.elements.len(), Vec::new);

    let mut ref_origin_doc: Option<[f64; 3]> = None;
    for (ci, chunk) in data.chunks.iter().enumerate() {
        let begin = chunk.instances as usize;
        let end = data
            .chunks
            .get(ci + 1)
            .map_or(data.instances.len(), |next| next.instances as usize);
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
            if ref_origin_doc.is_none() {
                ref_origin_doc = Some(chunk.origin);
            }
            let bucket = by_element
                .get_mut(inst.element as usize)
                .ok_or(Error::Invalid("element_reference"))?;
            reserve(bucket, 1, 16, cx)?;
            bucket.push((ci, inst_idx));
        }
    }

    let Some(ref_origin_doc) = ref_origin_doc else {
        return Ok(PreparedScene {
            coordinate_system,
            origin_shifted: false,
            origin: [0.0, 0.0, 0.0],
            extent: None,
            exported_extent: None,
            elements: Vec::new(),
            total_triangles: 0,
            resolved_color_instances: 0,
            transparent_instances: 0,
        });
    };

    let ref_origin_m = [
        ref_origin_doc[0] * options.unit_scale,
        ref_origin_doc[1] * options.unit_scale,
        ref_origin_doc[2] * options.unit_scale,
    ];
    if !ref_origin_m.iter().all(|v| v.is_finite()) {
        return Err(Error::Invalid("coordinate"));
    }

    // パス 1: 基準塊原点からの相対範囲（メートル・Z が上）を f64 で厳密に求める。
    let mut rel_bounds: Option<Bounds> = None;
    for entries in &by_element {
        for &(ci, inst_idx) in entries {
            let chunk = data.chunks.get(ci).ok_or(Error::Invalid("chunk"))?;
            let inst = data
                .instances
                .get(inst_idx)
                .ok_or(Error::Invalid("instance"))?;
            let mesh = data
                .meshes
                .get(inst.mesh as usize)
                .ok_or(Error::Invalid("mesh"))?;
            let chunk_delta_m = [
                (chunk.origin[0] - ref_origin_doc[0]) * options.unit_scale,
                (chunk.origin[1] - ref_origin_doc[1]) * options.unit_scale,
                (chunk.origin[2] - ref_origin_doc[2]) * options.unit_scale,
            ];
            if !chunk_delta_m.iter().all(|v| v.is_finite()) {
                return Err(Error::Invalid("coordinate"));
            }
            let m = inst.transform.map(f64::from);
            let flip = determinant_3x3(m) < 0.0;
            cx.check(Kind::Work, mesh.triangles.len() as u64 + 1)?;
            for &[a, b, c] in &mesh.triangles {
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
                let p0 = apply_transform_rel(m, v0, options.unit_scale, chunk_delta_m)?;
                let p1 = apply_transform_rel(m, v1, options.unit_scale, chunk_delta_m)?;
                let p2 = apply_transform_rel(m, v2, options.unit_scale, chunk_delta_m)?;
                if unit_normal(p0, p1, p2).is_none() {
                    continue;
                }
                union(&mut rel_bounds, [p0, p0]);
                union(&mut rel_bounds, [p1, p1]);
                union(&mut rel_bounds, [p2, p2]);
            }
        }
    }

    let Some([rel_min, rel_max]) = rel_bounds else {
        // すべての三角形が退化していた場合も診断を出して空シーンとして返す。
        let mut degenerate_count = 0u64;
        for entries in &by_element {
            for &(_, inst_idx) in entries {
                let inst = data
                    .instances
                    .get(inst_idx)
                    .ok_or(Error::Invalid("instance"))?;
                let mesh = data
                    .meshes
                    .get(inst.mesh as usize)
                    .ok_or(Error::Invalid("mesh"))?;
                degenerate_count = degenerate_count.saturating_add(mesh.triangles.len() as u64);
            }
        }
        report_degenerate(degenerate_count, cx)?;
        return Ok(PreparedScene {
            coordinate_system,
            origin_shifted: false,
            origin: [0.0, 0.0, 0.0],
            extent: None,
            exported_extent: None,
            elements: Vec::new(),
            total_triangles: 0,
            resolved_color_instances: 0,
            transparent_instances: 0,
        });
    };

    let world_min = [
        clean_f64(ref_origin_m[0] + rel_min[0]),
        clean_f64(ref_origin_m[1] + rel_min[1]),
        clean_f64(ref_origin_m[2] + rel_min[2]),
    ];
    let world_max = [
        clean_f64(ref_origin_m[0] + rel_max[0]),
        clean_f64(ref_origin_m[1] + rel_max[1]),
        clean_f64(ref_origin_m[2] + rel_max[2]),
    ];
    if !world_min.iter().chain(&world_max).all(|v| v.is_finite()) {
        return Err(Error::Invalid("coordinate"));
    }
    let max_abs = world_min
        .into_iter()
        .chain(world_max)
        .map(f64::abs)
        .fold(0.0_f64, f64::max);
    let origin_shifted = options.origin_shift && max_abs > ORIGIN_SHIFT_THRESHOLD_M;
    let rel_center = [
        rel_min[0] * 0.5 + rel_max[0] * 0.5,
        rel_min[1] * 0.5 + rel_max[1] * 0.5,
        rel_min[2] * 0.5 + rel_max[2] * 0.5,
    ];
    let origin = if origin_shifted {
        [
            clean_f64(ref_origin_m[0] + rel_center[0]),
            clean_f64(ref_origin_m[1] + rel_center[1]),
            clean_f64(ref_origin_m[2] + rel_center[2]),
        ]
    } else {
        [0.0, 0.0, 0.0]
    };
    if !origin.iter().all(|v| v.is_finite()) {
        return Err(Error::Invalid("coordinate"));
    }

    // パス 2: 要素ごと・色ごとに三角形を構築し、f32 頂点と単位法線を確定する。
    let mut elements = Vec::new();
    let mut final_rel_bounds: Option<Bounds> = None;
    let mut exported_extent: Option<Bounds> = None;
    let mut total_triangles = 0u64;
    let mut resolved_color_instances = 0u64;
    let mut transparent_instances = 0u64;
    let mut degenerate_count = 0u64;

    for (elem_idx, entries) in by_element.iter().enumerate() {
        if entries.is_empty() {
            continue;
        }
        let mut groups: Vec<PreparedGroup> = Vec::new();
        for &(ci, inst_idx) in entries {
            let chunk = data.chunks.get(ci).ok_or(Error::Invalid("chunk"))?;
            let inst = data
                .instances
                .get(inst_idx)
                .ok_or(Error::Invalid("instance"))?;
            let mesh = data
                .meshes
                .get(inst.mesh as usize)
                .ok_or(Error::Invalid("mesh"))?;
            let color = data
                .colors
                .get(inst.color as usize)
                .ok_or(Error::Invalid("instance_reference"))?;
            let chunk_delta_m = [
                (chunk.origin[0] - ref_origin_doc[0]) * options.unit_scale,
                (chunk.origin[1] - ref_origin_doc[1]) * options.unit_scale,
                (chunk.origin[2] - ref_origin_doc[2]) * options.unit_scale,
            ];
            let m = inst.transform.map(f64::from);
            let flip = determinant_3x3(m) < 0.0;
            let mut inst_triangles = 0u64;

            let group_pos = match groups.iter().position(|g| g.color_index == inst.color) {
                Some(pos) => pos,
                None => {
                    reserve(&mut groups, 1, 32, cx)?;
                    groups.push(PreparedGroup {
                        color_index: inst.color,
                        triangles: Vec::new(),
                    });
                    groups.len() - 1
                }
            };
            let group = groups
                .get_mut(group_pos)
                .ok_or(Error::Invalid("instance"))?;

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
                let r0 = apply_transform_rel(m, v0, options.unit_scale, chunk_delta_m)?;
                let r1 = apply_transform_rel(m, v1, options.unit_scale, chunk_delta_m)?;
                let r2 = apply_transform_rel(m, v2, options.unit_scale, chunk_delta_m)?;

                let shift = |r: [f64; 3]| -> [f64; 3] {
                    if origin_shifted {
                        [
                            r[0] - rel_center[0],
                            r[1] - rel_center[1],
                            r[2] - rel_center[2],
                        ]
                    } else {
                        [
                            r[0] + ref_origin_m[0],
                            r[1] + ref_origin_m[1],
                            r[2] + ref_origin_m[2],
                        ]
                    }
                };
                let s0 = shift(r0);
                let s1 = shift(r1);
                let s2 = shift(r2);
                let (o0, o1, o2) = match coordinate_system {
                    CoordinateSystem::YUp => (to_y_up_f64(s0), to_y_up_f64(s1), to_y_up_f64(s2)),
                    CoordinateSystem::ZUp => (s0, s1, s2),
                };
                let Some(normal) = unit_normal(o0, o1, o2) else {
                    degenerate_count = degenerate_count.saturating_add(1);
                    continue;
                };
                let f0 = to_f32_point(o0)?;
                let f1 = to_f32_point(o1)?;
                let f2 = to_f32_point(o2)?;
                if f32_point_eq(f0, f1) || f32_point_eq(f1, f2) || f32_point_eq(f2, f0) {
                    degenerate_count = degenerate_count.saturating_add(1);
                    continue;
                }
                union(&mut final_rel_bounds, [r0, r0]);
                union(&mut final_rel_bounds, [r1, r1]);
                union(&mut final_rel_bounds, [r2, r2]);
                let e0 = f0.map(f64::from);
                let e1 = f1.map(f64::from);
                let e2 = f2.map(f64::from);
                union(&mut exported_extent, [e0, e0]);
                union(&mut exported_extent, [e1, e1]);
                union(&mut exported_extent, [e2, e2]);
                reserve(&mut group.triangles, 1, 48, cx)?;
                group.triangles.push(PreparedTriangle {
                    positions: [f0, f1, f2],
                    normal,
                });
                inst_triangles += 1;
                total_triangles = total_triangles
                    .checked_add(1)
                    .ok_or(Error::Invalid("size"))?;
            }
            if inst_triangles > 0 {
                if !color.unresolved {
                    resolved_color_instances = resolved_color_instances.saturating_add(1);
                }
                if color.rgba[3] < 1.0 {
                    transparent_instances = transparent_instances.saturating_add(1);
                }
            }
        }
        groups.retain(|g| !g.triangles.is_empty());
        if !groups.is_empty() {
            cx.check(Kind::Elements, 1)?;
            reserve(&mut elements, 1, 32, cx)?;
            let element_index = u32::try_from(elem_idx).map_err(|_| Error::Invalid("size"))?;
            elements.push(PreparedElement {
                element_index,
                groups,
            });
        }
    }

    report_degenerate(degenerate_count, cx)?;

    let extent = final_rel_bounds
        .map(|[lo, hi]| {
            let min = [
                clean_f64(ref_origin_m[0] + lo[0]),
                clean_f64(ref_origin_m[1] + lo[1]),
                clean_f64(ref_origin_m[2] + lo[2]),
            ];
            let max = [
                clean_f64(ref_origin_m[0] + hi[0]),
                clean_f64(ref_origin_m[1] + hi[1]),
                clean_f64(ref_origin_m[2] + hi[2]),
            ];
            if !min.iter().chain(&max).all(|v| v.is_finite()) {
                return Err(Error::Invalid("coordinate"));
            }
            Ok([min, max])
        })
        .transpose()?;

    Ok(PreparedScene {
        coordinate_system,
        origin_shifted: origin_shifted && extent.is_some(),
        origin: if extent.is_some() {
            origin
        } else {
            [0.0, 0.0, 0.0]
        },
        extent,
        exported_extent,
        elements,
        total_triangles,
        resolved_color_instances,
        transparent_instances,
    })
}

pub(super) fn report_degenerate(count: u64, cx: &mut Cx) -> Result<(), Error> {
    for _ in 0..count {
        cx.check(Kind::Work, 1)?;
        cx.report(
            Diagnostic::new(codes::SCENE3D_SHAPE_DROPPED).with("reason", "degenerate_triangle"),
        );
    }
    Ok(())
}

/// 出力形式で表せない属性の欠落を診断する。
pub(super) fn report_dropped_attribute(
    format: ExportFormat,
    attribute: &'static str,
    count: u64,
    cx: &mut Cx,
) -> Result<(), Error> {
    for _ in 0..count {
        cx.check(Kind::Work, 1)?;
        cx.report(
            Diagnostic::new(codes::SCENE3D_EXPORT_ATTRIBUTE_DROPPED)
                .with("format", format.as_str())
                .with("attribute", attribute),
        );
    }
    Ok(())
}

/// 検査済みの [`Reader`] から [`Data`] を構築する。
pub(super) fn reader_to_data(reader: &Reader<'_>, cx: &mut Cx) -> Result<Data, Error> {
    let mut data = Data::default();

    let chunk_origins = reader
        .column(l::CHUNK_ORIGINS)
        .ok_or(Error::Invalid("column"))?;
    let chunk_bounds = reader
        .column(l::CHUNK_BOUNDS)
        .ok_or(Error::Invalid("column"))?;
    let chunk_instances = reader
        .column(l::CHUNK_INSTANCES)
        .ok_or(Error::Invalid("column"))?;
    let n_chunks = usize::try_from(reader.chunks).map_err(|_| Error::Invalid("size"))?;
    reserve(&mut data.chunks, n_chunks, 64, cx)?;
    for row in 0..u64::from(reader.chunks) {
        cx.check(Kind::Work, 1)?;
        let origin = [
            chunk_origins.f64(row * 3).ok_or(Error::Invalid("column"))?,
            chunk_origins
                .f64(row * 3 + 1)
                .ok_or(Error::Invalid("column"))?,
            chunk_origins
                .f64(row * 3 + 2)
                .ok_or(Error::Invalid("column"))?,
        ];
        let mut bounds = [0.0f32; 6];
        for (axis, slot) in bounds.iter_mut().enumerate() {
            *slot = chunk_bounds
                .f32(row * 6 + axis as u64)
                .ok_or(Error::Invalid("column"))?;
        }
        let instances = chunk_instances.u32(row).ok_or(Error::Invalid("column"))?;
        data.chunks.push(Chunk {
            origin,
            bounds,
            instances,
        });
    }

    let n_meshes = reader
        .column(l::MESH_VERTICES)
        .ok_or(Error::Invalid("column"))?
        .rows();
    reserve(
        &mut data.meshes,
        usize::try_from(n_meshes).map_err(|_| Error::Invalid("size"))?,
        96,
        cx,
    )?;
    for row in 0..n_meshes {
        cx.check(Kind::Work, 1)?;
        let view = reader.mesh(row)?;
        let mut vertices = Vec::new();
        let v_count = usize::try_from(view.vertices.rows()).map_err(|_| Error::Invalid("size"))?;
        reserve(&mut vertices, v_count, 12, cx)?;
        for vi in 0..view.vertices.rows() {
            cx.check(Kind::Work, 1)?;
            vertices.push([
                view.vertices.f32(vi * 3).ok_or(Error::Invalid("column"))?,
                view.vertices
                    .f32(vi * 3 + 1)
                    .ok_or(Error::Invalid("column"))?,
                view.vertices
                    .f32(vi * 3 + 2)
                    .ok_or(Error::Invalid("column"))?,
            ]);
        }
        let mut triangles = Vec::new();
        let t_count = usize::try_from(view.triangles.rows()).map_err(|_| Error::Invalid("size"))?;
        reserve(&mut triangles, t_count, 12, cx)?;
        for ti in 0..view.triangles.rows() {
            cx.check(Kind::Work, 1)?;
            triangles.push([
                view.triangles.u32(ti * 3).ok_or(Error::Invalid("column"))?,
                view.triangles
                    .u32(ti * 3 + 1)
                    .ok_or(Error::Invalid("column"))?,
                view.triangles
                    .u32(ti * 3 + 2)
                    .ok_or(Error::Invalid("column"))?,
            ]);
        }
        data.meshes.push(Mesh {
            vertices,
            triangles,
            edges: Vec::new(),
        });
    }

    let n_instances = reader
        .column(l::INSTANCE_MESHES)
        .ok_or(Error::Invalid("column"))?
        .rows();
    reserve(
        &mut data.instances,
        usize::try_from(n_instances).map_err(|_| Error::Invalid("size"))?,
        64,
        cx,
    )?;
    for row in 0..n_instances {
        cx.check(Kind::Work, 1)?;
        let inst: Instance = reader.instance(row)?;
        data.instances.push(inst);
    }

    let n_elements = reader
        .column(l::ELEMENT_IDS)
        .ok_or(Error::Invalid("column"))?
        .rows();
    reserve(
        &mut data.elements,
        usize::try_from(n_elements).map_err(|_| Error::Invalid("size"))?,
        128,
        cx,
    )?;
    for row in 0..n_elements {
        cx.check(Kind::Work, 1)?;
        let view = reader.element(row)?;
        cx.check(
            Kind::DecodedBytes,
            view.id.len() as u64 + view.class.len() as u64 + view.name.len() as u64,
        )?;
        data.elements.push(Element {
            id: view.id.to_owned(),
            class: view.class.to_owned(),
            name: view.name.to_owned(),
            storey: view.storey,
        });
    }

    let color_rgba = reader
        .column(l::COLOR_RGBA)
        .ok_or(Error::Invalid("column"))?;
    let color_flags = reader
        .column(l::COLOR_FLAGS)
        .ok_or(Error::Invalid("column"))?;
    let n_colors = color_rgba.rows();
    reserve(
        &mut data.colors,
        usize::try_from(n_colors).map_err(|_| Error::Invalid("size"))?,
        32,
        cx,
    )?;
    for row in 0..n_colors {
        cx.check(Kind::Work, 1)?;
        let rgba = [
            color_rgba.f32(row * 4).ok_or(Error::Invalid("column"))?,
            color_rgba
                .f32(row * 4 + 1)
                .ok_or(Error::Invalid("column"))?,
            color_rgba
                .f32(row * 4 + 2)
                .ok_or(Error::Invalid("column"))?,
            color_rgba
                .f32(row * 4 + 3)
                .ok_or(Error::Invalid("column"))?,
        ];
        let flag = *color_flags
            .bytes()
            .get(row as usize)
            .ok_or(Error::Invalid("column"))?;
        data.colors.push(Color {
            rgba,
            unresolved: flag & l::color_flag::UNRESOLVED != 0,
        });
    }

    Ok(data)
}

/// `f32` を決定的な最短 10 進表記へ書く。`-0.0` は `0` にそろえる。
pub(super) fn write_f32(out: &mut String, value: f32) -> Result<(), Error> {
    if !value.is_finite() {
        return Err(Error::Invalid("finite"));
    }
    let v = clean_f32(value);
    if v == 0.0 {
        out.push('0');
        return Ok(());
    }
    let abs = v.abs();
    if !(1e-6_f32..1e21_f32).contains(&abs) {
        let _ = write!(out, "{v:e}");
    } else {
        let _ = write!(out, "{v}");
    }
    Ok(())
}

/// `f64` を決定的な最短 10 進表記へ書く。`-0.0` は `0` にそろえる。
pub(super) fn write_f64(out: &mut String, value: f64) -> Result<(), Error> {
    if !value.is_finite() {
        return Err(Error::Invalid("finite"));
    }
    let v = clean_f64(value);
    if v == 0.0 {
        out.push('0');
        return Ok(());
    }
    let abs = v.abs();
    if !(1e-6_f64..1e21_f64).contains(&abs) {
        let _ = write!(out, "{v:e}");
    } else {
        let _ = write!(out, "{v}");
    }
    Ok(())
}

/// glTF の JSON チャンクを書くための最小・決定的な JSON ライター。
#[derive(Default)]
pub(super) struct JsonWriter {
    pub out: String,
    first: Vec<bool>,
    after_key: bool,
}

impl JsonWriter {
    pub fn new() -> Self {
        Self::default()
    }

    fn sep(&mut self) {
        if self.after_key {
            self.after_key = false;
            return;
        }
        if let Some(first) = self.first.last_mut() {
            if *first {
                *first = false;
            } else {
                self.out.push(',');
            }
        }
    }

    pub fn begin_object(&mut self) {
        self.sep();
        self.out.push('{');
        self.first.push(true);
    }

    pub fn end_object(&mut self) {
        self.first.pop();
        self.out.push('}');
    }

    pub fn begin_array(&mut self) {
        self.sep();
        self.out.push('[');
        self.first.push(true);
    }

    pub fn end_array(&mut self) {
        self.first.pop();
        self.out.push(']');
    }

    pub fn key(&mut self, name: &str) {
        self.sep();
        write_json_string(&mut self.out, name);
        self.out.push(':');
        self.after_key = true;
    }

    pub fn string(&mut self, value: &str) {
        self.sep();
        write_json_string(&mut self.out, value);
    }

    pub fn uint(&mut self, value: u64) {
        self.sep();
        let _ = write!(self.out, "{value}");
    }

    pub fn bool_val(&mut self, value: bool) {
        self.sep();
        self.out.push_str(if value { "true" } else { "false" });
    }

    pub fn f32_val(&mut self, value: f32) -> Result<(), Error> {
        self.sep();
        write_f32(&mut self.out, value)
    }

    pub fn f64_val(&mut self, value: f64) -> Result<(), Error> {
        self.sep();
        write_f64(&mut self.out, value)
    }

    /// 出力バイト長が上限・予算を超えないか確認する。
    pub fn check_budget(&self, cx: &mut Cx) -> Result<(), Error> {
        let len = self.out.len() as u64;
        if len > MAX_BYTES {
            return Err(Error::Invalid("size"));
        }
        cx.check(Kind::Work, 1)?;
        Ok(())
    }
}

fn write_json_string(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}
