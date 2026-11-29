//! 文書エンジンの常駐 2D 表示バッファー（[`zumen_live::Display`]・ZLDP 版 2）へ、図面モデル
//! [`Drawing2D`] の線分・円弧・折れ線・寸法・ハッチング・実字形を展開し、64 要素ブロック単位の
//! 差分更新と範囲・点選択を行う（`docs/live.md`、#952）。
//!
//! - **寸法**: [`zumen_drawing::parts::dimension_with_suppression`] と [`DimensionDisplayIndex`] で
//!   補助線・寸法線（線分または円弧）・目盛り・塗りつぶし矢印三角形・寸法文字を展開する。
//! - **ハッチング**: 境界の輪郭と島の規則（`Normal`・`Outer`・`Ignore`）を `zumen-scene` とそろえ、
//!   塗りつぶし・グラデーション・密な模様は穴付き多角形の三角形分割で三角形列へ、模様線は
//!   [`zumen_geom2d::hatch_rows`]・[`zumen_geom2d::hatch_row`] で線分列へ展開する。
//! - **実字形**: [`FontSet`] にフォントがあるときは `zumen-text` の配置・輪郭・筆画展開を使い、
//!   OpenType の閉じた輪郭＋塗りつぶし三角形または SHX の筆画を [`GlyphShape`] として共有し、
//!   各文字を実字形インスタンスとして積む。フォント未指定・未解決時は従来の文字矩形枠へフォールバックする。

use std::collections::{BTreeMap, BTreeSet};

use zumen_base::{Cx, Diagnostic, Kind, Ref, Stop, codes};
use zumen_drawing::parts::{self, DimensionCurve, DimensionOffsets};
use zumen_drawing::transform::Point as Spot;
use zumen_drawing::{
    Affine, Arrowhead, Boundary, Callout, CalloutContent, Color, ColorSystem, Dimension,
    DimensionDisplayIndex, DimensionKind, Drawing2D, Edge, Element, Encode, Fill, Flow,
    FormattedText, Hash, Hatch, Height, HeightMeaning, Horizontal, Inherit, Islands, Item, Label,
    LayerId, Leader, Length, ModelPoint, Origin, PaperLength, PaperPoint, PathKind, Piece,
    Placement, Polyline, ResolvedDimensionDisplay, Rotation, Scaled, Shape, SheetId, Table, Text,
    Vertex, Vertical, VisitRef, WalkVisitor,
};
use zumen_geom2d::{self as geom, Xy};
use zumen_live::display::{
    Display, GlyphShape, arc_f32, bulged, color as display_color, glyph_f32, radians_from_deg,
    segment_f32, text_f32, triangle_f32,
};
use zumen_live::display_wire;
use zumen_live::hit::IDENTITY_XFORM;
use zumen_text::Typeface;
use zumen_text::layout::{self, Reference};
use zumen_text::shx::ShxStrokeError;

use crate::glyphs::{
    FontSet, PairedFace, SpanFonts, advanced, compose, decoded, flatten, flatten_shx, known, level,
    power, scaled_glyph, source as visit_source,
};
use crate::{
    Bounds, Options, PAPER_TOLERANCE, SPACE_TOLERANCE_DIVISOR, band, interpolate_fit_points,
    length, map, outer_islands, rough, stretch, turned, widths,
};

/// 1 回の三角形分割で受け付ける最大頂点数（予算の事前検査と依存の暴走防止）
const MAX_TRIANGULATE_POINTS: usize = 65_536;

/// 共有字形表のキャッシュキー
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum GlyphKey {
    /// OpenType 字形（フォント番号・字形番号・平坦化刻み指数）
    OpenType(usize, u16, i32),
    /// SHX 筆画字形（フォント番号・Unicode スカラー値・縦書きフラグ・平坦化刻み指数）
    Shx(usize, u32, bool, i32),
}

/// 単一要素展開の結果（スクラッチ・6 種カウント・既定スタイル）
type ExpandedRow = (RowScratch, [u32; 6], [u32; 2]);

/// 1 行の展開結果（予算確認後に原子的に [`Display`] へ書き込む）
#[derive(Default)]
struct RowScratch {
    segments: Vec<([f32; 8], [u32; 2])>,
    arcs: Vec<([f32; 7], [u32; 2])>,
    texts: Vec<([f32; 8], [u32; 2])>,
    triangles: Vec<([f32; 12], [u32; 2])>,
    glyphs: Vec<([f32; 8], u32, [u32; 2])>,
    new_shapes: Vec<(GlyphKey, GlyphShape)>,
    new_shape_index: BTreeMap<GlyphKey, u32>,
    approximated: bool,
}

impl RowScratch {
    fn counts(&self) -> Option<[u32; 6]> {
        Some([
            u32::try_from(self.segments.len()).ok()?,
            u32::try_from(self.arcs.len()).ok()?,
            u32::try_from(self.texts.len()).ok()?,
            0,
            u32::try_from(self.triangles.len()).ok()?,
            u32::try_from(self.glyphs.len()).ok()?,
        ])
    }

    fn push_segment(&mut self, a: Xy, b: Xy, style: [u32; 2]) {
        if a[0].is_finite() && a[1].is_finite() && b[0].is_finite() && b[1].is_finite() {
            self.segments.push((segment_f32(a, b), style));
        }
    }

    fn push_polyline_points(&mut self, points: &[Xy], style: [u32; 2]) {
        for pair in points.windows(2) {
            if let [a, b] = pair {
                self.push_segment(*a, *b, style);
            }
        }
    }

    fn push_triangle(&mut self, a: Xy, b: Xy, c: Xy, style: [u32; 2]) {
        if a[0].is_finite()
            && a[1].is_finite()
            && b[0].is_finite()
            && b[1].is_finite()
            && c[0].is_finite()
            && c[1].is_finite()
        {
            self.triangles.push((triangle_f32(a, b, c), style));
        }
    }
}

/// [`Color`] を [`zumen_live::display::color`] の 32 bit 値に符号化する
pub fn encode_display_color(color: Option<Color>) -> u32 {
    let Some(color) = color else {
        return display_color::LAYER;
    };
    if let Some(rgb) = color.rgb {
        return display_color::rgb(rgb);
    }
    if let Some(code) = color.code {
        let system = match code.system {
            ColorSystem::Aci => display_color::ACI,
            ColorSystem::Sxf => display_color::SXF,
            ColorSystem::Jww => display_color::JWW,
            _ => return display_color::LAYER,
        };
        return display_color::code(system, code.value);
    }
    display_color::LAYER
}

fn style_of(layer: LayerId, color: Option<Color>) -> [u32; 2] {
    [layer.0, encode_display_color(color)]
}

/// 2D アフィン変換が等方直交（回転・等方拡大・鏡映・平行移動のみ）なら `(拡大率, 回転角ラジアン, 反転か)` を返す
fn uniform_orthogonal(t: &Affine) -> Option<(f64, f64, bool)> {
    let [a, b, _, d, e, _] = t.m;
    let sx = libm::hypot(a, d);
    let sy = libm::hypot(b, e);
    if !(sx.is_finite() && sy.is_finite() && sx > 0.0) {
        return None;
    }
    let dot = a * b + d * e;
    if (sx - sy).abs() > sx * 1e-6 || dot.abs() > sx * sy * 1e-6 {
        return None;
    }
    let det = a * e - b * d;
    let phi = libm::atan2(d, a);
    Some((sx, phi, det < 0.0))
}

/// 多角形の符号付き面積の絶対値の 2 倍
fn abs_area2(ring: &[Xy]) -> f64 {
    let n = ring.len();
    if n < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..n {
        if let (Some(&a), Some(&b)) = (ring.get(i), ring.get((i + 1) % n)) {
            sum += a[0] * b[1] - b[0] * a[1];
        }
    }
    sum.abs()
}

/// 複数の閉じた輪（外周・穴・島）を偶奇の包含規則でグループ化し、`earcutr` で三角形列に分割する。
/// 予算（`work`・`decoded_bytes`・`segments`）を確保前に検査し、不正な輪ではパニックせず空または有効三角形だけを返す。
pub fn triangulate_rings(rings: &[Vec<Xy>], cx: &mut Cx<'_>) -> Result<Vec<[Xy; 3]>, Stop> {
    triangulate_counted(rings, cx).map(|(tris, _)| tris)
}

/// [`triangulate_rings`] と同じ三角形列と、分けられずに落とした外周のまとまりがあったか。
/// 点が [`MAX_TRIANGULATE_POINTS`] を超えるときと `earcutr` が失敗したときに落とす。
/// 面積のない輪は描くものがないので、落としたと数えない
fn triangulate_counted(rings: &[Vec<Xy>], cx: &mut Cx<'_>) -> Result<(Vec<[Xy; 3]>, bool), Stop> {
    let valid: Vec<&[Xy]> = rings
        .iter()
        .map(Vec::as_slice)
        .filter(|r| r.len() >= 3 && r.iter().all(|p| p[0].is_finite() && p[1].is_finite()))
        .collect();
    if valid.is_empty() {
        return Ok((Vec::new(), false));
    }
    let total_points = valid
        .iter()
        .try_fold(0usize, |acc, r| acc.checked_add(r.len()))
        .unwrap_or(usize::MAX);
    if total_points > MAX_TRIANGULATE_POINTS {
        return Ok((Vec::new(), true));
    }
    let ring_count = valid.len();
    let contain_work = (ring_count as u64)
        .saturating_mul(total_points as u64)
        .max(1);
    let earcut_work = (total_points as u64)
        .saturating_mul((total_points as u64).min(64))
        .max(1);
    cx.check(Kind::Work, contain_work.saturating_add(earcut_work))?;
    cx.check(
        Kind::DecodedBytes,
        (total_points as u64)
            .saturating_mul(128)
            .saturating_add(256),
    )?;
    cx.check(Kind::Segments, total_points as u64)?;

    // 単一輪なら包含判定を省いて直接分割する（最も多いケースを高速化）
    if ring_count == 1 {
        let Some(&outer) = valid.first() else {
            return Ok((Vec::new(), false));
        };
        return Ok(triangulate_group(outer, &[]).map_or((Vec::new(), true), |tris| (tris, false)));
    }

    let areas: Vec<f64> = valid.iter().map(|r| abs_area2(r)).collect();
    let mut parents: Vec<Vec<usize>> = vec![Vec::new(); ring_count];
    for (i, ring) in valid.iter().enumerate() {
        cx.check(Kind::Work, 1)?;
        let Some(&sample) = ring.first() else {
            continue;
        };
        for (j, other) in valid.iter().enumerate() {
            if i != j
                && geom::inside(other, sample)
                && let Some(slot) = parents.get_mut(i)
            {
                slot.push(j);
            }
        }
    }
    let depths: Vec<usize> = parents.iter().map(Vec::len).collect();
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, &depth) in depths.iter().enumerate() {
        if depth % 2 == 0 {
            groups.entry(i).or_default();
        }
    }
    for (i, &depth) in depths.iter().enumerate() {
        if depth % 2 == 1 {
            let parent_candidates = parents.get(i).map(Vec::as_slice).unwrap_or_default();
            let chosen = parent_candidates
                .iter()
                .copied()
                .filter(|&p| depths.get(p).copied() == Some(depth - 1))
                .min_by(|&a, &b| {
                    let aa = areas.get(a).copied().unwrap_or(f64::INFINITY);
                    let ab = areas.get(b).copied().unwrap_or(f64::INFINITY);
                    aa.total_cmp(&ab).then_with(|| a.cmp(&b))
                });
            if let Some(outer_idx) = chosen {
                groups.entry(outer_idx).or_default().push(i);
            }
        }
    }

    let mut out = Vec::new();
    let mut dropped = false;
    for (outer_idx, hole_indices) in groups {
        cx.check(Kind::Work, 1)?;
        let Some(&outer) = valid.get(outer_idx) else {
            continue;
        };
        let holes: Vec<&[Xy]> = hole_indices
            .into_iter()
            .filter_map(|idx| valid.get(idx).copied())
            .collect();
        match triangulate_group(outer, &holes) {
            Some(tris) => out.extend(tris),
            None => dropped = true,
        }
    }
    Ok((out, dropped))
}

