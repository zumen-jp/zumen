//! Apache Arrow IPC ストリーム形式（MetadataVersion V5、リトルエンディアン、非圧縮）の純 Rust 実装。
//!
//! - 仕様: Apache Arrow Columnar Format（Schema.fbs / Message.fbs / Streaming Format）
//! - 書き手（[`encode`]）は [`Table`] から Schema メッセージ・RecordBatch メッセージ（行数が 0 なら省略）・
//!   EOS マーカー（`0xFFFFFFFF 0x00000000`）を決定的なバイト列として出力する。
//! - 読み手（[`decode`]）は自形式のストリームを [`Table`] へ復元する（`engine = "process"` の
//!   `zm_take_arrow` と単体テストで使う）。

use zumen_base::{Cx, Exceeded, Kind, Stop};

#[cfg(any(not(target_family = "wasm"), test))]
use super::Column;
use super::{ColumnData, DataType, Table};

/// Arrow IPC 継続マーカー（0xFFFFFFFF）
const CONTINUATION: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];
/// Arrow IPC ストリーム終端（継続マーカー + 長さ 0）
const EOS: [u8; 8] = [0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00];

/// `org.apache.arrow.flatbuf.MetadataVersion::V5`
const METADATA_VERSION_V5: i16 = 4;
/// `org.apache.arrow.flatbuf.Endianness::Little`
const ENDIANNESS_LITTLE: i16 = 0;
/// `org.apache.arrow.flatbuf.Precision::DOUBLE`
const PRECISION_DOUBLE: i16 = 2;

/// `org.apache.arrow.flatbuf.MessageHeader`
const HEADER_SCHEMA: u8 = 1;
const HEADER_RECORD_BATCH: u8 = 3;

/// `org.apache.arrow.flatbuf.Type`
const TYPE_INT: u8 = 2;
const TYPE_FLOATING_POINT: u8 = 3;
const TYPE_UTF8: u8 = 5;
const TYPE_BOOL: u8 = 6;

/// メッセージ本文のバッファー境界（Arrow 推奨の 64 バイト整列）
const BODY_ALIGN: usize = 64;

/// 末尾から先頭へ詰める最小の FlatBuffers 組み立て器（リトルエンディアン）。
///
/// 内部配列 `rev` は最終バイト列の逆順を保持する。位置 `pos` は末尾からの距離であり、
/// 最終長 `N` を `max_align`（8 以上）の倍数にそろえて反転すると、すべての項目が要求された整列を満たす。
struct FbBuilder {
    rev: Vec<u8>,
    max_align: usize,
}

impl FbBuilder {
    fn new() -> Self {
        Self {
            rev: Vec::new(),
            max_align: 8,
        }
    }

    /// 項目 `size` バイトを配置した直後の `rev.len()` が `align` の倍数になるよう 0 で埋める
    fn prep(&mut self, size: usize, align: usize) {
        if align > self.max_align {
            self.max_align = align;
        }
        let rem = (self.rev.len().wrapping_add(size)) % align;
        if rem != 0 {
            self.rev.resize(self.rev.len() + (align - rem), 0);
        }
    }

    fn push_raw_rev(&mut self, bytes: &[u8]) {
        self.rev.extend(bytes.iter().rev().copied());
    }

    fn push_u8(&mut self, value: u8) -> u32 {
        self.prep(1, 1);
        self.rev.push(value);
        self.rev.len() as u32
    }

    fn push_i16(&mut self, value: i16) -> u32 {
        self.prep(2, 2);
        self.push_raw_rev(&value.to_le_bytes());
        self.rev.len() as u32
    }

    fn push_i32(&mut self, value: i32) -> u32 {
        self.prep(4, 4);
        self.push_raw_rev(&value.to_le_bytes());
        self.rev.len() as u32
    }

    fn push_i64(&mut self, value: i64) -> u32 {
        self.prep(8, 8);
        self.push_raw_rev(&value.to_le_bytes());
        self.rev.len() as u32
    }

