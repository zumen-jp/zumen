//! `entities` の `view` 指定。用紙上のビュー ID を解き、可視レイヤと切り抜き範囲で要素を絞る。
//!
//! 可視レイヤの判定は `zumen-drawing` の `walk` と揃え、ビューの変換の検証とモデル座標への逆変換は
//! `drawing` の `view_details` と揃える。幾何の判定は `libm` と決定的な演算のみで行う。

use std::collections::BTreeSet;

use zumen_base::{Cx, Kind, Stop};
use zumen_drawing::{Drawing2D, LayerId, ModelSpace, id};

use super::details::{Error, reserve};
use super::metadata;
use crate::bounds;
use crate::messages::Extent;
use crate::session::{Failed, fail, invalid_value, stopped};

/// `view` 指定を解いた対象空間・不可視レイヤ・切り抜き範囲
pub(super) struct ViewFilter<'a> {
    pub(super) space: &'a ModelSpace,
    pub(super) place: String,
    invisible_layers: Vec<LayerId>,
    clip: Option<ViewClip>,
}

struct ViewClip {
    polygon: Vec<[f64; 2]>,
    extent: Extent,
}

/// 用紙上のビュー ID（`<sheet_id>/view/<index>`）を構文検査して分解する。
/// `<index>` は先頭 0 を持たない非負 10 進整数（`"0"` または `[1-9][0-9]*`）に限る。
pub(super) fn parse_view_id(raw: &str) -> Option<(&str, usize)> {
    let (sheet_id, index_str) = raw.rsplit_once("/view/")?;
    if sheet_id.is_empty() || index_str.is_empty() {
        return None;
    }
    if index_str.len() > 1 && index_str.starts_with('0') {
        return None;
    }
    if !index_str.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let index = index_str.parse::<usize>().ok()?;
    Some((sheet_id, index))
}

