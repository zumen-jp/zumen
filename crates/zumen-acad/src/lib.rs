//! AutoCAD の系統（DXF・DWG）のファイルモデル（L1）と、そのコーデック（決定 0008）。
//!
//! ASCII の DXF を読み書きする（[`dxf`]）。DWG は R2000・R2004・R2010・R2013・R2018 を読み、R2000 のオブジェクトのデータを置き換えられる（[`dwg`]）。DXF と DWG が共有するオブジェクトの表は [`db`]（決定 0023）。
//!
//! # 安定性と互換方針
//!
//! この crate は `zumen`・`zumen-cli` の内部実装の依存として公開している。
//! 直接依存する Rust API は安定化の対象外であり、マイナーバージョン間で互換性なく変更することがある。
//! Rust からは `zumen`（プラグインは `zumen-sdk`・`zumen-abi`）を使う。

pub mod charset;
mod conversion_report;
pub mod db;
#[cfg(feature = "drawing")]
mod drawing;
pub mod dwg;
pub mod dxf;
pub mod l1_api;
mod snapshot;

pub use charset::{Charset, charset};
pub use conversion_report::{
    ConversionCount, ConversionDetail, ConversionFidelity, ConversionReport,
};
pub use db::{AcadDb, Data, DataType, Line, Object, Origin, Section, Value, ViewError};
#[cfg(feature = "drawing")]
pub use drawing::{
    AcadLive, CopyFrom, LiveFormat, LiveKind, LiveRow, Lowered, NewDxfTemplate, Relocate, Reseat,
    SourceLayout, dimension_spans, lift as lift_drawing, live, lower_to_dxf, lower_to_dxf_with,
    lower_to_dxf_with_report, mtext_spans, single,
};
pub use dwg::{Dwg, DwgFile, DwgTxn, Locator};
pub use dxf::{Dxf, DxfFile, DxfTxn, Record, Tag};
