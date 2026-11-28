//! 表題欄の抽出（SXF 明示的属性・記号属性 `ATTRIB`・外枠/罫線/文字からの幾何抽出）。

use zumen_base::{Cx, Kind, Ref};

use super::text::{RuledTableWithMeta, plain_text_from_spans};
use super::{
    Bbox, ExtractError, ExtractIssue, ExtractedTable, ExtractedTableCell, ExtractedTitleBlock,
    ExtractedTitleBlockItem, ExtractedTitleBlockKind, IssueReason, PlanarPoint, TitleBlockAnchor,
    dedup_sources, dedup_strings,
};
use crate::{Drawing2D, Placement, Symbol, Target};

/// 罫線格子が表題欄かどうか、および項目名セルかどうかを判定する既知の見出し語彙（日本語・英語）。
/// 項目名や値を翻訳せず、幾何抽出時の見出し候補の識別にだけ使う。
const TITLE_LABEL_CUES: &[&str] = &[
    "事業名",
    "工事名",
    "工事名称",
    "件名",
    "契約区分",
    "図面名",
    "図面名称",
    "図名",
    "図面番号",
    "図番",
    "図面種別",
    "尺度",
    "縮尺",
    "作成年",
    "作成月",
    "作成日",
    "作成年月",
    "作成年月日",
    "年月日",
    "日付",
    "受注会社名",
    "受注者",
    "受注者名",
    "発注事業者名",
    "発注者",
    "発注者名",
    "発注機関",
    "設計",
    "設計者",
    "製図",
    "製図者",
    "照査",
    "検図",
    "承認",
    "担当",
    "会社名",
    "施工",
    "施工者",
    "番号",
    "整理番号",
    "TITLE",
    "DRAWINGTITLE",
    "DRAWINGNAME",
    "DWGNO",
    "DRAWINGNO",
    "DRAWINGNUMBER",
    "SCALE",
    "DATE",
    "SHEET",
    "SHEETNO",
    "PROJECT",
    "PROJECTNAME",
    "CLIENT",
    "CONTRACTOR",
    "DRAWN",
    "DRAWNBY",
    "CHECKED",
    "CHECKEDBY",
    "APPROVED",
    "APPROVEDBY",
    "REV",
    "REVISION",
];

/// SXF の明示的な `Drawing2D::title_blocks` を抽出する。
pub(crate) fn collect_sxf_title_blocks(
    drawing: &Drawing2D,
    out: &mut Vec<ExtractedTitleBlock>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    for tb in &drawing.title_blocks {
        cx.check(Kind::Work, 4)?;
        cx.check(Kind::Elements, tb.items.len() as u64)?;
        let mut items = Vec::new();
        items
            .try_reserve(tb.items.len())
            .map_err(|_| ExtractError::Allocation)?;
        let mut all_ids = Vec::new();
        for item in &tb.items {
            cx.check(Kind::Work, 2)?;
            cx.check(
                Kind::DecodedBytes,
                (item.name.len() as u64)
                    .saturating_add(item.value.len() as u64)
                    .saturating_add(64),
            )?;
            let mut value_ids = Vec::new();
            for target in &item.display {
                if let Target::Element(id) = target {
                    value_ids.push(id.clone());
                    all_ids.push(id.clone());
                }
            }
            items.push(ExtractedTitleBlockItem {
                key: item.key.as_deref().map(str::to_owned),
                label: item.name.clone(),
                prompt: None,
                value: item.value.clone(),
                hidden: false,
                bbox: None,
                label_element_ids: Vec::new(),
                value_element_ids: value_ids,
                sources: vec![tb.source.clone()],
            });
        }
        out.push(ExtractedTitleBlock {
            kind: ExtractedTitleBlockKind::SxfAttribute,
            id: None,
            symbol_name: None,
            table_index: None,
            anchor: None,
            bbox: None,
            items,
            element_ids: dedup_strings(all_ids),
            sources: vec![tb.source.clone()],
        });
    }
    Ok(())
}

