//! 経緯度と平面直角座標の換算（決定 0019）。
//!
//! 国土地理院の測量計算サイトの計算式（「平面直角座標への換算 計算式」「緯度、経度への換算 計算式」）を、
//! そのまま書く。順の換算は河瀬（2011）、逆の換算は地心緯度を介する河瀬（2021）の式による。楕円体は GRS80
//! （測量法施行令第 3 条）、X 軸上の縮尺係数は 0.9999（平成 14 年国土交通省告示第 9 号）。日本測地系の座標は、
//! 同じ式をベッセル楕円体で解く（[`Ellipsoid`]）。
//!
//! - 河瀬和重（2011）「Gauss-Krüger 投影における経緯度座標及び平面直角座標相互間の座標換算についてのより簡明な
//!   計算方法」、国土地理院時報 121、109–124
//! - 河瀬和重（2021）「地心緯度を介した正角緯度と地理（測地）緯度との関係について」、国土地理院時報 134、49–56

use core::f64::consts::PI;

use crate::crs::epsg_code;
use crate::{GeoPoint, MapPoint, Zone};

/// GRS80 の長半径（m）。測量法施行令第 3 条
pub const SEMI_MAJOR_AXIS: f64 = 6_378_137.0;
/// GRS80 の逆扁平率。測量法施行令第 3 条
pub const INVERSE_FLATTENING: f64 = 298.257_222_101;
/// WGS 84 の長半径（m）
pub const WGS84_SEMI_MAJOR_AXIS: f64 = 6_378_137.0;
/// WGS 84 の逆扁平率
pub const WGS84_INVERSE_FLATTENING: f64 = 298.257_223_563;
/// X 軸上の縮尺係数。平成 14 年国土交通省告示第 9 号
pub const SCALE_ON_X_AXIS: f64 = 0.9999;
/// UTM の中央子午線上の縮尺係数
pub const UTM_SCALE_FACTOR: f64 = 0.9996;
/// UTM の偽東距（m）
pub const UTM_FALSE_EASTING: f64 = 500_000.0;
/// UTM 南半球の偽北距（m）
pub const UTM_SOUTH_FALSE_NORTHING: f64 = 10_000_000.0;

/// 経緯度と投影・ECEF の換算に使う楕円体
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ellipsoid {
    /// GRS80。JGD2000・JGD2011・JGD2024
    Grs80,
    /// WGS 84。EPSG:4326・4978・4979・32601〜32760
    Wgs84,
    /// ベッセル楕円体。日本測地系（Tokyo）。長半径 6 377 397.155 m、逆扁平率 299.152 813
    Bessel,
}

impl Ellipsoid {
    /// 長半径（m）と逆扁平率
    fn axes(self) -> (f64, f64) {
        match self {
            Ellipsoid::Grs80 => (SEMI_MAJOR_AXIS, INVERSE_FLATTENING),
            Ellipsoid::Wgs84 => (WGS84_SEMI_MAJOR_AXIS, WGS84_INVERSE_FLATTENING),
            Ellipsoid::Bessel => (6_377_397.155, 299.152_813),
        }
    }

    /// 長半径（m）
    pub fn semi_major_axis(self) -> f64 {
        self.axes().0
    }

    /// 逆扁平率
    pub fn inverse_flattening(self) -> f64 {
        self.axes().1
    }

    /// 扁平率 `f`
    pub fn flattening(self) -> f64 {
        1.0 / self.inverse_flattening()
    }

    /// 第 1 離心率の 2 乗 `e^2 = f (2 - f)`
    pub fn eccentricity_squared(self) -> f64 {
        let f = self.flattening();
        f * (2.0 - f)
    }
}

/// UTM 座標系のゾーン（WGS 84 1N〜60N・1S〜60S および JGD2011 51N〜55N）
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UtmZone {
    zone: u8,
    north: bool,
    ellipsoid: Ellipsoid,
}

