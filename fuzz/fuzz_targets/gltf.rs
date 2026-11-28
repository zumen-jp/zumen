//! 任意の ZMS3 バイト列から glTF 2.0 バイナリ（GLB）への書き出しと決定性・予算停止を確かめる。
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let options = zumen_scene3d::ExportOptions {
        format: zumen_scene3d::ExportFormat::Glb,
        unit_scale: 1.0,
        origin_shift: true,
    };
    let previous = std::cell::RefCell::new(None);
    zumen_sdk::testkit::survives_with(data, |src, cx| {
        let result = zumen_scene3d::export_zms3(src, options, cx);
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
});
