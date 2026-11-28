//! 地心直交座標（ECEF）・局所 ENU 変換・UTM 投影の往復精度と境界条件を確かめる。
#![allow(clippy::unwrap_used, reason = "固定した既知値と往復誤差の検証")]

use zumen_crs::{
    EcefPoint, Ellipsoid, GeoPoint, GeodeticPosition, MapPoint, UtmZone, ecef_to_enu,
    ecef_to_geodetic, enu_to_ecef, enu_to_ecef_matrix, geodetic_to_ecef, geodetic_to_ecef_on,
    geographic_to_utm, utm_to_geographic,
};

#[test]
fn geodetic_ecef_cardinal_points_and_roundtrip() {
    let a = Ellipsoid::Wgs84.semi_major_axis();
    let b = a * (1.0 - Ellipsoid::Wgs84.flattening());

    // 赤道・本初子午線
    let p0 = geodetic_to_ecef(GeodeticPosition {
        point: GeoPoint {
            latitude: 0.0,
            longitude: 0.0,
        },
        height: 0.0,
    })
    .unwrap();
    assert!((p0.x - a).abs() < 1e-9);
    assert!(p0.y.abs() < 1e-9);
    assert!(p0.z.abs() < 1e-9);

    // 赤道・東経 90 度・高さ 100 m
    let p90 = geodetic_to_ecef(GeodeticPosition {
        point: GeoPoint {
            latitude: 0.0,
            longitude: 90.0,
        },
        height: 100.0,
    })
    .unwrap();
    assert!(p90.x.abs() < 1e-8);
    assert!((p90.y - (a + 100.0)).abs() < 1e-8);
    assert!(p90.z.abs() < 1e-9);

    // 北極・南極
    for sign in [1.0, -1.0] {
        let pole = geodetic_to_ecef(GeodeticPosition {
            point: GeoPoint {
                latitude: sign * 90.0,
                longitude: 139.0,
            },
            height: 25.0,
        })
        .unwrap();
        assert!(pole.x.abs() < 1e-8);
        assert!(pole.y.abs() < 1e-8);
        assert!((pole.z - sign * (b + 25.0)).abs() < 1e-8);
        let back = ecef_to_geodetic(pole).unwrap();
        assert!((back.point.latitude - sign * 90.0).abs() < 1e-11);
        assert!((back.height - 25.0).abs() < 1e-8);
    }

    // 世界各地の往復
    let samples = [
        (35.681236, 139.767125, 40.25),   // 東京
        (43.06417, 141.34694, 15.0),      // 札幌
        (26.2124, 127.6809, -5.5),        // 那覇（負の高さ）
        (-33.8688, 151.2093, 120.0),      // シドニー
        (40.7128, -74.0060, 500.0),       // ニューヨーク
        (89.999, 179.999, 1000.0),        // 高緯度・日付変更線付近
        (-89.999, -179.999, 0.0),         // 南極付近
        (0.0, -180.0, 0.0),               // 西経 180 度
        (36.104394, 140.085365, 36.7123), // つくば
    ];
    for (lat, lon, h) in samples {
        let pos = GeodeticPosition {
            point: GeoPoint {
                latitude: lat,
                longitude: lon,
            },
            height: h,
        };
        let ecef = geodetic_to_ecef(pos).unwrap();
        let back = ecef_to_geodetic(ecef).unwrap();
        assert!(
            (back.point.latitude - lat).abs() < 1e-11,
            "lat mismatch at ({lat}, {lon}): {back:?}"
        );
        let dlon = (back.point.longitude - lon).abs();
        let dlon_wrapped = dlon.min((360.0 - dlon).abs());
        assert!(
            dlon_wrapped < 1e-11,
            "lon mismatch at ({lat}, {lon}): {back:?}"
        );
        assert!(
            (back.height - h).abs() < 1e-8,
            "height mismatch at ({lat}, {lon}): {back:?}"
        );
    }

    // GRS80 と WGS 84 は東京付近で 0.1 mm 未満の差
    let tokyo = GeodeticPosition {
        point: GeoPoint {
            latitude: 35.681236,
            longitude: 139.767125,
        },
        height: 40.0,
    };
    let w = geodetic_to_ecef(tokyo).unwrap();
    let g = geodetic_to_ecef_on(Ellipsoid::Grs80, tokyo).unwrap();
    let (dx, dy, dz) = (w.x - g.x, w.y - g.y, w.z - g.z);
    let dist = libm::sqrt(dx * dx + dy * dy + dz * dz);
    assert!(dist < 1e-3, "WGS84 vs GRS80 diff = {dist}");
}

#[test]
fn enu_matrix_is_orthonormal_and_matches_transform_functions() {
    let origin = GeodeticPosition {
        point: GeoPoint {
            latitude: 35.681236,
            longitude: 139.767125,
        },
        height: 40.0,
    };
    let m = enu_to_ecef_matrix(origin).unwrap();
    let e = [m[0], m[1], m[2]];
    let n = [m[4], m[5], m[6]];
    let u = [m[8], m[9], m[10]];
    assert_eq!([m[3], m[7], m[11], m[15]], [0.0, 0.0, 0.0, 1.0]);

    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    assert!((dot(e, e) - 1.0).abs() < 1e-15);
    assert!((dot(n, n) - 1.0).abs() < 1e-15);
    assert!((dot(u, u) - 1.0).abs() < 1e-15);
    assert!(dot(e, n).abs() < 1e-15);
    assert!(dot(n, u).abs() < 1e-15);
    assert!(dot(u, e).abs() < 1e-15);
    // 右手系（det = +1）
    let cross = [
        e[1] * n[2] - e[2] * n[1],
        e[2] * n[0] - e[0] * n[2],
        e[0] * n[1] - e[1] * n[0],
    ];
    assert!((dot(cross, u) - 1.0).abs() < 1e-15);

    let local = [123.456, -78.9, 15.25];
    let via_fn = enu_to_ecef(origin, local).unwrap();
    let via_mat = EcefPoint {
        x: m[0] * local[0] + m[4] * local[1] + m[8] * local[2] + m[12],
        y: m[1] * local[0] + m[5] * local[1] + m[9] * local[2] + m[13],
        z: m[2] * local[0] + m[6] * local[1] + m[10] * local[2] + m[14],
    };
    assert!((via_fn.x - via_mat.x).abs() < 1e-9);
    assert!((via_fn.y - via_mat.y).abs() < 1e-9);
    assert!((via_fn.z - via_mat.z).abs() < 1e-9);

    let back = ecef_to_enu(origin, via_fn).unwrap();
    for i in 0..3 {
        assert!((back[i] - local[i]).abs() < 1e-8);
    }
}