/// 外周と穴のまとまりを三角形に分ける。分けられなければ `None`（点が多すぎる、`earcutr` が失敗した）
fn triangulate_group(outer: &[Xy], holes: &[&[Xy]]) -> Option<Vec<[Xy; 3]>> {
    let total_pts: usize = outer.len() + holes.iter().map(|h| h.len()).sum::<usize>();
    if total_pts < 3 {
        return Some(Vec::new());
    }
    if total_pts > MAX_TRIANGULATE_POINTS {
        return None;
    }
    let mut flat = Vec::with_capacity(total_pts * 2);
    let mut pts = Vec::with_capacity(total_pts);
    let mut hole_starts = Vec::with_capacity(holes.len());
    for &p in outer {
        flat.push(p[0]);
        flat.push(p[1]);
        pts.push(p);
    }
    for hole in holes {
        hole_starts.push(pts.len());
        for &p in *hole {
            flat.push(p[0]);
            flat.push(p[1]);
            pts.push(p);
        }
    }
    let Ok(indices) = earcutr::earcut(&flat, &hole_starts, 2) else {
        return None;
    };
    let mut tris = Vec::with_capacity(indices.len() / 3);
    for tri in indices.as_chunks::<3>().0 {
        let (Some(&a), Some(&b), Some(&c)) = (pts.get(tri[0]), pts.get(tri[1]), pts.get(tri[2]))
        else {
            continue;
        };
        let area2 = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area2.is_finite() && area2.abs() > 0.0 {
            tris.push([a, b, c]);
        }
    }
    Some(tris)
}

/// 展開コンテキスト（1 要素の展開を全量構築と差分更新で共有する）
struct Expander<'d, 'f, 'g, 'c, 'x> {
    drawing: &'d Drawing2D,
    fonts: &'f FontSet<'f>,
    tolerance: f64,
    dimension_display: Option<DimensionDisplayIndex<'d>>,
    existing_glyph_cache: &'g BTreeMap<GlyphKey, u32>,
    base_shape_count: usize,
    cx: &'c mut Cx<'x>,
}

impl<'d, 'f, 'g, 'c, 'x> Expander<'d, 'f, 'g, 'c, 'x> {
    fn work(&mut self, count: u64, at: &Ref) -> Result<(), (Stop, Ref)> {
        self.cx
            .check(Kind::Work, count)
            .map_err(|stop| (stop, at.clone()))
    }

    fn segments(&mut self, count: usize, at: &Ref) -> Result<(), (Stop, Ref)> {
        self.points(u64::try_from(count).unwrap_or(u64::MAX), at)
    }

    fn points(&mut self, count: u64, at: &Ref) -> Result<(), (Stop, Ref)> {
        self.cx
            .check(Kind::Segments, count)
            .map_err(|stop| (stop, at.clone()))
    }

    fn report(&mut self, code: zumen_base::Code, at: &Ref) {
        self.cx.report(Diagnostic::new(code).at(at.clone()));
    }

    fn grow(t: &Affine) -> f64 {
        let [a, b, _, d, e, _] = t.m;
        libm::sqrt((a * e - b * d).abs())
    }

    fn inherited_color(&self, visit: &VisitRef<'_, '_>, color: Inherit<Color>) -> Option<Color> {
        match color {
            Inherit::Own(color) => Some(color),
            Inherit::Block => visit.color,
            Inherit::Layer => visit
                .layer_definition
                .and_then(|layer| layer.style.as_ref())
                .and_then(|style| style.color),
        }
    }

    fn typeface(&mut self, name: Option<&str>, source: &Ref) -> Option<usize> {
        let found = self
            .fonts
            .find(name)
            .map(|(index, _, assumed)| (index, assumed));
        let code = match found {
            Some((_, false)) => None,
            Some((_, true)) => Some(codes::SCENE_FONT_ASSUMED),
            None => Some(codes::SCENE_FONT_MISSING),
        };
        if let Some(code) = code {
            self.cx.report(
                Diagnostic::new(code)
                    .with("name", name.unwrap_or_default())
                    .at(source.clone()),
            );
        }
        found.map(|(index, _)| index)
    }

    fn reference(&mut self, height: &Height, is_shx: bool, source: &Ref) -> Reference {
        match &height.meaning {
            HeightMeaning::CapHeight => Reference::CapHeight,
            HeightMeaning::Em => Reference::Em,
            HeightMeaning::Frame => Reference::Frame,
            HeightMeaning::Declared(key) => match self
                .fonts
                .declared_height(key)
                .or_else(|| known(key, is_shx))
            {
                Some(reference) => reference,
                None => {
                    self.cx.report(
                        Diagnostic::new(codes::SCENE_TEXT_HEIGHT_ASSUMED)
                            .with("key", key.as_ref())
                            .at(source.clone()),
                    );
                    Reference::CapHeight
                }
            },
        }
    }

    fn lookup_or_register_shape(
        &mut self,
        scratch: &mut RowScratch,
        key: GlyphKey,
        make: impl FnOnce(&mut Self) -> Result<GlyphShape, (Stop, Ref)>,
    ) -> Result<u32, (Stop, Ref)> {
        if let Some(&id) = self.existing_glyph_cache.get(&key) {
            return Ok(id);
        }
        if let Some(&id) = scratch.new_shape_index.get(&key) {
            return Ok(id);
        }
        let mut shape = make(self)?;
        shape.compute_bounds();
        let next_idx = self
            .base_shape_count
            .saturating_add(scratch.new_shapes.len());
        let id = u32::try_from(next_idx).unwrap_or(u32::MAX);
        scratch.new_shapes.push((key, shape));
        scratch.new_shape_index.insert(key, id);
        Ok(id)
    }

    fn opentype_shape(
        &mut self,
        scratch: &mut RowScratch,
        face: usize,
        glyph_id: u16,
        transform: [f64; 6],
        source: &Ref,
    ) -> Result<u32, (Stop, Ref)> {
        let [a, b, c, d, ..] = transform;
        let scale = libm::hypot(a, b).max(libm::hypot(c, d));
        let lv = level(self.tolerance / scale);
        let key = GlyphKey::OpenType(face, glyph_id, lv);
        let mut approx = false;
        let id = self.lookup_or_register_shape(scratch, key, |this| {
            let outline = this
                .fonts
                .at(face)
                .and_then(Typeface::as_opentype)
                .and_then(|f| f.outline(glyph_id));
            let rings = match outline {
                Some(contours) => {
                    if contours
                        .iter()
                        .flat_map(|ct| &ct.segments)
                        .any(|s| !matches!(s, zumen_text::font::Segment::Line(_)))
                    {
                        approx = true;
                    }
                    flatten(&contours, power(lv))
                }
                None => {
                    this.report(codes::SCENE_GLYPH_OUTLINE_INVALID, source);
                    Vec::new()
                }
            };
            let pt_count: usize = rings.iter().map(Vec::len).sum();
            this.segments(pt_count, source)?;
            let (tris, dropped) =
                triangulate_counted(&rings, this.cx).map_err(|s| (s, source.clone()))?;
            if dropped {
                this.report(codes::SCENE_FILL_DROPPED, source);
            }
            let contours: Vec<Vec<[f32; 2]>> = rings
                .into_iter()
                .map(|ring| {
                    ring.into_iter()
                        .map(|[x, y]| [x as f32, y as f32])
                        .collect()
                })
                .collect();
            let triangles: Vec<[f32; 6]> = tris
                .into_iter()
                .map(|[p0, p1, p2]| {
                    [
                        p0[0] as f32,
                        p0[1] as f32,
                        p1[0] as f32,
                        p1[1] as f32,
                        p2[0] as f32,
                        p2[1] as f32,
                    ]
                })
                .collect();
            Ok(GlyphShape {
                contours,
                triangles,
                closed: true,
                bounds: None,
            })
        })?;
        scratch.approximated |= approx;
        Ok(id)
    }

    fn shx_shape(
        &mut self,
        scratch: &mut RowScratch,
        face: usize,
        ch: char,
        vertical: bool,
        transform: [f64; 6],
        source: &Ref,
    ) -> Result<Option<u32>, (Stop, Ref)> {
        let [a, b, c, d, ..] = transform;
        let scale = libm::hypot(a, b).max(libm::hypot(c, d));
        let lv = level(self.tolerance / scale);
        let key = GlyphKey::Shx(face, ch as u32, vertical, lv);
        let mut approx = false;
        let id = self.lookup_or_register_shape(scratch, key, |this| {
            let Some(shx) = this.fonts.at(face).and_then(Typeface::as_shx) else {
                return Ok(GlyphShape::default());
            };
            let strokes = match shx.strokes(ch, vertical) {
                Ok(Some(strokes)) => strokes,
                Ok(None) => return Ok(GlyphShape::default()),
                Err(ShxStrokeError::UnsupportedOpcode(op)) => {
                    this.cx.report(
                        Diagnostic::new(codes::SCENE_SHX_OPCODE_UNSUPPORTED)
                            .with("opcode", u64::from(op))
                            .at(source.clone()),
                    );
                    return Ok(GlyphShape::default());
                }
                Err(ShxStrokeError::Malformed) => {
                    this.report(codes::SCENE_GLYPH_OUTLINE_INVALID, source);
                    return Ok(GlyphShape::default());
                }
            };
            let (flat, has_arc) = flatten_shx(&strokes.paths, power(lv));
            approx = has_arc;
            let total_points: usize = flat.iter().map(Vec::len).sum();
            this.segments(total_points, source)?;
            let contours: Vec<Vec<[f32; 2]>> = flat
                .into_iter()
                .map(|path| {
                    path.into_iter()
                        .map(|[x, y]| [x as f32, y as f32])
                        .collect()
                })
                .collect();
            Ok(GlyphShape {
                contours,
                triangles: Vec::new(),
                closed: false,
                bounds: None,
            })
        })?;
        scratch.approximated |= approx;
        let has_contours = self.existing_glyph_cache.get(&key).is_some()
            || scratch
                .new_shapes
                .iter()
                .find(|(k, _)| *k == key)
                .is_some_and(|(_, s)| !s.contours.is_empty());
        Ok(has_contours.then_some(id))
    }

