//! zumen の横断の部品（決定 0008）。どの層からも使う。
//!
//! - [`code`] と [`codes`]: 診断の code と、台帳から生成した定数（決定 0009）
//! - [`diag`]: 診断と、そのまとめ方（決定 0009）
//! - [`budget`]: 決まった作業量で数える予算（決定 0010）
//! - [`cancel`]: 中断の合図（決定 0010）
//! - [`cx`]: 予算・診断・中断の合図を運ぶ文脈（決定 0008）と、処理の作用を記録して当て直す [`Replay`]
//! - [`error`]: 読み書きが失敗した理由。L0 の読み取りからコーデックまで同じ型で返す
//! - [`name`]: 入力の名前の規則（決定 0010・0012）
//!
//! # 安定性と互換方針
//!
//! この crate は公開安定 API の 1 つで、Rust SemVer に従い 1.x 系で後方互換を保つ。

pub mod budget;
pub mod cancel;
pub mod code;
pub mod codes;
pub mod crc;
pub mod cx;
pub mod diag;
pub mod error;
pub mod name;
pub mod threads;

pub use budget::{Budget, Exceeded, Kind, Limit, Limits};
pub use cancel::CancelToken;
pub use code::{Code, Fidelity, Param, ParamType, Severity};
pub use cx::{Cx, Replay, Stop};
pub use diag::{ByteRange, Diagnostic, DiagnosticEvents, Diagnostics, Key, Ref, SpecRef, Value};
pub use error::Error;
