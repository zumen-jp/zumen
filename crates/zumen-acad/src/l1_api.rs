//! DXF・DWG の L1 ファイルモデルに対する共通 API 補助（#942、決定 0008・0012）。
//!
//! 未知レコード・XDATA を含む全レコードのメタデータ・原本バイト・生フィールドの取得と、
//! 非対象レコードのバイト列を 1 バイトも変えないトランザクション編集を提供する。

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use zumen_base::{Cx, Diagnostics, Kind, Stop};
use zumen_sdk::{Codec, Error, Transact, Transaction};

use crate::db::{Origin, Section, Value};
use crate::dwg::{Dwg, DwgFile, Release};
use crate::dxf::{self, BINARY_SENTINEL, Dxf, DxfFile, has_newline};

/// L1 編集が失敗した理由
#[derive(Debug)]
pub enum L1EditError {
    /// 名指ししたレコード番号が範囲外
    MissingRecord(usize),
    /// 対象の形式・バージョンでは編集できない（R2007 DWG など）
    UnsupportedVersion(&'static str),
    /// 指定した操作・レコード種別は受け付けられない
    Unsupported {
        /// 編集操作の種類（`replace`・`remove`・`insert`）
        edit: &'static str,
        /// 受け付けられない理由
        reason: String,
    },
    /// 渡した生バイト列・タグ・構文が形式の規則に合わない
    Invalid(String),
    /// 予算超過または中断
    Stopped(Stop),
}

impl From<Stop> for L1EditError {
    fn from(stop: Stop) -> Self {
        Self::Stopped(stop)
    }
}

/// DXF の L1 トランザクションの 1 件の変更
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DxfL1Edit {
    /// 既存レコードをタグ一覧で置換する
    ReplaceTags {
        /// 対象レコードの 0 始まりの番号
        record: usize,
        /// グループコードと生バイト列の並び
        tags: Vec<(i16, Vec<u8>)>,
    },
    /// 既存レコードを原本バイト列で置換する
    ReplaceRaw {
        /// 対象レコードの 0 始まりの番号
        record: usize,
        /// 置き換えるレコードの原本バイト列
        bytes: Vec<u8>,
    },
    /// 既存レコードを削除する
    Remove {
        /// 削除するレコードの 0 始まりの番号
        record: usize,
    },
    /// `before` の手前にタグ一覧のレコードを挿入する
    InsertTags {
        /// 挿入先の直後になるレコードの 0 始まりの番号
        before: usize,
        /// グループコードと生バイト列の並び
        tags: Vec<(i16, Vec<u8>)>,
    },
    /// `before` の手前に原本バイト列のレコードを挿入する
    InsertRaw {
        /// 挿入先の直後になるレコードの 0 始まりの番号
        before: usize,
        /// 挿入するレコードの原本バイト列
        bytes: Vec<u8>,
    },
}

/// DWG の L1 トランザクションの 1 件の変更
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DwgL1Edit {
    /// 既存オブジェクトをオブジェクトデータ（MS の後から CRC の前まで）で置換する
    ReplaceBody {
        /// 対象レコードの 0 始まりの番号
        record: usize,
        /// 新しいオブジェクトデータのバイト列
        object_data: Vec<u8>,
    },
    /// 既存オブジェクトを復号タグ一覧の差分で置換する（`DwgFile::write_back` が対応する型のみ）
    ReplaceTags {
        /// 対象レコードの 0 始まりの番号
        record: usize,
        /// グループコードと値の生バイト列の並び
        tags: Vec<(i16, Vec<u8>)>,
    },
    /// 既存オブジェクトを削除する
    Remove {
        /// 削除するレコードの 0 始まりの番号
        record: usize,
    },
    /// 新しいハンドルのオブジェクトを追加する
    InsertBody {
        /// 新規オブジェクトのハンドル番号
        handle: u64,
        /// 新規オブジェクトのオブジェクトデータのバイト列
        object_data: Vec<u8>,
    },
}

/// DWG オブジェクトレコードの L1 メタデータ
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DwgEntryInfo<'a> {
    /// オブジェクト型名（未知の型番号は `TYPE_<番号>`）
    pub kind: String,
    /// 出所のセクション名
    pub section: &'static str,
    /// オブジェクトのハンドル番号
    pub handle: u64,
    /// DWG のオブジェクト型番号
    pub type_code: u16,
    /// ハンドルストリームの開始ビットオフセット（R2010 以降）
    pub handles_bit_offset: Option<usize>,
    /// オブジェクトセクション内の元バイト範囲
    pub span: Range<usize>,
    /// MS から CRC までを含むレコード全体の原本バイト列
    pub raw_bytes: &'a [u8],
    /// MS の後から CRC の前までのオブジェクトデータバイト列
    pub object_data: &'a [u8],
}

