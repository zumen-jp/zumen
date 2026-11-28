//! メッシュを図面の近くの座標へ移し、見る深さで切って投影する。

use zumen_base::{Cx, Kind};
use zumen_geom2d::topology::{
    Grid, Point, RegionDiscard, RegionFill, RegionOperation, boolean_regions,
};
use zumen_geom3d::{Failure, Mesh, MeshSection, Plane, Transform, Xy, Xyz, add, dot, scale, sub};

use super::{
    Frame,
    budget::{charge, push, reserve, topology, work},
    output::{DropKind, Dropped},
    visibility::{Surface, Vertex, VertexOrigin},
};
use crate::evaluation::MeshPart;

#[derive(Clone, Debug)]
pub(super) struct Edge {
    pub vertices: [Vertex; 2],
    pub origins: [VertexOrigin; 2],
    pub source: usize,
    pub cut: bool,
}

#[derive(Default)]
pub(super) struct Projected {
    pub surfaces: Vec<Surface>,
    pub edges: Vec<Edge>,
    pub dropped: Vec<Dropped>,
    pub snapped: u64,
    pub collapsed_edges: u64,
    pub collapsed_contours: u64,
}

fn positive_zero_xy([x, y]: Xy) -> Xy {
    [
        if x == 0.0 { 0.0 } else { x },
        if y == 0.0 { 0.0 } else { y },
    ]
}

pub(super) fn push_dropped(
    out: &mut Vec<Dropped>,
    kind: DropKind,
    source: usize,
    point: Xy,
    ends: [Xy; 2],
    cx: &mut Cx<'_>,
) -> Result<(), Failure> {
    push(
        out,
        Dropped {
            kind,
            source,
            point: positive_zero_xy(point),
            ends: [positive_zero_xy(ends[0]), positive_zero_xy(ends[1])],
        },
        64,
        cx,
    )
}

/// 投影前の局所辺が見る向きに厳密に平行（図面平面の 2 軸に直交）か判定する。
///
/// 配置の移動と図面の原点の差を足す前に向きだけで調べるため、大きな座標や斜めの鉛直面でも
/// 浮動小数の丸めによって架空の投影長を作らない。微小な傾きを許容差で丸め込むことはしない。
pub(super) fn parallel_to_view(a: Xyz, b: Xyz, placement: Transform, frame: Frame) -> bool {
    let delta = sub(b, a);
    let [right, up, _] = frame.axes();
    let orthogonal = |v: Xyz| dot(v, right) == 0.0 && dot(v, up) == 0.0;
    match [delta[0] == 0.0, delta[1] == 0.0, delta[2] == 0.0] {
        [true, true, true] => true,
        [false, true, true] => orthogonal(placement.column(0)),
        [true, false, true] => orthogonal(placement.column(1)),
        [true, true, false] => orthogonal(placement.column(2)),
        _ => orthogonal(placement.vector(delta)),
    }
}

impl Projected {
    fn vertex(&mut self, p: Xyz, grid: Grid) -> Result<Vertex, Failure> {
        let snap = grid
            .snap([p[0], p[1]])
            .map_err(|_| Failure::Invalid("drawing_grid"))?;
        self.snapped += u64::from(snap.offset != [0.0, 0.0]);
        Ok(Vertex {
            point: snap.point,
            depth: p[2],
        })
    }

    fn edge(
        &mut self,
        ends: [Xyz; 2],
        origins: [VertexOrigin; 2],
        source: usize,
        cut: bool,
        grid: Grid,
        cx: &mut Cx<'_>,
    ) -> Result<(), Failure> {
        if ends[0][0] == ends[1][0] && ends[0][1] == ends[1][1] {
            return Ok(());
        }
        let vertices = [self.vertex(ends[0], grid)?, self.vertex(ends[1], grid)?];
        if vertices[0].point == vertices[1].point {
            self.collapsed_edges += 1;
            let point = grid
                .position(vertices[0].point)
                .map_err(|_| Failure::Invalid("drawing_grid"))?;
            push_dropped(
                &mut self.dropped,
                DropKind::ProjectedEdge,
                source,
                point,
                [[ends[0][0], ends[0][1]], [ends[1][0], ends[1][1]]],
                cx,
            )?;
            return Ok(());
        }
        cx.check(Kind::Segments, 1)?;
        push(
            &mut self.edges,
            Edge {
                vertices,
                origins,
                source,
                cut,
            },
            80,
            cx,
        )
    }
}

