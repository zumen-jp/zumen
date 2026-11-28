"""ブラウザー内の Pyodide から @zumen-jp/zumen（wasm）を呼ぶ純 Python アダプター。

Pyodide はブラウザーの WebAssembly 上で動くため、ネイティブ共有ライブラリを読む `ctypes.CDLL` ではなく、
JavaScript 側の `@zumen-jp/zumen`（`zumen_abi1.wasm` および分割 wasm）または `WebAssembly.Instance` を橋渡しする。
取得したシーン blob は、ネイティブ版と同じ純 Python の `read_scene`・`read_scene3d` でそのまま読める。
"""

from __future__ import annotations

import json
import os
import struct
from typing import Any, BinaryIO, Callable, Mapping, Optional, Union

from . import ZumenError
from .constants import ABI_VERSION, STATUS

__all__ = [
    "PyodideSession",
    "PyodideZumen",
    "load_wasm",
    "wrap_js",
]

BytesLike = Union[str, bytes, bytearray, memoryview, None]
RangeSource = Union[str, "os.PathLike[str]", BinaryIO, Callable[[int, int], bytes]]

_HEAD = 64 * 1024
_ROUNDS = 64
_STATUS_CODES = {name: code for code, name in STATUS.items()}
_REQUIRED_WASM_EXPORTS = (
    "zm_abi_version",
    "zm_alloc",
    "zm_dealloc",
    "zm_session_new",
    "zm_push",
    "zm_call",
    "zm_take",
    "zm_cancel",
    "zm_session_close",
    "zm_free",
)


def _to_bytes(value: BytesLike) -> bytes:
    if value is None:
        return b""
    if isinstance(value, str):
        return value.encode("utf-8")
    if isinstance(value, bytes):
        return value
    if isinstance(value, (bytearray, memoryview)):
        return bytes(value)
    raise TypeError("バイト列か文字列を渡す")


def _dumps(value: Any) -> bytes:
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode("utf-8")


def _from_js_bytes(value: Any) -> Optional[bytes]:
    if value is None:
        return None
    if isinstance(value, bytes):
        return value
    if isinstance(value, (bytearray, memoryview)):
        return bytes(value)
    if hasattr(value, "to_bytes"):
        return bytes(value.to_bytes())
    if hasattr(value, "to_py"):
        converted = value.to_py()
        if converted is None:
            return None
        return bytes(converted)
    return bytes(value)


def _to_js_bytes(data: bytes) -> Any:
    try:
        import js  # type: ignore[import-not-found]
        from pyodide.ffi import to_js  # type: ignore[import-not-found]
    except ImportError:
        return data
    view = to_js(data)
    if hasattr(js, "Uint8Array"):
        return js.Uint8Array.new(view)
    return view


def _convert_js_error(exc: BaseException, fallback_operation: str) -> ZumenError:
    js_err = getattr(exc, "js_error", exc)
    code = getattr(js_err, "code", None)
    status = getattr(js_err, "status", None)
    operation = getattr(js_err, "operation", None)
    # @zumen-jp/zumen の ZumenError は応答 JSON バイト列を `bytes` に持つ（互換用に `data` も参照）
    raw_data = getattr(js_err, "bytes", None)
    if raw_data is None:
        raw_data = getattr(js_err, "data", None)
    if code is None and isinstance(status, str) and status in _STATUS_CODES:
        code = _STATUS_CODES[status]
    if isinstance(code, int):
        op_name = operation if isinstance(operation, str) and operation else fallback_operation
        return ZumenError(op_name, code, _from_js_bytes(raw_data))
    raise exc