impl UtmZone {
    /// WGS 84 の UTM ゾーン（1〜60、北半球または南半球）
    pub fn wgs84(zone: u8, north: bool) -> Option<Self> {
        (1..=60).contains(&zone).then_some(Self {
            zone,
            north,
            ellipsoid: Ellipsoid::Wgs84,
        })
    }

    /// JGD2011（JGD2024）の UTM ゾーン（51N〜55N、EPSG:6688〜6692）
    pub fn jgd2011(zone: u8) -> Option<Self> {
        (51..=55).contains(&zone).then_some(Self {
            zone,
            north: true,
            ellipsoid: Ellipsoid::Grs80,
        })
    }

    /// EPSG コード（WGS 84: 32601〜32660・32701〜32760、JGD2011: 6688〜6692）から UTM ゾーンを返す
    pub fn from_epsg(code: u32) -> Option<Self> {
        match code {
            32601..=32660 => u8::try_from(code - 32600)
                .ok()
                .and_then(|z| Self::wgs84(z, true)),
            32701..=32760 => u8::try_from(code - 32700)
                .ok()
                .and_then(|z| Self::wgs84(z, false)),
            6688..=6692 => u8::try_from(code - 6688 + 51).ok().and_then(Self::jgd2011),
            _ => None,
        }
    }

    /// 名前または EPSG の書き方から UTM ゾーンを返す。
    ///
    /// `EPSG:32654`・`urn:ogc:def:crs:EPSG::32654`・`WGS 84 / UTM zone 54N`・
    /// `JGD2011 / UTM zone 54N`・`JGD2024 / UTM zone 54N` などを受け付ける
    pub fn from_name(name: &str) -> Option<Self> {
        if let Some(code) = epsg_code(name) {
            return Self::from_epsg(code);
        }
        let trimmed = name.trim();
        let (is_jgd, rest) = if let Some(rest) = trimmed
            .strip_prefix("WGS 84")
            .or_else(|| trimmed.strip_prefix("WGS84"))
        {
            (false, rest)
        } else {
            let rest = trimmed
                .strip_prefix("JGD2024")
                .or_else(|| trimmed.strip_prefix("JGD2011"))?;
            (true, rest)
        };
        let suffix = rest
            .trim_start()
            .strip_prefix('/')?
            .trim_start()
            .strip_prefix("UTM zone")?
            .trim();
        let (zone, north) = parse_utm_suffix(suffix)?;
        if is_jgd {
            north.then(|| Self::jgd2011(zone)).flatten()
        } else {
            Self::wgs84(zone, north)
        }
    }

    /// EPSG コード
    pub fn epsg(self) -> u32 {
        match self.ellipsoid {
            Ellipsoid::Grs80 => 6688 + u32::from(self.zone.saturating_sub(51)),
            _ if self.north => 32600 + u32::from(self.zone),
            _ => 32700 + u32::from(self.zone),
        }
    }

    /// ゾーン番号（1〜60）
    pub fn zone(self) -> u8 {
        self.zone
    }

    /// 北半球なら真
    pub fn is_north(self) -> bool {
        self.north
    }

    /// 楕円体
    pub fn ellipsoid(self) -> Ellipsoid {
        self.ellipsoid
    }

    /// 中央子午線の経度（度）
    pub fn central_meridian_degrees(self) -> f64 {
        f64::from(i32::from(self.zone) * 6 - 183)
    }
}

/// 平面直角座標に換算した点
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projected {
    /// 平面直角座標（m）
    pub point: MapPoint,
    /// 子午線収差角（度）
    pub convergence: f64,
    /// 縮尺係数
    pub scale: f64,
}

/// 経緯度に換算した点
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unprojected {
    /// 経緯度（度）
    pub point: GeoPoint,
    /// 子午線収差角（度）
    pub convergence: f64,
    /// 縮尺係数
    pub scale: f64,
}

/// 楕円体と系の原点から決まる値
struct Series {
    n: f64,
    alpha: [f64; 5],
    beta: [f64; 5],
    delta: [f64; 5],
    /// Ā
    a_bar: f64,
    /// S̄φ0
    s_phi0: f64,
    /// λ0（ラジアン）
    lambda0: f64,
    /// 長半径（m）
    semi_major: f64,
}

