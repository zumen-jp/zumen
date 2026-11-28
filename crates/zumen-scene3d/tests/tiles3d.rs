//! 3D Tiles 1.1 タイルセット書き出し（メッシュ・点群・空間分割・ECEF/ENU・局所座標・予算・中断）の単体試験。
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "合成データと固定期待値の検証"
)]

use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits, codes};
use zumen_crs::{
    EcefPoint, GeodeticPosition, Grid, MapConversion, MapPoint, UtmZone, Zone, ecef_to_geodetic,
    geodetic_to_ecef, to_geographic,
};
use zumen_scene3d::{
    Chunk, Color, Data, Element, Error, Instance, Mesh, Tiles3dBoundingVolume,
    Tiles3dCoordinateMode, Tiles3dGeoref, Tiles3dHeightTransform, Tiles3dOptions, Tiles3dPartition,
    Tiles3dPointsInput, Tiles3dSourceCrs, export_tiles3d_mesh, export_tiles3d_points,
};

const IDENTITY: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];

fn make_box_mesh(dx: f32, dy: f32, dz: f32) -> Mesh {
    Mesh {
        vertices: vec![
            [0.0, 0.0, 0.0],
            [dx, 0.0, 0.0],
            [dx, dy, 0.0],
            [0.0, dy, 0.0],
            [0.0, 0.0, dz],
            [dx, 0.0, dz],
            [dx, dy, dz],
            [0.0, dy, dz],
        ],
        triangles: vec![
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ],
        edges: Vec::new(),
    }
}

/// 4 つの独立した箱（平面直角座標系 9 系、東・北・高さ [m]）を持つ合成メッシュシーン。
fn make_four_building_scene() -> Data {
    let mut data = Data {
        meshes: vec![make_box_mesh(10.0, 10.0, 20.0)],
        colors: vec![
            Color {
                rgba: [0.8, 0.2, 0.2, 1.0],
                unresolved: false,
            },
            Color {
                rgba: [0.2, 0.4, 0.9, 0.6],
                unresolved: false,
            },
        ],
        ..Data::default()
    };
    let offsets = [
        (
            "bldg_sw",
            "Building",
            "SouthWest",
            [-10_000.0, -35_000.0, 10.0],
            0,
        ),
        (
            "bldg_se",
            "Building",
            "SouthEast",
            [-9_900.0, -35_000.0, 10.0],
            1,
        ),
        (
            "bldg_nw",
            "Building",
            "NorthWest",
            [-10_000.0, -34_900.0, 10.0],
            0,
        ),
        (
            "bldg_ne",
            "Building",
            "NorthEast",
            [-9_900.0, -34_900.0, 10.0],
            1,
        ),
    ];
    for (idx, (id, class, name, origin, color)) in offsets.into_iter().enumerate() {
        data.elements.push(Element {
            id: id.to_owned(),
            class: class.to_owned(),
            name: name.to_owned(),
            storey: None,
        });
        data.chunks.push(Chunk {
            origin,
            bounds: [0.0, 0.0, 0.0, 10.0, 10.0, 20.0],
            instances: idx as u32,
        });
        data.instances.push(Instance {
            mesh: 0,
            element: idx as u32,
            color,
            transform: IDENTITY,
        });
    }
    data
}

fn with_cx<T>(f: impl FnOnce(&mut Cx) -> T) -> (T, Diagnostics) {
    let mut budget = Budget::new(Limits::default());
    let mut diagnostics = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diagnostics, &cancel);
    let out = f(&mut cx);
    (out, diagnostics)
}

#[test]
fn mesh_quadtree_splits_deterministically_into_ecef_tiles_with_metadata() {
    let data = make_four_building_scene();
    let zone = Zone::new(9).unwrap();
    let options = Tiles3dOptions {
        max_depth: 4,
        max_tiles: 16,
        max_triangles_per_tile: 12,
        ..Tiles3dOptions::mesh_default(Tiles3dGeoref::Ecef {
            source: Tiles3dSourceCrs::Plane { zone, map: None },
            height: Tiles3dHeightTransform::Ellipsoidal,
        })
    };

    let (res1, diag1) = with_cx(|cx| export_tiles3d_mesh(&data, options, cx).unwrap());
    let (res2, _) = with_cx(|cx| export_tiles3d_mesh(&data, options, cx).unwrap());
    assert_eq!(res1, res2, "決定的に同一バイト列となること");
    assert!(diag1.is_empty(), "楕円体高指定なら近似診断なし: {diag1:?}");
    assert_eq!(res1.coordinate_mode, Tiles3dCoordinateMode::Ecef);
    assert_eq!(res1.counts.tiles, 4);
    assert_eq!(res1.counts.triangles, 48);
    assert_eq!(res1.counts.elements, 4);
    assert_eq!(res1.counts.max_depth, 1);

    // tileset.json が 3D Tiles 1.1 で、4 つの子タイルと非ゼロの ECEF 変換行列を持つこと
    let json = std::str::from_utf8(&res1.tileset_json).unwrap();
    assert!(json.contains("\"version\":\"1.1\""));
    assert!(json.contains("\"refine\":\"REPLACE\""));
    for tile in &res1.tiles {
        assert!(json.contains(&tile.uri), "missing uri {}", tile.uri);
        assert_eq!(&tile.bytes[0..4], b"glTF");
        let glb_json_len = u32::from_le_bytes(tile.bytes[12..16].try_into().unwrap()) as usize;
        let glb_json = std::str::from_utf8(&tile.bytes[20..20 + glb_json_len]).unwrap();
        assert!(glb_json.contains("EXT_mesh_features"));
        assert!(glb_json.contains("EXT_structural_metadata"));
    }

    // 根変換行列の原点（列 3）が平面直角 9 系 (-10000, -35000) 付近の WGS 84 ECEF と一致すること
    let origin = EcefPoint {
        x: res1.root_transform[12],
        y: res1.root_transform[13],
        z: res1.root_transform[14],
    };
    let geo = ecef_to_geodetic(origin).unwrap();
    let expected = to_geographic(
        zone,
        MapPoint {
            northing: -34_945.0,
            easting: -9_945.0,
        },
    )
    .unwrap()
    .point;
    assert!((geo.point.latitude - expected.latitude).abs() < 1e-4);
    assert!((geo.point.longitude - expected.longitude).abs() < 1e-4);
    assert!((geo.height - 20.0).abs() < 1.0);
}