class _RawWasmCore:
    """@zumen-jp/zumen を介さず WebAssembly.Instance を直接呼ぶ最小コア（wasm32 ABI 1）。"""

    def __init__(self, instance: Any) -> None:
        exports = instance.exports
        missing = [name for name in _REQUIRED_WASM_EXPORTS if not callable(getattr(exports, name, None))]
        memory = getattr(exports, "memory", None)
        if missing or memory is None:
            raise OSError(f"zumen の wasm モジュールでない（ないエクスポート: {', '.join(missing) or 'memory'}）")
        self.exports = exports
        self.memory = memory
        self.failure: Optional[BaseException] = None
        version = int(self.invoke("zm_abi_version"))
        if version != ABI_VERSION:
            raise OSError(f"ABI のメジャーバージョンが {version}（このラッパーは {ABI_VERSION}）")
        plugin_init = getattr(exports, "zm_plugin_init", None)
        if callable(plugin_init):
            self.invoke("zm_plugin_init")

    def invoke(self, name: str, *args: Any) -> Any:
        if self.failure is not None:
            raise ZumenError(name, _STATUS_CODES["panicked"], None) from self.failure
        try:
            return getattr(self.exports, name)(*args)
        except BaseException as exc:
            self.failure = exc
            raise ZumenError(name, _STATUS_CODES["panicked"], None) from exc

    def tidy(self, name: str, *args: Any) -> None:
        if self.failure is None:
            self.invoke(name, *args)

    def _read_mem(self, ptr: int, length: int) -> bytes:
        if length == 0:
            return b""
        buf = self.memory.buffer
        if isinstance(buf, (bytearray, memoryview, bytes)):
            return bytes(buf[ptr : ptr + length])
        import js  # type: ignore[import-not-found]

        return _from_js_bytes(js.Uint8Array.new(buf, ptr, length)) or b""

    def _write_mem(self, ptr: int, data: bytes) -> None:
        if not data:
            return
        buf = self.memory.buffer
        if isinstance(buf, bytearray):
            buf[ptr : ptr + len(data)] = data
            return
        if isinstance(buf, memoryview):
            buf[ptr : ptr + len(data)] = data
            return
        import js  # type: ignore[import-not-found]

        js.Uint8Array.new(buf, ptr, len(data)).set(_to_js_bytes(data))

    def _with_bytes(self, data: bytes, fn: Callable[[int, int], Any]) -> Any:
        ptr = 0 if not data else int(self.invoke("zm_alloc", len(data))) & 0xFFFFFFFF
        if data:
            self._write_mem(ptr, data)
        try:
            return fn(ptr, len(data))
        finally:
            if data:
                self.tidy("zm_dealloc", ptr, len(data))

    def _with_buf(self, fn: Callable[[int], int]) -> tuple[int, Optional[bytes]]:
        buf_ptr = int(self.invoke("zm_alloc", 8)) & 0xFFFFFFFF
        self._write_mem(buf_ptr, b"\x00" * 8)
        try:
            code = int(fn(buf_ptr))
            ptr, length = struct.unpack("<II", self._read_mem(buf_ptr, 8))
            data: Optional[bytes]
            if ptr == 0:
                data = b"" if code == 0 else None
            else:
                data = self._read_mem(ptr, length)
            self.invoke("zm_free", buf_ptr)
            return code, data
        finally:
            self.tidy("zm_dealloc", buf_ptr, 8)

    def _with_out(self, fn: Callable[[int], int]) -> tuple[int, int]:
        out_ptr = int(self.invoke("zm_alloc", 4)) & 0xFFFFFFFF
        self._write_mem(out_ptr, b"\x00" * 4)
        try:
            code = int(fn(out_ptr))
            (value,) = struct.unpack("<I", self._read_mem(out_ptr, 4))
            return code, value
        finally:
            self.tidy("zm_dealloc", out_ptr, 4)


class _RawWasmSessionBackend:
    def __init__(self, core: _RawWasmCore, handle: int) -> None:
        self._core = core
        self._handle = handle

    @property
    def closed(self) -> bool:
        return self._handle == 0

    def push(self, name: bytes, data: bytes) -> None:
        code = int(
            self._core._with_bytes(
                name,
                lambda n_ptr, n_len: self._core._with_bytes(
                    data,
                    lambda d_ptr, d_len: self._core.invoke("zm_push", self._handle, n_ptr, n_len, d_ptr, d_len),
                ),
            )
        )
        if code != 0:
            raise ZumenError("zm_push", code, None)

    def callBytes(self, request: bytes) -> bytes:
        code, data = self._core._with_bytes(
            request,
            lambda ptr, length: self._core._with_buf(lambda buf: self._core.invoke("zm_call", self._handle, ptr, length, buf)),
        )
        if code != 0:
            raise ZumenError("zm_call", code, data)
        return data or b""

    def take(self, blob: int) -> bytes:
        code, data = self._core._with_buf(lambda buf: self._core.invoke("zm_take", self._handle, int(blob) & 0xFFFFFFFF, buf))
        if code != 0:
            raise ZumenError("zm_take", code, None)
        return data or b""

    def cancel(self) -> None:
        self._core.tidy("zm_cancel", self._handle)

    def close(self) -> None:
        self._core.tidy("zm_session_close", self._handle)
        self._handle = 0


