//! SXF（SFC・P21）の L1 ファイルモデルに対する共通 API 補助（#942、決定 0008・0012）。
//!
//! 未知フィーチャ・未知 STEP 実体を含む全レコードのセクション・生バイト・STEP パラメーターの取得と、
//! 非対象レコードおよびコメント・空白のバイト列を 1 バイトも変えないトランザクション編集を提供する。

use std::collections::{BTreeMap, BTreeSet};

use zumen_base::{Cx, Diagnostics, Kind, Stop, codes};
use zumen_sdk::{Codec, Error};

use crate::{Form, Marker, Mode, Record, SfcRecord, Sxf, SxfFile};

/// SXF の L1 編集が失敗した理由
#[derive(Debug)]
pub enum L1EditError {
    /// 名指ししたレコード番号が範囲外
    MissingRecord(usize),
    /// 指定した操作・レコード種別は受け付けられない
    Unsupported {
        /// 編集操作の種類（`replace`・`remove`・`insert`）
        edit: &'static str,
        /// 受け付けられない理由
        reason: String,
    },
    /// 渡した生バイト列・STEP 構文が SXF の規則に合わない
    Invalid(String),
    /// 予算超過または中断
    Stopped(Stop),
}

impl From<Stop> for L1EditError {
    fn from(stop: Stop) -> Self {
        Self::Stopped(stop)
    }
}

/// SXF の L1 トランザクションの 1 件の変更
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SxfL1Edit {
    /// 既存レコードを原本バイト列（STEP 文または SFC フィーチャコメント）で置換する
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
    /// `before` の手前（`None` なら `DATA` の `ENDSEC;` の手前）にレコードを挿入する
    InsertRaw {
        /// 挿入先の直後になるレコードの 0 始まりの番号（省略時は `DATA` の `ENDSEC;` の手前）
        before: Option<usize>,
        /// 挿入するレコードの原本バイト列
        bytes: Vec<u8>,
    },
}

fn is_structural_step(file: &SxfFile, record: &Record) -> bool {
    if record.id().is_some() || record.feature().is_some() {
        return false;
    }
    let kind = file.kind(record).to_ascii_uppercase();
    matches!(
        kind.as_slice(),
        b"ISO-10303-21" | b"HEADER" | b"DATA" | b"ENDSEC" | b"END-ISO-10303-21"
    )
}

fn is_required_header(file: &SxfFile, record: &Record) -> bool {
    if record.id().is_some() || record.feature().is_some() {
        return false;
    }
    let kind = file.kind(record).to_ascii_uppercase();
    matches!(
        kind.as_slice(),
        b"FILE_DESCRIPTION" | b"FILE_NAME" | b"FILE_SCHEMA"
    )
}

impl SxfFile {
    /// 元のファイル全体の生バイト列
    pub fn raw_bytes(&self) -> &[u8] {
        &self.src
    }

    /// 全レコードのセクション名（`HEADER`・`DATA`・またはセクション外は `None`）を求める
    pub fn l1_sections(&self, cx: &mut Cx<'_>) -> Result<Vec<Option<&'static str>>, Error> {
        let mut out = Vec::with_capacity(self.records.len());
        let mut current: Option<&'static str> = None;
        for record in &self.records {
            cx.check(Kind::Work, 1).map_err(|stop| {
                cx.report(stop.to_diagnostic());
                Error::Stopped(stop)
            })?;
            if record.id().is_none() && record.feature().is_none() && record.form() == Form::Keyword
            {
                let upper = self.kind(record).to_ascii_uppercase();
                match upper.as_slice() {
                    b"HEADER" => {
                        current = Some("HEADER");
                        out.push(current);
                    }
                    b"DATA" => {
                        current = Some("DATA");
                        out.push(current);
                    }
                    b"ENDSEC" => {
                        out.push(current.take());
                    }
                    b"ISO-10303-21" | b"END-ISO-10303-21" => {
                        current = None;
                        out.push(None);
                    }
                    _ => out.push(current),
                }
            } else {
                out.push(current);
            }
        }
        Ok(out)
    }

    /// SFC フィーチャコメントの開始マーカー文字列
    pub fn l1_sfc_marker(&self, record: &Record) -> Option<&'static str> {
        match record.marker()? {
            Marker::Sxf => Some("/*SXF"),
            Marker::Sxf3 => Some("/*SXF3"),
            Marker::Sxf31 => Some("/*SXF3.1"),
        }
    }

