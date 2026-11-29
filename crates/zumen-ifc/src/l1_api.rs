//! IFC（STEP P21）の L1 ファイルモデルに対する共通 API 補助（#942、決定 0008・0012）。
//!
//! 未知・拡張エンティティを含む全レコードのセクション・生バイト・STEP パラメーターの取得と、
//! 非対象レコードおよびコメント・空白のバイト列を 1 バイトも変えないトランザクション編集を提供する。

use std::collections::{BTreeMap, BTreeSet};

use zumen_base::{Cx, Diagnostics, Kind, Stop, codes};
use zumen_sdk::{Codec, Error};

use crate::{Form, Ifc, IfcFile, Record};

/// IFC の L1 編集が失敗した理由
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
    /// 渡した生バイト列・STEP 構文が IFC の規則に合わない
    Invalid(String),
    /// 予算超過または中断
    Stopped(Stop),
}

impl From<Stop> for L1EditError {
    fn from(stop: Stop) -> Self {
        Self::Stopped(stop)
    }
}

/// IFC の L1 トランザクションの 1 件の変更
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IfcL1Edit {
    /// 既存レコードを原本 STEP バイト列で置換する
    ReplaceRaw {
        /// 対象レコードの 0 始まりの番号
        record: usize,
        /// 置き換える STEP 文の原本バイト列
        bytes: Vec<u8>,
    },
    /// 既存レコードを削除する
    Remove {
        /// 削除するレコードの 0 始まりの番号
        record: usize,
    },
    /// `before` の手前（`None` なら `DATA` の `ENDSEC;` の手前）に STEP 文を挿入する
    InsertRaw {
        /// 挿入先の直後になるレコードの 0 始まりの番号（省略時は `DATA` の `ENDSEC;` の手前）
        before: Option<usize>,
        /// 挿入する STEP 文の原本バイト列
        bytes: Vec<u8>,
    },
}

fn is_structural_step(file: &IfcFile, record: &Record) -> bool {
    if record.id().is_some() {
        return false;
    }
    let kind = file.kind(record).to_ascii_uppercase();
    matches!(
        kind.as_slice(),
        b"ISO-10303-21" | b"HEADER" | b"DATA" | b"ENDSEC" | b"END-ISO-10303-21"
    )
}

fn is_required_header(file: &IfcFile, record: &Record) -> bool {
    if record.id().is_some() {
        return false;
    }
    let kind = file.kind(record).to_ascii_uppercase();
    matches!(
        kind.as_slice(),
        b"FILE_DESCRIPTION" | b"FILE_NAME" | b"FILE_SCHEMA"
    )
}