pub(super) fn part(
    part: &MeshPart,
    frame: Frame,
    units: f64,
    grid: Grid,
    source: usize,
    cx: &mut Cx<'_>,
) -> Result<Projected, Failure> {
    part_mesh(&part.mesh, part.placement, frame, units, grid, source, cx)
}

fn part_mesh(
    original: &Mesh,
    placement: Transform,
    frame: Frame,
    units: f64,
    grid: Grid,
    source: usize,
    cx: &mut Cx<'_>,
) -> Result<Projected, Failure> {
    let mut result = Projected::default();
    work(
        cx,
        (original.positions.len() + original.triangles.len() + original.edges.len()) as u64,
    )?;
    let mut mesh = Mesh::default();
    reserve(&mut mesh.positions, original.positions.len(), 24, cx)?;
    reserve(&mut mesh.triangles, original.triangles.len(), 12, cx)?;
    let origin = frame.origin();
    let offset = sub(
        placement.column(3),
        scale([origin.x, origin.y, origin.z], units),
    );
    for p in &original.positions {
        // 局所の点を絶対座標へ足す前に、配置と図面の原点の差を求める。
        let relative = scale(add(placement.vector(*p), offset), 1.0 / units);
        mesh.positions.push(frame.project_offset(relative)?);
    }
    let mirrored = placement.determinant() < 0.0;
    mesh.triangles.extend(
        original
            .triangles
            .iter()
            .map(|t| if mirrored { [t[2], t[1], t[0]] } else { *t }),
    );
    mesh.validate()?;
    if frame.is_section() {
        let paths = MeshSection.paths(
            &mesh,
            &Plane {
                origin: [0.0; 3],
                normal: [0.0, 0.0, 1.0],
            },
            cx,
        )?;
        let mut rings = Vec::new();
        for path in paths {
            work(cx, path.points.len() as u64 * 8)?;
            let raw_start = path.points.first().copied().unwrap_or([0.0, 0.0]);
            let raw_end = path.points.last().copied().unwrap_or(raw_start);
            let mut points = Vec::new();
            reserve(&mut points, path.points.len(), 16, cx)?;
            for p in path.points {
                points.push(result.vertex([p[0], p[1], 0.0], grid)?.point);
            }
            points.dedup();
            let points = simplify(points, path.closed)?;
            let n = points.len();
            if n < if path.closed { 3 } else { 2 } {
                result.collapsed_contours += 1;
                let point = match points.first().copied() {
                    Some(p) => grid
                        .position(p)
                        .map_err(|_| Failure::Invalid("drawing_grid"))?,
                    None => raw_start,
                };
                push_dropped(
                    &mut result.dropped,
                    DropKind::CutContour,
                    source,
                    point,
                    [raw_start, raw_end],
                    cx,
                )?;
                continue;
            }
            let edges = if path.closed { n } else { n.saturating_sub(1) };
            for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)).take(edges) {
                let vertices = [a, b].map(|point| Vertex { point, depth: 0.0 });
                if vertices[0].point == vertices[1].point {
                    result.collapsed_contours += 1;
                    let point = grid
                        .position(a)
                        .map_err(|_| Failure::Invalid("drawing_grid"))?;
                    push_dropped(
                        &mut result.dropped,
                        DropKind::CutContour,
                        source,
                        point,
                        [point, point],
                        cx,
                    )?;
                    continue;
                }
                cx.check(Kind::Segments, 1)?;
                push(
                    &mut result.edges,
                    Edge {
                        vertices,
                        origins: [VertexOrigin::NONE; 2],
                        source,
                        cut: true,
                    },
                    80,
                    cx,
                )?;
            }
            if path.closed {
                push(&mut rings, points, 24, cx)?;
            }
        }
        if !rings.is_empty() {
            let mut slices = Vec::new();
            reserve(&mut slices, rings.len(), 16, cx)?;
            slices.extend(rings.iter().map(Vec::as_slice));
            let regions = boolean_regions(
                &slices,
                &[],
                RegionOperation::Union,
                RegionFill::NonZero,
                |c| charge(cx, c),
            )
            .map_err(topology)?;
            result.snapped += regions.adjustments.len() as u64;
            result.collapsed_contours += regions.discarded.len() as u64;
            for discard in regions.discarded {
                let (point, ends) = discarded_position(&rings, discard, grid)?;
                push_dropped(
                    &mut result.dropped,
                    DropKind::CutContour,
                    source,
                    point,
                    ends,
                    cx,
                )?;
            }
            for region in regions.regions {
                push(
                    &mut result.surfaces,
                    Surface::Cap {
                        region,
                        source: Some(source),
                    },
                    128,
                    cx,
                )?;
            }
        }
    }
    for triangle in &mesh.triangles {
        work(cx, 16)?;
        let points = mesh
            .triangle(*triangle)
            .ok_or(Failure::Invalid("drawing_index"))?;
        let mut buffer = [ClipPoint::ZERO; 8];
        for (slot, (xyz, index)) in buffer.iter_mut().zip(points.into_iter().zip(*triangle)) {
            *slot = ClipPoint {
                xyz,
                origin: VertexOrigin::mesh(index),
            };
        }
        let (buffer, n) = clip_polygon(buffer, 3, &mesh.positions, 0.0, true)?;
        let (buffer, n) = clip_polygon(buffer, n, &mesh.positions, -frame.depth(), false)?;
        if n < 3 {
            continue;
        }
        let first_vertex = result.vertex(buffer[0].xyz, grid)?;
        let first_origin = buffer[0].origin;
        for pair in buffer
            .get(1..n)
            .ok_or(Failure::Invalid("drawing_polygon"))?
            .windows(2)
        {
            let [a, b] = pair else {
                return Err(Failure::Invalid("drawing_polygon"));
            };
            let vertices = [
                first_vertex,
                result.vertex(a.xyz, grid)?,
                result.vertex(b.xyz, grid)?,
            ];
            let origins = [first_origin, a.origin, b.origin];
            push(
                &mut result.surfaces,
                Surface::Triangle {
                    vertices,
                    origins,
                    source: Some(source),
                },
                128,
                cx,
            )?;
        }
    }
    for edge in &original.edges {
        work(cx, 8)?;
        let local_a = *original
            .positions
            .get(edge[0] as usize)
            .ok_or(Failure::Invalid("drawing_index"))?;
        let local_b = *original
            .positions
            .get(edge[1] as usize)
            .ok_or(Failure::Invalid("drawing_index"))?;
        if parallel_to_view(local_a, local_b, placement, frame) {
            continue;
        }
        let a = *mesh
            .positions
            .get(edge[0] as usize)
            .ok_or(Failure::Invalid("drawing_index"))?;
        let b = *mesh
            .positions
            .get(edge[1] as usize)
            .ok_or(Failure::Invalid("drawing_index"))?;
        if let Some(clipped) = clip_edge_with_origins([a, b], *edge, frame.depth())? {
            result.edge(clipped.ends, clipped.origins, source, false, grid, cx)?;
        }
    }
    Ok(result)
}