    fn push_uoffset(&mut self, target: u32) -> u32 {
        self.prep(4, 4);
        let here = (self.rev.len() + 4) as u32;
        let rel = here.wrapping_sub(target);
        self.push_raw_rev(&rel.to_le_bytes());
        self.rev.len() as u32
    }

    /// UTF-8 文字列（長さ u32 + 本体 + NUL 終端）を書く
    fn create_string(&mut self, text: &str) -> u32 {
        let bytes = text.as_bytes();
        // 先頭の長さ u32 が 4 バイト整列になるよう、末尾パディングを先に置く
        self.prep(4 + bytes.len() + 1, 4);
        self.rev.push(0); // NUL 終端
        self.push_raw_rev(bytes);
        self.push_raw_rev(&(bytes.len() as u32).to_le_bytes());
        self.rev.len() as u32
    }

    /// `uoffset_t` のベクターを書く
    fn create_offset_vector(&mut self, targets: &[u32]) -> u32 {
        self.prep(4 + targets.len() * 4, 4);
        for &target in targets.iter().rev() {
            let _ = self.push_uoffset(target);
        }
        self.push_raw_rev(&(targets.len() as u32).to_le_bytes());
        self.rev.len() as u32
    }

    /// `(i64, i64)` のインライン構造体（`FieldNode`・`Buffer`）のベクターを書く
    fn create_pair_i64_vector(&mut self, items: &[(i64, i64)]) -> u32 {
        // 構造体の先頭（要素 0）が 8 バイト整列になるよう調整する
        self.prep(items.len() * 16, 8);
        for &(a, b) in items.iter().rev() {
            self.push_raw_rev(&b.to_le_bytes());
            self.push_raw_rev(&a.to_le_bytes());
        }
        self.push_raw_rev(&(items.len() as u32).to_le_bytes());
        self.rev.len() as u32
    }

    /// テーブルと vtable を書く。`slots` はスロット番号ごとの、すでに書いたフィールドの位置（末尾からの距離）
    fn finish_table(&mut self, table_end: u32, slots: &[Option<u32>]) -> u32 {
        // 先頭の soffset_t（4 バイト）を 4 バイト整列にそろえる
        self.prep(4, 4);
        let table_start = (self.rev.len() + 4) as u32;
        let table_size = table_start.wrapping_sub(table_end) as u16;
        let vtable_len = (4 + 2 * slots.len()) as u16;
        // vtable をテーブル直前に置くので soffset = +vtable_len
        self.push_raw_rev(&i32::from(vtable_len).to_le_bytes());
        // vtable を逆順に積む（末尾スロットから先頭へ、最後に table_size と vtable_len）
        for &slot in slots.iter().rev() {
            let offset = slot.map_or(0_u16, |pos| table_start.wrapping_sub(pos) as u16);
            self.push_raw_rev(&offset.to_le_bytes());
        }
        self.push_raw_rev(&table_size.to_le_bytes());
        self.push_raw_rev(&vtable_len.to_le_bytes());
        table_start
    }

    /// ルートの `uoffset_t` を先頭に置き、8 バイトの倍数の正順バイト列を返す
    fn finish(mut self, root: u32) -> Vec<u8> {
        let align = self.max_align.max(8);
        self.prep(4, align);
        let _ = self.push_uoffset(root);
        self.rev.reverse();
        self.rev
    }
}

fn align_up(value: usize, align: usize) -> Option<usize> {
    let rem = value % align;
    if rem == 0 {
        Some(value)
    } else {
        value.checked_add(align - rem)
    }
}

fn decoded_exceeded(requested: u64) -> Stop {
    Stop::Exceeded(Exceeded {
        kind: Kind::DecodedBytes,
        limit: i32::MAX as u64,
        requested,
    })
}