    fn emit_edge<P: Spot>(
        &mut self,
        edge: &Edge<P>,
        t: &Affine,
        local: f64,
        style: [u32; 2],
        source: &Ref,
        scratch: &mut RowScratch,
    ) -> Result<(), (Stop, Ref)> {
        match edge {
            Edge::Line { start, end } => {
                self.segments(2, source)?;
                scratch.push_segment(map(t, start.xy()), map(t, end.xy()), style);
            }
            Edge::Arc {
                center,
                radius,
                start,
                end,
                counterclockwise,
            } => {
                let r = length(*radius);
                let sweep_deg = geom::sweep(*start, *end, *counterclockwise);
                if let Some((scale, phi, mirrored)) = uniform_orthogonal(t) {
                    self.segments(1, source)?;
                    let c = map(t, center.xy());
                    let start_rad = radians_from_deg(*start);
                    let sweep_rad = radians_from_deg(sweep_deg);
                    let (new_start, new_sweep) = if mirrored {
                        (phi - start_rad, -sweep_rad)
                    } else {
                        (phi + start_rad, sweep_rad)
                    };
                    scratch
                        .arcs
                        .push((arc_f32(c, r * scale, new_start, new_sweep), style));
                } else {
                    let mut pts = Vec::new();
                    geom::arc(center.xy(), r, *start, sweep_deg, local, &mut pts);
                    scratch.approximated = true;
                    self.segments(pts.len(), source)?;
                    let mapped: Vec<Xy> = pts.into_iter().map(|p| map(t, p)).collect();
                    scratch.push_polyline_points(&mapped, style);
                }
            }
            _ => {
                let pts = self.flatten_edge(edge, local, source, scratch)?;
                let mapped: Vec<Xy> = pts.into_iter().map(|p| map(t, p)).collect();
                scratch.push_polyline_points(&mapped, style);
            }
        }
        Ok(())
    }

    fn flatten_edge<P: Spot>(
        &mut self,
        edge: &Edge<P>,
        local: f64,
        source: &Ref,
        scratch: &mut RowScratch,
    ) -> Result<Vec<Xy>, (Stop, Ref)> {
        let mut points = Vec::new();
        match edge {
            Edge::Line { start, end } => {
                points.push(start.xy());
                points.push(end.xy());
            }
            Edge::Arc {
                center,
                radius,
                start,
                end,
                counterclockwise,
            } => {
                let sweep = geom::sweep(*start, *end, *counterclockwise);
                geom::arc(
                    center.xy(),
                    length(*radius),
                    *start,
                    sweep,
                    local,
                    &mut points,
                );
                scratch.approximated = true;
            }
            Edge::Elliptic {
                center,
                major,
                ratio,
                start,
                end,
                counterclockwise,
            } => {
                let sweep = geom::sweep(*start, *end, *counterclockwise);
                geom::ellipse(
                    center.xy(),
                    major.xy(),
                    *ratio,
                    *start,
                    sweep,
                    local,
                    &mut points,
                );
                scratch.approximated = true;
            }
            Edge::Spline(spline) => {
                let control: Vec<Xy> = spline.control.iter().map(|p| p.xy()).collect();
                let found = geom::try_spline_with_work(
                    spline.degree,
                    &spline.knots,
                    &control,
                    &spline.weights,
                    local,
                    |work| self.work(work, source),
                )?;
                match found {
                    Some(found) => {
                        points = found;
                        scratch.approximated = true;
                    }
                    None => {
                        let beyond = spline.degree > geom::MAX_DEGREE;
                        if beyond {
                            self.cx.report(
                                Diagnostic::new(codes::SCENE_SPLINE_DEGREE_APPROXIMATED)
                                    .with("limit", u64::from(geom::MAX_DEGREE))
                                    .at(source.clone()),
                            );
                        }
                        let fit: Vec<Xy> = spline.fit.iter().map(|p| p.xy()).collect();
                        let fitted = match interpolate_fit_points(spline, &fit) {
                            Some((knots, control)) => geom::try_spline_with_work(
                                3,
                                &knots,
                                &control,
                                &[],
                                local,
                                |work| self.work(work, source),
                            )?,
                            None => None,
                        };
                        match fitted {
                            Some(found) => {
                                points = found;
                                scratch.approximated = true;
                                if spline.fit_tolerance.is_some_and(|t| t > 0.0) {
                                    self.report(codes::SCENE_FIT_TOLERANCE_APPROXIMATED, source);
                                }
                            }
                            None => {
                                points = if fit.len() >= 2 { fit } else { control };
                                if !beyond {
                                    self.report(codes::SCENE_SPLINE_APPROXIMATED, source);
                                }
                            }
                        }
                    }
                }
            }
            Edge::Clothoid {
                origin,
                parameter,
                angle,
                counterclockwise,
                start,
                end,
            } => {
                let work =
                    geom::clothoid_work(length(*parameter), length(*start), length(*end), local);
                self.work(work, source)?;
                points = geom::clothoid(
                    origin.xy(),
                    length(*parameter),
                    *angle,
                    *counterclockwise,
                    length(*start),
                    length(*end),
                    local,
                );
                scratch.approximated = true;
            }
            _ => {}
        }
        self.segments(points.len(), source)?;
        Ok(points)
    }

    fn emit_polyline<P: Spot>(
        &mut self,
        polyline: &Polyline<P>,
        t: &Affine,
        local: f64,
        style: [u32; 2],
        source: &Ref,
        scratch: &mut RowScratch,
    ) -> Result<(), (Stop, Ref)> {
        let vertices: Vec<(Xy, f64)> = polyline
            .vertices
            .iter()
            .map(|v| (v.point.xy(), v.bulge))
            .collect();
        let ws = widths(polyline);
        if ws.iter().any(|[a, b]| *a > 0.0 || *b > 0.0) {
            let count = vertices.len();
            let seg_count = if polyline.closed {
                count
            } else {
                count.saturating_sub(1)
            };
            for i in 0..seg_count {
                let (Some(from), Some(to)) = (vertices.get(i), vertices.get((i + 1) % count))
                else {
                    continue;
                };
                if from.1 != 0.0 {
                    scratch.approximated = true;
                }
                let mut pts = vec![from.0];
                geom::bulge(from.0, to.0, from.1, local, &mut pts);
                self.segments(pts.len().saturating_mul(2), source)?;
                let [w0, w1] = ws.get(i).copied().unwrap_or([0.0, 0.0]);
                let ring: Vec<Xy> = band(&pts, w0, w1).into_iter().map(|p| map(t, p)).collect();
                self.fill(&[ring], style, source, scratch)?;
            }
            return Ok(());
        }
        let count = vertices.len();
        let seg_count = if polyline.closed {
            count
        } else {
            count.saturating_sub(1)
        };
        if let Some((_, _, mirrored)) = uniform_orthogonal(t) {
            self.segments(seg_count.max(1), source)?;
            for i in 0..seg_count {
                let (Some(from), Some(to)) = (vertices.get(i), vertices.get((i + 1) % count))
                else {
                    continue;
                };
                let p0 = map(t, from.0);
                let p1 = map(t, to.0);
                if from.1 == 0.0 {
                    scratch.push_segment(p0, p1, style);
                } else {
                    let b = if mirrored { -from.1 } else { from.1 };
                    scratch.arcs.push((bulged(p0, p1, b), style));
                }
            }
        } else {
            if vertices.iter().any(|(_, b)| *b != 0.0) {
                scratch.approximated = true;
            }
            self.points(
                geom::polyline_points(&vertices, polyline.closed, local),
                source,
            )?;
            let pts: Vec<Xy> = geom::polyline(&vertices, polyline.closed, local)
                .into_iter()
                .map(|p| map(t, p))
                .collect();
            scratch.push_polyline_points(&pts, style);
        }
        Ok(())
    }

    /// 輪を三角形に分けて塗る。分けられずに落とした塗りは scene.fill.dropped で示す
    fn fill(
        &mut self,
        rings: &[Vec<Xy>],
        style: [u32; 2],
        source: &Ref,
        scratch: &mut RowScratch,
    ) -> Result<(), (Stop, Ref)> {
        let (tris, dropped) =
            triangulate_counted(rings, self.cx).map_err(|s| (s, source.clone()))?;
        if dropped {
            self.report(codes::SCENE_FILL_DROPPED, source);
        }
        for [a, b, c] in tris {
            scratch.push_triangle(a, b, c, style);
        }
        Ok(())
    }

