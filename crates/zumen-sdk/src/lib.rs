//! zumen の形式を書くための部品（決定 0008・0017）。コアの形式も、外部のプラグインも、これで書く。
//!
//! - [`Codec`]・[`FileModel`] は、L1 のファイルモデルと、その符号化の 1 つ
//! - [`Transact`]・[`Transaction`] は、L1 の変更を確かめてからまとめて反映する仕組み
//! - [`Lift`] は、L1 から L2 の領域モデルを作る変換
//! - [`Lower`] は、L2 の領域モデルから新しい L1 ファイルを作る変換
//! - [`Apply`] は、L2 の変更を元の L1 へその場で書き戻す
//! - [`ranged`] は、入りきらない入力を範囲で読む仕組み（決定 0232）
//! - [`Signature`] は、形式の判定の規則。コーデックがデータとして持つ
//! - [`Registration`] は、形式を台帳と同じキーと権利でレジストリに知らせる記述（[`detect`] で判定する）
//! - [`testkit`] は、往復・決定性・レコードの範囲・予算で止まる所・書き戻し原子性・ID の契約を確かめるテストのツール
//!
//! # 安定性と互換方針
//!
//! この crate は公開安定 API の 1 つで、Rust SemVer に従い 1.x 系で後方互換を保つ。

pub mod conversion;
pub mod ranged;
mod register;
mod root;
mod schema;
pub mod testkit;
mod zip;

pub use register::{Registration, Rights, detect};
pub use zumen_base::{ByteRange, Cx, Error, Stop};

use zumen_base::Diagnostics;

/// L1 から L2 の領域モデル `M` を作る（決定 0008・0022）。形式と領域の組ごとに 1 つ。
///
/// 移せなかったもの・形を変えたものは、忠実度つきの診断として、元のレコードを指して文脈に足す。
/// 移した要素は、元のレコードを指す出所を持つ
pub trait Lift<M>: FileModel {
    /// 領域モデルを作る。予算の上限か中断の合図で止めたときと、領域モデルを作らないバージョンのとき（決定 0215）だけ失敗する
    fn lift(&self, cx: &mut Cx) -> Result<M, Error>;
}

/// 診断を混ぜずに読む・変換する。止めたときだけ、止めた理由を文脈に足す
pub fn quietly<T>(cx: &mut Cx, run: impl FnOnce(&mut Cx) -> Result<T, Error>) -> Result<T, Error> {
    let mut quiet = Diagnostics::new();
    let result = run(&mut Cx::new(cx.budget, &mut quiet, cx.cancel));
    if let Err(Error::Stopped(stop)) = &result {
        cx.report(stop.to_diagnostic());
    }
    result
}

/// L2 の領域モデルへの変更 `C` を、元の L1 にその場で書き戻す（決定 0008・0139）
pub trait Apply<C>: FileModel {
    /// 当てた結果（図面モデルでは、変更ごとの新しい ID とハッシュ）
    type Output;

    /// すべての変更を確かめてから反映する。1 つでも書き戻せなければ、何も反映せずに
    /// [`Error::Rejected`] を返す。理由は、当てられない変更ごとの診断として文脈に足す
    fn apply(&mut self, changes: &C, cx: &mut Cx) -> Result<Self::Output, Error>;
}

/// L2 の領域モデル `M` から新しいファイルを作る（決定 0008・0017）。
///
/// 出力のファイルモデル・バイト列・要素数・忠実度集計を同じ書き手で返し、見積もり（`convert_estimate`）と
/// 実変換（`convert`）の結果・バイト列・診断を一致させる。移せなかったもの・形を変えたものは、元の要素の出所を
/// 添えて [`Lowered::report`] と文脈の診断に記録する
pub trait Lower<M>: Codec {
    /// 領域モデル `model` をこの形式の新しいファイルに書く。`detail_limit` は [`Lowered::report`] に残す明細の上限で、
    /// 集計・出力バイト列・診断には影響させない。予算の上限か中断の合図で止めたときは [`Error::Stopped`] を返し、
    /// 部分出力を返さない
    fn lower(model: &M, detail_limit: u64, cx: &mut Cx) -> Result<Lowered<Self::File>, Error>;
}

