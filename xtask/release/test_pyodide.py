"""Pyodide 用純 Python wheel 生成・検証と zumen.pyodide アダプターの単体テスト。"""

import asyncio
import json
import struct
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from types import SimpleNamespace

import licenses
import package
import pyodide

sys.path.insert(0, str(licenses.ROOT / "bindings" / "python"))
from zumen import ABI_VERSION, ZumenError  # noqa: E402
from zumen.pyodide import load_wasm, wrap_js  # noqa: E402


class FakeJsBytes:
    def __init__(self, data: bytes) -> None:
        self._data = data

    def to_py(self) -> memoryview:
        return memoryview(self._data)


class FakeJsError(Exception):
    def __init__(self, operation: str, code: int, status: str, data: bytes | None) -> None:
        super().__init__(f"{operation}: {status}")
        self.operation = operation
        self.code = code
        self.status = status
        self.bytes = FakeJsBytes(data) if data is not None else None


class FakeJsSession:
    def __init__(self) -> None:
        self.closed = False
        self.pushed: dict[str, bytes] = {}
        self.cancelled = False
        self.ranged_calls = 0

    def push(self, name, data) -> None:
        key = bytes(name).decode("utf-8")
        self.pushed[key] = self.pushed.get(key, b"") + bytes(data)

    def callBytes(self, req):
        obj = json.loads(bytes(req).decode("utf-8"))
        op = obj["op"]
        if op == "capabilities":
            return FakeJsBytes(json.dumps({"v": 1, "result": {"abi": 1}}).encode("utf-8"))
        if op == "open" and obj.get("input") == "missing.dxf":
            err_body = json.dumps({"v": 1, "diagnostics": [{"code": "input.missing"}]}).encode("utf-8")
            raise FakeJsError("zm_call", 1, "failed", err_body)
        if op == "open" and obj.get("input") == "cloud.las":
            self.ranged_calls += 1
            if self.ranged_calls == 1:
                return FakeJsBytes(
                    json.dumps({
                        "v": 1,
                        "result": {"needs": [{"input": "part1", "start": 4, "end": 8}]},
                    }).encode("utf-8")
                )
            return FakeJsBytes(
                json.dumps({
                    "v": 1,
                    "result": {"doc": "cloud.las", "done": [{"input": "part1"}]},
                }).encode("utf-8")
            )
        if op == "close":
            for name in obj.get("inputs", []):
                self.pushed.pop(name, None)
            return FakeJsBytes(b'{"v":1,"result":{}}')
        raise AssertionError(f"unexpected op: {op}")

    def take(self, blob: int):
        if blob != 0:
            raise FakeJsError("zm_take", 2, "invalid", None)
        return FakeJsBytes(b"ZMSC_PAYLOAD")

    def cancel(self) -> None:
        self.cancelled = True

    def close(self) -> None:
        self.closed = True


class FakeJsZumen:
    def __init__(self, abi: int = ABI_VERSION) -> None:
        self._abi = abi
        self.broken = False
        self.last_options = None

    def abiVersion(self) -> int:
        return self._abi

    def open(self, options=None) -> FakeJsSession:
        self.last_options = options
        return FakeJsSession()


class FakeRawWasmInstance:
    """wasm32 ABI 1 の線形メモリとエクスポート関数を模擬する。"""

    def __init__(self, *, trap_on_call: bool = False) -> None:
        self._mem = bytearray(65536)
        self._next = 64
        self._trap = trap_on_call
        self._inputs: dict[str, bytes] = {}
        self._closed = False
        self.exports = SimpleNamespace(
            memory=SimpleNamespace(buffer=self._mem),
            zm_abi_version=lambda: ABI_VERSION,
            zm_alloc=self._alloc,
            zm_dealloc=lambda ptr, length: None,
            zm_session_new=self._session_new,
            zm_push=self._push,
            zm_call=self._call,
            zm_take=self._take,
            zm_cancel=lambda handle: None,
            zm_session_close=self._session_close,
            zm_free=lambda buf_ptr: None,
        )

    def _alloc(self, size: int) -> int:
        ptr = self._next
        self._next += max(size, 8)
        return ptr

    def _write_buf(self, buf_ptr: int, payload: bytes) -> None:
        data_ptr = self._alloc(len(payload))
        self._mem[data_ptr : data_ptr + len(payload)] = payload
        struct.pack_into("<II", self._mem, buf_ptr, data_ptr, len(payload))

    def _session_new(self, ptr: int, length: int, out_ptr: int) -> int:
        struct.pack_into("<I", self._mem, out_ptr, 7)
        return 0

    def _push(self, handle: int, n_ptr: int, n_len: int, d_ptr: int, d_len: int) -> int:
        if handle != 7:
            return 2
        name = bytes(self._mem[n_ptr : n_ptr + n_len]).decode("utf-8")
        data = bytes(self._mem[d_ptr : d_ptr + d_len])
        self._inputs[name] = self._inputs.get(name, b"") + data
        return 0

    def _call(self, handle: int, ptr: int, length: int, buf_ptr: int) -> int:
        if self._trap:
            raise RuntimeError("wasm trap: unreachable")
        if handle != 7 or self._closed:
            return 2
        req = json.loads(bytes(self._mem[ptr : ptr + length]).decode("utf-8"))
        resp = json.dumps({"v": 1, "result": {"echo": req["op"], "inputs": sorted(self._inputs)}}).encode("utf-8")
        self._write_buf(buf_ptr, resp)
        return 0

    def _take(self, handle: int, blob: int, buf_ptr: int) -> int:
        if handle != 7 or blob != 0:
            return 2
        self._write_buf(buf_ptr, b"BLOB0")
        return 0

    def _session_close(self, handle: int) -> None:
        if handle == 7:
            self._closed = True