fn discarded_position(
    rings: &[Vec<Point>],
    discard: RegionDiscard,
    grid: Grid,
) -> Result<(Xy, [Xy; 2]), Failure> {
    let pos = |p: Point| {
        grid.position(p)
            .map_err(|_| Failure::Invalid("drawing_grid"))
    };
    match discard {
        RegionDiscard::Open { segment, .. } => {
            let start = pos(segment.start)?;
            let end = pos(segment.end)?;
            Ok((start, [start, end]))
        }
        RegionDiscard::Degenerate(location) => {
            let Some(ring) = rings.get(location.contour as usize) else {
                return Ok(([0.0, 0.0], [[0.0, 0.0]; 2]));
            };
            let Some(&first) = ring.first() else {
                return Ok(([0.0, 0.0], [[0.0, 0.0]; 2]));
            };
            let (a, b) = match location.edge.and_then(|e| usize::try_from(e).ok()) {
                Some(index) if index < ring.len() => {
                    let start = ring.get(index).copied().unwrap_or(first);
                    let end = ring.get((index + 1) % ring.len()).copied().unwrap_or(start);
                    (start, end)
                }
                _ => (first, ring.last().copied().unwrap_or(first)),
            };
            let start = pos(a)?;
            let end = pos(b)?;
            Ok((start, [start, end]))
        }
    }
}