/// `Schema` メッセージの FlatBuffer を組み立てる
fn build_schema_message(table: &Table) -> Vec<u8> {
    let mut fb = FbBuilder::new();
    let empty_children = fb.create_offset_vector(&[]);
    let mut field_offsets = Vec::with_capacity(table.columns.len());
    for column in &table.columns {
        let name = fb.create_string(&column.name);
        let (type_tag, type_table) = match column.data.data_type() {
            DataType::Utf8 => {
                let end = fb.rev.len() as u32;
                (TYPE_UTF8, fb.finish_table(end, &[]))
            }
            DataType::Bool => {
                let end = fb.rev.len() as u32;
                (TYPE_BOOL, fb.finish_table(end, &[]))
            }
            DataType::Float64 => {
                let end = fb.rev.len() as u32;
                let precision = fb.push_i16(PRECISION_DOUBLE);
                (
                    TYPE_FLOATING_POINT,
                    fb.finish_table(end, &[Some(precision)]),
                )
            }
            DataType::UInt64 | DataType::UInt16 | DataType::UInt8 => {
                let width = match column.data.data_type() {
                    DataType::UInt64 => 64_i32,
                    DataType::UInt16 => 16_i32,
                    _ => 8_i32,
                };
                let end = fb.rev.len() as u32;
                let signed_pos = fb.push_u8(0);
                let width_pos = fb.push_i32(width);
                (
                    TYPE_INT,
                    fb.finish_table(end, &[Some(width_pos), Some(signed_pos)]),
                )
            }
        };
        // Field: 0:name, 1:nullable, 2:type_type, 3:type, 4:dictionary(None), 5:children
        let end = fb.rev.len() as u32;
        let children_pos = fb.push_uoffset(empty_children);
        let type_pos = fb.push_uoffset(type_table);
        let name_pos = fb.push_uoffset(name);
        let type_tag_pos = fb.push_u8(type_tag);
        let nullable_pos = fb.push_u8(u8::from(column.nullable));
        let field = fb.finish_table(
            end,
            &[
                Some(name_pos),
                Some(nullable_pos),
                Some(type_tag_pos),
                Some(type_pos),
                None,
                Some(children_pos),
            ],
        );
        field_offsets.push(field);
    }
    let fields_vec = fb.create_offset_vector(&field_offsets);
    // Schema: 0:endianness, 1:fields
    let schema_end = fb.rev.len() as u32;
    let fields_pos = fb.push_uoffset(fields_vec);
    let endian_pos = fb.push_i16(ENDIANNESS_LITTLE);
    let schema = fb.finish_table(schema_end, &[Some(endian_pos), Some(fields_pos)]);

    // Message: 0:version, 1:header_type, 2:header, 3:bodyLength
    let msg_end = fb.rev.len() as u32;
    let body_len_pos = fb.push_i64(0);
    let header_pos = fb.push_uoffset(schema);
    let version_pos = fb.push_i16(METADATA_VERSION_V5);
    let header_type_pos = fb.push_u8(HEADER_SCHEMA);
    let msg = fb.finish_table(
        msg_end,
        &[
            Some(version_pos),
            Some(header_type_pos),
            Some(header_pos),
            Some(body_len_pos),
        ],
    );
    fb.finish(msg)
}

/// `RecordBatch` メッセージの FlatBuffer を組み立てる
fn build_batch_message(
    rows: i64,
    nodes: &[(i64, i64)],
    buffers: &[(i64, i64)],
    body_len: i64,
) -> Vec<u8> {
    let mut fb = FbBuilder::new();
    let buffers_vec = fb.create_pair_i64_vector(buffers);
    let nodes_vec = fb.create_pair_i64_vector(nodes);
    // RecordBatch: 0:length, 1:nodes, 2:buffers
    let batch_end = fb.rev.len() as u32;
    let length_pos = fb.push_i64(rows);
    let buffers_pos = fb.push_uoffset(buffers_vec);
    let nodes_pos = fb.push_uoffset(nodes_vec);
    let batch = fb.finish_table(
        batch_end,
        &[Some(length_pos), Some(nodes_pos), Some(buffers_pos)],
    );

    // Message: 0:version, 1:header_type, 2:header, 3:bodyLength
    let msg_end = fb.rev.len() as u32;
    let body_len_pos = fb.push_i64(body_len);
    let header_pos = fb.push_uoffset(batch);
    let version_pos = fb.push_i16(METADATA_VERSION_V5);
    let header_type_pos = fb.push_u8(HEADER_RECORD_BATCH);
    let msg = fb.finish_table(
        msg_end,
        &[
            Some(version_pos),
            Some(header_type_pos),
            Some(header_pos),
            Some(body_len_pos),
        ],
    );
    fb.finish(msg)
}