/// 要求の `view` を図面モデルから解き、可視レイヤ集合とモデル空間の切り抜き範囲を作る。
pub(super) fn resolve<'a>(
    raw: &str,
    drawing: &'a Drawing2D,
    cx: &mut Cx<'_>,
) -> Result<ViewFilter<'a>, Failed> {
    let Some((sheet_id, view_index)) = parse_view_id(raw) else {
        return Err(fail(cx, invalid_value("/view")));
    };
    let mut sheets = id::SheetNamer::default();
    let mut matched = None;
    for sheet in &drawing.sheets {
        cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
        let public = sheets.next(sheet);
        if public == sheet_id {
            matched = Some(sheet);
            break;
        }
    }
    let Some(sheet) = matched else {
        return Err(fail(cx, invalid_value("/view")));
    };
    let Some(view) = sheet.views.get(view_index) else {
        return Err(fail(cx, invalid_value("/view")));
    };
    cx.check(Kind::Work, (drawing.spaces.len() as u64).saturating_add(64))
        .map_err(|stop| metadata::failed(Error::Stopped(stop), raw, &view.source, cx))?;
    let Some(space) = drawing.spaces.iter().find(|space| space.id == view.space) else {
        return Err(metadata::failed(
            Error::Invalid("view-space"),
            raw,
            &view.source,
            cx,
        ));
    };
    let [a, b, c, d, e, f] = view.transform.m;
    if view.sheet != sheet.id || !view.transform.m.iter().all(|value| value.is_finite()) {
        return Err(metadata::failed(
            Error::Invalid("view-transform"),
            raw,
            &view.source,
            cx,
        ));
    }
    let sx = libm::hypot(a, d);
    let sy = libm::hypot(b, e);
    if ![sx, sy]
        .iter()
        .all(|value| value.is_finite() && *value > 0.0)
    {
        return Err(metadata::failed(
            Error::Invalid("view-scale"),
            raw,
            &view.source,
            cx,
        ));
    }
    // 列ごとに正規化し、行列式の積がオーバーフローするのを避ける（metadata::view_detail と同じ式）
    let (an, bn, dn, en) = (a / sx, b / sy, d / sx, e / sy);
    let determinant = an * en - bn * dn;
    if determinant == 0.0 {
        return Err(metadata::failed(
            Error::Invalid("view-singular"),
            raw,
            &view.source,
            cx,
        ));
    }

    let clip = if view.clip.is_empty() {
        None
    } else {
        let mut polygon = Vec::new();
        reserve(&mut polygon, view.clip.len(), 16, cx)
            .map_err(|error| metadata::failed(error, raw, &view.source, cx))?;
        let mut bounds: Option<Extent> = None;
        for point in &view.clip {
            cx.check(Kind::Work, 16)
                .map_err(|stop| metadata::failed(Error::Stopped(stop), raw, &view.source, cx))?;
            if point.sheet != sheet.id || !point.x.is_finite() || !point.y.is_finite() {
                return Err(metadata::failed(
                    Error::Invalid("view-clip"),
                    raw,
                    &view.source,
                    cx,
                ));
            }
            let (dx, dy) = (point.x - c, point.y - f);
            let x = (en * dx - bn * dy) / determinant / sx;
            let y = (an * dy - dn * dx) / determinant / sy;
            if !x.is_finite() || !y.is_finite() {
                return Err(metadata::failed(
                    Error::Invalid("view-range"),
                    raw,
                    &view.source,
                    cx,
                ));
            }
            polygon.push([x, y]);
            bounds = Some(match bounds {
                None => Extent {
                    min_x: x,
                    min_y: y,
                    max_x: x,
                    max_y: y,
                },
                Some(bounds) => Extent {
                    min_x: bounds.min_x.min(x),
                    min_y: bounds.min_y.min(y),
                    max_x: bounds.max_x.max(x),
                    max_y: bounds.max_y.max(y),
                },
            });
        }
        bounds.map(|extent| ViewClip { polygon, extent })
    };

    // walk と同じく、先頭のレイヤ定義の visible・frozen と view.hidden_layers から不可視レイヤを求める
    let layer_count = drawing
        .layers
        .len()
        .saturating_add(view.hidden_layers.len());
    let depth = u64::from(layer_count.max(1).ilog2()) + 1;
    cx.check(Kind::Work, (layer_count as u64).saturating_mul(depth))
        .map_err(|stop| metadata::failed(Error::Stopped(stop), raw, &view.source, cx))?;
    let mut invisible_layers = Vec::new();
    reserve(&mut invisible_layers, layer_count, 16, cx)
        .map_err(|error| metadata::failed(error, raw, &view.source, cx))?;
    for &id in &view.hidden_layers {
        cx.check(Kind::Work, 1)
            .map_err(|stop| metadata::failed(Error::Stopped(stop), raw, &view.source, cx))?;
        invisible_layers.push(id);
    }
    let mut seen = BTreeSet::new();
    for layer in &drawing.layers {
        cx.check(Kind::Work, 1)
            .map_err(|stop| metadata::failed(Error::Stopped(stop), raw, &view.source, cx))?;
        if seen.insert(layer.id) && layer.state.is_some_and(|s| !s.visible || s.frozen) {
            invisible_layers.push(layer.id);
        }
    }
    invisible_layers.sort_unstable();
    invisible_layers.dedup();

    Ok(ViewFilter {
        space,
        place: id::space(space.id),
        invisible_layers,
        clip,
    })
}

impl ViewFilter<'_> {
    pub(super) fn has_clip(&self) -> bool {
        self.clip.is_some()
    }

    /// `zumen-drawing::walk` と同じ可視判定
    pub(super) fn layer_visible(&self, layer: LayerId, cx: &mut Cx<'_>) -> Result<bool, Stop> {
        cx.check(
            Kind::Work,
            u64::from(self.invisible_layers.len().max(1).ilog2()) + 1,
        )?;
        Ok(self.invisible_layers.binary_search(&layer).is_err())
    }

    /// モデル空間の要素の範囲がビューの切り抜き多角形と重なるか接するか
    pub(super) fn overlaps_clip(&self, extent: &Extent, cx: &mut Cx<'_>) -> Result<bool, Stop> {
        let Some(clip) = &self.clip else {
            return Ok(true);
        };
        cx.check(Kind::Work, 1)?;
        if !bounds::overlaps(extent, &clip.extent) {
            return Ok(false);
        }
        cx.check(Kind::Work, clip.polygon.len() as u64)?;
        Ok(polygon_overlaps_extent(&clip.polygon, extent))
    }
}

fn point_in_extent([x, y]: [f64; 2], extent: &Extent) -> bool {
    x >= extent.min_x && x <= extent.max_x && y >= extent.min_y && y <= extent.max_y
}

fn polygon_edges(polygon: &[[f64; 2]]) -> impl Iterator<Item = ([f64; 2], [f64; 2])> + '_ {
    let close = polygon
        .last()
        .zip(polygon.first())
        .map(|(&last, &first)| (last, first));
    polygon
        .windows(2)
        .filter_map(|pair| match pair {
            &[a, b] => Some((a, b)),
            _ => None,
        })
        .chain(close)
}

