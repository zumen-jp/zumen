//! JWW の L1 ファイルモデルに対する共通 API 補助（#942、決定 0008・0012）。
//!
//! ヘッダー・図形・ブロック定義・画像・末尾の未知データを含む全レコードのメタデータ・
//! 構造化生フィールド・原本バイトの取得と、非対象レコードのバイト列を保つトランザクション編集を提供する。

use std::collections::{BTreeMap, BTreeSet};

use zumen_base::{Cx, Diagnostics, Kind, Stop, codes};
use zumen_sdk::{Codec, Error};

use crate::parse::Reader;
use crate::{Jww, JwwFile, Record, RecordKind, Tag};

/// 図形の共通フィールドに線幅が入る最初のバージョン
const PEN_WIDTH_SINCE: u32 = 351;

/// JWW の L1 編集が失敗した理由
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
    /// 渡した生バイト列・クラス名・本体が JWW の規則に合わない
    Invalid(String),
    /// 予算超過または中断
    Stopped(Stop),
}

impl From<Stop> for L1EditError {
    fn from(stop: Stop) -> Self {
        Self::Stopped(stop)
    }
}

/// JWW レコードの構造化生フィールド値
#[derive(Clone, Debug, PartialEq)]
pub enum JwwFieldValue {
    /// 整数値
    Int(i64),
    /// 浮動小数点数
    Float(f64),
    /// 文字列（CP932 の復号結果）
    Text(String),
    /// 生バイト列
    Bytes(Vec<u8>),
}

/// JWW の L1 トランザクションの 1 件の変更
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JwwL1Edit {
    /// レコード全体の原本バイト列を置換する（Header・Image・Trailer）
    ReplaceRaw {
        /// 対象レコードの 0 始まりの番号
        record: usize,
        /// 置き換える原本バイト列
        bytes: Vec<u8>,
    },
    /// MFC CArchive タグの後ろの本体バイト列を置換する（Entity・Block）
    ReplaceBody {
        /// 対象レコードの 0 始まりの番号
        record: usize,
        /// 置き換える本体バイト列
        body: Vec<u8>,
    },
    /// 図形レコード（Entity・Null）を削除する
    Remove {
        /// 削除するレコードの 0 始まりの番号
        record: usize,
    },
    /// 新しい図形レコードを挿入する
    InsertEntity {
        /// 挿入先の直後になるレコードの 0 始まりの番号（省略時は末尾）
        before: Option<usize>,
        /// ブロック定義レコードの番号（省略時はモデル空間の図形列）
        block_record: Option<usize>,
        /// MFC クラス名（例: `CDataSen`）
        class_name: Vec<u8>,
        /// MFC スキーマ番号（省略時は既定の 0）
        class_schema: Option<u16>,
        /// MFC タグの後ろの本体バイト列
        body: Vec<u8>,
    },
}

/// 挿入する JWW 図形 1 件（クラス名・明示スキーマ・本体バイト列）
type InsertedEntity<'a> = (&'a [u8], Option<u16>, &'a [u8]);
/// レコード位置ごとの挿入一覧
type InsertedByIndex<'a> = BTreeMap<usize, Vec<InsertedEntity<'a>>>;

impl JwwFile {
    /// 指定レコードのセクション・コンテナー名
    pub fn l1_section(&self, index: usize) -> Option<String> {
        let record = self.records.get(index)?;
        Some(match record.kind() {
            RecordKind::Header => "header".to_string(),
            RecordKind::Entity | RecordKind::Null => match record.block() {
                Some(block) => format!("block/{block}"),
                None => "entities".to_string(),
            },
            RecordKind::Block => "blocks".to_string(),
            RecordKind::ImageCount | RecordKind::Image => "images".to_string(),
            RecordKind::Trailer => "trailer".to_string(),
        })
    }

    /// 指定レコードのクラス名・スキーマ番号・タグ種別（図形とブロック定義のみ）
    pub fn l1_tag_info(&self, index: usize) -> Option<(Tag, &[u8], u16)> {
        let record = self.records.get(index)?;
        let (tag, class_idx) = record.tag()?;
        let class = self.classes.get(class_idx)?;
        Some((tag, self.bytes(class.name()), class.schema()))
    }

