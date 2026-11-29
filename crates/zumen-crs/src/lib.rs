//! zumen の座標系と標高（決定 0019）。
//!
//! - [`point`] は、空間ごとの点の型（地図・地理・プロジェクト）と、空間の間の変換（`IfcMapConversion`）、平面の軸の並び
//! - [`crs`] は、平面直角座標系の 19 の系と、EPSG のコードと名前による名指し
//! - [`projection`] は、経緯度と平面直角座標・UTM の換算（国土地理院の計算式）
//! - [`ecef`] は、WGS 84 などの楕円体上の測地座標・地心直交座標（ECEF）・局所 ENU 座標の換算
//! - [`height`] は、標高の基準と成果。成果の違う値を一緒に使うと診断を返す
//! - [`grid`] は、ジオイド高と基準面補正量の格子（ISG format 2.0）と、双一次の補間
//! - [`datum`] は、日本測地系と JGD2000 の座標を、TKY2JGD・PatchJGD の格子で JGD2011 に直す変換
//! - [`control`] は、図面と地図の対応点から、図面から地図への相似の変換を最小二乗で求める計算
//! - [`geodata`] は、DXF の GEODATA（AutoCAD の地理位置）の値から、図面から地図への変換と座標系を作る読み
//!
//! 三角関数と双曲線関数は、どの環境でも同じ値になる `libm` で求める（決定 0007）。国土地理院のジオイド・モデルと
//! 変換のパラメーターは同梱しない。利用者が入手して渡す（決定 0019）。
//!
//! # 安定性と互換方針
//!
//! この crate は `zumen`・`zumen-cli` の内部実装の依存として公開している。
//! 直接依存する Rust API は安定化の対象外であり、マイナーバージョン間で互換性なく変更することがある。
//! Rust からは `zumen`（プラグインは `zumen-sdk`・`zumen-abi`）を使う。

pub mod control;
pub mod crs;
pub mod datum;
pub mod ecef;
pub mod geodata;
pub mod grid;
pub mod height;
pub mod point;
pub mod projection;

pub use control::{ControlPoint, Fitted, fit_map_conversion};
pub use crs::{Crs, VerticalCrs, Zone, wkt_codes};
pub use datum::{ShiftGrid, Shifts, to_jgd2011};
pub use ecef::{
    EcefPoint, GeodeticPosition, ecef_to_enu, ecef_to_enu_on, ecef_to_geodetic,
    ecef_to_geodetic_on, enu_to_ecef, enu_to_ecef_matrix, enu_to_ecef_matrix_on, enu_to_ecef_on,
    geodetic_to_ecef, geodetic_to_ecef_on,
};
pub use geodata::{GeoData, GeoValue, Georeference};
pub use grid::{Extent, Grid, Model, Undulation};
pub use height::{Height, HeightDatum, Realization};
pub use point::{Axes, GeoPoint, MapConversion, MapPoint, MapPosition, ProjectPoint};
pub use projection::{
    Ellipsoid, Projected, Unprojected, UtmZone, geographic_to_utm, to_geographic, to_geographic_on,
    to_plane, to_plane_on, utm_to_geographic,
};
