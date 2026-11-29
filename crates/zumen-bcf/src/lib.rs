//! BCF（BIM Collaboration Format）の bcfzip を読み書きし、レビューの文書（決定 0214・0218）に写す（決定 0220）。
//!
//! 読むのは BCF 2.1 と 3.0 の bcfzip。topic は指摘に、comment はコメントに、viewpoint は 3D の場所に写す。XSD は
//! 同梱せず、BCF-XML の各バージョンの文書が書く要素と属性だけを読む。書くのは既定で 3.0、引数で 2.1（決定 0214）。元の
//! bcfzip を渡せば、変えていない topic を元のバイト列のまま書き、変えた topic でも、レビューの文書に写さない要素と
//! 知らない要素・属性を保つ。
//!
//! # 安定性と互換方針
//!
//! この crate は `zumen`・`zumen-cli` の内部実装の依存として公開している。
//! 直接依存する Rust API は安定化の対象外であり、マイナーバージョン間で互換性なく変更することがある。
//! Rust からは `zumen`（プラグインは `zumen-sdk`・`zumen-abi`）を使う。

mod read;
mod write;
mod xml;

use zumen_base::{Diagnostic, codes};
use zumen_review::{LengthUnit, Status};
use zumen_sdk::{Cx, Error};

pub use read::{review, review_with_unit};
pub use write::write;

/// BCF のバージョン
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edition {
    /// 2.1。コメントと viewpoint は Markup の直下に並び、一覧の要素を包まない
    V2_1,
    /// 3.0
    #[default]
    V3_0,
}

impl Edition {
    /// `bcf.version` の `VersionId`
    pub fn id(self) -> &'static str {
        match self {
            Self::V2_1 => "2.1",
            Self::V3_0 => "3.0",
        }
    }

    /// `VersionId` のバージョン。読めないバージョンなら `None`
    pub fn from_id(text: &str) -> Option<Self> {
        match text {
            "2.1" => Some(Self::V2_1),
            "3.0" => Some(Self::V3_0),
            _ => None,
        }
    }
}

/// 読んだ bcfzip。topic ごとのフォルダーと、ほかの項目を、元のバイト列のまま持つ
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bcf {
    /// `bcf.version` のバージョン
    pub version: Edition,
    /// topic のフォルダー。アーカイブの順
    pub topics: Vec<Folder>,
    /// `bcf.version` と topic のフォルダーのほかの項目（`extensions.xml`・`project.bcfp`・`documents.xml`・
    /// `Documents/` の中など）。名前とデータ
    pub files: Vec<(String, Vec<u8>)>,
}

/// topic のフォルダー
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Folder {
    /// フォルダーの名前（topic の Guid）
    pub name: String,
    /// `markup.bcf`
    pub markup: Vec<u8>,
    /// ほかの項目（viewpoint・スナップショットなど）。フォルダーの中の名前とデータ
    pub files: Vec<(String, Vec<u8>)>,
}

/// 指摘の状態と、BCF の `TopicStatus` の文字列との対応の表
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statuses(pub Vec<(String, Status)>);

impl Default for Statuses {
    /// `Open`・`Resolved`・`Closed`
    fn default() -> Self {
        Self(vec![
            ("Open".to_string(), Status::Open),
            ("Resolved".to_string(), Status::Resolved),
            ("Closed".to_string(), Status::Closed),
        ])
    }
}

impl Statuses {
    /// 文字列の状態。表になければ `None`
    pub fn status(&self, text: &str) -> Option<Status> {
        self.0
            .iter()
            .find(|(name, _)| name == text)
            .map(|(_, status)| *status)
    }

    /// 状態の文字列。表の初めのもの
    pub fn text(&self, status: Status) -> Option<&str> {
        self.0
            .iter()
            .find(|(_, s)| *s == status)
            .map(|(name, _)| name.as_str())
    }
}

/// 書くときの引数
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    /// 状態の対応の表
    pub statuses: Statuses,
    /// 書く場所の対象の ID。この対象の 3D の場所を viewpoint にする
    pub target: String,
    /// 種類のない指摘に書く `TopicType`
    pub kind: Option<String>,
    /// 作者のない指摘とコメントに書く作者
    pub author: Option<String>,
    /// 日時のない指摘とコメントに書く日時（RFC 3339）
    pub date: Option<String>,
    /// 書くバージョン。なければ、元の bcfzip のバージョンか 3.0
    pub version: Option<Edition>,
    /// レビューの文書の 3D の場所の長さの単位。なければカメラの `unit` かメートル（従来互換）
    pub unit: Option<LengthUnit>,
}

/// 単位 `unit` の長さを BCF のメートルへ換算する。換算できない単位または非有限なら `None`
pub(crate) fn to_meters(value: f64, unit: LengthUnit) -> Option<f64> {
    if !value.is_finite() {
        return None;
    }
    let out = match unit {
        LengthUnit::Millimeter => value / 1000.0,
        LengthUnit::Centimeter => value / 100.0,
        LengthUnit::Meter => value,
        LengthUnit::Inch => value * 0.0254,
        LengthUnit::Foot => value * 0.3048,
        LengthUnit::Unknown => return None,
    };
    out.is_finite().then_some(out)
}

/// BCF のメートルの長さを単位 `unit` へ換算する。換算できない単位または非有限なら `None`
pub(crate) fn from_meters(value: f64, unit: LengthUnit) -> Option<f64> {
    if !value.is_finite() {
        return None;
    }
    let out = match unit {
        LengthUnit::Millimeter => value * 1000.0,
        LengthUnit::Centimeter => value * 100.0,
        LengthUnit::Meter => value,
        LengthUnit::Inch => value / 0.0254,
        LengthUnit::Foot => value / 0.3048,
        LengthUnit::Unknown => return None,
    };
    out.is_finite().then_some(out)
}

pub(crate) fn unit_unsupported(cx: &mut Cx, reason: &str) -> Error {
    cx.report(Diagnostic::new(codes::BCF_UNIT_UNSUPPORTED).with("reason", reason));
    Error::Invalid
}

impl Bcf {
    /// bcfzip を読む。ZIP として読めないか、`bcf.version` がないか、topic のフォルダーに `markup.bcf` がなければ
    /// 失敗する。2.1 と 3.0 でないバージョンは `bcf.version.unsupported` を報告して失敗する
    pub fn read(src: &[u8], cx: &mut zumen_sdk::Cx) -> Result<Self, zumen_sdk::Error> {
        read::archive(src, cx)
    }
}