fn push_encapsulated(out: &mut Vec<u8>, metadata: &[u8]) -> Result<(), Stop> {
    let len = i32::try_from(metadata.len()).map_err(|_| decoded_exceeded(metadata.len() as u64))?;
    out.extend_from_slice(&CONTINUATION);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(metadata);
    Ok(())
}

/// [`Table`] を Arrow IPC ストリームへ符号化する
pub(crate) fn encode(table: &Table, cx: &mut Cx<'_>) -> Result<Vec<u8>, Stop> {
    cx.check(Kind::Work, (table.columns.len() as u64).saturating_add(1))?;
    let schema_meta = build_schema_message(table);
    let mut total_bytes = 8_usize
        .saturating_add(schema_meta.len())
        .saturating_add(EOS.len());

    if table.rows == 0 {
        cx.check(Kind::DecodedBytes, total_bytes as u64)?;
        let mut out = Vec::with_capacity(total_bytes);
        push_encapsulated(&mut out, &schema_meta)?;
        out.extend_from_slice(&EOS);
        return Ok(out);
    }

    let rows_i64 = i64::try_from(table.rows).map_err(|_| decoded_exceeded(table.rows as u64))?;
    let mut nodes: Vec<(i64, i64)> = Vec::with_capacity(table.columns.len());
    let mut buffers: Vec<(i64, i64)> = Vec::with_capacity(table.columns.len() * 3);
    let mut body_offset: usize = 0;

    let mut plan_buf = |len: usize| -> Result<(), Stop> {
        let off_i64 =
            i64::try_from(body_offset).map_err(|_| decoded_exceeded(body_offset as u64))?;
        let len_i64 = i64::try_from(len).map_err(|_| decoded_exceeded(len as u64))?;
        buffers.push((off_i64, len_i64));
        if len > 0 {
            let padded = align_up(len, BODY_ALIGN).ok_or_else(|| decoded_exceeded(len as u64))?;
            body_offset = body_offset
                .checked_add(padded)
                .ok_or_else(|| decoded_exceeded(u64::MAX))?;
        }
        Ok(())
    };

    for column in &table.columns {
        cx.check(Kind::Work, 1)?;
        let null_i64 = i64::try_from(column.data.null_count())
            .map_err(|_| decoded_exceeded(column.data.null_count() as u64))?;
        nodes.push((rows_i64, null_i64));
        let validity_len = column.data.validity().map_or(0, <[u8]>::len);
        plan_buf(validity_len)?;
        match &column.data {
            ColumnData::Utf8 { offsets, data, .. } => {
                plan_buf(offsets.len().saturating_mul(4))?;
                plan_buf(data.len())?;
            }
            ColumnData::Bool { values, .. } | ColumnData::UInt8 { values, .. } => {
                plan_buf(values.len())?;
            }
            ColumnData::UInt16 { values, .. } => {
                plan_buf(values.len().saturating_mul(2))?;
            }
            ColumnData::UInt64 { values, .. } => {
                plan_buf(values.len().saturating_mul(8))?;
            }
            ColumnData::Float64 { values, .. } => {
                plan_buf(values.len().saturating_mul(8))?;
            }
        }
    }

    let body_len_i64 =
        i64::try_from(body_offset).map_err(|_| decoded_exceeded(body_offset as u64))?;
    let batch_meta = build_batch_message(rows_i64, &nodes, &buffers, body_len_i64);
    total_bytes = total_bytes
        .saturating_add(8)
        .saturating_add(batch_meta.len())
        .saturating_add(body_offset);
    cx.check(Kind::DecodedBytes, total_bytes as u64)?;

    let mut out = Vec::with_capacity(total_bytes);
    push_encapsulated(&mut out, &schema_meta)?;
    push_encapsulated(&mut out, &batch_meta)?;

    let write_padded = |out: &mut Vec<u8>, len: usize| {
        if len > 0 {
            let rem = len % BODY_ALIGN;
            if rem != 0 {
                out.resize(out.len() + (BODY_ALIGN - rem), 0);
            }
        }
    };

    for column in &table.columns {
        cx.check(Kind::Work, 1)?;
        if let Some(validity) = column.data.validity() {
            out.extend_from_slice(validity);
            write_padded(&mut out, validity.len());
        }
        match &column.data {
            ColumnData::Utf8 { offsets, data, .. } => {
                for &offset in offsets {
                    out.extend_from_slice(&offset.to_le_bytes());
                }
                write_padded(&mut out, offsets.len().saturating_mul(4));
                out.extend_from_slice(data);
                write_padded(&mut out, data.len());
            }
            ColumnData::Bool { values, .. } | ColumnData::UInt8 { values, .. } => {
                out.extend_from_slice(values);
                write_padded(&mut out, values.len());
            }
            ColumnData::UInt16 { values, .. } => {
                for &v in values {
                    out.extend_from_slice(&v.to_le_bytes());
                }
                write_padded(&mut out, values.len().saturating_mul(2));
            }
            ColumnData::UInt64 { values, .. } => {
                for &v in values {
                    out.extend_from_slice(&v.to_le_bytes());
                }
                write_padded(&mut out, values.len().saturating_mul(8));
            }
            ColumnData::Float64 { values, .. } => {
                for &v in values {
                    out.extend_from_slice(&v.to_bits().to_le_bytes());
                }
                write_padded(&mut out, values.len().saturating_mul(8));
            }
        }
    }

    out.extend_from_slice(&EOS);
    Ok(out)
}

