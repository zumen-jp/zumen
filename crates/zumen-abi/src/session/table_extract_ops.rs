//! 指定した空間・用紙・範囲から罫線表・明示的な表・表題欄を構造化して抽出する op（#945）。

use zumen_base::{Cx, Diagnostic, Key, Kind, Ref, codes};
use zumen_drawing::table_extract::{
    self as core_extract, Bbox, DEFAULT_TOLERANCE, ExtractError, ExtractIssue, ExtractOptions,
    ExtractedTableKind as CoreTableKind, ExtractedTitleBlockKind as CoreTitleBlockKind,
    TitleBlockAnchor as CoreAnchor,
};

use super::*;
use crate::messages::{
    ByteRange, Extent, ExtractTablesRequest, ExtractTablesResult, ExtractedTable,
    ExtractedTableBlobs, ExtractedTableCell, ExtractedTableKind, ExtractedTitleBlock,
    ExtractedTitleBlockItem, ExtractedTitleBlockKind, Source, TableExtractTarget, TableFormat,
    TitleBlockAnchor,
};

impl Session {
    pub(super) fn extract_tables(
        &mut self,
        request: &ExtractTablesRequest,
        cx: &mut Cx<'_>,
    ) -> Result<ExtractTablesResult, Failed> {
        let tolerance = request.tolerance.unwrap_or(DEFAULT_TOLERANCE);
        if !tolerance.is_finite() || tolerance <= 0.0 || (tolerance / 4.0) == 0.0 {
            return Err(fail(cx, invalid_value("/tolerance")));
        }

        let region = match request.region.as_deref() {
            None => None,
            Some(&[min_x, min_y, max_x, max_y]) => match Bbox::new(min_x, min_y, max_x, max_y) {
                Some(bbox) => Some(bbox),
                None => return Err(fail(cx, invalid_value("/region"))),
            },
            Some(_) => return Err(fail(cx, invalid_value("/region"))),
        };

        let (include_tables, include_title_blocks) = match request.include.as_deref() {
            None => (true, true),
            Some([]) => return Err(fail(cx, invalid_value("/include"))),
            Some(list) => {
                let mut seen_tables = false;
                let mut seen_title_blocks = false;
                for item in list {
                    match item {
                        TableExtractTarget::Tables => {
                            if seen_tables {
                                return Err(fail(cx, invalid_value("/include")));
                            }
                            seen_tables = true;
                        }
                        TableExtractTarget::TitleBlocks => {
                            if seen_title_blocks {
                                return Err(fail(cx, invalid_value("/include")));
                            }
                            seen_title_blocks = true;
                        }
                    }
                }
                (seen_tables, seen_title_blocks)
            }
        };

        let (_, hash) = self.drawing_file(&request.doc, cx)?;
        cx.check(Kind::Work, 4).map_err(|stop| stopped(cx, stop))?;
        cx.check(Kind::DecodedBytes, 256)
            .map_err(|stop| stopped(cx, stop))?;
        let hash = hash.to_string();
        if request
            .expected_hash
            .as_ref()
            .is_some_and(|expected| expected != &hash)
        {
            return Err(fail(cx, invalid_value("/expected_hash")));
        }

        let (output, issues) = {
            let drawing = self.lift(&request.doc, cx)?;
            let Some((target, _, _)) = core_extract::resolve_place(&drawing, &request.from, cx)
                .map_err(|stop| stopped(cx, stop))?
            else {
                return Err(fail(cx, invalid_value("/from")));
            };
            let options = ExtractOptions {
                region,
                tolerance,
                include_tables,
                include_title_blocks,
            };
            let extracted = core_extract::extract(&drawing, target, &options, cx)
                .map_err(|error| map_extract_error(&request.from, error, cx))?;
            let issues = extracted.issues.clone();
            (extracted, issues)
        };

        let table_count = output.tables.len() as u64;
        let cell_count: u64 = output.tables.iter().map(|t| t.cells.len() as u64).sum();
        let title_block_count = output.title_blocks.len() as u64;
        let title_block_item_count: u64 = output
            .title_blocks
            .iter()
            .map(|tb| tb.items.len() as u64)
            .sum();

        cx.check(
            Kind::DecodedBytes,
            512 + table_count.saturating_mul(128)
                + cell_count.saturating_mul(128)
                + title_block_count.saturating_mul(128)
                + title_block_item_count.saturating_mul(128),
        )
        .map_err(|stop| stopped(cx, stop))?;
        cx.check(
            Kind::Work,
            1 + table_count + cell_count + title_block_count + title_block_item_count,
        )
        .map_err(|stop| stopped(cx, stop))?;

        let tables: Vec<ExtractedTable> = output
            .tables
            .into_iter()
            .map(|t| ExtractedTable {
                kind: match t.kind {
                    CoreTableKind::Explicit => ExtractedTableKind::Explicit,
                    CoreTableKind::Ruled => ExtractedTableKind::Ruled,
                },
                id: t.id,
                rows: u64::from(t.rows),
                columns: u64::from(t.columns),
                bbox: extent_of(t.bbox),
                cells: t
                    .cells
                    .into_iter()
                    .map(|c| ExtractedTableCell {
                        row: u64::from(c.row),
                        column: u64::from(c.column),
                        row_span: u64::from(c.row_span),
                        col_span: u64::from(c.col_span),
                        text: c.text,
                        symbol: c.symbol,
                        bbox: extent_of(c.bbox),
                        text_element_ids: c.text_element_ids,
                        border_element_ids: c.border_element_ids,
                        sources: c.sources.iter().map(source_of).collect(),
                    })
                    .collect(),
                element_ids: t.element_ids,
                sources: t.sources.iter().map(source_of).collect(),
            })
            .collect();

        let title_blocks: Vec<ExtractedTitleBlock> = output
            .title_blocks
            .into_iter()
            .map(|tb| ExtractedTitleBlock {
                kind: match tb.kind {
                    CoreTitleBlockKind::SxfAttribute => ExtractedTitleBlockKind::SxfAttribute,
                    CoreTitleBlockKind::SymbolAttribute => ExtractedTitleBlockKind::SymbolAttribute,
                    CoreTitleBlockKind::Ruled => ExtractedTitleBlockKind::Ruled,
                },
                id: tb.id,
                symbol_name: tb.symbol_name,
                table_index: tb.table_index.map(u64::from),
                anchor: tb.anchor.map(anchor_of),
                bbox: tb.bbox.map(extent_of),
                items: tb
                    .items
                    .into_iter()
                    .map(|item| ExtractedTitleBlockItem {
                        key: item.key,
                        label: item.label,
                        prompt: item.prompt,
                        value: item.value,
                        hidden: item.hidden.then_some(true),
                        bbox: item.bbox.map(extent_of),
                        label_element_ids: item.label_element_ids,
                        value_element_ids: item.value_element_ids,
                        sources: item.sources.iter().map(source_of).collect(),
                    })
                    .collect(),
                element_ids: tb.element_ids,
                sources: tb.sources.iter().map(source_of).collect(),
            })
            .collect();

        // 診断の予算を先に確かめ、失敗や中断時に部分診断を残さない
        for issue in &issues {
            let bytes = (issue.element_id.len() as u64).saturating_add(128);
            cx.check(Kind::Work, 4 + bytes.div_ceil(16))
                .map_err(|stop| stopped(cx, stop))?;
            cx.check(Kind::DecodedBytes, 256 + bytes)
                .map_err(|stop| stopped(cx, stop))?;
        }

        match request.format {
            None | Some(TableFormat::Json) => {
                report_issues(&issues, cx);
                Ok(ExtractTablesResult {
                    hash,
                    from: output.from,
                    unit: unit_of(output.unit),
                    tolerance: output.tolerance,
                    grid_spacing: output.grid_spacing,
                    outer_frame: output.outer_frame.map(extent_of),
                    table_count,
                    cell_count,
                    title_block_count,
                    title_block_item_count,
                    tables,
                    title_blocks,
                    table_blobs: None,
                })
            }
            Some(format @ (TableFormat::Arrow | TableFormat::Tsv)) => {
                let [t_tables, t_cells, t_items] =
                    crate::tabular::ops::extract_tables(&tables, &title_blocks, cx)
                        .map_err(|stop| stopped(cx, stop))?;
                // 3 表すべての符号化が成功してから blob を登録し、原子性を保つ
                let b_tables = prepare_table_blob(format, t_tables, cx)?;
                let b_cells = prepare_table_blob(format, t_cells, cx)?;
                let b_items = prepare_table_blob(format, t_items, cx)?;
                report_issues(&issues, cx);
                let tables_blob = self.push_table_blob(b_tables);
                let cells_blob = self.push_table_blob(b_cells);
                let items_blob = self.push_table_blob(b_items);
                Ok(ExtractTablesResult {
                    hash,
                    from: output.from,
                    unit: unit_of(output.unit),
                    tolerance: output.tolerance,
                    grid_spacing: output.grid_spacing,
                    outer_frame: output.outer_frame.map(extent_of),
                    table_count,
                    cell_count,
                    title_block_count,
                    title_block_item_count,
                    tables: Vec::new(),
                    title_blocks: Vec::new(),
                    table_blobs: Some(ExtractedTableBlobs {
                        tables: tables_blob,
                        cells: cells_blob,
                        title_block_items: items_blob,
                    }),
                })
            }
        }
    }
}

