//! ST-Bridge の fuzz の target（#400）。読んで建物モデルから新しい 2.0.2 を書くまでが、小さい予算の中で止まり、
//! 2 回で同じ結果になることを確かめる。

#![no_main]

use libfuzzer_sys::fuzz_target;
use zumen_sdk::{Codec, Lower};
use zumen_stbridge::Stb;

fuzz_target!(|data: &[u8]| {
    if let Err(message) = zumen_sdk::testkit::survives_with(data, |src, cx| {
        let model = Stb::read(src, cx)?.lift_structure(cx)?;
        Stb::lower(&model, 4, cx)
    }) {
        panic!("{message}");
    }
});