// ---------------------------------------------------------------------------
// 最小の Arrow IPC ストリーム読み手（process 形態の zm_take_arrow と検証用）
// ---------------------------------------------------------------------------

#[cfg(any(not(target_family = "wasm"), test))]
struct FbReader<'a> {
    buf: &'a [u8],
}

#[cfg(any(not(target_family = "wasm"), test))]
impl<'a> FbReader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf }
    }

    fn u8_at(&self, pos: usize) -> Option<u8> {
        self.buf.get(pos).copied()
    }

    fn u16_at(&self, pos: usize) -> Option<u16> {
        let bytes: [u8; 2] = self.buf.get(pos..pos.checked_add(2)?)?.try_into().ok()?;
        Some(u16::from_le_bytes(bytes))
    }

    fn i16_at(&self, pos: usize) -> Option<i16> {
        let bytes: [u8; 2] = self.buf.get(pos..pos.checked_add(2)?)?.try_into().ok()?;
        Some(i16::from_le_bytes(bytes))
    }

    fn u32_at(&self, pos: usize) -> Option<u32> {
        let bytes: [u8; 4] = self.buf.get(pos..pos.checked_add(4)?)?.try_into().ok()?;
        Some(u32::from_le_bytes(bytes))
    }

    fn i32_at(&self, pos: usize) -> Option<i32> {
        let bytes: [u8; 4] = self.buf.get(pos..pos.checked_add(4)?)?.try_into().ok()?;
        Some(i32::from_le_bytes(bytes))
    }

    fn i64_at(&self, pos: usize) -> Option<i64> {
        let bytes: [u8; 8] = self.buf.get(pos..pos.checked_add(8)?)?.try_into().ok()?;
        Some(i64::from_le_bytes(bytes))
    }

    fn root(&self) -> Option<usize> {
        usize::try_from(self.u32_at(0)?).ok()
    }

    /// テーブルの指定スロットの絶対位置を返す。未設定なら `None`
    fn field_pos(&self, table: usize, slot: usize) -> Option<usize> {
        let soff = self.i32_at(table)?;
        let vtable =
            usize::try_from(i64::try_from(table).ok()?.checked_sub(i64::from(soff))?).ok()?;
        let vtable_len = usize::from(self.u16_at(vtable)?);
        let entry = 4_usize.checked_add(slot.checked_mul(2)?)?;
        if entry.checked_add(2)? > vtable_len {
            return None;
        }
        let field_off = usize::from(self.u16_at(vtable.checked_add(entry)?)?);
        if field_off == 0 {
            return None;
        }
        table.checked_add(field_off)
    }

    fn follow(&self, pos: usize) -> Option<usize> {
        pos.checked_add(usize::try_from(self.u32_at(pos)?).ok()?)
    }

    fn string_at(&self, table: usize, slot: usize) -> Option<&'a str> {
        let pos = self.follow(self.field_pos(table, slot)?)?;
        let len = usize::try_from(self.u32_at(pos)?).ok()?;
        let start = pos.checked_add(4)?;
        let end = start.checked_add(len)?;
        core::str::from_utf8(self.buf.get(start..end)?).ok()
    }

    fn vector_at(&self, table: usize, slot: usize) -> Option<(usize, usize)> {
        let pos = self.follow(self.field_pos(table, slot)?)?;
        let len = usize::try_from(self.u32_at(pos)?).ok()?;
        Some((pos.checked_add(4)?, len))
    }
}

