//! XYZ の fuzz の target（#501）。読んで点群の領域モデルに移すまでが、小さい予算の中で止まり、
//! 2 回で同じ結果になることを確かめる。

#![no_main]

use libfuzzer_sys::fuzz_target;
use zumen_pointcloud::PointCloud;
use zumen_sdk::{Codec, Lift};

fuzz_target!(|data: &[u8]| {
    if let Err(message) = zumen_sdk::testkit::survives_with(data, |src, cx| {
        let cloud: PointCloud = zumen_xyz::Xyz::read(src, cx)?.lift(cx)?;
        let (bytes, _) = zumen_xyz::export::write(&cloud, &Default::default(), cx)?;
        Ok(bytes)
    }) {
        panic!("{message}");
    }
});
