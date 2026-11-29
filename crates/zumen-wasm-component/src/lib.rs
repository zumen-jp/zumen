//! zumen の API を WebAssembly Component Model（`wit/zumen.wit`）として公開する試作実装（決定 0011・#948）。
//!
//! 既存の [`zumen_abi1::Session`] をそのまま包み、コアモジュール（`zumen_abi1.wasm`）およびネイティブと同じ
//! メッセージ・状態コード・決定性契約を WIT の `zumen:abi/boundary@1.0.0` インターフェースへ写す。
//! WASI などの外部 import を一切持たない。

#![cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        dead_code,
        reason = "WIT のエクスポートは wasm32 向けのみ生成し、ネイティブの cdylib リンカーへ非 ASCII 記号を含む wasm シンボル名を出さない"
    )
)]

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError, TryLockError};

use zumen_abi1::Session as CoreSession;
use zumen_abi1::abi::{ABI_VERSION, Status as CoreStatus};
use zumen_base::CancelToken;

/// `wit/zumen.wit` から `wit-bindgen` が生成する Canonical ABI の接着層。
/// マクロが生成する FFI の `unsafe` とスタイル警告だけをこのモジュールに閉じ込める。
mod bindings {
    #![allow(
        unsafe_code,
        missing_docs,
        clippy::all,
        clippy::pedantic,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::string_slice
    )]

    wit_bindgen::generate!({
        path: "../../wit",
        world: "zumen",
        generate_all,
    });
}

use bindings::exports::zumen::abi::boundary::{Guest, GuestSession, Reply, Session, Status};

fn map_status(status: CoreStatus) -> Status {
    match status {
        CoreStatus::Ok => Status::Ok,
        CoreStatus::Failed => Status::Failed,
        CoreStatus::Invalid => Status::Invalid,
        CoreStatus::Busy => Status::Busy,
        CoreStatus::Panicked => Status::Panicked,
        _ => Status::Failed,
    }
}

/// WIT の `resource session` の実装。
struct SessionResource {
    session: Mutex<Option<CoreSession>>,
    running: Mutex<Option<CancelToken>>,
    panicked: AtomicBool,
}

impl SessionResource {
    fn from_core(session: CoreSession) -> Self {
        Self {
            session: Mutex::new(Some(session)),
            running: Mutex::new(None),
            panicked: AtomicBool::new(false),
        }
    }

    fn with_session<T>(&self, f: impl FnOnce(&mut CoreSession) -> T) -> Result<T, Status> {
        if self.panicked.load(Ordering::Acquire) {
            return Err(Status::Panicked);
        }
        let mut guard = match self.session.try_lock() {
            Ok(guard) => guard,
            Err(TryLockError::WouldBlock) => return Err(Status::Busy),
            Err(TryLockError::Poisoned(_)) => return Err(Status::Panicked),
        };
        let Some(session) = guard.as_mut() else {
            return Err(Status::Invalid);
        };
        match catch_unwind(AssertUnwindSafe(|| f(session))) {
            Ok(value) => Ok(value),
            Err(_) => {
                self.panicked.store(true, Ordering::Release);
                Err(Status::Panicked)
            }
        }
    }

    fn set_running(&self, token: Option<CancelToken>) {
        *self.running.lock().unwrap_or_else(PoisonError::into_inner) = token;
    }

    fn cancel_running(&self) {
        if let Some(token) = &*self.running.lock().unwrap_or_else(PoisonError::into_inner) {
            token.cancel();
        }
    }
}

impl GuestSession for SessionResource {
    fn new(options: Vec<u8>) -> Result<Session, Status> {
        match catch_unwind(AssertUnwindSafe(|| CoreSession::new(&options))) {
            Ok(Ok(session)) => Ok(Session::new(Self::from_core(session))),
            Ok(Err(status)) => Err(map_status(status)),
            Err(_) => Err(Status::Panicked),
        }
    }

    fn push(&self, name: Vec<u8>, data: Vec<u8>) -> Status {
        match self.with_session(|session| session.push(&name, &data)) {
            Ok(Ok(())) => Status::Ok,
            Ok(Err(status)) => map_status(status),
            Err(status) => status,
        }
    }

    fn call(&self, request: Vec<u8>) -> Reply {
        let outcome = self.with_session(|session| {
            let cancel = CancelToken::new();
            self.set_running(Some(cancel.clone()));
            let reply = session.call(&request, &cancel);
            self.set_running(None);
            reply
        });
        match outcome {
            Ok(reply) => Reply {
                status: map_status(reply.status),
                data: Some(reply.response),
            },
            Err(Status::Panicked) => Reply {
                status: Status::Panicked,
                data: Some(CoreSession::panic_response()),
            },
            Err(status) => Reply { status, data: None },
        }
    }

    fn take(&self, blob: u32) -> Reply {
        match self.with_session(|session| session.take(blob)) {
            Ok(Some(bytes)) => Reply {
                status: Status::Ok,
                data: Some(bytes),
            },
            Ok(None) => Reply {
                status: Status::Invalid,
                data: None,
            },
            Err(status) => Reply { status, data: None },
        }
    }

    fn cancel(&self) {
        self.cancel_running();
    }

    fn close(&self) {
        if let Ok(mut guard) = self.session.try_lock() {
            *guard = None;
        }
    }
}

/// `world zumen` のエクスポート実装。
struct Component;

impl Guest for Component {
    type Session = SessionResource;

    fn abi_version() -> u32 {
        ABI_VERSION
    }
}

#[cfg(target_arch = "wasm32")]
mod export_bridge {
    #![allow(
        unsafe_code,
        missing_docs,
        clippy::all,
        clippy::pedantic,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::string_slice
    )]

    use super::{Component, bindings};

    bindings::export!(Component with_types_in bindings);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_version_matches_core_constant() {
        assert_eq!(Component::abi_version(), ABI_VERSION);
    }

    #[test]
    fn session_resource_calls_capabilities_and_handles_close() {
        let resource = SessionResource::from_core(CoreSession::new(&[]).unwrap());
        let reply = resource.call(br#"{"v":1,"op":"capabilities"}"#.to_vec());
        assert_eq!(reply.status, Status::Ok);
        let body = String::from_utf8(reply.data.unwrap()).unwrap();
        assert!(body.contains(r#""abi":1"#));

        assert_eq!(resource.take(0).status, Status::Invalid);
        assert_eq!(resource.push(b"../bad".to_vec(), vec![]), Status::Invalid);
        assert_eq!(
            resource.push(b"a.dxf".to_vec(), b"0\nEOF\n".to_vec()),
            Status::Ok
        );

        resource.cancel();
        resource.close();
        let closed = resource.call(br#"{"v":1,"op":"capabilities"}"#.to_vec());
        assert_eq!(closed.status, Status::Invalid);
        assert!(closed.data.is_none());
    }
}