#[cfg(any(not(target_family = "wasm"), test))]
struct DecodedField {
    name: String,
    nullable: bool,
    ty: DataType,
}

#[cfg(any(not(target_family = "wasm"), test))]
fn read_message<'a>(bytes: &'a [u8], cursor: &mut usize) -> Option<Option<(&'a [u8], &'a [u8])>> {
    let header = bytes.get(*cursor..cursor.checked_add(4)?)?;
    if header != CONTINUATION {
        return None;
    }
    *cursor += 4;
    let meta_len_bytes: [u8; 4] = bytes
        .get(*cursor..cursor.checked_add(4)?)?
        .try_into()
        .ok()?;
    let meta_len = i32::from_le_bytes(meta_len_bytes);
    *cursor += 4;
    if meta_len == 0 {
        return Some(None);
    }
    let meta_len = usize::try_from(meta_len).ok()?;
    let meta = bytes.get(*cursor..cursor.checked_add(meta_len)?)?;
    *cursor += meta_len;
    let reader = FbReader::new(meta);
    let root = reader.root()?;
    let body_len = reader
        .field_pos(root, 3)
        .and_then(|pos| reader.i64_at(pos))
        .unwrap_or(0);
    let body_len = usize::try_from(body_len).ok()?;
    let body = bytes.get(*cursor..cursor.checked_add(body_len)?)?;
    *cursor += body_len;
    Some(Some((meta, body)))
}