    /// 画像レコードの名前（UTF-8 なら文字列、非 UTF-8 なら損失あり表示用）
    pub fn l1_image_name(&self, index: usize) -> Option<Vec<u8>> {
        let record = self.records.get(index)?;
        if record.kind() != RecordKind::Image {
            return None;
        }
        let mut r = Reader::new(&self.src, record.span().start);
        let (_, name) = r.string().ok()?;
        Some(name.to_vec())
    }

    /// 指定レコードから読める構造化生フィールドの一覧
    pub fn l1_fields(&self, index: usize) -> Vec<(String, JwwFieldValue)> {
        let Some(record) = self.records.get(index) else {
            return Vec::new();
        };
        let mut fields = Vec::new();
        match record.kind() {
            RecordKind::Header => {
                fields.push((
                    "magic".to_string(),
                    JwwFieldValue::Text("JwwData.".to_string()),
                ));
                fields.push((
                    "version".to_string(),
                    JwwFieldValue::Int(i64::from(self.version)),
                ));
                let slice = self.bytes(record.span());
                let mut r = Reader::new(slice, 12);
                if let Ok((_, memo)) = r.string() {
                    fields.push(("memo".to_string(), JwwFieldValue::Bytes(memo.to_vec())));
                    if let Ok(paper) = r.u32() {
                        fields.push((
                            "paper_size".to_string(),
                            JwwFieldValue::Int(i64::from(paper)),
                        ));
                    }
                    if let Ok(write_group) = r.u32() {
                        fields.push((
                            "write_group".to_string(),
                            JwwFieldValue::Int(i64::from(write_group)),
                        ));
                    }
                }
            }
            RecordKind::Entity => {
                let body = self.bytes(record.body());
                let class_name = self.kind_name(record);
                let mut r = Reader::new(body, 0);
                if push_base_fields(&mut r, self.version, &mut fields) {
                    push_entity_fields(&mut r, class_name, &mut fields);
                }
            }
            RecordKind::Block => {
                let body = self.bytes(record.body());
                let mut r = Reader::new(body, 0);
                if push_base_fields(&mut r, self.version, &mut fields) {
                    if let Ok(number) = r.u32() {
                        fields.push((
                            "block_number".to_string(),
                            JwwFieldValue::Int(i64::from(number)),
                        ));
                    }
                    if let Ok(used) = r.u32() {
                        fields.push(("used".to_string(), JwwFieldValue::Int(i64::from(used))));
                    }
                    if let Ok(time) = r.u32() {
                        fields.push(("timestamp".to_string(), JwwFieldValue::Int(i64::from(time))));
                    }
                    if let Ok((_, name)) = r.string() {
                        fields.push(("name".to_string(), JwwFieldValue::Bytes(name.to_vec())));
                    }
                }
            }
            RecordKind::ImageCount => {
                let slice = self.bytes(record.span());
                let mut r = Reader::new(slice, 0);
                if let Ok(count) = r.u32() {
                    fields.push(("count".to_string(), JwwFieldValue::Int(i64::from(count))));
                }
            }
            RecordKind::Image => {
                let slice = self.bytes(record.span());
                let mut r = Reader::new(slice, 0);
                if let Ok((_, name)) = r.string() {
                    fields.push(("name".to_string(), JwwFieldValue::Bytes(name.to_vec())));
                    if let Ok(size) = r.u32() {
                        fields.push(("size".to_string(), JwwFieldValue::Int(i64::from(size))));
                    }
                }
            }
            RecordKind::Null | RecordKind::Trailer => {}
        }
        fields
    }

