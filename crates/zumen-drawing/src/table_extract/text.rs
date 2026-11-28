//! 文字要素の抽出、セル割り当て、境界跨ぎ・枠外文字の診断。

use std::cmp::Ordering;

use zumen_base::{Cx, Kind, Ref};
use zumen_geom2d::topology::Grid;

use super::grid::{DetectedGrid, TOL_STEPS};
use super::{
    Bbox, ExtractError, ExtractIssue, ExtractedTable, ExtractedTableCell, ExtractedTableKind,
    IssueReason, PlanarPoint, TitleBlockAnchor, dedup_sources, dedup_strings, positive_zero,
};
use crate::{
    FormattedText, Horizontal, Piece, Placement, Rotation, Span, StackKind, Text, Vertical,
};

/// 抽出対象の 1 つの文字要素。
#[derive(Clone, Debug)]
pub(crate) struct TextItem {
    pub element_index: usize,
    pub element_id: String,
    pub source: Ref,
    pub content: String,
    /// セル帰属の基準点（アンカー点、または Between の中点）
    pub anchor: [f64; 2],
    /// 明示的な幾何範囲（`Between` の 2 点、`FormattedText` の枠幅・枠高、同一空間の文字高から決まる範囲）
    pub explicit_span: Option<Bbox>,
    /// 同一空間の文字高（複数行文字の行まとめに使う）
    pub height: Option<f64>,
}

/// セル文字を割り当てた後の罫線表と、表題欄判定に使う枠との位置情報。
#[derive(Clone, Debug)]
pub(crate) struct RuledTableWithMeta {
    pub table: ExtractedTable,
    /// 外枠から切り出した角・辺の表題欄候補であるか
    pub frame_anchor: Option<TitleBlockAnchor>,
}

/// 書式付き文字の区間列から素の文字列を組み立てる。
pub(crate) fn plain_text_from_spans(content: &str, spans: &[Span]) -> String {
    if spans.is_empty() {
        return content.to_owned();
    }
    let mut out = String::new();
    for span in spans {
        match &span.piece {
            Piece::Text(text) => out.push_str(text),
            Piece::Paragraph | Piece::Column | Piece::Below => out.push('\n'),
            Piece::Stack { upper, lower, kind } => {
                out.push_str(upper);
                match kind {
                    StackKind::Horizontal | StackKind::Diagonal => out.push('/'),
                    StackKind::Tolerance => out.push(' '),
                }
                out.push_str(lower);
            }
            Piece::Measurement => out.push_str("<>"),
            Piece::Unparsed(_) => {}
        }
    }
    if out.is_empty() && !content.is_empty() {
        content.to_owned()
    } else {
        out
    }
}