    /// SXF（SFC・P21）の L1 トランザクション変更を検証して適用し、新しいファイルモデルと書き出しバイト列を返す。
    ///
    /// 非対象レコードおよびレコード間のコメント・空白は 1 バイトも変えずに保持する。
    pub fn l1_apply(
        &self,
        edits: &[SxfL1Edit],
        cx: &mut Cx<'_>,
    ) -> Result<(SxfFile, Vec<u8>, bool), L1EditError> {
        let sections = self.l1_sections(cx).map_err(|err| match err {
            Error::Stopped(stop) => L1EditError::Stopped(stop),
            _ => L1EditError::Invalid("sxf_sections_failed".to_string()),
        })?;
        let data_endsec = self.records.iter().enumerate().find_map(|(idx, record)| {
            (sections.get(idx) == Some(&Some("DATA"))
                && record.id().is_none()
                && record.feature().is_none()
                && self.kind(record).eq_ignore_ascii_case(b"ENDSEC"))
            .then_some(idx)
        });

        let mut replacements: BTreeMap<usize, &[u8]> = BTreeMap::new();
        let mut removed: BTreeSet<usize> = BTreeSet::new();
        let mut insertions: BTreeMap<usize, Vec<&[u8]>> = BTreeMap::new();

        for edit in edits {
            cx.check(Kind::Work, 1)?;
            match edit {
                SxfL1Edit::ReplaceRaw { record, bytes } => {
                    let Some(found) = self.records.get(*record) else {
                        return Err(L1EditError::MissingRecord(*record));
                    };
                    if replacements.contains_key(record) || removed.contains(record) {
                        return Err(L1EditError::Unsupported {
                            edit: "replace",
                            reason: "duplicate_target".to_string(),
                        });
                    }
                    if is_structural_step(self, found) {
                        return Err(L1EditError::Unsupported {
                            edit: "replace",
                            reason: "structural_record".to_string(),
                        });
                    }
                    if bytes.is_empty() {
                        return Err(L1EditError::Invalid("empty_raw_bytes".to_string()));
                    }
                    replacements.insert(*record, bytes.as_slice());
                }
                SxfL1Edit::Remove { record } => {
                    let Some(found) = self.records.get(*record) else {
                        return Err(L1EditError::MissingRecord(*record));
                    };
                    if replacements.contains_key(record) || removed.contains(record) {
                        return Err(L1EditError::Unsupported {
                            edit: "remove",
                            reason: "duplicate_target".to_string(),
                        });
                    }
                    if is_structural_step(self, found) || is_required_header(self, found) {
                        return Err(L1EditError::Unsupported {
                            edit: "remove",
                            reason: "structural_record".to_string(),
                        });
                    }
                    removed.insert(*record);
                }
                SxfL1Edit::InsertRaw { before, bytes } => {
                    if bytes.is_empty() {
                        return Err(L1EditError::Invalid("empty_raw_bytes".to_string()));
                    }
                    let target = match *before {
                        Some(idx) => {
                            let Some(found) = self.records.get(idx) else {
                                return Err(L1EditError::MissingRecord(idx));
                            };
                            // `HEADER;` や `DATA;` の先頭自体やセクション外には挿入させない
                            let in_section = sections.get(idx).and_then(|s| *s).is_some();
                            let is_section_opener = found.id().is_none()
                                && found.feature().is_none()
                                && (self.kind(found).eq_ignore_ascii_case(b"HEADER")
                                    || self.kind(found).eq_ignore_ascii_case(b"DATA"));
                            if !in_section || is_section_opener {
                                return Err(L1EditError::Unsupported {
                                    edit: "insert",
                                    reason: "outside_section".to_string(),
                                });
                            }
                            idx
                        }
                        None => data_endsec.ok_or_else(|| {
                            L1EditError::Invalid("missing_data_endsec".to_string())
                        })?,
                    };
                    insertions.entry(target).or_default().push(bytes.as_slice());
                }
            }
        }

        let insert_count: usize = insertions.values().map(Vec::len).sum();
        let shifted = !removed.is_empty() || insert_count > 0;
        let expected_records = self.records.len() + insert_count - removed.len();

        let newline: &[u8] = if self.src.windows(2).any(|w| w == b"\r\n") {
            b"\r\n"
        } else {
            b"\n"
        };

        cx.check(Kind::DecodedBytes, self.src.len() as u64)?;
        let mut out = Vec::with_capacity(self.src.len());
        let mut cursor = 0usize;
        for (index, record) in self.records.iter().enumerate() {
            cx.check(Kind::Work, 1)?;
            let span = record.span();
            let gap = self.bytes(cursor..span.start);
            let has_inserts = insertions.contains_key(&index);
            if removed.contains(&index) && !has_inserts {
                if !gap.iter().all(u8::is_ascii_whitespace) {
                    out.extend_from_slice(gap);
                }
                cursor = span.end;
                continue;
            }
            out.extend_from_slice(gap);
            if let Some(items) = insertions.get(&index) {
                for &bytes in items {
                    cx.check(Kind::DecodedBytes, bytes.len() as u64)?;
                    out.extend_from_slice(bytes);
                    out.extend_from_slice(newline);
                }
            }
            if removed.contains(&index) {
                cursor = span.end;
                continue;
            }
            if let Some(&bytes) = replacements.get(&index) {
                cx.check(Kind::DecodedBytes, bytes.len() as u64)?;
                out.extend_from_slice(bytes);
            } else {
                out.extend_from_slice(self.bytes(span.clone()));
            }
            cursor = span.end;
        }
        out.extend_from_slice(self.bytes(cursor..self.src.len()));

        // 元ファイルの既存の構文警告件数を超えないことを確かめるため、元ファイルと編集後の両方で件数を比べる
        let base_invalid = count_sxf_invalid(&self.src, cx)?;
        cx.check(Kind::DecodedBytes, out.len() as u64)?;
        let mut reread_diag = Diagnostics::new();
        let reread = {
            let mut inner = Cx::new(cx.budget, &mut reread_diag, cx.cancel);
            Sxf::read(&out, &mut inner)
        };
        let reread = match reread {
            Ok(file) => file,
            Err(Error::Stopped(stop)) => return Err(L1EditError::Stopped(stop)),
            Err(_) => return Err(L1EditError::Invalid("sxf_reread_failed".to_string())),
        };
        let after_invalid = reread_diag
            .iter()
            .filter(|d| d.code() == codes::SXF_RECORD_INVALID)
            .map(|d| d.count())
            .sum::<u64>();
        if after_invalid > base_invalid {
            return Err(L1EditError::Invalid(
                "sxf_record_syntax_invalid".to_string(),
            ));
        }
        if reread.mode() != self.mode() {
            return Err(L1EditError::Invalid("sxf_mode_changed".to_string()));
        }
        if reread.records().len() != expected_records {
            return Err(L1EditError::Invalid(
                "sxf_record_count_mismatch".to_string(),
            ));
        }
        // 区切りの文（ISO-10303-21・HEADER・DATA・ENDSEC・END-ISO-10303-21）の並びは変えない。置き換え・挿入の
        // 中身が区切りだと、レコードの数が合っても実体が DATA の外に出る
        if structure(self, cx)? != structure(&reread, cx)? {
            return Err(L1EditError::Invalid("sxf_structure_changed".to_string()));
        }
        // P21 で新規に重複インスタンス番号が生じないことを検証する
        if self.mode() == Mode::P21 && (!replacements.is_empty() || insert_count > 0) {
            let base_dups = count_duplicate_ids(self);
            let after_dups = count_duplicate_ids(&reread);
            if after_dups > base_dups {
                return Err(L1EditError::Invalid("duplicate_instance_id".to_string()));
            }
        }
        Ok((reread, out, shifted))
    }
}

