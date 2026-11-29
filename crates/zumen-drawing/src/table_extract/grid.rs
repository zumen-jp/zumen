//! `zumen-geom2d::topology` の整数格子を使った直交罫線格子の検出・結合セル分解・異常系診断。

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use zumen_base::{Cx, Kind, Ref};
use zumen_geom2d::topology::{
    self as topo, Charge, Failure, Grid, MAX_COORDINATE, Point, Segment, SegmentIntersection,
};

use super::text::TextItem;
use super::{
    Bbox, ExtractError, ExtractIssue, IssueReason, PlanarPoint, TitleBlockAnchor, positive_zero,
};
use crate::Polyline;

/// 整数格子における許容差 1.0 倍の刻み数（`Grid::spacing() == tolerance / 4.0`）。
pub(crate) const TOL_STEPS: i64 = 4;

/// 1 つの連結成分で展開を許す基本格子セル数の上限（予算 `unlimited` でも OOM を防ぐ）。
const MAX_GRID_CELLS: usize = 65_536;

/// 要素から取り出した生の線分。
#[derive(Clone, Debug)]
pub(crate) struct RawSegment {
    pub start: [f64; 2],
    pub end: [f64; 2],
    pub element_id: String,
    pub source: Ref,
}

/// 検出した罫線格子の 1 セル（結合後）。
#[derive(Clone, Debug)]
pub(crate) struct DetectedCell {
    pub row: u32,
    pub column: u32,
    pub row_span: u32,
    pub col_span: u32,
    pub x0: i64,
    pub x1: i64,
    pub y0: i64,
    pub y1: i64,
    pub bbox: Bbox,
    pub border_element_ids: Vec<String>,
    pub border_sources: Vec<Ref>,
}

/// 検出した 1 つの罫線格子。
#[derive(Clone, Debug)]
pub(crate) struct DetectedGrid {
    pub rows: u32,
    pub columns: u32,
    pub grid_min_x: i64,
    pub grid_max_x: i64,
    pub grid_min_y: i64,
    pub grid_max_y: i64,
    pub bbox: Bbox,
    pub cells: Vec<DetectedCell>,
    pub frame_anchor: Option<TitleBlockAnchor>,
}

/// 格子検出の全体結果。
pub(crate) struct RuledDetection {
    pub grid: Option<Grid>,
    pub grids: Vec<DetectedGrid>,
    pub outer_frame: Option<Bbox>,
}

/// 単一の線分を集める。
#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_line(
    start: [f64; 2],
    end: [f64; 2],
    element_id: &str,
    source: &Ref,
    region: Option<Bbox>,
    out: &mut Vec<RawSegment>,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    let Some(bbox) = Bbox::from_segment(start, end) else {
        issues.push(ExtractIssue {
            element_id: element_id.to_owned(),
            reason: IssueReason::InvalidGeometry,
            source: source.clone(),
            bbox: None,
        });
        return Ok(());
    };
    if let Some(region) = region
        && !bbox.overlaps(&region)
    {
        return Ok(());
    }
    cx.check(Kind::Segments, 1)?;
    cx.check(Kind::Work, 2)?;
    cx.check(Kind::DecodedBytes, 64)?;
    out.push(RawSegment {
        start,
        end,
        element_id: element_id.to_owned(),
        source: source.clone(),
    });
    Ok(())
}

/// 折れ線の直線区間を線分として集める。膨らみ（円弧区間）は直交罫線に含めない。
#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_polyline<P: PlanarPoint>(
    polyline: &Polyline<P>,
    element_id: &str,
    source: &Ref,
    region: Option<Bbox>,
    out: &mut Vec<RawSegment>,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    let n = polyline.vertices.len();
    if n < 2 {
        return Ok(());
    }
    let edge_count = if polyline.closed && n >= 3 { n } else { n - 1 };
    for i in 0..edge_count {
        cx.check(Kind::Work, 1)?;
        let (Some(a), Some(b)) = (polyline.vertices.get(i), polyline.vertices.get((i + 1) % n))
        else {
            continue;
        };
        if !a.bulge.is_finite() {
            issues.push(ExtractIssue {
                element_id: element_id.to_owned(),
                reason: IssueReason::InvalidGeometry,
                source: source.clone(),
                bbox: None,
            });
            continue;
        }
        if a.bulge != 0.0 {
            continue;
        }
        let pa = a.point.xy();
        let pb = b.point.xy();
        if pa == pb {
            continue;
        }
        collect_line(pa, pb, element_id, source, region, out, issues, cx)?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct SegOwner {
    raw_idx: usize,
    /// 軸に沿った元の線分の範囲（斜めの線分は 0）。つないだ区間の壁に、その壁と重なる線分だけを持たせる
    start: i64,
    end: i64,
}

impl SegOwner {
    /// 壁の区間 `lo..hi` に、元の線分が許容差を超えて重なるか
    fn covers(&self, lo: i64, hi: i64) -> bool {
        self.start < hi.saturating_sub(TOL_STEPS) && self.end > lo.saturating_add(TOL_STEPS)
    }
}

/// つないだ区間の持ち主のうち、壁の区間 `lo..hi` に重なるもの。許容差より短い壁で 1 つも重ならなければ、
/// 端が触れるものまで含める
fn wall_owners(owners: &[SegOwner], lo: i64, hi: i64) -> impl Iterator<Item = SegOwner> + '_ {
    let strict = owners.iter().any(|o| o.covers(lo, hi));
    owners.iter().copied().filter(move |o| {
        if strict {
            o.covers(lo, hi)
        } else {
            o.start <= hi && o.end >= lo
        }
    })
}

#[derive(Clone)]
struct RawAxisSeg {
    coord: i64,
    start: i64,
    end: i64,
    owner: SegOwner,
}

#[derive(Clone)]
struct MergedSpan {
    coord: i64,
    start: i64,
    end: i64,
    owners: Vec<SegOwner>,
    start_connected: bool,
    end_connected: bool,
}

struct DiagonalSeg {
    segment: Segment,
    owner: SegOwner,
    bbox: Bbox,
}

struct DisjointSet {
    parent: Vec<usize>,
}

impl DisjointSet {
    fn new(len: usize) -> Result<Self, ExtractError> {
        let mut parent = Vec::new();
        parent
            .try_reserve(len)
            .map_err(|_| ExtractError::Allocation)?;
        for i in 0..len {
            parent.push(i);
        }
        Ok(Self { parent })
    }