// 三角形に分けた辺との交点を除き、同じ直線上の中間点で ID の順を変えない。
fn simplify(mut points: Vec<Point>, closed: bool) -> Result<Vec<Point>, Failure> {
    fn at(points: &[Point], index: usize) -> Result<Point, Failure> {
        points
            .get(index)
            .copied()
            .ok_or(Failure::Invalid("drawing_contour"))
    }
    fn middle(a: Point, b: Point, c: Point) -> bool {
        let [ax, ay] = a.coordinates();
        let [bx, by] = b.coordinates();
        let [cx, cy] = c.coordinates();
        let [x, y, u, v] = [bx - ax, by - ay, cx - bx, cy - by].map(i128::from);
        x * v == y * u && x * u + y * v >= 0
    }
    let mut used = 0;
    for i in 0..points.len() {
        let p = at(&points, i)?;
        while used >= 2 && middle(at(&points, used - 2)?, at(&points, used - 1)?, p) {
            used -= 1;
        }
        *points
            .get_mut(used)
            .ok_or(Failure::Invalid("drawing_contour"))? = p;
        used += 1;
    }
    points.truncate(used);
    let mut first = 0;
    if closed {
        loop {
            let n = points.len();
            if n - first < 3 {
                break;
            }
            if middle(
                at(&points, n - 2)?,
                at(&points, n - 1)?,
                at(&points, first)?,
            ) {
                points.pop();
            } else if middle(
                at(&points, n - 1)?,
                at(&points, first)?,
                at(&points, first + 1)?,
            ) {
                first += 1;
            } else {
                break;
            }
        }
    }
    points.drain(..first);
    Ok(points)
}

fn between(a: Xyz, b: Xyz, t: f64) -> Result<Xyz, Failure> {
    // 座標が等しい軸はその値を保つ。垂直辺を深さで切ったときに投影上の長さを作らない。
    let coordinate = |a, b| if a == b { a } else { a * (1.0 - t) + b * t };
    let p = [
        coordinate(a[0], b[0]),
        coordinate(a[1], b[1]),
        coordinate(a[2], b[2]),
    ];
    if p.into_iter().all(f64::is_finite) {
        Ok(p)
    } else {
        Err(Failure::Invalid("drawing_coordinate"))
    }
}

/// 端点を正規の順に並べてから奥行き平面で切り、三角形の辺と投影辺でビット一致する交点を作る。
fn clip_at_depth(a: Xyz, b: Xyz, limit: f64) -> Result<Xyz, Failure> {
    let (p, q) = if a.map(f64::to_bits) <= b.map(f64::to_bits) {
        (a, b)
    } else {
        (b, a)
    };
    let denominator = q[2] - p[2];
    if !denominator.is_finite() || denominator == 0.0 {
        return Err(Failure::Invalid("drawing_depth"));
    }
    let mut point = between(p, q, (limit - p[2]) / denominator)?;
    point[2] = limit;
    Ok(point)
}