/// 区切りの文の種類を、ファイルの順に並べる
fn structure(file: &SxfFile, cx: &mut Cx<'_>) -> Result<Vec<Vec<u8>>, L1EditError> {
    cx.check(Kind::Work, file.records().len() as u64)?;
    Ok(file
        .records()
        .iter()
        .filter(|record| is_structural_step(file, record))
        .map(|record| file.kind(record).to_ascii_uppercase())
        .collect())
}

fn count_sxf_invalid(src: &[u8], cx: &mut Cx<'_>) -> Result<u64, L1EditError> {
    let mut diag = Diagnostics::new();
    let res = {
        let mut inner = Cx::new(cx.budget, &mut diag, cx.cancel);
        Sxf::read(src, &mut inner)
    };
    if let Err(Error::Stopped(stop)) = res {
        return Err(L1EditError::Stopped(stop));
    }
    Ok(diag
        .iter()
        .filter(|d| d.code() == codes::SXF_RECORD_INVALID)
        .map(|d| d.count())
        .sum())
}

fn count_duplicate_ids(file: &SxfFile) -> usize {
    let mut seen = BTreeSet::new();
    let mut dups = 0usize;
    for record in file.records() {
        if let Some(id) = record.id()
            && !seen.insert(id)
        {
            dups += 1;
        }
    }
    dups
}