class _RawWasmZumenBackend:
    def __init__(self, instance: Any) -> None:
        self._core = _RawWasmCore(instance)

    @property
    def broken(self) -> bool:
        return self._core.failure is not None

    def abiVersion(self) -> int:
        return int(self._core.invoke("zm_abi_version"))

    def open(self, options: bytes = b"") -> _RawWasmSessionBackend:
        code, handle = self._core._with_bytes(
            options,
            lambda ptr, length: self._core._with_out(lambda out: self._core.invoke("zm_session_new", ptr, length, out)),
        )
        if code != 0:
            raise ZumenError("zm_session_new", code, None)
        return _RawWasmSessionBackend(self._core, handle)


class PyodideSession:
    """JS 側（@zumen-jp/zumen）または wasm インスタンスのセッションをネイティブ版と同じ形で包む。"""

    def __init__(self, backend: Any, *, raw: bool = False) -> None:
        self._backend = backend
        self._raw = raw
        self._closed = False

    @property
    def closed(self) -> bool:
        if self._closed:
            return True
        return bool(getattr(self._backend, "closed", False))

    def push(self, name: BytesLike, data: BytesLike) -> None:
        name_bytes = _to_bytes(name)
        data_bytes = _to_bytes(data)
        try:
            if self._raw:
                self._backend.push(name_bytes, data_bytes)
            else:
                self._backend.push(_to_js_bytes(name_bytes), _to_js_bytes(data_bytes))
        except ZumenError:
            raise
        except BaseException as exc:
            raise _convert_js_error(exc, "zm_push") from exc

    def call_bytes(self, request: BytesLike) -> bytes:
        req_bytes = _to_bytes(request)
        try:
            if self._raw:
                return self._backend.callBytes(req_bytes)
            result = self._backend.callBytes(_to_js_bytes(req_bytes))
            return _from_js_bytes(result) or b""
        except ZumenError:
            raise
        except BaseException as exc:
            raise _convert_js_error(exc, "zm_call") from exc

    def call(self, request: Mapping[str, Any]) -> Any:
        return json.loads(self.call_bytes(_dumps(request)))

    def take(self, blob: int) -> bytes:
        try:
            if self._raw:
                return self._backend.take(int(blob))
            result = self._backend.take(int(blob))
            return _from_js_bytes(result) or b""
        except ZumenError:
            raise
        except BaseException as exc:
            raise _convert_js_error(exc, "zm_take") from exc

    def open_ranged(
        self,
        request: Mapping[str, Any],
        source: RangeSource,
        head: int = _HEAD,
        size: Optional[int] = None,
    ) -> Any:
        """入力の範囲を読みながら open する（ネイティブ版 Session.open_ranged と同じ規則）。"""
        name = request.get("input")
        if not isinstance(name, str):
            raise TypeError("request には input を書いた open の要求を渡す")
        if not isinstance(head, int) or head <= 0:
            raise ValueError("head は正の整数")
        if isinstance(source, (str, os.PathLike)):
            with open(source, "rb") as file:
                return self.open_ranged(request, file, head, size)
        if callable(source):
            read = source
        elif hasattr(source, "seek") and hasattr(source, "read"):
            file = source

            def read(start: int, end: int) -> bytes:
                file.seek(start)
                return file.read(end - start)

            if size is None:
                size = file.seek(0, os.SEEK_END)
        else:
            raise TypeError("source にはパス・バイナリのファイル・(start, end) を読む関数を渡す")
        if size is not None and (not isinstance(size, int) or size < 0):
            raise ValueError("size は 0 以上の整数")
        budget = request.get("budget") or {}
        limit = budget.get("input_bytes")
        limit = limit if isinstance(limit, int) and not isinstance(limit, bool) else None
        call = dict(request, op="open")
        if size is not None:
            call["size"] = size
        pushed: list[str] = []
        try:
            self.push(name, read(0, head if size is None else min(head, size)))
            pushed.append(name)
            previous = None
            for round_ in range(_ROUNDS + 1):
                response = self.call(call)
                result = response.get("result") or {}
                done = [r["input"] for r in result.get("done") or []]
                if done:
                    self.call({"v": 1, "op": "close", "inputs": done})
                    pushed = [n for n in pushed if n not in done]
                needs = result.get("needs") or []
                if not needs:
                    pushed.remove(name)
                    return response
                if needs == previous or round_ >= _ROUNDS:
                    raise RuntimeError("open が同じ範囲を求め続ける")
                previous = needs
                total = 0
                for r in needs:
                    start, end = r.get("start"), r.get("end")
                    if not (isinstance(start, int) and isinstance(end, int) and 0 <= start <= end) or (
                        size is not None and end > size
                    ):
                        raise ValueError("open の needs の範囲が入力の外")
                    total += end - start
                if limit is not None and total > limit:
                    raise ValueError("needs の範囲の合計が予算の input_bytes を超える")
                for r in needs:
                    part = _to_bytes(read(r["start"], r["end"]))
                    if len(part) != r["end"] - r["start"]:
                        raise ValueError("読み口が求めた長さを返さない")
                    self.push(r["input"], part)
                    pushed.append(r["input"])
            raise RuntimeError("open が同じ範囲を求め続ける")
        except BaseException:
            if pushed and not self.closed:
                try:
                    self.call({"v": 1, "op": "close", "inputs": pushed})
                except Exception:
                    pass
            raise

    def cancel(self) -> None:
        self._backend.cancel()

    def close(self) -> None:
        if not self._closed:
            self._closed = True
            self._backend.close()

    def __enter__(self) -> PyodideSession:
        return self

    def __exit__(self, *_: object) -> None:
        self.close()