#[derive(Clone, Copy)]
struct ClipPoint {
    xyz: Xyz,
    origin: VertexOrigin,
}

impl ClipPoint {
    const ZERO: Self = Self {
        xyz: [0.0; 3],
        origin: VertexOrigin::NONE,
    };
}

fn original_edge(a: VertexOrigin, b: VertexOrigin) -> Option<[u32; 2]> {
    match (a.mesh_index(), b.mesh_index()) {
        (Some(u), Some(v)) if u != v => Some([u, v]),
        (Some(w), None) => b.near_clip_edge().filter(|&[u, v]| w == u || w == v),
        (None, Some(w)) => a.near_clip_edge().filter(|&[u, v]| w == u || w == v),
        _ => None,
    }
}

fn clip_polygon(
    input: [ClipPoint; 8],
    count: usize,
    positions: &[Xyz],
    limit: f64,
    less: bool,
) -> Result<([ClipPoint; 8], usize), Failure> {
    let mut out = [ClipPoint::ZERO; 8];
    let mut n = 0;
    let input = input
        .get(..count)
        .ok_or(Failure::Invalid("drawing_polygon"))?;
    for (&a, &b) in input.iter().zip(input.iter().cycle().skip(1)).take(count) {
        let inside = |p: Xyz| if less { p[2] <= limit } else { p[2] >= limit };
        let mut append = |p| -> Result<(), Failure> {
            let slot = out.get_mut(n).ok_or(Failure::Invalid("drawing_polygon"))?;
            *slot = p;
            n += 1;
            Ok(())
        };
        if inside(a.xyz) {
            append(a)?;
        }
        if inside(a.xyz) != inside(b.xyz) {
            let crossed = if let Some([u, v]) = original_edge(a.origin, b.origin) {
                let pa = *positions
                    .get(u as usize)
                    .ok_or(Failure::Invalid("drawing_index"))?;
                let pb = *positions
                    .get(v as usize)
                    .ok_or(Failure::Invalid("drawing_index"))?;
                ClipPoint {
                    xyz: clip_at_depth(pa, pb, limit)?,
                    origin: VertexOrigin::clip(u, v, less),
                }
            } else {
                ClipPoint {
                    xyz: clip_at_depth(a.xyz, b.xyz, limit)?,
                    origin: VertexOrigin::NONE,
                }
            };
            append(crossed)?;
        }
    }
    Ok((out, n))
}

struct ClippedEdge {
    ends: [Xyz; 2],
    origins: [VertexOrigin; 2],
}

fn clip_edge_with_origins(
    [a, b]: [Xyz; 2],
    edge: [u32; 2],
    depth: f64,
) -> Result<Option<ClippedEdge>, Failure> {
    if !a.into_iter().chain(b).all(f64::is_finite) {
        return Err(Failure::Invalid("drawing_coordinate"));
    }
    let far = -depth;
    let lo_z = a[2].min(b[2]);
    let hi_z = a[2].max(b[2]);
    if (lo_z >= 0.0 && hi_z > 0.0) || (hi_z <= far && lo_z < far) {
        return Ok(None);
    }
    let end = |p: Xyz, vertex: u32| -> Result<(Xyz, VertexOrigin), Failure> {
        if p[2] > 0.0 {
            Ok((
                clip_at_depth(a, b, 0.0)?,
                VertexOrigin::clip(edge[0], edge[1], true),
            ))
        } else if p[2] < far {
            Ok((
                clip_at_depth(a, b, far)?,
                VertexOrigin::clip(edge[0], edge[1], false),
            ))
        } else {
            Ok((p, VertexOrigin::mesh(vertex)))
        }
    };
    let (pa, oa) = end(a, edge[0])?;
    let (pb, ob) = end(b, edge[1])?;
    Ok(Some(ClippedEdge {
        ends: [pa, pb],
        origins: [oa, ob],
    }))
}

