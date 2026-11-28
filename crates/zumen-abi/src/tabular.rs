//! 表形式の結果（Arrow の C Stream Interface・IPC ストリームと TSV、決定 0012・#938）。
//!
//! 依存を足さずに、列指向の [`Table`] から次を決定的に組み立てる。
//! - Arrow IPC ストリーム（`ipc`）: ネイティブと wasm の `zm_take` で同じバイト列を返す
//! - Arrow C Data Interface / C Stream Interface（`c_stream`）: ネイティブの `zm_take_arrow` で返す
//! - UTF-8 の TSV（`tsv`）: 1 行目を列のキーにし、タブ・改行・バックスラッシュをエスケープする

#[cfg(not(target_family = "wasm"))]
pub(crate) mod c_stream;
pub(crate) mod ipc;
pub(crate) mod ops;
#[cfg(test)]
mod tests;
pub(crate) mod tsv;

use zumen_base::{Cx, Exceeded, Kind, Stop};

/// 列の型。Arrow IPC と C Data Interface の両方で同じ型に写す
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DataType {
    Utf8,
    Bool,
    UInt64,
    UInt16,
    UInt8,
    Float64,
}

/// 1 列のデータ。行数は親の [`Table::rows`] と一致する
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ColumnData {
    Utf8 {
        /// すべて有効なら `None`。欠損があれば LSB 順の有効ビット列（余りビットは 0）
        validity: Option<Vec<u8>>,
        /// 行ごとの開始バイト位置（長さ `rows + 1`、先頭は 0）
        offsets: Vec<i32>,
        /// 連結した UTF-8 バイト列
        data: Vec<u8>,
        null_count: usize,
    },
    Bool {
        validity: Option<Vec<u8>>,
        /// LSB 順の真偽ビット列（余りビットは 0）
        values: Vec<u8>,
        null_count: usize,
    },
    UInt64 {
        validity: Option<Vec<u8>>,
        values: Vec<u64>,
        null_count: usize,
    },
    UInt16 {
        validity: Option<Vec<u8>>,
        values: Vec<u16>,
        null_count: usize,
    },
    UInt8 {
        validity: Option<Vec<u8>>,
        values: Vec<u8>,
        null_count: usize,
    },
    Float64 {
        validity: Option<Vec<u8>>,
        values: Vec<f64>,
        null_count: usize,
    },
}

impl ColumnData {
    pub(crate) const fn data_type(&self) -> DataType {
        match self {
            Self::Utf8 { .. } => DataType::Utf8,
            Self::Bool { .. } => DataType::Bool,
            Self::UInt64 { .. } => DataType::UInt64,
            Self::UInt16 { .. } => DataType::UInt16,
            Self::UInt8 { .. } => DataType::UInt8,
            Self::Float64 { .. } => DataType::Float64,
        }
    }

    pub(crate) const fn null_count(&self) -> usize {
        match self {
            Self::Utf8 { null_count, .. }
            | Self::Bool { null_count, .. }
            | Self::UInt64 { null_count, .. }
            | Self::UInt16 { null_count, .. }
            | Self::UInt8 { null_count, .. }
            | Self::Float64 { null_count, .. } => *null_count,
        }
    }

    pub(crate) fn validity(&self) -> Option<&[u8]> {
        match self {
            Self::Utf8 { validity, .. }
            | Self::Bool { validity, .. }
            | Self::UInt64 { validity, .. }
            | Self::UInt16 { validity, .. }
            | Self::UInt8 { validity, .. }
            | Self::Float64 { validity, .. } => validity.as_deref(),
        }
    }

    pub(crate) fn is_valid(&self, row: usize) -> bool {
        match self.validity() {
            None => true,
            Some(bitmap) => bit_is_set(bitmap, row),
        }
    }
}

/// 名前・欠損可否・値を持つ 1 列
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Column {
    pub(crate) name: String,
    pub(crate) nullable: bool,
    pub(crate) data: ColumnData,
}

/// 決定的な列指向の表
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Table {
    pub(crate) rows: usize,
    pub(crate) columns: Vec<Column>,
}

impl Table {
    /// Arrow IPC ストリームのバイト列に符号化する
    pub(crate) fn to_arrow_ipc(&self, cx: &mut Cx<'_>) -> Result<Vec<u8>, Stop> {
        ipc::encode(self, cx)
    }

    /// UTF-8 の TSV バイト列に符号化する
    pub(crate) fn to_tsv(&self, cx: &mut Cx<'_>) -> Result<Vec<u8>, Stop> {
        tsv::encode(self, cx)
    }
}

/// ビット列（LSB 順）の `index` 番目が 1 か
pub(crate) fn bit_is_set(bitmap: &[u8], index: usize) -> bool {
    bitmap
        .get(index / 8)
        .is_some_and(|&byte| (byte & (1_u8 << (index % 8))) != 0)
}