class PyodideZumen:
    """読み込んだ wasm モジュール（@zumen-jp/zumen または WebAssembly.Instance）。"""

    def __init__(self, backend: Any, *, raw: bool = False) -> None:
        self._backend = backend
        self._raw = raw
        version = self.abi_version()
        if version != ABI_VERSION:
            raise OSError(f"ABI のメジャーバージョンが {version}（このラッパーは {ABI_VERSION}）")

    @property
    def broken(self) -> bool:
        return bool(getattr(self._backend, "broken", False))

    def abi_version(self) -> int:
        if hasattr(self._backend, "abiVersion"):
            return int(self._backend.abiVersion())
        return int(self._backend.abi_version())

    def open(self, options: Union[Mapping[str, Any], BytesLike] = None) -> PyodideSession:
        try:
            if options is None:
                session = self._backend.open()
            else:
                data = _dumps(options) if isinstance(options, Mapping) else _to_bytes(options)
                session = self._backend.open(data if self._raw else _to_js_bytes(data))
            return PyodideSession(session, raw=self._raw)
        except ZumenError:
            raise
        except BaseException as exc:
            raise _convert_js_error(exc, "zm_session_new") from exc


def wrap_js(js_zumen: Any) -> PyodideZumen:
    """@zumen-jp/zumen の `load(...)` が返した JS `Zumen` オブジェクトを包む。"""
    if hasattr(js_zumen, "exports"):
        return PyodideZumen(_RawWasmZumenBackend(js_zumen), raw=True)
    if not (hasattr(js_zumen, "open") and (hasattr(js_zumen, "abiVersion") or hasattr(js_zumen, "abi_version"))):
        raise TypeError("@zumen-jp/zumen の Zumen または WebAssembly.Instance を渡す")
    return PyodideZumen(js_zumen, raw=False)


async def load_wasm(source: Any, *, js_module: Any = None) -> PyodideZumen:
    """@zumen-jp/zumen または WebAssembly API から wasm を非同期に読み込む。

    - `js_module` に `@zumen-jp/zumen`（または `pyodide.registerJsModule("zumen_js", ...)`）を渡すと、
      `js_module.load(...)` に委譲して `PyodideZumen` を返す。
    - `js_module` が未指定で Pyodide の `js.WebAssembly` が使える環境では、`source`（URL 文字列・
      `Response`・`bytes`・`WebAssembly.Module`）から直接インスタンス化する。
    """
    if js_module is None:
        try:
            import zumen_js as registered  # type: ignore[import-not-found]

            js_module = registered
        except ImportError:
            js_module = None

    if js_module is not None:
        payload = source
        if isinstance(source, str):
            import js  # type: ignore[import-not-found]

            payload = await js.fetch(source)
        elif isinstance(source, (bytes, bytearray, memoryview)):
            payload = _to_js_bytes(_to_bytes(source))
        loaded = await js_module.load(payload)
        return wrap_js(loaded)

    import js  # type: ignore[import-not-found]

    payload = source
    if isinstance(payload, str):
        response = await js.fetch(payload)
        if not response.ok:
            raise OSError(f"wasm のモジュールを取得できない（{response.status}）")
        payload = await response.arrayBuffer()
    elif hasattr(payload, "arrayBuffer") and hasattr(payload, "ok"):
        if not payload.ok:
            raise OSError(f"wasm のモジュールを取得できない（{payload.status}）")
        payload = await payload.arrayBuffer()
    elif isinstance(payload, (bytes, bytearray, memoryview)):
        payload = _to_js_bytes(_to_bytes(payload))

    instantiated = await js.WebAssembly.instantiate(payload, {})
    instance = getattr(instantiated, "instance", instantiated)
    return PyodideZumen(_RawWasmZumenBackend(instance), raw=True)