class PyodideTests(unittest.TestCase):
    def test_wheel_build_is_deterministic_and_pure_python(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            first = pyodide.build_wheel(root / "a", version=package.VERSION)
            second = pyodide.build_wheel(root / "b", version=package.VERSION)
            self.assertEqual(first.read_bytes(), second.read_bytes())
            info = pyodide.verify_wheel(first, expected_version=package.VERSION)
            self.assertEqual(info["tag"], "py3-none-any")
            with zipfile.ZipFile(first) as archive:
                names = set(archive.namelist())
                self.assertIn("zumen/pyodide.py", names)
                self.assertIn("zumen/scene.py", names)
                self.assertFalse(any(n.startswith("zumen/_native/") for n in names))

    def test_verify_wheel_rejects_native_binary_and_tampered_record(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            wheel = pyodide.build_wheel(root / "out", version=package.VERSION)
            with zipfile.ZipFile(wheel) as src:
                entries = {name: src.read(name) for name in src.namelist()}

            # ネイティブ共有ライブラリの混入を拒む
            native_wheel = root / wheel.name
            with zipfile.ZipFile(native_wheel, "w") as dst:
                for name, data in entries.items():
                    dst.writestr(name, data)
                dst.writestr("zumen/_native/libzumen_abi1.so", b"bad")
            with self.assertRaisesRegex(ValueError, "ネイティブ"):
                pyodide.verify_wheel(native_wheel, expected_version=package.VERSION)

            # RECORD の改ざんを拒む
            bad_record_wheel = root / "tampered" / wheel.name
            bad_record_wheel.parent.mkdir()
            tampered = dict(entries)
            tampered["zumen/pyodide.py"] += b"# tampered\n"
            with zipfile.ZipFile(bad_record_wheel, "w") as dst:
                for name, data in tampered.items():
                    dst.writestr(name, data)
            with self.assertRaisesRegex(ValueError, "RECORD"):
                pyodide.verify_wheel(bad_record_wheel, expected_version=package.VERSION)

    def test_wrap_js_adapter_handles_calls_errors_and_open_ranged(self):
        fake = FakeJsZumen()
        z = wrap_js(fake)
        self.assertEqual(z.abi_version(), ABI_VERSION)
        self.assertFalse(z.broken)
        with z.open({"v": 1}) as session:
            self.assertEqual(session.call({"v": 1, "op": "capabilities"})["result"]["abi"], 1)
            self.assertEqual(session.take(0), b"ZMSC_PAYLOAD")
            with self.assertRaises(ZumenError) as ctx:
                session.call({"v": 1, "op": "open", "input": "missing.dxf"})
            self.assertEqual(ctx.exception.status, "failed")
            self.assertEqual(ctx.exception.response["diagnostics"][0]["code"], "input.missing")

            raw = b"0123456789abcdef"
            ranged = session.open_ranged(
                {"v": 1, "input": "cloud.las", "budget": {"input_bytes": 16}},
                lambda start, end: raw[start:end],
                head=4,
                size=len(raw),
            )
            self.assertEqual(ranged["result"]["doc"], "cloud.las")
            session.cancel()
        self.assertTrue(session.closed)

        with self.assertRaisesRegex(OSError, "ABI"):
            wrap_js(FakeJsZumen(abi=99))

    def test_raw_wasm_instance_and_trap_handling(self):
        z = wrap_js(FakeRawWasmInstance())
        self.assertEqual(z.abi_version(), ABI_VERSION)
        with z.open() as session:
            session.push("a.dxf", b"DXF")
            resp = session.call({"v": 1, "op": "capabilities"})
            self.assertEqual(resp["result"]["inputs"], ["a.dxf"])
            self.assertEqual(session.take(0), b"BLOB0")

        trapping = wrap_js(FakeRawWasmInstance(trap_on_call=True))
        with trapping.open() as session:
            with self.assertRaises(ZumenError) as ctx:
                session.call({"v": 1, "op": "capabilities"})
            self.assertEqual(ctx.exception.status, "panicked")
            self.assertTrue(trapping.broken)

    def test_load_wasm_delegates_to_js_module(self):
        received = []

        class FakeModule:
            async def load(self, payload):
                received.append(payload)
                return FakeJsZumen()

        loaded = asyncio.run(load_wasm(b"\x00asm", js_module=FakeModule()))
        self.assertEqual(loaded.abi_version(), ABI_VERSION)
        self.assertEqual(received, [b"\x00asm"])


if __name__ == "__main__":
    unittest.main()
