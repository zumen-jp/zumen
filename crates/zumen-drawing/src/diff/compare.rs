//! 2 要素の幾何・文字・スタイルの差分分類と幾何距離・固有署名の計算。

use zumen_base::{Cx, Kind, Stop};

use crate::{
    Background, BackgroundFill, Border, Borders, CellContent, CellData, CellFormat, CellValue,
    Clip, Color, Fill, Format, Gradient, Inherit, Label, LineWeight, Pattern, PatternLine,
    PointLook, Scaled, Span, TableFormats,
};

use super::DiffBbox;
use super::extract::{
    Attribute2, Branch2, Callout2, CalloutContent2, Dimension2, DimensionKind2, Edge2, ElemView,
    Formatted2, Geom2, Grid2, Hatch2, HatchBoundary2, LineTypeRef, ResolvedLength, Spline2,
    StyleView, Symbol2, Table2, Text2, TextPlacement2, Underlay2, UnderlayFrame2, Vertex2,
    arc_sweep, clean_zero,
};

/// 2 要素の比較結果
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Comparison {
    pub(crate) geometry_changed: bool,
    pub(crate) text_changed: bool,
    pub(crate) style_changed: bool,
    pub(crate) displacement: Option<f64>,
}

/// 許容差超過（near-miss）の検出に使う並進不変の固有署名
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum IntrinsicSignature {
    Line {
        length_q: i64,
        angle_q: i64,
        layer: Option<String>,
    },
    Circle {
        radius_q: i64,
        layer: Option<String>,
    },
    Arc {
        radius_q: i64,
        start_q: i64,
        sweep_q: i64,
        layer: Option<String>,
    },
    Text {
        content: String,
        layer: Option<String>,
    },
    Symbol {
        name: String,
        layer: Option<String>,
    },
    Boxed {
        count: u64,
        width_q: i64,
        height_q: i64,
        layer: Option<String>,
    },
}

/// 2 点のユークリッド距離（`libm::hypot` により決定性とあふれ耐性を保つ）
pub(crate) fn point_dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    clean_zero(libm::hypot(b[0] - a[0], b[1] - a[1]))
}

/// 角度の最小差（度、0〜180）
pub(crate) fn angle_diff_deg(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(360.0);
    clean_zero(d.min(360.0 - d))
}

fn within(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

fn opt_within(a: Option<f64>, b: Option<f64>, tol: f64) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => within(x, y, tol),
        _ => false,
    }
}

fn len_eq(a: Option<ResolvedLength>, b: Option<ResolvedLength>, tol: f64) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(ResolvedLength::Space(x)), Some(ResolvedLength::Space(y)))
        | (Some(ResolvedLength::Paper(x)), Some(ResolvedLength::Paper(y))) => within(x, y, tol),
        _ => false,
    }
}

fn len_diff(a: Option<ResolvedLength>, b: Option<ResolvedLength>) -> f64 {
    match (a, b) {
        (None, None) => 0.0,
        (Some(ResolvedLength::Space(x)), Some(ResolvedLength::Space(y)))
        | (Some(ResolvedLength::Paper(x)), Some(ResolvedLength::Paper(y))) => (x - y).abs(),
        _ => f64::INFINITY,
    }
}

/// 色の比較。図面内の RGB が双方にあれば RGB を優先し、色表の推測は行わない
fn color_eq(a: Color, b: Color) -> bool {
    match (a.rgb, b.rgb) {
        (Some(ra), Some(rb)) => ra == rb,
        (None, None) => a.code == b.code,
        _ => false,
    }
}

fn inherit_color_eq(a: Inherit<Color>, b: Inherit<Color>) -> bool {
    match (a, b) {
        (Inherit::Layer, Inherit::Layer) | (Inherit::Block, Inherit::Block) => true,
        (Inherit::Own(ca), Inherit::Own(cb)) => color_eq(ca, cb),
        _ => false,
    }
}

fn line_type_eq(a: &LineTypeRef, b: &LineTypeRef) -> bool {
    match (a, b) {
        (LineTypeRef::Layer, LineTypeRef::Layer) | (LineTypeRef::Block, LineTypeRef::Block) => true,
        (LineTypeRef::Own(Some(na)), LineTypeRef::Own(Some(nb))) => na.eq_ignore_ascii_case(nb),
        (LineTypeRef::Own(None), LineTypeRef::Own(None)) => true,
        _ => false,
    }
}

fn line_weight_eq(a: LineWeight, b: LineWeight, tol: f64) -> bool {
    match (a, b) {
        (LineWeight::Default, LineWeight::Default) => true,
        (LineWeight::Width(wa), LineWeight::Width(wb)) => within(wa.0, wb.0, tol),
        _ => false,
    }
}

fn opt_inherit_weight_eq(
    a: Option<Inherit<LineWeight>>,
    b: Option<Inherit<LineWeight>>,
    tol: f64,
) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Inherit::Layer), Some(Inherit::Layer))
        | (Some(Inherit::Block), Some(Inherit::Block)) => true,
        (Some(Inherit::Own(wa)), Some(Inherit::Own(wb))) => line_weight_eq(wa, wb, tol),
        _ => false,
    }
}

pub(crate) fn style_changed(a: &StyleView, b: &StyleView, geo_tol: f64) -> bool {
    a.layer_name != b.layer_name
        || !inherit_color_eq(a.own_color, b.own_color)
        || !inherit_color_eq(a.resolved_color, b.resolved_color)
        || !line_type_eq(&a.own_line_type, &b.own_line_type)
        || !line_type_eq(&a.resolved_line_type, &b.resolved_line_type)
        || !within(a.line_type_scale, b.line_type_scale, geo_tol)
        || !opt_inherit_weight_eq(a.own_line_weight, b.own_line_weight, geo_tol)
        || !opt_inherit_weight_eq(a.resolved_line_weight, b.resolved_line_weight, geo_tol)
        || a.own_transparency != b.own_transparency
        || a.resolved_transparency != b.resolved_transparency
}

pub(crate) fn bbox_corner_dist(a: Option<DiffBbox>, b: Option<DiffBbox>) -> Option<f64> {
    let (Some(a), Some(b)) = (a, b) else {
        return None;
    };
    let d = (a.min_x - b.min_x)
        .abs()
        .max((a.min_y - b.min_y).abs())
        .max((a.max_x - b.max_x).abs())
        .max((a.max_y - b.max_y).abs());
    d.is_finite().then_some(clean_zero(d))
}