    fn emit_hatch<P: Spot>(
        &mut self,
        hatch: &Hatch<P>,
        t: &Affine,
        local: f64,
        style: [u32; 2],
        source: &Ref,
        scratch: &mut RowScratch,
    ) -> Result<(), (Stop, Ref)> {
        if let Fill::Gradient(_) = &hatch.fill {
            self.report(codes::SCENE_GRADIENT_APPROXIMATED, source);
        }
        let outermost = hatch.loops.iter().any(|l| l.outermost);
        let mut rings: Vec<Vec<Xy>> = Vec::new();
        for (index, ring) in hatch.loops.iter().enumerate() {
            if hatch.islands == Islands::Ignore && !(ring.outermost || (!outermost && index == 0)) {
                continue;
            }
            let mut points = match &ring.boundary {
                Boundary::Polyline { vertices, .. } => {
                    let vertices: Vec<(Xy, f64)> = vertices
                        .iter()
                        .map(|v: &Vertex<P>| (v.point.xy(), v.bulge))
                        .collect();
                    if vertices.iter().any(|(_, b)| *b != 0.0) {
                        scratch.approximated = true;
                    }
                    self.points(geom::polyline_points(&vertices, true, local), source)?;
                    geom::polyline(&vertices, true, local)
                }
                Boundary::Edges(edges) => {
                    let mut points = Vec::new();
                    for edge in edges {
                        let part = self.flatten_edge(edge, local, source, scratch)?;
                        let skip = usize::from(points.last() == part.first() && !points.is_empty());
                        points.extend(part.into_iter().skip(skip));
                    }
                    points
                }
                _ => Vec::new(),
            };
            if points.len() > 1 && points.first() == points.last() {
                points.pop();
            }
            if points.len() >= 3 {
                rings.push(points);
            }
        }
        if hatch.islands == Islands::Outer {
            rings = outer_islands(rings);
        }
        let map_rings = |rings: &[Vec<Xy>]| -> Vec<Vec<Xy>> {
            rings
                .iter()
                .map(|r| r.iter().map(|p| map(t, *p)).collect())
                .collect()
        };
        let Fill::Pattern(pattern) = &hatch.fill else {
            self.fill(&map_rings(&rings), style, source, scratch)?;
            return Ok(());
        };
        let grow = Self::grow(t);
        let mut extent = Bounds::default();
        rings.iter().flatten().for_each(|p| extent.add(*p));
        let span = extent
            .get()
            .map_or(0.0, |[x0, y0, x1, y1]| libm::hypot(x1 - x0, y1 - y0));
        let mut filled = false;
        for family in &pattern.lines {
            let r = family.angle.to_radians();
            let spacing = (libm::cos(r) * family.offset[1] - libm::sin(r) * family.offset[0]).abs();
            if spacing * grow <= self.tolerance {
                if !filled {
                    self.report(codes::SCENE_HATCH_PATTERN_APPROXIMATED, source);
                    self.fill(&map_rings(&rings), style, source, scratch)?;
                    filled = true;
                }
                continue;
            }
            let Some((first, last)) =
                geom::hatch_rows(&rings, family.angle, family.base, family.offset)
            else {
                continue;
            };
            if last < first || last.is_nan() || first.is_nan() {
                continue;
            }
            let period = geom::period(&family.dashes);
            let dashes: &[f64] = if period * grow <= self.tolerance {
                &[]
            } else {
                &family.dashes
            };
            let per_row = if dashes.is_empty() {
                2.0
            } else {
                2.0 + span / period * dashes.len() as f64 * 2.0
            };
            let rows = last - first + 1.0;
            let estimate = rows * per_row;
            let estimate = if estimate.is_finite() {
                estimate as u64
            } else {
                u64::MAX
            };
            self.points(estimate, source)?;
            let rows = if rows.is_finite() {
                rows as u64
            } else {
                u64::MAX
            };
            for row in 0..rows {
                self.work(1, source)?;
                let k = first + row as f64;
                for piece in
                    geom::hatch_row(&rings, family.angle, family.base, family.offset, k, dashes)
                {
                    let mapped: Vec<Xy> = piece.into_iter().map(|p| map(t, p)).collect();
                    scratch.push_polyline_points(&mapped, style);
                }
            }
        }
        Ok(())
    }

    fn emit_text<P: Spot>(
        &mut self,
        text: &Text<P>,
        t: &Affine,
        style: [u32; 2],
        source: &Ref,
        scratch: &mut RowScratch,
    ) -> Result<(), (Stop, Ref)> {
        let style_def = self
            .drawing
            .text_style(&text.style)
            .and_then(|s| s.definition.as_ref());
        let font_name = style_def
            .and_then(|s| s.font.as_ref())
            .map(|f| f.name.as_str());
        let big_font_name = style_def
            .and_then(|s| s.big_font.as_ref())
            .map(|f| f.name.as_str());
        let vertical = style_def.is_some_and(|s| s.vertical);

        if self.emit_text_glyphs(
            text,
            t,
            font_name,
            big_font_name,
            vertical,
            style,
            source,
            scratch,
        )? {
            return Ok(());
        }

        // フォント未指定・未解決時は文字矩形枠へフォールバックする
        let (rotation_deg, along) = turned(t, text.rotation);
        let (_, up) = turned(t, text.rotation + 90.0);
        let at = match text.placement {
            Placement::Anchor { point, .. } => map(t, point.xy()),
            Placement::Between { first, .. } => map(t, first.xy()),
        };
        let height = length(text.height.value) * up;
        let width_factor = if up > 0.0 {
            text.width_factor * along / up
        } else {
            text.width_factor
        };
        scratch.texts.push((
            text_f32(
                at,
                height,
                radians_from_deg(rotation_deg),
                width_factor,
                radians_from_deg(text.oblique),
            ),
            style,
        ));
        Ok(())
    }

    /// 1 行の文字を実字形へ展開する。フォントが利用でき字形を置けたときは `Ok(true)` を返す
    #[expect(clippy::too_many_arguments)]
    fn emit_text_glyphs<P: Spot>(
        &mut self,
        text: &Text<P>,
        t: &Affine,
        font_name: Option<&str>,
        big_font_name: Option<&str>,
        vertical: bool,
        style: [u32; 2],
        source: &Ref,
        scratch: &mut RowScratch,
    ) -> Result<bool, (Stop, Ref)> {
        if self.fonts.is_empty() {
            return Ok(false);
        }
        let Some(index) = self.typeface(font_name, source) else {
            return Ok(false);
        };
        let big_index = big_font_name
            .filter(|n| !n.is_empty())
            .and_then(|n| self.typeface(Some(n), source));
        if vertical {
            self.report(codes::SCENE_TEXT_LAYOUT_UNSUPPORTED, source);
            return Ok(false);
        }
        let Some(pair) = PairedFace::new(self.fonts, index, big_index) else {
            return Ok(false);
        };
        let reference = self.reference(&text.height, pair.primary.is_shx(), source);
        let mut laid_text = text.clone();
        laid_text.content = decoded(&text.content, &text.height, true);
        let Ok(laid) = layout::place(&laid_text, |p| p.xy(), &pair, |_| Some(reference)) else {
            self.report(codes::SCENE_TEXT_LAYOUT_UNSUPPORTED, source);
            return Ok(false);
        };
        if laid.missing > 0 {
            self.report(codes::SCENE_GLYPH_MISSING, source);
        }
        self.segments(laid.pens.len(), source)?;
        for (ch, pen) in laid_text.content.chars().zip(&laid.pens) {
            self.work(1, source)?;
            let (face_idx, ratio) = pair.resolve(ch);
            let local = scaled_glyph(advanced(laid.transform, *pen), ratio);
            let transform = compose(t.m, local);
            match self.fonts.at(face_idx) {
                Some(Typeface::OpenType(ot)) => {
                    let glyph_id = ot.glyph_id(ch).unwrap_or(0);
                    let shape_id =
                        self.opentype_shape(scratch, face_idx, glyph_id, transform, source)?;
                    scratch.glyphs.push((glyph_f32(transform), shape_id, style));
                }
                Some(Typeface::Shx(_)) => {
                    if let Some(shape_id) =
                        self.shx_shape(scratch, face_idx, ch, false, transform, source)?
                    {
                        scratch.glyphs.push((glyph_f32(transform), shape_id, style));
                    }
                }
                None => {}
            }
        }
        Ok(true)
    }

    fn emit_formatted<P: Spot>(
        &mut self,
        visit: &VisitRef<'_, '_>,
        text: &FormattedText<P>,
        base_style: [u32; 2],
        source: &Ref,
        scratch: &mut RowScratch,
    ) -> Result<(), (Stop, Ref)> {
        let t = &visit.transform;
        let angle = match text.rotation {
            Rotation::Angle(angle) => angle,
            Rotation::Direction([x, y]) => libm::atan2(y, x).to_degrees(),
        };
        let (rotation_deg, along) = turned(t, angle);
        let (_, up) = turned(t, angle + 90.0);
        let at = map(t, text.point.xy());
        let style_def = self
            .drawing
            .text_style(&text.style)
            .and_then(|s| s.definition.as_ref());
        let base_font = style_def
            .and_then(|s| s.font.as_ref())
            .map(|f| f.name.as_str());
        let big_font = style_def
            .and_then(|s| s.big_font.as_ref())
            .map(|f| f.name.as_str());
        let base_height = length(text.height.value) * up;
        let vertical = match text.flow {
            Flow::TopToBottom => true,
            Flow::LeftToRight => false,
            Flow::ByStyle => style_def.is_some_and(|s| s.vertical),
        };

        // フォントが利用できるときは実字形で展開する
        if !self.fonts.is_empty()
            && let Some(base_idx) = self.typeface(base_font, source)
        {
            let big_idx = big_font
                .filter(|n| !n.is_empty())
                .and_then(|n| self.typeface(Some(n), source));
            let mut faces: Vec<Option<usize>> = Vec::with_capacity(text.spans.len());
            for span in &text.spans {
                let face = match &span.format.font {
                    Some(wanted) if matches!(span.piece, Piece::Text(_) | Piece::Stack { .. }) => {
                        match self.fonts.find(Some(&wanted.name)) {
                            Some((index, _, false)) => Some(index),
                            found => {
                                self.cx.report(
                                    Diagnostic::new(codes::SCENE_FONT_ASSUMED)
                                        .with("name", wanted.name.as_str())
                                        .at(source.clone()),
                                );
                                found.map(|(index, _, _)| index)
                            }
                        }
                    }
                    _ => None,
                };
                faces.push(face);
            }
            if let Some(base_pair) = PairedFace::new(self.fonts, base_idx, big_idx) {
                let reference = self.reference(&text.height, base_pair.primary.is_shx(), source);
                let mut laid_text = text.clone();
                for span in &mut laid_text.spans {
                    match &mut span.piece {
                        Piece::Text(content) => *content = decoded(content, &text.height, false),
                        Piece::Stack { upper, lower, .. } => {
                            *upper = decoded(upper, &text.height, false);
                            *lower = decoded(lower, &text.height, false);
                        }
                        _ => {}
                    }
                }
                let span_fonts = SpanFonts {
                    set: self.fonts,
                    base: &base_pair,
                    vertical,
                };
                if let Ok(laid) = layout::place_formatted(
                    &laid_text,
                    |p| p.xy(),
                    &span_fonts,
                    |_| Some(reference),
                ) {
                    if laid.missing > 0 {
                        self.report(codes::SCENE_GLYPH_MISSING, source);
                    }
                    if !laid.skipped.is_empty() {
                        self.report(codes::SCENE_TEXT_LAYOUT_UNSUPPORTED, source);
                    }
                    self.segments(laid.glyphs.len(), source)?;
                    for glyph in &laid.glyphs {
                        self.work(1, source)?;
                        let span_style = text
                            .spans
                            .get(glyph.span)
                            .and_then(|s| s.format.color)
                            .map_or(base_style, |c| {
                                [
                                    base_style[0],
                                    encode_display_color(self.inherited_color(visit, c)),
                                ]
                            });
                        let (face_idx, ratio) = match faces.get(glyph.span).copied().flatten() {
                            Some(explicit) => (explicit, 1.0),
                            None => base_pair.resolve(glyph.ch),
                        };
                        let transform = compose(t.m, scaled_glyph(glyph.transform, ratio));
                        match self.fonts.at(face_idx) {
                            Some(Typeface::OpenType(ot)) => {
                                let mut id = ot.glyph_id(glyph.ch).unwrap_or(0);
                                if glyph.substituted {
                                    id = ot.vertical_id(id);
                                }
                                let shape_id =
                                    self.opentype_shape(scratch, face_idx, id, transform, source)?;
                                scratch
                                    .glyphs
                                    .push((glyph_f32(transform), shape_id, span_style));
                            }
                            Some(Typeface::Shx(_)) => {
                                if let Some(shape_id) = self.shx_shape(
                                    scratch, face_idx, glyph.ch, vertical, transform, source,
                                )? {
                                    scratch.glyphs.push((
                                        glyph_f32(transform),
                                        shape_id,
                                        span_style,
                                    ));
                                }
                            }
                            None => {}
                        }
                    }
                    for stack in &laid.stacks {
                        if let Some([p, q]) = stack.line {
                            let span_style = text
                                .spans
                                .get(stack.span)
                                .and_then(|s| s.format.color)
                                .map_or(base_style, |c| {
                                    [
                                        base_style[0],
                                        encode_display_color(self.inherited_color(visit, c)),
                                    ]
                                });
                            scratch.push_segment(map(t, p), map(t, q), span_style);
                        }
                    }
                    return Ok(());
                }
                self.report(codes::SCENE_TEXT_LAYOUT_UNSUPPORTED, source);
            }
        }

        // フォント未指定・未配置時は各区間のフォールバック文字枠を積む
        let _ = along;
        for span in &text.spans {
            if !matches!(span.piece, Piece::Text(_) | Piece::Stack { .. }) {
                continue;
            }
            let span_style = span.format.color.map_or(base_style, |c| {
                [
                    base_style[0],
                    encode_display_color(self.inherited_color(visit, c)),
                ]
            });
            let height = match span.format.height {
                Some(Scaled::Value(value)) => length(value) * up,
                Some(Scaled::Factor(factor)) => base_height * factor,
                None => base_height,
            };
            let width = match span.format.width_factor {
                Some(Scaled::Value(v) | Scaled::Factor(v)) => v,
                None => 1.0,
            };
            let oblique = span.format.oblique.unwrap_or(0.0);
            scratch.texts.push((
                text_f32(
                    at,
                    height,
                    radians_from_deg(rotation_deg),
                    width,
                    radians_from_deg(oblique),
                ),
                span_style,
            ));
        }
        Ok(())
    }