/// 記号配置が持つ明示的な属性（`ATTRIB`）から表題欄を抽出する。
#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_symbol_title_block<P: PlanarPoint>(
    drawing: &Drawing2D,
    symbol: &Symbol<P>,
    element_id: &str,
    source: &Ref,
    region: Option<Bbox>,
    out: &mut Vec<ExtractedTitleBlock>,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    cx.check(Kind::Work, 4)?;
    let [sx, sy] = symbol.position.xy();
    let mut block_bbox = Bbox::from_point(sx, sy);

    // 対応する記号定義から属性定義（ATTDEF）の prompt を引く
    let definition = drawing.symbol(&symbol.key);
    let mut items = Vec::new();
    items
        .try_reserve(symbol.attributes.len())
        .map_err(|_| ExtractError::Allocation)?;
    let mut all_sources = vec![source.clone()];

    for attr in &symbol.attributes {
        cx.check(Kind::Elements, 1)?;
        cx.check(Kind::Work, 2)?;
        let value = match &attr.formatted {
            Some(ft) => plain_text_from_spans(&ft.content, &ft.spans),
            None => attr.text.content.clone(),
        };
        cx.check(
            Kind::DecodedBytes,
            (attr.tag.len() as u64)
                .saturating_add(value.len() as u64)
                .saturating_add(64),
        )?;

        let attr_bbox = match attr.text.placement {
            Placement::Anchor { point, .. } => {
                let [ax, ay] = point.xy();
                Bbox::from_point(ax, ay)
            }
            Placement::Between { first, second, .. } => Bbox::from_segment(first.xy(), second.xy()),
        };
        if let Some(ab) = attr_bbox {
            block_bbox = Some(match block_bbox {
                Some(b) => b.union(&ab),
                None => ab,
            });
        } else {
            issues.push(ExtractIssue {
                element_id: element_id.to_owned(),
                reason: IssueReason::InvalidGeometry,
                source: attr.source.clone(),
                bbox: None,
            });
        }

        let prompt = definition.and_then(|def| {
            def.attributes
                .iter()
                .find(|d| d.attribute.tag == attr.tag)
                .or_else(|| {
                    (symbol.key.namespace == "dxf.block").then(|| {
                        def.attributes
                            .iter()
                            .find(|d| d.attribute.tag.eq_ignore_ascii_case(&attr.tag))
                    })?
                })
                .map(|d| d.prompt.clone())
                .filter(|p| !p.is_empty())
        });

        let attr_source = if attr.source == Ref::default() {
            source.clone()
        } else {
            attr.source.clone()
        };
        all_sources.push(attr_source.clone());

        items.push(ExtractedTitleBlockItem {
            key: None,
            label: attr.tag.clone(),
            prompt,
            value,
            hidden: attr.hidden,
            bbox: attr_bbox,
            label_element_ids: vec![element_id.to_owned()],
            value_element_ids: vec![element_id.to_owned()],
            sources: vec![attr_source],
        });
    }

    if let (Some(region), Some(bb)) = (region, block_bbox)
        && !bb.overlaps(&region)
    {
        return Ok(());
    }

    out.push(ExtractedTitleBlock {
        kind: ExtractedTitleBlockKind::SymbolAttribute,
        id: Some(element_id.to_owned()),
        symbol_name: Some(symbol.key.name.clone()),
        table_index: None,
        anchor: None,
        bbox: block_bbox,
        items,
        element_ids: vec![element_id.to_owned()],
        sources: dedup_sources(all_sources),
    });
    Ok(())
}

/// 罫線格子と用紙枠・外枠の位置関係および文字から表題欄の項目・値候補を抽出する。
#[allow(clippy::too_many_arguments)]
pub(crate) fn extract_ruled_title_blocks(
    ruled_tables: &[RuledTableWithMeta],
    table_indices: &[Option<u32>],
    outer_frame: Option<Bbox>,
    sheet_frame: Option<Bbox>,
    tolerance: f64,
    out: &mut Vec<ExtractedTitleBlock>,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    let ref_frame = outer_frame.or(sheet_frame);

    for (idx, rt) in ruled_tables.iter().enumerate() {
        cx.check(Kind::Work, 4)?;
        let anchor = rt
            .frame_anchor
            .or_else(|| infer_frame_anchor(&rt.table.bbox, ref_frame, tolerance));
        let cue_count = count_title_label_cues(&rt.table);
        let is_title_block = anchor.is_some() || cue_count >= 2;
        if !is_title_block {
            continue;
        }

        let items = extract_items_from_ruled_table(&rt.table, issues, cx)?;
        let table_index = table_indices.get(idx).copied().flatten();
        out.push(ExtractedTitleBlock {
            kind: ExtractedTitleBlockKind::Ruled,
            id: None,
            symbol_name: None,
            table_index,
            anchor,
            bbox: Some(rt.table.bbox),
            items,
            element_ids: rt.table.element_ids.clone(),
            sources: rt.table.sources.clone(),
        });
    }
    Ok(())
}

