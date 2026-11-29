//! レビューの文書（決定 0214・0218）。赤入れと BIM の指摘を、指摘・図形・場所を持つ 1 つの JSON の文書にする。
//!
//! 文書は、対象（`targets`）・指摘（`topics`）・図形（`markups`）を持つ。場所と図形は対象の ID を指し、要素の参照は
//! 要素の ID とハッシュの組にする。知らないキーは、読んで書き直しても保つ。この crate は、図面モデルと建物モデルの
//! ID とハッシュを文字列で持ち、どちらのモデルにも依らない。新しいバージョンの要素は、呼び手が [`Version`] で引く。
//!
//! # 安定性と互換方針
//!
//! この crate は `zumen`・`zumen-cli` の内部実装の依存として公開している。
//! 直接依存する Rust API は安定化の対象外であり、マイナーバージョン間で互換性なく変更することがある。
//! Rust からは `zumen`（プラグインは `zumen-sdk`・`zumen-abi`）を使う。

mod adopt;
mod carry;
mod read;
mod write;

use zumen_json::Value;

pub use adopt::{Adopted, adopt};
pub use carry::{CarriedReference, Version, carry};

/// 文書の `format`
pub const FORMAT: &str = "zumen-review";
/// 読み書きする文書の大きいバージョン
pub const VERSION: u64 = 1;

/// 知らないキーと値。読んだ順に、書き直すときに知っているキーの後ろへ書く
pub type Extra = Vec<(String, Value)>;

/// レビューの文書
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Review {
    /// 指摘と図形が指す文書
    pub targets: Vec<Target>,
    /// 指摘
    pub topics: Vec<Topic>,
    /// 図形
    pub markups: Vec<Markup>,
    /// 知らないキー
    pub extra: Extra,
}

/// 対象の文書
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    /// 文書の中で一意の ID
    pub id: String,
    /// 形式の名前（`dxf`・`ifc` など）
    pub format: String,
    /// 元のバイト列のハッシュ（決定 0156 の `v2:`）
    pub hash: String,
    /// 名前
    pub name: Option<String>,
    /// 知らないキー
    pub extra: Extra,
}

/// 指摘の状態
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// まだ扱っていない
    Open,
    /// 直したが確かめていない
    Resolved,
    /// 確かめたか取り下げた
    Closed,
}

/// 指摘（BCF の topic にあたる）
#[derive(Clone, Debug, PartialEq)]
pub struct Topic {
    /// UUID
    pub id: String,
    /// 題
    pub title: String,
    /// 説明
    pub description: Option<String>,
    /// 状態
    pub status: Status,
    /// アプリケーションの細かい状態
    pub status_label: Option<String>,
    /// 種類
    pub kind: Option<String>,
    /// 優先度
    pub priority: Option<String>,
    /// ラベル
    pub labels: Vec<String>,
    /// 担当
    pub assignee: Option<String>,
    /// 期限（RFC 3339）
    pub due: Option<String>,
    /// 作者
    pub author: Option<String>,
    /// 作った日時（RFC 3339）
    pub created: Option<String>,
    /// 直した人
    pub modified_by: Option<String>,
    /// 直した日時（RFC 3339）
    pub modified: Option<String>,
    /// 関係する指摘の ID
    pub related: Vec<String>,
    /// コメント
    pub comments: Vec<Comment>,
    /// 場所
    pub locations: Vec<Location>,
    /// 照合の結果から作った指摘の出所
    pub origin: Option<Origin>,
    /// 知らないキー
    pub extra: Extra,
}

/// コメント
#[derive(Clone, Debug, PartialEq)]
pub struct Comment {
    /// ID
    pub id: String,
    /// 作者
    pub author: Option<String>,
    /// 日時（RFC 3339）
    pub date: Option<String>,
    /// 本文
    pub text: String,
    /// 指摘の場所の ID
    pub location: Option<String>,
    /// 知らないキー
    pub extra: Extra,
}

/// 照合の結果の出所。規則の id と、API の診断の形（決定 0179）のまま持つ
#[derive(Clone, Debug, PartialEq)]
pub struct Origin {
    /// 規則の id（IDS の照合なら仕様の名前）
    pub rule: String,
    /// 診断。API のメッセージの `diagnostic` の形
    pub diagnostic: Value,
}

/// 要素の参照。場所を作ったときの要素のハッシュと組にする
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    /// 要素の ID（決定 0156・0207）
    pub id: String,
    /// 要素のハッシュ
    pub hash: Option<String>,
}

/// 指摘の場所
#[derive(Clone, Debug, PartialEq)]
pub struct Location {
    /// 文書の中で一意の ID
    pub id: String,
    /// 対象の ID
    pub target: String,
    /// 2D か 3D の場所
    pub place: Place,
    /// 新しいバージョンへ移したときの、元の文書のハッシュと状態
    pub carried: Option<Carried>,
    /// 知らないキー
    pub extra: Extra,
}