impl Series {
    fn new(zone: Zone, ellipsoid: Ellipsoid) -> Series {
        let (lat0, lon0) = zone.origin_minutes();
        Self::from_params(
            ellipsoid,
            minutes_to_radians(lat0),
            minutes_to_radians(lon0),
            SCALE_ON_X_AXIS,
        )
    }

    fn for_utm(utm: UtmZone) -> Series {
        Self::from_params(
            utm.ellipsoid,
            0.0,
            radians(utm.central_meridian_degrees()),
            UTM_SCALE_FACTOR,
        )
    }

    fn from_params(ellipsoid: Ellipsoid, phi0: f64, lambda0: f64, scale_factor: f64) -> Series {
        let (semi_major, inverse_flattening) = ellipsoid.axes();
        let n = 1.0 / (2.0 * inverse_flattening - 1.0);
        let [n2, n3, n4, n5] = [n * n, n * n * n, n * n * n * n, n * n * n * n * n];
        let a = [
            1.0 + n2 / 4.0 + n4 / 64.0,
            -(3.0 / 2.0) * (n - n3 / 8.0 - n5 / 64.0),
            (15.0 / 16.0) * (n2 - n4 / 4.0),
            -(35.0 / 48.0) * (n3 - (5.0 / 16.0) * n5),
            (315.0 / 512.0) * n4,
            -(693.0 / 1280.0) * n5,
        ];
        let alpha = [
            n / 2.0 - (2.0 / 3.0) * n2 + (5.0 / 16.0) * n3 + (41.0 / 180.0) * n4
                - (127.0 / 288.0) * n5,
            (13.0 / 48.0) * n2 - (3.0 / 5.0) * n3 + (557.0 / 1440.0) * n4 + (281.0 / 630.0) * n5,
            (61.0 / 240.0) * n3 - (103.0 / 140.0) * n4 + (15061.0 / 26880.0) * n5,
            (49561.0 / 161280.0) * n4 - (179.0 / 168.0) * n5,
            (34729.0 / 80640.0) * n5,
        ];
        let beta = [
            n / 2.0 - (2.0 / 3.0) * n2 + (37.0 / 96.0) * n3
                - (1.0 / 360.0) * n4
                - (81.0 / 512.0) * n5,
            (1.0 / 48.0) * n2 + (1.0 / 15.0) * n3 - (437.0 / 1440.0) * n4 + (46.0 / 105.0) * n5,
            (17.0 / 480.0) * n3 - (37.0 / 840.0) * n4 - (209.0 / 4480.0) * n5,
            (4397.0 / 161280.0) * n4 - (11.0 / 504.0) * n5,
            (4583.0 / 161280.0) * n5,
        ];
        let delta = [
            -(2.0 / 3.0) * n2 - (2.0 / 3.0) * n3 + (4.0 / 9.0) * n4 + (2.0 / 9.0) * n5,
            (1.0 / 3.0) * n2 - (4.0 / 15.0) * n3 - (23.0 / 45.0) * n4 + (68.0 / 45.0) * n5,
            (2.0 / 5.0) * n3 - (24.0 / 35.0) * n4 - (46.0 / 35.0) * n5,
            (83.0 / 126.0) * n4 - (80.0 / 63.0) * n5,
            (52.0 / 45.0) * n5,
        ];
        let factor = scale_factor * semi_major / (1.0 + n);
        let a_bar = factor * a[0];
        let mut sum = 0.0;
        for (j, aj) in (1..=5).zip(&a[1..]) {
            sum += aj * libm::sin(2.0 * f64::from(j) * phi0);
        }
        Series {
            n,
            alpha,
            beta,
            delta,
            a_bar,
            s_phi0: a_bar * phi0 + factor * sum,
            lambda0,
            semi_major,
        }
    }