    /// JWW の L1 トランザクション変更を検証して適用し、新しいファイルモデルと書き出しバイト列を返す。
    ///
    /// 置換のみのときは対象レコードの範囲（本体または全体）だけを差し替え、ほかのレコードの
    /// バイト列（MFC タグ・ヘッダー・画像・未知末尾データを含む）を 1 バイトも変えずに保持する。
    /// 削除・挿入を含むときは MFC CArchive の件数とクラスのタグを数え直し、未変更図形の本体と
    /// ヘッダー・画像・末尾データをそのまま保つ。
    pub fn l1_apply(
        &self,
        edits: &[JwwL1Edit],
        cx: &mut Cx<'_>,
    ) -> Result<(JwwFile, Vec<u8>, bool), L1EditError> {
        let mut raw_replacements: BTreeMap<usize, &[u8]> = BTreeMap::new();
        let mut body_replacements: BTreeMap<usize, &[u8]> = BTreeMap::new();
        let mut removed: BTreeSet<usize> = BTreeSet::new();
        let mut inserts_before: InsertedByIndex<'_> = BTreeMap::new();
        let mut inserts_end_top: Vec<InsertedEntity<'_>> = Vec::new();
        let mut inserts_end_block: InsertedByIndex<'_> = BTreeMap::new();

        for edit in edits {
            cx.check(Kind::Work, 1)?;
            match edit {
                JwwL1Edit::ReplaceRaw { record, bytes } => {
                    let Some(found) = self.records.get(*record) else {
                        return Err(L1EditError::MissingRecord(*record));
                    };
                    if raw_replacements.contains_key(record)
                        || body_replacements.contains_key(record)
                        || removed.contains(record)
                    {
                        return Err(L1EditError::Unsupported {
                            edit: "replace",
                            reason: "duplicate_target".to_string(),
                        });
                    }
                    match found.kind() {
                        RecordKind::Header | RecordKind::Image | RecordKind::Trailer => {
                            raw_replacements.insert(*record, bytes.as_slice());
                        }
                        _ => {
                            return Err(L1EditError::Unsupported {
                                edit: "replace",
                                reason: "use_body_hex_for_jww_object".to_string(),
                            });
                        }
                    }
                }
                JwwL1Edit::ReplaceBody { record, body } => {
                    let Some(found) = self.records.get(*record) else {
                        return Err(L1EditError::MissingRecord(*record));
                    };
                    if raw_replacements.contains_key(record)
                        || body_replacements.contains_key(record)
                        || removed.contains(record)
                    {
                        return Err(L1EditError::Unsupported {
                            edit: "replace",
                            reason: "duplicate_target".to_string(),
                        });
                    }
                    match found.kind() {
                        RecordKind::Entity | RecordKind::Block => {
                            body_replacements.insert(*record, body.as_slice());
                        }
                        _ => {
                            return Err(L1EditError::Unsupported {
                                edit: "replace",
                                reason: "body_hex_only_for_entity_or_block".to_string(),
                            });
                        }
                    }
                }
                JwwL1Edit::Remove { record } => {
                    let Some(found) = self.records.get(*record) else {
                        return Err(L1EditError::MissingRecord(*record));
                    };
                    if raw_replacements.contains_key(record)
                        || body_replacements.contains_key(record)
                        || removed.contains(record)
                    {
                        return Err(L1EditError::Unsupported {
                            edit: "remove",
                            reason: "duplicate_target".to_string(),
                        });
                    }
                    match found.kind() {
                        RecordKind::Entity | RecordKind::Null => {
                            removed.insert(*record);
                        }
                        _ => {
                            return Err(L1EditError::Unsupported {
                                edit: "remove",
                                reason: "structural_record".to_string(),
                            });
                        }
                    }
                }
                JwwL1Edit::InsertEntity {
                    before,
                    block_record,
                    class_name,
                    class_schema,
                    body,
                } => {
                    if class_name.is_empty() || class_name.len() > usize::from(u16::MAX) {
                        return Err(L1EditError::Invalid("invalid_class_name".to_string()));
                    }
                    if let Some(target_block) = *block_record {
                        let Some(found) = self.records.get(target_block) else {
                            return Err(L1EditError::MissingRecord(target_block));
                        };
                        if found.kind() != RecordKind::Block {
                            return Err(L1EditError::Unsupported {
                                edit: "insert",
                                reason: "block_record_not_block".to_string(),
                            });
                        }
                    }
                    if let Some(before_idx) = *before {
                        let Some(found) = self.records.get(before_idx) else {
                            return Err(L1EditError::MissingRecord(before_idx));
                        };
                        if !matches!(found.kind(), RecordKind::Entity | RecordKind::Null) {
                            return Err(L1EditError::Unsupported {
                                edit: "insert",
                                reason: "before_must_be_entity".to_string(),
                            });
                        }
                        if block_record.is_some() && found.block() != *block_record {
                            return Err(L1EditError::Invalid("before_block_mismatch".to_string()));
                        }
                        inserts_before.entry(before_idx).or_default().push((
                            class_name.as_slice(),
                            *class_schema,
                            body.as_slice(),
                        ));
                    } else if let Some(target_block) = *block_record {
                        inserts_end_block.entry(target_block).or_default().push((
                            class_name.as_slice(),
                            *class_schema,
                            body.as_slice(),
                        ));
                    } else {
                        inserts_end_top.push((
                            class_name.as_slice(),
                            *class_schema,
                            body.as_slice(),
                        ));
                    }
                }
            }
        }

        let insert_count = inserts_before.values().map(Vec::len).sum::<usize>()
            + inserts_end_top.len()
            + inserts_end_block.values().map(Vec::len).sum::<usize>();
        let shifted = !removed.is_empty() || insert_count > 0;
        let expected_records = self.records.len() + insert_count - removed.len();
        let had_trailer = self
            .records
            .last()
            .is_some_and(|r| r.kind() == RecordKind::Trailer);

        let out = if !shifted {
            // 置換のみ: 対象レコードのバイト範囲（または本体範囲）だけを厳密に差し替え、
            // ほかのすべてのレコードと MFC タグを 1 バイトも変えずに保持する
            cx.check(Kind::DecodedBytes, self.src.len() as u64)?;
            let mut out = Vec::with_capacity(self.src.len());
            let mut end = 0usize;
            for (index, record) in self.records.iter().enumerate() {
                cx.check(Kind::Work, 1)?;
                out.extend_from_slice(self.bytes(end..record.span().start));
                if let Some(&raw) = raw_replacements.get(&index) {
                    cx.check(Kind::DecodedBytes, raw.len() as u64)?;
                    out.extend_from_slice(raw);
                } else if let Some(&body) = body_replacements.get(&index) {
                    cx.check(Kind::DecodedBytes, body.len() as u64)?;
                    out.extend_from_slice(self.bytes(record.span().start..record.body().start));
                    out.extend_from_slice(body);
                    out.extend_from_slice(self.bytes(record.body().end..record.span().end));
                } else {
                    out.extend_from_slice(self.bytes(record.span()));
                }
                end = record.span().end;
            }
            out.extend_from_slice(self.bytes(end..self.src.len()));
            out
        } else {
            rebuild_jww(
                self,
                &raw_replacements,
                &body_replacements,
                &removed,
                &inserts_before,
                &inserts_end_top,
                &inserts_end_block,
                cx,
            )?
        };

        cx.check(Kind::DecodedBytes, out.len() as u64)?;
        let mut quiet = Diagnostics::new();
        let reread = {
            let mut inner = Cx::new(cx.budget, &mut quiet, cx.cancel);
            Jww::read(&out, &mut inner)
        };
        let reread = match reread {
            Ok(file) => file,
            Err(Error::Stopped(stop)) => return Err(L1EditError::Stopped(stop)),
            Err(_) => return Err(L1EditError::Invalid("jww_reread_failed".to_string())),
        };
        // 元に壊れた末尾がなかったのに新たに JWW_TRAILER_INVALID が出た場合は破損とみなして拒否する
        let new_trailer_invalid = quiet
            .iter()
            .any(|diag| diag.code() == codes::JWW_TRAILER_INVALID);
        if !had_trailer && new_trailer_invalid {
            return Err(L1EditError::Invalid("jww_trailer_corrupted".to_string()));
        }
        // レコード件数が編集予定と合わない場合（本体長がずれて後続を誤読した場合など）は拒否する
        let replaced_trailer_empty = raw_replacements.iter().any(|(&idx, raw)| {
            self.records
                .get(idx)
                .is_some_and(|r| r.kind() == RecordKind::Trailer)
                && raw.is_empty()
        });
        let expected_after = if replaced_trailer_empty {
            expected_records.saturating_sub(1)
        } else {
            expected_records
        };
        if reread.records().len() != expected_after {
            return Err(L1EditError::Invalid(
                "jww_record_count_mismatch".to_string(),
            ));
        }
        Ok((reread, out, shifted))
    }
}

