//! L1 ファイルモデルの共通 API（`l1_records`・`l1_record`・`l1_apply`、#942、決定 0008・0012）。
//!
//! DXF（ASCII・バイナリ）・DWG・JWW・SXF（SFC・P21・P2Z・SFZ）・IFC（IFC-SPF・ifcZIP）の
//! レコード一覧・生フィールドと原本バイト列（文字コード変換なし）・楽観ロックつきトランザクション編集を
//! 共通インターフェースで提供する。編集成功後は L2 キャッシュと常駐文書エンジンを破棄・再同期する。

use super::*;

#[cfg(feature = "drawing")]
use zumen_acad::l1_api::{DwgL1Edit, DxfL1Edit, L1EditError as AcadL1Error};
#[cfg(feature = "bim")]
use zumen_ifc::l1_api::{IfcL1Edit, L1EditError as IfcL1Error};
#[cfg(feature = "drawing")]
use zumen_jww::l1_api::{JwwFieldValue, JwwL1Edit, L1EditError as JwwL1Error};
#[cfg(feature = "drawing")]
use zumen_sxf::l1_api::{L1EditError as SxfL1Error, SxfL1Edit};
use zumen_sxf::{Form as StepForm, Part as StepPart, Quote as StepQuote, Value as StepValue};

/// `l1_records` で `limit` を省略したときに返す最大件数
const L1_RECORDS_LIMIT: u64 = ENTITIES_LIMIT;

/// `l1_records` の絞り込み条件
struct RecordFilter<'a> {
    section: Option<&'a str>,
    kinds: Option<&'a [String]>,
    handle: Option<u64>,
    instance: Option<u64>,
}

impl RecordFilter<'_> {
    fn matches(
        &self,
        section: Option<&str>,
        kind: &str,
        handle: Option<u64>,
        instance: Option<u64>,
    ) -> bool {
        if let Some(want) = self.section
            && !section.is_some_and(|got| got.eq_ignore_ascii_case(want))
        {
            return false;
        }
        if let Some(want_kinds) = self.kinds
            && !want_kinds.iter().any(|k| k.eq_ignore_ascii_case(kind))
        {
            return false;
        }
        if let Some(want) = self.handle
            && handle != Some(want)
        {
            return false;
        }
        if let Some(want) = self.instance
            && instance != Some(want)
        {
            return false;
        }
        true
    }
}

fn hex_char(nibble: u8) -> char {
    match nibble & 0x0f {
        0..=9 => (b'0' + (nibble & 0x0f)) as char,
        n => (b'a' + (n - 10)) as char,
    }
}

/// 原本レコードバイト列の L1 ハッシュ（`l1:` + BLAKE3 先頭 128 bit の小文字 16 進 32 桁）
fn record_hash(bytes: &[u8], cx: &mut Cx<'_>) -> Result<String, Failed> {
    let digest = Hash::document_checked(bytes, cx).map_err(|stop| stopped(cx, stop))?;
    let mut out = String::with_capacity(3 + 32);
    out.push_str("l1:");
    for byte in digest.0 {
        out.push(hex_char(byte >> 4));
        out.push(hex_char(byte));
    }
    Ok(out)
}

/// バイト列を小文字 16 進 2 桁の文字列へ変換する（予算・中断を検査）
fn encode_hex(bytes: &[u8], cx: &mut Cx<'_>) -> Result<String, Failed> {
    let hex_len = bytes.len().saturating_mul(2);
    cx.check(Kind::DecodedBytes, hex_len as u64)
        .map_err(|stop| stopped(cx, stop))?;
    cx.check(Kind::Work, 1 + (bytes.len() as u64) / 64)
        .map_err(|stop| stopped(cx, stop))?;
    let mut out = String::with_capacity(hex_len);
    for &byte in bytes {
        out.push(hex_char(byte >> 4));
        out.push(hex_char(byte));
    }
    Ok(out)
}

/// 16 進文字列（大文字・小文字可）をバイト列へ復号する
fn decode_hex(hex: &str, pointer: &str, cx: &mut Cx<'_>) -> Result<Vec<u8>, Failed> {
    let (pairs, rem) = hex.as_bytes().as_chunks::<2>();
    if !rem.is_empty() {
        return Err(fail(cx, invalid_value(pointer)));
    }
    let out_len = pairs.len();
    cx.check(Kind::DecodedBytes, out_len as u64)
        .map_err(|stop| stopped(cx, stop))?;
    cx.check(Kind::Work, 1 + (out_len as u64) / 64)
        .map_err(|stop| stopped(cx, stop))?;
    let mut out = Vec::with_capacity(out_len);
    for &[hi_byte, lo_byte] in pairs {
        let Some(hi) = hex_nibble(hi_byte) else {
            return Err(fail(cx, invalid_value(pointer)));
        };
        let Some(lo) = hex_nibble(lo_byte) else {
            return Err(fail(cx, invalid_value(pointer)));
        };
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// 接頭辞なしの 16 進ハンドル文字列を `u64` に変換する
fn parse_handle(raw: &str, pointer: &str, cx: &mut Cx<'_>) -> Result<u64, Failed> {
    if raw.is_empty() || raw.len() > 16 || !raw.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(fail(cx, invalid_value(pointer)));
    }
    u64::from_str_radix(raw, 16).map_err(|_| fail(cx, invalid_value(pointer)))
}

/// 10 進の STEP インスタンス番号を `u64` に変換する
fn parse_instance(
    raw: &str,
    pointer: &str,
    positive_only: bool,
    cx: &mut Cx<'_>,
) -> Result<u64, Failed> {
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return Err(fail(cx, invalid_value(pointer)));
    }
    let value = raw
        .parse::<u64>()
        .map_err(|_| fail(cx, invalid_value(pointer)))?;
    if positive_only && value == 0 {
        return Err(fail(cx, invalid_value(pointer)));
    }
    Ok(value)
}

fn utf8_exact(bytes: &[u8]) -> Option<String> {
    std::str::from_utf8(bytes).ok().map(str::to_owned)
}

fn record_missing(record: u64, cx: &mut Cx<'_>) -> Failed {
    fail(
        cx,
        Diagnostic::new(codes::L1_RECORD_MISSING).with("record", record),
    )
}

fn record_stale(record: u64, cx: &mut Cx<'_>) -> Failed {
    fail(
        cx,
        Diagnostic::new(codes::L1_RECORD_STALE)
            .with("record", record)
            .at(Ref::at_record(record)),
    )
}

fn edit_unsupported(
    format: &str,
    edit: &str,
    reason: impl Into<String>,
    cx: &mut Cx<'_>,
) -> Failed {
    fail(
        cx,
        Diagnostic::new(codes::L1_EDIT_UNSUPPORTED)
            .with("format", format)
            .with("edit", edit)
            .with("reason", reason.into()),
    )
}

fn edit_invalid(format: &str, reason: impl Into<String>, cx: &mut Cx<'_>) -> Failed {
    fail(
        cx,
        Diagnostic::new(codes::L1_EDIT_INVALID)
            .with("format", format)
            .with("reason", reason.into()),
    )
}

fn to_usize_record(record: u64, len: usize, cx: &mut Cx<'_>) -> Result<usize, Failed> {
    let idx = usize::try_from(record).map_err(|_| record_missing(record, cx))?;
    if idx >= len {
        return Err(record_missing(record, cx));
    }
    Ok(idx)
}