    fn find(&mut self, mut x: usize) -> usize {
        while let Some(&p) = self.parent.get(x) {
            if p == x {
                break;
            }
            if let Some(&gp) = self.parent.get(p)
                && let Some(slot) = self.parent.get_mut(x)
            {
                *slot = gp;
            }
            x = p;
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra != rb {
            let (lo, hi) = if ra < rb { (ra, rb) } else { (rb, ra) };
            if let Some(slot) = self.parent.get_mut(hi) {
                *slot = lo;
            }
        }
    }
}

/// 生の線分群から整数格子を作り、直交罫線表・外枠・異常系を検出する。
pub(crate) fn detect_ruled_grids(
    raw_segments: &[RawSegment],
    texts: &[TextItem],
    other_geometry_boxes: &[Bbox],
    sheet_frame: Option<Bbox>,
    tolerance: f64,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<RuledDetection, ExtractError> {
    if raw_segments.is_empty() {
        return Ok(RuledDetection {
            grid: None,
            grids: Vec::new(),
            outer_frame: sheet_frame,
        });
    }

    let grid = build_shared_grid(raw_segments, tolerance, cx)?;

    let mut raw_h: Vec<RawAxisSeg> = Vec::new();
    let mut raw_v: Vec<RawAxisSeg> = Vec::new();
    let mut diagonals: Vec<DiagonalSeg> = Vec::new();

    for (raw_idx, seg) in raw_segments.iter().enumerate() {
        cx.check(Kind::Work, 2)?;
        let (Ok(s0), Ok(s1)) = (grid.snap(seg.start), grid.snap(seg.end)) else {
            issues.push(ExtractIssue {
                element_id: seg.element_id.clone(),
                reason: IssueReason::InvalidGeometry,
                source: seg.source.clone(),
                bbox: Bbox::from_segment(seg.start, seg.end),
            });
            continue;
        };
        let [x0, y0] = s0.point.coordinates();
        let [x1, y1] = s1.point.coordinates();
        let dx = x1.abs_diff(x0);
        let dy = y1.abs_diff(y0);
        let tol_u = TOL_STEPS as u64;

        if dx <= tol_u && dy <= tol_u {
            // 許容差以内の退化線分
            continue;
        }
        if dy <= tol_u {
            let y_lo = y0.min(y1);
            let y_hi = y0.max(y1);
            let y_mid = y_lo + (y_hi - y_lo) / 2;
            let (start, end) = (x0.min(x1), x0.max(x1));
            raw_h.push(RawAxisSeg {
                coord: y_mid,
                start,
                end,
                owner: SegOwner {
                    raw_idx,
                    start,
                    end,
                },
            });
        } else if dx <= tol_u {
            let x_lo = x0.min(x1);
            let x_hi = x0.max(x1);
            let x_mid = x_lo + (x_hi - x_lo) / 2;
            let (start, end) = (y0.min(y1), y0.max(y1));
            raw_v.push(RawAxisSeg {
                coord: x_mid,
                start,
                end,
                owner: SegOwner {
                    raw_idx,
                    start,
                    end,
                },
            });
        } else if let Some(bbox) = Bbox::from_segment(seg.start, seg.end) {
            diagonals.push(DiagonalSeg {
                segment: Segment {
                    start: s0.point,
                    end: s1.point,
                },
                owner: SegOwner {
                    raw_idx,
                    start: 0,
                    end: 0,
                },
                bbox,
            });
        }
    }

    // 許容差以内の平行線を決定的にクラスタリングし、同一直線上の区間を統合する
    let (mut h_spans, h_collinear_gaps) =
        cluster_and_merge(raw_h, raw_segments, grid, true, issues, cx)?;
    let (mut v_spans, v_collinear_gaps) =
        cluster_and_merge(raw_v, raw_segments, grid, false, issues, cx)?;

    // 水平・垂直スパンの交差を zumen-geom2d::topology で厳密判定し、連結成分を作る
    // v_spans を X 昇順で整列し、二分探索で候補だけ調べる
    if v_spans.len() > 1 {
        let log = u64::from(v_spans.len().ilog2()) + 1;
        cx.check(Kind::Work, (v_spans.len() as u64).saturating_mul(log))?;
        v_spans.sort_by(|a, b| {
            a.coord
                .cmp(&b.coord)
                .then_with(|| a.start.cmp(&b.start))
                .then_with(|| a.end.cmp(&b.end))
        });
    }

    let h_len = h_spans.len();
    let v_len = v_spans.len();
    let mut dsu = DisjointSet::new(h_len.saturating_add(v_len))?;

    for (hi, h) in h_spans.iter_mut().enumerate() {
        cx.check(Kind::Work, 2)?;
        let lo_x = h.start.saturating_sub(TOL_STEPS);
        let hi_x = h.end.saturating_add(TOL_STEPS);
        let start_v = v_spans.partition_point(|v| v.coord < lo_x);
        for (offset, v) in v_spans.iter_mut().skip(start_v).enumerate() {
            if v.coord > hi_x {
                break;
            }
            cx.check(Kind::Work, 1)?;
            let lo_y = v.start.saturating_sub(TOL_STEPS);
            let hi_y = v.end.saturating_add(TOL_STEPS);
            if h.coord < lo_y || h.coord > hi_y {
                continue;
            }
            // 許容差内の端点接点を厳密交点として zumen-geom2d::topology::segment_intersection で確認する
            let hx0 = h.start.min(v.coord);
            let hx1 = h.end.max(v.coord);
            let vy0 = v.start.min(h.coord);
            let vy1 = v.end.max(h.coord);
            let (Ok(hp0), Ok(hp1), Ok(vp0), Ok(vp1)) = (
                Point::new(hx0, h.coord),
                Point::new(hx1, h.coord),
                Point::new(v.coord, vy0),
                Point::new(v.coord, vy1),
            ) else {
                continue;
            };
            let hit = topo::segment_intersection(
                Segment {
                    start: hp0,
                    end: hp1,
                },
                Segment {
                    start: vp0,
                    end: vp1,
                },
                |charge| charge_cx(cx, charge),
            );
            match hit {
                Ok(SegmentIntersection::Point(_) | SegmentIntersection::Overlap(_)) => {
                    let vi = start_v + offset;
                    dsu.union(hi, h_len + vi);
                    if h.start.abs_diff(v.coord) <= TOL_STEPS as u64 {
                        h.start_connected = true;
                    }
                    if h.end.abs_diff(v.coord) <= TOL_STEPS as u64 {
                        h.end_connected = true;
                    }
                    if v.start.abs_diff(h.coord) <= TOL_STEPS as u64 {
                        v.start_connected = true;
                    }
                    if v.end.abs_diff(h.coord) <= TOL_STEPS as u64 {
                        v.end_connected = true;
                    }
                }
                Ok(SegmentIntersection::None) => {}
                Err(Failure::Stopped(stop)) => return Err(ExtractError::Stopped(stop)),
                Err(Failure::Geometry(_)) => return Err(ExtractError::NumericRange),
            }
        }
    }

    // 連結成分ごとに集計する
    let mut comp_h: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut comp_v: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for hi in 0..h_len {
        cx.check(Kind::Work, 1)?;
        let root = dsu.find(hi);
        comp_h.entry(root).or_default().push(hi);
    }
    for vi in 0..v_len {
        cx.check(Kind::Work, 1)?;
        let root = dsu.find(h_len + vi);
        comp_v.entry(root).or_default().push(vi);
    }
    let roots: BTreeSet<usize> = comp_h.keys().chain(comp_v.keys()).copied().collect();

    let mut grids: Vec<DetectedGrid> = Vec::new();
    let mut peeled_frames: Vec<Bbox> = Vec::new();
    let mut standalone_frames: Vec<Bbox> = Vec::new();
    let mut candidate_span_ids: Vec<(bool, usize)> = Vec::new();

    for root in roots {
        cx.check(Kind::Work, 4)?;
        let hs = comp_h.get(&root).map(Vec::as_slice).unwrap_or_default();
        let vs = comp_v.get(&root).map(Vec::as_slice).unwrap_or_default();
        if (hs.len() >= 2 && !vs.is_empty()) || (!hs.is_empty() && vs.len() >= 2) {
            for &hi in hs {
                candidate_span_ids.push((true, hi));
            }
            for &vi in vs {
                candidate_span_ids.push((false, vi));
            }
        }
        if hs.len() < 2 || vs.len() < 2 {
            continue;
        }
        analyze_component(
            hs,
            vs,
            &h_spans,
            &v_spans,
            raw_segments,
            other_geometry_boxes,
            sheet_frame,
            grid,
            &mut grids,
            &mut peeled_frames,
            &mut standalone_frames,
            issues,
            cx,
        )?;
    }

    // 同一直線上の隙間と、連結成分間の近接未接続端点（枠切れ・角の隙間）を診断する
    report_cross_component_gaps(
        &h_spans,
        &v_spans,
        &h_collinear_gaps,
        &v_collinear_gaps,
        raw_segments,
        grid,
        issues,
        cx,
    )?;

    // 表や直交格子候補に接する・交差する斜め線を診断する
    report_diagonal_anomalies(
        &diagonals,
        &grids,
        &candidate_span_ids,
        &h_spans,
        &v_spans,
        raw_segments,
        cx,
        issues,
    )?;

    // 外枠（図枠）の決定
    let outer_frame = select_outer_frame(
        &peeled_frames,
        &standalone_frames,
        &grids,
        texts,
        other_geometry_boxes,
        sheet_frame,
        tolerance,
    );

    Ok(RuledDetection {
        grid: Some(grid),
        grids,
        outer_frame,
    })
}

fn charge_cx(cx: &mut Cx<'_>, charge: Charge) -> Result<(), zumen_base::Stop> {
    match charge {
        Charge::Work(n) => cx.check(Kind::Work, n),
        Charge::Points(n) => cx.check(Kind::Segments, n),
        Charge::Bytes(n) => cx.check(Kind::DecodedBytes, n),
        _ => cx.check(Kind::Work, 1),
    }
}

/// 共有整数格子を組み立てる。外れ値があっても正常な図形が範囲内に収まるよう原点を選ぶ。
fn build_shared_grid(
    segments: &[RawSegment],
    tolerance: f64,
    cx: &mut Cx<'_>,
) -> Result<Grid, ExtractError> {
    let probe = Grid::new([0.0, 0.0], tolerance).map_err(|_| ExtractError::InvalidTolerance)?;
    let spacing = probe.spacing();
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    for seg in segments {
        cx.check(Kind::Work, 1)?;
        for [x, y] in [seg.start, seg.end] {
            if x.is_finite() && y.is_finite() {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    }
    if !(min_x.is_finite() && max_x.is_finite() && min_y.is_finite() && max_y.is_finite()) {
        return Ok(probe);
    }

    let limit = (MAX_COORDINATE as f64) * 0.5;
    let span_x = (max_x - min_x) / spacing;
    let span_y = (max_y - min_y) / spacing;
    let origin = if span_x.is_finite() && span_y.is_finite() && span_x <= limit && span_y <= limit {
        [
            positive_zero(min_x * 0.5 + max_x * 0.5),
            positive_zero(min_y * 0.5 + max_y * 0.5),
        ]
    } else {
        // 極端な外れ値が含まれるときは中央値を原点にして正常図形を保つ
        let mut xs = Vec::new();
        let mut ys = Vec::new();
        let count = segments.len().saturating_mul(2);
        cx.check(Kind::DecodedBytes, (count as u64).saturating_mul(16))?;
        xs.try_reserve(count)
            .map_err(|_| ExtractError::Allocation)?;
        ys.try_reserve(count)
            .map_err(|_| ExtractError::Allocation)?;
        for seg in segments {
            cx.check(Kind::Work, 1)?;
            for [x, y] in [seg.start, seg.end] {
                if x.is_finite() && y.is_finite() {
                    xs.push(x);
                    ys.push(y);
                }
            }
        }
        let log = u64::from(xs.len().max(1).ilog2()) + 1;
        cx.check(
            Kind::Work,
            (xs.len() as u64).saturating_mul(log).saturating_mul(2),
        )?;
        xs.sort_by(f64::total_cmp);
        ys.sort_by(f64::total_cmp);
        let mx = xs.get(xs.len() / 2).copied().unwrap_or(0.0);
        let my = ys.get(ys.len() / 2).copied().unwrap_or(0.0);
        [positive_zero(mx), positive_zero(my)]
    };

    Grid::new(origin, tolerance).map_err(|_| ExtractError::InvalidTolerance)
}

type CollinearGap = (SegOwner, SegOwner);

struct ActiveSpan {
    start: i64,
    end: i64,
    members: Vec<(i64, i64, SegOwner)>,
}

/// 許容差以内の平行線をクラスタリングし、同一直線上の区間を統合する。重なりと直線上の隙間を検出する。
fn cluster_and_merge(
    mut segs: Vec<RawAxisSeg>,
    raw_segments: &[RawSegment],
    grid: Grid,
    horizontal: bool,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(Vec<MergedSpan>, Vec<CollinearGap>), ExtractError> {
    if segs.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let n = segs.len() as u64;
    let log = u64::from(segs.len().ilog2()) + 1;
    cx.check(Kind::Work, n.saturating_mul(log).saturating_mul(2))?;

    // 座標昇順に並べて許容差（TOL_STEPS）以内のクラスターを作る（連鎖による drift を防ぐため c_min 基準）
    segs.sort_by(|a, b| {
        a.coord
            .cmp(&b.coord)
            .then_with(|| a.start.cmp(&b.start))
            .then_with(|| a.end.cmp(&b.end))
            .then_with(|| a.owner.raw_idx.cmp(&b.owner.raw_idx))
    });

    let mut groups: Vec<(i64, Vec<RawAxisSeg>)> = Vec::new();
    let mut i = 0;
    while i < segs.len() {
        cx.check(Kind::Work, 1)?;
        let Some(first) = segs.get(i) else {
            break;
        };
        let c_min = first.coord;
        let mut c_max = c_min;
        let mut j = i + 1;
        while let Some(next) = segs.get(j) {
            if next.coord.saturating_sub(c_min) <= TOL_STEPS {
                c_max = next.coord;
                j += 1;
            } else {
                break;
            }
        }
        let canon = c_min + (c_max - c_min) / 2;
        let mut items = Vec::new();
        if let Some(slice) = segs.get(i..j) {
            items.extend(slice.iter().cloned());
        }
        groups.push((canon, items));
        i = j;
    }

    let mut spans: Vec<MergedSpan> = Vec::new();
    let mut collinear_gaps: Vec<CollinearGap> = Vec::new();

    for (canon, mut group) in groups {
        cx.check(Kind::Work, (group.len() as u64).saturating_add(1))?;
        group.sort_by(|a, b| {
            a.start
                .cmp(&b.start)
                .then_with(|| a.end.cmp(&b.end))
                .then_with(|| a.owner.raw_idx.cmp(&b.owner.raw_idx))
        });

        let mut active: Option<ActiveSpan> = None;
        for seg in group {
            cx.check(Kind::Work, 1)?;
            match &mut active {
                None => {
                    active = Some(ActiveSpan {
                        start: seg.start,
                        end: seg.end,
                        members: vec![(seg.start, seg.end, seg.owner)],
                    });
                }
                Some(cur) => {
                    if seg.start <= cur.end.saturating_add(TOL_STEPS) {
                        // 許容差を超える区間の重なりを検出する
                        let mut overlapped = false;
                        for &(ms, me, m_owner) in cur.members.iter() {
                            cx.check(Kind::Work, 1)?;
                            let ov = me.min(seg.end).saturating_sub(ms.max(seg.start));
                            if ov > TOL_STEPS {
                                overlapped = true;
                                push_owner_issue(
                                    m_owner,
                                    IssueReason::OverlappingLines,
                                    raw_segments,
                                    grid,
                                    horizontal,
                                    canon,
                                    ms,
                                    me,
                                    issues,
                                );
                            }
                        }
                        if overlapped {
                            push_owner_issue(
                                seg.owner,
                                IssueReason::OverlappingLines,
                                raw_segments,
                                grid,
                                horizontal,
                                canon,
                                seg.start,
                                seg.end,
                                issues,
                            );
                        }
                        cur.end = cur.end.max(seg.end);
                        cur.members.push((seg.start, seg.end, seg.owner));
                    } else {
                        // 同一直線上の隙間
                        let gap = seg.start.saturating_sub(cur.end);
                        let l1 = cur.end.saturating_sub(cur.start);
                        let l2 = seg.end.saturating_sub(seg.start);
                        let limit = (l1.min(l2) / 2).max(TOL_STEPS.saturating_mul(16));
                        if gap <= limit
                            && let Some(&(_, _, prev_owner)) = cur.members.last()
                        {
                            collinear_gaps.push((prev_owner, seg.owner));
                        }
                        let owners = cur.members.iter().map(|&(_, _, o)| o).collect();
                        spans.push(MergedSpan {
                            coord: canon,
                            start: cur.start,
                            end: cur.end,
                            owners,
                            start_connected: false,
                            end_connected: false,
                        });
                        active = Some(ActiveSpan {
                            start: seg.start,
                            end: seg.end,
                            members: vec![(seg.start, seg.end, seg.owner)],
                        });
                    }
                }
            }
        }
        if let Some(cur) = active {
            let owners = cur.members.into_iter().map(|(_, _, o)| o).collect();
            spans.push(MergedSpan {
                coord: canon,
                start: cur.start,
                end: cur.end,
                owners,
                start_connected: false,
                end_connected: false,
            });
        }
    }

    Ok((spans, collinear_gaps))
}

#[allow(clippy::too_many_arguments)]
fn push_owner_issue(
    owner: SegOwner,
    reason: IssueReason,
    raw_segments: &[RawSegment],
    grid: Grid,
    horizontal: bool,
    coord: i64,
    start: i64,
    end: i64,
    issues: &mut Vec<ExtractIssue>,
) {
    let Some(raw) = raw_segments.get(owner.raw_idx) else {
        return;
    };
    let bbox = span_bbox(grid, horizontal, coord, start, end)
        .or_else(|| Bbox::from_segment(raw.start, raw.end));
    issues.push(ExtractIssue {
        element_id: raw.element_id.clone(),
        reason,
        source: raw.source.clone(),
        bbox,
    });
}

fn span_bbox(grid: Grid, horizontal: bool, coord: i64, start: i64, end: i64) -> Option<Bbox> {
    let (p0, p1) = if horizontal {
        (Point::new(start, coord).ok()?, Point::new(end, coord).ok()?)
    } else {
        (Point::new(coord, start).ok()?, Point::new(coord, end).ok()?)
    };
    let a = grid.position(p0).ok()?;
    let b = grid.position(p1).ok()?;
    Bbox::from_segment(a, b)
}

fn grid_rect_bbox(grid: Grid, x0: i64, y0: i64, x1: i64, y1: i64) -> Option<Bbox> {
    let lo = grid.position(Point::new(x0, y0).ok()?).ok()?;
    let hi = grid.position(Point::new(x1, y1).ok()?).ok()?;
    Bbox::new(lo[0], lo[1], hi[0], hi[1])
}

#[derive(Clone, Default)]
struct ElemWall {
    full: bool,
    partial: bool,
    owners: Vec<SegOwner>,
}

struct ClosedFace {
    cells: Vec<(usize, usize)>,
    r_min: usize,
    r_max: usize,
    c_min: usize,
    c_max: usize,
    is_rect: bool,
    has_internal_gap: bool,
    area: i128,
}

#[allow(clippy::too_many_arguments)]
fn analyze_component(
    hs: &[usize],
    vs: &[usize],
    h_spans: &[MergedSpan],
    v_spans: &[MergedSpan],
    raw_segments: &[RawSegment],
    other_geometry_boxes: &[Bbox],
    sheet_frame: Option<Bbox>,
    grid: Grid,
    out_grids: &mut Vec<DetectedGrid>,
    peeled_frames: &mut Vec<Bbox>,
    standalone_frames: &mut Vec<Bbox>,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    // 一意な X（昇順）と Y（降順: 上が行 0）を集める
    let mut x_set: BTreeSet<i64> = BTreeSet::new();
    let mut y_set: BTreeSet<i64> = BTreeSet::new();
    for &vi in vs {
        if let Some(v) = v_spans.get(vi) {
            x_set.insert(v.coord);
        }
    }
    for &hi in hs {
        if let Some(h) = h_spans.get(hi) {
            y_set.insert(h.coord);
        }
    }
    let xs: Vec<i64> = x_set.into_iter().collect();
    let ys: Vec<i64> = y_set.into_iter().rev().collect();
    if xs.len() < 2 || ys.len() < 2 {
        return Ok(());
    }
    let rows = ys.len() - 1;
    let cols = xs.len() - 1;
    let Some(total_cells) = rows.checked_mul(cols) else {
        return report_grid_limit(hs, h_spans, raw_segments, issues);
    };
    if total_cells > MAX_GRID_CELLS {
        return report_grid_limit(hs, h_spans, raw_segments, issues);
    }

    cx.check(Kind::Work, (total_cells as u64).saturating_mul(6))?;
    cx.check(Kind::DecodedBytes, (total_cells as u64).saturating_mul(64))?;

    // 座標→添字のマップ
    let x_index: BTreeMap<i64, usize> = xs.iter().enumerate().map(|(i, &x)| (x, i)).collect();
    let y_index: BTreeMap<i64, usize> = ys.iter().enumerate().map(|(i, &y)| (y, i)).collect();

    // 基本辺の壁マップ: h_walls[ri * cols + c]、v_walls[r * (cols + 1) + ci]
    let mut h_walls: Vec<ElemWall> = vec![ElemWall::default(); (rows + 1) * cols];
    let mut v_walls: Vec<ElemWall> = vec![ElemWall::default(); rows * (cols + 1)];

    for &hi in hs {
        cx.check(Kind::Work, 1)?;
        let Some(h) = h_spans.get(hi) else {
            continue;
        };
        let Some(&ri) = y_index.get(&h.coord) else {
            continue;
        };
        for c in 0..cols {
            let (Some(&xc0), Some(&xc1)) = (xs.get(c), xs.get(c + 1)) else {
                continue;
            };
            let full =
                h.start <= xc0.saturating_add(TOL_STEPS) && h.end >= xc1.saturating_sub(TOL_STEPS);
            let partial = !full
                && h.start < xc1.saturating_sub(TOL_STEPS)
                && h.end > xc0.saturating_add(TOL_STEPS);
            if (full || partial)
                && let Some(wall) = h_walls.get_mut(ri * cols + c)
            {
                if full {
                    wall.full = true;
                } else {
                    wall.partial = true;
                }
                cx.check(Kind::Work, (h.owners.len() as u64).saturating_mul(2))?;
                wall.owners.extend(wall_owners(&h.owners, xc0, xc1));
            }
        }
    }

    for &vi in vs {
        cx.check(Kind::Work, 1)?;
        let Some(v) = v_spans.get(vi) else {
            continue;
        };
        let Some(&ci) = x_index.get(&v.coord) else {
            continue;
        };
        for r in 0..rows {
            // ys は降順なので ys[r] が上、ys[r + 1] が下
            let (Some(&y_top), Some(&y_bot)) = (ys.get(r), ys.get(r + 1)) else {
                continue;
            };
            let full = v.start <= y_bot.saturating_add(TOL_STEPS)
                && v.end >= y_top.saturating_sub(TOL_STEPS);
            let partial = !full
                && v.start < y_top.saturating_sub(TOL_STEPS)
                && v.end > y_bot.saturating_add(TOL_STEPS);
            if (full || partial)
                && let Some(wall) = v_walls.get_mut(r * (cols + 1) + ci)
            {
                if full {
                    wall.full = true;
                } else {
                    wall.partial = true;
                }
                cx.check(Kind::Work, (v.owners.len() as u64).saturating_mul(2))?;
                wall.owners.extend(wall_owners(&v.owners, y_bot, y_top));
            }
        }
    }

    let h_full =
        |ri: usize, c: usize| -> bool { h_walls.get(ri * cols + c).is_some_and(|w| w.full) };
    let v_full =
        |r: usize, ci: usize| -> bool { v_walls.get(r * (cols + 1) + ci).is_some_and(|w| w.full) };

    // 外側（未閉合領域）から BFS で開いたセルを印づける
    let mut visited: Vec<u8> = vec![0; total_cells]; // 0=未訪問, 1=開いた領域, 2=閉じた面
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    for c in 0..cols {
        if !h_full(0, c)
            && let Some(slot) = visited.get_mut(c)
            && *slot == 0
        {
            *slot = 1;
            queue.push_back((0, c));
        }
        if !h_full(rows, c)
            && let Some(slot) = visited.get_mut((rows - 1) * cols + c)
            && *slot == 0
        {
            *slot = 1;
            queue.push_back((rows - 1, c));
        }
    }
    for r in 0..rows {
        if !v_full(r, 0)
            && let Some(slot) = visited.get_mut(r * cols)
            && *slot == 0
        {
            *slot = 1;
            queue.push_back((r, 0));
        }
        if !v_full(r, cols)
            && let Some(slot) = visited.get_mut(r * cols + (cols - 1))
            && *slot == 0
        {
            *slot = 1;
            queue.push_back((r, cols - 1));
        }
    }

    while let Some((r, c)) = queue.pop_front() {
        cx.check(Kind::Work, 1)?;
        // 上
        if r > 0 && !h_full(r, c) {
            let idx = (r - 1) * cols + c;
            if visited.get(idx) == Some(&0)
                && let Some(slot) = visited.get_mut(idx)
            {
                *slot = 1;
                queue.push_back((r - 1, c));
            }
        }
        // 下
        if r + 1 < rows && !h_full(r + 1, c) {
            let idx = (r + 1) * cols + c;
            if visited.get(idx) == Some(&0)
                && let Some(slot) = visited.get_mut(idx)
            {
                *slot = 1;
                queue.push_back((r + 1, c));
            }
        }
        // 左
        if c > 0 && !v_full(r, c) {
            let idx = r * cols + (c - 1);
            if visited.get(idx) == Some(&0)
                && let Some(slot) = visited.get_mut(idx)
            {
                *slot = 1;
                queue.push_back((r, c - 1));
            }
        }
        // 右
        if c + 1 < cols && !v_full(r, c + 1) {
            let idx = r * cols + (c + 1);
            if visited.get(idx) == Some(&0)
                && let Some(slot) = visited.get_mut(idx)
            {
                *slot = 1;
                queue.push_back((r, c + 1));
            }
        }
    }

    // 残ったセルを閉じた面へ連結分解する
    let mut face_of: Vec<Option<usize>> = vec![None; total_cells];
    let mut faces: Vec<ClosedFace> = Vec::new();
    for r0 in 0..rows {
        for c0 in 0..cols {
            let start_idx = r0 * cols + c0;
            if visited.get(start_idx) != Some(&0) {
                continue;
            }
            let face_id = faces.len();
            let mut cells = Vec::new();
            let mut r_min = r0;
            let mut r_max = r0;
            let mut c_min = c0;
            let mut c_max = c0;
            let mut area: i128 = 0;

            if let Some(slot) = visited.get_mut(start_idx) {
                *slot = 2;
            }
            if let Some(slot) = face_of.get_mut(start_idx) {
                *slot = Some(face_id);
            }
            queue.push_back((r0, c0));

            while let Some((r, c)) = queue.pop_front() {
                cx.check(Kind::Work, 1)?;
                cells.push((r, c));
                r_min = r_min.min(r);
                r_max = r_max.max(r);
                c_min = c_min.min(c);
                c_max = c_max.max(c);
                if let (Some(&x0), Some(&x1), Some(&yt), Some(&yb)) =
                    (xs.get(c), xs.get(c + 1), ys.get(r), ys.get(r + 1))
                {
                    let w = i128::from(x1) - i128::from(x0);
                    let h = i128::from(yt) - i128::from(yb);
                    area = area.saturating_add(w.saturating_mul(h));
                }

                // 上
                if r > 0 && !h_full(r, c) {
                    let idx = (r - 1) * cols + c;
                    if visited.get(idx) == Some(&0) {
                        if let Some(slot) = visited.get_mut(idx) {
                            *slot = 2;
                        }
                        if let Some(slot) = face_of.get_mut(idx) {
                            *slot = Some(face_id);
                        }
                        queue.push_back((r - 1, c));
                    }
                }
                // 下
                if r + 1 < rows && !h_full(r + 1, c) {
                    let idx = (r + 1) * cols + c;
                    if visited.get(idx) == Some(&0) {
                        if let Some(slot) = visited.get_mut(idx) {
                            *slot = 2;
                        }
                        if let Some(slot) = face_of.get_mut(idx) {
                            *slot = Some(face_id);
                        }
                        queue.push_back((r + 1, c));
                    }
                }
                // 左
                if c > 0 && !v_full(r, c) {
                    let idx = r * cols + (c - 1);
                    if visited.get(idx) == Some(&0) {
                        if let Some(slot) = visited.get_mut(idx) {
                            *slot = 2;
                        }
                        if let Some(slot) = face_of.get_mut(idx) {
                            *slot = Some(face_id);
                        }
                        queue.push_back((r, c - 1));
                    }
                }
                // 右
                if c + 1 < cols && !v_full(r, c + 1) {
                    let idx = r * cols + (c + 1);
                    if visited.get(idx) == Some(&0) {
                        if let Some(slot) = visited.get_mut(idx) {
                            *slot = 2;
                        }
                        if let Some(slot) = face_of.get_mut(idx) {
                            *slot = Some(face_id);
                        }
                        queue.push_back((r, c + 1));
                    }
                }
            }

            let expected = (r_max - r_min + 1).saturating_mul(c_max - c_min + 1);
            let is_rect = cells.len() == expected;
            faces.push(ClosedFace {
                cells,
                r_min,
                r_max,
                c_min,
                c_max,
                is_rect,
                has_internal_gap: false,
                area,
            });
        }
    }

    // 各閉じた面の内部に突き出た未接続仕切り線（隙間）がないか検査する
    for (face_id, face) in faces.iter_mut().enumerate() {
        for &(r, c) in &face.cells {
            cx.check(Kind::Work, 1)?;
            // 下の隣が同じ面なら、その境界に壁（full または partial）があるのは内部の途切れ線
            if r + 1 < rows
                && face_of.get((r + 1) * cols + c) == Some(&Some(face_id))
                && let Some(w) = h_walls.get((r + 1) * cols + c)
                && (w.full || w.partial)
            {
                face.has_internal_gap = true;
                for &owner in &w.owners {
                    if let (Some(&y), Some(&x0), Some(&x1)) =
                        (ys.get(r + 1), xs.get(c), xs.get(c + 1))
                    {
                        push_owner_issue(
                            owner,
                            IssueReason::LineGap,
                            raw_segments,
                            grid,
                            true,
                            y,
                            x0,
                            x1,
                            issues,
                        );
                    }
                }
            }
            // 右の隣が同じ面なら、その境界に壁があるのは内部の途切れ線
            if c + 1 < cols
                && face_of.get(r * cols + (c + 1)) == Some(&Some(face_id))
                && let Some(w) = v_walls.get(r * (cols + 1) + (c + 1))
                && (w.full || w.partial)
            {
                face.has_internal_gap = true;
                for &owner in &w.owners {
                    if let (Some(&x), Some(&yt), Some(&yb)) =
                        (xs.get(c + 1), ys.get(r), ys.get(r + 1))
                    {
                        push_owner_issue(
                            owner,
                            IssueReason::LineGap,
                            raw_segments,
                            grid,
                            false,
                            x,
                            yb,
                            yt,
                            issues,
                        );
                    }
                }
            }
        }
    }

    // この成分にある未接続端点（隙間）を集める
    let mut dangling_in_comp: Vec<(bool, usize)> = Vec::new();
    for &hi in hs {
        if let Some(h) = h_spans.get(hi)
            && (!h.start_connected || !h.end_connected)
        {
            dangling_in_comp.push((true, hi));
        }
    }
    for &vi in vs {
        if let Some(v) = v_spans.get(vi)
            && (!v.start_connected || !v.end_connected)
        {
            dangling_in_comp.push((false, vi));
        }
    }

    let Some(comp_bbox) = (|| {
        let x0 = *xs.first()?;
        let x1 = *xs.last()?;
        let y1 = *ys.first()?;
        let y0 = *ys.last()?;
        grid_rect_bbox(grid, x0, y0, x1, y1)
    })() else {
        return Ok(());
    };
    let comp_area: i128 = match (xs.first(), xs.last(), ys.first(), ys.last()) {
        (Some(&x0), Some(&x1), Some(&y1), Some(&y0)) => {
            (i128::from(x1) - i128::from(x0)).saturating_mul(i128::from(y1) - i128::from(y0))
        }
        _ => 0,
    };

    // 閉じた面が 0 件で未接続端点がある（角や外周が切れた格子候補）
    if faces.is_empty() {
        if !dangling_in_comp.is_empty() {
            report_dangling_if_near_miss(
                &dangling_in_comp,
                hs,
                vs,
                h_spans,
                v_spans,
                raw_segments,
                grid,
                issues,
                cx,
            )?;
        }
        return Ok(());
    }

    // 未接続端点がある閉じた格子（壊れた角・突き出し等）は LineGap として報告する
    for &(is_h, idx) in &dangling_in_comp {
        if is_h {
            if let Some(h) = h_spans.get(idx) {
                for &owner in &h.owners {
                    push_owner_issue(
                        owner,
                        IssueReason::LineGap,
                        raw_segments,
                        grid,
                        true,
                        h.coord,
                        h.start,
                        h.end,
                        issues,
                    );
                }
            }
        } else if let Some(v) = v_spans.get(idx) {
            for &owner in &v.owners {
                push_owner_issue(
                    owner,
                    IssueReason::LineGap,
                    raw_segments,
                    grid,
                    false,
                    v.coord,
                    v.start,
                    v.end,
                    issues,
                );
            }
        }
    }

    // 単独の 1 セル矩形は表ではなく外枠（図枠）候補として保持する
    if faces.len() == 1 {
        if let Some(face) = faces.first()
            && face.is_rect
            && !face.has_internal_gap
            && dangling_in_comp.is_empty()
            && visited.iter().all(|&v| v == 2)
        {
            standalone_frames.push(comp_bbox);
        } else if let Some(face) = faces.first()
            && !face.is_rect
        {
            report_face_ambiguous_merge(
                face,
                rows,
                cols,
                &xs,
                &ys,
                &h_walls,
                &v_walls,
                raw_segments,
                grid,
                issues,
            );
        }
        return Ok(());
    }

    // 外枠（図枠）＋角・辺に接する表題欄サブ格子の切り出し判定
    if let Some((canvas_idx, anchor)) = detect_outer_frame_canvas(
        &faces,
        rows,
        cols,
        comp_area,
        comp_bbox,
        &xs,
        &ys,
        grid,
        other_geometry_boxes,
        sheet_frame,
    ) {
        let sub_faces: Vec<&ClosedFace> = faces
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != canvas_idx)
            .map(|(_, f)| f)
            .collect();
        if let Some(detected) = build_detected_grid_from_faces(
            &sub_faces,
            rows,
            cols,
            &xs,
            &ys,
            &h_walls,
            &v_walls,
            raw_segments,
            grid,
            Some(anchor),
            cx,
        )? {
            peeled_frames.push(comp_bbox);
            out_grids.push(detected);
            return Ok(());
        }
    }

    // 通常の罫線表: すべての閉じた面が完全な矩形で内部隙間がなく、矩形領域を欠けなく敷き詰めているか検証
    let mut has_anomaly = false;
    for face in &faces {
        if !face.is_rect {
            has_anomaly = true;
            report_face_ambiguous_merge(
                face,
                rows,
                cols,
                &xs,
                &ys,
                &h_walls,
                &v_walls,
                raw_segments,
                grid,
                issues,
            );
        }
        if face.has_internal_gap {
            has_anomaly = true;
        }
    }
    if has_anomaly {
        return Ok(());
    }

    let all_refs: Vec<&ClosedFace> = faces.iter().collect();
    // 開いたセルが表の矩形範囲の内側または角に欠けている場合は黙って補完せず返さない
    if let Some(detected) = build_detected_grid_from_faces(
        &all_refs,
        rows,
        cols,
        &xs,
        &ys,
        &h_walls,
        &v_walls,
        raw_segments,
        grid,
        None,
        cx,
    )? {
        // 成分全体に未閉合セル（開いたセル）が残っていないか確かめる
        let covered_elem: usize = faces.iter().map(|f| f.cells.len()).sum();
        if covered_elem == total_cells {
            out_grids.push(detected);
        }
    }

    Ok(())
}

/// 大きなキャンバス面（L 字または外枠いっぱいの主領域）と、角・辺に接する 2 セル以上の矩形サブ格子を判別する。
#[allow(clippy::too_many_arguments)]
fn detect_outer_frame_canvas(
    faces: &[ClosedFace],
    rows: usize,
    cols: usize,
    comp_area: i128,
    comp_bbox: Bbox,
    xs: &[i64],
    ys: &[i64],
    grid: Grid,
    other_geometry_boxes: &[Bbox],
    sheet_frame: Option<Bbox>,
) -> Option<(usize, TitleBlockAnchor)> {
    if faces.len() < 3 || comp_area <= 0 {
        return None;
    }
    // 最大面積の面を探す
    let (canvas_idx, canvas) = faces.iter().enumerate().max_by_key(|(_, f)| f.area)?;

    // キャンバス面が全体面積の 65% 以上を占めること（整数演算）
    if canvas.area.saturating_mul(100) < comp_area.saturating_mul(65) {
        return None;
    }
    if canvas.has_internal_gap {
        return None;
    }

    // 残りの面がすべて綺麗な矩形で内部隙間がないこと
    let mut sr_min = usize::MAX;
    let mut sr_max = 0usize;
    let mut sc_min = usize::MAX;
    let mut sc_max = 0usize;
    let mut sub_elem_count = 0usize;
    for (i, face) in faces.iter().enumerate() {
        if i == canvas_idx {
            continue;
        }
        if !face.is_rect || face.has_internal_gap {
            return None;
        }
        sr_min = sr_min.min(face.r_min);
        sr_max = sr_max.max(face.r_max);
        sc_min = sc_min.min(face.c_min);
        sc_max = sc_max.max(face.c_max);
        sub_elem_count = sub_elem_count.saturating_add(face.cells.len());
    }
    let expected_sub = (sr_max - sr_min + 1).saturating_mul(sc_max - sc_min + 1);
    if sub_elem_count != expected_sub {
        return None;
    }

    // キャンバス面が矩形のときは、単なる背の高い見出し行と誤認しないよう外枠の根拠を要求する
    if canvas.is_rect {
        let matches_sheet = sheet_frame.is_some_and(|sf| {
            sf.width() > 0.0
                && sf.height() > 0.0
                && comp_bbox.width() >= sf.width() * 0.7
                && comp_bbox.height() >= sf.height() * 0.7
        });
        let canvas_bbox = (|| {
            let x0 = *xs.get(canvas.c_min)?;
            let x1 = *xs.get(canvas.c_max + 1)?;
            let y1 = *ys.get(canvas.r_min)?;
            let y0 = *ys.get(canvas.r_max + 1)?;
            grid_rect_bbox(grid, x0, y0, x1, y1)
        })()?;
        let encloses_other = other_geometry_boxes.iter().any(|b| {
            b.min_x > canvas_bbox.min_x
                && b.max_x < canvas_bbox.max_x
                && b.min_y > canvas_bbox.min_y
                && b.max_y < canvas_bbox.max_y
        });
        if !matches_sheet && !encloses_other {
            return None;
        }
    }

    let touches_top = sr_min == 0;
    let touches_bottom = sr_max + 1 == rows;
    let touches_left = sc_min == 0;
    let touches_right = sc_max + 1 == cols;

    let anchor = match (touches_top, touches_bottom, touches_left, touches_right) {
        (false, true, false, true) => TitleBlockAnchor::BottomRight,
        (false, true, true, false) => TitleBlockAnchor::BottomLeft,
        (true, false, false, true) => TitleBlockAnchor::TopRight,
        (true, false, true, false) => TitleBlockAnchor::TopLeft,
        (false, true, true, true) => TitleBlockAnchor::Bottom,
        (true, true, false, true) => TitleBlockAnchor::Right,
        (true, false, true, true) => TitleBlockAnchor::Top,
        (true, true, true, false) => TitleBlockAnchor::Left,
        _ => return None,
    };

    Some((canvas_idx, anchor))
}

#[allow(clippy::too_many_arguments)]
fn build_detected_grid_from_faces(
    faces: &[&ClosedFace],
    _total_rows: usize,
    total_cols: usize,
    xs: &[i64],
    ys: &[i64],
    h_walls: &[ElemWall],
    v_walls: &[ElemWall],
    raw_segments: &[RawSegment],
    grid: Grid,
    frame_anchor: Option<TitleBlockAnchor>,
    cx: &mut Cx<'_>,
) -> Result<Option<DetectedGrid>, ExtractError> {
    if faces.len() < 2 {
        return Ok(None);
    }
    let mut r_min = usize::MAX;
    let mut r_max = 0usize;
    let mut c_min = usize::MAX;
    let mut c_max = 0usize;
    let mut elem_sum = 0usize;
    let mut used_rows: BTreeSet<usize> = BTreeSet::new();
    let mut used_cols: BTreeSet<usize> = BTreeSet::new();

    for face in faces {
        if !face.is_rect || face.has_internal_gap {
            return Ok(None);
        }
        r_min = r_min.min(face.r_min);
        r_max = r_max.max(face.r_max);
        c_min = c_min.min(face.c_min);
        c_max = c_max.max(face.c_max);
        elem_sum = elem_sum.saturating_add(face.cells.len());
        used_rows.insert(face.r_min);
        used_rows.insert(face.r_max + 1);
        used_cols.insert(face.c_min);
        used_cols.insert(face.c_max + 1);
    }

    let expected_elem = (r_max - r_min + 1).saturating_mul(c_max - c_min + 1);
    if elem_sum != expected_elem {
        return Ok(None);
    }

    // 実際にセル境界として使われる行・列の格子線だけで圧縮インデックスを作る
    let row_lines: Vec<usize> = used_rows.into_iter().collect();
    let col_lines: Vec<usize> = used_cols.into_iter().collect();
    if row_lines.len() < 2 || col_lines.len() < 2 {
        return Ok(None);
    }
    let compact_r: BTreeMap<usize, usize> = row_lines
        .iter()
        .enumerate()
        .map(|(new_i, &old_i)| (old_i, new_i))
        .collect();
    let compact_c: BTreeMap<usize, usize> = col_lines
        .iter()
        .enumerate()
        .map(|(new_i, &old_i)| (old_i, new_i))
        .collect();

    let num_rows = row_lines.len() - 1;
    let num_cols = col_lines.len() - 1;
    let (Some(&gx0), Some(&gx1), Some(&gy1), Some(&gy0)) = (
        xs.get(c_min),
        xs.get(c_max + 1),
        ys.get(r_min),
        ys.get(r_max + 1),
    ) else {
        return Ok(None);
    };
    let Some(table_bbox) = grid_rect_bbox(grid, gx0, gy0, gx1, gy1) else {
        return Ok(None);
    };

    let mut cells: Vec<DetectedCell> = Vec::new();
    cells
        .try_reserve(faces.len())
        .map_err(|_| ExtractError::Allocation)?;

    for face in faces {
        cx.check(Kind::Work, 2)?;
        let (Some(&nr0), Some(&nr1), Some(&nc0), Some(&nc1)) = (
            compact_r.get(&face.r_min),
            compact_r.get(&(face.r_max + 1)),
            compact_c.get(&face.c_min),
            compact_c.get(&(face.c_max + 1)),
        ) else {
            return Ok(None);
        };
        let (Some(&cx0), Some(&cx1), Some(&cy1), Some(&cy0)) = (
            xs.get(face.c_min),
            xs.get(face.c_max + 1),
            ys.get(face.r_min),
            ys.get(face.r_max + 1),
        ) else {
            return Ok(None);
        };
        let Some(cell_bbox) = grid_rect_bbox(grid, cx0, cy0, cx1, cy1) else {
            return Ok(None);
        };

        // セルの外周 4 辺の元要素を集める
        let mut owner_indices: BTreeSet<usize> = BTreeSet::new();
        for c in face.c_min..=face.c_max {
            if let Some(w) = h_walls.get(face.r_min * total_cols + c) {
                owner_indices.extend(w.owners.iter().map(|o| o.raw_idx));
            }
            if let Some(w) = h_walls.get((face.r_max + 1) * total_cols + c) {
                owner_indices.extend(w.owners.iter().map(|o| o.raw_idx));
            }
        }
        for r in face.r_min..=face.r_max {
            if let Some(w) = v_walls.get(r * (total_cols + 1) + face.c_min) {
                owner_indices.extend(w.owners.iter().map(|o| o.raw_idx));
            }
            if let Some(w) = v_walls.get(r * (total_cols + 1) + (face.c_max + 1)) {
                owner_indices.extend(w.owners.iter().map(|o| o.raw_idx));
            }
        }

        let mut border_ids = Vec::new();
        let mut border_sources = Vec::new();
        for raw_idx in owner_indices {
            if let Some(raw) = raw_segments.get(raw_idx) {
                cx.check(Kind::DecodedBytes, raw.element_id.len() as u64)?;
                border_ids.push(raw.element_id.clone());
                border_sources.push(raw.source.clone());
            }
        }

        cells.push(DetectedCell {
            row: u32::try_from(nr0).map_err(|_| ExtractError::NumericRange)?,
            column: u32::try_from(nc0).map_err(|_| ExtractError::NumericRange)?,
            row_span: u32::try_from(nr1 - nr0).map_err(|_| ExtractError::NumericRange)?,
            col_span: u32::try_from(nc1 - nc0).map_err(|_| ExtractError::NumericRange)?,
            x0: cx0,
            x1: cx1,
            y0: cy0,
            y1: cy1,
            bbox: cell_bbox,
            border_element_ids: border_ids,
            border_sources,
        });
    }

    cells.sort_by_key(|c| (c.row, c.column));

    Ok(Some(DetectedGrid {
        rows: u32::try_from(num_rows).map_err(|_| ExtractError::NumericRange)?,
        columns: u32::try_from(num_cols).map_err(|_| ExtractError::NumericRange)?,
        grid_min_x: gx0,
        grid_max_x: gx1,
        grid_min_y: gy0,
        grid_max_y: gy1,
        bbox: table_bbox,
        cells,
        frame_anchor,
    }))
}

#[allow(clippy::too_many_arguments)]
fn report_face_ambiguous_merge(
    face: &ClosedFace,
    _rows: usize,
    cols: usize,
    xs: &[i64],
    ys: &[i64],
    h_walls: &[ElemWall],
    v_walls: &[ElemWall],
    raw_segments: &[RawSegment],
    grid: Grid,
    issues: &mut Vec<ExtractIssue>,
) {
    let bbox = (|| {
        let x0 = *xs.get(face.c_min)?;
        let x1 = *xs.get(face.c_max + 1)?;
        let y1 = *ys.get(face.r_min)?;
        let y0 = *ys.get(face.r_max + 1)?;
        grid_rect_bbox(grid, x0, y0, x1, y1)
    })();
    let mut owners: BTreeSet<usize> = BTreeSet::new();
    for &(r, c) in &face.cells {
        for wall in [
            h_walls.get(r * cols + c),
            h_walls.get((r + 1) * cols + c),
            v_walls.get(r * (cols + 1) + c),
            v_walls.get(r * (cols + 1) + (c + 1)),
        ]
        .into_iter()
        .flatten()
        {
            if wall.full || wall.partial {
                owners.extend(wall.owners.iter().map(|o| o.raw_idx));
            }
        }
    }
    for raw_idx in owners {
        if let Some(raw) = raw_segments.get(raw_idx) {
            issues.push(ExtractIssue {
                element_id: raw.element_id.clone(),
                reason: IssueReason::AmbiguousMerge,
                source: raw.source.clone(),
                bbox,
            });
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn report_dangling_if_near_miss(
    dangling: &[(bool, usize)],
    hs: &[usize],
    vs: &[usize],
    h_spans: &[MergedSpan],
    v_spans: &[MergedSpan],
    raw_segments: &[RawSegment],
    grid: Grid,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    for &(is_h, idx) in dangling {
        cx.check(Kind::Work, 1)?;
        if is_h {
            let Some(h) = h_spans.get(idx) else {
                continue;
            };
            let len = h.end.saturating_sub(h.start);
            let gap_limit = (len / 4).max(TOL_STEPS.saturating_mul(16));
            let near = vs.iter().any(|&vi| {
                v_spans.get(vi).is_some_and(|v| {
                    let y_near = h.coord >= v.start.saturating_sub(gap_limit)
                        && h.coord <= v.end.saturating_add(gap_limit);
                    let start_near = !h.start_connected
                        && h.start.abs_diff(v.coord) > TOL_STEPS as u64
                        && h.start.abs_diff(v.coord) <= gap_limit as u64;
                    let end_near = !h.end_connected
                        && h.end.abs_diff(v.coord) > TOL_STEPS as u64
                        && h.end.abs_diff(v.coord) <= gap_limit as u64;
                    y_near && (start_near || end_near)
                })
            });
            if near {
                for &owner in &h.owners {
                    push_owner_issue(
                        owner,
                        IssueReason::LineGap,
                        raw_segments,
                        grid,
                        true,
                        h.coord,
                        h.start,
                        h.end,
                        issues,
                    );
                }
            }
        } else {
            let Some(v) = v_spans.get(idx) else {
                continue;
            };
            let len = v.end.saturating_sub(v.start);
            let gap_limit = (len / 4).max(TOL_STEPS.saturating_mul(16));
            let near = hs.iter().any(|&hi| {
                h_spans.get(hi).is_some_and(|h| {
                    let x_near = v.coord >= h.start.saturating_sub(gap_limit)
                        && v.coord <= h.end.saturating_add(gap_limit);
                    let start_near = !v.start_connected
                        && v.start.abs_diff(h.coord) > TOL_STEPS as u64
                        && v.start.abs_diff(h.coord) <= gap_limit as u64;
                    let end_near = !v.end_connected
                        && v.end.abs_diff(h.coord) > TOL_STEPS as u64
                        && v.end.abs_diff(h.coord) <= gap_limit as u64;
                    x_near && (start_near || end_near)
                })
            });
            if near {
                for &owner in &v.owners {
                    push_owner_issue(
                        owner,
                        IssueReason::LineGap,
                        raw_segments,
                        grid,
                        false,
                        v.coord,
                        v.start,
                        v.end,
                        issues,
                    );
                }
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn report_cross_component_gaps(
    h_spans: &[MergedSpan],
    v_spans: &[MergedSpan],
    h_collinear_gaps: &[(SegOwner, SegOwner)],
    v_collinear_gaps: &[(SegOwner, SegOwner)],
    raw_segments: &[RawSegment],
    grid: Grid,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    // 2 本以上の水平・垂直があるときだけ格子切れとして同一直線隙間や分離辺の隙間を診断する
    if h_spans.len() < 2 || v_spans.len() < 2 {
        return Ok(());
    }
    for &(a, b) in h_collinear_gaps.iter().chain(v_collinear_gaps.iter()) {
        cx.check(Kind::Work, 1)?;
        for owner in [a, b] {
            if let Some(raw) = raw_segments.get(owner.raw_idx) {
                issues.push(ExtractIssue {
                    element_id: raw.element_id.clone(),
                    reason: IssueReason::LineGap,
                    source: raw.source.clone(),
                    bbox: Bbox::from_segment(raw.start, raw.end),
                });
            }
        }
    }
    // 成分が分断された近接未接続端点（例: 底辺全体が隙間を空けて分離している）
    for h in h_spans {
        cx.check(Kind::Work, 1)?;
        if h.start_connected && h.end_connected {
            continue;
        }
        let len = h.end.saturating_sub(h.start);
        let gap_limit = (len / 4).max(TOL_STEPS.saturating_mul(16));
        let lo_x = h.start.saturating_sub(gap_limit);
        let hi_x = h.end.saturating_add(gap_limit);
        let start_v = v_spans.partition_point(|v| v.coord < lo_x);
        let mut hit_near = false;
        for v in v_spans.iter().skip(start_v) {
            if v.coord > hi_x {
                break;
            }
            cx.check(Kind::Work, 1)?;
            let dy = if h.coord < v.start {
                v.start.saturating_sub(h.coord)
            } else if h.coord > v.end {
                h.coord.saturating_sub(v.end)
            } else {
                0
            };
            let dx = if v.coord < h.start {
                h.start.saturating_sub(v.coord)
            } else if v.coord > h.end {
                v.coord.saturating_sub(h.end)
            } else {
                0
            };
            let dist = dx.max(dy);
            if dist > TOL_STEPS && dist <= gap_limit {
                hit_near = true;
                for &owner in &v.owners {
                    push_owner_issue(
                        owner,
                        IssueReason::LineGap,
                        raw_segments,
                        grid,
                        false,
                        v.coord,
                        v.start,
                        v.end,
                        issues,
                    );
                }
            }
        }
        if hit_near {
            for &owner in &h.owners {
                push_owner_issue(
                    owner,
                    IssueReason::LineGap,
                    raw_segments,
                    grid,
                    true,
                    h.coord,
                    h.start,
                    h.end,
                    issues,
                );
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn report_diagonal_anomalies(
    diagonals: &[DiagonalSeg],
    grids: &[DetectedGrid],
    candidate_spans: &[(bool, usize)],
    h_spans: &[MergedSpan],
    v_spans: &[MergedSpan],
    raw_segments: &[RawSegment],
    cx: &mut Cx<'_>,
    issues: &mut Vec<ExtractIssue>,
) -> Result<(), ExtractError> {
    if diagonals.is_empty() {
        return Ok(());
    }
    for diag in diagonals {
        cx.check(Kind::Work, 1)?;
        let [dx0, dy0] = diag.segment.start.coordinates();
        let [dx1, dy1] = diag.segment.end.coordinates();
        let d_min_x = dx0.min(dx1).saturating_sub(TOL_STEPS);
        let d_max_x = dx0.max(dx1).saturating_add(TOL_STEPS);
        let d_min_y = dy0.min(dy1).saturating_sub(TOL_STEPS);
        let d_max_y = dy0.max(dy1).saturating_add(TOL_STEPS);

        let mut touches_grid = grids.iter().any(|g| {
            d_min_x <= g.grid_max_x
                && d_max_x >= g.grid_min_x
                && d_min_y <= g.grid_max_y
                && d_max_y >= g.grid_min_y
        });

        if !touches_grid {
            for &(is_h, idx) in candidate_spans {
                cx.check(Kind::Work, 1)?;
                let ortho_seg = if is_h {
                    let Some(h) = h_spans.get(idx) else {
                        continue;
                    };
                    if h.coord < d_min_y
                        || h.coord > d_max_y
                        || h.end < d_min_x
                        || h.start > d_max_x
                    {
                        continue;
                    }
                    let (Ok(p0), Ok(p1)) = (
                        Point::new(h.start.saturating_sub(TOL_STEPS), h.coord),
                        Point::new(h.end.saturating_add(TOL_STEPS), h.coord),
                    ) else {
                        continue;
                    };
                    Segment { start: p0, end: p1 }
                } else {
                    let Some(v) = v_spans.get(idx) else {
                        continue;
                    };
                    if v.coord < d_min_x
                        || v.coord > d_max_x
                        || v.end < d_min_y
                        || v.start > d_max_y
                    {
                        continue;
                    }
                    let (Ok(p0), Ok(p1)) = (
                        Point::new(v.coord, v.start.saturating_sub(TOL_STEPS)),
                        Point::new(v.coord, v.end.saturating_add(TOL_STEPS)),
                    ) else {
                        continue;
                    };
                    Segment { start: p0, end: p1 }
                };
                match topo::segment_intersection(diag.segment, ortho_seg, |charge| {
                    charge_cx(cx, charge)
                }) {
                    Ok(SegmentIntersection::Point(_) | SegmentIntersection::Overlap(_)) => {
                        touches_grid = true;
                        break;
                    }
                    Ok(SegmentIntersection::None) => {}
                    Err(Failure::Stopped(stop)) => return Err(ExtractError::Stopped(stop)),
                    Err(Failure::Geometry(_)) => {}
                }
            }
        }

        if touches_grid && let Some(raw) = raw_segments.get(diag.owner.raw_idx) {
            issues.push(ExtractIssue {
                element_id: raw.element_id.clone(),
                reason: IssueReason::DiagonalLine,
                source: raw.source.clone(),
                bbox: Some(diag.bbox),
            });
        }
    }
    Ok(())
}

fn select_outer_frame(
    peeled_frames: &[Bbox],
    standalone_frames: &[Bbox],
    grids: &[DetectedGrid],
    texts: &[TextItem],
    other_geometry_boxes: &[Bbox],
    sheet_frame: Option<Bbox>,
    tolerance: f64,
) -> Option<Bbox> {
    if let Some(frame) = peeled_frames.iter().max_by(|a, b| {
        (a.width() * a.height())
            .total_cmp(&(b.width() * b.height()))
            .then_with(|| a.min_x.total_cmp(&b.min_x))
            .then_with(|| a.min_y.total_cmp(&b.min_y))
    }) {
        return Some(*frame);
    }

    // ほかの表・文字・図形を内包する独立した矩形枠を外枠（図枠）として選ぶ
    let mut best_enclosing: Option<(f64, Bbox)> = None;
    for &frame in standalone_frames {
        let area = frame.width() * frame.height();
        if !(area > 0.0 && area.is_finite()) {
            continue;
        }
        let encloses_grid = grids.iter().any(|g| {
            g.bbox.min_x >= frame.min_x - tolerance
                && g.bbox.max_x <= frame.max_x + tolerance
                && g.bbox.min_y >= frame.min_y - tolerance
                && g.bbox.max_y <= frame.max_y + tolerance
                && g.bbox.width() * g.bbox.height() < area * 0.9
        });
        let encloses_other = other_geometry_boxes
            .iter()
            .filter(|b| frame.contains_point(b.min_x, b.min_y, tolerance))
            .count()
            >= 1
            || texts
                .iter()
                .filter(|t| frame.contains_point(t.anchor[0], t.anchor[1], tolerance))
                .count()
                >= 2;
        if encloses_grid || encloses_other {
            let replace = match best_enclosing {
                None => true,
                Some((best_area, _)) => area > best_area,
            };
            if replace {
                best_enclosing = Some((area, frame));
            }
        }
    }
    if let Some((_, frame)) = best_enclosing {
        return Some(frame);
    }
    sheet_frame
}

fn report_grid_limit(
    hs: &[usize],
    h_spans: &[MergedSpan],
    raw_segments: &[RawSegment],
    issues: &mut Vec<ExtractIssue>,
) -> Result<(), ExtractError> {
    if let Some(&first_hi) = hs.first()
        && let Some(h) = h_spans.get(first_hi)
        && let Some(&owner) = h.owners.first()
        && let Some(raw) = raw_segments.get(owner.raw_idx)
    {
        issues.push(ExtractIssue {
            element_id: raw.element_id.clone(),
            reason: IssueReason::GridLimit,
            source: raw.source.clone(),
            bbox: Bbox::from_segment(raw.start, raw.end),
        });
    }
    Ok(())
}