/// 2 要素の幾何・文字・スタイルを比較する
pub(crate) fn compare_elements(
    b: &ElemView,
    a: &ElemView,
    geo_tol: f64,
    ang_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<Comparison, Stop> {
    cx.check(Kind::Work, 1)?;
    let mut sty_changed = style_changed(&b.style, &a.style, geo_tol);
    let mut txt_changed = false;
    let geo_changed;
    let displacement: Option<f64>;

    match (&b.geom, &a.geom) {
        (
            Geom2::Line { start: bs, end: be },
            Geom2::Line {
                start: as_,
                end: ae,
            },
        ) => {
            let d = line_dist(*bs, *be, *as_, *ae);
            displacement = d.is_finite().then_some(clean_zero(d));
            geo_changed = !d.is_finite() || d > geo_tol;
        }
        (
            Geom2::Circle {
                center: bc,
                radius: br,
            },
            Geom2::Circle {
                center: ac,
                radius: ar,
            },
        ) => {
            let dc = point_dist(*bc, *ac);
            let dr = (br - ar).abs();
            let d = dc.max(dr);
            displacement = d.is_finite().then_some(clean_zero(d));
            geo_changed = !d.is_finite() || d > geo_tol;
        }
        (Geom2::Curve(be), Geom2::Curve(ae)) => {
            let (changed, dist) = compare_edge(be, ae, geo_tol, ang_tol, cx)?;
            geo_changed = changed;
            displacement = dist;
        }
        (
            Geom2::Polyline {
                vertices: bv,
                closed: bc,
                width: bw,
                vertex_widths: bvw,
                line_type_generation: bltg,
            },
            Geom2::Polyline {
                vertices: av,
                closed: ac,
                width: aw,
                vertex_widths: avw,
                line_type_generation: altg,
            },
        ) => {
            let (v_changed, dist) = compare_vertices(bv, *bc, av, *ac, geo_tol, cx)?;
            let vw_changed = bvw.len() != avw.len()
                || bvw
                    .iter()
                    .zip(avw)
                    .any(|(x, y)| !len_eq(x[0], y[0], geo_tol) || !len_eq(x[1], y[1], geo_tol));
            geo_changed = v_changed || *bc != *ac || !len_eq(*bw, *aw, geo_tol) || vw_changed;
            sty_changed |= *bltg != *altg;
            displacement = dist.or_else(|| bbox_corner_dist(b.bbox, a.bbox));
        }
        (Geom2::Text(bt), Geom2::Text(at)) => {
            let (g, t, s, d) = compare_text(bt, at, geo_tol, ang_tol);
            geo_changed = g;
            txt_changed = t;
            sty_changed |= s;
            displacement = d;
        }
        (Geom2::Formatted(bf), Geom2::Formatted(af)) => {
            let (g, t, s, d) = compare_formatted(bf, af, geo_tol, ang_tol, cx)?;
            geo_changed = g;
            txt_changed = t;
            sty_changed |= s;
            displacement = d;
        }
        (Geom2::Text(bt), Geom2::Formatted(af)) => {
            let (g, t, s, d) = compare_text_and_formatted(bt, af, geo_tol, ang_tol);
            geo_changed = g;
            txt_changed = t;
            sty_changed |= s;
            displacement = d;
        }
        (Geom2::Formatted(bf), Geom2::Text(at)) => {
            let (g, t, s, d) = compare_text_and_formatted(at, bf, geo_tol, ang_tol);
            geo_changed = g;
            txt_changed = t;
            sty_changed |= s;
            displacement = d;
        }
        (Geom2::Dimension(bd), Geom2::Dimension(ad)) => {
            let (g, t, s, d) = compare_dimension(bd, ad, geo_tol, ang_tol, cx)?;
            geo_changed = g;
            txt_changed = t;
            sty_changed |= s;
            displacement = d.or_else(|| bbox_corner_dist(b.bbox, a.bbox));
        }
        (
            Geom2::Leader {
                path: bp,
                spline: bs,
                arrow: ba,
                style: bst,
            },
            Geom2::Leader {
                path: ap,
                spline: as_,
                arrow: aa,
                style: ast,
            },
        ) => {
            let (p_changed, dist) = compare_point_list(bp, ap, geo_tol, false, cx)?;
            geo_changed = p_changed || *bs != *as_ || *ba != *aa;
            sty_changed |= bst != ast;
            displacement = dist.or_else(|| bbox_corner_dist(b.bbox, a.bbox));
        }
        (Geom2::Callout(bc), Geom2::Callout(ac)) => {
            let (g, t, s, d) = compare_callout(bc, ac, geo_tol, ang_tol, cx)?;
            geo_changed = g;
            txt_changed = t;
            sty_changed |= s;
            displacement = d.or_else(|| bbox_corner_dist(b.bbox, a.bbox));
        }
        (Geom2::Table(bt), Geom2::Table(at)) => {
            let (g, t, s, d) = compare_table(bt, at, geo_tol, ang_tol, cx)?;
            geo_changed = g;
            txt_changed = t;
            sty_changed |= s;
            displacement = d.or_else(|| bbox_corner_dist(b.bbox, a.bbox));
        }
        (Geom2::Underlay(bu), Geom2::Underlay(au)) => {
            let (g, s, d) = compare_underlay(bu, au, geo_tol, ang_tol, cx)?;
            geo_changed = g;
            sty_changed |= s;
            displacement = d.or_else(|| bbox_corner_dist(b.bbox, a.bbox));
        }
        (Geom2::Symbol(bs), Geom2::Symbol(as_)) => {
            let (g, t, s, d) = compare_symbol(bs, as_, geo_tol, ang_tol, cx)?;
            geo_changed = g;
            txt_changed = t;
            sty_changed |= s;
            displacement = d;
        }
        (Geom2::Hatch(bh), Geom2::Hatch(ah)) => {
            let (g, s) = compare_hatch(bh, ah, geo_tol, ang_tol, cx)?;
            geo_changed = g;
            sty_changed |= s;
            displacement = bbox_corner_dist(b.bbox, a.bbox);
        }
        (
            Geom2::Point {
                position: bp,
                rotation: br,
                look: bl,
                construction: bc,
            },
            Geom2::Point {
                position: ap,
                rotation: ar,
                look: al,
                construction: ac,
            },
        ) => {
            let d = point_dist(*bp, *ap);
            displacement = d.is_finite().then_some(clean_zero(d));
            geo_changed = !d.is_finite() || d > geo_tol || angle_diff_deg(*br, *ar) > ang_tol;
            sty_changed |= !point_look_eq(bl, al, geo_tol) || *bc != *ac;
        }
        _ => {
            // 非有限や未対応形状を含む安定 ID 一致など: ハッシュの差分で幾何変更を検出する
            geo_changed = b.hash != a.hash && !sty_changed;
            displacement = bbox_corner_dist(b.bbox, a.bbox);
        }
    }

    Ok(Comparison {
        geometry_changed: geo_changed,
        text_changed: txt_changed,
        style_changed: sty_changed,
        displacement,
    })
}

/// 幾何照合に使う距離（空間単位、用紙は mm）。対応付け対象外なら `None`
pub(crate) fn geometric_distance(
    b: &ElemView,
    a: &ElemView,
    geo_tol: f64,
    ang_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<Option<f64>, Stop> {
    cx.check(Kind::Work, 1)?;
    let compatible_kind = b.kind == a.kind
        || matches!(
            (b.kind, a.kind),
            (super::ElementKind::Text, super::ElementKind::FormattedText)
                | (super::ElementKind::FormattedText, super::ElementKind::Text)
        );
    if !compatible_kind || b.sub_kind != a.sub_kind {
        return Ok(None);
    }
    let dist = match (&b.geom, &a.geom) {
        (
            Geom2::Line { start: bs, end: be },
            Geom2::Line {
                start: as_,
                end: ae,
            },
        ) => Some(line_dist(*bs, *be, *as_, *ae)),
        (
            Geom2::Circle {
                center: bc,
                radius: br,
            },
            Geom2::Circle {
                center: ac,
                radius: ar,
            },
        ) => Some(point_dist(*bc, *ac).max((br - ar).abs())),
        (Geom2::Curve(be), Geom2::Curve(ae)) => {
            let (_, d) = compare_edge(be, ae, geo_tol, ang_tol, cx)?;
            d.or_else(|| bbox_corner_dist(b.bbox, a.bbox))
        }
        (
            Geom2::Polyline {
                vertices: bv,
                closed: bc,
                ..
            },
            Geom2::Polyline {
                vertices: av,
                closed: ac,
                ..
            },
        ) => {
            let (_, d) = compare_vertices(bv, *bc, av, *ac, geo_tol, cx)?;
            d.or_else(|| bbox_corner_dist(b.bbox, a.bbox))
        }
        (Geom2::Text(bt), Geom2::Text(at)) => text_anchor_dist(&bt.placement, &at.placement),
        (Geom2::Formatted(bf), Geom2::Formatted(af)) => Some(point_dist(bf.point, af.point)),
        (Geom2::Text(bt), Geom2::Formatted(af)) => {
            Some(point_dist(text_anchor_point(&bt.placement), af.point))
        }
        (Geom2::Formatted(bf), Geom2::Text(at)) => {
            Some(point_dist(bf.point, text_anchor_point(&at.placement)))
        }
        (Geom2::Dimension(bd), Geom2::Dimension(ad)) => {
            dimension_dist(&bd.kind, &ad.kind).or_else(|| bbox_corner_dist(b.bbox, a.bbox))
        }
        (Geom2::Leader { path: bp, .. }, Geom2::Leader { path: ap, .. }) => {
            let (_, d) = compare_point_list(bp, ap, geo_tol, false, cx)?;
            d.or_else(|| bbox_corner_dist(b.bbox, a.bbox))
        }
        (Geom2::Symbol(bs), Geom2::Symbol(as_)) => Some(point_dist(bs.position, as_.position)),
        (Geom2::Point { position: bp, .. }, Geom2::Point { position: ap, .. }) => {
            Some(point_dist(*bp, *ap))
        }
        (Geom2::Callout(_), Geom2::Callout(_))
        | (Geom2::Table(_), Geom2::Table(_))
        | (Geom2::Hatch(_), Geom2::Hatch(_)) => bbox_corner_dist(b.bbox, a.bbox),
        _ => None,
    };
    Ok(dist.filter(|d| d.is_finite()).map(clean_zero))
}

/// 並進不変の固有署名。許容差超過の候補を O(U log U) で検出する
pub(crate) fn intrinsic_signature(
    e: &ElemView,
    geo_tol: f64,
    ang_tol: f64,
) -> Option<IntrinsicSignature> {
    let step = geo_tol.max(1e-6);
    let ang_step = ang_tol.max(1e-6);
    let quant = |v: f64, s: f64| -> Option<i64> {
        let q = libm::round(v / s);
        (q.is_finite() && q.abs() < 4e18).then_some(q as i64)
    };
    match &e.geom {
        Geom2::Line { start, end } | Geom2::Curve(Edge2::Line { start, end }) => {
            let len = point_dist(*start, *end);
            let mut ang = libm::atan2(end[1] - start[1], end[0] - start[0])
                .to_degrees()
                .rem_euclid(180.0);
            if ang >= 180.0 - ang_step * 0.5 {
                ang = 0.0;
            }
            Some(IntrinsicSignature::Line {
                length_q: quant(len, step)?,
                angle_q: quant(ang, ang_step)?,
                layer: e.style.layer_name.clone(),
            })
        }
        Geom2::Circle { radius, .. } => Some(IntrinsicSignature::Circle {
            radius_q: quant(*radius, step)?,
            layer: e.style.layer_name.clone(),
        }),
        Geom2::Curve(Edge2::Arc {
            radius,
            start,
            end,
            counterclockwise,
            ..
        }) => {
            let (from, sw) = arc_sweep(*start, *end, *counterclockwise);
            Some(IntrinsicSignature::Arc {
                radius_q: quant(*radius, step)?,
                start_q: quant(from, ang_step)?,
                sweep_q: quant(sw, ang_step)?,
                layer: e.style.layer_name.clone(),
            })
        }
        Geom2::Text(t) if !t.content.is_empty() => Some(IntrinsicSignature::Text {
            content: t.content.clone(),
            layer: e.style.layer_name.clone(),
        }),
        Geom2::Formatted(f) if !f.content.is_empty() => Some(IntrinsicSignature::Text {
            content: f.content.clone(),
            layer: e.style.layer_name.clone(),
        }),
        Geom2::Symbol(s) if !s.key.name.is_empty() => Some(IntrinsicSignature::Symbol {
            name: s.key.name.clone(),
            layer: e.style.layer_name.clone(),
        }),
        Geom2::Polyline { vertices, .. } => {
            let bbox = e.bbox?;
            let w = bbox.max_x - bbox.min_x;
            let h = bbox.max_y - bbox.min_y;
            if w == 0.0 && h == 0.0 {
                return None;
            }
            Some(IntrinsicSignature::Boxed {
                count: vertices.len() as u64,
                width_q: quant(w, step)?,
                height_q: quant(h, step)?,
                layer: e.style.layer_name.clone(),
            })
        }
        Geom2::Hatch(hatch) => {
            let bbox = e.bbox?;
            let w = bbox.max_x - bbox.min_x;
            let h = bbox.max_y - bbox.min_y;
            if w == 0.0 && h == 0.0 {
                return None;
            }
            Some(IntrinsicSignature::Boxed {
                count: hatch.loops.len() as u64,
                width_q: quant(w, step)?,
                height_q: quant(h, step)?,
                layer: e.style.layer_name.clone(),
            })
        }
        _ => None,
    }
}

fn line_dist(bs: [f64; 2], be: [f64; 2], as_: [f64; 2], ae: [f64; 2]) -> f64 {
    let same = point_dist(bs, as_).max(point_dist(be, ae));
    let rev = point_dist(bs, ae).max(point_dist(be, as_));
    same.min(rev)
}

fn arc_point(center: [f64; 2], r: f64, deg: f64) -> [f64; 2] {
    let t = deg.to_radians();
    [center[0] + r * libm::cos(t), center[1] + r * libm::sin(t)]
}

fn compare_edge(
    b: &Edge2,
    a: &Edge2,
    geo_tol: f64,
    ang_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<(bool, Option<f64>), Stop> {
    cx.check(Kind::Work, 1)?;
    Ok(match (b, a) {
        (
            Edge2::Line { start: bs, end: be },
            Edge2::Line {
                start: as_,
                end: ae,
            },
        ) => {
            let d = line_dist(*bs, *be, *as_, *ae);
            (!d.is_finite() || d > geo_tol, d.is_finite().then_some(d))
        }
        (
            Edge2::Arc {
                center: bc,
                radius: br,
                start: bs,
                end: be,
                counterclockwise: bccw,
            },
            Edge2::Arc {
                center: ac,
                radius: ar,
                start: as_,
                end: ae,
                counterclockwise: accw,
            },
        ) => {
            let (bf, bsw) = arc_sweep(*bs, *be, *bccw);
            let (af, asw) = arc_sweep(*as_, *ae, *accw);
            let dc = point_dist(*bc, *ac);
            let dr = (br - ar).abs();
            let bp0 = arc_point(*bc, *br, bf);
            let bp1 = arc_point(*bc, *br, bf + bsw);
            let bpm = arc_point(*bc, *br, bf + bsw * 0.5);
            let ap0 = arc_point(*ac, *ar, af);
            let ap1 = arc_point(*ac, *ar, af + asw);
            let apm = arc_point(*ac, *ar, af + asw * 0.5);
            let end_d = line_dist(bp0, bp1, ap0, ap1).max(point_dist(bpm, apm));
            let d = dc.max(dr).max(end_d);
            let full = bsw >= 360.0 - ang_tol && asw >= 360.0 - ang_tol;
            let ang_changed = if full {
                (bsw - asw).abs() > ang_tol
            } else {
                angle_diff_deg(bf, af) > ang_tol || (bsw - asw).abs() > ang_tol
            };
            let changed = !dc.is_finite() || dc > geo_tol || dr > geo_tol || ang_changed;
            (changed, d.is_finite().then_some(clean_zero(d)))
        }
        (
            Edge2::Elliptic {
                center: bc,
                major: bm,
                ratio: br,
                start: bs,
                end: be,
                counterclockwise: bccw,
            },
            Edge2::Elliptic {
                center: ac,
                major: am,
                ratio: ar,
                start: as_,
                end: ae,
                counterclockwise: accw,
            },
        ) => {
            let (bf, bsw) = arc_sweep(*bs, *be, *bccw);
            let (af, asw) = arc_sweep(*as_, *ae, *accw);
            let dc = point_dist(*bc, *ac);
            let dm = point_dist(*bm, *am);
            let major_len = point_dist(*bc, *bm).max(point_dist(*ac, *am));
            let d_ratio = (br - ar).abs() * major_len.max(1.0);
            let d = dc.max(dm).max(d_ratio);
            let full = bsw >= 360.0 - ang_tol && asw >= 360.0 - ang_tol;
            let ang_changed = if full {
                (bsw - asw).abs() > ang_tol
            } else {
                angle_diff_deg(bf, af) > ang_tol || (bsw - asw).abs() > ang_tol
            };
            let changed = !d.is_finite()
                || dc > geo_tol
                || dm > geo_tol
                || (br - ar).abs() > geo_tol
                || ang_changed;
            (changed, d.is_finite().then_some(clean_zero(d)))
        }
        (Edge2::Spline(bs), Edge2::Spline(as_)) => compare_spline(bs, as_, geo_tol, cx)?,
        (
            Edge2::Clothoid {
                origin: bo,
                parameter: bp,
                angle: ba,
                counterclockwise: bccw,
                start: bs,
                end: be,
            },
            Edge2::Clothoid {
                origin: ao,
                parameter: ap,
                angle: aa,
                counterclockwise: accw,
                start: as_,
                end: ae,
            },
        ) => {
            let do_ = point_dist(*bo, *ao);
            let d = do_
                .max((bp - ap).abs())
                .max((bs - as_).abs())
                .max((be - ae).abs());
            let changed = !d.is_finite()
                || d > geo_tol
                || angle_diff_deg(*ba, *aa) > ang_tol
                || *bccw != *accw;
            (changed, d.is_finite().then_some(clean_zero(d)))
        }
        _ => (true, None),
    })
}

fn compare_spline(
    b: &Spline2,
    a: &Spline2,
    geo_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<(bool, Option<f64>), Stop> {
    let (ctrl_changed, ctrl_d) =
        compare_point_list(&b.control, &a.control, geo_tol, !b.closed, cx)?;
    let (fit_changed, fit_d) = compare_point_list(&b.fit, &a.fit, geo_tol, !b.closed, cx)?;
    cx.check(
        Kind::Work,
        (b.knots.len() as u64).saturating_add(b.weights.len() as u64),
    )?;
    let knots_changed = b.knots.len() != a.knots.len()
        || b.knots
            .iter()
            .zip(&a.knots)
            .any(|(x, y)| !within(*x, *y, geo_tol));
    let weights_changed = b.weights.len() != a.weights.len()
        || b.weights
            .iter()
            .zip(&a.weights)
            .any(|(x, y)| !within(*x, *y, geo_tol));
    let tangent_eq = |x: Option<[f64; 2]>, y: Option<[f64; 2]>| match (x, y) {
        (None, None) => true,
        (Some(u), Some(v)) => point_dist(u, v) <= geo_tol,
        _ => false,
    };
    let changed = b.degree != a.degree
        || b.closed != a.closed
        || b.periodic != a.periodic
        || b.knot_parameterization != a.knot_parameterization
        || !opt_within(b.fit_tolerance, a.fit_tolerance, geo_tol)
        || !tangent_eq(b.start_tangent, a.start_tangent)
        || !tangent_eq(b.end_tangent, a.end_tangent)
        || ctrl_changed
        || fit_changed
        || knots_changed
        || weights_changed;
    let dist = match (ctrl_d, fit_d) {
        (Some(x), Some(y)) => Some(x.max(y)),
        (Some(x), None) | (None, Some(x)) => Some(x),
        (None, None) => None,
    };
    Ok((changed, dist))
}

fn compare_point_list(
    b: &[[f64; 2]],
    a: &[[f64; 2]],
    geo_tol: f64,
    allow_reverse: bool,
    cx: &mut Cx<'_>,
) -> Result<(bool, Option<f64>), Stop> {
    if b.len() != a.len() {
        return Ok((true, None));
    }
    cx.check(Kind::Work, b.len() as u64)?;
    if b.is_empty() {
        return Ok((false, Some(0.0)));
    }
    let mut forward = 0.0_f64;
    for (p, q) in b.iter().zip(a.iter()) {
        forward = forward.max(point_dist(*p, *q));
    }
    let best = if allow_reverse {
        cx.check(Kind::Work, b.len() as u64)?;
        let mut reverse = 0.0_f64;
        for (p, q) in b.iter().zip(a.iter().rev()) {
            reverse = reverse.max(point_dist(*p, *q));
        }
        forward.min(reverse)
    } else {
        forward
    };
    Ok((
        !best.is_finite() || best > geo_tol,
        best.is_finite().then_some(clean_zero(best)),
    ))
}

fn compare_vertices(
    b: &[Vertex2],
    b_closed: bool,
    a: &[Vertex2],
    a_closed: bool,
    geo_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<(bool, Option<f64>), Stop> {
    if b.len() != a.len() {
        return Ok((true, None));
    }
    cx.check(Kind::Work, b.len() as u64)?;
    if b.is_empty() {
        return Ok((false, Some(0.0)));
    }
    let mut fwd_pt = 0.0_f64;
    let mut fwd_bulge_changed = false;
    for (p, q) in b.iter().zip(a.iter()) {
        fwd_pt = fwd_pt.max(point_dist(p.point, q.point));
        if !within(p.bulge, q.bulge, geo_tol) {
            fwd_bulge_changed = true;
        }
    }
    let fwd_changed = !fwd_pt.is_finite() || fwd_pt > geo_tol || fwd_bulge_changed;
    if !b_closed && !a_closed && b.len() >= 2 {
        cx.check(Kind::Work, b.len() as u64)?;
        let n = b.len();
        let mut rev_pt = 0.0_f64;
        for (bv, av) in b.iter().zip(a.iter().rev()) {
            rev_pt = rev_pt.max(point_dist(bv.point, av.point));
        }
        let mut rev_bulge_changed = false;
        // 反転した開折れ線では区間 i の膨らみは a[n - 2 - i] の符号反転に対応する
        for (bv, av) in b
            .iter()
            .take(n.saturating_sub(1))
            .zip(a.iter().take(n.saturating_sub(1)).rev())
        {
            if !within(bv.bulge, -av.bulge, geo_tol) {
                rev_bulge_changed = true;
            }
        }
        let rev_changed = !rev_pt.is_finite() || rev_pt > geo_tol || rev_bulge_changed;
        let best_d = fwd_pt.min(rev_pt);
        return Ok((
            fwd_changed && rev_changed,
            best_d.is_finite().then_some(clean_zero(best_d)),
        ));
    }
    Ok((
        fwd_changed,
        fwd_pt.is_finite().then_some(clean_zero(fwd_pt)),
    ))
}

fn text_anchor_dist(b: &TextPlacement2, a: &TextPlacement2) -> Option<f64> {
    let d = match (b, a) {
        (TextPlacement2::Anchor { point: bp, .. }, TextPlacement2::Anchor { point: ap, .. }) => {
            point_dist(*bp, *ap)
        }
        (
            TextPlacement2::Between {
                first: b1,
                second: b2,
                ..
            },
            TextPlacement2::Between {
                first: a1,
                second: a2,
                ..
            },
        ) => point_dist(*b1, *a1).max(point_dist(*b2, *a2)),
        (TextPlacement2::Anchor { point: bp, .. }, TextPlacement2::Between { first: a1, .. })
        | (TextPlacement2::Between { first: bp, .. }, TextPlacement2::Anchor { point: a1, .. }) => {
            point_dist(*bp, *a1)
        }
    };
    d.is_finite().then_some(clean_zero(d))
}

fn text_anchor_point(placement: &TextPlacement2) -> [f64; 2] {
    match placement {
        TextPlacement2::Anchor { point, .. } => *point,
        TextPlacement2::Between { first, .. } => *first,
    }
}

fn compare_text_and_formatted(
    t: &Text2,
    f: &Formatted2,
    geo_tol: f64,
    ang_tol: f64,
) -> (bool, bool, bool, Option<f64>) {
    let text_changed = t.content != f.content;
    let d = point_dist(text_anchor_point(&t.placement), f.point);
    let geometry_changed = !d.is_finite()
        || d > geo_tol
        || !len_eq(t.height, f.height, geo_tol)
        || angle_diff_deg(t.rotation, f.rotation_deg) > ang_tol;
    let style_changed = t.style != f.style;
    (
        geometry_changed,
        text_changed,
        style_changed,
        d.is_finite().then_some(clean_zero(d)),
    )
}

fn compare_text(
    b: &Text2,
    a: &Text2,
    geo_tol: f64,
    ang_tol: f64,
) -> (bool, bool, bool, Option<f64>) {
    let text_changed = b.content != a.content;
    let dist = text_anchor_dist(&b.placement, &a.placement);
    let placement_changed = match (b.placement, a.placement) {
        (
            TextPlacement2::Anchor {
                point: bp,
                horizontal: bh,
                vertical: bv,
            },
            TextPlacement2::Anchor {
                point: ap,
                horizontal: ah,
                vertical: av,
            },
        ) => point_dist(bp, ap) > geo_tol || bh != ah || bv != av,
        (
            TextPlacement2::Between {
                first: b1,
                second: b2,
                fit: bf,
            },
            TextPlacement2::Between {
                first: a1,
                second: a2,
                fit: af,
            },
        ) => point_dist(b1, a1) > geo_tol || point_dist(b2, a2) > geo_tol || bf != af,
        _ => true,
    };
    let geometry_changed = placement_changed
        || !len_eq(b.height, a.height, geo_tol)
        || angle_diff_deg(b.rotation, a.rotation) > ang_tol;
    let style_changed = b.style != a.style
        || !within(b.width_factor, a.width_factor, geo_tol)
        || angle_diff_deg(b.oblique, a.oblique) > ang_tol
        || b.backward != a.backward
        || b.upside_down != a.upside_down;
    (geometry_changed, text_changed, style_changed, dist)
}

fn compare_spans(
    b: &[Span],
    a: &[Span],
    geo_tol: f64,
    ang_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<(bool, bool), Stop> {
    cx.check(Kind::Work, (b.len().max(a.len()) as u64).max(1))?;
    let pieces_eq = b.len() == a.len() && b.iter().zip(a.iter()).all(|(x, y)| x.piece == y.piece);
    let formats_eq = b.len() == a.len()
        && b.iter()
            .zip(a.iter())
            .all(|(x, y)| format_eq(&x.format, &y.format, geo_tol, ang_tol));
    Ok((!pieces_eq, !formats_eq))
}

fn scaled_f64_eq(a: Option<Scaled<f64>>, b: Option<Scaled<f64>>, tol: f64) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Scaled::Value(x)), Some(Scaled::Value(y)))
        | (Some(Scaled::Factor(x)), Some(Scaled::Factor(y))) => within(x, y, tol),
        _ => false,
    }
}

fn scaled_len_eq(
    a: Option<Scaled<crate::Length>>,
    b: Option<Scaled<crate::Length>>,
    tol: f64,
) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Scaled::Factor(x)), Some(Scaled::Factor(y))) => within(x, y, tol),
        (
            Some(Scaled::Value(crate::Length::Model(x))),
            Some(Scaled::Value(crate::Length::Model(y))),
        ) => within(x.value, y.value, tol),
        (
            Some(Scaled::Value(crate::Length::Paper(x))),
            Some(Scaled::Value(crate::Length::Paper(y))),
        ) => within(x.0, y.0, tol),
        _ => false,
    }
}