    #[expect(clippy::too_many_arguments)]
    fn emit_label(
        &mut self,
        t: &Affine,
        at: Xy,
        degrees: f64,
        height: f64,
        content: &str,
        attachment: (Horizontal, Vertical),
        font_name: Option<&str>,
        style: [u32; 2],
        source: &Ref,
        scratch: &mut RowScratch,
    ) -> Result<(), (Stop, Ref)> {
        if content.is_empty() || !(height.is_finite() && height > 0.0) {
            return Ok(());
        }
        let text = Text {
            content: content.to_owned(),
            height: Height {
                value: Length::Paper(PaperLength(height)),
                meaning: HeightMeaning::CapHeight,
            },
            placement: Placement::Anchor {
                point: PaperPoint {
                    sheet: SheetId(0),
                    x: at[0],
                    y: at[1],
                },
                horizontal: attachment.0,
                vertical: attachment.1,
            },
            rotation: degrees,
            width_factor: 1.0,
            oblique: 0.0,
            backward: false,
            upside_down: false,
            style: String::new(),
        };
        if self.emit_text_glyphs(&text, t, font_name, None, false, style, source, scratch)? {
            return Ok(());
        }
        let (rotation_deg, along) = turned(t, degrees);
        let (_, up) = turned(t, degrees + 90.0);
        scratch.texts.push((
            text_f32(
                map(t, at),
                height * up,
                radians_from_deg(rotation_deg),
                if up > 0.0 { along / up } else { 1.0 },
                0.0,
            ),
            style,
        ));
        Ok(())
    }