    fn forward(&self, point: GeoPoint) -> Option<Projected> {
        let (phi, dlambda) = forward_angles(point, self.lambda0)?;
        let (lambda_c, lambda_s) = (libm::cos(dlambda), libm::sin(dlambda));
        if lambda_c <= 0.0 {
            return None;
        }
        let k = 2.0 * libm::sqrt(self.n) / (1.0 + self.n);
        let sin_phi = libm::sin(phi);
        let t = libm::sinh(libm::atanh(sin_phi) - k * libm::atanh(k * sin_phi));
        let t_bar = libm::sqrt(1.0 + t * t);
        let xi = libm::atan(t / lambda_c);
        let eta = libm::atanh(lambda_s / t_bar);
        let (mut x, mut y, mut sigma, mut tau) = (xi, eta, 1.0, 0.0);
        for (j, alpha) in (1..=5).zip(self.alpha) {
            let k = 2.0 * f64::from(j);
            let (sin, cos) = (libm::sin(k * xi), libm::cos(k * xi));
            let (sinh, cosh) = (libm::sinh(k * eta), libm::cosh(k * eta));
            x += alpha * sin * cosh;
            y += alpha * cos * sinh;
            sigma += k * alpha * cos * cosh;
            tau += k * alpha * sin * sinh;
        }
        let convergence = libm::atan(
            (tau * t_bar * lambda_c + sigma * t * lambda_s)
                / (sigma * t_bar * lambda_c - tau * t * lambda_s),
        );
        let parametric = (1.0 - self.n) / (1.0 + self.n) * libm::tan(phi);
        let scale = self.a_bar / self.semi_major
            * libm::sqrt(
                (sigma * sigma + tau * tau) / (t * t + lambda_c * lambda_c)
                    * (1.0 + parametric * parametric),
            );
        let projected = Projected {
            point: MapPoint {
                northing: self.a_bar * x - self.s_phi0,
                easting: self.a_bar * y,
            },
            convergence: degrees(convergence),
            scale,
        };
        [
            projected.point.northing,
            projected.point.easting,
            projected.convergence,
            projected.scale,
        ]
        .iter()
        .all(|v| v.is_finite())
        .then_some(projected)
    }

    fn inverse(&self, point: MapPoint) -> Option<Unprojected> {
        let (xi, eta) = inverse_reduced(point, self.s_phi0, self.a_bar)?;
        let (mut xi1, mut eta1, mut sigma, mut tau) = (xi, eta, 1.0, 0.0);
        for (j, beta) in (1..=5).zip(self.beta) {
            let k = 2.0 * f64::from(j);
            let (sin, cos) = (libm::sin(k * xi), libm::cos(k * xi));
            let (sinh, cosh) = (libm::sinh(k * eta), libm::cosh(k * eta));
            xi1 -= beta * sin * cosh;
            eta1 -= beta * cos * sinh;
            sigma -= k * beta * cos * cosh;
            tau += k * beta * sin * sinh;
        }
        let chi = libm::asin(libm::sin(xi1) / libm::cosh(eta1));
        let mut psi = chi;
        for (j, delta) in (1..=5).zip(self.delta) {
            psi += delta * libm::sin(2.0 * f64::from(j) * chi);
        }
        let ratio = (1.0 + self.n) / (1.0 - self.n);
        let t_psi = ratio * libm::tan(psi);
        let phi = libm::atan(ratio * t_psi);
        let lambda = self.lambda0 + libm::atan(libm::sinh(eta1) / libm::cos(xi1));
        let (tan_xi, tanh_eta) = (libm::tan(xi1), libm::tanh(eta1));
        let convergence =
            libm::atan((tau + sigma * tan_xi * tanh_eta) / (sigma - tau * tan_xi * tanh_eta));
        let (cos_xi, sinh_eta) = (libm::cos(xi1), libm::sinh(eta1));
        let scale = self.a_bar / self.semi_major
            * libm::sqrt(
                (cos_xi * cos_xi + sinh_eta * sinh_eta) / (sigma * sigma + tau * tau)
                    * (1.0 + t_psi * t_psi),
            );
        let unprojected = Unprojected {
            point: GeoPoint {
                latitude: degrees(phi),
                longitude: degrees(lambda),
            },
            convergence: degrees(convergence),
            scale,
        };
        [
            unprojected.point.latitude,
            unprojected.point.longitude,
            unprojected.convergence,
            unprojected.scale,
        ]
        .iter()
        .all(|v| v.is_finite())
        .then_some(unprojected)
    }
}