#[cfg(any(not(target_family = "wasm"), test))]
fn decode_schema(meta: &[u8]) -> Option<Vec<DecodedField>> {
    let fb = FbReader::new(meta);
    let root = fb.root()?;
    if fb.u8_at(fb.field_pos(root, 1)?)? != HEADER_SCHEMA {
        return None;
    }
    let schema = fb.follow(fb.field_pos(root, 2)?)?;
    if let Some(pos) = fb.field_pos(schema, 0)
        && fb.i16_at(pos)? != ENDIANNESS_LITTLE
    {
        return None;
    }
    let (vec_start, count) = fb.vector_at(schema, 1)?;
    let mut fields = Vec::with_capacity(count);
    for i in 0..count {
        let elem = vec_start.checked_add(i.checked_mul(4)?)?;
        let field = fb.follow(elem)?;
        let name = fb.string_at(field, 0)?.to_string();
        let nullable = fb
            .field_pos(field, 1)
            .and_then(|pos| fb.u8_at(pos))
            .is_some_and(|v| v != 0);
        let type_tag = fb.u8_at(fb.field_pos(field, 2)?)?;
        let type_table = fb.follow(fb.field_pos(field, 3)?)?;
        let ty = match type_tag {
            TYPE_UTF8 => DataType::Utf8,
            TYPE_BOOL => DataType::Bool,
            TYPE_FLOATING_POINT => {
                let precision = fb
                    .field_pos(type_table, 0)
                    .and_then(|pos| fb.i16_at(pos))
                    .unwrap_or(0);
                if precision != PRECISION_DOUBLE {
                    return None;
                }
                DataType::Float64
            }
            TYPE_INT => {
                let width = fb.i32_at(fb.field_pos(type_table, 0)?)?;
                let signed = fb
                    .field_pos(type_table, 1)
                    .and_then(|pos| fb.u8_at(pos))
                    .is_some_and(|v| v != 0);
                match (width, signed) {
                    (64, false) => DataType::UInt64,
                    (16, false) => DataType::UInt16,
                    (8, false) => DataType::UInt8,
                    _ => return None,
                }
            }
            _ => return None,
        };
        fields.push(DecodedField { name, nullable, ty });
    }
    Some(fields)
}

#[cfg(any(not(target_family = "wasm"), test))]
fn empty_column(field: DecodedField) -> Column {
    let data = match field.ty {
        DataType::Utf8 => ColumnData::Utf8 {
            validity: None,
            offsets: vec![0],
            data: Vec::new(),
            null_count: 0,
        },
        DataType::Bool => ColumnData::Bool {
            validity: None,
            values: Vec::new(),
            null_count: 0,
        },
        DataType::UInt64 => ColumnData::UInt64 {
            validity: None,
            values: Vec::new(),
            null_count: 0,
        },
        DataType::UInt16 => ColumnData::UInt16 {
            validity: None,
            values: Vec::new(),
            null_count: 0,
        },
        DataType::UInt8 => ColumnData::UInt8 {
            validity: None,
            values: Vec::new(),
            null_count: 0,
        },
        DataType::Float64 => ColumnData::Float64 {
            validity: None,
            values: Vec::new(),
            null_count: 0,
        },
    };
    Column {
        name: field.name,
        nullable: field.nullable,
        data,
    }
}