fn push_base_fields(
    r: &mut Reader<'_>,
    version: u32,
    fields: &mut Vec<(String, JwwFieldValue)>,
) -> bool {
    let Ok(group_count) = r.u32() else {
        return false;
    };
    let Ok(pen_style) = r.u8() else {
        return false;
    };
    let Ok(pen_color) = r.u16() else {
        return false;
    };
    fields.push((
        "group_count".to_string(),
        JwwFieldValue::Int(i64::from(group_count)),
    ));
    fields.push((
        "pen_style".to_string(),
        JwwFieldValue::Int(i64::from(pen_style)),
    ));
    fields.push((
        "pen_color".to_string(),
        JwwFieldValue::Int(i64::from(pen_color)),
    ));
    if version >= PEN_WIDTH_SINCE {
        let Ok(pen_width) = r.u16() else {
            return false;
        };
        fields.push((
            "pen_width".to_string(),
            JwwFieldValue::Int(i64::from(pen_width)),
        ));
    }
    let Ok(layer) = r.u16() else {
        return false;
    };
    let Ok(layer_group) = r.u16() else {
        return false;
    };
    let Ok(flag) = r.u16() else {
        return false;
    };
    fields.push(("layer".to_string(), JwwFieldValue::Int(i64::from(layer))));
    fields.push((
        "layer_group".to_string(),
        JwwFieldValue::Int(i64::from(layer_group)),
    ));
    fields.push(("flag".to_string(), JwwFieldValue::Int(i64::from(flag))));
    true
}

