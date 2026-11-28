//! UTF-8 の TSV 書き手（決定 0012・#938）。
//!
//! - 1 行目に列のキーをタブ区切りで置き、末尾に LF（`\n`）を付ける。
//! - 2 行目以降に各行の値をタブ区切りで並べる。欠損（null）は空文字列にする。
//! - 文字列のセルに含まれる `\`・`\t`・`\n`・`\r` は `\\`・`\t`・`\n`・`\r` にエスケープする
//!   （`bindings/vba/ZumenRuntime.bas` の `ZmTsvRows` と同じ規則）。

use core::fmt::Write;

use zumen_base::{Cx, Kind, Stop};

use super::{ColumnData, Table, bit_is_set};

/// 1 セル分の文字列を TSV 規則でエスケープして書き出す
fn write_escaped(out: &mut String, text: &str, cx: &mut Cx<'_>) -> Result<(), Stop> {
    let extra = text
        .bytes()
        .filter(|&b| matches!(b, b'\\' | b'\t' | b'\n' | b'\r'))
        .count();
    let needed = text.len().saturating_add(extra);
    cx.check(Kind::DecodedBytes, needed as u64)?;
    out.reserve(needed);
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str(r"\\"),
            '\t' => out.push_str(r"\t"),
            '\n' => out.push_str(r"\n"),
            '\r' => out.push_str(r"\r"),
            _ => out.push(ch),
        }
    }
    Ok(())
}

/// [`Table`] を UTF-8 の TSV バイト列へ符号化する
pub(crate) fn encode(table: &Table, cx: &mut Cx<'_>) -> Result<Vec<u8>, Stop> {
    let mut out = String::new();
    cx.check(Kind::Work, 1)?;
    for (col_index, column) in table.columns.iter().enumerate() {
        if col_index > 0 {
            cx.check(Kind::DecodedBytes, 1)?;
            out.push('\t');
        }
        write_escaped(&mut out, &column.name, cx)?;
    }
    cx.check(Kind::DecodedBytes, 1)?;
    out.push('\n');

    let mut scratch = String::new();
    for row in 0..table.rows {
        cx.check(Kind::Work, 1)?;
        for (col_index, column) in table.columns.iter().enumerate() {
            if col_index > 0 {
                cx.check(Kind::DecodedBytes, 1)?;
                out.push('\t');
            }
            if !column.data.is_valid(row) {
                continue;
            }
            match &column.data {
                ColumnData::Utf8 { offsets, data, .. } => {
                    let start = offsets
                        .get(row)
                        .and_then(|&v| usize::try_from(v).ok())
                        .unwrap_or(0);
                    let end = offsets
                        .get(row + 1)
                        .and_then(|&v| usize::try_from(v).ok())
                        .unwrap_or(start);
                    if let Some(slice) = data.get(start..end)
                        && let Ok(text) = core::str::from_utf8(slice)
                    {
                        write_escaped(&mut out, text, cx)?;
                    }
                }
                ColumnData::Bool { values, .. } => {
                    let text = if bit_is_set(values, row) {
                        "true"
                    } else {
                        "false"
                    };
                    cx.check(Kind::DecodedBytes, text.len() as u64)?;
                    out.push_str(text);
                }
                ColumnData::UInt64 { values, .. } => {
                    if let Some(&value) = values.get(row) {
                        scratch.clear();
                        let _ = write!(scratch, "{value}");
                        cx.check(Kind::DecodedBytes, scratch.len() as u64)?;
                        out.push_str(&scratch);
                    }
                }
                ColumnData::UInt16 { values, .. } => {
                    if let Some(&value) = values.get(row) {
                        scratch.clear();
                        let _ = write!(scratch, "{value}");
                        cx.check(Kind::DecodedBytes, scratch.len() as u64)?;
                        out.push_str(&scratch);
                    }
                }
                ColumnData::UInt8 { values, .. } => {
                    if let Some(&value) = values.get(row) {
                        scratch.clear();
                        let _ = write!(scratch, "{value}");
                        cx.check(Kind::DecodedBytes, scratch.len() as u64)?;
                        out.push_str(&scratch);
                    }
                }
                ColumnData::Float64 { values, .. } => {
                    if let Some(&value) = values.get(row)
                        && let Some(text) = zumen_json::float_text(value)
                    {
                        cx.check(Kind::DecodedBytes, text.len() as u64)?;
                        out.push_str(&text);
                    }
                }
            }
        }
        cx.check(Kind::DecodedBytes, 1)?;
        out.push('\n');
    }
    Ok(out.into_bytes())
}