fn minutes_to_radians(minutes: u32) -> f64 {
    f64::from(minutes) * (PI / 10_800.0)
}

fn degrees(radians: f64) -> f64 {
    radians * (180.0 / PI)
}

fn parse_utm_suffix(suffix: &str) -> Option<(u8, bool)> {
    let mut chars = suffix.chars();
    let hemi = chars.next_back()?;
    let north = match hemi {
        'N' | 'n' => true,
        'S' | 's' => false,
        _ => return None,
    };
    let zone: u8 = chars.as_str().trim_ascii().parse().ok()?;
    Some((zone, north))
}

fn radians(degrees: f64) -> f64 {
    degrees * (PI / 180.0)
}

fn forward_angles(point: GeoPoint, lambda0: f64) -> Option<(f64, f64)> {
    let phi = radians(point.latitude);
    let dlambda = radians(point.longitude) - lambda0;
    if !phi.is_finite() || phi.abs() >= PI / 2.0 || !dlambda.is_finite() {
        return None;
    }
    Some((phi, dlambda))
}

fn inverse_reduced(point: MapPoint, s_phi0: f64, a_bar: f64) -> Option<(f64, f64)> {
    let xi = (point.northing + s_phi0) / a_bar;
    let eta = point.easting / a_bar;
    if !xi.is_finite() || !eta.is_finite() {
        return None;
    }
    Some((xi, eta))
}

/// 経緯度を、系 `zone` の平面直角座標に換算する。値が有限でないか、緯度が ±90 度の外か、経度の差が
/// ±90 度に届くなら `None`
pub fn to_plane(zone: Zone, point: GeoPoint) -> Option<Projected> {
    to_plane_on(Ellipsoid::Grs80, zone, point)
}

/// [`to_plane`] を、楕円体 `ellipsoid` で解く
pub fn to_plane_on(ellipsoid: Ellipsoid, zone: Zone, point: GeoPoint) -> Option<Projected> {
    Series::new(zone, ellipsoid).forward(point)
}

/// 系 `zone` の平面直角座標を、経緯度に換算する。値が有限でなければ `None`
pub fn to_geographic(zone: Zone, point: MapPoint) -> Option<Unprojected> {
    to_geographic_on(Ellipsoid::Grs80, zone, point)
}

/// [`to_geographic`] を、楕円体 `ellipsoid` で解く
pub fn to_geographic_on(ellipsoid: Ellipsoid, zone: Zone, point: MapPoint) -> Option<Unprojected> {
    Series::new(zone, ellipsoid).inverse(point)
}

/// 経緯度を UTM ゾーン `utm` の投影座標（m）に換算する。値が有限でないか、緯度が ±90 度の外か、
/// 中央子午線との経度差が ±90 度に届くなら `None`
pub fn geographic_to_utm(utm: UtmZone, point: GeoPoint) -> Option<Projected> {
    let mut projected = Series::for_utm(utm).forward(point)?;
    projected.point.easting += UTM_FALSE_EASTING;
    if !utm.north {
        projected.point.northing += UTM_SOUTH_FALSE_NORTHING;
    }
    (projected.point.easting.is_finite() && projected.point.northing.is_finite())
        .then_some(projected)
}