fn map_extract_error(from: &str, error: ExtractError, cx: &mut Cx<'_>) -> Failed {
    match error {
        ExtractError::Stopped(stop) => stopped(cx, stop),
        ExtractError::InvalidTolerance => fail(cx, invalid_value("/tolerance")),
        ExtractError::InvalidRegion => fail(cx, invalid_value("/region")),
        ExtractError::PlaceNotFound => fail(cx, invalid_value("/from")),
        ExtractError::NumericRange => fail(
            cx,
            Diagnostic::new(codes::DRAWING_TABLE_EXTRACT_FAILED)
                .with("id", from)
                .with("reason", zumen_base::Value::Key("numeric-range")),
        ),
        ExtractError::Allocation => fail(
            cx,
            Diagnostic::new(codes::DRAWING_TABLE_EXTRACT_FAILED)
                .with("id", from)
                .with("reason", zumen_base::Value::Key("allocation")),
        ),
        _ => fail(
            cx,
            Diagnostic::new(codes::DRAWING_TABLE_EXTRACT_FAILED)
                .with("id", from)
                .with("reason", zumen_base::Value::Key("unknown")),
        ),
    }
}

fn report_issues(issues: &[ExtractIssue], cx: &mut Cx<'_>) {
    for issue in issues {
        let mut diag = Diagnostic::new(codes::DRAWING_TABLE_EXTRACT_DROPPED)
            .with("id", issue.element_id.as_str())
            .with("reason", zumen_base::Value::Key(issue.reason.as_key()));
        if issue.source != Ref::default() {
            diag = diag.at(issue.source.clone());
        }
        cx.report(diag);
    }
}

fn extent_of(bbox: Bbox) -> Extent {
    Extent {
        min_x: bbox.min_x,
        min_y: bbox.min_y,
        max_x: bbox.max_x,
        max_y: bbox.max_y,
    }
}

fn anchor_of(anchor: CoreAnchor) -> TitleBlockAnchor {
    match anchor {
        CoreAnchor::BottomRight => TitleBlockAnchor::BottomRight,
        CoreAnchor::BottomLeft => TitleBlockAnchor::BottomLeft,
        CoreAnchor::TopRight => TitleBlockAnchor::TopRight,
        CoreAnchor::TopLeft => TitleBlockAnchor::TopLeft,
        CoreAnchor::Bottom => TitleBlockAnchor::Bottom,
        CoreAnchor::Right => TitleBlockAnchor::Right,
        CoreAnchor::Top => TitleBlockAnchor::Top,
        CoreAnchor::Left => TitleBlockAnchor::Left,
        CoreAnchor::Frame => TitleBlockAnchor::Frame,
    }
}