pub(super) fn clip_edge([a, b]: [Xyz; 2], depth: f64) -> Result<Option<[Xyz; 2]>, Failure> {
    Ok(clip_edge_with_origins([a, b], [u32::MAX, u32::MAX], depth)?.map(|c| c.ends))
}

#[cfg(test)]
mod tests {
    use super::*;
    use zumen_base::{Budget, CancelToken, Diagnostics};

    #[test]
    fn a_vertical_edge_and_a_tilted_edge_have_distinct_subgrid_outcomes() {
        let (mut budget, mut diagnostics, cancel) =
            (Budget::default(), Diagnostics::new(), CancelToken::new());
        let mut cx = Cx::new(&mut budget, &mut diagnostics, &cancel);
        for offset in [0., 1_000_000., -1_000_000.] {
            for (tolerance, collapsed) in [(0.01, 1), (0.001, 0)] {
                let grid = Grid::new([0.; 2], tolerance).unwrap();
                let start = [offset, 0., -2.];
                let mut out = Projected::default();
                out.edge(
                    [start, [offset, 0., 0.]],
                    [VertexOrigin::NONE; 2],
                    0,
                    false,
                    grid,
                    &mut cx,
                )
                .unwrap();
                assert_eq!(out.collapsed_edges, 0);
                assert!(out.edges.is_empty());
                // 奥行きだけが異なる辺に対し、0.8 µm の傾きは異なる投影点を持つ。
                out.edge(
                    [start, [offset + 0.0008, 0., 0.]],
                    [VertexOrigin::NONE; 2],
                    0,
                    false,
                    grid,
                    &mut cx,
                )
                .unwrap();
                assert_eq!(out.collapsed_edges, collapsed);
                assert_eq!(out.edges.is_empty(), collapsed > 0);
                assert_eq!(out.dropped.len() as u64, collapsed);
            }
        }
    }