/// 1 行文字（[`Text`]）を集める。
#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_text<P: PlanarPoint>(
    text: &Text<P>,
    element_index: usize,
    element_id: &str,
    source: &Ref,
    region: Option<Bbox>,
    out: &mut Vec<TextItem>,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    cx.check(Kind::Work, 4)?;
    cx.check(
        Kind::DecodedBytes,
        (text.content.len() as u64).saturating_add(128),
    )?;
    if !text.rotation.is_finite() {
        issues.push(ExtractIssue {
            element_id: element_id.to_owned(),
            reason: IssueReason::InvalidGeometry,
            source: source.clone(),
            bbox: None,
        });
        return Ok(());
    }
    let (anchor, explicit_span, height) = match text.placement {
        Placement::Anchor {
            point,
            horizontal: _,
            vertical,
        } => {
            let [x, y] = point.xy();
            if !(x.is_finite() && y.is_finite()) {
                issues.push(ExtractIssue {
                    element_id: element_id.to_owned(),
                    reason: IssueReason::InvalidGeometry,
                    source: source.clone(),
                    bbox: None,
                });
                return Ok(());
            }
            let h = point
                .same_space_length(text.height.value)
                .filter(|v| v.is_finite() && *v > 0.0);
            let span = h.and_then(|h| anchor_vertical_span([x, y], h, vertical, text.rotation));
            ([positive_zero(x), positive_zero(y)], span, h)
        }
        Placement::Between { first, second, .. } => {
            let a = first.xy();
            let b = second.xy();
            if !(a[0].is_finite() && a[1].is_finite() && b[0].is_finite() && b[1].is_finite()) {
                issues.push(ExtractIssue {
                    element_id: element_id.to_owned(),
                    reason: IssueReason::InvalidGeometry,
                    source: source.clone(),
                    bbox: None,
                });
                return Ok(());
            }
            let mid = [
                positive_zero((a[0] + b[0]) / 2.0),
                positive_zero((a[1] + b[1]) / 2.0),
            ];
            let h = first
                .same_space_length(text.height.value)
                .filter(|v| v.is_finite() && *v > 0.0);
            let mut span = Bbox::from_segment(a, b);
            if let (Some(h), Some(base_box)) = (h, span) {
                let dx = b[0] - a[0];
                let dy = b[1] - a[1];
                let len = libm::hypot(dx, dy);
                if len > 0.0 && len.is_finite() {
                    let up = [-dy / len * h, dx / len * h];
                    if let Some(top_box) = Bbox::from_segment(
                        [a[0] + up[0], a[1] + up[1]],
                        [b[0] + up[0], b[1] + up[1]],
                    ) {
                        span = Some(base_box.union(&top_box));
                    }
                }
            }
            (mid, span, h)
        }
    };

    let check_box = explicit_span.or_else(|| Bbox::from_point(anchor[0], anchor[1]));
    if let (Some(region), Some(tb)) = (region, check_box)
        && !tb.overlaps(&region)
    {
        return Ok(());
    }

    out.push(TextItem {
        element_index,
        element_id: element_id.to_owned(),
        source: source.clone(),
        content: text.content.clone(),
        anchor,
        explicit_span,
        height,
    });
    Ok(())
}

/// 書式付き文字（[`FormattedText`]）を集める。
#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_formatted<P: PlanarPoint>(
    text: &FormattedText<P>,
    element_index: usize,
    element_id: &str,
    source: &Ref,
    region: Option<Bbox>,
    out: &mut Vec<TextItem>,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    let plain = plain_text_from_spans(&text.content, &text.spans);
    cx.check(Kind::Work, 4)?;
    cx.check(Kind::DecodedBytes, (plain.len() as u64).saturating_add(128))?;
    let [x, y] = text.point.xy();
    if !(x.is_finite() && y.is_finite()) {
        issues.push(ExtractIssue {
            element_id: element_id.to_owned(),
            reason: IssueReason::InvalidGeometry,
            source: source.clone(),
            bbox: None,
        });
        return Ok(());
    }
    let angle = match text.rotation {
        Rotation::Angle(deg) => {
            if !deg.is_finite() {
                issues.push(ExtractIssue {
                    element_id: element_id.to_owned(),
                    reason: IssueReason::InvalidGeometry,
                    source: source.clone(),
                    bbox: None,
                });
                return Ok(());
            }
            deg
        }
        Rotation::Direction([dx, dy]) => {
            if !(dx.is_finite() && dy.is_finite()) || (dx == 0.0 && dy == 0.0) {
                0.0
            } else {
                libm::atan2(dy, dx).to_degrees()
            }
        }
    };
    let h = text
        .point
        .same_space_length(text.height.value)
        .filter(|v| v.is_finite() && *v > 0.0);
    let frame_w = text
        .width
        .and_then(|w| text.point.same_space_length(w))
        .filter(|v| v.is_finite() && *v > 0.0);
    let frame_h = text
        .frame_height
        .and_then(|fh| text.point.same_space_length(fh))
        .filter(|v| v.is_finite() && *v > 0.0)
        .or(h);

    let explicit_span = match (frame_w, frame_h) {
        (Some(w), Some(fh)) => {
            formatted_frame_bbox([x, y], w, fh, text.horizontal, text.vertical, angle)
        }
        (Some(w), None) => {
            formatted_frame_bbox([x, y], w, 0.0, text.horizontal, text.vertical, angle)
        }
        (None, Some(fh)) => anchor_vertical_span([x, y], fh, text.vertical, angle),
        (None, None) => None,
    };

    let anchor = [positive_zero(x), positive_zero(y)];
    let check_box = explicit_span.or_else(|| Bbox::from_point(anchor[0], anchor[1]));
    if let (Some(region), Some(tb)) = (region, check_box)
        && !tb.overlaps(&region)
    {
        return Ok(());
    }

    out.push(TextItem {
        element_index,
        element_id: element_id.to_owned(),
        source: source.clone(),
        content: plain,
        anchor,
        explicit_span,
        height: h,
    });
    Ok(())
}