/// [`encode`] が書いた Arrow IPC ストリームから [`Table`] を復元する
#[cfg(any(not(target_family = "wasm"), test))]
pub(crate) fn decode(bytes: &[u8]) -> Option<Table> {
    let mut cursor = 0;
    let (schema_meta, _) = read_message(bytes, &mut cursor)??;
    let fields = decode_schema(schema_meta)?;
    let next = read_message(bytes, &mut cursor)?;
    let Some((batch_meta, body)) = next else {
        if cursor != bytes.len() {
            return None;
        }
        return Some(Table {
            rows: 0,
            columns: fields.into_iter().map(empty_column).collect(),
        });
    };
    let fb = FbReader::new(batch_meta);
    let root = fb.root()?;
    if fb.u8_at(fb.field_pos(root, 1)?)? != HEADER_RECORD_BATCH {
        return None;
    }
    let batch = fb.follow(fb.field_pos(root, 2)?)?;
    let rows = usize::try_from(fb.i64_at(fb.field_pos(batch, 0)?)?).ok()?;
    let (nodes_start, node_count) = fb.vector_at(batch, 1)?;
    if node_count != fields.len() {
        return None;
    }
    let (bufs_start, buf_count) = fb.vector_at(batch, 2)?;
    let mut buf_index = 0_usize;
    let mut next_buf = || -> Option<&[u8]> {
        if buf_index >= buf_count {
            return None;
        }
        let at = bufs_start.checked_add(buf_index.checked_mul(16)?)?;
        buf_index += 1;
        let offset = usize::try_from(fb.i64_at(at)?).ok()?;
        let length = usize::try_from(fb.i64_at(at.checked_add(8)?)?).ok()?;
        body.get(offset..offset.checked_add(length)?)
    };

    let mut columns = Vec::with_capacity(fields.len());
    for (i, field) in fields.into_iter().enumerate() {
        let node_at = nodes_start.checked_add(i.checked_mul(16)?)?;
        let length = usize::try_from(fb.i64_at(node_at)?).ok()?;
        let null_count = usize::try_from(fb.i64_at(node_at.checked_add(8)?)?).ok()?;
        if length != rows || null_count > rows {
            return None;
        }
        let validity_slice = next_buf()?;
        let validity = if null_count == 0 {
            None
        } else {
            if validity_slice.len() < rows.div_ceil(8) {
                return None;
            }
            Some(validity_slice.to_vec())
        };
        let data = match field.ty {
            DataType::Utf8 => {
                let offsets_raw = next_buf()?;
                let data_raw = next_buf()?;
                if offsets_raw.len() != rows.checked_add(1)?.checked_mul(4)? {
                    return None;
                }
                let mut offsets = Vec::with_capacity(rows + 1);
                for &arr in offsets_raw.as_chunks::<4>().0 {
                    offsets.push(i32::from_le_bytes(arr));
                }
                let last = usize::try_from(*offsets.last()?).ok()?;
                if last > data_raw.len() {
                    return None;
                }
                core::str::from_utf8(data_raw.get(..last)?).ok()?;
                ColumnData::Utf8 {
                    validity,
                    offsets,
                    data: data_raw.to_vec(),
                    null_count,
                }
            }
            DataType::Bool => {
                let values = next_buf()?;
                if values.len() < rows.div_ceil(8) {
                    return None;
                }
                ColumnData::Bool {
                    validity,
                    values: values.to_vec(),
                    null_count,
                }
            }
            DataType::UInt8 => {
                let values = next_buf()?;
                if values.len() != rows {
                    return None;
                }
                ColumnData::UInt8 {
                    validity,
                    values: values.to_vec(),
                    null_count,
                }
            }
            DataType::UInt16 => {
                let raw = next_buf()?;
                if raw.len() != rows.checked_mul(2)? {
                    return None;
                }
                let mut values = Vec::with_capacity(rows);
                for &arr in raw.as_chunks::<2>().0 {
                    values.push(u16::from_le_bytes(arr));
                }
                ColumnData::UInt16 {
                    validity,
                    values,
                    null_count,
                }
            }
            DataType::UInt64 => {
                let raw = next_buf()?;
                if raw.len() != rows.checked_mul(8)? {
                    return None;
                }
                let mut values = Vec::with_capacity(rows);
                for &arr in raw.as_chunks::<8>().0 {
                    values.push(u64::from_le_bytes(arr));
                }
                ColumnData::UInt64 {
                    validity,
                    values,
                    null_count,
                }
            }
            DataType::Float64 => {
                let raw = next_buf()?;
                if raw.len() != rows.checked_mul(8)? {
                    return None;
                }
                let mut values = Vec::with_capacity(rows);
                for &arr in raw.as_chunks::<8>().0 {
                    values.push(f64::from_bits(u64::from_le_bytes(arr)));
                }
                ColumnData::Float64 {
                    validity,
                    values,
                    null_count,
                }
            }
        };
        columns.push(Column {
            name: field.name,
            nullable: field.nullable,
            data,
        });
    }
    // 終端マーカーと余りバイトがないことを確かめる
    if buf_index != buf_count
        || read_message(bytes, &mut cursor)?.is_some()
        || cursor != bytes.len()
    {
        return None;
    }
    Some(Table { rows, columns })
}
