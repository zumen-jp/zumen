//! スレッドを作れるかどうか（#965）
//!
//! ネイティブでは常に作れる。`wasm32` では組み方と動かす場所で決まる。`wasm32-unknown-unknown` と
//! `wasm32-wasip1` では作れず、`wasm32-wasip1-threads` では、共有メモリと `wasi` の `thread-spawn` を
//! 用意した場所でだけ作れる。安定版の Rust では `target_feature = "atomics"` を cfg で見られないので、
//! 初めの 1 回だけ実際に作って確かめる。作れなければ 1 スレッドで動き、結果は同じになる。
//!
//! 主スレッドの tid とスレッド一覧のつながりは、wasi-libc（Rust 1.100 からの wasi-sdk 34）が、pthread の
//! 関数を初めて使うときに自分で整える。cdylib には `crt1-reactor` の `_initialize` が付くので、読み込む側が
//! 主のインスタンスで 1 度だけ呼び、コンストラクターを動かす（スレッドのインスタンスでは呼ばない）。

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