fn format_eq(a: &Format, b: &Format, geo_tol: f64, ang_tol: f64) -> bool {
    let color_ok = match (a.color, b.color) {
        (None, None) => true,
        (Some(ca), Some(cb)) => inherit_color_eq(ca, cb),
        _ => false,
    };
    let oblique_ok = match (a.oblique, b.oblique) {
        (None, None) => true,
        (Some(oa), Some(ob)) => angle_diff_deg(oa, ob) <= ang_tol,
        _ => false,
    };
    scaled_len_eq(a.height, b.height, geo_tol)
        && scaled_f64_eq(a.width_factor, b.width_factor, geo_tol)
        && scaled_f64_eq(a.tracking, b.tracking, geo_tol)
        && oblique_ok
        && a.font == b.font
        && color_ok
        && a.align == b.align
        && a.underline == b.underline
        && a.overline == b.overline
        && a.strike == b.strike
}

fn background_eq(a: Option<Background>, b: Option<Background>, geo_tol: f64) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(ba), Some(bb)) => {
            let fill_ok = match (ba.fill, bb.fill) {
                (None, None) => true,
                (Some(BackgroundFill::Screen), Some(BackgroundFill::Screen)) => true,
                (Some(BackgroundFill::Color(ca)), Some(BackgroundFill::Color(cb))) => {
                    color_eq(ca, cb)
                }
                _ => false,
            };
            fill_ok
                && ba.frame == bb.frame
                && within(ba.scale, bb.scale, geo_tol)
                && ba.transparency == bb.transparency
        }
        _ => false,
    }
}