/// 文字の明示的な垂直スパン（回転あり）の軸平行バウンディングボックス。
fn anchor_vertical_span(
    point: [f64; 2],
    height: f64,
    vertical: Vertical,
    rotation_deg: f64,
) -> Option<Bbox> {
    let rad = rotation_deg.to_radians();
    // 文字の上向きベクトル (-sin θ, cos θ)
    let up_x = -libm::sin(rad);
    let up_y = libm::cos(rad);
    let (lo, hi) = match vertical {
        Vertical::Baseline | Vertical::Bottom => (0.0, height),
        Vertical::Middle => (-height / 2.0, height / 2.0),
        Vertical::Top => (-height, 0.0),
    };
    let p0 = [point[0] + up_x * lo, point[1] + up_y * lo];
    let p1 = [point[0] + up_x * hi, point[1] + up_y * hi];
    Bbox::from_segment(p0, p1)
}

/// `FormattedText` の明示的な枠（幅・高さ・位置合わせ・回転）の軸平行バウンディングボックス。
fn formatted_frame_bbox(
    point: [f64; 2],
    width: f64,
    height: f64,
    horizontal: Horizontal,
    vertical: Vertical,
    rotation_deg: f64,
) -> Option<Bbox> {
    let rad = rotation_deg.to_radians();
    let (c, s) = (libm::cos(rad), libm::sin(rad));
    let (x0, x1) = match horizontal {
        Horizontal::Left => (0.0, width),
        Horizontal::Center | Horizontal::Middle => (-width / 2.0, width / 2.0),
        Horizontal::Right => (-width, 0.0),
    };
    let (y0, y1) = match vertical {
        Vertical::Baseline | Vertical::Bottom => (0.0, height),
        Vertical::Middle => (-height / 2.0, height / 2.0),
        Vertical::Top => (-height, 0.0),
    };
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for (lx, ly) in corners {
        let wx = point[0] + lx * c - ly * s;
        let wy = point[1] + lx * s + ly * c;
        if !(wx.is_finite() && wy.is_finite()) {
            return None;
        }
        min_x = min_x.min(wx);
        min_y = min_y.min(wy);
        max_x = max_x.max(wx);
        max_y = max_y.max(wy);
    }
    Bbox::new(min_x, min_y, max_x, max_y)
}