/// 用紙枠・外枠の角・辺付近に収まる表題欄の位置関係を判定する。
fn infer_frame_anchor(
    table_bbox: &Bbox,
    frame: Option<Bbox>,
    tolerance: f64,
) -> Option<TitleBlockAnchor> {
    let frame = frame?;
    let fw = frame.width();
    let fh = frame.height();
    if !(fw > 0.0 && fh > 0.0) {
        return None;
    }
    // 枠の内側（許容差を含む）に収まること
    if table_bbox.min_x < frame.min_x - tolerance
        || table_bbox.max_x > frame.max_x + tolerance
        || table_bbox.min_y < frame.min_y - tolerance
        || table_bbox.max_y > frame.max_y + tolerance
    {
        return None;
    }
    let tw = table_bbox.width();
    let th = table_bbox.height();
    // ページ全体を覆う大きな表は表題欄とみなさない
    if tw > fw * 0.65 && th > fh * 0.35 {
        return None;
    }
    // 枠の端から余白（枠サイズの 15% 以下）に配置されているかを調べる
    let margin_x = (fw * 0.15).max(tolerance * 2.0);
    let margin_y = (fh * 0.15).max(tolerance * 2.0);
    let near_left = (table_bbox.min_x - frame.min_x).abs() <= margin_x;
    let near_right = (frame.max_x - table_bbox.max_x).abs() <= margin_x;
    let near_bottom = (table_bbox.min_y - frame.min_y).abs() <= margin_y;
    let near_top = (frame.max_y - table_bbox.max_y).abs() <= margin_y;

    match (near_top, near_bottom, near_left, near_right) {
        (false, true, false, true) => Some(TitleBlockAnchor::BottomRight),
        (false, true, true, false) => Some(TitleBlockAnchor::BottomLeft),
        (true, false, false, true) => Some(TitleBlockAnchor::TopRight),
        (true, false, true, false) => Some(TitleBlockAnchor::TopLeft),
        (false, true, true, true) => Some(TitleBlockAnchor::Bottom),
        (true, true, false, true) => Some(TitleBlockAnchor::Right),
        (true, false, true, true) => Some(TitleBlockAnchor::Top),
        (true, true, true, false) => Some(TitleBlockAnchor::Left),
        _ => None,
    }
}

fn normalize_cue(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        // U+FF1A は全角コロン
        if ch.is_whitespace() || matches!(ch, ':' | '\u{FF1A}' | '.' | '．' | '・' | '-' | '_') {
            continue;
        }
        for upper in ch.to_uppercase() {
            out.push(upper);
        }
    }
    out
}

fn is_title_label_cue(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return false;
    }
    let norm = normalize_cue(trimmed);
    if norm.is_empty() {
        return false;
    }
    if TITLE_LABEL_CUES.iter().any(|&cue| norm == cue) {
        return true;
    }
    // `図面番号: A-101` のようにセル内にコロン区切りがある場合の前半だけ確認
    if let Some((prefix, _)) = split_inline_label_value(trimmed) {
        let p_norm = normalize_cue(prefix);
        return TITLE_LABEL_CUES.iter().any(|&cue| p_norm == cue);
    }
    false
}

fn split_inline_label_value(text: &str) -> Option<(&str, &str)> {
    let (lhs, rhs) = text
        .split_once('\u{FF1A}')
        .or_else(|| text.split_once(':'))?;
    let lhs = lhs.trim();
    let rhs = rhs.trim();
    if lhs.is_empty() {
        None
    } else {
        Some((lhs, rhs))
    }
}

fn count_title_label_cues(table: &ExtractedTable) -> usize {
    table
        .cells
        .iter()
        .filter(|cell| is_title_label_cue(&cell.text))
        .count()
}