/// `L1ReplaceEdit` のペイロードがちょうど 1 つだけ指定されているか確かめる
enum ReplacePayload<'a> {
    Raw(&'a str),
    Body(&'a str),
    DxfTags(&'a [messages::L1DxfTagInput]),
    Step(&'a messages::L1StepEdit),
}

fn replace_payload<'a>(
    edit: &'a messages::L1ReplaceEdit,
    idx: usize,
    cx: &mut Cx<'_>,
) -> Result<ReplacePayload<'a>, Failed> {
    let count = usize::from(edit.raw_bytes_hex.is_some())
        + usize::from(edit.body_hex.is_some())
        + usize::from(edit.dxf_tags.is_some())
        + usize::from(edit.step.is_some());
    if count != 1 {
        return Err(fail(cx, invalid_value(format!("/edits/{idx}"))));
    }
    if let Some(raw) = edit.raw_bytes_hex.as_deref() {
        Ok(ReplacePayload::Raw(raw))
    } else if let Some(body) = edit.body_hex.as_deref() {
        Ok(ReplacePayload::Body(body))
    } else if let Some(tags) = edit.dxf_tags.as_deref() {
        Ok(ReplacePayload::DxfTags(tags))
    } else if let Some(step) = edit.step.as_ref() {
        Ok(ReplacePayload::Step(step))
    } else {
        Err(fail(cx, invalid_value(format!("/edits/{idx}"))))
    }
}

/// `L1InsertEdit` のペイロードがちょうど 1 つだけ指定されているか確かめる
enum InsertPayload<'a> {
    Raw(&'a str),
    Body(&'a str),
    DxfTags(&'a [messages::L1DxfTagInput]),
    Step(&'a messages::L1StepEdit),
}

fn insert_payload<'a>(
    edit: &'a messages::L1InsertEdit,
    idx: usize,
    cx: &mut Cx<'_>,
) -> Result<InsertPayload<'a>, Failed> {
    let count = usize::from(edit.raw_bytes_hex.is_some())
        + usize::from(edit.body_hex.is_some())
        + usize::from(edit.dxf_tags.is_some())
        + usize::from(edit.step.is_some());
    if count != 1 {
        return Err(fail(cx, invalid_value(format!("/edits/{idx}"))));
    }
    if let Some(raw) = edit.raw_bytes_hex.as_deref() {
        Ok(InsertPayload::Raw(raw))
    } else if let Some(body) = edit.body_hex.as_deref() {
        Ok(InsertPayload::Body(body))
    } else if let Some(tags) = edit.dxf_tags.as_deref() {
        Ok(InsertPayload::DxfTags(tags))
    } else if let Some(step) = edit.step.as_ref() {
        Ok(InsertPayload::Step(step))
    } else {
        Err(fail(cx, invalid_value(format!("/edits/{idx}"))))
    }
}

/// DXF・DWG タグ入力を `(i16, Vec<u8>)` に変換する
#[cfg(feature = "drawing")]
fn decode_dxf_tags(
    tags: &[messages::L1DxfTagInput],
    pointer_base: &str,
    cx: &mut Cx<'_>,
) -> Result<Vec<(i16, Vec<u8>)>, Failed> {
    let mut out = Vec::with_capacity(tags.len());
    for (ti, tag) in tags.iter().enumerate() {
        cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
        let code = i16::try_from(tag.code)
            .map_err(|_| fail(cx, invalid_value(format!("{pointer_base}/{ti}/code"))))?;
        let bytes = match (&tag.value_hex, &tag.value_text) {
            (Some(hex), None) => decode_hex(hex, &format!("{pointer_base}/{ti}/value_hex"), cx)?,
            (None, Some(text)) => {
                cx.check(Kind::DecodedBytes, text.len() as u64)
                    .map_err(|stop| stopped(cx, stop))?;
                text.as_bytes().to_vec()
            }
            _ => return Err(fail(cx, invalid_value(format!("{pointer_base}/{ti}")))),
        };
        out.push((code, bytes));
    }
    Ok(out)
}

// =========================================================================
// STEP 変換（SXF と IFC で共有）
// =========================================================================

fn step_form_to_message(form: StepForm) -> messages::L1StepForm {
    match form {
        StepForm::Keyword => messages::L1StepForm::Keyword,
        StepForm::Entity => messages::L1StepForm::Entity,
        StepForm::Complex => messages::L1StepForm::Complex,
    }
}

fn step_parts_to_messages(
    src: &[u8],
    parts: &[StepPart],
    cx: &mut Cx<'_>,
) -> Result<Vec<messages::L1StepPart>, Failed> {
    let mut out = Vec::with_capacity(parts.len());
    for part in parts {
        cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
        let name = String::from_utf8_lossy(src.get(part.name()).unwrap_or_default()).into_owned();
        let mut args = Vec::with_capacity(part.args().len());
        for value in part.args() {
            args.push(step_value_to_message(src, value, 1, cx)?);
        }
        out.push(messages::L1StepPart { name, args });
    }
    Ok(out)
}

fn step_value_to_message(
    src: &[u8],
    value: &StepValue,
    depth: u64,
    cx: &mut Cx<'_>,
) -> Result<messages::L1StepValue, Failed> {
    cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
    cx.check(Kind::Depth, depth)
        .map_err(|stop| stopped(cx, stop))?;
    Ok(match value {
        StepValue::Null => messages::L1StepValue::Null(messages::L1StepNull {}),
        StepValue::Derived => messages::L1StepValue::Derived(messages::L1StepDerived {}),
        StepValue::Ref(id) => messages::L1StepValue::Ref(messages::L1StepRef {
            instance: id.to_string(),
        }),
        StepValue::Enum(range) => messages::L1StepValue::Enum(messages::L1StepEnum {
            value: String::from_utf8_lossy(src.get(range.clone()).unwrap_or_default()).into_owned(),
        }),
        StepValue::Text { raw, quote } => {
            let bytes = src.get(raw.clone()).unwrap_or_default();
            let raw_hex = encode_hex(bytes, cx)?;
            let raw_text = utf8_exact(bytes);
            let quote = match quote {
                StepQuote::Plain => messages::L1StepQuote::Plain,
                StepQuote::Backslash => messages::L1StepQuote::Backslash,
            };
            messages::L1StepValue::Text(messages::L1StepText {
                raw_hex: Some(raw_hex),
                raw_text,
                quote: Some(quote),
            })
        }
        StepValue::Number(range) => messages::L1StepValue::Number(messages::L1StepNumber {
            raw: String::from_utf8_lossy(src.get(range.clone()).unwrap_or_default()).into_owned(),
        }),
        StepValue::Binary(range) => messages::L1StepValue::Binary(messages::L1StepBinary {
            raw: String::from_utf8_lossy(src.get(range.clone()).unwrap_or_default()).into_owned(),
        }),
        StepValue::Typed(part) => {
            let name =
                String::from_utf8_lossy(src.get(part.name()).unwrap_or_default()).into_owned();
            let mut args = Vec::with_capacity(part.args().len());
            for item in part.args() {
                args.push(step_value_to_message(src, item, depth + 1, cx)?);
            }
            messages::L1StepValue::Typed(messages::L1StepTyped { name, args })
        }
        StepValue::List(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                out.push(step_value_to_message(src, item, depth + 1, cx)?);
            }
            messages::L1StepValue::List(messages::L1StepList { items: out })
        }
        StepValue::Token(range) => {
            let bytes = src.get(range.clone()).unwrap_or_default();
            let raw_hex = encode_hex(bytes, cx)?;
            let raw_text = utf8_exact(bytes);
            messages::L1StepValue::Token(messages::L1StepToken {
                raw_hex: Some(raw_hex),
                raw_text,
            })
        }
    })
}

fn is_step_identifier(name: &str) -> bool {
    let bytes = name.as_bytes();
    let Some(&first) = bytes.first() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == b'!')
        && bytes
            .iter()
            .skip(1)
            .all(|&b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn is_step_enum(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn is_step_number(raw: &str) -> bool {
    let mut bytes = raw.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    if let Some((&first, rest)) = bytes.split_first()
        && matches!(first, b'+' | b'-')
    {
        bytes = rest;
    }
    let mut digits = false;
    while let Some((&b, rest)) = bytes.split_first()
        && b.is_ascii_digit()
    {
        digits = true;
        bytes = rest;
    }
    if let Some((&b'.', rest)) = bytes.split_first() {
        bytes = rest;
        while let Some((&b, rest)) = bytes.split_first()
            && b.is_ascii_digit()
        {
            digits = true;
            bytes = rest;
        }
    }
    if !digits {
        return false;
    }
    if let Some((&b, rest)) = bytes.split_first()
        && matches!(b, b'e' | b'E')
    {
        bytes = rest;
        if let Some((&sign, rest)) = bytes.split_first()
            && matches!(sign, b'+' | b'-')
        {
            bytes = rest;
        }
        let mut exp_digits = false;
        while let Some((&d, rest)) = bytes.split_first()
            && d.is_ascii_digit()
        {
            exp_digits = true;
            bytes = rest;
        }
        if !exp_digits {
            return false;
        }
    }
    bytes.is_empty()
}

fn is_step_binary(raw: &str) -> bool {
    !raw.is_empty() && raw.bytes().all(|b| b.is_ascii_hexdigit())
}

/// `L1StepEdit` を STEP 文または SFC フィーチャコメントの原本バイト列へ組み立てる
fn format_step_edit(
    edit: &messages::L1StepEdit,
    mode: messages::L1StepMode,
    newline: &[u8],
    pointer_base: &str,
    format_name: &str,
    cx: &mut Cx<'_>,
) -> Result<Vec<u8>, Failed> {
    if edit.parts.is_empty() {
        return Err(fail(cx, invalid_value(format!("{pointer_base}/parts"))));
    }
    let sfc_markers = match edit.sfc_marker.as_deref() {
        None => None,
        Some(open) => {
            if mode != messages::L1StepMode::SxfSfc {
                return Err(edit_invalid(
                    format_name,
                    "sfc_marker is only valid for SFC documents",
                    cx,
                ));
            }
            let close: &[u8] = match open {
                "/*SXF" => b"SXF*/",
                "/*SXF3" => b"SXF3*/",
                "/*SXF3.1" => b"SXF3.1*/",
                _ => {
                    return Err(fail(
                        cx,
                        invalid_value(format!("{pointer_base}/sfc_marker")),
                    ));
                }
            };
            Some((open.as_bytes(), close))
        }
    };
    let in_feature = sfc_markers.is_some();
    let form = edit.form.unwrap_or(if edit.parts.len() == 1 {
        messages::L1StepForm::Entity
    } else {
        messages::L1StepForm::Complex
    });
    let instance = match edit.instance.as_deref() {
        Some(raw) => Some(parse_instance(
            raw,
            &format!("{pointer_base}/instance"),
            true,
            cx,
        )?),
        None => None,
    };

    let mut out = Vec::new();
    if let Some((open, close)) = sfc_markers {
        if form != messages::L1StepForm::Entity || edit.parts.len() != 1 {
            return Err(fail(cx, invalid_value(format!("{pointer_base}/parts"))));
        }
        let Some(id) = instance else {
            return Err(fail(cx, invalid_value(format!("{pointer_base}/instance"))));
        };
        let [part] = edit.parts.as_slice() else {
            return Err(fail(cx, invalid_value(format!("{pointer_base}/parts"))));
        };
        if !is_step_identifier(&part.name) {
            return Err(fail(
                cx,
                invalid_value(format!("{pointer_base}/parts/0/name")),
            ));
        }
        out.extend_from_slice(open);
        out.extend_from_slice(newline);
        out.extend_from_slice(format!("#{id} = ").as_bytes());
        out.extend_from_slice(part.name.as_bytes());
        out.push(b'(');
        write_step_args(
            &part.args,
            true,
            1,
            &format!("{pointer_base}/parts/0/args"),
            &mut out,
            cx,
        )?;
        out.push(b')');
        out.extend_from_slice(newline);
        out.extend_from_slice(close);
        return Ok(out);
    }

    match form {
        messages::L1StepForm::Keyword => {
            let [part] = edit.parts.as_slice() else {
                return Err(fail(cx, invalid_value(pointer_base)));
            };
            if instance.is_some() || !part.args.is_empty() {
                return Err(fail(cx, invalid_value(pointer_base)));
            }
            if !is_step_identifier(&part.name) {
                return Err(fail(
                    cx,
                    invalid_value(format!("{pointer_base}/parts/0/name")),
                ));
            }
            out.extend_from_slice(part.name.as_bytes());
            out.push(b';');
        }
        messages::L1StepForm::Entity => {
            let [part] = edit.parts.as_slice() else {
                return Err(fail(cx, invalid_value(format!("{pointer_base}/parts"))));
            };
            if !is_step_identifier(&part.name) {
                return Err(fail(
                    cx,
                    invalid_value(format!("{pointer_base}/parts/0/name")),
                ));
            }
            if let Some(id) = instance {
                out.extend_from_slice(format!("#{id}=").as_bytes());
            }
            out.extend_from_slice(part.name.as_bytes());
            out.push(b'(');
            write_step_args(
                &part.args,
                in_feature,
                1,
                &format!("{pointer_base}/parts/0/args"),
                &mut out,
                cx,
            )?;
            out.extend_from_slice(b");");
        }
        messages::L1StepForm::Complex => {
            let Some(id) = instance else {
                return Err(fail(cx, invalid_value(format!("{pointer_base}/instance"))));
            };
            out.extend_from_slice(format!("#{id}=(").as_bytes());
            for (pi, part) in edit.parts.iter().enumerate() {
                cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
                if pi > 0 {
                    out.push(b' ');
                }
                if !is_step_identifier(&part.name) {
                    return Err(fail(
                        cx,
                        invalid_value(format!("{pointer_base}/parts/{pi}/name")),
                    ));
                }
                out.extend_from_slice(part.name.as_bytes());
                out.push(b'(');
                write_step_args(
                    &part.args,
                    in_feature,
                    1,
                    &format!("{pointer_base}/parts/{pi}/args"),
                    &mut out,
                    cx,
                )?;
                out.push(b')');
            }
            out.extend_from_slice(b");");
        }
    }
    Ok(out)
}

fn write_step_args(
    args: &[messages::L1StepValue],
    in_feature: bool,
    depth: u64,
    pointer_base: &str,
    out: &mut Vec<u8>,
    cx: &mut Cx<'_>,
) -> Result<(), Failed> {
    for (ai, value) in args.iter().enumerate() {
        if ai > 0 {
            out.push(b',');
        }
        write_step_value(
            value,
            in_feature,
            depth,
            &format!("{pointer_base}/{ai}"),
            out,
            cx,
        )?;
    }
    Ok(())
}

fn write_step_value(
    value: &messages::L1StepValue,
    in_feature: bool,
    depth: u64,
    pointer: &str,
    out: &mut Vec<u8>,
    cx: &mut Cx<'_>,
) -> Result<(), Failed> {
    cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
    cx.check(Kind::Depth, depth)
        .map_err(|stop| stopped(cx, stop))?;
    match value {
        messages::L1StepValue::Null(_) => out.push(b'$'),
        messages::L1StepValue::Derived(_) => out.push(b'*'),
        messages::L1StepValue::Ref(r) => {
            let id = parse_instance(&r.instance, &format!("{pointer}/instance"), true, cx)?;
            out.extend_from_slice(format!("#{id}").as_bytes());
        }
        messages::L1StepValue::Enum(e) => {
            if !is_step_enum(&e.value) {
                return Err(fail(cx, invalid_value(format!("{pointer}/value"))));
            }
            out.push(b'.');
            out.extend_from_slice(e.value.as_bytes());
            out.push(b'.');
        }
        messages::L1StepValue::Text(t) => {
            let bytes = match (&t.raw_hex, &t.raw_text) {
                (Some(hex), None) => decode_hex(hex, &format!("{pointer}/raw_hex"), cx)?,
                (None, Some(text)) => {
                    cx.check(Kind::DecodedBytes, text.len() as u64)
                        .map_err(|stop| stopped(cx, stop))?;
                    text.as_bytes().to_vec()
                }
                _ => return Err(fail(cx, invalid_value(pointer))),
            };
            let quote = t.quote.unwrap_or(messages::L1StepQuote::Plain);
            match quote {
                messages::L1StepQuote::Plain => {
                    if in_feature && bytes.contains(&b'\'') {
                        return Err(fail(cx, invalid_value(pointer)));
                    }
                    out.push(b'\'');
                    out.extend_from_slice(&bytes);
                    out.push(b'\'');
                }
                messages::L1StepQuote::Backslash => {
                    if !in_feature {
                        return Err(fail(cx, invalid_value(format!("{pointer}/quote"))));
                    }
                    out.extend_from_slice(b"\\'");
                    out.extend_from_slice(&bytes);
                    out.extend_from_slice(b"\\'");
                }
            }
        }
        messages::L1StepValue::Number(n) => {
            if !is_step_number(&n.raw) {
                return Err(fail(cx, invalid_value(format!("{pointer}/raw"))));
            }
            out.extend_from_slice(n.raw.as_bytes());
        }
        messages::L1StepValue::Binary(b) => {
            if !is_step_binary(&b.raw) {
                return Err(fail(cx, invalid_value(format!("{pointer}/raw"))));
            }
            out.push(b'"');
            out.extend_from_slice(b.raw.as_bytes());
            out.push(b'"');
        }
        messages::L1StepValue::Typed(typed) => {
            if !is_step_identifier(&typed.name) {
                return Err(fail(cx, invalid_value(format!("{pointer}/name"))));
            }
            out.extend_from_slice(typed.name.as_bytes());
            out.push(b'(');
            write_step_args(
                &typed.args,
                in_feature,
                depth + 1,
                &format!("{pointer}/args"),
                out,
                cx,
            )?;
            out.push(b')');
        }
        messages::L1StepValue::List(list) => {
            out.push(b'(');
            write_step_args(
                &list.items,
                in_feature,
                depth + 1,
                &format!("{pointer}/items"),
                out,
                cx,
            )?;
            out.push(b')');
        }
        messages::L1StepValue::Token(tok) => {
            if !in_feature {
                return Err(fail(cx, invalid_value(pointer)));
            }
            let bytes = match (&tok.raw_hex, &tok.raw_text) {
                (Some(hex), None) => decode_hex(hex, &format!("{pointer}/raw_hex"), cx)?,
                (None, Some(text)) => {
                    cx.check(Kind::DecodedBytes, text.len() as u64)
                        .map_err(|stop| stopped(cx, stop))?;
                    text.as_bytes().to_vec()
                }
                _ => return Err(fail(cx, invalid_value(pointer))),
            };
            if bytes.is_empty()
                || bytes
                    .iter()
                    .any(|&b| matches!(b, b',' | b')' | b'\r' | b'\n'))
                || bytes.windows(2).any(|w| w == b"*/")
            {
                return Err(fail(cx, invalid_value(pointer)));
            }
            out.extend_from_slice(&bytes);
        }
    }
    Ok(())
}

// =========================================================================
// 各形式の要約・レコード取得・編集適用
// =========================================================================

#[cfg(feature = "drawing")]
fn dxf_key(handle: Option<u64>, name: Option<&[u8]>) -> Option<messages::L1RecordKey> {
    if handle.is_none() && name.is_none() {
        return None;
    }
    Some(messages::L1RecordKey {
        handle: handle.map(|h| format!("{h:X}")),
        instance: None,
        name: name.map(|b| String::from_utf8_lossy(b).into_owned()),
        block: None,
        type_code: None,
    })
}

#[cfg(feature = "drawing")]
fn dxf_summary(
    file: &zumen_acad::DxfFile,
    index: usize,
    section: Option<String>,
    cx: &mut Cx<'_>,
) -> Result<messages::L1RecordSummary, Failed> {
    let Some(record) = file.records().get(index) else {
        return Err(record_missing(index as u64, cx));
    };
    let kind = String::from_utf8_lossy(file.kind(record)).into_owned();
    let handle = file.l1_record_handle(index);
    let name = file.l1_record_name(index);
    let span = file.l1_record_span(index);
    let Some(raw) = file.l1_record_raw_bytes(index, cx).map_err(|_| Failed)? else {
        return Err(record_missing(index as u64, cx));
    };
    let hash = record_hash(&raw, cx)?;
    Ok(messages::L1RecordSummary {
        record: index as u64,
        kind,
        section,
        key: dxf_key(handle, name),
        bytes: span.map(|r| ByteRange {
            start: r.start as u64,
            end: r.end as u64,
        }),
        size: raw.len() as u64,
        hash,
    })
}

#[cfg(feature = "drawing")]
fn dwg_summary(
    file: &zumen_acad::DwgFile,
    index: usize,
    cx: &mut Cx<'_>,
) -> Result<messages::L1RecordSummary, Failed> {
    let Some(info) = file.l1_entry_info(index) else {
        return Err(record_missing(index as u64, cx));
    };
    let hash = record_hash(info.raw_bytes, cx)?;
    Ok(messages::L1RecordSummary {
        record: index as u64,
        kind: info.kind,
        section: Some(info.section.to_string()),
        key: Some(messages::L1RecordKey {
            handle: Some(format!("{:X}", info.handle)),
            instance: None,
            name: None,
            block: None,
            type_code: Some(u64::from(info.type_code)),
        }),
        bytes: Some(ByteRange {
            start: info.span.start as u64,
            end: info.span.end as u64,
        }),
        size: info.raw_bytes.len() as u64,
        hash,
    })
}

#[cfg(feature = "drawing")]
fn jww_summary(
    file: &zumen_jww::JwwFile,
    index: usize,
    cx: &mut Cx<'_>,
) -> Result<messages::L1RecordSummary, Failed> {
    let Some(record) = file.records().get(index) else {
        return Err(record_missing(index as u64, cx));
    };
    let kind = String::from_utf8_lossy(file.kind_name(record)).into_owned();
    let section = file.l1_section(index);
    let image_name = file
        .l1_image_name(index)
        .map(|raw| String::from_utf8_lossy(&raw).into_owned());
    let block = record.block().map(|b| b as u64);
    let key = if block.is_some() || image_name.is_some() {
        Some(messages::L1RecordKey {
            handle: None,
            instance: None,
            name: image_name,
            block,
            type_code: None,
        })
    } else {
        None
    };
    let span = record.span();
    let raw = file.bytes(span.clone());
    let hash = record_hash(raw, cx)?;
    Ok(messages::L1RecordSummary {
        record: index as u64,
        kind,
        section,
        key,
        bytes: Some(ByteRange {
            start: span.start as u64,
            end: span.end as u64,
        }),
        size: raw.len() as u64,
        hash,
    })
}

#[cfg(feature = "drawing")]
fn sxf_summary(
    file: &zumen_sxf::SxfFile,
    index: usize,
    section: Option<&'static str>,
    cx: &mut Cx<'_>,
) -> Result<messages::L1RecordSummary, Failed> {
    let Some(record) = file.records().get(index) else {
        return Err(record_missing(index as u64, cx));
    };
    let kind = String::from_utf8_lossy(file.kind(record)).into_owned();
    let span = record.span();
    let raw = file.bytes(span.clone());
    let hash = record_hash(raw, cx)?;
    let key = record.id().map(|id| messages::L1RecordKey {
        handle: None,
        instance: Some(id.to_string()),
        name: None,
        block: None,
        type_code: None,
    });
    Ok(messages::L1RecordSummary {
        record: index as u64,
        kind,
        section: section.map(str::to_string),
        key,
        bytes: Some(ByteRange {
            start: span.start as u64,
            end: span.end as u64,
        }),
        size: raw.len() as u64,
        hash,
    })
}

#[cfg(feature = "bim")]
fn ifc_summary(
    file: &zumen_ifc::IfcFile,
    index: usize,
    section: Option<&'static str>,
    cx: &mut Cx<'_>,
) -> Result<messages::L1RecordSummary, Failed> {
    let Some(record) = file.records().get(index) else {
        return Err(record_missing(index as u64, cx));
    };
    let kind_bytes = record
        .first_name()
        .map(|range| file.bytes(range))
        .unwrap_or_default();
    let kind = String::from_utf8_lossy(kind_bytes).into_owned();
    let span = record.span();
    let raw = file.bytes(span.clone());
    let hash = record_hash(raw, cx)?;
    let key = record.id().map(|id| messages::L1RecordKey {
        handle: None,
        instance: Some(id.to_string()),
        name: None,
        block: None,
        type_code: None,
    });
    Ok(messages::L1RecordSummary {
        record: index as u64,
        kind,
        section: section.map(str::to_string),
        key,
        bytes: Some(ByteRange {
            start: span.start as u64,
            end: span.end as u64,
        }),
        size: raw.len() as u64,
        hash,
    })
}

#[cfg(feature = "drawing")]
fn map_acad_error(format: &str, error: AcadL1Error, cx: &mut Cx<'_>) -> Failed {
    match error {
        AcadL1Error::MissingRecord(record) => record_missing(record as u64, cx),
        AcadL1Error::UnsupportedVersion(version) => fail(
            cx,
            Diagnostic::new(codes::DWG_EDIT_UNSUPPORTED).with("version", version),
        ),
        AcadL1Error::Unsupported { edit, reason } => edit_unsupported(format, edit, reason, cx),
        AcadL1Error::Invalid(reason) => edit_invalid(format, reason, cx),
        AcadL1Error::Stopped(stop) => stopped(cx, stop),
    }
}

#[cfg(feature = "drawing")]
fn map_jww_error(error: JwwL1Error, cx: &mut Cx<'_>) -> Failed {
    match error {
        JwwL1Error::MissingRecord(record) => record_missing(record as u64, cx),
        JwwL1Error::Unsupported { edit, reason } => edit_unsupported("jww", edit, reason, cx),
        JwwL1Error::Invalid(reason) => edit_invalid("jww", reason, cx),
        JwwL1Error::Stopped(stop) => stopped(cx, stop),
    }
}

#[cfg(feature = "drawing")]
fn map_sxf_error(error: SxfL1Error, cx: &mut Cx<'_>) -> Failed {
    match error {
        SxfL1Error::MissingRecord(record) => record_missing(record as u64, cx),
        SxfL1Error::Unsupported { edit, reason } => edit_unsupported("sxf", edit, reason, cx),
        SxfL1Error::Invalid(reason) => edit_invalid("sxf", reason, cx),
        SxfL1Error::Stopped(stop) => stopped(cx, stop),
    }
}

#[cfg(feature = "bim")]
fn map_ifc_error(error: IfcL1Error, cx: &mut Cx<'_>) -> Failed {
    match error {
        IfcL1Error::MissingRecord(record) => record_missing(record as u64, cx),
        IfcL1Error::Unsupported { edit, reason } => edit_unsupported("ifc", edit, reason, cx),
        IfcL1Error::Invalid(reason) => edit_invalid("ifc", reason, cx),
        IfcL1Error::Stopped(stop) => stopped(cx, stop),
    }
}

fn step_newline(src: &[u8]) -> &'static [u8] {
    match src.iter().position(|&b| b == b'\n') {
        Some(n) if n > 0 && src.get(n - 1) == Some(&b'\r') => b"\r\n",
        _ => b"\n",
    }
}

impl Session {
    /// 開いた DXF・DWG・JWW・SXF・IFC の L1 レコード一覧をページ取得する
    pub(super) fn l1_records(
        &self,
        request: &messages::L1RecordsRequest,
        cx: &mut Cx<'_>,
    ) -> Result<messages::L1RecordsResult, Failed> {
        if !name::is_safe(&request.doc) {
            return Err(fail(cx, invalid_value("/doc")));
        }
        if request.handle.is_some() && request.instance.is_some() {
            return Err(fail(cx, invalid_value("/instance")));
        }
        let handle = match request.handle.as_deref() {
            Some(raw) => Some(parse_handle(raw, "/handle", cx)?),
            None => None,
        };
        let instance = match request.instance.as_deref() {
            Some(raw) => Some(parse_instance(raw, "/instance", false, cx)?),
            None => None,
        };
        let filter = RecordFilter {
            section: request.section.as_deref(),
            kinds: request.kinds.as_deref(),
            handle,
            instance,
        };
        let start = request.offset.unwrap_or(0);
        let limit = request.limit.unwrap_or(L1_RECORDS_LIMIT);
        let end = start.saturating_add(limit);

        let document = self.document(&request.doc, cx)?;
        match document {
            #[cfg(feature = "drawing")]
            Document::Drawing { file, hash } => {
                let doc_hash = file.current_hash(*hash, cx)?.to_string();
                let drawing_file = file.file(cx).map_err(|_| Failed)?;
                match drawing_file {
                    DrawingFile::Dxf(dxf) => {
                        let sections = dxf.l1_sections(cx).map_err(|_| Failed)?;
                        let mut items = Vec::new();
                        let mut total = 0u64;
                        for (idx, record) in dxf.records().iter().enumerate() {
                            cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
                            let section = sections
                                .get(idx)
                                .and_then(Option::as_deref)
                                .map(|b| String::from_utf8_lossy(b).into_owned());
                            let kind = String::from_utf8_lossy(dxf.kind(record));
                            let rec_handle = dxf.l1_record_handle(idx);
                            if !filter.matches(section.as_deref(), &kind, rec_handle, None) {
                                continue;
                            }
                            if total >= start && total < end {
                                items.push(dxf_summary(dxf, idx, section, cx)?);
                            }
                            total += 1;
                        }
                        Ok(messages::L1RecordsResult {
                            doc: request.doc.clone(),
                            format: "dxf".to_string(),
                            hash: doc_hash,
                            items,
                            total,
                            next_offset: (end < total).then_some(end),
                        })
                    }
                    DrawingFile::Dwg(dwg) => {
                        let count = dwg.entry_count();
                        let mut items = Vec::new();
                        let mut total = 0u64;
                        for idx in 0..count {
                            cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
                            let Some(info) = dwg.l1_entry_info(idx) else {
                                continue;
                            };
                            if !filter.matches(
                                Some(info.section),
                                &info.kind,
                                Some(info.handle),
                                None,
                            ) {
                                continue;
                            }
                            if total >= start && total < end {
                                items.push(dwg_summary(dwg, idx, cx)?);
                            }
                            total += 1;
                        }
                        Ok(messages::L1RecordsResult {
                            doc: request.doc.clone(),
                            format: "dwg".to_string(),
                            hash: doc_hash,
                            items,
                            total,
                            next_offset: (end < total).then_some(end),
                        })
                    }
                    DrawingFile::Jww(jww) => {
                        let mut items = Vec::new();
                        let mut total = 0u64;
                        for (idx, record) in jww.records().iter().enumerate() {
                            cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
                            let section = jww.l1_section(idx);
                            let kind = String::from_utf8_lossy(jww.kind_name(record));
                            if !filter.matches(section.as_deref(), &kind, None, None) {
                                continue;
                            }
                            if total >= start && total < end {
                                items.push(jww_summary(jww, idx, cx)?);
                            }
                            total += 1;
                        }
                        Ok(messages::L1RecordsResult {
                            doc: request.doc.clone(),
                            format: "jww".to_string(),
                            hash: doc_hash,
                            items,
                            total,
                            next_offset: (end < total).then_some(end),
                        })
                    }
                    DrawingFile::Sxf(sxf, ..) => {
                        let sections = sxf.l1_sections(cx).map_err(|_| Failed)?;
                        let mut items = Vec::new();
                        let mut total = 0u64;
                        for (idx, record) in sxf.records().iter().enumerate() {
                            cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
                            let section = sections.get(idx).copied().flatten();
                            let kind = String::from_utf8_lossy(sxf.kind(record));
                            if !filter.matches(section, &kind, None, record.id()) {
                                continue;
                            }
                            if total >= start && total < end {
                                items.push(sxf_summary(sxf, idx, section, cx)?);
                            }
                            total += 1;
                        }
                        Ok(messages::L1RecordsResult {
                            doc: request.doc.clone(),
                            format: "sxf".to_string(),
                            hash: doc_hash,
                            items,
                            total,
                            next_offset: (end < total).then_some(end),
                        })
                    }
                    _ => Err(fail(cx, unsupported(&request.doc, self.op))),
                }
            }
            #[cfg(feature = "bim")]
            Document::Building { model, .. } => {
                let Some(ifc) = model.file.as_ref() else {
                    return Err(fail(cx, unsupported(&request.doc, self.op)));
                };
                let doc_hash = model.hash.to_string();
                let sections = ifc.l1_sections(cx).map_err(|_| Failed)?;
                let mut items = Vec::new();
                let mut total = 0u64;
                for (idx, record) in ifc.records().iter().enumerate() {
                    cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
                    let section = sections.get(idx).copied().flatten();
                    let kind_bytes = record
                        .first_name()
                        .map(|r| ifc.bytes(r))
                        .unwrap_or_default();
                    let kind = String::from_utf8_lossy(kind_bytes);
                    if !filter.matches(section, &kind, None, record.id()) {
                        continue;
                    }
                    if total >= start && total < end {
                        items.push(ifc_summary(ifc, idx, section, cx)?);
                    }
                    total += 1;
                }
                Ok(messages::L1RecordsResult {
                    doc: request.doc.clone(),
                    format: "ifc".to_string(),
                    hash: doc_hash,
                    items,
                    total,
                    next_offset: (end < total).then_some(end),
                })
            }
            _ => Err(fail(cx, unsupported(&request.doc, self.op))),
        }
    }

    /// 指定した L1 レコードの生フィールドと原本バイト列（文字コード変換なし）を返す
    pub(super) fn l1_record(
        &self,
        request: &messages::L1RecordRequest,
        cx: &mut Cx<'_>,
    ) -> Result<messages::L1RecordResult, Failed> {
        if !name::is_safe(&request.doc) {
            return Err(fail(cx, invalid_value("/doc")));
        }
        let document = self.document(&request.doc, cx)?;
        match document {
            #[cfg(feature = "drawing")]
            Document::Drawing { file, hash } => {
                let doc_hash = file.current_hash(*hash, cx)?.to_string();
                let drawing_file = file.file(cx).map_err(|_| Failed)?;
                match drawing_file {
                    DrawingFile::Dxf(dxf) => {
                        let idx = to_usize_record(request.record, dxf.records().len(), cx)?;
                        let sections = dxf.l1_sections(cx).map_err(|_| Failed)?;
                        let section = sections
                            .get(idx)
                            .and_then(Option::as_deref)
                            .map(|b| String::from_utf8_lossy(b).into_owned());
                        let summary = dxf_summary(dxf, idx, section, cx)?;
                        let Some(raw) = dxf.l1_record_raw_bytes(idx, cx).map_err(|_| Failed)?
                        else {
                            return Err(record_missing(request.record, cx));
                        };
                        let raw_bytes = encode_hex(&raw, cx)?;
                        let Some(record) = dxf.records().get(idx) else {
                            return Err(record_missing(request.record, cx));
                        };
                        let binary = dxf.is_binary();
                        let mut tags = Vec::with_capacity(record.tags().len());
                        for (ti, tag) in record.tags().iter().enumerate() {
                            cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
                            let val = dxf.value(tag);
                            let value_hex = encode_hex(val, cx)?;
                            let value_text = utf8_exact(val);
                            let bytes = if binary {
                                None
                            } else {
                                dxf.l1_tag_span(idx, ti).map(|r| ByteRange {
                                    start: r.start as u64,
                                    end: r.end as u64,
                                })
                            };
                            tags.push(messages::L1DxfTag {
                                code: i64::from(tag.code()),
                                value_hex,
                                value_text,
                                bytes,
                            });
                        }
                        Ok(messages::L1RecordResult {
                            doc: request.doc.clone(),
                            format: "dxf".to_string(),
                            hash: doc_hash,
                            summary,
                            raw_bytes,
                            data: messages::L1RecordData::Dxf(messages::L1DxfRecord {
                                binary,
                                tags,
                            }),
                        })
                    }
                    DrawingFile::Dwg(dwg) => {
                        let idx = to_usize_record(request.record, dwg.entry_count(), cx)?;
                        let summary = dwg_summary(dwg, idx, cx)?;
                        let Some(info) = dwg.l1_entry_info(idx) else {
                            return Err(record_missing(request.record, cx));
                        };
                        let raw_bytes = encode_hex(info.raw_bytes, cx)?;
                        let object_data_hex = encode_hex(info.object_data, cx)?;
                        let decoded_tags = dwg.l1_entry_tags(idx, cx).map_err(|_| Failed)?;
                        let mut tags = Vec::with_capacity(decoded_tags.len());
                        for (code, val) in decoded_tags {
                            cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
                            let value_hex = encode_hex(&val, cx)?;
                            let value_text = utf8_exact(&val);
                            tags.push(messages::L1DxfTag {
                                code: i64::from(code),
                                value_hex,
                                value_text,
                                bytes: None,
                            });
                        }
                        Ok(messages::L1RecordResult {
                            doc: request.doc.clone(),
                            format: "dwg".to_string(),
                            hash: doc_hash,
                            summary,
                            raw_bytes,
                            data: messages::L1RecordData::Dwg(messages::L1DwgRecord {
                                version: String::from_utf8_lossy(dwg.version()).into_owned(),
                                code_page: u64::from(dwg.code_page()),
                                handle: format!("{:X}", info.handle),
                                type_code: u64::from(info.type_code),
                                handles_bit_offset: info.handles_bit_offset.map(|v| v as u64),
                                object_data_hex,
                                tags: Some(tags),
                            }),
                        })
                    }
                    DrawingFile::Jww(jww) => {
                        let idx = to_usize_record(request.record, jww.records().len(), cx)?;
                        let summary = jww_summary(jww, idx, cx)?;
                        let Some(record) = jww.records().get(idx) else {
                            return Err(record_missing(request.record, cx));
                        };
                        let raw = jww.bytes(record.span());
                        let raw_bytes = encode_hex(raw, cx)?;
                        let body_range = record.body();
                        let body = jww.bytes(body_range.clone());
                        let body_hex = encode_hex(body, cx)?;
                        let record_kind = match record.kind() {
                            zumen_jww::RecordKind::Header => messages::L1JwwRecordKind::Header,
                            zumen_jww::RecordKind::Entity => messages::L1JwwRecordKind::Entity,
                            zumen_jww::RecordKind::Block => messages::L1JwwRecordKind::Block,
                            zumen_jww::RecordKind::Null => messages::L1JwwRecordKind::Null,
                            zumen_jww::RecordKind::ImageCount => {
                                messages::L1JwwRecordKind::ImageCount
                            }
                            zumen_jww::RecordKind::Image => messages::L1JwwRecordKind::Image,
                            zumen_jww::RecordKind::Trailer => messages::L1JwwRecordKind::Trailer,
                        };
                        let (tag_kind, class_name, class_schema) = match jww.l1_tag_info(idx) {
                            Some((tag, name, schema)) => (
                                Some(match tag {
                                    zumen_jww::Tag::New => messages::L1JwwTagKind::New,
                                    zumen_jww::Tag::Known => messages::L1JwwTagKind::Known,
                                    zumen_jww::Tag::Big => messages::L1JwwTagKind::Big,
                                }),
                                Some(String::from_utf8_lossy(name).into_owned()),
                                Some(u64::from(schema)),
                            ),
                            None => (None, None, None),
                        };
                        let raw_fields = jww.l1_fields(idx);
                        let mut fields = Vec::with_capacity(raw_fields.len());
                        for (name, val) in raw_fields {
                            cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
                            let value = match val {
                                JwwFieldValue::Int(v) => {
                                    messages::L1FieldValue::Int(messages::L1FieldInt { value: v })
                                }
                                JwwFieldValue::Float(v) if v.is_finite() => {
                                    messages::L1FieldValue::Float(messages::L1FieldFloat {
                                        value: if v == 0.0 { 0.0 } else { v },
                                    })
                                }
                                JwwFieldValue::Float(v) => {
                                    messages::L1FieldValue::Bytes(messages::L1FieldBytes {
                                        hex: encode_hex(&v.to_le_bytes(), cx)?,
                                    })
                                }
                                JwwFieldValue::Text(v) => {
                                    messages::L1FieldValue::Text(messages::L1FieldText { value: v })
                                }
                                JwwFieldValue::Bytes(v) => {
                                    messages::L1FieldValue::Bytes(messages::L1FieldBytes {
                                        hex: encode_hex(&v, cx)?,
                                    })
                                }
                            };
                            fields.push(messages::L1NamedField { name, value });
                        }
                        Ok(messages::L1RecordResult {
                            doc: request.doc.clone(),
                            format: "jww".to_string(),
                            hash: doc_hash,
                            summary,
                            raw_bytes,
                            data: messages::L1RecordData::Jww(messages::L1JwwRecord {
                                version: u64::from(jww.version()),
                                record_kind,
                                class_name,
                                class_schema,
                                tag_kind,
                                block_record: record.block().map(|b| b as u64),
                                body_bytes: ByteRange {
                                    start: body_range.start as u64,
                                    end: body_range.end as u64,
                                },
                                body_hex,
                                fields: (!fields.is_empty()).then_some(fields),
                            }),
                        })
                    }
                    DrawingFile::Sxf(sxf, ..) => {
                        let idx = to_usize_record(request.record, sxf.records().len(), cx)?;
                        let sections = sxf.l1_sections(cx).map_err(|_| Failed)?;
                        let summary =
                            sxf_summary(sxf, idx, sections.get(idx).copied().flatten(), cx)?;
                        let Some(record) = sxf.records().get(idx) else {
                            return Err(record_missing(request.record, cx));
                        };
                        let raw = sxf.bytes(record.span());
                        let raw_bytes = encode_hex(raw, cx)?;
                        let mode = match sxf.mode() {
                            zumen_sxf::Mode::Sfc => messages::L1StepMode::SxfSfc,
                            zumen_sxf::Mode::P21 => messages::L1StepMode::SxfP21,
                        };
                        let parts = step_parts_to_messages(sxf.raw_bytes(), record.parts(), cx)?;
                        Ok(messages::L1RecordResult {
                            doc: request.doc.clone(),
                            format: "sxf".to_string(),
                            hash: doc_hash,
                            summary,
                            raw_bytes,
                            data: messages::L1RecordData::Step(messages::L1StepRecord {
                                mode,
                                form: step_form_to_message(record.form()),
                                instance: record.id().map(|id| id.to_string()),
                                sfc_marker: sxf.l1_sfc_marker(record).map(str::to_string),
                                parts,
                            }),
                        })
                    }
                    _ => Err(fail(cx, unsupported(&request.doc, self.op))),
                }
            }
            #[cfg(feature = "bim")]
            Document::Building { model, .. } => {
                let Some(ifc) = model.file.as_ref() else {
                    return Err(fail(cx, unsupported(&request.doc, self.op)));
                };
                let doc_hash = model.hash.to_string();
                let idx = to_usize_record(request.record, ifc.records().len(), cx)?;
                let sections = ifc.l1_sections(cx).map_err(|_| Failed)?;
                let summary = ifc_summary(ifc, idx, sections.get(idx).copied().flatten(), cx)?;
                let Some(record) = ifc.records().get(idx) else {
                    return Err(record_missing(request.record, cx));
                };
                let raw = ifc.bytes(record.span());
                let raw_bytes = encode_hex(raw, cx)?;
                let parts = step_parts_to_messages(ifc.raw_bytes(), record.parts(), cx)?;
                Ok(messages::L1RecordResult {
                    doc: request.doc.clone(),
                    format: "ifc".to_string(),
                    hash: doc_hash,
                    summary,
                    raw_bytes,
                    data: messages::L1RecordData::Step(messages::L1StepRecord {
                        mode: messages::L1StepMode::Ifc,
                        form: step_form_to_message(record.form()),
                        instance: record.id().map(|id| id.to_string()),
                        sfc_marker: None,
                        parts,
                    }),
                })
            }
            _ => Err(fail(cx, unsupported(&request.doc, self.op))),
        }
    }

    /// L1 トランザクション編集を原子的に適用する。失敗時は文書を一切変えず、成功時は L2 キャッシュと常駐文書エンジンを再同期する
    pub(super) fn l1_apply(
        &mut self,
        request: &messages::L1ApplyRequest,
        cx: &mut Cx<'_>,
    ) -> Result<messages::L1ApplyResult, Failed> {
        if !name::is_safe(&request.doc) {
            return Err(fail(cx, invalid_value("/doc")));
        }

        let (new_doc, format, new_hash_str, bytes, record_count, records_shifted) = {
            let document = self.document(&request.doc, cx)?;
            match document {
                #[cfg(feature = "drawing")]
                Document::Drawing { file, hash } => {
                    let current_hash = file.current_hash(*hash, cx)?.to_string();
                    let drawing_file = file.file(cx).map_err(|_| Failed)?;
                    // まず L1 編集に対応する形式かを確かめる
                    let is_supported = matches!(
                        drawing_file,
                        DrawingFile::Dxf(_)
                            | DrawingFile::Dwg(_)
                            | DrawingFile::Jww(_)
                            | DrawingFile::Sxf(..)
                    );
                    if !is_supported {
                        return Err(fail(cx, unsupported(&request.doc, self.op)));
                    }
                    if request.hash != current_hash {
                        return Err(fail(cx, Diagnostic::new(codes::CHANGE_DOCUMENT_STALE)));
                    }
                    match drawing_file {
                        DrawingFile::Dxf(dxf) => {
                            let edits = prepare_dxf_edits(dxf, &request.edits, cx)?;
                            let (new_dxf, bytes, shifted) = dxf
                                .l1_apply(&edits, cx)
                                .map_err(|e| map_acad_error("dxf", e, cx))?;
                            let new_hash = Hash::document_checked(&bytes, cx)
                                .map_err(|stop| stopped(cx, stop))?;
                            let count = new_dxf.records().len() as u64;
                            let doc = Document::Drawing {
                                file: Resident::new(Box::new(DrawingFile::Dxf(new_dxf))),
                                hash: new_hash,
                            };
                            (doc, "dxf", new_hash.to_string(), bytes, count, shifted)
                        }
                        DrawingFile::Dwg(dwg) => {
                            let edits = prepare_dwg_edits(dwg, &request.edits, cx)?;
                            let (new_dwg, bytes, shifted) = dwg
                                .l1_apply(&edits, cx)
                                .map_err(|e| map_acad_error("dwg", e, cx))?;
                            let new_hash = Hash::document_checked(&bytes, cx)
                                .map_err(|stop| stopped(cx, stop))?;
                            let count = new_dwg.entry_count() as u64;
                            let doc = Document::Drawing {
                                file: Resident::new(Box::new(DrawingFile::Dwg(new_dwg))),
                                hash: new_hash,
                            };
                            (doc, "dwg", new_hash.to_string(), bytes, count, shifted)
                        }
                        DrawingFile::Jww(jww) => {
                            let edits = prepare_jww_edits(jww, &request.edits, cx)?;
                            let (new_jww, bytes, shifted) =
                                jww.l1_apply(&edits, cx).map_err(|e| map_jww_error(e, cx))?;
                            let new_hash = Hash::document_checked(&bytes, cx)
                                .map_err(|stop| stopped(cx, stop))?;
                            let count = new_jww.records().len() as u64;
                            let doc = Document::Drawing {
                                file: Resident::new(Box::new(DrawingFile::Jww(new_jww))),
                                hash: new_hash,
                            };
                            (doc, "jww", new_hash.to_string(), bytes, count, shifted)
                        }
                        DrawingFile::Sxf(sxf, archive, attributes) => {
                            let edits = prepare_sxf_edits(sxf, &request.edits, cx)?;
                            let (new_sxf, mut bytes, shifted) =
                                sxf.l1_apply(&edits, cx).map_err(|e| map_sxf_error(e, cx))?;
                            if let Some(packed) = archive.as_deref() {
                                bytes = packed.write(&bytes).ok_or_else(|| {
                                    fail(cx, Diagnostic::new(codes::SXF_ARCHIVE_UNSUPPORTED))
                                })?;
                            }
                            let new_hash = Hash::document_checked(&bytes, cx)
                                .map_err(|stop| stopped(cx, stop))?;
                            let count = new_sxf.records().len() as u64;
                            let doc = Document::Drawing {
                                file: Resident::new(Box::new(DrawingFile::Sxf(
                                    new_sxf,
                                    archive.clone(),
                                    attributes.clone(),
                                ))),
                                hash: new_hash,
                            };
                            (doc, "sxf", new_hash.to_string(), bytes, count, shifted)
                        }
                        _ => return Err(fail(cx, unsupported(&request.doc, self.op))),
                    }
                }
                #[cfg(feature = "bim")]
                Document::Building { model, .. } => {
                    let Some(ifc) = model.file.as_ref() else {
                        return Err(fail(cx, unsupported(&request.doc, self.op)));
                    };
                    if request.hash != model.hash.to_string() {
                        return Err(fail(cx, Diagnostic::new(codes::CHANGE_DOCUMENT_STALE)));
                    }
                    let edits = prepare_ifc_edits(ifc, &request.edits, cx)?;
                    let (new_ifc, spf, shifted) =
                        ifc.l1_apply(&edits, cx).map_err(|e| map_ifc_error(e, cx))?;
                    let mut quiet = Diagnostics::with_max_places(cx.diag.max_places());
                    let lifted = {
                        let mut inner = Cx::new(cx.budget, &mut quiet, cx.cancel);
                        zumen_sdk::Lift::lift(&new_ifc, &mut inner)
                    };
                    let building = match lifted {
                        Ok(building) => building,
                        Err(zumen_sdk::Error::Stopped(stop)) => return Err(stopped(cx, stop)),
                        Err(_) => {
                            return Err(edit_invalid(
                                "ifc",
                                "edited IFC could not be lifted to building model",
                                cx,
                            ));
                        }
                    };
                    let bytes = match &model.entry {
                        Some(entry) => {
                            zumen_zip::write(&[(entry.as_str(), &spf)]).ok_or_else(|| {
                                edit_invalid("ifc", "edited ifcZIP exceeds ZIP archive limits", cx)
                            })?
                        }
                        None => spf,
                    };
                    let new_hash = zumen_building::Hash::document_checked(&bytes, cx)
                        .map_err(|stop| stopped(cx, stop))?;
                    let count = new_ifc.records().len() as u64;
                    let updated_model = building::Model {
                        format: model.format,
                        file: Some(new_ifc),
                        stbridge: None,
                        building,
                        hash: new_hash,
                        entry: model.entry.clone(),
                        live: building::Live::Absent,
                        plugin: None,
                    };
                    let new_doc = Document::from_building(updated_model, cx)?;
                    (new_doc, "ifc", new_hash.to_string(), bytes, count, shifted)
                }
                _ => return Err(fail(cx, unsupported(&request.doc, self.op))),
            }
        };

        // すべての検証・書き戻し・L2 再構築が成功してから文書を差し替え、blob を登録する
        self.docs.insert(request.doc.clone(), new_doc);
        self.blobs.push(Some(Blob {
            kind: BlobKind::File,
            bytes,
        }));
        Ok(messages::L1ApplyResult {
            doc: request.doc.clone(),
            format: format.to_string(),
            hash: new_hash_str,
            applied: request.edits.len() as u64,
            record_count,
            records_shifted,
        })
    }
}

#[cfg(feature = "drawing")]
fn prepare_dxf_edits(
    file: &zumen_acad::DxfFile,
    edits: &[messages::L1Edit],
    cx: &mut Cx<'_>,
) -> Result<Vec<DxfL1Edit>, Failed> {
    let count = file.records().len();
    let mut out = Vec::with_capacity(edits.len());
    for (idx, edit) in edits.iter().enumerate() {
        cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
        match edit {
            messages::L1Edit::Replace(e) => {
                let rec = to_usize_record(e.record, count, cx)?;
                let Some(current_raw) = file.l1_record_raw_bytes(rec, cx).map_err(|_| Failed)?
                else {
                    return Err(record_missing(e.record, cx));
                };
                if e.hash != record_hash(&current_raw, cx)? {
                    return Err(record_stale(e.record, cx));
                }
                match replace_payload(e, idx, cx)? {
                    ReplacePayload::Raw(hex) => {
                        let bytes = decode_hex(hex, &format!("/edits/{idx}/raw_bytes_hex"), cx)?;
                        out.push(DxfL1Edit::ReplaceRaw { record: rec, bytes });
                    }
                    ReplacePayload::DxfTags(tags) => {
                        let decoded = decode_dxf_tags(tags, &format!("/edits/{idx}/dxf_tags"), cx)?;
                        out.push(DxfL1Edit::ReplaceTags {
                            record: rec,
                            tags: decoded,
                        });
                    }
                    ReplacePayload::Body(_) => {
                        return Err(edit_unsupported(
                            "dxf",
                            "replace",
                            "body_hex is not used for DXF; use dxf_tags or raw_bytes_hex",
                            cx,
                        ));
                    }
                    ReplacePayload::Step(_) => {
                        return Err(edit_unsupported(
                            "dxf",
                            "replace",
                            "step is not used for DXF; use dxf_tags or raw_bytes_hex",
                            cx,
                        ));
                    }
                }
            }
            messages::L1Edit::Remove(e) => {
                let rec = to_usize_record(e.record, count, cx)?;
                let Some(current_raw) = file.l1_record_raw_bytes(rec, cx).map_err(|_| Failed)?
                else {
                    return Err(record_missing(e.record, cx));
                };
                if e.hash != record_hash(&current_raw, cx)? {
                    return Err(record_stale(e.record, cx));
                }
                out.push(DxfL1Edit::Remove { record: rec });
            }
            messages::L1Edit::Insert(e) => {
                let Some(before_u64) = e.before else {
                    return Err(fail(cx, invalid_value(format!("/edits/{idx}/before"))));
                };
                let before = to_usize_record(before_u64, count, cx)?;
                if e.handle.is_some()
                    || e.class_name.is_some()
                    || e.class_schema.is_some()
                    || e.block_record.is_some()
                {
                    return Err(fail(cx, invalid_value(format!("/edits/{idx}"))));
                }
                match insert_payload(e, idx, cx)? {
                    InsertPayload::Raw(hex) => {
                        let bytes = decode_hex(hex, &format!("/edits/{idx}/raw_bytes_hex"), cx)?;
                        out.push(DxfL1Edit::InsertRaw { before, bytes });
                    }
                    InsertPayload::DxfTags(tags) => {
                        let decoded = decode_dxf_tags(tags, &format!("/edits/{idx}/dxf_tags"), cx)?;
                        out.push(DxfL1Edit::InsertTags {
                            before,
                            tags: decoded,
                        });
                    }
                    InsertPayload::Body(_) => {
                        return Err(edit_unsupported(
                            "dxf",
                            "insert",
                            "body_hex is not used for DXF; use dxf_tags or raw_bytes_hex",
                            cx,
                        ));
                    }
                    InsertPayload::Step(_) => {
                        return Err(edit_unsupported(
                            "dxf",
                            "insert",
                            "step is not used for DXF; use dxf_tags or raw_bytes_hex",
                            cx,
                        ));
                    }
                }
            }
        }
    }
    Ok(out)
}

#[cfg(feature = "drawing")]
fn prepare_dwg_edits(
    file: &zumen_acad::DwgFile,
    edits: &[messages::L1Edit],
    cx: &mut Cx<'_>,
) -> Result<Vec<DwgL1Edit>, Failed> {
    let count = file.entry_count();
    let mut out = Vec::with_capacity(edits.len());
    for (idx, edit) in edits.iter().enumerate() {
        cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
        match edit {
            messages::L1Edit::Replace(e) => {
                let rec = to_usize_record(e.record, count, cx)?;
                let Some(current_raw) = file.l1_entry_bytes(rec) else {
                    return Err(record_missing(e.record, cx));
                };
                if e.hash != record_hash(current_raw, cx)? {
                    return Err(record_stale(e.record, cx));
                }
                match replace_payload(e, idx, cx)? {
                    ReplacePayload::Body(hex) => {
                        let object_data = decode_hex(hex, &format!("/edits/{idx}/body_hex"), cx)?;
                        out.push(DwgL1Edit::ReplaceBody {
                            record: rec,
                            object_data,
                        });
                    }
                    ReplacePayload::DxfTags(tags) => {
                        let decoded = decode_dxf_tags(tags, &format!("/edits/{idx}/dxf_tags"), cx)?;
                        out.push(DwgL1Edit::ReplaceTags {
                            record: rec,
                            tags: decoded,
                        });
                    }
                    ReplacePayload::Raw(_) => {
                        return Err(edit_unsupported(
                            "dwg",
                            "replace",
                            "use body_hex (object_data_hex) or dxf_tags for DWG",
                            cx,
                        ));
                    }
                    ReplacePayload::Step(_) => {
                        return Err(edit_unsupported(
                            "dwg",
                            "replace",
                            "step is not used for DWG",
                            cx,
                        ));
                    }
                }
            }
            messages::L1Edit::Remove(e) => {
                let rec = to_usize_record(e.record, count, cx)?;
                let Some(current_raw) = file.l1_entry_bytes(rec) else {
                    return Err(record_missing(e.record, cx));
                };
                if e.hash != record_hash(current_raw, cx)? {
                    return Err(record_stale(e.record, cx));
                }
                out.push(DwgL1Edit::Remove { record: rec });
            }
            messages::L1Edit::Insert(e) => {
                if e.class_name.is_some() || e.class_schema.is_some() || e.block_record.is_some() {
                    return Err(fail(cx, invalid_value(format!("/edits/{idx}"))));
                }
                if e.before.is_some() {
                    return Err(edit_unsupported(
                        "dwg",
                        "insert",
                        "DWG records are ordered by handle; omit before",
                        cx,
                    ));
                }
                let Some(handle_str) = e.handle.as_deref() else {
                    return Err(fail(cx, invalid_value(format!("/edits/{idx}/handle"))));
                };
                let handle = parse_handle(handle_str, &format!("/edits/{idx}/handle"), cx)?;
                match insert_payload(e, idx, cx)? {
                    InsertPayload::Body(hex) => {
                        let object_data = decode_hex(hex, &format!("/edits/{idx}/body_hex"), cx)?;
                        out.push(DwgL1Edit::InsertBody {
                            handle,
                            object_data,
                        });
                    }
                    InsertPayload::Raw(_) | InsertPayload::DxfTags(_) | InsertPayload::Step(_) => {
                        return Err(edit_unsupported(
                            "dwg",
                            "insert",
                            "use body_hex with handle for DWG insert",
                            cx,
                        ));
                    }
                }
            }
        }
    }
    Ok(out)
}

#[cfg(feature = "drawing")]
fn prepare_jww_edits(
    file: &zumen_jww::JwwFile,
    edits: &[messages::L1Edit],
    cx: &mut Cx<'_>,
) -> Result<Vec<JwwL1Edit>, Failed> {
    let count = file.records().len();
    let mut out = Vec::with_capacity(edits.len());
    for (idx, edit) in edits.iter().enumerate() {
        cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
        match edit {
            messages::L1Edit::Replace(e) => {
                let rec = to_usize_record(e.record, count, cx)?;
                let Some(found) = file.records().get(rec) else {
                    return Err(record_missing(e.record, cx));
                };
                let current_raw = file.bytes(found.span());
                if e.hash != record_hash(current_raw, cx)? {
                    return Err(record_stale(e.record, cx));
                }
                match replace_payload(e, idx, cx)? {
                    ReplacePayload::Raw(hex) => {
                        let bytes = decode_hex(hex, &format!("/edits/{idx}/raw_bytes_hex"), cx)?;
                        out.push(JwwL1Edit::ReplaceRaw { record: rec, bytes });
                    }
                    ReplacePayload::Body(hex) => {
                        let body = decode_hex(hex, &format!("/edits/{idx}/body_hex"), cx)?;
                        out.push(JwwL1Edit::ReplaceBody { record: rec, body });
                    }
                    ReplacePayload::DxfTags(_) | ReplacePayload::Step(_) => {
                        return Err(edit_unsupported(
                            "jww",
                            "replace",
                            "use body_hex (entity/block) or raw_bytes_hex (header/image/trailer) for JWW",
                            cx,
                        ));
                    }
                }
            }
            messages::L1Edit::Remove(e) => {
                let rec = to_usize_record(e.record, count, cx)?;
                let Some(found) = file.records().get(rec) else {
                    return Err(record_missing(e.record, cx));
                };
                let current_raw = file.bytes(found.span());
                if e.hash != record_hash(current_raw, cx)? {
                    return Err(record_stale(e.record, cx));
                }
                out.push(JwwL1Edit::Remove { record: rec });
            }
            messages::L1Edit::Insert(e) => {
                if e.handle.is_some() {
                    return Err(fail(cx, invalid_value(format!("/edits/{idx}/handle"))));
                }
                let before = match e.before {
                    Some(b) => Some(to_usize_record(b, count, cx)?),
                    None => None,
                };
                let block_record = match e.block_record {
                    Some(b) => Some(to_usize_record(b, count, cx)?),
                    None => None,
                };
                let Some(class_name) = e.class_name.as_deref() else {
                    return Err(fail(cx, invalid_value(format!("/edits/{idx}/class_name"))));
                };
                let class_schema = match e.class_schema {
                    Some(s) => Some(u16::try_from(s).map_err(|_| {
                        fail(cx, invalid_value(format!("/edits/{idx}/class_schema")))
                    })?),
                    None => None,
                };
                match insert_payload(e, idx, cx)? {
                    InsertPayload::Body(hex) => {
                        let body = decode_hex(hex, &format!("/edits/{idx}/body_hex"), cx)?;
                        out.push(JwwL1Edit::InsertEntity {
                            before,
                            block_record,
                            class_name: class_name.as_bytes().to_vec(),
                            class_schema,
                            body,
                        });
                    }
                    InsertPayload::Raw(_) | InsertPayload::DxfTags(_) | InsertPayload::Step(_) => {
                        return Err(edit_unsupported(
                            "jww",
                            "insert",
                            "use body_hex with class_name for JWW insert",
                            cx,
                        ));
                    }
                }
            }
        }
    }
    Ok(out)
}

#[cfg(feature = "drawing")]
fn prepare_sxf_edits(
    file: &zumen_sxf::SxfFile,
    edits: &[messages::L1Edit],
    cx: &mut Cx<'_>,
) -> Result<Vec<SxfL1Edit>, Failed> {
    let count = file.records().len();
    let mode = match file.mode() {
        zumen_sxf::Mode::Sfc => messages::L1StepMode::SxfSfc,
        zumen_sxf::Mode::P21 => messages::L1StepMode::SxfP21,
    };
    let newline = step_newline(file.raw_bytes());
    let mut out = Vec::with_capacity(edits.len());
    for (idx, edit) in edits.iter().enumerate() {
        cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
        match edit {
            messages::L1Edit::Replace(e) => {
                let rec = to_usize_record(e.record, count, cx)?;
                let Some(found) = file.records().get(rec) else {
                    return Err(record_missing(e.record, cx));
                };
                let current_raw = file.bytes(found.span());
                if e.hash != record_hash(current_raw, cx)? {
                    return Err(record_stale(e.record, cx));
                }
                let bytes = match replace_payload(e, idx, cx)? {
                    ReplacePayload::Raw(hex) => {
                        decode_hex(hex, &format!("/edits/{idx}/raw_bytes_hex"), cx)?
                    }
                    ReplacePayload::Step(step) => format_step_edit(
                        step,
                        mode,
                        newline,
                        &format!("/edits/{idx}/step"),
                        "sxf",
                        cx,
                    )?,
                    ReplacePayload::Body(_) | ReplacePayload::DxfTags(_) => {
                        return Err(edit_unsupported(
                            "sxf",
                            "replace",
                            "use step or raw_bytes_hex for SXF",
                            cx,
                        ));
                    }
                };
                out.push(SxfL1Edit::ReplaceRaw { record: rec, bytes });
            }
            messages::L1Edit::Remove(e) => {
                let rec = to_usize_record(e.record, count, cx)?;
                let Some(found) = file.records().get(rec) else {
                    return Err(record_missing(e.record, cx));
                };
                let current_raw = file.bytes(found.span());
                if e.hash != record_hash(current_raw, cx)? {
                    return Err(record_stale(e.record, cx));
                }
                out.push(SxfL1Edit::Remove { record: rec });
            }
            messages::L1Edit::Insert(e) => {
                if e.handle.is_some()
                    || e.class_name.is_some()
                    || e.class_schema.is_some()
                    || e.block_record.is_some()
                {
                    return Err(fail(cx, invalid_value(format!("/edits/{idx}"))));
                }
                let before = match e.before {
                    Some(b) => Some(to_usize_record(b, count, cx)?),
                    None => None,
                };
                let bytes = match insert_payload(e, idx, cx)? {
                    InsertPayload::Raw(hex) => {
                        decode_hex(hex, &format!("/edits/{idx}/raw_bytes_hex"), cx)?
                    }
                    InsertPayload::Step(step) => format_step_edit(
                        step,
                        mode,
                        newline,
                        &format!("/edits/{idx}/step"),
                        "sxf",
                        cx,
                    )?,
                    InsertPayload::Body(_) | InsertPayload::DxfTags(_) => {
                        return Err(edit_unsupported(
                            "sxf",
                            "insert",
                            "use step or raw_bytes_hex for SXF",
                            cx,
                        ));
                    }
                };
                out.push(SxfL1Edit::InsertRaw { before, bytes });
            }
        }
    }
    Ok(out)
}

#[cfg(feature = "bim")]
fn prepare_ifc_edits(
    file: &zumen_ifc::IfcFile,
    edits: &[messages::L1Edit],
    cx: &mut Cx<'_>,
) -> Result<Vec<IfcL1Edit>, Failed> {
    let count = file.records().len();
    let newline = step_newline(file.raw_bytes());
    let mut out = Vec::with_capacity(edits.len());
    for (idx, edit) in edits.iter().enumerate() {
        cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
        match edit {
            messages::L1Edit::Replace(e) => {
                let rec = to_usize_record(e.record, count, cx)?;
                let Some(found) = file.records().get(rec) else {
                    return Err(record_missing(e.record, cx));
                };
                let current_raw = file.bytes(found.span());
                if e.hash != record_hash(current_raw, cx)? {
                    return Err(record_stale(e.record, cx));
                }
                let bytes = match replace_payload(e, idx, cx)? {
                    ReplacePayload::Raw(hex) => {
                        decode_hex(hex, &format!("/edits/{idx}/raw_bytes_hex"), cx)?
                    }
                    ReplacePayload::Step(step) => format_step_edit(
                        step,
                        messages::L1StepMode::Ifc,
                        newline,
                        &format!("/edits/{idx}/step"),
                        "ifc",
                        cx,
                    )?,
                    ReplacePayload::Body(_) | ReplacePayload::DxfTags(_) => {
                        return Err(edit_unsupported(
                            "ifc",
                            "replace",
                            "use step or raw_bytes_hex for IFC",
                            cx,
                        ));
                    }
                };
                out.push(IfcL1Edit::ReplaceRaw { record: rec, bytes });
            }
            messages::L1Edit::Remove(e) => {
                let rec = to_usize_record(e.record, count, cx)?;
                let Some(found) = file.records().get(rec) else {
                    return Err(record_missing(e.record, cx));
                };
                let current_raw = file.bytes(found.span());
                if e.hash != record_hash(current_raw, cx)? {
                    return Err(record_stale(e.record, cx));
                }
                out.push(IfcL1Edit::Remove { record: rec });
            }
            messages::L1Edit::Insert(e) => {
                if e.handle.is_some()
                    || e.class_name.is_some()
                    || e.class_schema.is_some()
                    || e.block_record.is_some()
                {
                    return Err(fail(cx, invalid_value(format!("/edits/{idx}"))));
                }
                let before = match e.before {
                    Some(b) => Some(to_usize_record(b, count, cx)?),
                    None => None,
                };
                let bytes = match insert_payload(e, idx, cx)? {
                    InsertPayload::Raw(hex) => {
                        decode_hex(hex, &format!("/edits/{idx}/raw_bytes_hex"), cx)?
                    }
                    InsertPayload::Step(step) => format_step_edit(
                        step,
                        messages::L1StepMode::Ifc,
                        newline,
                        &format!("/edits/{idx}/step"),
                        "ifc",
                        cx,
                    )?,
                    InsertPayload::Body(_) | InsertPayload::DxfTags(_) => {
                        return Err(edit_unsupported(
                            "ifc",
                            "insert",
                            "use step or raw_bytes_hex for IFC",
                            cx,
                        ));
                    }
                };
                out.push(IfcL1Edit::InsertRaw { before, bytes });
            }
        }
    }
    Ok(out)
}