fn compare_formatted(
    b: &Formatted2,
    a: &Formatted2,
    geo_tol: f64,
    ang_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<(bool, bool, bool, Option<f64>), Stop> {
    let (span_txt_changed, span_fmt_changed) = if !b.spans.is_empty() || !a.spans.is_empty() {
        compare_spans(&b.spans, &a.spans, geo_tol, ang_tol, cx)?
    } else {
        (b.content != a.content, false)
    };
    let text_changed = span_txt_changed;
    let d = point_dist(b.point, a.point);
    let geometry_changed = !d.is_finite()
        || d > geo_tol
        || !len_eq(b.height, a.height, geo_tol)
        || !len_eq(b.width, a.width, geo_tol)
        || !len_eq(b.frame_height, a.frame_height, geo_tol)
        || b.horizontal != a.horizontal
        || b.vertical != a.vertical
        || angle_diff_deg(b.rotation_deg, a.rotation_deg) > ang_tol
        || b.flow != a.flow
        || !within(b.line_spacing.factor, a.line_spacing.factor, geo_tol)
        || b.line_spacing.exact != a.line_spacing.exact;
    let style_changed = span_fmt_changed
        || b.style != a.style
        || !background_eq(b.background, a.background, geo_tol);
    Ok((
        geometry_changed,
        text_changed,
        style_changed,
        d.is_finite().then_some(clean_zero(d)),
    ))
}

fn dimension_dist(b: &DimensionKind2, a: &DimensionKind2) -> Option<f64> {
    let d = match (b, a) {
        (
            DimensionKind2::Linear {
                first: b1,
                second: b2,
                line: bl,
                ..
            },
            DimensionKind2::Linear {
                first: a1,
                second: a2,
                line: al,
                ..
            },
        )
        | (
            DimensionKind2::Aligned {
                first: b1,
                second: b2,
                line: bl,
                ..
            },
            DimensionKind2::Aligned {
                first: a1,
                second: a2,
                line: al,
                ..
            },
        ) => line_dist(*b1, *b2, *a1, *a2).max(point_dist(*bl, *al)),
        (
            DimensionKind2::Angular {
                vertex: bv,
                first: b1,
                second: b2,
                arc: ba,
            },
            DimensionKind2::Angular {
                vertex: av,
                first: a1,
                second: a2,
                arc: aa,
            },
        )
        | (
            DimensionKind2::ArcLength {
                center: bv,
                first: b1,
                second: b2,
                arc: ba,
            },
            DimensionKind2::ArcLength {
                center: av,
                first: a1,
                second: a2,
                arc: aa,
            },
        ) => point_dist(*bv, *av)
            .max(line_dist(*b1, *b2, *a1, *a2))
            .max(point_dist(*ba, *aa)),
        (
            DimensionKind2::AngularLines {
                first: b1,
                second: b2,
                arc: ba,
            },
            DimensionKind2::AngularLines {
                first: a1,
                second: a2,
                arc: aa,
            },
        ) => line_dist(b1[0], b1[1], a1[0], a1[1])
            .max(line_dist(b2[0], b2[1], a2[0], a2[1]))
            .max(point_dist(*ba, *aa)),
        (
            DimensionKind2::Radius {
                center: bc,
                chord: bch,
                leader: bl,
            },
            DimensionKind2::Radius {
                center: ac,
                chord: ach,
                leader: al,
            },
        ) => point_dist(*bc, *ac)
            .max(point_dist(*bch, *ach))
            .max(len_diff(*bl, *al)),
        (
            DimensionKind2::Diameter {
                chord: bc,
                opposite: bo,
                leader: bl,
            },
            DimensionKind2::Diameter {
                chord: ac,
                opposite: ao,
                leader: al,
            },
        ) => line_dist(*bc, *bo, *ac, *ao).max(len_diff(*bl, *al)),
        (
            DimensionKind2::Ordinate {
                origin: bo,
                feature: bf,
                leader_end: bl,
                ..
            },
            DimensionKind2::Ordinate {
                origin: ao,
                feature: af,
                leader_end: al,
                ..
            },
        ) => point_dist(*bo, *ao)
            .max(point_dist(*bf, *af))
            .max(point_dist(*bl, *al)),
        _ => return None,
    };
    d.is_finite().then_some(clean_zero(d))
}

fn compare_dimension(
    b: &Dimension2,
    a: &Dimension2,
    geo_tol: f64,
    ang_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<(bool, bool, bool, Option<f64>), Stop> {
    let (label_txt_changed, label_fmt_changed) = match (&b.label, &a.label) {
        (Label::Measurement, Label::Measurement) | (Label::Hidden, Label::Hidden) => (false, false),
        (
            Label::Override {
                content: bc,
                spans: bs,
            },
            Label::Override {
                content: ac,
                spans: as_,
            },
        ) => {
            if !bs.is_empty() || !as_.is_empty() {
                compare_spans(bs, as_, geo_tol, ang_tol, cx)?
            } else {
                (bc != ac, false)
            }
        }
        _ => (true, false),
    };
    let dist = dimension_dist(&b.kind, &a.kind);
    let kind_extra_changed = match (&b.kind, &a.kind) {
        (
            DimensionKind2::Linear {
                rotation: br,
                oblique: bo,
                ..
            },
            DimensionKind2::Linear {
                rotation: ar,
                oblique: ao,
                ..
            },
        ) => angle_diff_deg(*br, *ar) > ang_tol || angle_diff_deg(*bo, *ao) > ang_tol,
        (
            DimensionKind2::Aligned { oblique: bo, .. },
            DimensionKind2::Aligned { oblique: ao, .. },
        ) => angle_diff_deg(*bo, *ao) > ang_tol,
        (DimensionKind2::Ordinate { axis: ba, .. }, DimensionKind2::Ordinate { axis: aa, .. }) => {
            ba != aa
        }
        _ => dist.is_none(),
    };
    let text_pos_changed = match (b.text_position, a.text_position) {
        (None, None) => false,
        (Some(bp), Some(ap)) => point_dist(bp, ap) > geo_tol,
        _ => true,
    };
    let text_rot_changed = match (b.text_rotation, a.text_rotation) {
        (None, None) => false,
        (Some(br), Some(ar)) => angle_diff_deg(br, ar) > ang_tol,
        _ => true,
    };
    let geometry_changed = dist.is_none_or(|d| d > geo_tol)
        || kind_extra_changed
        || !opt_within(b.measurement, a.measurement, geo_tol)
        || text_pos_changed
        || b.text_moved != a.text_moved
        || text_rot_changed
        || b.text_attachment != a.text_attachment;
    let style_changed = b.style != a.style || label_fmt_changed;
    Ok((geometry_changed, label_txt_changed, style_changed, dist))
}

fn clip_eq(a: &Option<Clip>, b: &Option<Clip>, geo_tol: f64) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(ca), Some(cb)) => {
            ca.inverted == cb.inverted
                && ca.vertices.len() == cb.vertices.len()
                && ca
                    .vertices
                    .iter()
                    .zip(&cb.vertices)
                    .all(|(p, q)| point_dist(*p, *q) <= geo_tol)
        }
        _ => false,
    }
}