fn push_f64(fields: &mut Vec<(String, JwwFieldValue)>, name: &str, value: f64) {
    if value.is_finite() {
        fields.push((name.to_string(), JwwFieldValue::Float(value)));
    }
}

fn read_f64(r: &mut Reader<'_>) -> Option<f64> {
    let mut bytes = [0u8; 8];
    for slot in &mut bytes {
        *slot = r.u8().ok()?;
    }
    Some(f64::from_le_bytes(bytes))
}

fn push_entity_fields(
    r: &mut Reader<'_>,
    class_name: &[u8],
    fields: &mut Vec<(String, JwwFieldValue)>,
) {
    match class_name {
        b"CDataSen" => {
            if let (Some(x1), Some(y1), Some(x2), Some(y2)) =
                (read_f64(r), read_f64(r), read_f64(r), read_f64(r))
            {
                push_f64(fields, "start_x", x1);
                push_f64(fields, "start_y", y1);
                push_f64(fields, "end_x", x2);
                push_f64(fields, "end_y", y2);
            }
        }
        b"CDataTen" => {
            if let (Some(x), Some(y), Ok(flags)) = (read_f64(r), read_f64(r), r.u32()) {
                push_f64(fields, "x", x);
                push_f64(fields, "y", y);
                fields.push((
                    "point_flags".to_string(),
                    JwwFieldValue::Int(i64::from(flags)),
                ));
            }
        }
        b"CDataEnko" => {
            if let (
                Some(cx),
                Some(cy),
                Some(radius),
                Some(start_angle),
                Some(sweep_angle),
                Some(flatness),
                Some(angle),
                Ok(is_circle),
            ) = (
                read_f64(r),
                read_f64(r),
                read_f64(r),
                read_f64(r),
                read_f64(r),
                read_f64(r),
                read_f64(r),
                r.u32(),
            ) {
                push_f64(fields, "center_x", cx);
                push_f64(fields, "center_y", cy);
                push_f64(fields, "radius", radius);
                push_f64(fields, "start_angle", start_angle);
                push_f64(fields, "sweep_angle", sweep_angle);
                push_f64(fields, "flatness", flatness);
                push_f64(fields, "angle", angle);
                fields.push((
                    "is_circle".to_string(),
                    JwwFieldValue::Int(i64::from(is_circle)),
                ));
            }
        }
        b"CDataMoji" => {
            if let (
                Some(x1),
                Some(y1),
                Some(x2),
                Some(y2),
                Ok(text_type),
                Some(width),
                Some(height),
                Some(spacing),
                Some(angle),
                Ok((_, font)),
                Ok((_, text)),
            ) = (
                read_f64(r),
                read_f64(r),
                read_f64(r),
                read_f64(r),
                r.u32(),
                read_f64(r),
                read_f64(r),
                read_f64(r),
                read_f64(r),
                r.string(),
                r.string(),
            ) {
                push_f64(fields, "start_x", x1);
                push_f64(fields, "start_y", y1);
                push_f64(fields, "end_x", x2);
                push_f64(fields, "end_y", y2);
                fields.push((
                    "text_type".to_string(),
                    JwwFieldValue::Int(i64::from(text_type)),
                ));
                push_f64(fields, "width", width);
                push_f64(fields, "height", height);
                push_f64(fields, "spacing", spacing);
                push_f64(fields, "angle", angle);
                fields.push(("font".to_string(), JwwFieldValue::Bytes(font.to_vec())));
                fields.push(("text".to_string(), JwwFieldValue::Bytes(text.to_vec())));
            }
        }
        b"CDataBlock" => {
            if let (Some(x), Some(y), Some(sx), Some(sy), Some(angle), Ok(block_number)) = (
                read_f64(r),
                read_f64(r),
                read_f64(r),
                read_f64(r),
                read_f64(r),
                r.u32(),
            ) {
                push_f64(fields, "ref_x", x);
                push_f64(fields, "ref_y", y);
                push_f64(fields, "scale_x", sx);
                push_f64(fields, "scale_y", sy);
                push_f64(fields, "angle", angle);
                fields.push((
                    "block_number".to_string(),
                    JwwFieldValue::Int(i64::from(block_number)),
                ));
            }
        }
        _ => {}
    }
}