/// 決定的な浮動小数のビット列にそろえる（-0.0 は +0.0、NaN は正規の quiet NaN）
pub(crate) fn canonical_f64(value: f64) -> f64 {
    if value == 0.0 {
        0.0
    } else if value.is_nan() {
        f64::from_bits(0x7ff8_0000_0000_0000)
    } else {
        value
    }
}

/// 欠損が現れたときだけ有効ビット列を確保する組み立て器
#[derive(Default)]
struct ValidityBuilder {
    len: usize,
    null_count: usize,
    bitmap: Option<Vec<u8>>,
}

impl ValidityBuilder {
    fn push(&mut self, valid: bool, cx: &mut Cx<'_>) -> Result<(), Stop> {
        if valid {
            if let Some(bytes) = &mut self.bitmap {
                if self.len.is_multiple_of(8) {
                    cx.check(Kind::DecodedBytes, 1)?;
                    bytes.push(0);
                }
                if let Some(last) = bytes.last_mut() {
                    *last |= 1_u8 << (self.len % 8);
                }
            }
            self.len += 1;
            return Ok(());
        }
        match &mut self.bitmap {
            None => {
                let needed = (self.len + 1).div_ceil(8);
                cx.check(Kind::DecodedBytes, needed as u64)?;
                let mut bytes = Vec::with_capacity(needed);
                bytes.resize(self.len / 8, 0xFF);
                let rem = self.len % 8;
                if rem != 0 {
                    bytes.push((1_u8 << rem) - 1);
                } else {
                    bytes.push(0);
                }
                self.bitmap = Some(bytes);
            }
            Some(bytes) => {
                if self.len.is_multiple_of(8) {
                    cx.check(Kind::DecodedBytes, 1)?;
                    bytes.push(0);
                }
            }
        }
        self.null_count += 1;
        self.len += 1;
        Ok(())
    }

    fn finish(self) -> (Option<Vec<u8>>, usize) {
        (self.bitmap, self.null_count)
    }
}

/// `Utf8` 列の組み立て器
pub(crate) struct Utf8Builder {
    name: &'static str,
    nullable: bool,
    validity: ValidityBuilder,
    offsets: Vec<i32>,
    data: Vec<u8>,
}

impl Utf8Builder {
    pub(crate) fn new(name: &'static str, nullable: bool) -> Self {
        Self {
            name,
            nullable,
            validity: ValidityBuilder::default(),
            offsets: vec![0],
            data: Vec::new(),
        }
    }

    pub(crate) fn push(&mut self, value: &str, cx: &mut Cx<'_>) -> Result<(), Stop> {
        self.push_opt(Some(value), cx)
    }

    pub(crate) fn push_opt(&mut self, value: Option<&str>, cx: &mut Cx<'_>) -> Result<(), Stop> {
        let bytes = value.map_or(&b""[..], str::as_bytes);
        let charge = 4_u64.saturating_add(bytes.len() as u64);
        cx.check(Kind::DecodedBytes, charge)?;
        let Some(next) = self
            .data
            .len()
            .checked_add(bytes.len())
            .and_then(|n| i32::try_from(n).ok())
        else {
            return Err(Stop::Exceeded(Exceeded {
                kind: Kind::DecodedBytes,
                limit: i32::MAX as u64,
                requested: (self.data.len() as u64).saturating_add(bytes.len() as u64),
            }));
        };
        self.validity.push(value.is_some(), cx)?;
        self.data.extend_from_slice(bytes);
        self.offsets.push(next);
        Ok(())
    }

    pub(crate) fn finish(self) -> Column {
        let (validity, null_count) = self.validity.finish();
        Column {
            name: self.name.to_string(),
            nullable: self.nullable,
            data: ColumnData::Utf8 {
                validity,
                offsets: self.offsets,
                data: self.data,
                null_count,
            },
        }
    }
}

/// `Bool` 列の組み立て器
pub(crate) struct BoolBuilder {
    name: &'static str,
    nullable: bool,
    len: usize,
    validity: ValidityBuilder,
    values: Vec<u8>,
}

impl BoolBuilder {
    pub(crate) fn new(name: &'static str, nullable: bool) -> Self {
        Self {
            name,
            nullable,
            len: 0,
            validity: ValidityBuilder::default(),
            values: Vec::new(),
        }
    }

    pub(crate) fn push(&mut self, value: bool, cx: &mut Cx<'_>) -> Result<(), Stop> {
        self.push_opt(Some(value), cx)
    }

    pub(crate) fn push_opt(&mut self, value: Option<bool>, cx: &mut Cx<'_>) -> Result<(), Stop> {
        if self.len.is_multiple_of(8) {
            cx.check(Kind::DecodedBytes, 1)?;
            self.values.push(0);
        }
        self.validity.push(value.is_some(), cx)?;
        if value == Some(true)
            && let Some(last) = self.values.last_mut()
        {
            *last |= 1_u8 << (self.len % 8);
        }
        self.len += 1;
        Ok(())
    }