/// 2D か 3D の場所
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// 用紙・ビュー・空間の上の場所。位置は、用紙とビューでは用紙の mm、空間ではその空間の座標（文書の単位）で、Y が上（決定 0282）
    Plane {
        /// 用紙・ビュー・空間の ID（決定 0156）
        view: Option<String>,
        /// ピンの位置
        pin: Option<[f64; 2]>,
        /// 範囲（左下と右上）
        extent: Option<[f64; 4]>,
        /// 要素の参照
        elements: Vec<Reference>,
    },
    /// 3D の場所。座標はプロジェクトの空間
    Space {
        /// カメラ
        camera: Option<Camera>,
        /// 選んだ要素
        selected: Vec<Reference>,
        /// 既定で要素を見せるか
        visible: Option<bool>,
        /// 既定と逆に見せる・隠す要素
        exceptions: Vec<Reference>,
        /// 色を変えた要素
        colored: Vec<Colored>,
        /// 切断面
        clips: Vec<Clip>,
    },
}

/// 3D の場所（カメラの位置・幅と切断面の点）の長さの単位
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthUnit {
    /// ミリメートル（0.001 m）
    Millimeter,
    /// センチメートル（0.01 m）
    Centimeter,
    /// メートル（1 m）
    Meter,
    /// 国際インチ（0.0254 m）
    Inch,
    /// 国際フィート（0.3048 m）
    Foot,
    /// 不明（換算できない）
    Unknown,
}

impl LengthUnit {
    /// 文書に書く名前（`schema/messages.json` の `unit` に合わせる）
    pub fn name(self) -> &'static str {
        match self {
            Self::Millimeter => "millimeter",
            Self::Centimeter => "centimeter",
            Self::Meter => "meter",
            Self::Inch => "inch",
            Self::Foot => "foot",
            Self::Unknown => "unknown",
        }
    }

    /// 名前から単位を引く。知らない名前は `None`
    pub fn from_name(text: &str) -> Option<Self> {
        match text {
            "millimeter" => Some(Self::Millimeter),
            "centimeter" => Some(Self::Centimeter),
            "meter" => Some(Self::Meter),
            "inch" => Some(Self::Inch),
            "foot" => Some(Self::Foot),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }

    /// 1 単位の長さ（メートル）。`Unknown` は `None`
    pub fn meters(self) -> Option<f64> {
        match self {
            Self::Millimeter => Some(0.001),
            Self::Centimeter => Some(0.01),
            Self::Meter => Some(1.0),
            Self::Inch => Some(0.0254),
            Self::Foot => Some(0.3048),
            Self::Unknown => None,
        }
    }
}

/// カメラの投影
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Projection {
    /// 透視。縦の視野角（度、0 より大きく 180 未満）
    Perspective(f64),
    /// 平行。見える横の幅（正の有限値。縦横比が未指定なら縦の尺度と同じ 1:1 互換）
    Orthographic(f64),
}

/// カメラ
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
    /// 投影
    pub projection: Projection,
    /// 位置
    pub position: [f64; 3],
    /// 向き
    pub direction: [f64; 3],
    /// 上の向き
    pub up: [f64; 3],
    /// 縦横比（幅 / 高さ、正の有限値）。省略時は未指定（従来の 1:1 互換）
    pub aspect_ratio: Option<f64>,
    /// 3D の場所（カメラの位置・幅と切断面の点）の長さの単位。省略時は未指定（従来の m 互換）
    pub unit: Option<LengthUnit>,
}

/// 色を変えた要素
#[derive(Clone, Debug, PartialEq)]
pub struct Colored {
    /// 色（`#RRGGBB` か `#AARRGGBB`）
    pub color: String,
    /// 要素
    pub elements: Vec<Reference>,
}

/// 切断面。法線の向きを切り取る
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    /// 面の上の点
    pub point: [f64; 3],
    /// 法線
    pub normal: [f64; 3],
}

/// 新しいバージョンへ移したときの状態
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// 変わっていない
    Unchanged,
    /// 変わった
    Changed,
    /// なくなった
    Removed,
}

/// 移したときの、元の文書と状態
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carried {
    /// 元の文書のハッシュ
    pub from: String,
    /// 状態
    pub state: Change,
}

/// 図形の種類
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkupKind {
    /// 赤線
    Redline,
    /// 変更雲
    Cloud,
    /// 注記
    Text,
    /// 写真
    Photo,
}

/// 図形（赤入れ）
#[derive(Clone, Debug, PartialEq)]
pub struct Markup {
    /// 文書の中で一意の ID
    pub id: String,
    /// 種類
    pub kind: MarkupKind,
    /// 対象の ID
    pub target: String,
    /// 用紙・ビュー・空間の ID
    pub view: Option<String>,
    /// 点（用紙とビューでは用紙の mm、空間ではその空間の座標。Y が上）
    pub points: Vec<[f64; 2]>,
    /// 注記の文字か、写真の名前
    pub text: Option<String>,
    /// 指摘の ID。持たなければ、指摘によらない赤入れ
    pub topic: Option<String>,
    /// 移したときの、元の文書と状態
    pub carried: Option<Carried>,
    /// 知らないキー
    pub extra: Extra,
}

impl Status {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Resolved => "resolved",
            Self::Closed => "closed",
        }
    }
}

impl Change {
    /// 文書に書く名前
    pub fn name(self) -> &'static str {
        match self {
            Self::Unchanged => "unchanged",
            Self::Changed => "changed",
            Self::Removed => "removed",
        }
    }
}

impl MarkupKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Redline => "redline",
            Self::Cloud => "cloud",
            Self::Text => "text",
            Self::Photo => "photo",
        }
    }
}