fn is_structural_dxf(kind: &[u8]) -> bool {
    matches!(kind, b"SECTION" | b"ENDSEC" | b"EOF")
}

fn dxf_section_name<'a>(file: &'a DxfFile, record: &'a dxf::Record) -> Option<&'a [u8]> {
    record
        .tags
        .iter()
        .find(|tag| tag.code == 2)
        .map(|tag| file.value(tag).trim_ascii())
        .filter(|name| !name.is_empty())
}

impl DxfFile {
    /// 全レコードについて、属するセクション名（`HEADER`・`ENTITIES`・`OBJECTS` 等）を求める
    pub fn l1_sections(&self, cx: &mut Cx<'_>) -> Result<Vec<Option<Vec<u8>>>, Error> {
        let mut out = Vec::with_capacity(self.records.len());
        let mut current: Option<Vec<u8>> = None;
        for record in &self.records {
            cx.check(Kind::Work, 1).map_err(|stop| {
                cx.report(stop.to_diagnostic());
                Error::Stopped(stop)
            })?;
            match self.kind(record) {
                b"SECTION" => {
                    let name = dxf_section_name(self, record).map(<[u8]>::to_vec);
                    current = name.clone();
                    out.push(name);
                }
                b"ENDSEC" => {
                    out.push(current.take());
                }
                b"EOF" => {
                    current = None;
                    out.push(None);
                }
                _ => {
                    out.push(current.clone());
                }
            }
        }
        Ok(out)
    }

    /// 指定レコードのハンドル（コード 5、`DIMSTYLE` は 105）
    pub fn l1_record_handle(&self, index: usize) -> Option<u64> {
        let record = self.records.get(index)?;
        let expected = if self.kind(record) == b"DIMSTYLE" {
            105
        } else {
            5
        };
        let tag = record.tags.iter().find(|t| t.code == expected)?;
        let text = core::str::from_utf8(self.value(tag).trim_ascii()).ok()?;
        if text.is_empty() || text.len() > 16 {
            return None;
        }
        u64::from_str_radix(text, 16).ok()
    }

    /// 指定レコードの名前（`SECTION`・`TABLE`・`BLOCK`・表レコードのコード 2）
    pub fn l1_record_name(&self, index: usize) -> Option<&[u8]> {
        let record = self.records.get(index)?;
        let kind = self.kind(record);
        let has_name = matches!(
            kind,
            b"SECTION"
                | b"TABLE"
                | b"BLOCK"
                | b"BLOCK_RECORD"
                | b"LAYER"
                | b"STYLE"
                | b"LTYPE"
                | b"DIMSTYLE"
                | b"APPID"
                | b"VIEW"
                | b"UCS"
                | b"VPORT"
                | b"LAYOUT"
        );
        if !has_name {
            return None;
        }
        record
            .tags
            .iter()
            .find(|t| t.code == 2)
            .map(|t| self.value(t).trim_ascii())
            .filter(|name| !name.is_empty())
    }

    /// 指定レコードの原本バイト範囲（未変更レコードのみ）
    pub fn l1_record_span(&self, index: usize) -> Option<Range<usize>> {
        let record = self.records.get(index)?;
        (!record.edited).then(|| record.span.clone())
    }

    /// ASCII DXF における指定タグの元のバイト範囲。バイナリ DXF や追加タグは `None`
    pub fn l1_tag_span(&self, record: usize, tag: usize) -> Option<Range<usize>> {
        if self.binary.is_some() {
            return None;
        }
        let tag = self.records.get(record)?.tags.get(tag)?;
        (!tag.span.is_empty()).then(|| tag.span.clone())
    }

