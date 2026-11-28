//! 地心直交座標（ECEF、EPSG:4978）と測地経緯度・局所 ENU 座標の換算。
//!
//! 3D Tiles 1.1（OGC 22-025r4 Section 6.3）が定める WGS 84 地心直交座標（右手系、単位はメートル）と、
//! 楕円体上の測地座標（緯度・経度・楕円体高）および局所接平面座標（東・北・上: ENU）の相互変換を、
//! 環境によらず同一ビット列となる `libm` で求める（決定 0007）。

use core::f64::consts::PI;

use crate::{Ellipsoid, GeoPoint};

/// 地心直交座標（ECEF、メートル）。X は本初子午線と赤道の交点、Y は東経 90 度と赤道の交点、Z は北極向き
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EcefPoint {
    /// X（m）
    pub x: f64,
    /// Y（m）
    pub y: f64,
    /// Z（m）
    pub z: f64,
}

impl EcefPoint {
    /// 配列 `[x, y, z]` へ直す
    pub const fn to_array(self) -> [f64; 3] {
        [self.x, self.y, self.z]
    }
}

/// 測地座標（経緯度と楕円体高）
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeodeticPosition {
    /// 緯度・経度（度）
    pub point: GeoPoint,
    /// 楕円体高（m）
    pub height: f64,
}

fn radians(deg: f64) -> f64 {
    deg * (PI / 180.0)
}

fn degrees(rad: f64) -> f64 {
    rad * (180.0 / PI)
}

/// 測地座標（WGS 84 楕円体高）を WGS 84 ECEF（m）へ変換する。値が有限でないか範囲外なら `None`
pub fn geodetic_to_ecef(position: GeodeticPosition) -> Option<EcefPoint> {
    geodetic_to_ecef_on(Ellipsoid::Wgs84, position)
}

/// [`geodetic_to_ecef`] を楕円体 `ellipsoid` 上で求める
pub fn geodetic_to_ecef_on(ellipsoid: Ellipsoid, position: GeodeticPosition) -> Option<EcefPoint> {
    let lat = position.point.latitude;
    let lon = position.point.longitude;
    let h = position.height;
    if !lat.is_finite()
        || !lon.is_finite()
        || !h.is_finite()
        || !(-90.0..=90.0).contains(&lat)
        || !(-180.0..=180.0).contains(&lon)
    {
        return None;
    }
    let a = ellipsoid.semi_major_axis();
    if h <= -a {
        return None;
    }
    let e2 = ellipsoid.eccentricity_squared();
    let phi = radians(lat);
    let lam = radians(lon);
    let sin_phi = libm::sin(phi);
    let cos_phi = libm::cos(phi);
    let sin_lam = libm::sin(lam);
    let cos_lam = libm::cos(lam);
    let denom = libm::sqrt(1.0 - e2 * sin_phi * sin_phi);
    if !denom.is_finite() || denom == 0.0 {
        return None;
    }
    let n = a / denom;
    let x = (n + h) * cos_phi * cos_lam;
    let y = (n + h) * cos_phi * sin_lam;
    let z = (n * (1.0 - e2) + h) * sin_phi;
    (x.is_finite() && y.is_finite() && z.is_finite()).then_some(EcefPoint { x, y, z })
}

/// WGS 84 ECEF（m）を測地座標（度・楕円体高 m）へ変換する。原点や非有限値は `None`
pub fn ecef_to_geodetic(point: EcefPoint) -> Option<GeodeticPosition> {
    ecef_to_geodetic_on(Ellipsoid::Wgs84, point)
}

/// [`ecef_to_geodetic`] を楕円体 `ellipsoid` 上で求める。
///
/// Bowring の初期値から固定回数の反復で収束させ、極域でも桁落ちを避ける
pub fn ecef_to_geodetic_on(ellipsoid: Ellipsoid, point: EcefPoint) -> Option<GeodeticPosition> {
    if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
        return None;
    }
    let a = ellipsoid.semi_major_axis();
    let f = ellipsoid.flattening();
    let b = a * (1.0 - f);
    let e2 = ellipsoid.eccentricity_squared();
    let p = libm::sqrt(point.x * point.x + point.y * point.y);
    if !p.is_finite() || (p == 0.0 && point.z == 0.0) {
        return None;
    }
    if p < 1e-12 {
        let latitude = if point.z >= 0.0 { 90.0 } else { -90.0 };
        let height = point.z.abs() - b;
        return height.is_finite().then_some(GeodeticPosition {
            point: GeoPoint {
                latitude,
                longitude: 0.0,
            },
            height,
        });
    }
    let lam = libm::atan2(point.y, point.x);
    let ep2 = (a * a - b * b) / (b * b);
    let theta = libm::atan2(point.z * a, p * b);
    let sin_t = libm::sin(theta);
    let cos_t = libm::cos(theta);
    let mut phi = libm::atan2(
        point.z + ep2 * b * sin_t * sin_t * sin_t,
        p - e2 * a * cos_t * cos_t * cos_t,
    );
    for _ in 0..8 {
        let sin_phi = libm::sin(phi);
        let n = a / libm::sqrt(1.0 - e2 * sin_phi * sin_phi);
        phi = libm::atan2(point.z + e2 * n * sin_phi, p);
    }
    let sin_phi = libm::sin(phi);
    let cos_phi = libm::cos(phi);
    let n = a / libm::sqrt(1.0 - e2 * sin_phi * sin_phi);
    let height = if cos_phi.abs() >= sin_phi.abs() {
        p / cos_phi - n
    } else {
        point.z / sin_phi - n * (1.0 - e2)
    };
    let latitude = degrees(phi);
    let longitude = degrees(lam);
    (latitude.is_finite() && longitude.is_finite() && height.is_finite()).then_some(
        GeodeticPosition {
            point: GeoPoint {
                latitude,
                longitude,
            },
            height,
        },
    )
}