/// 検出した罫線格子に文字を割り当て、境界跨ぎ・枠外文字を診断する。
#[allow(clippy::too_many_arguments)]
pub(crate) fn assign_texts_to_tables(
    grids: Vec<DetectedGrid>,
    texts: &[TextItem],
    grid: Option<Grid>,
    outer_frame: Option<Bbox>,
    sheet_frame: Option<Bbox>,
    region: Option<Bbox>,
    tolerance: f64,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<Vec<RuledTableWithMeta>, ExtractError> {
    let mut assigned_text = vec![false; texts.len()];
    let mut boundary_flagged = vec![false; texts.len()];
    let mut out_tables: Vec<RuledTableWithMeta> = Vec::new();
    out_tables
        .try_reserve(grids.len())
        .map_err(|_| ExtractError::Allocation)?;

    for detected in grids {
        cx.check(Kind::Work, (detected.cells.len() as u64).saturating_add(4))?;
        let mut cell_texts: Vec<Vec<usize>> = vec![Vec::new(); detected.cells.len()];

        for (t_idx, item) in texts.iter().enumerate() {
            cx.check(Kind::Work, 1)?;
            // まず大まかなテーブル範囲との重なりを確かめる
            let item_box = item.explicit_span.unwrap_or_else(|| Bbox {
                min_x: item.anchor[0],
                min_y: item.anchor[1],
                max_x: item.anchor[0],
                max_y: item.anchor[1],
            });
            let expanded_table = Bbox {
                min_x: detected.bbox.min_x - tolerance,
                min_y: detected.bbox.min_y - tolerance,
                max_x: detected.bbox.max_x + tolerance,
                max_y: detected.bbox.max_y + tolerance,
            };
            if !item_box.overlaps(&expanded_table) {
                continue;
            }

            // 整数格子に写してセル境界との関係を厳密に判定する
            let Some(g) = grid else {
                continue;
            };
            let Ok(snapped_anchor) = g.snap(item.anchor) else {
                issues.push(ExtractIssue {
                    element_id: item.element_id.clone(),
                    reason: IssueReason::InvalidGeometry,
                    source: item.source.clone(),
                    bbox: Some(item_box),
                });
                continue;
            };
            let [ax, ay] = snapped_anchor.point.coordinates();

            // アンカーが表の外にあるのに明示的スパンだけ表境界を跨ぐケース
            let anchor_in_table = ax >= detected.grid_min_x - TOL_STEPS
                && ax <= detected.grid_max_x + TOL_STEPS
                && ay >= detected.grid_min_y - TOL_STEPS
                && ay <= detected.grid_max_y + TOL_STEPS;
            if !anchor_in_table {
                // 明示的な文字範囲が表の内部へ tolerance を超えて食い込んでいる場合は境界跨ぎ
                if item_box.overlaps_interior(&detected.bbox, tolerance) {
                    if let Some(flag) = boundary_flagged.get_mut(t_idx) {
                        *flag = true;
                    }
                    issues.push(ExtractIssue {
                        element_id: item.element_id.clone(),
                        reason: IssueReason::TextCrossingBoundary,
                        source: item.source.clone(),
                        bbox: Some(item_box),
                    });
                }
                continue;
            }

            // どのセルに入るかを調べる
            let mut strictly_inside: Option<usize> = None;
            let mut on_boundary = false;
            for (c_idx, cell) in detected.cells.iter().enumerate() {
                cx.check(Kind::Work, 1)?;
                let in_x = ax >= cell.x0 - TOL_STEPS && ax <= cell.x1 + TOL_STEPS;
                let in_y = ay >= cell.y0 - TOL_STEPS && ay <= cell.y1 + TOL_STEPS;
                if !(in_x && in_y) {
                    continue;
                }
                let strict_x = ax > cell.x0 + TOL_STEPS && ax < cell.x1 - TOL_STEPS;
                let strict_y = ay > cell.y0 + TOL_STEPS && ay < cell.y1 - TOL_STEPS;
                if strict_x && strict_y {
                    strictly_inside = Some(c_idx);
                    break;
                }
                on_boundary = true;
            }

            if on_boundary && strictly_inside.is_none() {
                if let Some(flag) = boundary_flagged.get_mut(t_idx) {
                    *flag = true;
                }
                issues.push(ExtractIssue {
                    element_id: item.element_id.clone(),
                    reason: IssueReason::TextCrossingBoundary,
                    source: item.source.clone(),
                    bbox: Some(item_box),
                });
                continue;
            }

            let Some(c_idx) = strictly_inside else {
                continue;
            };
            let Some(cell) = detected.cells.get(c_idx) else {
                continue;
            };

            // 明示的な文字範囲（Between・FormattedText 枠・Text の縦方向高さ）がセル壁を跨ぐか検査
            if let Some(span) = item.explicit_span
                && span_crosses_cell(span, cell.bbox, tolerance)
            {
                if let Some(flag) = boundary_flagged.get_mut(t_idx) {
                    *flag = true;
                }
                issues.push(ExtractIssue {
                    element_id: item.element_id.clone(),
                    reason: IssueReason::TextCrossingBoundary,
                    source: item.source.clone(),
                    bbox: Some(span),
                });
                continue;
            }

            if let Some(slot) = cell_texts.get_mut(c_idx) {
                slot.push(t_idx);
            }
            if let Some(flag) = assigned_text.get_mut(t_idx) {
                *flag = true;
            }
        }

        // 各セルの文字を左上→右下の決定順で結合し、ExtractedTableCell を組み立てる
        let mut all_element_ids: Vec<String> = Vec::new();
        let mut all_sources: Vec<Ref> = Vec::new();
        let mut extracted_cells: Vec<ExtractedTableCell> = Vec::new();
        extracted_cells
            .try_reserve(detected.cells.len())
            .map_err(|_| ExtractError::Allocation)?;

        for (c_idx, cell) in detected.cells.into_iter().enumerate() {
            cx.check(Kind::Elements, 1)?;
            cx.check(Kind::Work, 2)?;
            let indices = cell_texts.get_mut(c_idx);
            let (cell_text, text_ids, text_sources) = match indices {
                Some(indices) if !indices.is_empty() => {
                    sort_cell_texts(indices, texts, tolerance, cx)?;
                    join_cell_texts(indices, texts, tolerance, cx)?
                }
                _ => (String::new(), Vec::new(), Vec::new()),
            };

            let border_ids = dedup_strings(cell.border_element_ids);
            all_element_ids.extend(border_ids.iter().cloned());
            all_element_ids.extend(text_ids.iter().cloned());

            let mut combined_sources = cell.border_sources;
            combined_sources.extend(text_sources);
            let sources = dedup_sources(combined_sources);
            all_sources.extend(sources.iter().cloned());

            extracted_cells.push(ExtractedTableCell {
                row: cell.row,
                column: cell.column,
                row_span: cell.row_span,
                col_span: cell.col_span,
                text: cell_text,
                symbol: None,
                bbox: cell.bbox,
                text_element_ids: text_ids,
                border_element_ids: border_ids,
                sources,
            });
        }

        out_tables.push(RuledTableWithMeta {
            table: ExtractedTable {
                kind: ExtractedTableKind::Ruled,
                id: None,
                rows: detected.rows,
                columns: detected.columns,
                bbox: detected.bbox,
                cells: extracted_cells,
                element_ids: dedup_strings(all_element_ids),
                sources: dedup_sources(all_sources),
            },
            frame_anchor: detected.frame_anchor,
        });
    }

    // 枠外文字の診断
    check_out_of_frame_texts(
        texts,
        &assigned_text,
        &boundary_flagged,
        &out_tables,
        outer_frame,
        sheet_frame,
        region,
        tolerance,
        issues,
        cx,
    )?;

    Ok(out_tables)
}

/// 明示的な文字範囲がセル境界を許容差より大きく跨いでいるか。
fn span_crosses_cell(span: Bbox, cell: Bbox, tolerance: f64) -> bool {
    span.min_x < cell.min_x - tolerance
        || span.max_x > cell.max_x + tolerance
        || span.min_y < cell.min_y - tolerance
        || span.max_y > cell.max_y + tolerance
}

fn line_merge_tolerance(a: &TextItem, b: &TextItem, tolerance: f64) -> f64 {
    let h = match (a.height, b.height) {
        (Some(ha), Some(hb)) => ha.min(hb) * 0.5,
        (Some(h), None) | (None, Some(h)) => h * 0.5,
        (None, None) => 0.0,
    };
    tolerance.max(h)
}

fn sort_cell_texts(
    indices: &mut [usize],
    texts: &[TextItem],
    tolerance: f64,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    let n = indices.len() as u64;
    if n <= 1 {
        return Ok(());
    }
    let log = u64::from(indices.len().ilog2()) + 1;
    cx.check(Kind::Work, n.saturating_mul(log))?;
    // まず Y 降順、X 昇順、ID 昇順で並べ、同じ行（高さの半分以内）の隣接要素だけ X 昇順にそろえる
    indices.sort_by(|&ia, &ib| match (texts.get(ia), texts.get(ib)) {
        (Some(a), Some(b)) => b.anchor[1]
            .total_cmp(&a.anchor[1])
            .then_with(|| a.anchor[0].total_cmp(&b.anchor[0]))
            .then_with(|| a.element_id.cmp(&b.element_id))
            .then_with(|| a.element_index.cmp(&b.element_index)),
        _ => Ordering::Equal,
    });
    // 同じ行にまとまる区間ごとに X 昇順へ整列する
    let mut start = 0;
    while start < indices.len() {
        let Some(&first_idx) = indices.get(start) else {
            break;
        };
        let Some(first) = texts.get(first_idx) else {
            start += 1;
            continue;
        };
        let mut end = start + 1;
        while end < indices.len() {
            let Some(&next_idx) = indices.get(end) else {
                break;
            };
            let Some(next) = texts.get(next_idx) else {
                break;
            };
            let line_tol = line_merge_tolerance(first, next, tolerance);
            if (first.anchor[1] - next.anchor[1]).abs() <= line_tol {
                end += 1;
            } else {
                break;
            }
        }
        if end - start > 1
            && let Some(slice) = indices.get_mut(start..end)
        {
            slice.sort_by(|&ia, &ib| match (texts.get(ia), texts.get(ib)) {
                (Some(a), Some(b)) => a.anchor[0]
                    .total_cmp(&b.anchor[0])
                    .then_with(|| b.anchor[1].total_cmp(&a.anchor[1]))
                    .then_with(|| a.element_id.cmp(&b.element_id)),
                _ => Ordering::Equal,
            });
        }
        start = end;
    }
    Ok(())
}

fn join_cell_texts(
    indices: &[usize],
    texts: &[TextItem],
    tolerance: f64,
    cx: &mut Cx<'_>,
) -> Result<(String, Vec<String>, Vec<Ref>), ExtractError> {
    let mut combined = String::new();
    let mut ids = Vec::new();
    let mut sources = Vec::new();
    let mut prev: Option<&TextItem> = None;
    for &idx in indices {
        cx.check(Kind::Work, 1)?;
        let Some(item) = texts.get(idx) else {
            continue;
        };
        cx.check(
            Kind::DecodedBytes,
            (item.content.len() as u64).saturating_add(16),
        )?;
        if let Some(p) = prev {
            let line_tol = line_merge_tolerance(p, item, tolerance);
            if (p.anchor[1] - item.anchor[1]).abs() <= line_tol {
                if !combined.is_empty()
                    && !combined.ends_with(' ')
                    && !item.content.starts_with(' ')
                {
                    combined.push(' ');
                }
            } else {
                combined.push('\n');
            }
        }
        combined.push_str(&item.content);
        ids.push(item.element_id.clone());
        sources.push(item.source.clone());
        prev = Some(item);
    }
    Ok((combined, ids, sources))
}

#[allow(clippy::too_many_arguments)]
fn check_out_of_frame_texts(
    texts: &[TextItem],
    assigned: &[bool],
    boundary_flagged: &[bool],
    tables: &[RuledTableWithMeta],
    outer_frame: Option<Bbox>,
    sheet_frame: Option<Bbox>,
    region: Option<Bbox>,
    tolerance: f64,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    let reference_frame = outer_frame.or(sheet_frame);
    // 表の近傍 margin 判定用に各表の代表的な行高を求める
    let mut table_margins: Vec<(Bbox, f64)> = Vec::new();
    for rt in tables {
        cx.check(Kind::Work, 1)?;
        let rows = f64::from(rt.table.rows.max(1));
        let avg_row_h = rt.table.bbox.height() / rows;
        let margin = avg_row_h.max(tolerance * 2.0);
        table_margins.push((rt.table.bbox, margin));
    }

    for (idx, item) in texts.iter().enumerate() {
        cx.check(Kind::Work, 1)?;
        if assigned.get(idx).copied().unwrap_or(false)
            || boundary_flagged.get(idx).copied().unwrap_or(false)
        {
            continue;
        }
        let item_box = item.explicit_span.unwrap_or(Bbox {
            min_x: item.anchor[0],
            min_y: item.anchor[1],
            max_x: item.anchor[0],
            max_y: item.anchor[1],
        });
        let outside_sheet_or_outer = reference_frame
            .is_some_and(|frame| !frame.contains_point(item.anchor[0], item.anchor[1], tolerance));
        let unassigned_in_region = region.is_some() && !tables.is_empty();
        let near_table_outside = table_margins.iter().any(|&(tb, margin)| {
            !tb.contains_point(item.anchor[0], item.anchor[1], tolerance)
                && tb.contains_point(item.anchor[0], item.anchor[1], margin)
        });
        if outside_sheet_or_outer || unassigned_in_region || near_table_outside {
            issues.push(ExtractIssue {
                element_id: item.element_id.clone(),
                reason: IssueReason::TextOutsideFrame,
                source: item.source.clone(),
                bbox: Some(item_box),
            });
        }
    }
    Ok(())
}