    /// 指定レコードの原本バイト列（文字コード変換を行わない）
    pub fn l1_record_raw_bytes(
        &self,
        index: usize,
        cx: &mut Cx<'_>,
    ) -> Result<Option<Cow<'_, [u8]>>, Error> {
        let Some(record) = self.records.get(index) else {
            return Ok(None);
        };
        if !record.edited {
            let slice = match &self.binary {
                Some(binary) => binary.src.get(record.span.clone()).unwrap_or_default(),
                None => self.src.get(record.span.clone()).unwrap_or_default(),
            };
            return Ok(Some(Cow::Borrowed(slice)));
        }
        let mut out = Vec::new();
        if let Some(binary) = &self.binary {
            for tag in &record.tags {
                cx.check(Kind::Work, 1).map_err(|stop| {
                    cx.report(stop.to_diagnostic());
                    Error::Stopped(stop)
                })?;
                if binary.encode(tag.code, self.value(tag), &mut out).is_none() {
                    return Err(Error::Invalid);
                }
            }
        } else {
            let newline = self.newline();
            for tag in &record.tags {
                cx.check(Kind::Work, 1).map_err(|stop| {
                    cx.report(stop.to_diagnostic());
                    Error::Stopped(stop)
                })?;
                if tag.span.is_empty() {
                    out.extend_from_slice(format!("{:>3}", tag.code).as_bytes());
                    out.extend_from_slice(newline);
                    out.extend_from_slice(self.value(tag));
                    out.extend_from_slice(newline);
                } else {
                    let src = |range: Range<usize>| self.src.get(range).unwrap_or_default();
                    out.extend_from_slice(src(tag.span.start..tag.value.start));
                    out.extend_from_slice(self.value(tag));
                    out.extend_from_slice(src(tag.value.end..tag.span.end));
                }
            }
        }
        cx.check(Kind::DecodedBytes, out.len() as u64)
            .map_err(|stop| {
                cx.report(stop.to_diagnostic());
                Error::Stopped(stop)
            })?;
        Ok(Some(Cow::Owned(out)))
    }

    /// DXF の L1 トランザクション変更を検証して適用し、新しいファイルモデルと書き出しバイト列を返す。
    ///
    /// 非対象レコードと `EOF` の後ろのバイト列は 1 バイトも変えずに保持する。
    /// 検証・予算超過・中断・再読のいずれかで失敗した場合は元のファイルを変更せずにエラーを返す。
    pub fn l1_apply(
        &self,
        edits: &[DxfL1Edit],
        cx: &mut Cx<'_>,
    ) -> Result<(DxfFile, Vec<u8>, bool), L1EditError> {
        let mut replacements: BTreeMap<usize, Replacement<'_>> = BTreeMap::new();
        let mut removed: BTreeSet<usize> = BTreeSet::new();
        let mut insertions: BTreeMap<usize, Vec<Insertion<'_>>> = BTreeMap::new();

        for edit in edits {
            cx.check(Kind::Work, 1)?;
            match edit {
                DxfL1Edit::ReplaceTags { record, tags } => {
                    let Some(existing) = self.records.get(*record) else {
                        return Err(L1EditError::MissingRecord(*record));
                    };
                    if replacements.contains_key(record) || removed.contains(record) {
                        return Err(L1EditError::Unsupported {
                            edit: "replace",
                            reason: "duplicate_target".to_string(),
                        });
                    }
                    validate_dxf_replace_tags(self, existing, tags)?;
                    replacements.insert(*record, Replacement::Tags(tags));
                }
                DxfL1Edit::ReplaceRaw { record, bytes } => {
                    let Some(existing) = self.records.get(*record) else {
                        return Err(L1EditError::MissingRecord(*record));
                    };
                    if replacements.contains_key(record) || removed.contains(record) {
                        return Err(L1EditError::Unsupported {
                            edit: "replace",
                            reason: "duplicate_target".to_string(),
                        });
                    }
                    if is_structural_dxf(self.kind(existing)) {
                        return Err(L1EditError::Unsupported {
                            edit: "replace",
                            reason: "structural_record".to_string(),
                        });
                    }
                    validate_dxf_single_raw_record(self, bytes, cx)?;
                    replacements.insert(*record, Replacement::Raw(bytes));
                }
                DxfL1Edit::Remove { record } => {
                    let Some(existing) = self.records.get(*record) else {
                        return Err(L1EditError::MissingRecord(*record));
                    };
                    if replacements.contains_key(record) || removed.contains(record) {
                        return Err(L1EditError::Unsupported {
                            edit: "remove",
                            reason: "duplicate_target".to_string(),
                        });
                    }
                    if is_structural_dxf(self.kind(existing)) {
                        return Err(L1EditError::Unsupported {
                            edit: "remove",
                            reason: "structural_record".to_string(),
                        });
                    }
                    removed.insert(*record);
                }
                DxfL1Edit::InsertTags { before, tags } => {
                    if *before >= self.records.len() {
                        return Err(L1EditError::MissingRecord(*before));
                    }
                    validate_dxf_insert_tags(self, tags)?;
                    insertions
                        .entry(*before)
                        .or_default()
                        .push(Insertion::Tags(tags));
                }
                DxfL1Edit::InsertRaw { before, bytes } => {
                    if *before >= self.records.len() {
                        return Err(L1EditError::MissingRecord(*before));
                    }
                    validate_dxf_single_raw_record(self, bytes, cx)?;
                    insertions
                        .entry(*before)
                        .or_default()
                        .push(Insertion::Raw(bytes));
                }
            }
        }

        let shifted = !removed.is_empty() || !insertions.is_empty();
        let estimated = match &self.binary {
            Some(binary) => binary.src.len(),
            None => self.src.len(),
        };
        cx.check(Kind::DecodedBytes, estimated as u64)?;
        let mut out = Vec::with_capacity(estimated);
        if let Some(binary) = &self.binary {
            out.extend_from_slice(binary.sentinel());
        }
        let newline = self.newline();
        for (index, record) in self.records.iter().enumerate() {
            cx.check(Kind::Work, 1)?;
            if let Some(list) = insertions.get(&index) {
                for item in list {
                    cx.check(Kind::Work, 1)?;
                    match item {
                        Insertion::Tags(tags) => {
                            write_dxf_fresh_tags(self, tags, newline, &mut out, cx)?
                        }
                        Insertion::Raw(bytes) => {
                            cx.check(Kind::DecodedBytes, bytes.len() as u64)?;
                            out.extend_from_slice(bytes);
                        }
                    }
                }
            }
            if removed.contains(&index) {
                continue;
            }
            match replacements.get(&index) {
                Some(Replacement::Raw(bytes)) => {
                    cx.check(Kind::DecodedBytes, bytes.len() as u64)?;
                    out.extend_from_slice(bytes);
                }
                Some(Replacement::Tags(tags)) => {
                    write_dxf_replaced_tags(self, record, tags, newline, &mut out, cx)?;
                }
                None => {
                    if let Some(raw) = self.l1_record_raw_bytes(index, cx).map_err(map_sdk_err)? {
                        out.extend_from_slice(&raw);
                    }
                }
            }
        }
        match &self.binary {
            Some(binary) => {
                out.extend_from_slice(binary.src.get(binary.trailer.clone()).unwrap_or_default());
            }
            None => {
                out.extend_from_slice(self.trailer());
            }
        }
        cx.check(Kind::DecodedBytes, out.len() as u64)?;
        let mut quiet = Diagnostics::new();
        let reread = {
            let mut inner = Cx::new(cx.budget, &mut quiet, cx.cancel);
            Dxf::read(&out, &mut inner)
        };
        let reread = match reread {
            Ok(file) if file.is_binary() == self.is_binary() => file,
            Ok(_) => {
                return Err(L1EditError::Invalid("dxf_encoding_changed".to_string()));
            }
            Err(Error::Stopped(stop)) => return Err(L1EditError::Stopped(stop)),
            Err(_) => {
                return Err(L1EditError::Invalid("dxf_reread_failed".to_string()));
            }
        };
        Ok((reread, out, shifted))
    }
}