struct EnuBasis {
    east: [f64; 3],
    north: [f64; 3],
    up: [f64; 3],
    origin: EcefPoint,
}

/// 原点 `origin` における ENU 基底ベクトル（東・北・上）と ECEF 原点
fn enu_basis(ellipsoid: Ellipsoid, origin: GeodeticPosition) -> Option<EnuBasis> {
    let o = geodetic_to_ecef_on(ellipsoid, origin)?;
    let phi = radians(origin.point.latitude);
    let lam = radians(origin.point.longitude);
    let sin_phi = libm::sin(phi);
    let cos_phi = libm::cos(phi);
    let sin_lam = libm::sin(lam);
    let cos_lam = libm::cos(lam);
    let east = [-sin_lam, cos_lam, 0.0];
    let north = [-sin_phi * cos_lam, -sin_phi * sin_lam, cos_phi];
    let up = [cos_phi * cos_lam, cos_phi * sin_lam, sin_phi];
    Some(EnuBasis {
        east,
        north,
        up,
        origin: o,
    })
}

/// 局所 ENU（東・北・上、右手 Z 上、メートル）から WGS 84 ECEF への 4×4 列優先変換行列を返す。
///
/// 3D Tiles 1.1 の `tile.transform`（列優先の 16 要素配列）にそのまま使える
pub fn enu_to_ecef_matrix(origin: GeodeticPosition) -> Option<[f64; 16]> {
    enu_to_ecef_matrix_on(Ellipsoid::Wgs84, origin)
}

/// [`enu_to_ecef_matrix`] を楕円体 `ellipsoid` 上で求める
pub fn enu_to_ecef_matrix_on(ellipsoid: Ellipsoid, origin: GeodeticPosition) -> Option<[f64; 16]> {
    let EnuBasis {
        east: e,
        north: n,
        up: u,
        origin: o,
    } = enu_basis(ellipsoid, origin)?;
    let m = [
        e[0], e[1], e[2], 0.0, // 列 0: 東
        n[0], n[1], n[2], 0.0, // 列 1: 北
        u[0], u[1], u[2], 0.0, // 列 2: 上
        o.x, o.y, o.z, 1.0, // 列 3: 原点
    ];
    m.iter().all(|v| v.is_finite()).then_some(m)
}

/// WGS 84 ECEF の点を、原点 `origin` の局所 ENU（東・北・上、m）へ移す
pub fn ecef_to_enu(origin: GeodeticPosition, point: EcefPoint) -> Option<[f64; 3]> {
    ecef_to_enu_on(Ellipsoid::Wgs84, origin, point)
}

/// [`ecef_to_enu`] を楕円体 `ellipsoid` 上で求める
pub fn ecef_to_enu_on(
    ellipsoid: Ellipsoid,
    origin: GeodeticPosition,
    point: EcefPoint,
) -> Option<[f64; 3]> {
    if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
        return None;
    }
    let EnuBasis {
        east: e,
        north: n,
        up: u,
        origin: o,
    } = enu_basis(ellipsoid, origin)?;
    let d = [point.x - o.x, point.y - o.y, point.z - o.z];
    let out = [
        e[0] * d[0] + e[1] * d[1] + e[2] * d[2],
        n[0] * d[0] + n[1] * d[1] + n[2] * d[2],
        u[0] * d[0] + u[1] * d[1] + u[2] * d[2],
    ];
    out.iter().all(|v| v.is_finite()).then_some(out)
}

/// 原点 `origin` の局所 ENU（東・北・上、m）を WGS 84 ECEF（m）へ移す
pub fn enu_to_ecef(origin: GeodeticPosition, enu: [f64; 3]) -> Option<EcefPoint> {
    enu_to_ecef_on(Ellipsoid::Wgs84, origin, enu)
}

/// [`enu_to_ecef`] を楕円体 `ellipsoid` 上で求める
pub fn enu_to_ecef_on(
    ellipsoid: Ellipsoid,
    origin: GeodeticPosition,
    enu: [f64; 3],
) -> Option<EcefPoint> {
    if !enu.iter().all(|v| v.is_finite()) {
        return None;
    }
    let EnuBasis {
        east: e,
        north: n,
        up: u,
        origin: o,
    } = enu_basis(ellipsoid, origin)?;
    let x = o.x + e[0] * enu[0] + n[0] * enu[1] + u[0] * enu[2];
    let y = o.y + e[1] * enu[0] + n[1] * enu[1] + u[1] * enu[2];
    let z = o.z + e[2] * enu[0] + n[2] * enu[1] + u[2] * enu[2];
    (x.is_finite() && y.is_finite() && z.is_finite()).then_some(EcefPoint { x, y, z })
}