impl IfcFile {
    /// 元の IFC-SPF バイト列全体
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
            if record.id().is_none() && record.form() == Form::Keyword {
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

    /// IFC-SPF の L1 トランザクション変更を検証して適用し、新しいファイルモデルと書き出しバイト列を返す。
    ///
    /// 非対象レコードおよびレコード間のコメント・空白は 1 バイトも変えずに保持する。
    pub fn l1_apply(
        &self,
        edits: &[IfcL1Edit],
        cx: &mut Cx<'_>,
    ) -> Result<(IfcFile, Vec<u8>, bool), L1EditError> {
        let sections = self.l1_sections(cx).map_err(|err| match err {
            Error::Stopped(stop) => L1EditError::Stopped(stop),
            _ => L1EditError::Invalid("ifc_sections_failed".to_string()),
        })?;
        let data_endsec = self.records.iter().enumerate().find_map(|(idx, record)| {
            (sections.get(idx) == Some(&Some("DATA"))
                && record.id().is_none()
                && self.kind(record).eq_ignore_ascii_case(b"ENDSEC"))
            .then_some(idx)
        });

        let mut replacements: BTreeMap<usize, &[u8]> = BTreeMap::new();
        let mut removed: BTreeSet<usize> = BTreeSet::new();
        let mut insertions: BTreeMap<usize, Vec<&[u8]>> = BTreeMap::new();

        for edit in edits {
            cx.check(Kind::Work, 1)?;
            match edit {
                IfcL1Edit::ReplaceRaw { record, bytes } => {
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
                IfcL1Edit::Remove { record } => {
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
                IfcL1Edit::InsertRaw { before, bytes } => {
                    if bytes.is_empty() {
                        return Err(L1EditError::Invalid("empty_raw_bytes".to_string()));
                    }
                    let target = match *before {
                        Some(idx) => {
                            let Some(found) = self.records.get(idx) else {
                                return Err(L1EditError::MissingRecord(idx));
                            };
                            let in_section = sections.get(idx).and_then(|s| *s).is_some();
                            let is_section_opener = found.id().is_none()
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

        let (base_invalid, base_dups) = count_ifc_issues(&self.src, cx)?;
        cx.check(Kind::DecodedBytes, out.len() as u64)?;
        let mut reread_diag = Diagnostics::new();
        let reread = {
            let mut inner = Cx::new(cx.budget, &mut reread_diag, cx.cancel);
            Ifc::read(&out, &mut inner)
        };
        #[cfg(feature = "building")]
        let mut reread = match reread {
            Ok(file) => file,
            Err(Error::Stopped(stop)) => return Err(L1EditError::Stopped(stop)),
            Err(_) => return Err(L1EditError::Invalid("ifc_reread_failed".to_string())),
        };
        #[cfg(not(feature = "building"))]
        let reread = match reread {
            Ok(file) => file,
            Err(Error::Stopped(stop)) => return Err(L1EditError::Stopped(stop)),
            Err(_) => return Err(L1EditError::Invalid("ifc_reread_failed".to_string())),
        };
        let after_invalid = reread_diag
            .iter()
            .filter(|d| d.code() == codes::IFC_RECORD_INVALID)
            .map(|d| d.count())
            .sum::<u64>();
        if after_invalid > base_invalid {
            return Err(L1EditError::Invalid(
                "ifc_record_syntax_invalid".to_string(),
            ));
        }
        let after_dups = reread_diag
            .iter()
            .filter(|d| d.code() == codes::IFC_DUPLICATE_DROPPED)
            .map(|d| d.count())
            .sum::<u64>();
        if after_dups > base_dups {
            return Err(L1EditError::Invalid("duplicate_instance_id".to_string()));
        }
        if reread.records().len() != expected_records {
            return Err(L1EditError::Invalid(
                "ifc_record_count_mismatch".to_string(),
            ));
        }
        // 区切りの文（ISO-10303-21・HEADER・DATA・ENDSEC・END-ISO-10303-21）の並びは変えない。置き換え・挿入の
        // 中身が区切りだと、レコードの数が合っても実体が DATA の外に出る
        if structure(self, cx)? != structure(&reread, cx)? {
            return Err(L1EditError::Invalid("ifc_structure_changed".to_string()));
        }
        // 編集で新しく宙に浮いた参照は、開くときと同じ ifc.reference.missing で示す（止めはしない）
        let before = missing_references(self, cx)?;
        let after = missing_references(&reread, cx)?;
        for (id, records) in &after {
            if before.get(id).map_or(0, Vec::len) >= records.len() {
                continue;
            }
            for &at in records {
                if let Some(record) = reread.records().get(at) {
                    cx.report(
                        zumen_base::Diagnostic::new(codes::IFC_REFERENCE_MISSING)
                            .with("id", *id)
                            .at(crate::at_bytes(record.span())),
                    );
                }
            }
        }
        #[cfg(feature = "building")]
        reread.set_text_encoding(self.text_encoding());
        Ok((reread, out, shifted))
    }
}

/// 区切りの文の種類を、ファイルの順に並べる
fn structure(file: &IfcFile, cx: &mut Cx<'_>) -> Result<Vec<Vec<u8>>, L1EditError> {
    cx.check(Kind::Work, file.records().len() as u64)?;
    Ok(file
        .records()
        .iter()
        .filter(|record| is_structural_step(file, record))
        .map(|record| file.kind(record).to_ascii_uppercase())
        .collect())
}

/// 指す先のない参照の ID と、その参照を持つレコードの番号
fn missing_references(
    file: &IfcFile,
    cx: &mut Cx<'_>,
) -> Result<BTreeMap<u64, Vec<usize>>, L1EditError> {
    let mut out: BTreeMap<u64, Vec<usize>> = BTreeMap::new();
    for (at, record) in file.records().iter().enumerate() {
        let references = file.references(record);
        cx.check(Kind::Work, 1 + references.len() as u64)?;
        for id in references {
            if !file.index.contains_key(&id) {
                out.entry(id).or_default().push(at);
            }
        }
    }
    Ok(out)
}

fn count_ifc_issues(src: &[u8], cx: &mut Cx<'_>) -> Result<(u64, u64), L1EditError> {
    let mut diag = Diagnostics::new();
    let res = {
        let mut inner = Cx::new(cx.budget, &mut diag, cx.cancel);
        Ifc::read(src, &mut inner)
    };
    if let Err(Error::Stopped(stop)) = res {
        return Err(L1EditError::Stopped(stop));
    }
    let invalid = diag
        .iter()
        .filter(|d| d.code() == codes::IFC_RECORD_INVALID)
        .map(|d| d.count())
        .sum();
    let dups = diag
        .iter()
        .filter(|d| d.code() == codes::IFC_DUPLICATE_DROPPED)
        .map(|d| d.count())
        .sum();
    Ok((invalid, dups))
}
