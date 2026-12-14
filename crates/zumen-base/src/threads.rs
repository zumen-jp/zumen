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
            #[cfg(target_os = "wasi")]
            init_main_thread();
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

/// wasi-libc の主スレッドの pthread の情報を、まだ整っていなければ整える
///
/// wasi-libc は、`_start`（crt1-command）か `_initialize`（crt1-reactor）の中の `__wasi_init_tp` で、
/// 主スレッドの tid とスレッド一覧のつながりを整える。cdylib にはどちらもないので、整わないまま
/// tid が 0 になる。すると、主スレッドはスレッド一覧のロックを取ったつもりで取らず、スレッドを
/// 作るのと終わるのが重なると一覧が壊れる。壊れると、終わるスレッドが自分しかいないとみて
/// `exit` を呼び、join が戻らなくなる。
///
/// 整ったかどうかは、pthread の先頭の `self` フィールドで見る。`__wasi_init_tp` と `pthread_create` が
/// 自分を指すように書くので、0 のときだけ整っていない。最初のスレッドを作る前に、主スレッドで呼ぶ。
#[cfg(all(target_arch = "wasm32", target_os = "wasi"))]
#[allow(unsafe_code)] // wasi-libc の関数を呼び、pthread の先頭の 1 語を読むだけ
fn init_main_thread() {
    unsafe extern "C" {
        fn pthread_self() -> *const *const u8;
        fn __wasi_init_tp();
    }
    // SAFETY: pthread_self は、呼んだスレッドの TLS にある pthread を指し、先頭は `self` フィールド
    unsafe {
        if (*pthread_self()).is_null() {
            __wasi_init_tp();
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn native_can_spawn() {
        assert_eq!(super::can_spawn(), !cfg!(target_arch = "wasm32"));
    }
}