#[test]
fn utm_zones_parse_and_roundtrip_accurately() {
    let z54n = UtmZone::from_epsg(32654).unwrap();
    assert_eq!(z54n.zone(), 54);
    assert!(z54n.is_north());
    assert_eq!(z54n.epsg(), 32654);
    assert_eq!(z54n.central_meridian_degrees(), 141.0);
    assert_eq!(UtmZone::from_name("EPSG:32654"), Some(z54n));
    assert_eq!(UtmZone::from_name("WGS 84 / UTM zone 54N"), Some(z54n));
    assert_eq!(
        UtmZone::from_name("http://www.opengis.net/def/crs/EPSG/0/32654"),
        Some(z54n)
    );

    let j54 = UtmZone::from_epsg(6691).unwrap();
    assert_eq!(j54.zone(), 54);
    assert_eq!(j54.epsg(), 6691);
    assert_eq!(j54.ellipsoid(), Ellipsoid::Grs80);
    assert_eq!(UtmZone::from_name("JGD2011 / UTM zone 54N"), Some(j54));
    assert_eq!(UtmZone::from_name("JGD2024 / UTM zone 54N"), Some(j54));
    assert_eq!(UtmZone::from_name("JGD2011 / UTM zone 54S"), None);
    assert_eq!(UtmZone::from_epsg(32600), None);
    assert_eq!(UtmZone::from_epsg(32661), None);

    // 中央子午線上の赤道は東距 500,000 m、北距 0 m、縮尺係数 0.9996
    let eq = geographic_to_utm(
        z54n,
        GeoPoint {
            latitude: 0.0,
            longitude: 141.0,
        },
    )
    .unwrap();
    assert!((eq.point.easting - 500_000.0).abs() < 1e-9);
    assert!(eq.point.northing.abs() < 1e-9);
    assert!((eq.scale - 0.9996).abs() < 1e-12);

    // 東京（UTM 54N、中央子午線 141°E より西側）の往復と東西対称性
    let tokyo = GeoPoint {
        latitude: 35.681236,
        longitude: 139.767125,
    };
    let p = geographic_to_utm(z54n, tokyo).unwrap();
    assert!((p.point.easting - 388_412.0).abs() < 100.0, "{p:?}");
    assert!((p.point.northing - 3_949_236.0).abs() < 500.0, "{p:?}");
    // 中央子午線に対する東西対称性
    let mirrored = geographic_to_utm(
        z54n,
        GeoPoint {
            latitude: tokyo.latitude,
            longitude: 282.0 - tokyo.longitude,
        },
    )
    .unwrap();
    assert!(((p.point.easting - 500_000.0) + (mirrored.point.easting - 500_000.0)).abs() < 1e-6);
    assert!((p.point.northing - mirrored.point.northing).abs() < 1e-6);
    let back = utm_to_geographic(z54n, p.point).unwrap();
    assert!((back.point.latitude - tokyo.latitude).abs() < 1e-11);
    assert!((back.point.longitude - tokyo.longitude).abs() < 1e-11);
    let re = geographic_to_utm(z54n, back.point).unwrap();
    assert!((re.point.easting - p.point.easting).abs() < 1e-4);
    assert!((re.point.northing - p.point.northing).abs() < 1e-4);

    // 南半球シドニー（UTM 56S、EPSG:32756）
    let z56s = UtmZone::from_name("WGS 84 / UTM zone 56S").unwrap();
    assert_eq!(z56s.epsg(), 32756);
    let sydney = GeoPoint {
        latitude: -33.8688,
        longitude: 151.2093,
    };
    let ps = geographic_to_utm(z56s, sydney).unwrap();
    assert!(ps.point.northing > 6_000_000.0 && ps.point.northing < 7_000_000.0);
    let back_s = utm_to_geographic(z56s, ps.point).unwrap();
    assert!((back_s.point.latitude - sydney.latitude).abs() < 1e-11);
    assert!((back_s.point.longitude - sydney.longitude).abs() < 1e-11);
    let back_m = geographic_to_utm(z56s, back_s.point).unwrap();
    assert!((back_m.point.easting - ps.point.easting).abs() < 1e-4);
    assert!((back_m.point.northing - ps.point.northing).abs() < 1e-4);

    // 非有限・範囲外は None
    assert_eq!(
        utm_to_geographic(
            z54n,
            MapPoint {
                northing: f64::NAN,
                easting: 0.0
            }
        ),
        None
    );
    assert_eq!(
        geodetic_to_ecef(GeodeticPosition {
            point: GeoPoint {
                latitude: 91.0,
                longitude: 0.0
            },
            height: 0.0
        }),
        None
    );
    assert_eq!(
        ecef_to_geodetic(EcefPoint {
            x: 0.0,
            y: 0.0,
            z: 0.0
        }),
        None
    );
}