/// UTM ゾーン `utm` の投影座標（m）を経緯度に換算する。値が有限でなければ `None`
pub fn utm_to_geographic(utm: UtmZone, point: MapPoint) -> Option<Unprojected> {
    let shifted = MapPoint {
        northing: if utm.north {
            point.northing
        } else {
            point.northing - UTM_SOUTH_FALSE_NORTHING
        },
        easting: point.easting - UTM_FALSE_EASTING,
    };
    Series::for_utm(utm).inverse(shifted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utm_from_name_rejects_multibyte_trailing_char_without_panic() {
        assert_eq!(UtmZone::from_name("WGS 84 / UTM zone 54あ"), None);
        assert_eq!(UtmZone::from_name("JGD2011 / UTM zone あ"), None);
        assert_eq!(UtmZone::from_name("WGS 84 / UTM zone "), None);
        assert_eq!(
            UtmZone::from_name("WGS 84 / UTM zone 54N"),
            UtmZone::wgs84(54, true)
        );
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    /// 任意の EPSG コード（全 u32）について `UtmZone::from_epsg` がパニックせず、
    /// `Some` のときは `epsg()` の往復一致とゾーン範囲・中央子午線の有限性を満たすことを証明する。
    #[kani::proof]
    fn verify_utm_zone_epsg_roundtrip_and_bounds() {
        let code: u32 = kani::any();
        if let Some(utm) = UtmZone::from_epsg(code) {
            assert_eq!(utm.epsg(), code);
            assert!((1..=60).contains(&utm.zone()));
            let cm = utm.central_meridian_degrees();
            assert!(cm.is_finite());
            assert!((-177.0..=177.0).contains(&cm));
        }
    }

    /// 任意の 0..=4 バイトの有効 UTF-8 文字列（1〜4 バイト文字を含む）に対して
    /// `parse_utm_suffix` が文字境界パニックを起こさないことを証明する。
    #[kani::proof]
    #[kani::unwind(6)]
    #[kani::solver(kissat)]
    fn verify_utm_zone_from_name_arbitrary_utf8_never_panics() {
        let buf: [u8; 4] = kani::any();
        let len: usize = kani::any();
        kani::assume(len <= 4);
        if let Ok(suffix) = core::str::from_utf8(&buf[..len])
            && let Some((zone, north)) = parse_utm_suffix(suffix)
            && let Some(utm) = UtmZone::wgs84(zone, north)
        {
            assert!((1..=60).contains(&utm.zone()));
        }
    }

    /// 非有限値（NaN・±∞）や極点付近（|lat| >= 90°）の経緯度に対して
    /// 順換算の定義域検査 `forward_angles` がパニックせず必ず `None` を返すことを証明する。
    #[kani::proof]
    #[kani::solver(kissat)]
    fn verify_forward_domain_guard_rejects_nan_and_poles() {
        let lat: f64 = kani::any();
        let lon: f64 = kani::any();
        kani::assume(!lat.is_finite() || lat.abs() >= 90.0 || !lon.is_finite());
        let pt = GeoPoint {
            latitude: lat,
            longitude: lon,
        };
        let lambda0 = minutes_to_radians(139 * 60 + 50);
        assert!(forward_angles(pt, lambda0).is_none());
    }

    /// 非有限の平面座標（NaN・±∞）に対して逆換算の入口検査 `inverse_reduced` が
    /// パニックせず必ず `None` を返すこと、および全楕円体定数が有限・正の範囲にあることを証明する。
    #[kani::proof]
    #[kani::solver(kissat)]
    fn verify_inverse_domain_guard_and_ellipsoids() {
        let northing: f64 = kani::any();
        let easting: f64 = kani::any();
        kani::assume(!northing.is_finite() || !easting.is_finite());
        let pt = MapPoint { northing, easting };
        assert!(inverse_reduced(pt, 3_985_000.0, 6_367_449.0).is_none());

        for ell in [Ellipsoid::Grs80, Ellipsoid::Wgs84, Ellipsoid::Bessel] {
            let a = ell.semi_major_axis();
            let f = ell.flattening();
            let e2 = ell.eccentricity_squared();
            assert!(a.is_finite() && a > 0.0);
            assert!(f.is_finite() && f > 0.0 && f < 1.0);
            assert!(e2.is_finite() && e2 > 0.0 && e2 < 1.0);
        }
    }
}