fn grid_eq(a: &Option<Grid2>, b: &Option<Grid2>, geo_tol: f64) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(ga), Some(gb)) => {
            ga.columns == gb.columns
                && ga.rows == gb.rows
                && len_eq(ga.column_spacing, gb.column_spacing, geo_tol)
                && len_eq(ga.row_spacing, gb.row_spacing, geo_tol)
        }
        _ => false,
    }
}

fn compare_attributes(
    b: &[Attribute2],
    a: &[Attribute2],
    geo_tol: f64,
    ang_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<(bool, bool, bool), Stop> {
    if b.len() != a.len() {
        return Ok((true, true, false));
    }
    let mut geo = false;
    let mut txt = false;
    let mut sty = false;
    for (ba, aa) in b.iter().zip(a.iter()) {
        cx.check(Kind::Work, 1)?;
        if ba.tag != aa.tag {
            txt = true;
        }
        let (tg, tt, ts, _) = compare_text(&ba.text, &aa.text, geo_tol, ang_tol);
        geo |= tg;
        txt |= tt;
        sty |= ts || ba.hidden != aa.hidden || style_changed(&ba.style, &aa.style, geo_tol);
        match (&ba.formatted, &aa.formatted) {
            (None, None) => {}
            (Some(bf), Some(af)) => {
                let (fg, ft, fs, _) = compare_formatted(bf, af, geo_tol, ang_tol, cx)?;
                geo |= fg;
                txt |= ft;
                sty |= fs;
            }
            _ => {
                txt = true;
            }
        }
    }
    Ok((geo, txt, sty))
}

fn compare_symbol(
    b: &Symbol2,
    a: &Symbol2,
    geo_tol: f64,
    ang_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<(bool, bool, bool, Option<f64>), Stop> {
    let d = point_dist(b.position, a.position);
    let (ag, at, as_) = compare_attributes(&b.attributes, &a.attributes, geo_tol, ang_tol, cx)?;
    let geo_changed = b.key != a.key
        || !d.is_finite()
        || d > geo_tol
        || !within(b.scale[0], a.scale[0], geo_tol)
        || !within(b.scale[1], a.scale[1], geo_tol)
        || angle_diff_deg(b.rotation, a.rotation) > ang_tol
        || !grid_eq(&b.grid, &a.grid, geo_tol)
        || !clip_eq(&b.clip, &a.clip, geo_tol)
        || ag;
    Ok((geo_changed, at, as_, d.is_finite().then_some(clean_zero(d))))
}

fn compare_branch(b: &Branch2, a: &Branch2, geo_tol: f64, cx: &mut Cx<'_>) -> Result<bool, Stop> {
    if b.lines.len() != a.lines.len() {
        return Ok(true);
    }
    for (bl, al) in b.lines.iter().zip(&a.lines) {
        let (changed, _) = compare_point_list(bl, al, geo_tol, false, cx)?;
        if changed {
            return Ok(true);
        }
    }
    let end_changed = match (b.end, a.end) {
        (None, None) => false,
        (Some(bp), Some(ap)) => point_dist(bp, ap) > geo_tol,
        _ => true,
    };
    let dogleg_dir_changed = match (b.dogleg_dir, a.dogleg_dir) {
        (None, None) => false,
        (Some(bd), Some(ad)) => point_dist(bd, ad) > geo_tol,
        _ => true,
    };
    Ok(end_changed || dogleg_dir_changed || !len_eq(b.dogleg_len, a.dogleg_len, geo_tol))
}

fn compare_callout(
    b: &Callout2,
    a: &Callout2,
    geo_tol: f64,
    ang_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<(bool, bool, bool, Option<f64>), Stop> {
    let mut geo = b.branches.len() != a.branches.len()
        || b.path != a.path
        || b.arrowhead != a.arrowhead
        || !len_eq(b.arrow_size, a.arrow_size, geo_tol)
        || b.landing != a.landing
        || !within(b.scale, a.scale, geo_tol);
    if b.branches.len() == a.branches.len() {
        for (bb, ab) in b.branches.iter().zip(&a.branches) {
            geo |= compare_branch(bb, ab, geo_tol, cx)?;
        }
    }
    let mut sty = style_changed(&b.line_style, &a.line_style, geo_tol)
        || !inherit_color_eq(b.content_color, a.content_color);
    let mut txt = false;
    let mut dist = None;
    match (&b.content, &a.content) {
        (CalloutContent2::None, CalloutContent2::None) => {}
        (CalloutContent2::Text(bt), CalloutContent2::Text(at)) => {
            let (cg, ct, cs, cd) = compare_formatted(bt, at, geo_tol, ang_tol, cx)?;
            geo |= cg;
            txt |= ct;
            sty |= cs;
            dist = cd;
        }
        (
            CalloutContent2::Symbol {
                symbol: bs,
                values: bv,
            },
            CalloutContent2::Symbol {
                symbol: as_,
                values: av,
            },
        ) => {
            let (cg, ct, cs, cd) = compare_symbol(bs, as_, geo_tol, ang_tol, cx)?;
            geo |= cg;
            txt |= ct || bv != av;
            sty |= cs;
            dist = cd;
        }
        _ => {
            geo = true;
            txt = true;
        }
    }
    Ok((geo, txt, sty, dist))
}

fn border_eq(a: &Border, b: &Border, geo_tol: f64) -> bool {
    let color_ok = match (a.color, b.color) {
        (None, None) => true,
        (Some(ca), Some(cb)) => inherit_color_eq(ca, cb),
        _ => false,
    };
    color_ok && opt_inherit_weight_eq(a.weight, b.weight, geo_tol) && a.visible == b.visible
}

fn borders_eq(a: &Borders, b: &Borders, geo_tol: f64) -> bool {
    border_eq(&a.top, &b.top, geo_tol)
        && border_eq(&a.right, &b.right, geo_tol)
        && border_eq(&a.bottom, &b.bottom, geo_tol)
        && border_eq(&a.left, &b.left, geo_tol)
        && border_eq(&a.horizontal, &b.horizontal, geo_tol)
        && border_eq(&a.vertical, &b.vertical, geo_tol)
}

fn cell_format_eq(a: &CellFormat, b: &CellFormat, geo_tol: f64) -> bool {
    let tc_ok = match (a.text_color, b.text_color) {
        (None, None) => true,
        (Some(ca), Some(cb)) => inherit_color_eq(ca, cb),
        _ => false,
    };
    let fc_ok = match (a.fill_color, b.fill_color) {
        (None, None) => true,
        (Some(ca), Some(cb)) => inherit_color_eq(ca, cb),
        _ => false,
    };
    let th_ok = match (a.text_height, b.text_height) {
        (None, None) => true,
        (Some(crate::Length::Model(x)), Some(crate::Length::Model(y))) => {
            within(x.value, y.value, geo_tol)
        }
        (Some(crate::Length::Paper(x)), Some(crate::Length::Paper(y))) => within(x.0, y.0, geo_tol),
        _ => false,
    };
    a.text_style == b.text_style
        && th_ok
        && a.alignment == b.alignment
        && tc_ok
        && a.fill == b.fill
        && fc_ok
        && borders_eq(&a.borders, &b.borders, geo_tol)
}

fn cell_value_eq(a: &Option<CellValue>, b: &Option<CellValue>, geo_tol: f64) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(va), Some(vb)) => {
            let data_ok = match (&va.data, &vb.data) {
                (CellData::Text(x), CellData::Text(y)) => x == y,
                (CellData::Integer(x), CellData::Integer(y)) => x == y,
                (CellData::Real(x), CellData::Real(y)) => within(*x, *y, geo_tol),
                (CellData::Date(x), CellData::Date(y)) => x == y,
                (CellData::Point(x), CellData::Point(y)) => {
                    within(x[0], y[0], geo_tol)
                        && within(x[1], y[1], geo_tol)
                        && within(x[2], y[2], geo_tol)
                }
                _ => false,
            };
            data_ok && va.unit == vb.unit && va.format == vb.format
        }
        _ => false,
    }
}