/// L2 の領域モデルから書き出した結果（[`Lower::lower`]）
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lowered<F> {
    /// 書いたファイルモデル（L1）
    pub file: F,
    /// 書いたバイト列
    pub bytes: Vec<u8>,
    /// 書いた要素の数
    pub elements: u64,
    /// 採用・変更・棄却した項目の忠実度集計と、上限までの明細
    pub report: conversion::ConversionReport,
}

impl<F> Lowered<F> {
    /// 書き出した結果を作る
    pub fn new(
        file: F,
        bytes: Vec<u8>,
        elements: u64,
        report: conversion::ConversionReport,
    ) -> Self {
        Self {
            file,
            bytes,
            elements,
            report,
        }
    }
}

/// L1: 形式の系統のモデルと、その符号化の 1 つ（決定 0008）
pub trait Codec {
    /// このコーデックが読み書きするファイルモデル
    type File: FileModel;

    /// 形式の台帳（`formats/ledger.toml`）のキー
    const FORMAT: &'static str;

    /// 形式の判定の規則。どれか 1 つに合えば、この形式とみなす
    const SIGNATURES: &'static [Signature];

    /// バイト列を読む
    fn read(src: &[u8], cx: &mut Cx) -> Result<Self::File, Error>;

    /// ファイルモデルを書く。変えていないレコードは、元のバイトのまま書く
    fn write(file: &Self::File, out: &mut Vec<u8>, cx: &mut Cx) -> Result<(), Error>;
}

/// L1 のファイルモデル。未知のものも含めて、全レコードを元のバイト範囲とともに辿れる
pub trait FileModel {
    /// レコードの数
    fn record_count(&self) -> usize;

    /// `index` 番目のレコード
    fn record(&self, index: usize) -> Option<RecordInfo<'_>>;
}

/// トランザクションで変更できる L1 のファイルモデル（決定 0008）
pub trait Transact: FileModel {
    /// 変更をためるトランザクション。変更の操作は、形式ごとに持つ
    type Txn<'a>: Transaction
    where
        Self: 'a;

    /// トランザクションを始める。確定せずに捨てると、何も反映しない
    fn transaction(&mut self) -> Self::Txn<'_>;
}

/// ためた変更を、まとめて確かめてから反映する
pub trait Transaction {
    /// すべての変更を確かめてから反映する。失敗したら、何も反映しない。
    /// 反映したレコードは、元のバイト範囲を持たなくなり、書くときに書き直す
    fn commit(self, cx: &mut Cx) -> Result<(), Error>;
}

/// 形式に依存しない、レコードのヘッダー
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RecordInfo<'a> {
    /// 形式が決めるレコードの種類（DXF なら `LINE` など）。生のバイト列
    pub kind: &'a [u8],
    /// 元のバイト範囲。読んだ後に作ったレコードと、変更したレコードにはない
    pub bytes: Option<ByteRange>,
}

impl<'a> RecordInfo<'a> {
    /// レコードのヘッダーを作る
    pub const fn new(kind: &'a [u8], bytes: Option<ByteRange>) -> Self {
        Self { kind, bytes }
    }
}

/// 形式の判定の規則（決定 0007 の形式の判定）。TypeScript の判定も、このデータから作る
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signature {
    /// `offset` から `bytes` が続く
    Bytes {
        /// 先頭からの位置
        offset: usize,
        /// 続くバイト列
        bytes: &'static [u8],
    },
    /// 先頭の行が、前後の ASCII の空白を除いて `lines` と一致する。空の行は飛ばさない
    Lines {
        /// 先頭から順の行
        lines: &'static [&'static [u8]],
    },
    /// XML の文書で、最初の要素の接頭辞を除いた名前が `name` で、その名前空間の名前が `namespace`。`namespace` が
    /// `None` なら、名前空間を問わない。XML 宣言・注記・処理命令・文書型宣言は飛ばす（決定 0209）
    XmlRoot {
        /// 接頭辞を除いた名前。入力の文字コードによらず UTF-8
        name: &'static [u8],
        /// 名前空間の名前（URI）。入力の文字コードによらず UTF-8
        namespace: Option<&'static [u8]>,
    },
    /// ISO 10303-21 の交換構造で、ヘッダーの `FILE_SCHEMA` の最初のスキーマの名前が、ASCII の大文字と小文字を
    /// 区別せずに `prefix` で始まる。同じ始まりの行の SXF と IFC を分ける
    StepSchema {
        /// スキーマの名前の始まり
        prefix: &'static [u8],
    },
    /// ZIP のアーカイブで、ディレクトリでない項目の名前のどれかが、ASCII の大文字と小文字を区別せずに `suffixes` の
    /// どれかで終わる。中央ディレクトリを読むので、入力の全体を渡す。ZIP の署名が重なる ifcZIP と SFZ を分ける
    ZipEntry {
        /// 名前の終わり
        suffixes: &'static [&'static [u8]],
    },
    /// ZIP のアーカイブで、ディレクトリでない項目の、フォルダーを除いた名前のどれかが、ASCII の大文字と小文字を区別せずに
    /// `prefixes` のどれかで始まり、`suffixes` のどれかで終わる。中央ディレクトリを読むので、入力の全体を渡す。
    /// 終わりだけでは見分けられないアーカイブ（中の `.xml` の名前の規則で見分ける基盤地図情報など）に使う
    ZipName {
        /// フォルダーを除いた名前の始まり
        prefixes: &'static [&'static [u8]],
        /// 名前の終わり
        suffixes: &'static [&'static [u8]],
    },
}