#[test]
fn mesh_region_bounding_volume_and_geoid_grid_work() {
    let data = make_four_building_scene();
    let zone = Zone::new(9).unwrap();

    // 合成 ISG 2.0 ジオイド格子（東京・第 9 系領域を覆う一定値 36.75 m）
    let isg = "\
begin_of_head ================================================
model name     : TEST_GEOID
model year     : 2024
data format    : grid
coord type     : geodetic
coord units    : deg
data units     : meters
data ordering  : N-to-S, W-to-E
lat min        = 35.0
lat max        = 37.0
lon min        = 139.0
lon max        = 141.0
delta lat      = 1.0
delta lon      = 1.0
nrows          = 3
ncols          = 3
nodata         = -9999.0
ISG format     = 2.0
end_of_head ==================================================
36.75 36.75 36.75
36.75 36.75 36.75
36.75 36.75 36.75
";
    let (grid, _) = with_cx(|cx| Grid::read(isg.as_bytes(), cx).unwrap());

    let options = Tiles3dOptions {
        bounding_volume: Tiles3dBoundingVolume::Region,
        max_triangles_per_tile: 24,
        ..Tiles3dOptions::mesh_default(Tiles3dGeoref::Ecef {
            source: Tiles3dSourceCrs::Plane { zone, map: None },
            height: Tiles3dHeightTransform::GeoidGrid(&grid),
        })
    };
    let (res, diag) = with_cx(|cx| export_tiles3d_mesh(&data, options, cx).unwrap());
    assert!(diag.is_empty(), "{diag:?}");
    let region = res.region.unwrap();
    // 元の高さ 10..30 m + ジオイド高 36.75 m -> 楕円体高 46.75..66.75 m
    assert!(
        region[4] < 46.76 && region[4] > 46.5,
        "min_h = {}",
        region[4]
    );
    assert!(
        region[5] > 66.74 && region[5] < 67.0,
        "max_h = {}",
        region[5]
    );
    let json = std::str::from_utf8(&res.tileset_json).unwrap();
    assert!(json.contains("\"region\":"));
    assert!(!json.contains("\"box\":"));
}

#[test]
fn point_cloud_octree_exports_points_glb_with_color_and_structural_metadata() {
    let zone = Zone::new(9).unwrap();
    let mut easting = Vec::new();
    let mut northing = Vec::new();
    let mut height = Vec::new();
    let mut color = Vec::new();
    let mut intensity = Vec::new();
    let mut classification = Vec::new();
    for ix in 0..4 {
        for iy in 0..4 {
            for iz in 0..2 {
                easting.push(1000.0 + f64::from(ix) * 10.0);
                northing.push(2000.0 + f64::from(iy) * 10.0);
                height.push(5.0 + f64::from(iz) * 15.0);
                color.push([ix as u16 * 15000, iy as u16 * 15000, iz as u16 * 30000]);
                intensity.push((ix * 100 + iy * 10 + iz) as u16);
                classification.push((2 + iz) as u8);
            }
        }
    }

    let input = Tiles3dPointsInput {
        easting: &easting,
        northing: &northing,
        height: &height,
        indices: None,
        color: Some(&color),
        intensity: Some(&intensity),
        classification: Some(&classification),
    };
    let options = Tiles3dOptions {
        partition: Tiles3dPartition::Octree,
        max_depth: 4,
        max_tiles: 16,
        max_points_per_tile: 8,
        ..Tiles3dOptions::points_default(Tiles3dGeoref::Ecef {
            source: Tiles3dSourceCrs::Plane { zone, map: None },
            height: Tiles3dHeightTransform::OrthometricUnadjusted,
        })
    };

    let (res, diag) = with_cx(|cx| export_tiles3d_points(input, options, cx).unwrap());
    assert_eq!(res.counts.points, 32);
    assert!(res.counts.tiles >= 4, "tiles = {}", res.counts.tiles);
    assert!(
        diag.iter()
            .any(|d| d.code() == codes::TILES3D_HEIGHT_APPROXIMATED),
        "ジオイド未指定の標高近似診断が出ること"
    );
    for tile in &res.tiles {
        let glb_json_len = u32::from_le_bytes(tile.bytes[12..16].try_into().unwrap()) as usize;
        let glb_json = std::str::from_utf8(&tile.bytes[20..20 + glb_json_len]).unwrap();
        assert!(glb_json.contains("\"mode\":0"));
        assert!(glb_json.contains("\"COLOR_0\":"));
        assert!(glb_json.contains("EXT_mesh_features"));
        assert!(glb_json.contains("EXT_structural_metadata"));
        assert!(glb_json.contains("\"intensity\""));
        assert!(glb_json.contains("\"classification\""));
    }
}

