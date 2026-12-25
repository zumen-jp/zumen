//! zumen の API（決定 0012・0013）。
//!
//! 各言語へは、数個の関数と、スキーマ（`schema/messages.json`）で定めたメッセージで届ける。
//!
//! - [`Session`]: 名前のついた入力と文書を持つセッション。要求を受けて、応答を返す。Rust からは、これを直接使う
//! - [`ffi`]: C ABI と wasm で出す関数（`zm_session_new`・`zm_call` など）。形は `schema/boundary.toml` にある
//! - [`messages`]: 要求と応答の型。`schema/messages.json` から生成する
//! - [`abi`]: API のバージョンと状態コード。`schema/boundary.toml` から生成する
//!
//! ライブラリのファイル名には、ABI のメジャーバージョンを入れる（`zumen_abi1.dll` など、決定 0015）。
//!
//! # 安定性と互換方針
//!
//! この crate は公開安定 API の 1 つで、Rust SemVer に従い 1.x 系で後方互換を保つ。

// モジュールを分けて作るときは、入れなかった op からしか呼ばない関数が残る（決定 0221）
#![cfg_attr(
    not(all(
        feature = "drawing",
        feature = "bim",
        feature = "civil",
        feature = "pointcloud"
    )),
    allow(dead_code, unused_imports, unused_variables)
)]

// モジュールの feature は依存を変えない（Cargo.toml の [features] に理由がある）。選んだモジュールで使わない crate も
// 依存に残るので、Cargo の unused_dependencies に掛からないように名前だけ結ぶ
#[cfg(not(all(
    feature = "drawing",
    feature = "bim",
    feature = "civil",
    feature = "pointcloud"
)))]
use {
    zumen_asbuilt as _, zumen_civil_drawing as _, zumen_delivery as _, zumen_geology as _,
    zumen_render as _,
};

pub mod abi;
#[cfg(feature = "pointcloud")]
mod asbuilt;
mod bcf;
#[cfg(feature = "drawing")]
mod boring;
mod bounds;
mod building;
mod changes;
mod check;
// 土木の領域モデルと civil の op。BIM のモジュールも、IFC4.3 の線形のために持つ（決定 0253）
#[cfg(any(
    feature = "drawing",
    feature = "bim",
    feature = "civil",
    feature = "pointcloud"
))]
mod civil;
#[cfg(feature = "drawing")]
mod construction;
mod convert;
#[cfg(feature = "drawing")]
mod delivery;
mod describe;
pub mod ffi;
mod formats;
#[cfg(feature = "civil")]
mod geo;
mod geometry;
#[cfg(feature = "drawing")]
mod intersection;
#[cfg(feature = "drawing")]
mod measurement;
pub mod messages;
mod packed;
#[cfg(feature = "drawing")]
mod photo;
mod plugin;
#[cfg(feature = "pointcloud")]
mod pointcloud;
#[cfg(not(target_family = "wasm"))]
mod process;
#[cfg(feature = "drawing")]
mod region;
#[cfg(feature = "drawing")]
mod render;
mod review;
mod scene;
mod session;
mod tables;
mod tabular;
mod validate;

pub use abi::Status;
pub use plugin::{
    Applier, DrawingApplied, DrawingApplyOutput, DrawingLowered, Lowerer, Plugin, Reader, install,
};
#[cfg(feature = "bim")]
pub use plugin::{BuildingApplied, BuildingChanges, BuildingLowered};
pub use session::{Reply, Session};