/// 罫線表のセル配置から表題欄の項目・値候補を取り出す。空欄を推測で埋めない。
fn extract_items_from_ruled_table(
    table: &ExtractedTable,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<Vec<ExtractedTitleBlockItem>, ExtractError> {
    let n = table.cells.len();
    let mut items: Vec<ExtractedTitleBlockItem> = Vec::new();
    let mut consumed = vec![false; n];

    // パターン A: 2 行構成（上段が見出し、下段が値）の横長表題欄
    if table.rows == 2 && table.columns >= 2 {
        let row0: Vec<usize> = (0..n)
            .filter(|&i| {
                table
                    .cells
                    .get(i)
                    .is_some_and(|c| c.row == 0 && c.row_span == 1)
            })
            .collect();
        let row0_cues = row0
            .iter()
            .filter(|&&i| {
                table
                    .cells
                    .get(i)
                    .is_some_and(|c| is_title_label_cue(&c.text))
            })
            .count();
        let row1_cues = (0..n)
            .filter(|&i| {
                table
                    .cells
                    .get(i)
                    .is_some_and(|c| c.row == 1 && is_title_label_cue(&c.text))
            })
            .count();
        let all_row0_have_aligned_row1 = !row0.is_empty()
            && row0.iter().all(|&i| {
                table
                    .cells
                    .get(i)
                    .is_some_and(|top| find_below_exact(table, top).is_some())
            });
        if all_row0_have_aligned_row1 && row0_cues >= 1 && row1_cues == 0 {
            for &top_i in &row0 {
                cx.check(Kind::Work, 2)?;
                let Some(top) = table.cells.get(top_i) else {
                    continue;
                };
                if top.text.trim().is_empty() {
                    continue;
                }
                if let Some(bot_i) = find_below_exact(table, top)
                    && let Some(bot) = table.cells.get(bot_i)
                {
                    if let Some(slot) = consumed.get_mut(top_i) {
                        *slot = true;
                    }
                    if let Some(slot) = consumed.get_mut(bot_i) {
                        *slot = true;
                    }
                    items.push(make_pair_item(top, bot, cx)?);
                }
            }
            return Ok(items);
        }
    }

    // パターン B: 左→右の `[項目名 | 値]` 対、上下の `[項目名] / [値]` 対、またはセル内 `項目名: 値`
    for i in 0..n {
        cx.check(Kind::Work, 2)?;
        if consumed.get(i).copied().unwrap_or(true) {
            continue;
        }
        let Some(cell) = table.cells.get(i) else {
            continue;
        };
        let trimmed = cell.text.trim();
        if trimmed.is_empty() {
            continue;
        }

        // 1. セル内に `ラベル: 値` が直接書かれている場合
        if let Some((lhs, rhs)) = split_inline_label_value(trimmed)
            && is_title_label_cue(lhs)
        {
            if let Some(slot) = consumed.get_mut(i) {
                *slot = true;
            }
            cx.check(Kind::Elements, 1)?;
            cx.check(
                Kind::DecodedBytes,
                (lhs.len() as u64)
                    .saturating_add(rhs.len() as u64)
                    .saturating_add(64),
            )?;
            items.push(ExtractedTitleBlockItem {
                key: None,
                label: lhs.to_owned(),
                prompt: None,
                value: rhs.to_owned(),
                hidden: false,
                bbox: Some(cell.bbox),
                label_element_ids: cell.text_element_ids.clone(),
                value_element_ids: cell.text_element_ids.clone(),
                sources: cell.sources.clone(),
            });
            continue;
        }

        let cell_is_cue = is_title_label_cue(trimmed);

        // 2. 右隣に同じ行スパンで揃うセルがあるか
        if let Some(right_i) = find_right_exact(table, cell)
            && !consumed.get(right_i).copied().unwrap_or(true)
            && let Some(right) = table.cells.get(right_i)
        {
            let right_is_cue = is_title_label_cue(&right.text);
            let pair_column = table.columns.is_multiple_of(2) && cell.column.is_multiple_of(2);
            if (cell_is_cue || pair_column) && !right_is_cue {
                if let Some(slot) = consumed.get_mut(i) {
                    *slot = true;
                }
                if let Some(slot) = consumed.get_mut(right_i) {
                    *slot = true;
                }
                items.push(make_pair_item(cell, right, cx)?);
                continue;
            }
        } else if cell_is_cue {
            // 右隣に同じ行スパンではない複数セルが接している（例: 1 行ラベルに対して右が 2 行結合など）なら曖昧として診断
            let right_col = cell.column.saturating_add(cell.col_span);
            let partial_right = table.cells.iter().any(|other| {
                other.column == right_col
                    && other.row < cell.row.saturating_add(cell.row_span)
                    && other.row.saturating_add(other.row_span) > cell.row
                    && (other.row != cell.row || other.row_span != cell.row_span)
            });
            let has_below_value = find_below_exact(table, cell).is_some_and(|bi| {
                !consumed.get(bi).copied().unwrap_or(true)
                    && table
                        .cells
                        .get(bi)
                        .is_some_and(|b| !is_title_label_cue(&b.text))
            });
            if partial_right && !has_below_value {
                let elem_id = cell
                    .text_element_ids
                    .first()
                    .or_else(|| cell.border_element_ids.first())
                    .cloned()
                    .unwrap_or_default();
                let source = cell.sources.first().cloned().unwrap_or_default();
                issues.push(ExtractIssue {
                    element_id: elem_id,
                    reason: IssueReason::AmbiguousTitleItem,
                    source,
                    bbox: Some(cell.bbox),
                });
                if let Some(slot) = consumed.get_mut(i) {
                    *slot = true;
                }
                continue;
            }
        }

        // 3. 真下に同じ列スパンで揃うセルがあるか
        if cell_is_cue
            && let Some(below_i) = find_below_exact(table, cell)
            && !consumed.get(below_i).copied().unwrap_or(true)
            && let Some(below) = table.cells.get(below_i)
            && !is_title_label_cue(&below.text)
        {
            if let Some(slot) = consumed.get_mut(i) {
                *slot = true;
            }
            if let Some(slot) = consumed.get_mut(below_i) {
                *slot = true;
            }
            items.push(make_pair_item(cell, below, cx)?);
            continue;
        }

        // 4. 見出しセルだけで値セルが欠けている場合: 空文字列のまま返し、推測で埋めない
        if cell_is_cue {
            if let Some(slot) = consumed.get_mut(i) {
                *slot = true;
            }
            cx.check(Kind::Elements, 1)?;
            cx.check(
                Kind::DecodedBytes,
                (trimmed.len() as u64).saturating_add(64),
            )?;
            items.push(ExtractedTitleBlockItem {
                key: None,
                label: trimmed.to_owned(),
                prompt: None,
                value: String::new(),
                hidden: false,
                bbox: Some(cell.bbox),
                label_element_ids: cell.text_element_ids.clone(),
                value_element_ids: Vec::new(),
                sources: cell.sources.clone(),
            });
        }
    }

    Ok(items)
}

fn find_right_exact(table: &ExtractedTable, cell: &ExtractedTableCell) -> Option<usize> {
    let target_col = cell.column.saturating_add(cell.col_span);
    table.cells.iter().position(|other| {
        other.column == target_col && other.row == cell.row && other.row_span == cell.row_span
    })
}

fn find_below_exact(table: &ExtractedTable, cell: &ExtractedTableCell) -> Option<usize> {
    let target_row = cell.row.saturating_add(cell.row_span);
    table.cells.iter().position(|other| {
        other.row == target_row && other.column == cell.column && other.col_span == cell.col_span
    })
}

fn make_pair_item(
    label_cell: &ExtractedTableCell,
    value_cell: &ExtractedTableCell,
    cx: &mut Cx<'_>,
) -> Result<ExtractedTitleBlockItem, ExtractError> {
    let label = label_cell.text.trim().to_owned();
    let value = value_cell.text.trim().to_owned();
    cx.check(Kind::Elements, 1)?;
    cx.check(
        Kind::DecodedBytes,
        (label.len() as u64)
            .saturating_add(value.len() as u64)
            .saturating_add(96),
    )?;
    let mut sources = label_cell.sources.clone();
    sources.extend(value_cell.sources.iter().cloned());
    Ok(ExtractedTitleBlockItem {
        key: None,
        label,
        prompt: None,
        value,
        hidden: false,
        bbox: Some(label_cell.bbox.union(&value_cell.bbox)),
        label_element_ids: label_cell.text_element_ids.clone(),
        value_element_ids: value_cell.text_element_ids.clone(),
        sources: dedup_sources(sources),
    })
}