#[test]
fn utm_and_map_conversion_place_mesh_at_expected_ecef_location() {
    let utm = UtmZone::from_epsg(32654).unwrap();
    let map = MapConversion {
        eastings: 388_400.0,
        northings: 3_949_200.0,
        orthogonal_height: 40.0,
        x_axis_abscissa: 1.0,
        x_axis_ordinate: 0.0,
        scale: 1.0,
    };
    let data = Data {
        chunks: vec![Chunk {
            origin: [0.0, 0.0, 0.0],
            bounds: [0.0, 0.0, 0.0, 10.0, 10.0, 10.0],
            instances: 0,
        }],
        meshes: vec![make_box_mesh(10.0, 10.0, 10.0)],
        instances: vec![Instance {
            mesh: 0,
            element: 0,
            color: 0,
            transform: IDENTITY,
        }],
        elements: vec![Element {
            id: "utm_box".into(),
            class: "IfcBuildingElementProxy".into(),
            name: "Box".into(),
            storey: None,
        }],
        colors: vec![Color {
            rgba: [0.5, 0.5, 0.5, 1.0],
            unresolved: false,
        }],
    };
    let options = Tiles3dOptions::mesh_default(Tiles3dGeoref::Ecef {
        source: Tiles3dSourceCrs::Utm {
            utm,
            map: Some(map),
        },
        height: Tiles3dHeightTransform::Ellipsoidal,
    });
    let (res, diag) = with_cx(|cx| export_tiles3d_mesh(&data, options, cx).unwrap());
    assert!(diag.is_empty());
    let origin = EcefPoint {
        x: res.root_transform[12],
        y: res.root_transform[13],
        z: res.root_transform[14],
    };
    let geo = ecef_to_geodetic(origin).unwrap();
    // 東京駅付近（北緯 ~35.68, 東経 ~139.77, 高さ 45 m）
    assert!((geo.point.latitude - 35.68).abs() < 0.05, "{geo:?}");
    assert!((geo.point.longitude - 139.77).abs() < 0.05, "{geo:?}");
    assert!((geo.height - 45.0).abs() < 0.5, "{geo:?}");
    let expected_ecef = geodetic_to_ecef(GeodeticPosition {
        point: geo.point,
        height: geo.height,
    })
    .unwrap();
    assert!((expected_ecef.x - origin.x).abs() < 1e-6);
}

#[test]
fn local_mode_emits_assumed_diagnostic_and_budget_cancellation_stops_cleanly() {
    let data = make_four_building_scene();
    let local_opts = Tiles3dOptions::mesh_default(Tiles3dGeoref::Local);
    let (res, diag) = with_cx(|cx| export_tiles3d_mesh(&data, local_opts, cx).unwrap());
    assert_eq!(res.coordinate_mode, Tiles3dCoordinateMode::Local);
    assert!(
        diag.iter().any(|d| d.code() == codes::TILES3D_CRS_ASSUMED),
        "局所座標の診断が出ること"
    );

    // 局所モードで region 境界体積は拒む
    let mut bad = local_opts;
    bad.bounding_volume = Tiles3dBoundingVolume::Region;
    let (err, _) = with_cx(|cx| export_tiles3d_mesh(&data, bad, cx));
    assert_eq!(err, Err(Error::Invalid("bounding_volume")));

    // 予算超過で安全停止
    let mut budget = Budget::new(Limits::default().with(Kind::Work, Limit::Finite(2)));
    let mut diagnostics = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diagnostics, &cancel);
    assert!(matches!(
        export_tiles3d_mesh(&data, local_opts, &mut cx),
        Err(Error::Stopped(_))
    ));

    // 中断で安全停止
    let mut budget = Budget::new(Limits::default());
    let mut diagnostics = Diagnostics::new();
    let cancel = CancelToken::new();
    cancel.cancel();
    let mut cx = Cx::new(&mut budget, &mut diagnostics, &cancel);
    assert!(matches!(
        export_tiles3d_mesh(&data, local_opts, &mut cx),
        Err(Error::Stopped(_))
    ));
}