enum Replacement<'a> {
    Tags(&'a [(i16, Vec<u8>)]),
    Raw(&'a [u8]),
}

enum Insertion<'a> {
    Tags(&'a [(i16, Vec<u8>)]),
    Raw(&'a [u8]),
}

fn validate_dxf_tag_list(file: &DxfFile, tags: &[(i16, Vec<u8>)]) -> Result<(), L1EditError> {
    if tags.is_empty() {
        return Err(L1EditError::Invalid("empty_tags".to_string()));
    }
    for (i, (code, value)) in tags.iter().enumerate() {
        if (i == 0) != (*code == 0) {
            return Err(L1EditError::Invalid("group_code_zero_position".to_string()));
        }
        if has_newline(value) {
            return Err(L1EditError::Invalid(
                "tag_value_contains_newline".to_string(),
            ));
        }
        if let Some(binary) = &file.binary {
            let mut scratch = Vec::new();
            if binary.encode(*code, value, &mut scratch).is_none() {
                return Err(L1EditError::Invalid(format!(
                    "binary_tag_not_encodable:{code}"
                )));
            }
        }
    }
    Ok(())
}

fn validate_dxf_replace_tags(
    file: &DxfFile,
    existing: &dxf::Record,
    tags: &[(i16, Vec<u8>)],
) -> Result<(), L1EditError> {
    let old_kind = file.kind(existing);
    if matches!(old_kind, b"ENDSEC" | b"EOF") {
        return Err(L1EditError::Unsupported {
            edit: "replace",
            reason: "structural_record".to_string(),
        });
    }
    validate_dxf_tag_list(file, tags)?;
    let Some((_, first_val)) = tags.first() else {
        return Err(L1EditError::Invalid("empty_tags".to_string()));
    };
    let new_kind = first_val.trim_ascii();
    if old_kind == b"SECTION" {
        if new_kind != b"SECTION" {
            return Err(L1EditError::Unsupported {
                edit: "replace",
                reason: "structural_record".to_string(),
            });
        }
        let old_section = dxf_section_name(file, existing);
        let new_section = tags
            .get(1)
            .filter(|(c, _)| *c == 2)
            .map(|(_, v)| v.trim_ascii());
        if old_section != new_section {
            return Err(L1EditError::Unsupported {
                edit: "replace",
                reason: "section_name_changed".to_string(),
            });
        }
    } else if is_structural_dxf(new_kind) {
        return Err(L1EditError::Unsupported {
            edit: "replace",
            reason: "structural_record".to_string(),
        });
    }
    Ok(())
}

fn validate_dxf_insert_tags(file: &DxfFile, tags: &[(i16, Vec<u8>)]) -> Result<(), L1EditError> {
    validate_dxf_tag_list(file, tags)?;
    let Some((_, first_val)) = tags.first() else {
        return Err(L1EditError::Invalid("empty_tags".to_string()));
    };
    if is_structural_dxf(first_val.trim_ascii()) {
        return Err(L1EditError::Unsupported {
            edit: "insert",
            reason: "structural_record".to_string(),
        });
    }
    Ok(())
}

fn validate_dxf_single_raw_record(
    file: &DxfFile,
    bytes: &[u8],
    cx: &mut Cx<'_>,
) -> Result<(), L1EditError> {
    if bytes.is_empty() {
        return Err(L1EditError::Invalid("empty_raw_bytes".to_string()));
    }
    let mut probe = Vec::new();
    if let Some(binary) = &file.binary {
        cx.check(
            Kind::DecodedBytes,
            (BINARY_SENTINEL.len() + bytes.len() + 8) as u64,
        )?;
        probe.extend_from_slice(binary.sentinel());
        probe.extend_from_slice(bytes);
        if binary.encode(0, b"EOF", &mut probe).is_none() {
            return Err(L1EditError::Invalid("binary_eof_encode_failed".to_string()));
        }
    } else {
        if !bytes.ends_with(b"\n") {
            return Err(L1EditError::Invalid(
                "ascii_dxf_record_missing_newline".to_string(),
            ));
        }
        cx.check(Kind::DecodedBytes, (bytes.len() + 8) as u64)?;
        probe.extend_from_slice(bytes);
        probe.extend_from_slice(b"0\nEOF\n");
    }
    let mut quiet = Diagnostics::new();
    let parsed = {
        let mut inner = Cx::new(cx.budget, &mut quiet, cx.cancel);
        Dxf::read(&probe, &mut inner)
    };
    let parsed = match parsed {
        Ok(parsed) => parsed,
        Err(Error::Stopped(stop)) => return Err(L1EditError::Stopped(stop)),
        Err(_) => return Err(L1EditError::Invalid("invalid_dxf_record_bytes".to_string())),
    };
    let [first_rec, second_rec] = parsed.records.as_slice() else {
        return Err(L1EditError::Invalid(
            "expected_single_dxf_record".to_string(),
        ));
    };
    if parsed.kind(second_rec) != b"EOF" || !parsed.trailer().is_empty() {
        return Err(L1EditError::Invalid(
            "expected_single_dxf_record".to_string(),
        ));
    }
    let kind = parsed.kind(first_rec);
    if kind.is_empty() || is_structural_dxf(kind) {
        return Err(L1EditError::Unsupported {
            edit: "raw",
            reason: "structural_record".to_string(),
        });
    }
    Ok(())
}

fn write_dxf_fresh_tags(
    file: &DxfFile,
    tags: &[(i16, Vec<u8>)],
    newline: &[u8],
    out: &mut Vec<u8>,
    cx: &mut Cx<'_>,
) -> Result<(), L1EditError> {
    if let Some(binary) = &file.binary {
        for (code, value) in tags {
            cx.check(Kind::Work, 1)?;
            if binary.encode(*code, value, out).is_none() {
                return Err(L1EditError::Invalid(format!(
                    "binary_tag_not_encodable:{code}"
                )));
            }
        }
    } else {
        for (code, value) in tags {
            cx.check(Kind::Work, 1)?;
            out.extend_from_slice(format!("{code:>3}").as_bytes());
            out.extend_from_slice(newline);
            out.extend_from_slice(value);
            out.extend_from_slice(newline);
        }
    }
    Ok(())
}

fn write_dxf_replaced_tags(
    file: &DxfFile,
    existing: &dxf::Record,
    tags: &[(i16, Vec<u8>)],
    newline: &[u8],
    out: &mut Vec<u8>,
    cx: &mut Cx<'_>,
) -> Result<(), L1EditError> {
    if file.binary.is_some() {
        return write_dxf_fresh_tags(file, tags, newline, out, cx);
    }
    for (idx, (code, value)) in tags.iter().enumerate() {
        cx.check(Kind::Work, 1)?;
        if let Some(old) = existing.tags.get(idx)
            && old.code == *code
            && !old.span.is_empty()
        {
            let src = |range: Range<usize>| file.src.get(range).unwrap_or_default();
            out.extend_from_slice(src(old.span.start..old.value.start));
            out.extend_from_slice(value);
            out.extend_from_slice(src(old.value.end..old.span.end));
        } else {
            out.extend_from_slice(format!("{code:>3}").as_bytes());
            out.extend_from_slice(newline);
            out.extend_from_slice(value);
            out.extend_from_slice(newline);
        }
    }
    Ok(())
}

fn map_sdk_err(error: Error) -> L1EditError {
    match error {
        Error::Stopped(stop) => L1EditError::Stopped(stop),
        _ => L1EditError::Invalid("dxf_write_failed".to_string()),
    }
}

fn section_label(section: &Section) -> &'static str {
    match section {
        Section::Classes => "CLASSES",
        Section::Tables => "TABLES",
        Section::Blocks => "BLOCKS",
        Section::Entities => "ENTITIES",
        Section::Objects => "OBJECTS",
        Section::Other(_) => "OTHER",
    }
}

impl DwgFile {
    /// 指定オブジェクトレコードの原本バイト列（MS の先頭から CRC16 の末尾まで）
    pub fn l1_entry_bytes(&self, record: usize) -> Option<&[u8]> {
        let entry = self.entries.get(record)?;
        self.body().get(entry.span.clone())
    }

    /// 指定オブジェクトレコードの L1 メタデータ
    pub fn l1_entry_info(&self, record: usize) -> Option<DwgEntryInfo<'_>> {
        let entry = self.entries.get(record)?;
        let (kind, section) = match self.kind(entry.type_code) {
            Some((name, section)) => (
                String::from_utf8_lossy(name).into_owned(),
                section_label(&section),
            ),
            None => (format!("TYPE_{}", entry.type_code), "UNKNOWN"),
        };
        let raw_bytes = self.body().get(entry.span.clone()).unwrap_or_default();
        let object_data = self.object_data(record).unwrap_or_default();
        Some(DwgEntryInfo {
            kind,
            section,
            handle: entry.handle,
            type_code: entry.type_code,
            handles_bit_offset: entry.handles,
            span: entry.span.clone(),
            raw_bytes,
            object_data,
        })
    }

    /// 指定オブジェクトレコードの復号済みグループコードと生値の一覧
    pub fn l1_entry_tags(
        &self,
        record: usize,
        cx: &mut Cx<'_>,
    ) -> Result<Vec<(i16, Vec<u8>)>, Error> {
        let Some(entry) = self.entries.get(record) else {
            return Ok(Vec::new());
        };
        let mut quiet = Diagnostics::new();
        let db = {
            let mut inner = Cx::new(cx.budget, &mut quiet, cx.cancel);
            self.objects(&mut inner)
        };
        let db = match db {
            Ok(db) => db,
            Err(Error::Stopped(stop)) => {
                cx.report(stop.to_diagnostic());
                return Err(Error::Stopped(stop));
            }
            Err(_) => return Ok(Vec::new()),
        };
        let found = db.objects().iter().find(|object| {
            matches!(
                object.origin,
                Origin::Dwg { offset, end } if offset == entry.span.start && end == entry.span.end
            )
        });
        let Some(object) = found else {
            return Ok(Vec::new());
        };
        let mut tags = Vec::with_capacity(object.values.len());
        for value in &object.values {
            cx.check(Kind::Work, 1).map_err(|stop| {
                cx.report(stop.to_diagnostic());
                Error::Stopped(stop)
            })?;
            if let Some(bytes) = dxf::value_bytes(&value.data) {
                tags.push((value.code, bytes.into_owned()));
            }
        }
        Ok(tags)
    }

    /// DWG の L1 トランザクション変更を検証して適用し、新しいファイルモデルと書き出しバイト列を返す。
    ///
    /// 非対象オブジェクトのバイト列は 1 バイトも変えずに保持する。
    pub fn l1_apply(
        &self,
        edits: &[DwgL1Edit],
        cx: &mut Cx<'_>,
    ) -> Result<(DwgFile, Vec<u8>, bool), L1EditError> {
        if self.release == Release::R2007 {
            return Err(L1EditError::UnsupportedVersion("AC1021"));
        }
        let mut body_replacements: BTreeMap<usize, &[u8]> = BTreeMap::new();
        let mut tag_replacements: BTreeMap<usize, &[(i16, Vec<u8>)]> = BTreeMap::new();
        let mut removed: BTreeSet<usize> = BTreeSet::new();
        let mut added: Vec<(u64, &[u8])> = Vec::new();
        let mut existing_handles: BTreeSet<u64> = BTreeSet::new();
        let mut added_handles: BTreeSet<u64> = BTreeSet::new();
        let mut has_insert = false;

        for edit in edits {
            cx.check(Kind::Work, 1)?;
            match edit {
                DwgL1Edit::ReplaceBody {
                    record,
                    object_data,
                } => {
                    if *record >= self.entries.len() {
                        return Err(L1EditError::MissingRecord(*record));
                    }
                    if body_replacements.contains_key(record)
                        || tag_replacements.contains_key(record)
                        || removed.contains(record)
                    {
                        return Err(L1EditError::Unsupported {
                            edit: "replace",
                            reason: "duplicate_target".to_string(),
                        });
                    }
                    body_replacements.insert(*record, object_data.as_slice());
                }
                DwgL1Edit::ReplaceTags { record, tags } => {
                    if *record >= self.entries.len() {
                        return Err(L1EditError::MissingRecord(*record));
                    }
                    if body_replacements.contains_key(record)
                        || tag_replacements.contains_key(record)
                        || removed.contains(record)
                    {
                        return Err(L1EditError::Unsupported {
                            edit: "replace",
                            reason: "duplicate_target".to_string(),
                        });
                    }
                    if tags.is_empty() {
                        return Err(L1EditError::Invalid("empty_tags".to_string()));
                    }
                    tag_replacements.insert(*record, tags.as_slice());
                }
                DwgL1Edit::Remove { record } => {
                    if *record >= self.entries.len() {
                        return Err(L1EditError::MissingRecord(*record));
                    }
                    if body_replacements.contains_key(record)
                        || tag_replacements.contains_key(record)
                        || removed.contains(record)
                    {
                        return Err(L1EditError::Unsupported {
                            edit: "remove",
                            reason: "duplicate_target".to_string(),
                        });
                    }
                    removed.insert(*record);
                }
                DwgL1Edit::InsertBody {
                    handle,
                    object_data,
                } => {
                    if !has_insert {
                        for entry in &self.entries {
                            cx.check(Kind::Work, 1)?;
                            existing_handles.insert(entry.handle);
                        }
                        has_insert = true;
                    }
                    if existing_handles.contains(handle) || !added_handles.insert(*handle) {
                        return Err(L1EditError::Invalid("duplicate_handle".to_string()));
                    }
                    added.push((*handle, object_data.as_slice()));
                }
            }
        }

        let shifted = !removed.is_empty() || !added.is_empty();
        // `dxf_tags` の置換があれば一時コピー上で `write_back` し、再符号化した object_data を回収する
        let mut encoded_from_tags: BTreeMap<usize, Vec<u8>> = BTreeMap::new();
        if !tag_replacements.is_empty() {
            let mut scratch_file = self.snapshot(cx).map_err(map_dwg_err)?;
            let mut quiet = Diagnostics::new();
            let mut db = {
                let mut inner = Cx::new(cx.budget, &mut quiet, cx.cancel);
                scratch_file.objects(&mut inner).map_err(map_dwg_err)?
            };
            for (&record, tags) in &tag_replacements {
                let Some(entry) = self.entries.get(record) else {
                    return Err(L1EditError::MissingRecord(record));
                };
                let Some(pos) = db.objects().iter().position(|object| {
                    matches!(
                        object.origin,
                        Origin::Dwg { offset, end }
                            if offset == entry.span.start && end == entry.span.end
                    )
                }) else {
                    return Err(L1EditError::Unsupported {
                        edit: "replace",
                        reason: "dwg_object_not_decoded".to_string(),
                    });
                };
                let Some(object) = db.object_mut(pos) else {
                    return Err(L1EditError::MissingRecord(record));
                };
                let kind = object.kind.clone();
                let mut new_values = Vec::with_capacity(tags.len());
                for (i, (code, raw)) in tags.iter().enumerate() {
                    cx.check(Kind::Work, 1)?;
                    if i == 0 && *code == 0 {
                        if raw.trim_ascii() != kind.as_slice() {
                            return Err(L1EditError::Unsupported {
                                edit: "replace",
                                reason: "dwg_kind_changed".to_string(),
                            });
                        }
                        continue;
                    }
                    if *code == 0 {
                        return Err(L1EditError::Invalid("group_code_zero_position".to_string()));
                    }
                    let data = dxf::parse_raw(&kind, *code, raw)
                        .map(dxf::RawData::into_data)
                        .ok_or_else(|| L1EditError::Invalid(format!("invalid_tag_value:{code}")))?;
                    new_values.push(Value { code: *code, data });
                }
                object.values = new_values;
            }
            let mut wb_diag = Diagnostics::new();
            let wb_res = {
                let mut inner = Cx::new(cx.budget, &mut wb_diag, cx.cancel);
                scratch_file.write_back(&db, &mut inner)
            };
            match wb_res {
                Ok(()) => {}
                Err(Error::Stopped(stop)) => return Err(L1EditError::Stopped(stop)),
                Err(_) => {
                    return Err(L1EditError::Unsupported {
                        edit: "replace",
                        reason: "dwg_tags_write_back_unsupported".to_string(),
                    });
                }
            }
            for &record in tag_replacements.keys() {
                let Some(handle) = self.entries.get(record).map(|e| e.handle) else {
                    return Err(L1EditError::MissingRecord(record));
                };
                let Some(new_idx) = scratch_file.entries.iter().position(|e| e.handle == handle)
                else {
                    return Err(L1EditError::Invalid("dwg_object_data_missing".to_string()));
                };
                let data = scratch_file
                    .object_data(new_idx)
                    .ok_or_else(|| L1EditError::Invalid("dwg_object_data_missing".to_string()))?;
                encoded_from_tags.insert(record, data.to_vec());
            }
        }

        let mut work = self.snapshot(cx).map_err(map_dwg_err)?;
        {
            let mut txn = work.transaction();
            for (&record, &data) in &body_replacements {
                if txn.set_data(record, data).is_err() {
                    return Err(L1EditError::Invalid(format!(
                        "invalid_dwg_object_data:{record}"
                    )));
                }
            }
            for (&record, data) in &encoded_from_tags {
                if txn.set_data(record, data).is_err() {
                    return Err(L1EditError::Invalid(format!(
                        "invalid_dwg_object_data:{record}"
                    )));
                }
            }
            for &record in &removed {
                if txn.remove(record).is_err() {
                    return Err(L1EditError::MissingRecord(record));
                }
            }
            for &(handle, data) in &added {
                if txn.add(handle, data).is_err() {
                    return Err(L1EditError::Invalid("invalid_dwg_added_object".to_string()));
                }
            }
            let mut txn_diag = Diagnostics::new();
            let committed = {
                let mut inner = Cx::new(cx.budget, &mut txn_diag, cx.cancel);
                txn.commit(&mut inner)
            };
            match committed {
                Ok(()) => {}
                Err(Error::Stopped(stop)) => return Err(L1EditError::Stopped(stop)),
                Err(_) => return Err(L1EditError::Invalid("dwg_txn_commit_failed".to_string())),
            }
        }

        let mut out = Vec::new();
        let mut write_diag = Diagnostics::new();
        let written = {
            let mut inner = Cx::new(cx.budget, &mut write_diag, cx.cancel);
            Dwg::write(&work, &mut out, &mut inner)
        };
        match written {
            Ok(()) => {}
            Err(Error::Stopped(stop)) => return Err(L1EditError::Stopped(stop)),
            Err(_) => return Err(L1EditError::Invalid("dwg_write_failed".to_string())),
        }
        let mut read_diag = Diagnostics::new();
        let reread = {
            let mut inner = Cx::new(cx.budget, &mut read_diag, cx.cancel);
            Dwg::read(&out, &mut inner)
        };
        let reread = match reread {
            Ok(file) => file,
            Err(Error::Stopped(stop)) => return Err(L1EditError::Stopped(stop)),
            Err(_) => return Err(L1EditError::Invalid("dwg_reread_failed".to_string())),
        };
        Ok((reread, out, shifted))
    }
}

fn map_dwg_err(error: Error) -> L1EditError {
    match error {
        Error::Stopped(stop) => L1EditError::Stopped(stop),
        _ => L1EditError::Invalid("dwg_snapshot_failed".to_string()),
    }
}