fn polygon_overlaps_extent(polygon: &[[f64; 2]], extent: &Extent) -> bool {
    match polygon {
        [] => true,
        &[p] => point_in_extent(p, extent),
        &[a, b] => segment_overlaps_extent(a, b, extent),
        _ => {
            for (a, b) in polygon_edges(polygon) {
                if segment_overlaps_extent(a, b, extent) {
                    return true;
                }
            }
            // どの辺も長方形と交差・接触しないので、長方形は多角形の完全に内側か完全に外側にある
            point_in_polygon([extent.min_x, extent.min_y], polygon)
        }
    }
}

fn segment_overlaps_extent(a: [f64; 2], b: [f64; 2], extent: &Extent) -> bool {
    if a[0].max(b[0]) < extent.min_x
        || a[0].min(b[0]) > extent.max_x
        || a[1].max(b[1]) < extent.min_y
        || a[1].min(b[1]) > extent.max_y
    {
        return false;
    }
    if point_in_extent(a, extent) || point_in_extent(b, extent) {
        return true;
    }
    let c0 = [extent.min_x, extent.min_y];
    let c1 = [extent.max_x, extent.min_y];
    let c2 = [extent.max_x, extent.max_y];
    let c3 = [extent.min_x, extent.max_y];
    for (p, q) in [(c0, c1), (c1, c2), (c2, c3), (c3, c0)] {
        match segments_intersect(a, b, p, q) {
            Some(true) => return true,
            Some(false) => {}
            None => return slab_overlaps_extent(a, b, extent),
        }
    }
    false
}

/// 2 本の線分の交差・接触を 2D 外積の符号で判定する。座標が大きく外積が非有限になったときは `None`
fn segments_intersect(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> Option<bool> {
    let orient = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    let on_segment = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| {
        r[0] >= p[0].min(q[0])
            && r[0] <= p[0].max(q[0])
            && r[1] >= p[1].min(q[1])
            && r[1] <= p[1].max(q[1])
    };
    let o1 = orient(a, b, c);
    let o2 = orient(a, b, d);
    let o3 = orient(c, d, a);
    let o4 = orient(c, d, b);
    if !(o1.is_finite() && o2.is_finite() && o3.is_finite() && o4.is_finite()) {
        return None;
    }
    let crosses = |u: f64, v: f64| (u > 0.0 && v < 0.0) || (u < 0.0 && v > 0.0);
    if crosses(o1, o2) && crosses(o3, o4) {
        return Some(true);
    }
    Some(
        (o1 == 0.0 && on_segment(a, b, c))
            || (o2 == 0.0 && on_segment(a, b, d))
            || (o3 == 0.0 && on_segment(c, d, a))
            || (o4 == 0.0 && on_segment(c, d, b)),
    )
}

/// 極端な座標で外積が溢れたときの Liang-Barsky スラブ判定
fn slab_overlaps_extent(a: [f64; 2], b: [f64; 2], extent: &Extent) -> bool {
    let mut tmin = 0.0_f64;
    let mut tmax = 1.0_f64;
    for (p0, p1, lo, hi) in [
        (a[0], b[0], extent.min_x, extent.max_x),
        (a[1], b[1], extent.min_y, extent.max_y),
    ] {
        let half_d = 0.5 * p1 - 0.5 * p0;
        if half_d == 0.0 {
            if p0 < lo || p0 > hi {
                return false;
            }
        } else {
            let t0 = (0.5 * lo - 0.5 * p0) / half_d;
            let t1 = (0.5 * hi - 0.5 * p0) / half_d;
            tmin = tmin.max(t0.min(t1));
            tmax = tmax.min(t0.max(t1));
            if tmin > tmax {
                return false;
            }
        }
    }
    tmin <= tmax
}

/// 辺上にない点に対する半開レイキャスト（+X 方向）
fn point_in_polygon([px, py]: [f64; 2], polygon: &[[f64; 2]]) -> bool {
    let mut inside = false;
    for ([x1, y1], [x2, y2]) in polygon_edges(polygon) {
        if (y1 > py) != (y2 > py) {
            let t = (0.5 * py - 0.5 * y1) / (0.5 * y2 - 0.5 * y1);
            let x_cross = (1.0 - t) * x1 + t * x2;
            if px < x_cross {
                inside = !inside;
            }
        }
    }
    inside
}