fn source_of(source: &Ref) -> Source {
    Source {
        record: source.record(),
        bytes: source.bytes().map(|range| ByteRange {
            start: range.start,
            end: range.end,
        }),
        handle: match source.key() {
            Some(Key::Handle(handle)) => Some(format!("{handle:X}")),
            _ => None,
        },
        instance: match source.key() {
            Some(Key::Instance(number)) => Some(number.to_string()),
            _ => None,
        },
    }
}

#[cfg(test)]
mod tests {
    use zumen_base::CancelToken;
    use zumen_json::Value;

    use crate::tabular::{ColumnData, Table, bit_is_set, ipc};
    use crate::{Session, Status};

    fn call(session: &mut Session, request: &str) -> (Status, Value) {
        let reply = session.call(request.as_bytes(), &CancelToken::new());
        let value = zumen_json::parse(&reply.response).unwrap();
        (reply.status, value)
    }

    fn ptr_str<'a>(value: &'a Value, pointer: &str) -> Option<&'a str> {
        match value.pointer(pointer) {
            Some(Value::String(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    fn ptr_u64(value: &Value, pointer: &str) -> u64 {
        match value.pointer(pointer) {
            Some(Value::Number(n)) => n.to_safe_integer().unwrap() as u64,
            other => panic!("expected integer at {pointer}, got {other:?}"),
        }
    }

    fn dxf_line(handle: &str, x0: f64, y0: f64, x1: f64, y1: f64) -> String {
        format!("0\nLINE\n5\n{handle}\n8\n0\n10\n{x0}\n20\n{y0}\n11\n{x1}\n21\n{y1}\n")
    }

    fn dxf_text(handle: &str, x: f64, y: f64, height: f64, text: &str) -> String {
        format!(
            "0\nTEXT\n5\n{handle}\n8\n0\n10\n{x}\n20\n{y}\n40\n{height}\n1\n{text}\n72\n1\n11\n{x}\n21\n{y}\n73\n2\n"
        )
    }

    /// 結合セル付き罫線表 + ACAD_TABLE + ATTRIB 表題欄 + 外枠右下罫線表題欄を含む合成 DXF。
    fn synthetic_dxf_complete() -> String {
        let mut out = String::from(
            "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1021\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n\
             0\nSECTION\n2\nBLOCKS\n\
             0\nBLOCK\n5\nB0\n8\n0\n2\nTITLE_BLK\n70\n2\n10\n0.0\n20\n0.0\n\
             0\nATTDEF\n5\nB1\n8\n0\n10\n0.0\n20\n0.0\n40\n3.5\n1\n\n2\nDWG_NO\n3\n図面番号\n70\n0\n\
             0\nENDBLK\n5\nB2\n8\n0\n\
             0\nBLOCK\n5\nB3\n8\n0\n2\n*T1\n70\n1\n10\n0.0\n20\n0.0\n\
             0\nENDBLK\n5\nB4\n8\n0\n\
             0\nENDSEC\n\
             0\nSECTION\n2\nENTITIES\n",
        );
        // 外枠 (0,0)-(400,280) + 右下表題欄 (260,0)-(400,40): 2行×2列 (x=[260,310,400], y=[0,20,40])
        out.push_str(&dxf_line("10", 0.0, 0.0, 400.0, 0.0));
        out.push_str(&dxf_line("11", 0.0, 280.0, 400.0, 280.0));
        out.push_str(&dxf_line("12", 0.0, 0.0, 0.0, 280.0));
        out.push_str(&dxf_line("13", 400.0, 0.0, 400.0, 280.0));
        out.push_str(&dxf_line("14", 260.0, 40.0, 400.0, 40.0));
        out.push_str(&dxf_line("15", 260.0, 20.0, 400.0, 20.0));
        out.push_str(&dxf_line("16", 260.0, 0.0, 260.0, 40.0));
        out.push_str(&dxf_line("17", 310.0, 0.0, 310.0, 40.0));
        out.push_str(&dxf_text("18", 285.0, 30.0, 3.0, "図面名"));
        out.push_str(&dxf_text("19", 355.0, 30.0, 3.0, "平面図"));
        out.push_str(&dxf_text("1A", 285.0, 10.0, 3.0, "尺度"));
        out.push_str(&dxf_text("1B", 355.0, 10.0, 3.0, "1:100"));

        // 結合セルを含む 2x2 罫線表 (20,180)-(100,220): 行0 は col_span=2
        out.push_str(&dxf_line("20", 20.0, 180.0, 100.0, 180.0));
        out.push_str(&dxf_line("21", 20.0, 200.0, 100.0, 200.0));
        out.push_str(&dxf_line("22", 20.0, 220.0, 100.0, 220.0));
        out.push_str(&dxf_line("23", 20.0, 180.0, 20.0, 220.0));
        out.push_str(&dxf_line("24", 60.0, 180.0, 60.0, 200.0));
        out.push_str(&dxf_line("25", 100.0, 180.0, 100.0, 220.0));
        out.push_str(&dxf_text("26", 60.0, 210.0, 3.0, "数量表"));
        out.push_str(&dxf_text("27", 40.0, 190.0, 3.0, "ボルト"));
        out.push_str(&dxf_text("28", 80.0, 190.0, 3.0, "10"));

        // 明示的な ACAD_TABLE (20,120) 2x2、行0 が col_span=2
        out.push_str(
            "0\nACAD_TABLE\n5\n30\n8\n0\n\
             100\nAcDbBlockReference\n2\n*T1\n10\n20.0\n20\n120.0\n30\n0.0\n\
             100\nAcDbTable\n11\n1.0\n21\n0.0\n31\n0.0\n\
             91\n2\n92\n2\n93\n0\n\
             141\n10.0\n141\n10.0\n142\n30.0\n142\n20.0\n\
             171\n1\n172\n0\n173\n0\n175\n2\n176\n1\n1\nPARTS\n\
             171\n1\n172\n0\n173\n1\n175\n1\n176\n1\n1\n\n\
             171\n1\n172\n0\n173\n0\n1\nM8\n\
             171\n1\n172\n0\n173\n0\n1\n24\n",
        );

        // 明示的な ATTRIB 表題欄ブロック配置
        out.push_str(
            "0\nINSERT\n5\n40\n8\n0\n66\n1\n2\nTITLE_BLK\n10\n20.0\n20\n20.0\n\
             0\nATTRIB\n5\n41\n8\n0\n10\n30.0\n20\n22.0\n40\n3.5\n1\nA-101\n2\nDWG_NO\n70\n0\n\
             0\nSEQEND\n5\n42\n8\n0\n",
        );

        out.push_str("0\nENDSEC\n0\nEOF\n");
        out
    }

    /// 結合セル付き罫線表 + SXF 表題欄属性 + 用紙右下の罫線表題欄を含む合成 SFC。
    fn synthetic_sfc_complete() -> Vec<u8> {
        // UTF-8 ではなく ASCII と既知の Shift_JIS バイト列（工事: 8D 48 8E 96、平面図: 95 BD 96 CA 90 7D）を使う
        let mut out = Vec::new();
        out.extend_from_slice(
            b"ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('SCADEC level2 feature_mode'),'2;1');\n\
              FILE_SCHEMA(('ASSOCIATIVE_DRAUGHTING'));\nENDSEC;\nDATA;\n",
        );
        let features: &[&[u8]] = &[
            b"layer_feature(\\'L\\','1')",
            b"text_font_feature(\\'Gothic\\')",
            // SXF 明示的表題欄属性（事業名, 工事名, 契約区分, 図面名, 図面番号）
            b"drawing_attribute_feature(\\'BIZ\\',\\'ROAD\\',\\'C1\\',\\'PLAN\\',\\'D-01\\')",
            // 結合セル付き 2x2 罫線表（x=[20,50,80], y=[180,190,200]、上段 col_span=2）
            b"line_feature('1','1','1','1','20.0','180.0','80.0','180.0')",
            b"line_feature('1','1','1','1','20.0','190.0','80.0','190.0')",
            b"line_feature('1','1','1','1','20.0','200.0','80.0','200.0')",
            b"line_feature('1','1','1','1','20.0','180.0','20.0','200.0')",
            b"line_feature('1','1','1','1','50.0','180.0','50.0','190.0')",
            b"line_feature('1','1','1','1','80.0','180.0','80.0','200.0')",
            b"text_string_feature('1','1','1',\\'HDR\\','50.0','195.0','3.0','12.0','0.0','0.0','0.0','5','1')",
            b"text_string_feature('1','1','1',\\'K1\\','35.0','185.0','3.0','8.0','0.0','0.0','0.0','5','1')",
            b"text_string_feature('1','1','1',\\'V1\\','65.0','185.0','3.0','8.0','0.0','0.0','0.0','5','1')",
            // A3 用紙 (420x297) の右下に罫線表題欄 (310,10)-(410,30)
            b"line_feature('1','1','1','1','310.0','10.0','410.0','10.0')",
            b"line_feature('1','1','1','1','310.0','20.0','410.0','20.0')",
            b"line_feature('1','1','1','1','310.0','30.0','410.0','30.0')",
            b"line_feature('1','1','1','1','310.0','10.0','310.0','30.0')",
            b"line_feature('1','1','1','1','350.0','10.0','350.0','30.0')",
            b"line_feature('1','1','1','1','410.0','10.0','410.0','30.0')",
            b"text_string_feature('1','1','1',\\'TITLE\\','330.0','25.0','3.0','15.0','0.0','0.0','0.0','5','1')",
            b"text_string_feature('1','1','1',\\'BRIDGE\\','380.0','25.0','3.0','20.0','0.0','0.0','0.0','5','1')",
            b"text_string_feature('1','1','1',\\'SCALE\\','330.0','15.0','3.0','15.0','0.0','0.0','0.0','5','1')",
            b"text_string_feature('1','1','1',\\'1:50\\','380.0','15.0','3.0','15.0','0.0','0.0','0.0','5','1')",
            b"drawing_sheet_feature(\\'S\\','3','1','0','0')",
        ];
        for (i, feat) in features.iter().enumerate() {
            let num = (i + 1) * 10;
            out.extend_from_slice(format!("/*SXF3\n#{num} = ").as_bytes());
            out.extend_from_slice(feat);
            out.extend_from_slice(b"\nSXF3*/\n");
        }
        out.extend_from_slice(b"ENDSEC;\nEND-ISO-10303-21;\n");
        out
    }

    /// 結合セル付き罫線表 + 罫線表題欄を持つ合成 JWW v700 バイナリ。
    fn synthetic_jww_complete() -> Vec<u8> {
        let mut out = b"JwwData.".to_vec();
        let version: u32 = 700;
        out.extend(version.to_le_bytes());
        out.push(0); // memo
        out.extend(3u32.to_le_bytes()); // A3
        out.extend(0u32.to_le_bytes()); // write_group
        for group in 0..16 {
            let state: u32 = if group == 0 { 3 } else { 0 };
            let scale: f64 = if group == 0 { 1.0 } else { 0.0 };
            out.extend(state.to_le_bytes());
            out.extend([0; 4]);
            out.extend(scale.to_le_bytes());
            out.extend([0; 4]);
            for layer in 0..16 {
                let l_state: u32 = if group == 0 && layer == 0 { 2 } else { 0 };
                out.extend(l_state.to_le_bytes());
                out.extend(0u32.to_le_bytes());
            }
        }
        out.extend([0; 80]);
        out.extend(0i32.to_le_bytes());
        out.extend([0; 72]);
        out.extend([0; 256]); // layer names
        out.extend([0; 16]); // group names
        // jumps (version >= 300 -> 224) + fixed blocks
        out.extend(vec![0; 28 + 16 + 4 + 24 + 24 + 224 + 56 + 80 + 8]);
        out.extend(vec![0; 10 * 8]); // pens
        out.extend(vec![0; 10 * 16]); // printer widths
        out.extend(vec![0; 8 * 16]); // patterns 0..8
        out.extend([0; 100]);
        out.extend(vec![0; 4 * 16]); // patterns 8..12
        out.extend([0; 40]);
        out.extend(0u32.to_le_bytes()); // print_flag
        out.extend(vec![0; 60 + 32 + 8]);
        // version >= 420 SXF pens + line types
        out.extend(vec![0; 257 * 8]);
        out.extend(vec![0; 257 * 17]);
        out.extend(vec![0; 33 * 16]);
        out.extend(vec![0; 33 * 85]);
        out.extend(vec![0; 380]);

        // CArchive オブジェクト（グループ 0、縮尺 1.0）
        struct JwwBody {
            buf: Vec<u8>,
            sen_class_id: Option<u16>,
            moji_class_id: Option<u16>,
            next_id: u16,
            count: u16,
        }
        impl JwwBody {
            fn push_tag(&mut self, name: &str, is_moji: bool) {
                let slot = if is_moji {
                    &mut self.moji_class_id
                } else {
                    &mut self.sen_class_id
                };
                if let Some(id) = *slot {
                    self.buf.extend((0x8000 | id).to_le_bytes());
                } else {
                    self.buf.extend([0xFF, 0xFF, 1, 0]);
                    self.buf.extend((name.len() as u16).to_le_bytes());
                    self.buf.extend(name.as_bytes());
                    *slot = Some(self.next_id);
                    self.next_id += 1;
                }
                self.next_id += 1;
                self.count += 1;
            }
            fn push_base(&mut self) {
                self.buf.extend(0u32.to_le_bytes()); // curve
                self.buf.push(1); // pen_style
                self.buf.extend(1u16.to_le_bytes()); // pen_color
                self.buf.extend(0u16.to_le_bytes()); // pen_width (v >= 351)
                self.buf.extend(0u16.to_le_bytes()); // layer
                self.buf.extend(0u16.to_le_bytes()); // group
                self.buf.extend(0u16.to_le_bytes()); // flag
            }
            fn add_line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
                self.push_tag("CDataSen", false);
                self.push_base();
                for v in [x0, y0, x1, y1] {
                    self.buf.extend(v.to_le_bytes());
                }
            }
            fn add_text(&mut self, x: f64, y: f64, text: &str) {
                self.push_tag("CDataMoji", true);
                self.push_base();
                for v in [x, y, x + 5.0, y] {
                    self.buf.extend(v.to_le_bytes());
                }
                self.buf.extend(1u32.to_le_bytes()); // kind
                for v in [3.0_f64, 3.0_f64, 0.0_f64, 0.0_f64] {
                    self.buf.extend(v.to_le_bytes());
                }
                let font = b"Gothic";
                self.buf.push(font.len() as u8);
                self.buf.extend_from_slice(font);
                self.buf.push(text.len() as u8);
                self.buf.extend_from_slice(text.as_bytes());
            }
        }
        let mut body = JwwBody {
            buf: Vec::new(),
            sen_class_id: None,
            moji_class_id: None,
            next_id: 1,
            count: 0,
        };

        // 結合セル付き 2x2 罫線表（x=[0,20,40], y=[0,10,20]、上段 col_span=2）: 6線 + 3文字 = 9要素
        body.add_line(0.0, 0.0, 40.0, 0.0);
        body.add_line(0.0, 10.0, 40.0, 10.0);
        body.add_line(0.0, 20.0, 40.0, 20.0);
        body.add_line(0.0, 0.0, 0.0, 20.0);
        body.add_line(20.0, 0.0, 20.0, 10.0);
        body.add_line(40.0, 0.0, 40.0, 20.0);
        body.add_text(10.0, 14.0, "JWW_HDR");
        body.add_text(5.0, 4.0, "ITEM");
        body.add_text(25.0, 4.0, "QTY");

        // 単独罫線表題欄（x=[100,140,200], y=[0,10,20]）: 6線 + 4文字 = 10要素
        body.add_line(100.0, 0.0, 200.0, 0.0);
        body.add_line(100.0, 10.0, 200.0, 10.0);
        body.add_line(100.0, 20.0, 200.0, 20.0);
        body.add_line(100.0, 0.0, 100.0, 20.0);
        body.add_line(140.0, 0.0, 140.0, 20.0);
        body.add_line(200.0, 0.0, 200.0, 20.0);
        body.add_text(105.0, 14.0, "TITLE");
        body.add_text(145.0, 14.0, "PLAN");
        body.add_text(105.0, 4.0, "SCALE");
        body.add_text(145.0, 4.0, "1:100");

        out.extend(body.count.to_le_bytes());
        out.extend(body.buf);
        // ブロック定義の数 (0) + 画像の数 (0)
        out.extend(0u16.to_le_bytes());
        out.extend(0u32.to_le_bytes());
        out
    }

    fn cell_value_str(table: &Table, col_name: &str, row: usize) -> Option<String> {
        let col = table
            .columns
            .iter()
            .find(|c| c.name == col_name)
            .unwrap_or_else(|| panic!("missing column {col_name}"));
        if !col.data.is_valid(row) {
            return None;
        }
        Some(match &col.data {
            ColumnData::Utf8 { offsets, data, .. } => {
                let start = offsets[row] as usize;
                let end = offsets[row + 1] as usize;
                std::str::from_utf8(&data[start..end]).unwrap().to_owned()
            }
            ColumnData::Bool { values, .. } => bit_is_set(values, row).to_string(),
            ColumnData::UInt64 { values, .. } => values[row].to_string(),
            ColumnData::UInt16 { values, .. } => values[row].to_string(),
            ColumnData::UInt8 { values, .. } => values[row].to_string(),
            ColumnData::Float64 { values, .. } => zumen_json::float_text(values[row]).unwrap(),
        })
    }

    #[test]
    fn extract_tables_end_to_end_dxf_sxf_jww_and_arrow_tsv() {
        let mut session = Session::new(&[]).unwrap();

        // 1) DXF: 明示的 ACAD_TABLE + 結合セル罫線表 + ATTRIB 表題欄 + 外枠右下罫線表題欄
        let dxf = synthetic_dxf_complete();
        session.push(b"plan.dxf", dxf.as_bytes()).unwrap();
        let (st, open_res) = call(&mut session, r#"{"v":1,"op":"open","input":"plan.dxf"}"#);
        assert_eq!(st, Status::Ok, "open dxf reply: {open_res:?}");

        let (st, res) = call(
            &mut session,
            r#"{"v":1,"op":"extract_tables","doc":"plan.dxf","from":"space/0"}"#,
        );
        assert_eq!(st, Status::Ok, "reply: {res:?}");
        assert_eq!(ptr_u64(&res, "/result/table_count"), 3);
        assert_eq!(ptr_u64(&res, "/result/title_block_count"), 2);
        // 表 0 = explicit ACAD_TABLE、表 1・2 = ruled 罫線表
        assert_eq!(ptr_str(&res, "/result/tables/0/kind"), Some("explicit"));
        assert_eq!(ptr_str(&res, "/result/tables/0/id"), Some("space/0/h30"));
        assert_eq!(
            ptr_str(&res, "/result/tables/0/cells/0/text"),
            Some("PARTS")
        );
        assert_eq!(ptr_u64(&res, "/result/tables/0/cells/0/col_span"), 2);
        assert_eq!(ptr_str(&res, "/result/tables/1/kind"), Some("ruled"));
        assert_eq!(
            ptr_str(&res, "/result/tables/1/cells/0/text"),
            Some("数量表")
        );
        assert_eq!(ptr_u64(&res, "/result/tables/1/cells/0/col_span"), 2);
        // 表題欄 0 = symbol_attribute (ATTRIB)、表題欄 1 = ruled (右下)
        assert_eq!(
            ptr_str(&res, "/result/title_blocks/0/kind"),
            Some("symbol_attribute")
        );
        assert_eq!(
            ptr_str(&res, "/result/title_blocks/0/items/0/label"),
            Some("DWG_NO")
        );
        assert_eq!(
            ptr_str(&res, "/result/title_blocks/0/items/0/prompt"),
            Some("図面番号")
        );
        assert_eq!(
            ptr_str(&res, "/result/title_blocks/0/items/0/value"),
            Some("A-101")
        );
        assert_eq!(ptr_str(&res, "/result/title_blocks/1/kind"), Some("ruled"));
        assert_eq!(
            ptr_str(&res, "/result/title_blocks/1/anchor"),
            Some("bottom_right")
        );
        assert_eq!(
            ptr_str(&res, "/result/title_blocks/1/items/0/label"),
            Some("図面名")
        );
        assert_eq!(
            ptr_str(&res, "/result/title_blocks/1/items/0/value"),
            Some("平面図")
        );
        assert_eq!(
            ptr_str(&res, "/result/title_blocks/1/items/1/label"),
            Some("尺度")
        );
        assert_eq!(
            ptr_str(&res, "/result/title_blocks/1/items/1/value"),
            Some("1:100")
        );

        // Arrow IPC 出力 & C Stream Interface 出力の一致確認（#938）
        let (st, arrow_res) = call(
            &mut session,
            r#"{"v":1,"op":"extract_tables","doc":"plan.dxf","from":"space/0","format":"arrow"}"#,
        );
        assert_eq!(st, Status::Ok);
        assert_eq!(ptr_u64(&arrow_res, "/result/table_count"), 3);
        assert_eq!(ptr_u64(&arrow_res, "/result/cell_count"), 10);
        assert_eq!(ptr_u64(&arrow_res, "/result/title_block_count"), 2);
        assert_eq!(ptr_u64(&arrow_res, "/result/title_block_item_count"), 3);
        assert_eq!(ptr_u64(&arrow_res, "/result/table_blobs/tables"), 0);
        assert_eq!(ptr_u64(&arrow_res, "/result/table_blobs/cells"), 1);
        assert_eq!(
            ptr_u64(&arrow_res, "/result/table_blobs/title_block_items"),
            2
        );
        let tables_ipc = session.take(0).unwrap();
        let cells_ipc = session.take(1).unwrap();
        let items_ipc = session.take(2).unwrap();
        let t_tab = ipc::decode(&tables_ipc).unwrap();
        let c_tab = ipc::decode(&cells_ipc).unwrap();
        let i_tab = ipc::decode(&items_ipc).unwrap();
        assert_eq!(t_tab.rows, 3);
        assert_eq!(c_tab.rows, 10);
        assert_eq!(i_tab.rows, 3);
        assert_eq!(
            cell_value_str(&t_tab, "kind", 0).as_deref(),
            Some("explicit")
        );
        assert_eq!(cell_value_str(&t_tab, "kind", 1).as_deref(), Some("ruled"));
        assert_eq!(cell_value_str(&c_tab, "text", 0).as_deref(), Some("PARTS"));
        assert_eq!(cell_value_str(&c_tab, "col_span", 0).as_deref(), Some("2"));
        assert_eq!(
            cell_value_str(&i_tab, "title_block_kind", 0).as_deref(),
            Some("symbol_attribute")
        );
        assert_eq!(
            cell_value_str(&i_tab, "value", 1).as_deref(),
            Some("平面図")
        );

        // ネイティブ zm_take_arrow による C Stream Interface 取り出し
        #[cfg(not(target_family = "wasm"))]
        {
            let (st, _) = call(
                &mut session,
                r#"{"v":1,"op":"extract_tables","doc":"plan.dxf","from":"space/0","format":"arrow"}"#,
            );
            assert_eq!(st, Status::Ok);
            let mut stream = session.take_arrow(1).expect("cells arrow C stream");
            assert!(stream.release.is_some());
            #[allow(unsafe_code)]
            unsafe {
                let release = stream.release.unwrap();
                release(&mut stream);
            }
            // 取り出し済みは None、未消費の blob 0 は残る
            assert!(session.take_arrow(1).is_none());
            assert!(session.take(0).is_some());
        }

        // TSV 出力
        let (st, tsv_res) = call(
            &mut session,
            r#"{"v":1,"op":"extract_tables","doc":"plan.dxf","from":"space/0","format":"tsv"}"#,
        );
        assert_eq!(st, Status::Ok);
        assert_eq!(ptr_str(&tsv_res, "/blobs/0/kind"), Some("tsv"));
        let cells_tsv = String::from_utf8(session.take(1).unwrap()).unwrap();
        assert!(cells_tsv.starts_with(
            "table_index\ttable_kind\ttable_id\trow\tcolumn\trow_span\tcol_span\ttext\t"
        ));
        assert!(cells_tsv.contains("PARTS"));
        assert!(cells_tsv.contains("数量表"));

        // 2) SXF (SFC): 結合セル罫線表 + SXF 表題欄属性 + 用紙右下罫線表題欄
        let sfc = synthetic_sfc_complete();
        session.push(b"plan.sfc", &sfc).unwrap();
        let (st, _) = call(&mut session, r#"{"v":1,"op":"open","input":"plan.sfc"}"#);
        assert_eq!(st, Status::Ok);
        let (st, sxf_res) = call(
            &mut session,
            r#"{"v":1,"op":"extract_tables","doc":"plan.sfc","from":"sheet/0"}"#,
        );
        assert_eq!(st, Status::Ok, "sxf reply: {sxf_res:?}");
        assert_eq!(ptr_u64(&sxf_res, "/result/table_count"), 2);
        assert_eq!(
            ptr_str(&sxf_res, "/result/tables/0/cells/0/text"),
            Some("HDR")
        );
        assert_eq!(ptr_u64(&sxf_res, "/result/tables/0/cells/0/col_span"), 2);
        assert_eq!(ptr_u64(&sxf_res, "/result/title_block_count"), 2);
        assert_eq!(
            ptr_str(&sxf_res, "/result/title_blocks/0/kind"),
            Some("sxf_attribute")
        );
        assert_eq!(
            ptr_str(&sxf_res, "/result/title_blocks/0/items/1/key"),
            Some("construction_name")
        );
        assert_eq!(
            ptr_str(&sxf_res, "/result/title_blocks/0/items/1/value"),
            Some("ROAD")
        );
        assert_eq!(
            ptr_str(&sxf_res, "/result/title_blocks/1/kind"),
            Some("ruled")
        );
        assert_eq!(
            ptr_str(&sxf_res, "/result/title_blocks/1/anchor"),
            Some("bottom_right")
        );
        assert_eq!(
            ptr_str(&sxf_res, "/result/title_blocks/1/items/0/value"),
            Some("BRIDGE")
        );

        // 3) JWW: 結合セル罫線表 + 罫線表題欄
        let jww = synthetic_jww_complete();
        session.push(b"plan.jww", &jww).unwrap();
        let (st, _) = call(&mut session, r#"{"v":1,"op":"open","input":"plan.jww"}"#);
        assert_eq!(st, Status::Ok);
        let (st, jww_res) = call(
            &mut session,
            r#"{"v":1,"op":"extract_tables","doc":"plan.jww","from":"space/0"}"#,
        );
        assert_eq!(st, Status::Ok, "jww reply: {jww_res:?}");
        assert_eq!(ptr_u64(&jww_res, "/result/table_count"), 2);
        assert_eq!(
            ptr_str(&jww_res, "/result/tables/0/cells/0/text"),
            Some("JWW_HDR")
        );
        assert_eq!(ptr_u64(&jww_res, "/result/tables/0/cells/0/col_span"), 2);
        assert_eq!(ptr_u64(&jww_res, "/result/title_block_count"), 1);
        assert_eq!(
            ptr_str(&jww_res, "/result/title_blocks/0/kind"),
            Some("ruled")
        );
        assert_eq!(
            ptr_str(&jww_res, "/result/title_blocks/0/items/0/label"),
            Some("TITLE")
        );
        assert_eq!(
            ptr_str(&jww_res, "/result/title_blocks/0/items/0/value"),
            Some("PLAN")
        );
    }

    #[test]
    fn extract_tables_empty_arrow_schema_and_budget_atomicity() {
        let mut session = Session::new(&[]).unwrap();
        let empty_dxf = "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n0\nENDSEC\n0\nEOF\n";
        session.push(b"empty.dxf", empty_dxf.as_bytes()).unwrap();
        let (st, _) = call(&mut session, r#"{"v":1,"op":"open","input":"empty.dxf"}"#);
        assert_eq!(st, Status::Ok);

        // 0 行でもスキーマを持つ Arrow IPC blob を 3 つ返す
        let (st, res) = call(
            &mut session,
            r#"{"v":1,"op":"extract_tables","doc":"empty.dxf","from":"space/0","format":"arrow"}"#,
        );
        assert_eq!(st, Status::Ok);
        assert_eq!(ptr_u64(&res, "/result/table_count"), 0);
        for blob_id in 0..3 {
            let bytes = session.take(blob_id).unwrap();
            let decoded = ipc::decode(&bytes).unwrap();
            assert_eq!(decoded.rows, 0);
            assert!(!decoded.columns.is_empty());
        }

        // 予算超過時は原子的に失敗し blob を残さず、直後に通常呼び出しが成功する
        let dxf = synthetic_dxf_complete();
        session.push(b"p.dxf", dxf.as_bytes()).unwrap();
        let (st, _) = call(&mut session, r#"{"v":1,"op":"open","input":"p.dxf"}"#);
        assert_eq!(st, Status::Ok);
        let (st, failed) = call(
            &mut session,
            r#"{"v":1,"op":"extract_tables","doc":"p.dxf","from":"space/0","format":"arrow","budget":{"decoded_bytes":64}}"#,
        );
        assert_eq!(st, Status::Failed);
        assert_eq!(
            ptr_str(&failed, "/diagnostics/0/code"),
            Some("budget.decoded-bytes.exceeded")
        );
        assert!(session.take(0).is_none());

        // 事前中断でも blob を残さない
        let cancel = CancelToken::new();
        cancel.cancel();
        let reply = session.call(
            br#"{"v":1,"op":"extract_tables","doc":"p.dxf","from":"space/0","format":"arrow"}"#,
            &cancel,
        );
        assert_eq!(reply.status, Status::Failed);
        assert!(session.take(0).is_none());

        // 再利用可能
        let (st, ok_res) = call(
            &mut session,
            r#"{"v":1,"op":"extract_tables","doc":"p.dxf","from":"space/0"}"#,
        );
        assert_eq!(st, Status::Ok);
        assert_eq!(ptr_u64(&ok_res, "/result/table_count"), 3);
    }

    #[test]
    fn extract_tables_anomalies_report_diagnostics_with_sources() {
        struct DxfBuf {
            out: String,
            next_handle: u32,
        }
        impl DxfBuf {
            fn add_line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) {
                let h = self.next_handle;
                self.next_handle += 1;
                self.out.push_str(&format!(
                    "0\nLINE\n5\n{h:X}\n8\n0\n10\n{x0}\n20\n{y0}\n11\n{x1}\n21\n{y1}\n"
                ));
            }
            fn add_text(&mut self, x: f64, y: f64, text: &str) {
                let h = self.next_handle;
                self.next_handle += 1;
                self.out.push_str(&format!(
                    "0\nTEXT\n5\n{h:X}\n8\n0\n10\n{x}\n20\n{y}\n40\n2.5\n1\n{text}\n"
                ));
            }
        }
        let mut dxf = DxfBuf {
            out: String::from(
                "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n\
                 0\nSECTION\n2\nENTITIES\n",
            ),
            next_handle: 0x200,
        };
        // 外枠（0..200, 0..100）
        dxf.add_line(0.0, 0.0, 200.0, 0.0);
        dxf.add_line(0.0, 100.0, 200.0, 100.0);
        dxf.add_line(0.0, 0.0, 0.0, 100.0);
        dxf.add_line(200.0, 0.0, 200.0, 100.0);
        // 枠外文字
        dxf.add_text(220.0, 50.0, "OUTSIDE_NOTE");

        // 表1: 正常な 2x2 表 (10..50, 50..70) + 境界上の文字
        dxf.add_line(10.0, 50.0, 50.0, 50.0);
        dxf.add_line(10.0, 60.0, 50.0, 60.0);
        dxf.add_line(10.0, 70.0, 50.0, 70.0);
        dxf.add_line(10.0, 50.0, 10.0, 70.0);
        dxf.add_line(30.0, 50.0, 30.0, 70.0);
        dxf.add_line(50.0, 50.0, 50.0, 70.0);
        dxf.add_text(30.0, 55.0, "ON_EDGE"); // text-crossing-boundary

        // 表2: L字結合セル + 斜め線 + 重複線分 + 隙間のある内仕切り
        // 外枠 (10..50, 10..30) + 重複線 (10..35, 10)
        dxf.add_line(10.0, 10.0, 50.0, 10.0);
        dxf.add_line(10.0, 10.0, 35.0, 10.0); // overlapping-lines
        dxf.add_line(10.0, 30.0, 50.0, 30.0);
        dxf.add_line(10.0, 10.0, 10.0, 30.0);
        dxf.add_line(50.0, 10.0, 50.0, 30.0);
        // L字仕切り（右下 1 セルだけ切り離し、残りが L 字面になる）
        dxf.add_line(30.0, 10.0, 30.0, 20.0);
        dxf.add_line(30.0, 20.0, 50.0, 20.0);
        // 隙間のある内仕切り（28.0 まで 2.0 足りない）
        dxf.add_line(10.0, 20.0, 28.0, 20.0); // line-gap (dangling)
        // 斜め線
        dxf.add_line(12.0, 12.0, 48.0, 28.0); // diagonal-line

        dxf.out.push_str("0\nENDSEC\n0\nEOF\n");

        let mut session = Session::new(&[]).unwrap();
        session.push(b"anom.dxf", dxf.out.as_bytes()).unwrap();
        let (st, _) = call(&mut session, r#"{"v":1,"op":"open","input":"anom.dxf"}"#);
        assert_eq!(st, Status::Ok);
        let (st, res) = call(
            &mut session,
            r#"{"v":1,"op":"extract_tables","doc":"anom.dxf","from":"space/0"}"#,
        );
        assert_eq!(st, Status::Ok, "reply: {res:?}");
        let Value::Array(diags) = res.pointer("/diagnostics").unwrap() else {
            panic!("diagnostics must be array");
        };
        let mut reasons = std::collections::BTreeSet::new();
        for d in diags {
            assert_eq!(ptr_str(d, "/code"), Some("drawing.table-extract.dropped"));
            if let Some(r) = ptr_str(d, "/params/reason") {
                reasons.insert(r.to_owned());
            }
            assert!(
                d.pointer("/at/0/record").is_some(),
                "diagnostic should carry source record: {d:?}"
            );
        }
        for expected in [
            "ambiguous-merge",
            "overlapping-lines",
            "diagonal-line",
            "line-gap",
            "text-crossing-boundary",
            "text-outside-frame",
        ] {
            assert!(
                reasons.contains(expected),
                "missing expected reason {expected} in {reasons:?}"
            );
        }
    }

    #[test]
    fn sixty_four_byte_mutation_dxf_sxf_jww_is_panic_free_and_deterministic() {
        let dxf = synthetic_dxf_complete().into_bytes();
        let sfc = synthetic_sfc_complete();
        let jww = synthetic_jww_complete();

        for (name, from, raw) in [
            ("m.dxf", "space/0", dxf.as_slice()),
            ("m.sfc", "sheet/0", sfc.as_slice()),
            ("m.jww", "space/0", jww.as_slice()),
        ] {
            let step = (raw.len() / 64).max(1);
            let open_req = format!(
                r#"{{"v":1,"op":"open","input":"{name}","budget":{{"work":100000,"decoded_bytes":1048576}}}}"#
            );
            let ext_req = format!(
                r#"{{"v":1,"op":"extract_tables","doc":"{name}","from":"{from}","budget":{{"work":100000,"decoded_bytes":1048576,"elements":10000,"segments":10000}}}}"#
            );
            for k in 0..64 {
                let pos = (k * step) % raw.len();
                let mut mutated = raw.to_vec();
                mutated[pos] ^= 0x3C;

                let run = |bytes: &[u8]| -> Vec<u8> {
                    let mut s = Session::new(&[]).unwrap();
                    s.push(name.as_bytes(), bytes).unwrap();
                    let open_reply = s.call(open_req.as_bytes(), &CancelToken::new());
                    if open_reply.status != Status::Ok {
                        return open_reply.response;
                    }
                    s.call(ext_req.as_bytes(), &CancelToken::new()).response
                };
                assert_eq!(
                    run(&mutated),
                    run(&mutated),
                    "{name} mutation at byte {pos} must be deterministic"
                );
            }
        }
    }
}