    pub(crate) fn finish(self) -> Column {
        let (validity, null_count) = self.validity.finish();
        Column {
            name: self.name.to_string(),
            nullable: self.nullable,
            data: ColumnData::Bool {
                validity,
                values: self.values,
                null_count,
            },
        }
    }
}

/// `UInt64` 列の組み立て器
pub(crate) struct UInt64Builder {
    name: &'static str,
    nullable: bool,
    validity: ValidityBuilder,
    values: Vec<u64>,
}

impl UInt64Builder {
    pub(crate) fn new(name: &'static str, nullable: bool) -> Self {
        Self {
            name,
            nullable,
            validity: ValidityBuilder::default(),
            values: Vec::new(),
        }
    }

    pub(crate) fn push(&mut self, value: u64, cx: &mut Cx<'_>) -> Result<(), Stop> {
        self.push_opt(Some(value), cx)
    }

    pub(crate) fn push_opt(&mut self, value: Option<u64>, cx: &mut Cx<'_>) -> Result<(), Stop> {
        cx.check(Kind::DecodedBytes, 8)?;
        self.validity.push(value.is_some(), cx)?;
        self.values.push(value.unwrap_or(0));
        Ok(())
    }

    pub(crate) fn finish(self) -> Column {
        let (validity, null_count) = self.validity.finish();
        Column {
            name: self.name.to_string(),
            nullable: self.nullable,
            data: ColumnData::UInt64 {
                validity,
                values: self.values,
                null_count,
            },
        }
    }
}

/// `UInt16` 列の組み立て器
pub(crate) struct UInt16Builder {
    name: &'static str,
    nullable: bool,
    validity: ValidityBuilder,
    values: Vec<u16>,
}

impl UInt16Builder {
    pub(crate) fn new(name: &'static str, nullable: bool) -> Self {
        Self {
            name,
            nullable,
            validity: ValidityBuilder::default(),
            values: Vec::new(),
        }
    }

    pub(crate) fn push(&mut self, value: u16, cx: &mut Cx<'_>) -> Result<(), Stop> {
        cx.check(Kind::DecodedBytes, 2)?;
        self.validity.push(true, cx)?;
        self.values.push(value);
        Ok(())
    }

    pub(crate) fn finish(self) -> Column {
        let (validity, null_count) = self.validity.finish();
        Column {
            name: self.name.to_string(),
            nullable: self.nullable,
            data: ColumnData::UInt16 {
                validity,
                values: self.values,
                null_count,
            },
        }
    }
}

/// `UInt8` 列の組み立て器
pub(crate) struct UInt8Builder {
    name: &'static str,
    nullable: bool,
    validity: ValidityBuilder,
    values: Vec<u8>,
}

impl UInt8Builder {
    pub(crate) fn new(name: &'static str, nullable: bool) -> Self {
        Self {
            name,
            nullable,
            validity: ValidityBuilder::default(),
            values: Vec::new(),
        }
    }

    pub(crate) fn push(&mut self, value: u8, cx: &mut Cx<'_>) -> Result<(), Stop> {
        cx.check(Kind::DecodedBytes, 1)?;
        self.validity.push(true, cx)?;
        self.values.push(value);
        Ok(())
    }

    pub(crate) fn finish(self) -> Column {
        let (validity, null_count) = self.validity.finish();
        Column {
            name: self.name.to_string(),
            nullable: self.nullable,
            data: ColumnData::UInt8 {
                validity,
                values: self.values,
                null_count,
            },
        }
    }
}

/// `Float64` 列の組み立て器
pub(crate) struct Float64Builder {
    name: &'static str,
    nullable: bool,
    validity: ValidityBuilder,
    values: Vec<f64>,
}

impl Float64Builder {
    pub(crate) fn new(name: &'static str, nullable: bool) -> Self {
        Self {
            name,
            nullable,
            validity: ValidityBuilder::default(),
            values: Vec::new(),
        }
    }

    pub(crate) fn push(&mut self, value: f64, cx: &mut Cx<'_>) -> Result<(), Stop> {
        self.push_opt(Some(value), cx)
    }

    pub(crate) fn push_opt(&mut self, value: Option<f64>, cx: &mut Cx<'_>) -> Result<(), Stop> {
        cx.check(Kind::DecodedBytes, 8)?;
        self.validity.push(value.is_some(), cx)?;
        self.values.push(value.map_or(0.0, canonical_f64));
        Ok(())
    }

    pub(crate) fn finish(self) -> Column {
        let (validity, null_count) = self.validity.finish();
        Column {
            name: self.name.to_string(),
            nullable: self.nullable,
            data: ColumnData::Float64 {
                validity,
                values: self.values,
                null_count,
            },
        }
    }
}