    fn emit_arrow(&self, tip: Xy, from: Xy, size: f64, style: [u32; 2], scratch: &mut RowScratch) {
        if let Some([a, b, c]) =
            parts::arrow_triangle(tip, [tip[0] - from[0], tip[1] - from[1]], size)
        {
            scratch.push_triangle(a, b, c, style);
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn emit_dimension<P: Spot>(
        &mut self,
        dimension: &Dimension<P>,
        display: Option<ResolvedDimensionDisplay<'_>>,
        t: &Affine,
        is_paper: bool,
        local: f64,
        style: [u32; 2],
        source: &Ref,
        scratch: &mut RowScratch,
    ) -> Result<(), (Stop, Ref)> {
        let tick_line = if display.is_some() {
            parts::dimension_tick_line
        } else {
            parts::tick_line
        };
        let display = display.unwrap_or_default();
        let dim_style = self.drawing.dimension_style(&dimension.style);
        let scale = display
            .scale
            .or_else(|| dim_style.map(|s| s.scale))
            .filter(|&value| value.is_finite() && value > 0.0)
            .unwrap_or(1.0);
        let scaled_length = |value: Option<f64>| {
            value
                .map(|v| v * scale)
                .filter(|&v| v.is_finite() && v >= 0.0)
        };
        let Some(drawn) = parts::dimension_with_suppression(
            dimension,
            |p| Some(p.xy()),
            |l| Some(length(*l)),
            DimensionOffsets {
                offset: scaled_length(display.extension_offset).unwrap_or(0.0),
                extension: scaled_length(display.extension_beyond).unwrap_or(0.0),
            },
            [
                display.suppress_first_extension.unwrap_or(false),
                display.suppress_second_extension.unwrap_or(false),
            ],
        ) else {
            self.report(codes::SCENE_DIMENSION_DROPPED, source);
            return Ok(());
        };
        // 補助線
        for &[a, b] in &drawn.extension_lines {
            if !a.into_iter().chain(b).all(f64::is_finite) {
                continue;
            }
            self.segments(2, source)?;
            scratch.push_segment(map(t, a), map(t, b), style);
        }
        // 寸法線（直線は線分、角度/弧長は等方変換ならネイティブ円弧・非等方なら折れ線）
        if let Some(curve) = drawn.curve {
            match curve {
                DimensionCurve::Line([a, b]) => {
                    self.segments(2, source)?;
                    scratch.push_segment(map(t, a), map(t, b), style);
                }
                DimensionCurve::Arc {
                    center,
                    radius,
                    start,
                    sweep,
                } => {
                    if let Some((sc, phi, mirrored)) = uniform_orthogonal(t) {
                        self.segments(1, source)?;
                        let c = map(t, center);
                        let s_rad = radians_from_deg(start);
                        let sw_rad = radians_from_deg(sweep);
                        let (ns, nsw) = if mirrored {
                            (phi - s_rad, -sw_rad)
                        } else {
                            (phi + s_rad, sw_rad)
                        };
                        scratch.arcs.push((arc_f32(c, radius * sc, ns, nsw), style));
                    } else {
                        let mut points = Vec::new();
                        geom::arc(center, radius, start, sweep, local, &mut points);
                        scratch.approximated = true;
                        self.segments(points.len(), source)?;
                        let mapped: Vec<Xy> = points.into_iter().map(|p| map(t, p)).collect();
                        scratch.push_polyline_points(&mapped, style);
                    }
                }
            }
        }
        // 目盛りまたは塗りつぶし矢印
        let tick = scaled_length(display.tick_size.or_else(|| dim_style.and_then(|s| s.tick)));
        if let Some(tick) = tick.filter(|&v| v > 0.0) {
            for end in &drawn.ends {
                if let Some([a, b]) = tick_line(end.tip, end.toward_tip, tick) {
                    self.segments(2, source)?;
                    scratch.push_segment(map(t, a), map(t, b), style);
                }
            }
        } else if let Some(size) =
            scaled_length(display.arrow_size.or_else(|| dim_style.map(|s| s.size)))
                .filter(|&v| v > 0.0)
        {
            let size = size * Self::grow(t);
            for end in &drawn.ends {
                if dim_style.is_none_or(|s| s.ends.get(end.side) == Some(&Arrowhead::Default)) {
                    let back = [
                        end.tip[0] - end.toward_tip[0],
                        end.tip[1] - end.toward_tip[1],
                    ];
                    self.emit_arrow(map(t, end.tip), map(t, back), size, style, scratch);
                }
            }
        }
        // 寸法文字
        let spans = match &dimension.label {
            Label::Override { spans, .. } => spans.as_slice(),
            _ => &[],
        };
        let base_height = scaled_length(display.text_height);
        let height = spans
            .iter()
            .find_map(|span| match span.format.height {
                Some(Scaled::Value(value)) => Some(length(value)),
                Some(Scaled::Factor(factor)) => base_height.map(|h| h * factor),
                None => None,
            })
            .or(base_height);
        if let Some(height) = height.filter(|&h| h > 0.0 && h.is_finite())
            && !matches!(dimension.label, Label::Hidden)
        {
            let angular = matches!(
                dimension.kind,
                DimensionKind::Angular { .. } | DimensionKind::AngularLines { .. }
            );
            let (value, precision) = if angular {
                (drawn.display_value, 2)
            } else {
                let factor =
                    parts::dimension_linear_factor(display.linear_factor.unwrap_or(1.0), is_paper);
                (
                    drawn.display_value * factor,
                    usize::from(display.linear_precision.unwrap_or(2).min(8)),
                )
            };
            if !value.is_finite()
                && (matches!(dimension.label, Label::Measurement)
                    || spans.iter().any(|s| matches!(s.piece, Piece::Measurement)))
            {
                self.report(codes::SCENE_DIMENSION_APPROXIMATED, source);
                return Ok(());
            }
            let mut content = String::new();
            if matches!(dimension.label, Label::Measurement) {
                content = parts::default_dimension_text(&dimension.kind, value, precision);
            } else {
                for span in spans {
                    match &span.piece {
                        Piece::Text(text) => content.push_str(text),
                        Piece::Measurement => {
                            content.push_str(&parts::format_measurement(value, precision))
                        }
                        Piece::Paragraph => content.push(' '),
                        _ => {}
                    }
                }
            }
            let mut font_name = spans
                .iter()
                .find_map(|span| span.format.font.as_ref())
                .map(|f| f.name.as_str());
            if font_name.is_none()
                && let Some(name) = display.text_style
            {
                let work =
                    (self.drawing.text_styles.len() as u64).saturating_mul(1 + name.len() as u64);
                self.work(work, source)?;
                font_name = self
                    .drawing
                    .text_style(name)
                    .and_then(|s| s.definition.as_ref())
                    .and_then(|s| s.font.as_ref())
                    .map(|f| f.name.as_str());
            }
            let saved = dimension.text.position.map(|p| p.xy());
            let at = parts::automatic_dimension_text_position(
                dimension,
                &drawn,
                saved,
                display.text_vertical_placement,
                scaled_length(display.text_gap),
                height,
            )
            .or(saved)
            .unwrap_or(drawn.middle);
            let degrees = dimension
                .text
                .rotation
                .unwrap_or_else(|| parts::readable_angle(drawn.along));
            let attachment = dimension
                .text
                .attachment
                .unwrap_or((Horizontal::Center, Vertical::Middle));
            self.emit_label(
                t, at, degrees, height, &content, attachment, font_name, style, source, scratch,
            )?;
        }
        self.report(codes::SCENE_DIMENSION_APPROXIMATED, source);
        Ok(())
    }

    fn emit_leader<P: Spot>(
        &mut self,
        leader: &Leader<P>,
        t: &Affine,
        local: f64,
        style: [u32; 2],
        source: &Ref,
        scratch: &mut RowScratch,
    ) -> Result<(), (Stop, Ref)> {
        let points: Vec<Xy> = leader.path.iter().map(|p| p.xy()).collect();
        let (Some(&tip), Some(&next)) = (points.first(), points.get(1)) else {
            self.report(codes::SCENE_LEADER_DROPPED, source);
            return Ok(());
        };
        let line = if leader.spline && points.len() >= 3 {
            if let Some((knots, control)) =
                geom::interpolate(&points, None, None, geom::Spacing::Chord, false)
            {
                match geom::try_spline_with_work(3, &knots, &control, &[], local, |w| {
                    self.work(w, source)
                })? {
                    Some(found) => {
                        scratch.approximated = true;
                        found
                    }
                    None => points,
                }
            } else {
                points
            }
        } else {
            points
        };
        self.segments(line.len(), source)?;
        let mapped: Vec<Xy> = line.into_iter().map(|p| map(t, p)).collect();
        scratch.push_polyline_points(&mapped, style);
        if leader.arrow == Some(false) {
            return Ok(());
        }
        let dim_style = self.drawing.dimension_style(&leader.style);
        match dim_style {
            Some(ds) if ds.leader == Arrowhead::Default && ds.size > 0.0 => {
                let scale = if ds.scale > 0.0 { ds.scale } else { 1.0 };
                let size = ds.size * scale * Self::grow(t);
                self.emit_arrow(map(t, tip), map(t, next), size, style, scratch);
            }
            _ => self.report(codes::SCENE_ARROWHEAD_DROPPED, source),
        }
        Ok(())
    }

    fn emit_callout<P: Spot>(
        &mut self,
        visit: &VisitRef<'_, '_>,
        callout: &Callout<P>,
        local: f64,
        base_style: [u32; 2],
        source: &Ref,
        scratch: &mut RowScratch,
    ) -> Result<(), (Stop, Ref)> {
        let t = &visit.transform;
        let line_style = match callout.line_style.color {
            Inherit::Block => base_style,
            c => [
                base_style[0],
                encode_display_color(self.inherited_color(visit, c)),
            ],
        };
        let scale = if callout.scale > 0.0 {
            callout.scale
        } else {
            1.0
        };
        let size = length(callout.arrow_size) * scale * Self::grow(t);
        let mut dropped = false;
        for branch in &callout.branches {
            for line in &branch.lines {
                let mut points: Vec<Xy> = line.iter().map(|p| p.xy()).collect();
                points.extend(branch.end.map(|p| p.xy()));
                if callout.path == PathKind::Hidden || points.len() < 2 {
                    continue;
                }
                let (Some(&tip), Some(&next)) = (points.first(), points.get(1)) else {
                    continue;
                };
                self.segments(points.len(), source)?;
                let mapped: Vec<Xy> = points.into_iter().map(|p| map(t, p)).collect();
                scratch.push_polyline_points(&mapped, line_style);
                match callout.arrowhead {
                    Arrowhead::Default => {
                        self.emit_arrow(map(t, tip), map(t, next), size, line_style, scratch)
                    }
                    Arrowhead::Symbol(_) => dropped = true,
                }
            }
            if callout.landing
                && callout.path != PathKind::Hidden
                && let (Some(end), Some(dogleg)) = (branch.end, branch.dogleg)
            {
                let [dx, dy] = dogleg.direction;
                let norm = libm::hypot(dx, dy);
                if norm > 0.0 {
                    let e = end.xy();
                    let reach = length(dogleg.length) * scale / norm;
                    scratch.push_segment(
                        map(t, e),
                        map(t, [e[0] + dx * reach, e[1] + dy * reach]),
                        line_style,
                    );
                }
            }
        }
        if dropped {
            self.report(codes::SCENE_ARROWHEAD_DROPPED, source);
        }
        let _ = local;
        match &callout.content {
            CalloutContent::None => {}
            CalloutContent::Text(text) => {
                let content_style = match callout.content_color {
                    Inherit::Block => base_style,
                    c => [
                        base_style[0],
                        encode_display_color(self.inherited_color(visit, c)),
                    ],
                };
                self.emit_formatted(visit, text, content_style, source, scratch)?;
            }
            CalloutContent::Symbol { values, .. } if !values.is_empty() => {
                self.report(codes::SCENE_CALLOUT_VALUE_DROPPED, source);
            }
            _ => {}
        }
        Ok(())
    }

    fn emit_table<P: Spot>(
        &mut self,
        visit: &VisitRef<'_, '_>,
        table: &Table<P>,
        base_style: [u32; 2],
        source: &Ref,
        scratch: &mut RowScratch,
    ) -> Result<(), (Stop, Ref)> {
        let t = &visit.transform;
        let (rows, columns) = (table.row_heights.len(), table.column_widths.len());
        if rows == 0 || columns == 0 {
            return Ok(());
        }
        self.segments(
            rows.saturating_mul(columns)
                .saturating_mul(4)
                .saturating_add(4),
            source,
        )?;
        let Some(drawn) = parts::table(table, table.position.xy(), |l| Some(length(*l)), None)
        else {
            return Ok(());
        };
        for item in drawn.texts {
            let cell_style = match item.text_color {
                None | Some(Inherit::Block) => base_style,
                Some(c) => [
                    base_style[0],
                    encode_display_color(self.inherited_color(visit, c)),
                ],
            };
            let font_name = item
                .text_style
                .as_deref()
                .and_then(|name| self.drawing.text_style(name))
                .and_then(|s| s.definition.as_ref())
                .and_then(|s| s.font.as_ref())
                .map(|f| f.name.as_str());
            self.emit_label(
                t,
                item.position,
                item.rotation,
                item.height,
                &item.plain,
                item.alignment,
                font_name,
                cell_style,
                source,
                scratch,
            )?;
        }
        for [a, b] in drawn.borders {
            scratch.push_segment(map(t, a), map(t, b), base_style);
        }
        self.report(codes::SCENE_TABLE_APPROXIMATED, source);
        Ok(())
    }

    fn emit_element<P: Spot + Encode>(
        &mut self,
        visit: &VisitRef<'_, '_>,
        element: &Element<P>,
        is_paper: bool,
        parted: &BTreeSet<String>,
        style: [u32; 2],
        scratch: &mut RowScratch,
    ) -> Result<(), (Stop, Ref)> {
        let t = &visit.transform;
        let local = self.tolerance / stretch(t).max(f64::MIN_POSITIVE);
        let source = &element.source;
        match &element.shape {
            Shape::Line { start, end } | Shape::Curve(Edge::Line { start, end }) => {
                self.segments(2, source)?;
                scratch.push_segment(map(t, start.xy()), map(t, end.xy()), style);
            }
            Shape::Circle { center, radius } => {
                let r = length(*radius);
                if let Some((scale, _, _)) = uniform_orthogonal(t) {
                    self.segments(1, source)?;
                    scratch.arcs.push((
                        arc_f32(map(t, center.xy()), r * scale, 0.0, core::f64::consts::TAU),
                        style,
                    ));
                } else {
                    let mut pts = Vec::new();
                    geom::arc(center.xy(), r, 0.0, 360.0, local, &mut pts);
                    scratch.approximated = true;
                    self.segments(pts.len(), source)?;
                    let mapped: Vec<Xy> = pts.into_iter().map(|p| map(t, p)).collect();
                    scratch.push_polyline_points(&mapped, style);
                }
            }
            Shape::Curve(edge) => {
                self.emit_edge(edge, t, local, style, source, scratch)?;
            }
            Shape::Polyline(polyline) => {
                self.emit_polyline(polyline, t, local, style, source, scratch)?;
            }
            Shape::Text(text) => {
                self.emit_text(text, t, style, source, scratch)?;
            }
            Shape::Formatted(text) => {
                self.emit_formatted(visit, text, style, source, scratch)?;
            }
            Shape::Hatch(hatch) => {
                self.emit_hatch(hatch, t, local, style, source, scratch)?;
            }
            Shape::Dimension(dimension) => {
                if !parted.contains(visit.id) {
                    let index = match &mut self.dimension_display {
                        Some(index) => index,
                        empty => empty.insert(
                            DimensionDisplayIndex::new(&self.drawing.dimension_display, self.cx)
                                .map_err(|stop| (stop, source.clone()))?,
                        ),
                    };
                    let display = index
                        .resolve(
                            &dimension.style,
                            visit.id,
                            |cx| Hash::element_checked(element, cx),
                            self.cx,
                        )
                        .map_err(|stop| (stop, source.clone()))?;
                    self.emit_dimension(
                        dimension, display, t, is_paper, local, style, source, scratch,
                    )?;
                }
            }
            Shape::Leader(leader) => {
                self.emit_leader(leader, t, local, style, source, scratch)?;
            }
            Shape::Callout(callout) => {
                self.emit_callout(visit, callout, local, style, source, scratch)?;
            }
            Shape::Table(table) => {
                if !parted.contains(visit.id) {
                    self.emit_table(visit, table, style, source, scratch)?;
                }
            }
            Shape::Point(point) => {
                let p = map(t, point.position.xy());
                scratch.push_segment(p, p, style);
            }
            Shape::Underlay(_) | Shape::Symbol(_) => {}
            _ => {}
        }
        Ok(())
    }
}

/// 64 行ブロック差分更新・ZLDP 版 2 同期・範囲および点選択を備えた常駐 2D 表示状態
#[derive(Clone, Debug)]
pub struct LiveDisplay {
    display: Display,
    row_ids: Vec<String>,
    id_to_row: BTreeMap<String, u32>,
    alive: Vec<bool>,
    row_bounds: Vec<Option<[f64; 4]>>,
    glyph_cache: BTreeMap<GlyphKey, u32>,
    tolerance: f64,
    origin: Origin,
    print: bool,
}

struct BuildWalk<'d, 'f, 'c, 'x> {
    drawing: &'d Drawing2D,
    fonts: &'f FontSet<'f>,
    tolerance: f64,
    print: bool,
    parted: BTreeSet<String>,
    dimension_display: Option<DimensionDisplayIndex<'d>>,
    display: Display,
    row_ids: Vec<String>,
    id_to_row: BTreeMap<String, u32>,
    alive: Vec<bool>,
    row_bounds: Vec<Option<[f64; 4]>>,
    glyph_cache: BTreeMap<GlyphKey, u32>,
    approximated: bool,
    cx: &'c mut Cx<'x>,
}

impl<'d> WalkVisitor<'d> for BuildWalk<'d, '_, '_, '_> {
    fn context(&mut self) -> Cx<'_> {
        Cx::new(self.cx.budget, self.cx.diag, self.cx.cancel)
    }

    fn diagnostic(&mut self, _: Diagnostic) {}

    fn visit(&mut self, visit: VisitRef<'d, '_>) -> Result<(), (Stop, Ref)> {
        let visible = if self.print {
            visit.printable
        } else {
            visit.visible
        };
        if !visible {
            return Ok(());
        }
        let source = visit_source(&visit);
        let style = style_of(visit.layer, visit.color);
        let mut scratch = RowScratch::default();
        let dim_display = self.dimension_display.take();
        let mut expander = Expander {
            drawing: self.drawing,
            fonts: self.fonts,
            tolerance: self.tolerance,
            dimension_display: dim_display,
            existing_glyph_cache: &self.glyph_cache,
            base_shape_count: self.display.glyph_shapes.len(),
            cx: self.cx,
        };
        let res = match visit.item {
            Item::Model(element) => {
                expander.emit_element(&visit, element, false, &self.parted, style, &mut scratch)
            }
            Item::Paper(element) => {
                expander.emit_element(&visit, element, true, &self.parted, style, &mut scratch)
            }
            Item::ModelAttribute { symbol, index } => {
                if let Shape::Symbol(placed) = &symbol.shape
                    && let Some(attr) = placed.attributes.get(index)
                {
                    match &attr.formatted {
                        Some(fmt) => {
                            expander.emit_formatted(&visit, fmt, style, &source, &mut scratch)
                        }
                        None => expander.emit_text(
                            &attr.text,
                            &visit.transform,
                            style,
                            &source,
                            &mut scratch,
                        ),
                    }
                } else {
                    Ok(())
                }
            }
            Item::PaperAttribute { symbol, index } => {
                if let Shape::Symbol(placed) = &symbol.shape
                    && let Some(attr) = placed.attributes.get(index)
                {
                    match &attr.formatted {
                        Some(fmt) => {
                            expander.emit_formatted(&visit, fmt, style, &source, &mut scratch)
                        }
                        None => expander.emit_text(
                            &attr.text,
                            &visit.transform,
                            style,
                            &source,
                            &mut scratch,
                        ),
                    }
                } else {
                    Ok(())
                }
            }
        };
        self.dimension_display = expander.dimension_display;
        res?;

        if scratch.segments.is_empty()
            && scratch.arcs.is_empty()
            && scratch.texts.is_empty()
            && scratch.triangles.is_empty()
            && scratch.glyphs.is_empty()
        {
            return Ok(());
        }
        self.approximated |= scratch.approximated;
        let counts = scratch.counts().ok_or_else(|| {
            (
                Stop::Exceeded(zumen_base::Exceeded::new(
                    Kind::Elements,
                    u64::from(u32::MAX),
                    u64::MAX,
                )),
                source.clone(),
            )
        })?;
        // 共有字形定義の予算確認と登録
        for (key, shape) in scratch.new_shapes {
            let id = self
                .display
                .push_glyph_shape_with_cx(shape, self.cx)
                .map_err(|stop| (stop, source.clone()))?;
            self.glyph_cache.insert(key, id);
        }
        let row = self
            .display
            .push_all_with_cx(self.cx, counts, style, |w| {
                for &(seg, s) in &scratch.segments {
                    w.push_segment_raw(seg, s);
                }
                for &(arc, s) in &scratch.arcs {
                    w.push_arc_raw(arc, s);
                }
                for &(txt, s) in &scratch.texts {
                    w.push_text_raw(txt, s);
                }
                for &(tri, s) in &scratch.triangles {
                    w.push_triangle_raw(tri, s);
                }
                for &(g, sid, s) in &scratch.glyphs {
                    w.push_glyph_raw(g, sid, s);
                }
            })
            .map_err(|stop| (stop, source.clone()))?;
        let bounds = self.display.row_bounds(row);
        self.row_ids.push(visit.id.to_owned());
        self.id_to_row.entry(visit.id.to_owned()).or_insert(row);
        self.alive.push(true);
        self.row_bounds.push(bounds);
        Ok(())
    }
}

impl LiveDisplay {
    /// 図面モデル [`Drawing2D`] と [`FontSet`] から常駐 2D 表示バッファーを構築する。
    /// 構築直後に `clear_dirty()` 済みとなり、以降の編集では変更した 64 要素ブロックだけが差分になる。
    pub fn build(
        drawing: &Drawing2D,
        options: &Options,
        fonts: &FontSet<'_>,
        cx: &mut Cx<'_>,
    ) -> Result<Self, (Stop, Ref)> {
        struct PreAnalysis<'o, 'c, 'x> {
            cx: &'c mut Cx<'x>,
            bounds: Bounds,
            parted: BTreeSet<String>,
            options: &'o Options,
        }
        impl<'a> WalkVisitor<'a> for PreAnalysis<'_, '_, '_> {
            fn context(&mut self) -> Cx<'_> {
                Cx::new(self.cx.budget, self.cx.diag, self.cx.cancel)
            }
            fn visit(&mut self, visit: VisitRef<'a, '_>) -> Result<(), (Stop, Ref)> {
                if let Some(step) = visit.path.last()
                    && !self.parted.contains(&step.id)
                {
                    self.parted.insert(step.id.clone());
                }
                if self.options.tolerance.is_none()
                    && matches!(self.options.origin, Origin::Space(_))
                    && if self.options.print {
                        visit.printable
                    } else {
                        visit.visible
                    }
                {
                    rough(&visit, &mut self.bounds, self.cx)?;
                }
                Ok(())
            }
        }
        let mut analysis = PreAnalysis {
            cx,
            bounds: Bounds::default(),
            parted: BTreeSet::new(),
            options,
        };
        drawing.walk_to(options.origin, true, &mut analysis)?;
        let tolerance = options.tolerance.unwrap_or_else(|| match options.origin {
            Origin::Sheet(_) | Origin::View { .. } => PAPER_TOLERANCE,
            Origin::Space(_) => match analysis.bounds.get() {
                Some([x0, y0, x1, y1]) if x1 - x0 + (y1 - y0) > 0.0 => {
                    libm::hypot(x1 - x0, y1 - y0) / SPACE_TOLERANCE_DIVISOR
                }
                _ => 1.0,
            },
        });
        let parted = analysis.parted;
        let mut walk = BuildWalk {
            drawing,
            fonts,
            tolerance,
            print: options.print,
            parted,
            dimension_display: None,
            display: Display::with_rows(0),
            row_ids: Vec::new(),
            id_to_row: BTreeMap::new(),
            alive: Vec::new(),
            row_bounds: Vec::new(),
            glyph_cache: BTreeMap::new(),
            approximated: false,
            cx,
        };
        drawing.walk_to(options.origin, true, &mut walk)?;
        if walk.approximated {
            walk.cx.report(
                Diagnostic::new(codes::SCENE_CURVE_APPROXIMATED).with("tolerance", tolerance),
            );
        }
        walk.display.clear_dirty();
        Ok(Self {
            display: walk.display,
            row_ids: walk.row_ids,
            id_to_row: walk.id_to_row,
            alive: walk.alive,
            row_bounds: walk.row_bounds,
            glyph_cache: walk.glyph_cache,
            tolerance,
            origin: options.origin,
            print: options.print,
        })
    }

    /// 内部の [`Display`] を参照する
    #[inline]
    pub const fn display(&self) -> &Display {
        &self.display
    }

    /// 内部の [`Display`] を可変参照する（同期後の `clear_dirty` 等に使う）
    #[inline]
    pub const fn display_mut(&mut self) -> &mut Display {
        &mut self.display
    }

    /// 使用している近似許容差
    #[inline]
    pub const fn tolerance(&self) -> f64 {
        self.tolerance
    }

    /// 構築時の起点
    #[inline]
    pub const fn origin(&self) -> Origin {
        self.origin
    }

    /// 印刷表示向けに構築したか
    #[inline]
    pub const fn is_print(&self) -> bool {
        self.print
    }

    /// 保持している行数（削除済みを含む）
    #[inline]
    pub fn row_count(&self) -> usize {
        self.row_ids.len()
    }

    /// 要素 ID に対応する表示行番号を引く
    #[inline]
    pub fn row_of_id(&self, id: &str) -> Option<u32> {
        self.id_to_row.get(id).copied()
    }

    /// 表示行番号に対応する要素 ID を引く
    #[inline]
    pub fn id_of_row(&self, row: u32) -> Option<&str> {
        self.row_ids.get(row as usize).map(String::as_str)
    }

    /// 行 `row` が生存しているか
    #[inline]
    pub fn is_alive(&self, row: u32) -> bool {
        self.alive.get(row as usize).copied().unwrap_or(false)
    }

    /// 行 `row` の囲む箱 `[min_x, min_y, max_x, max_y]`
    #[inline]
    pub fn row_bounds(&self, row: u32) -> Option<[f64; 4]> {
        if !self.is_alive(row) {
            return None;
        }
        self.row_bounds.get(row as usize).copied().flatten()
    }

    /// 生存している全行を合わせた囲む箱
    pub fn bounds(&self) -> Option<[f64; 4]> {
        let mut bounds = Bounds::default();
        for (idx, &alive) in self.alive.iter().enumerate() {
            if alive && let Some(Some([x0, y0, x1, y1])) = self.row_bounds.get(idx) {
                bounds.add([*x0, *y0]);
                bounds.add([*x1, *y1]);
            }
        }
        bounds.get()
    }

    /// モデル空間の単一要素を末尾へ差分追加する。予算超過・中断時は状態を変えない。
    pub fn push_model_element(
        &mut self,
        drawing: &Drawing2D,
        element: &Element<ModelPoint>,
        id: &str,
        fonts: &FontSet<'_>,
        cx: &mut Cx<'_>,
    ) -> Result<u32, (Stop, Ref)> {
        let (scratch, counts, style) =
            self.expand_single_model_element(drawing, element, id, fonts, cx)?;
        let shape_bytes: u64 = scratch
            .new_shapes
            .iter()
            .map(|(_, s)| s.bytes() as u64)
            .sum();
        cx.check(Kind::DecodedBytes, shape_bytes)
            .map_err(|stop| (stop, element.source.clone()))?;
        // まず新しい行の予算を確かめつつ Display へ反映し、失敗すれば字形表も触らない
        let old_shape_len = self.display.glyph_shapes.len();
        for (key, shape) in scratch.new_shapes {
            if let Err(stop) = self.display.push_glyph_shape_with_cx(shape, cx) {
                self.display.glyph_shapes.truncate(old_shape_len);
                return Err((stop, element.source.clone()));
            }
            let shape_id = (self.display.glyph_shapes.len() - 1) as u32;
            self.glyph_cache.insert(key, shape_id);
        }
        let row = match self.display.push_all_with_cx(cx, counts, style, |w| {
            for &(seg, s) in &scratch.segments {
                w.push_segment_raw(seg, s);
            }
            for &(arc, s) in &scratch.arcs {
                w.push_arc_raw(arc, s);
            }
            for &(txt, s) in &scratch.texts {
                w.push_text_raw(txt, s);
            }
            for &(tri, s) in &scratch.triangles {
                w.push_triangle_raw(tri, s);
            }
            for &(g, sid, s) in &scratch.glyphs {
                w.push_glyph_raw(g, sid, s);
            }
        }) {
            Ok(row) => row,
            Err(stop) => {
                // 追加した字形定義とキャッシュを巻き戻す
                self.display.glyph_shapes.truncate(old_shape_len);
                self.glyph_cache
                    .retain(|_, v| (*v as usize) < old_shape_len);
                return Err((stop, element.source.clone()));
            }
        };
        let bounds = self.display.row_bounds(row);
        self.row_ids.push(id.to_owned());
        self.id_to_row.insert(id.to_owned(), row);
        self.alive.push(true);
        self.row_bounds.push(bounds);
        Ok(row)
    }

    /// 既存行 `row` をモデル空間要素の新しい内容で差分更新する（移動・置換・スタイル変更）。
    /// 6 種のプリミティブ数が同じなら同じスロットを書き換え、変わったときだけ後ろへ置き直す。
    /// 予算超過・中断時は状態を変えない。
    pub fn update_model_element(
        &mut self,
        row: u32,
        drawing: &Drawing2D,
        element: &Element<ModelPoint>,
        id: &str,
        fonts: &FontSet<'_>,
        cx: &mut Cx<'_>,
    ) -> Result<(), (Stop, Ref)> {
        if (row as usize) >= self.row_ids.len() {
            return Ok(());
        }
        let (scratch, counts, style) =
            self.expand_single_model_element(drawing, element, id, fonts, cx)?;
        let old_shape_len = self.display.glyph_shapes.len();
        for (key, shape) in scratch.new_shapes {
            if let Err(stop) = self.display.push_glyph_shape_with_cx(shape, cx) {
                self.display.glyph_shapes.truncate(old_shape_len);
                self.glyph_cache
                    .retain(|_, v| (*v as usize) < old_shape_len);
                return Err((stop, element.source.clone()));
            }
            let shape_id = (self.display.glyph_shapes.len() - 1) as u32;
            self.glyph_cache.insert(key, shape_id);
        }
        if let Err(stop) = self
            .display
            .update_all_with_cx(cx, row, counts, style, |w| {
                for &(seg, s) in &scratch.segments {
                    w.push_segment_raw(seg, s);
                }
                for &(arc, s) in &scratch.arcs {
                    w.push_arc_raw(arc, s);
                }
                for &(txt, s) in &scratch.texts {
                    w.push_text_raw(txt, s);
                }
                for &(tri, s) in &scratch.triangles {
                    w.push_triangle_raw(tri, s);
                }
                for &(g, sid, s) in &scratch.glyphs {
                    w.push_glyph_raw(g, sid, s);
                }
            })
        {
            self.display.glyph_shapes.truncate(old_shape_len);
            self.glyph_cache
                .retain(|_, v| (*v as usize) < old_shape_len);
            return Err((stop, element.source.clone()));
        }
        if let Some(alive) = self.alive.get_mut(row as usize) {
            *alive = true;
        }
        if let Some(slot) = self.row_bounds.get_mut(row as usize) {
            *slot = self.display.row_bounds(row);
        }
        Ok(())
    }

    fn expand_single_model_element(
        &self,
        drawing: &Drawing2D,
        element: &Element<ModelPoint>,
        id: &str,
        fonts: &FontSet<'_>,
        cx: &mut Cx<'_>,
    ) -> Result<ExpandedRow, (Stop, Ref)> {
        let layer_def = drawing.layer(element.layer);
        let color = match element.style.color {
            Inherit::Own(c) => Some(c),
            Inherit::Layer => layer_def
                .and_then(|l| l.style.as_ref())
                .and_then(|s| s.color),
            Inherit::Block => None,
        };
        let style = style_of(element.layer, color);
        let visit = VisitRef {
            item: Item::Model(element),
            id,
            path: &[],
            transform: Affine::IDENTITY,
            view_scale: None,
            layer: element.layer,
            layer_definition: layer_def,
            color,
            line_type: None,
            line_weight: None,
            clips: &[],
            visible: true,
            printable: true,
        };
        let parted = BTreeSet::new();
        let mut scratch = RowScratch::default();
        let mut expander = Expander {
            drawing,
            fonts,
            tolerance: self.tolerance,
            dimension_display: None,
            existing_glyph_cache: &self.glyph_cache,
            base_shape_count: self.display.glyph_shapes.len(),
            cx,
        };
        expander.emit_element(&visit, element, false, &parted, style, &mut scratch)?;
        let counts = scratch.counts().ok_or_else(|| {
            (
                Stop::Exceeded(zumen_base::Exceeded::new(
                    Kind::Elements,
                    u64::from(u32::MAX),
                    u64::MAX,
                )),
                element.source.clone(),
            )
        })?;
        Ok((scratch, counts, style))
    }

    /// 行 `row` を非表示（削除状態）にする（持ち主列の 64 要素ブロックだけを変更する）
    pub fn remove_row(&mut self, row: u32) {
        if let Some(alive) = self.alive.get_mut(row as usize)
            && *alive
        {
            *alive = false;
            self.display.hide(row);
        }
    }

    /// 削除した行 `row` を復元する（取り消し用）
    pub fn restore_row(&mut self, row: u32) {
        if let Some(alive) = self.alive.get_mut(row as usize)
            && !*alive
        {
            *alive = true;
            self.display.show(row);
        }
    }

    /// 点 `point` から許容距離 `tolerance` 以内にある生存行を `(行番号, 要素 ID)` の昇順で返す
    pub fn select_point(
        &self,
        point: [f64; 2],
        tolerance: f64,
        cx: &mut Cx<'_>,
    ) -> Result<Vec<(u32, &str)>, Stop> {
        let mut out = Vec::new();
        let mut no_sym =
            |_: u32, _: [f64; 2], _: f64, _: &[f64; 6], _: u32, _: &mut Cx<'_>| Ok(false);
        for (idx, &alive) in self.alive.iter().enumerate() {
            cx.check(Kind::Work, 1)?;
            if !alive {
                continue;
            }
            let Ok(row) = u32::try_from(idx) else {
                continue;
            };
            let bounds = self.row_bounds.get(idx).copied().flatten();
            if self.display.row_hits_point_with_cx(
                row,
                bounds,
                point,
                tolerance,
                &IDENTITY_XFORM,
                0,
                &mut no_sym,
                cx,
            )? && let Some(id) = self.row_ids.get(idx)
            {
                out.push((row, id.as_str()));
            }
        }
        Ok(out)
    }

    /// 矩形 `rect = [min_x, min_y, max_x, max_y]` と重なる生存行を `(行番号, 要素 ID)` の昇順で返す
    pub fn select_rect(&self, rect: [f64; 4], cx: &mut Cx<'_>) -> Result<Vec<(u32, &str)>, Stop> {
        let [rx0, ry0, rx1, ry1] = rect;
        if !(rx0.is_finite() && ry0.is_finite() && rx1.is_finite() && ry1.is_finite()) {
            return Ok(Vec::new());
        }
        let (x_min, x_max) = if rx0 <= rx1 { (rx0, rx1) } else { (rx1, rx0) };
        let (y_min, y_max) = if ry0 <= ry1 { (ry0, ry1) } else { (ry1, ry0) };
        let mut out = Vec::new();
        for (idx, &alive) in self.alive.iter().enumerate() {
            cx.check(Kind::Work, 1)?;
            if !alive {
                continue;
            }
            let Some(Some([bx0, by0, bx1, by1])) = self.row_bounds.get(idx) else {
                continue;
            };
            if *bx1 >= x_min
                && *bx0 <= x_max
                && *by1 >= y_min
                && *by0 <= y_max
                && let (Ok(row), Some(id)) = (u32::try_from(idx), self.row_ids.get(idx))
            {
                out.push((row, id.as_str()));
            }
        }
        Ok(out)
    }

    /// ZLDP 版 2（全 20 列）のパケットを書き出す
    pub fn encode_packet_v2(
        &self,
        full: bool,
        cx: &mut Cx<'_>,
    ) -> Result<Vec<u8>, display_wire::Error> {
        display_wire::encode_v2(&self.display, full, cx)
    }

    /// 未同期の共有字形定義（[`zumen_live::DisplayDirty::glyph_shapes_since`] 以降）をパケットへ書き出す
    pub fn encode_dirty_glyph_shapes(
        &self,
        cx: &mut Cx<'_>,
    ) -> Result<Vec<u8>, display_wire::Error> {
        display_wire::encode_glyph_shapes(&self.display, self.display.dirty.glyph_shapes_since, cx)
    }

    /// 常駐表示バッファーと行対応表の合計メモリ見積もり（バイト）
    pub fn bytes(&self) -> usize {
        let ids_bytes: usize = self
            .row_ids
            .iter()
            .map(|id| id.len().saturating_add(24))
            .sum();
        self.display
            .bytes()
            .saturating_add(ids_bytes)
            .saturating_add(self.alive.len())
            .saturating_add(self.row_bounds.len().saturating_mul(40))
            .saturating_add(self.glyph_cache.len().saturating_mul(48))
    }
}
