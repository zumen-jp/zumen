//! スレッドを作れるかどうか（#965）
//!
//! ネイティブでは常に作れる。`wasm32` では組み方と動かす場所で決まる。`wasm32-unknown-unknown` と
//! `wasm32-wasip1` では作れず、`wasm32-wasip1-threads` では、共有メモリと `wasi` の `thread-spawn` を
//! 用意した場所でだけ作れる。安定版の Rust では `target_feature = "atomics"` を cfg で見られないので、
//! 初めの 1 回だけ実際に作って確かめる。作れなければ 1 スレッドで動き、結果は同じになる。

/// 並列の処理にスレッドを使えるとき true
pub fn can_spawn() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        use std::sync::OnceLock;
        static CAN: OnceLock<bool> = OnceLock::new();
        *CAN.get_or_init(|| {
            std::thread::Builder::new()
                .spawn(|| ())
                .is_ok_and(|handle| handle.join().is_ok())
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn native_can_spawn() {
        assert_eq!(super::can_spawn(), !cfg!(target_arch = "wasm32"));
    }
}