fn table_formats_eq(
    a: &Option<Box<TableFormats>>,
    b: &Option<Box<TableFormats>>,
    geo_tol: f64,
) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(fa), Some(fb)) => {
            fa.title == fb.title
                && fa.header == fb.header
                && cell_format_eq(&fa.title_format, &fb.title_format, geo_tol)
                && cell_format_eq(&fa.header_format, &fb.header_format, geo_tol)
                && cell_format_eq(&fa.data_format, &fb.data_format, geo_tol)
        }
        _ => false,
    }
}

fn compare_table(
    b: &Table2,
    a: &Table2,
    geo_tol: f64,
    ang_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<(bool, bool, bool, Option<f64>), Stop> {
    let d = point_dist(b.position, a.position);
    let mut geo = !d.is_finite()
        || d > geo_tol
        || angle_diff_deg(b.direction_deg, a.direction_deg) > ang_tol
        || b.row_heights.len() != a.row_heights.len()
        || b.column_widths.len() != a.column_widths.len()
        || b.row_heights
            .iter()
            .zip(&a.row_heights)
            .any(|(x, y)| !len_eq(*x, *y, geo_tol))
        || b.column_widths
            .iter()
            .zip(&a.column_widths)
            .any(|(x, y)| !len_eq(*x, *y, geo_tol))
        || b.cells.len() != a.cells.len();
    let mut txt = false;
    let mut sty = !table_formats_eq(&b.formats, &a.formats, geo_tol);
    if b.cells.len() == a.cells.len() {
        for (bc, ac) in b.cells.iter().zip(&a.cells) {
            cx.check(Kind::Work, 1)?;
            geo |= bc.span != ac.span
                || bc.covered != ac.covered
                || angle_diff_deg(bc.rotation, ac.rotation) > ang_tol;
            sty |= !cell_format_eq(&bc.format, &ac.format, geo_tol);
            txt |= !cell_value_eq(&bc.value, &ac.value, geo_tol);
            match (&bc.content, &ac.content) {
                (CellContent::Empty, CellContent::Empty) => {}
                (CellContent::Symbol(x), CellContent::Symbol(y)) => {
                    if x != y {
                        txt = true;
                    }
                }
                (
                    CellContent::Text {
                        content: bx,
                        spans: bs,
                    },
                    CellContent::Text {
                        content: ax,
                        spans: as_,
                    },
                ) => {
                    if !bs.is_empty() || !as_.is_empty() {
                        let (ct, cf) = compare_spans(bs, as_, geo_tol, ang_tol, cx)?;
                        txt |= ct;
                        sty |= cf;
                    } else if bx != ax {
                        txt = true;
                    }
                }
                _ => txt = true,
            }
        }
    } else {
        txt = true;
    }
    Ok((geo, txt, sty, d.is_finite().then_some(clean_zero(d))))
}

fn compare_underlay(
    b: &Underlay2,
    a: &Underlay2,
    geo_tol: f64,
    ang_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<(bool, bool, Option<f64>), Stop> {
    cx.check(Kind::Work, 1)?;
    let (frame_changed, dist) = match (&b.frame, &a.frame) {
        (
            UnderlayFrame2::Pixels {
                size: bs,
                origin: bo,
                right: br,
                top: bt,
            },
            UnderlayFrame2::Pixels {
                size: as_,
                origin: ao,
                right: ar,
                top: at,
            },
        ) => {
            let d = point_dist(*bo, *ao)
                .max(point_dist(*br, *ar))
                .max(point_dist(*bt, *at));
            let changed = !d.is_finite()
                || d > geo_tol
                || !within(bs[0], as_[0], geo_tol)
                || !within(bs[1], as_[1], geo_tol);
            (changed, d.is_finite().then_some(clean_zero(d)))
        }
        (
            UnderlayFrame2::Corners {
                origin: bo,
                right: br,
                top: bt,
            },
            UnderlayFrame2::Corners {
                origin: ao,
                right: ar,
                top: at,
            },
        ) => {
            let d = point_dist(*bo, *ao)
                .max(point_dist(*br, *ar))
                .max(point_dist(*bt, *at));
            (
                !d.is_finite() || d > geo_tol,
                d.is_finite().then_some(clean_zero(d)),
            )
        }
        (
            UnderlayFrame2::Scaled {
                origin: bo,
                scale: bs,
                rotation: br,
            },
            UnderlayFrame2::Scaled {
                origin: ao,
                scale: as_,
                rotation: ar,
            },
        ) => {
            let d = point_dist(*bo, *ao);
            let changed = !d.is_finite()
                || d > geo_tol
                || !len_eq(bs[0], as_[0], geo_tol)
                || !len_eq(bs[1], as_[1], geo_tol)
                || angle_diff_deg(*br, *ar) > ang_tol;
            (changed, d.is_finite().then_some(clean_zero(d)))
        }
        _ => (true, None),
    };
    let geo_changed = b.kind != a.kind
        || b.path != a.path
        || b.page != a.page
        || frame_changed
        || !clip_eq(&b.clip, &a.clip, geo_tol);
    let style_changed = b.visible != a.visible;
    Ok((geo_changed, style_changed, dist))
}

fn fill_eq(a: &Fill, b: &Fill, geo_tol: f64, ang_tol: f64) -> bool {
    match (a, b) {
        (Fill::Solid, Fill::Solid) => true,
        (Fill::Pattern(pa), Fill::Pattern(pb)) => pattern_eq(pa, pb, geo_tol, ang_tol),
        (Fill::Gradient(ga), Fill::Gradient(gb)) => gradient_eq(ga, gb, geo_tol, ang_tol),
        _ => false,
    }
}

fn pattern_eq(a: &Pattern, b: &Pattern, geo_tol: f64, ang_tol: f64) -> bool {
    a.name == b.name
        && a.origin == b.origin
        && angle_diff_deg(a.angle, b.angle) <= ang_tol
        && within(a.scale, b.scale, geo_tol)
        && a.double == b.double
        && a.lines.len() == b.lines.len()
        && a.lines
            .iter()
            .zip(&b.lines)
            .all(|(x, y)| pattern_line_eq(x, y, geo_tol, ang_tol))
}

fn pattern_line_eq(a: &PatternLine, b: &PatternLine, geo_tol: f64, ang_tol: f64) -> bool {
    angle_diff_deg(a.angle, b.angle) <= ang_tol
        && point_dist(a.base, b.base) <= geo_tol
        && point_dist(a.offset, b.offset) <= geo_tol
        && a.dashes.len() == b.dashes.len()
        && a.dashes
            .iter()
            .zip(&b.dashes)
            .all(|(x, y)| within(*x, *y, geo_tol))
}

fn gradient_eq(a: &Gradient, b: &Gradient, geo_tol: f64, ang_tol: f64) -> bool {
    a.name == b.name
        && angle_diff_deg(a.angle, b.angle) <= ang_tol
        && within(a.shift, b.shift, geo_tol)
        && a.colors == b.colors
        && opt_within(a.tint, b.tint, geo_tol)
}

fn compare_hatch(
    b: &Hatch2,
    a: &Hatch2,
    geo_tol: f64,
    ang_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<(bool, bool), Stop> {
    let mut geo = b.loops.len() != a.loops.len() || b.associative != a.associative;
    let (seeds_changed, _) = compare_point_list(&b.seeds, &a.seeds, geo_tol, false, cx)?;
    geo |= seeds_changed;
    if b.loops.len() == a.loops.len() {
        for (bl, al) in b.loops.iter().zip(&a.loops) {
            cx.check(Kind::Work, 1)?;
            geo |= bl.external != al.external
                || bl.outermost != al.outermost
                || bl.derived != al.derived
                || bl.text_box != al.text_box;
            match (&bl.boundary, &al.boundary) {
                (
                    HatchBoundary2::Polyline {
                        vertices: bv,
                        closed: bc,
                    },
                    HatchBoundary2::Polyline {
                        vertices: av,
                        closed: ac,
                    },
                ) => {
                    let (v_changed, _) = compare_vertices(bv, *bc, av, *ac, geo_tol, cx)?;
                    geo |= v_changed || *bc != *ac;
                }
                (HatchBoundary2::Edges(be), HatchBoundary2::Edges(ae)) => {
                    if be.len() != ae.len() {
                        geo = true;
                    } else {
                        for (x, y) in be.iter().zip(ae.iter()) {
                            let (ec, _) = compare_edge(x, y, geo_tol, ang_tol, cx)?;
                            geo |= ec;
                        }
                    }
                }
                _ => geo = true,
            }
        }
    }
    let sty = b.islands != a.islands || !fill_eq(&b.fill, &a.fill, geo_tol, ang_tol);
    Ok((geo, sty))
}

fn point_look_eq(a: &PointLook, b: &PointLook, geo_tol: f64) -> bool {
    match (a, b) {
        (PointLook::Document, PointLook::Document) => true,
        (PointLook::Marker { key: ka, scale: sa }, PointLook::Marker { key: kb, scale: sb }) => {
            ka == kb && within(*sa, *sb, geo_tol)
        }
        _ => false,
    }
}

/// `Text` の内容または `Formatted`・`Symbol` の主要な文字列が一致するか（推測照合の優先順位補助）
pub(crate) fn same_primary_name(b: &ElemView, a: &ElemView) -> bool {
    match (&b.geom, &a.geom) {
        (Geom2::Symbol(bs), Geom2::Symbol(as_)) => bs.key.name == as_.key.name,
        _ => true,
    }
}