impl Signature {
    /// 先頭のバイト列 `head` がこの規則に合うか
    pub fn matches(&self, head: &[u8]) -> bool {
        match *self {
            Signature::Bytes { offset, bytes } => offset
                .checked_add(bytes.len())
                .and_then(|end| head.get(offset..end))
                .is_some_and(|found| found == bytes),
            Signature::Lines { lines } => {
                let mut found = head.split(|&b| b == b'\n');
                lines.iter().all(|expected| {
                    found
                        .next()
                        .is_some_and(|line| line.trim_ascii() == *expected)
                })
            }
            Signature::XmlRoot { name, namespace } => root::matches(head, name, namespace),
            Signature::StepSchema { prefix } => schema::schema(head).is_some_and(|name| {
                name.get(..prefix.len())
                    .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
            }),
            Signature::ZipEntry { suffixes } => zip::any_name(head, |name| {
                !name.ends_with(b"/") && suffixes.iter().any(|suffix| ends_with(name, suffix))
            }),
            Signature::ZipName { prefixes, suffixes } => zip::any_name(head, |name| {
                let base = name
                    .iter()
                    .rposition(|&b| b == b'/')
                    .and_then(|at| name.get(at + 1..))
                    .unwrap_or(name);
                !base.is_empty()
                    && prefixes.iter().any(|prefix| {
                        base.get(..prefix.len())
                            .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
                    })
                    && suffixes.iter().any(|suffix| ends_with(base, suffix))
            }),
        }
    }
}