    #[test]
    fn pre_projection_axis_parallel_and_tilted_edges_are_distinguished_across_views_and_large_coords()
     {
        use super::super::{Side, View};
        use zumen_crs::ProjectPoint;

        let (mut budget, mut diagnostics, cancel) =
            (Budget::default(), Diagnostics::new(), CancelToken::new());
        let mut cx = Cx::new(&mut budget, &mut diagnostics, &cancel);

        let angles: &[(f64, f64)] = &[
            (1.0, 0.0),
            (0.6, 0.8),
            (libm::cos(0.5), libm::sin(0.5)),
            (
                libm::cos(core::f64::consts::FRAC_PI_4),
                libm::sin(core::f64::consts::FRAC_PI_4),
            ),
        ];
        for base in [
            [0.0, 0.0, 0.0],
            [1_000_000.0, -2_000_000.0, 3_000.0],
            [1e9, 2e9, 3_000.0],
        ] {
            for depth in [500.0, 2_000.0] {
                for &(c, s) in angles {
                    for (side, section) in [(Side::Right, true), (Side::Left, false)] {
                        let view = View::Vertical {
                            start: ProjectPoint {
                                x: base[0],
                                y: base[1],
                                z: base[2],
                            },
                            end: ProjectPoint {
                                x: base[0] + c * 1000.0,
                                y: base[1] + s * 1000.0,
                                z: base[2],
                            },
                            side,
                            depth,
                            section,
                        };
                        let frame = view.frame().unwrap();
                        let [right, up, normal] = frame.axes();
                        // 局所 Z が見る向き、局所 X・Y が図面平面に一致する配置。
                        let placement = Transform([
                            [
                                right[0],
                                up[0],
                                normal[0],
                                base[0] * 0.001 + normal[0] * -0.1,
                            ],
                            [
                                right[1],
                                up[1],
                                normal[1],
                                base[1] * 0.001 + normal[1] * -0.1,
                            ],
                            [
                                right[2],
                                up[2],
                                normal[2],
                                base[2] * 0.001 + normal[2] * -0.1,
                            ],
                        ]);
                        for (tolerance, tilted_collapsed) in [(0.01, 1u64), (0.001, 0u64)] {
                            let grid = Grid::new([0.0; 2], tolerance).unwrap();
                            // 見る向きに厳密平行な局所辺は、大きな座標・斜め断面でも縮退にしない。
                            let parallel_mesh = Mesh {
                                positions: vec![[0.1, 0.2, -0.2], [0.1, 0.2, 0.1]],
                                triangles: vec![],
                                edges: vec![[0, 1]],
                            };
                            let out = part_mesh(
                                &parallel_mesh,
                                placement,
                                frame,
                                0.001,
                                grid,
                                0,
                                &mut cx,
                            )
                            .unwrap();
                            assert_eq!(out.collapsed_edges, 0);
                            assert!(out.edges.is_empty());
                            assert!(out.dropped.is_empty());

                            // 実際に 0.8 µm の傾きを持つ辺は粗い格子で縮退を記録し、細かい格子で描く。
                            let tilted_mesh = Mesh {
                                positions: vec![[0.1, 0.2, -0.2], [0.1 + 8e-7, 0.2, 0.0]],
                                triangles: vec![],
                                edges: vec![[0, 1]],
                            };
                            let out =
                                part_mesh(&tilted_mesh, placement, frame, 0.001, grid, 0, &mut cx)
                                    .unwrap();
                            assert_eq!(out.collapsed_edges, tilted_collapsed);
                            assert_eq!(out.dropped.len() as u64, tilted_collapsed);
                            assert_eq!(out.edges.len() as u64, 1 - tilted_collapsed);
                            if tilted_collapsed == 1 {
                                assert_eq!(out.dropped[0].kind, DropKind::ProjectedEdge);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn canonical_depth_clip_matches_between_reversed_edge_and_triangle_polygon() {
        let positions = [
            [12345.6789012345, -9876.5432109876, 150.25],
            [12350.1234567891, -9870.9876543211, -750.75],
            [12360.0, -9880.0, -100.0],
        ];
        let depth = 500.0;
        let forward = clip_edge_with_origins([positions[0], positions[1]], [0, 1], depth)
            .unwrap()
            .unwrap();
        let reverse = clip_edge_with_origins([positions[1], positions[0]], [1, 0], depth)
            .unwrap()
            .unwrap();
        assert_eq!(
            forward.ends[0].map(f64::to_bits),
            reverse.ends[1].map(f64::to_bits)
        );
        assert_eq!(
            forward.ends[1].map(f64::to_bits),
            reverse.ends[0].map(f64::to_bits)
        );
        assert_eq!(forward.origins[0], reverse.origins[1]);
        assert_eq!(forward.origins[1], reverse.origins[0]);

        let mut buffer = [ClipPoint::ZERO; 8];
        for i in 0..3 {
            buffer[i] = ClipPoint {
                xyz: positions[i],
                origin: VertexOrigin::mesh(i as u32),
            };
        }
        let (buffer, n) = clip_polygon(buffer, 3, &positions, 0.0, true).unwrap();
        let (buffer, n) = clip_polygon(buffer, n, &positions, -depth, false).unwrap();
        assert!(buffer[..n].iter().any(|p| {
            p.origin == forward.origins[0]
                && p.xyz.map(f64::to_bits) == forward.ends[0].map(f64::to_bits)
        }));
        assert!(buffer[..n].iter().any(|p| {
            p.origin == forward.origins[1]
                && p.xyz.map(f64::to_bits) == forward.ends[1].map(f64::to_bits)
        }));
    }
}