#[expect(clippy::too_many_arguments)]
fn rebuild_jww(
    file: &JwwFile,
    raw_replacements: &BTreeMap<usize, &[u8]>,
    body_replacements: &BTreeMap<usize, &[u8]>,
    removed: &BTreeSet<usize>,
    inserts_before: &InsertedByIndex<'_>,
    inserts_end_top: &[InsertedEntity<'_>],
    inserts_end_block: &InsertedByIndex<'_>,
    cx: &mut Cx<'_>,
) -> Result<Vec<u8>, L1EditError> {
    let records = file.records();
    let Some(header) = records.first().filter(|r| r.kind() == RecordKind::Header) else {
        return Err(L1EditError::Invalid("missing_jww_header".to_string()));
    };
    let header_end = header.span().end;
    cx.check(Kind::DecodedBytes, file.src.len() as u64)?;
    let mut out = Vec::with_capacity(file.src.len());
    if let Some(&raw) = raw_replacements.get(&0) {
        out.extend_from_slice(raw);
    } else {
        out.extend_from_slice(file.bytes(0..header_end));
    }

    let mut r = Reader::new(&file.src, header_end);
    let entities = read_count(&mut r)
        .ok_or_else(|| L1EditError::Invalid("missing_entity_count".to_string()))?;
    let mut at = 1usize;
    let mut top_indices = Vec::new();
    for _ in 0..entities {
        cx.check(Kind::Work, 1)?;
        let Some(record) = records.get(at) else {
            return Err(L1EditError::Invalid("truncated_entities".to_string()));
        };
        if record.block().is_some() {
            return Err(L1EditError::Invalid("unexpected_block_entity".to_string()));
        }
        top_indices.push(at);
        r.pos = record.span().end;
        at += 1;
    }

    let mut numbers: BTreeMap<(Vec<u8>, u16), u32> = BTreeMap::new();
    let mut next_pid = 1u32;

    let top_kept = top_indices
        .iter()
        .filter(|idx| !removed.contains(idx))
        .count();
    let top_inserted = top_indices
        .iter()
        .map(|idx| inserts_before.get(idx).map_or(0, Vec::len))
        .sum::<usize>()
        + inserts_end_top.len();
    write_count(&mut out, top_kept + top_inserted);

    for &idx in &top_indices {
        cx.check(Kind::Work, 1)?;
        if let Some(items) = inserts_before.get(&idx) {
            for &(class, schema, body) in items {
                write_added_object(
                    file,
                    class,
                    schema,
                    body,
                    &mut out,
                    &mut numbers,
                    &mut next_pid,
                )?;
            }
        }
        if !removed.contains(&idx) {
            let Some(record) = records.get(idx) else {
                return Err(L1EditError::MissingRecord(idx));
            };
            write_existing_object(
                file,
                idx,
                record.span().end,
                body_replacements.get(&idx).copied(),
                &mut out,
                &mut numbers,
                &mut next_pid,
            )?;
        }
    }
    for &(class, schema, body) in inserts_end_top {
        cx.check(Kind::Work, 1)?;
        write_added_object(
            file,
            class,
            schema,
            body,
            &mut out,
            &mut numbers,
            &mut next_pid,
        )?;
    }

    let blocks = read_count(&mut r)
        .ok_or_else(|| L1EditError::Invalid("missing_block_count".to_string()))?;
    write_count(&mut out, blocks as usize);
    for _ in 0..blocks {
        cx.check(Kind::Work, 1)?;
        let Some(record) = records.get(at) else {
            return Err(L1EditError::Invalid("truncated_blocks".to_string()));
        };
        let definition = at;
        let head_end = block_head_end(file, record)
            .ok_or_else(|| L1EditError::Invalid("invalid_block_header".to_string()))?;
        let mut inner_reader = Reader::new(&file.src, head_end);
        let inner_count = read_count(&mut inner_reader)
            .ok_or_else(|| L1EditError::Invalid("missing_block_inner_count".to_string()))?;
        if inner_reader.pos != record.span().end {
            return Err(L1EditError::Invalid(
                "block_header_span_mismatch".to_string(),
            ));
        }
        let block_body = body_replacements.get(&definition).copied();
        if let Some(custom) = block_body {
            // ブロック本体の置換バイト列には中の一覧の件数を含めずに渡すか含めるか:
            // 既存 body には末尾に inner_count が含まれるため、件数を末尾から切り分けて書き直す
            let inner_count_len = record.span().end - head_end;
            let custom_head = custom
                .len()
                .checked_sub(inner_count_len)
                .and_then(|len| custom.get(..len))
                .ok_or_else(|| L1EditError::Invalid("invalid_block_body".to_string()))?;
            write_existing_object(
                file,
                definition,
                head_end,
                Some(custom_head),
                &mut out,
                &mut numbers,
                &mut next_pid,
            )?;
        } else {
            write_existing_object(
                file,
                definition,
                head_end,
                None,
                &mut out,
                &mut numbers,
                &mut next_pid,
            )?;
        }
        at += 1;
        let mut child_indices = Vec::new();
        for _ in 0..inner_count {
            cx.check(Kind::Work, 1)?;
            let Some(child) = records.get(at) else {
                return Err(L1EditError::Invalid("truncated_block_entities".to_string()));
            };
            if child.block() != Some(definition) {
                return Err(L1EditError::Invalid("block_child_mismatch".to_string()));
            }
            child_indices.push(at);
            at += 1;
        }
        let child_kept = child_indices
            .iter()
            .filter(|idx| !removed.contains(idx))
            .count();
        let child_inserted = child_indices
            .iter()
            .map(|idx| inserts_before.get(idx).map_or(0, Vec::len))
            .sum::<usize>()
            + inserts_end_block.get(&definition).map_or(0, Vec::len);
        write_count(&mut out, child_kept + child_inserted);
        for &idx in &child_indices {
            cx.check(Kind::Work, 1)?;
            if let Some(items) = inserts_before.get(&idx) {
                for &(class, schema, body) in items {
                    write_added_object(
                        file,
                        class,
                        schema,
                        body,
                        &mut out,
                        &mut numbers,
                        &mut next_pid,
                    )?;
                }
            }
            if !removed.contains(&idx) {
                let Some(record) = records.get(idx) else {
                    return Err(L1EditError::MissingRecord(idx));
                };
                write_existing_object(
                    file,
                    idx,
                    record.span().end,
                    body_replacements.get(&idx).copied(),
                    &mut out,
                    &mut numbers,
                    &mut next_pid,
                )?;
            }
        }
        if let Some(items) = inserts_end_block.get(&definition) {
            for &(class, schema, body) in items {
                cx.check(Kind::Work, 1)?;
                write_added_object(
                    file,
                    class,
                    schema,
                    body,
                    &mut out,
                    &mut numbers,
                    &mut next_pid,
                )?;
            }
        }
    }

    // 画像の一覧・末尾のレコードをそのまま（または置換反映して）写す
    let tail_start = if blocks == 0 {
        r.pos
    } else {
        records
            .get(at.wrapping_sub(1))
            .map_or(header_end, |record| record.span().end)
    };
    let mut end = tail_start;
    for (idx, record) in records.iter().enumerate().skip(at) {
        cx.check(Kind::Work, 1)?;
        let span = record.span();
        let start = span.start.max(end);
        out.extend_from_slice(file.bytes(end..start));
        if let Some(&raw) = raw_replacements.get(&idx) {
            out.extend_from_slice(raw);
        } else {
            out.extend_from_slice(file.bytes(start..span.end));
        }
        end = span.end;
    }
    out.extend_from_slice(file.bytes(end..file.src.len()));
    Ok(out)
}

fn block_head_end(file: &JwwFile, record: &Record) -> Option<usize> {
    match record.kind() {
        RecordKind::Null => Some(record.span().start + 2),
        RecordKind::Block => {
            let mut r = Reader::new(&file.src, record.body().start);
            let base_len = if file.version >= PEN_WIDTH_SINCE {
                15
            } else {
                13
            };
            r.skip(base_len + 12).ok()?;
            r.string().ok()?;
            Some(r.pos)
        }
        _ => None,
    }
}

fn resolve_schema(
    file: &JwwFile,
    class_name: &[u8],
    explicit: Option<u16>,
) -> Result<u16, L1EditError> {
    if let Some(schema) = explicit {
        return Ok(schema);
    }
    if let Some(found) = file
        .classes()
        .iter()
        .find(|item| file.bytes(item.name()) == class_name)
    {
        return Ok(found.schema());
    }
    if let Some(first) = file.classes().first()
        && file
            .classes()
            .iter()
            .all(|item| item.schema() == first.schema())
    {
        return Ok(first.schema());
    }
    Err(L1EditError::Invalid("missing_jww_class_schema".to_string()))
}

fn write_added_object(
    file: &JwwFile,
    class_name: &[u8],
    explicit_schema: Option<u16>,
    body: &[u8],
    out: &mut Vec<u8>,
    numbers: &mut BTreeMap<(Vec<u8>, u16), u32>,
    next_pid: &mut u32,
) -> Result<(), L1EditError> {
    let schema = resolve_schema(file, class_name, explicit_schema)?;
    write_object_tag(out, numbers, next_pid, class_name, schema);
    out.extend_from_slice(body);
    Ok(())
}

fn write_existing_object(
    file: &JwwFile,
    index: usize,
    until: usize,
    replacement_body: Option<&[u8]>,
    out: &mut Vec<u8>,
    numbers: &mut BTreeMap<(Vec<u8>, u16), u32>,
    next_pid: &mut u32,
) -> Result<(), L1EditError> {
    let Some(record) = file.records().get(index) else {
        return Err(L1EditError::MissingRecord(index));
    };
    match record.kind() {
        RecordKind::Null => out.extend([0, 0]),
        RecordKind::Entity | RecordKind::Block => {
            let Some((_, class_idx)) = record.tag() else {
                return Err(L1EditError::Invalid("missing_jww_tag".to_string()));
            };
            let Some(class) = file.classes().get(class_idx) else {
                return Err(L1EditError::Invalid("missing_jww_class".to_string()));
            };
            let name = file.bytes(class.name()).to_vec();
            write_object_tag(out, numbers, next_pid, &name, class.schema());
            if let Some(body) = replacement_body {
                out.extend_from_slice(body);
            } else {
                out.extend_from_slice(file.bytes(record.body().start..until));
            }
        }
        _ => {
            return Err(L1EditError::Invalid(
                "unexpected_jww_record_kind".to_string(),
            ));
        }
    }
    Ok(())
}

fn write_object_tag(
    out: &mut Vec<u8>,
    numbers: &mut BTreeMap<(Vec<u8>, u16), u32>,
    next: &mut u32,
    name: &[u8],
    schema: u16,
) {
    let key = (name.to_vec(), schema);
    match numbers.get(&key) {
        Some(&number) if number < 0x7FFF => {
            out.extend((0x8000 | number as u16).to_le_bytes());
        }
        Some(&number) => {
            out.extend([0xFF, 0x7F]);
            out.extend((0x8000_0000 | number).to_le_bytes());
        }
        None => {
            out.extend([0xFF, 0xFF]);
            out.extend(schema.to_le_bytes());
            out.extend((name.len() as u16).to_le_bytes());
            out.extend_from_slice(name);
            numbers.insert(key, *next);
            *next += 1;
        }
    }
    *next += 1;
}

fn read_count(r: &mut Reader<'_>) -> Option<u32> {
    match r.u16().ok()? {
        0xFFFF => r.u32().ok(),
        n => Some(u32::from(n)),
    }
}

fn write_count(out: &mut Vec<u8>, n: usize) {
    match u16::try_from(n) {
        Ok(n) if n < 0xFFFF => out.extend(n.to_le_bytes()),
        _ => {
            out.extend([0xFF, 0xFF]);
            out.extend(u32::try_from(n).unwrap_or(u32::MAX).to_le_bytes());
        }
    }
}