/// `name` が、ASCII の大文字と小文字を区別せずに `suffix` で終わるか
fn ends_with(name: &[u8], suffix: &[u8]) -> bool {
    name.len() >= suffix.len()
        && name
            .get(name.len() - suffix.len()..)
            .is_some_and(|end| end.eq_ignore_ascii_case(suffix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zip_entry_signature_reads_the_central_directory() {
        let mut zip = Vec::new();
        let mut central = Vec::new();
        for name in [&b"B.SAF"[..], b"DIR/", b"d0pl001z.Sfc"] {
            let local = zip.len() as u32;
            zip.extend(b"PK\x03\x04");
            zip.extend([0; 22]);
            zip.extend((name.len() as u16).to_le_bytes());
            zip.extend([0, 0]);
            zip.extend(name);
            central.extend(b"PK\x01\x02");
            central.extend([0; 24]);
            central.extend((name.len() as u16).to_le_bytes());
            central.extend([0; 12]);
            central.extend(local.to_le_bytes());
            central.extend(name);
        }
        let offset = zip.len() as u32;
        zip.extend(&central);
        zip.extend(b"PK\x05\x06");
        zip.extend([0; 6]);
        zip.extend(3u16.to_le_bytes());
        zip.extend((central.len() as u32).to_le_bytes());
        zip.extend(offset.to_le_bytes());
        zip.extend([0, 0]);
        let sxf = Signature::ZipEntry {
            suffixes: &[b".p21", b".sfc"],
        };
        assert!(sxf.matches(&zip));
        let dir = Signature::ZipEntry {
            suffixes: &[b"dir/"],
        };
        assert!(!dir.matches(&zip));
        assert!(!sxf.matches(&zip[..zip.len() - 1]));
        // 名前の始まりは、フォルダーを除いた名前で比べる
        let named = Signature::ZipName {
            prefixes: &[b"D0PL"],
            suffixes: &[b".SFC"],
        };
        assert!(named.matches(&zip));
        let other = Signature::ZipName {
            prefixes: &[b"B"],
            suffixes: &[b".sfc"],
        };
        assert!(!other.matches(&zip));
    }

    #[test]
    fn bytes_signature_needs_the_whole_pattern() {
        let sig = Signature::Bytes {
            offset: 2,
            bytes: b"CD",
        };
        assert!(sig.matches(b"ABCDE"));
        assert!(!sig.matches(b"ABC"));
        assert!(!sig.matches(b"ABXD"));
    }

    #[test]
    fn lines_signature_ignores_surrounding_spaces() {
        let sig = Signature::Lines {
            lines: &[b"0", b"SECTION"],
        };
        assert!(sig.matches(b"  0\r\nSECTION\r\n  2\r\nHEADER\r\n"));
        assert!(!sig.matches(b"0\n"));
        assert!(!sig.matches(b"\n0\nSECTION\n"));
    }

    #[test]
    fn xml_root_signature_reads_the_first_start_tag() {
        let ids = Signature::XmlRoot {
            name: b"ids",
            namespace: Some(b"http://standards.buildingsmart.org/IDS"),
        };
        let doc = b"\xef\xbb\xbf<?xml version=\"1.0\"?>\n<!-- c -->\n<!DOCTYPE x [<!ENTITY a \"]>\">]>\n<?pi x?>\n<ids:ids xmlns:ids='http://standards.buildingsmart.org/IDS' xmlns:x=\"y\">";
        assert!(ids.matches(doc));
        // 既定の名前空間
        assert!(ids.matches(b"<ids xmlns=\"http://standards.buildingsmart.org/IDS\"/>"));
        // 名前空間が違うか、ない
        assert!(!ids.matches(b"<ids xmlns=\"urn:other\">"));
        assert!(!ids.matches(b"<ids>"));
        assert!(!ids.matches(b"<x:ids xmlns=\"http://standards.buildingsmart.org/IDS\">"));
        // 名前空間を問わない
        let any = Signature::XmlRoot {
            name: b"LandXML",
            namespace: None,
        };
        assert!(
            any.matches(b"<?xml version=\"1.0\" encoding=\"Shift_JIS\"?><LandXML version=\"1.2\">")
        );
        assert!(!any.matches(b"<LandXMLx>"));
        // タグが先頭のバイト列の中で終わらない
        assert!(!any.matches(b"<LandXML version=\"1."));
        assert!(!any.matches(b"<!-- <LandXML> "));
        assert!(!any.matches(b"text<LandXML>"));
    }

    #[test]
    fn step_schema_signature_reads_the_header() {
        let ifc = Signature::StepSchema { prefix: b"IFC" };
        let head = |schema: &str| {
            format!(
                "ISO-10303-21;\nHEADER;\n/* FILE_SCHEMA(('X')) */\nFILE_DESCRIPTION(('ViewDefinition [x]', 'it''s FILE_SCHEMA((''Y''))'),'2;1');\nFILE_NAME('a.ifc','2026-10-31T00:00:00',(''),(''),'','','');\nFILE_SCHEMA (( '{schema}' ));\nENDSEC;\nDATA;\n"
            )
        };
        for schema in ["IFC2X3", "IFC4", "IFC4X3_ADD2", "ifc4"] {
            assert!(ifc.matches(head(schema).as_bytes()), "{schema}");
        }
        let sxf = head("ASSOCIATIVE_DRAUGHTING { 1 0 10303 202 1 1 4 }");
        assert!(!ifc.matches(sxf.as_bytes()));
        assert!(
            Signature::StepSchema {
                prefix: b"ASSOCIATIVE_DRAUGHTING"
            }
            .matches(sxf.as_bytes())
        );
        // ヘッダーの外・先頭のバイト列の外の名前は読まない
        assert!(
            !ifc.matches(b"ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n#1=FILE_SCHEMA((('IFC4')));")
        );
        assert!(!ifc.matches(b"ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('IFC4"));
        assert!(!ifc.matches(b"HEADER;\nFILE_SCHEMA(('IFC4'));"));
        assert!(!ifc.matches(b"ISO-10303-21;\n/* FILE_SCHEMA(('IFC4')); "));
    }
}
