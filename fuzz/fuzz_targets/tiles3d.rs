//! 任意の ZMS3 バイト列から 3D Tiles 1.1 タイルセットへの書き出し（ECEF・局所座標）と
//! 決定性・予算停止を確かめる。
#![no_main]

use libfuzzer_sys::fuzz_target;
use zumen_crs::Zone;
use zumen_scene3d::{
    Tiles3dBoundingVolume, Tiles3dGeoref, Tiles3dHeightTransform, Tiles3dOptions, Tiles3dSourceCrs,
};

fuzz_target!(|data: &[u8]| {
    let modes = [
        Tiles3dOptions {
            max_depth: 4,
            max_tiles: 16,
            max_triangles_per_tile: 32,
            ..Tiles3dOptions::mesh_default(Tiles3dGeoref::Local)
        },
        Tiles3dOptions {
            max_depth: 4,
            max_tiles: 16,
            max_triangles_per_tile: 32,
            bounding_volume: Tiles3dBoundingVolume::Region,
            ..Tiles3dOptions::mesh_default(Tiles3dGeoref::Ecef {
                source: Tiles3dSourceCrs::Plane {
                    zone: Zone::new(9).unwrap(),
                    map: None,
                },
                height: Tiles3dHeightTransform::Ellipsoidal,
            })
        },
    ];
    for options in modes {
        let previous = std::cell::RefCell::new(None);
        zumen_sdk::testkit::survives_with(data, |src, cx| {
            let result = zumen_scene3d::export_tiles3d_zms3(src, options, cx);
            if let Some(first) = previous.borrow().as_ref() {
                assert_eq!(first, &result);
            }
            let status = result.as_ref().map(|_| ()).map_err(|error| match error {
                zumen_scene3d::Error::Stopped(stop) => zumen_sdk::Error::Stopped(*stop),
                zumen_scene3d::Error::Invalid(_) => zumen_sdk::Error::Invalid,
            });
            *previous.borrow_mut() = Some(result);
            status
        })
        .unwrap();
    }
});
