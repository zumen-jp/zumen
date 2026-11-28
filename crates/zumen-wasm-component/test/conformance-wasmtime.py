"""WebAssembly Component（wit/zumen.wit）を Wasmtime（wasmtime-py）で検証する適合テスト（#948）。

使い方: python crates/zumen-wasm-component/test/conformance-wasmtime.py <zumen_wasm_component.component.wasm>

bindings/conformance/cases/*.json を Component の Session リソース経由で流し、
import が 0 件であることと、すべての状態・応答・ハッシュが bindings/conformance/hashes.txt と一致することを確かめる。
"""

from __future__ import annotations

import hashlib
import json
import re
import sys
from pathlib import Path
from typing import Any, List, Optional, Tuple

from wasmtime import Config, Engine, Store
from wasmtime.component import Component, Linker, ResourceAny

HERE = Path(__file__).resolve().parent
REPOSITORY = HERE.parent.parent.parent
CONFORMANCE = REPOSITORY / "bindings" / "conformance"

INTERFACE_NAME = "zumen:abi/boundary@1.0.0"
ACTIONS = ["session", "push", "call", "call_text", "call_hex", "take"]
_MISSING = object()


def decode_hex(text: str) -> bytes:
    digits = re.sub(r"\s+", "", text)
    if not re.fullmatch(r"([0-9a-fA-F]{2})*", digits):
        raise ValueError(f"16 進として読めない: {text}")
    return bytes.fromhex(digits)


def pointer(value: Any, path: str) -> Any:
    if path == "":
        return value
    current = value
    for raw in path[1:].split("/"):
        token = raw.replace("~1", "/").replace("~0", "~")
        if isinstance(current, list):
            if not re.fullmatch(r"0|[1-9][0-9]*", token) or int(token) >= len(current):
                return _MISSING
            current = current[int(token)]
        elif isinstance(current, dict) and token in current:
            current = current[token]
        else:
            return _MISSING
    return current


def same(a: Any, b: Any) -> bool:
    if isinstance(a, bool) or isinstance(b, bool):
        return isinstance(a, bool) and isinstance(b, bool) and a == b
    if isinstance(a, list) or isinstance(b, list):
        return isinstance(a, list) and isinstance(b, list) and len(a) == len(b) and all(same(x, y) for x, y in zip(a, b))
    if isinstance(a, dict) or isinstance(b, dict):
        return isinstance(a, dict) and isinstance(b, dict) and a.keys() == b.keys() and all(same(a[k], b[k]) for k in a)
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return a == b
    return type(a) is type(b) and a == b


def dumps(value: Any) -> bytes:
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode("utf-8")


def bytes_of(step_input: Any, value_key: str, text_key: str) -> bytes:
    if step_input is None:
        return b""
    if value_key in step_input:
        return dumps(step_input[value_key])
    if text_key in step_input:
        return step_input[text_key].encode("utf-8")
    return b""


def read_sample(file: str) -> bytes:
    parts = file.split("/")
    if parts[0] != "samples" or len(parts) < 2 or any(p in ("", ".", "..") or "\\" in p for p in parts[1:]):
        raise ValueError(f"push の file は samples/ の中のファイルにする: {file}")
    return REPOSITORY.joinpath(*parts).read_bytes()


def push_of(step_input: Any) -> Tuple[bytes, bytes]:
    name = decode_hex(step_input["name_hex"]) if "name_hex" in step_input else step_input["name"].encode("utf-8")
    if "hex" in step_input:
        data = decode_hex(step_input["hex"])
    elif "file" in step_input:
        data = read_sample(step_input["file"])
    else:
        data = step_input.get("text", "").encode("utf-8")
    return name, data


def request_of(action: str, step_input: Any) -> bytes:
    if action == "call_text":
        return step_input.encode("utf-8")
    if action == "call_hex":
        return decode_hex(step_input)
    return dumps(step_input)


def load_cases() -> List[Tuple[str, list]]:
    files = sorted(path for path in (CONFORMANCE / "cases").iterdir() if path.suffix == ".json")
    return [(path.stem, json.loads(path.read_text(encoding="utf-8"))["steps"]) for path in files]


def check_response(at: str, step: dict, response: Any, failures: List[str]) -> None:
    for path, value in step.get("expect", {}).items():
        found = pointer(response, path)
        if found is _MISSING:
            failures.append(f"{at}: {path} がない")
        elif not same(found, value):
            failures.append(f"{at}: {path} が {json.dumps(found)}（期待は {json.dumps(value)}）")
    for path in step.get("absent", []):
        if pointer(response, path) is not _MISSING:
            failures.append(f"{at}: {path} があってはいけない")


def compare_hashes(hashes: List[str], failures: List[str]) -> None:
    lines = (CONFORMANCE / "hashes.txt").read_text(encoding="utf-8").split("\n")
    expected = [line for line in lines if line != "" and not line.startswith("#")]
    if hashes != expected:
        missing = [f"- {line}" for line in expected if line not in hashes]
        extra = [f"+ {line}" for line in hashes if line not in expected]
        failures.append("ハッシュの一覧が hashes.txt と合わない:\n" + "\n".join(missing + extra))


def main() -> int:
    if len(sys.argv) != 2:
        print("使い方: python crates/zumen-wasm-component/test/conformance-wasmtime.py <component.wasm>", file=sys.stderr)
        return 2

    component_path = Path(sys.argv[1])
    header = (REPOSITORY / "bindings" / "c" / "include" / "zumen.h").read_text(encoding="utf-8")
    expected_abi = int(re.search(r"#define ZM_ABI_VERSION (\d+)", header).group(1))

    config = Config()
    config.wasm_component_model = True
    engine = Engine(config)
    component = Component.from_file(engine, str(component_path))

    # 外部 import を一切持たない自己完結コンポーネントであることを空の Linker で確かめる
    linker = Linker(engine)
    store = Store(engine)
    instance = linker.instantiate(store, component)

    iface = instance.get_export_index(store, INTERFACE_NAME)
    if iface is None:
        print(f"エクスポート {INTERFACE_NAME} が見つからない", file=sys.stderr)
        return 1

    def export_func(name: str):
        idx = instance.get_export_index(store, name, iface)
        if idx is None:
            raise RuntimeError(f"{INTERFACE_NAME} に {name} がない")
        fn = instance.get_func(store, idx)
        if fn is None:
            raise RuntimeError(f"{INTERFACE_NAME} の {name} が関数でない")
        return fn

    fn_abi_version = export_func("abi-version")
    fn_new = export_func("[static]session.new")
    fn_push = export_func("[method]session.push")
    fn_call = export_func("[method]session.call")
    fn_take = export_func("[method]session.take")
    fn_cancel = export_func("[method]session.cancel")
    fn_close = export_func("[method]session.close")

    def call_fn(fn, *args):
        result = fn(store, *args)
        fn.post_return(store)
        return result

    failures: List[str] = []
    actual_abi = call_fn(fn_abi_version)
    if actual_abi != expected_abi:
        failures.append(f"abi-version が {actual_abi}（期待は {expected_abi}）")

    def open_session(options: bytes) -> Tuple[str, Optional[ResourceAny]]:
        res = call_fn(fn_new, options)
        if isinstance(res, ResourceAny):
            return "ok", res
        return str(res), None

    hashes: List[str] = []
    cases = load_cases()
    for name, steps in cases:
        session: Optional[ResourceAny] = None

        def drop_session() -> None:
            nonlocal session
            if session is not None:
                call_fn(fn_close, session)
                session.drop(store)
                session = None

        for index, step in enumerate(steps):
            at = f"{name} の手順 {index}"
            action = next(key for key in ACTIONS if key in step)
            expected = step.get("status", "ok")
            step_input = step[action]
            if action != "session" and session is None:
                st, created = open_session(b"")
                if st != "ok" or created is None:
                    failures.append(f"{at}: 既定セッションの生成が {st}")
                    break
                session = created
            output = None
            if action == "session":
                drop_session()
                status, created = open_session(bytes_of(step_input, "options", "options_text"))
                if status == "ok" and created is not None:
                    session = created
                else:
                    _, dummy = open_session(b"")
                    assert dummy is not None
                    call_fn(fn_close, dummy)
                    session = dummy
            elif action == "push":
                input_name, data = push_of(step_input)
                status = call_fn(fn_push, session, input_name, data)
            elif action == "take":
                reply = call_fn(fn_take, session, int(step_input))
                status = reply.status
                output = ("blob", reply.data) if reply.data is not None else None
            else:
                reply = call_fn(fn_call, session, request_of(action, step_input))
                status = reply.status
                output = ("response", reply.data) if reply.data is not None else None

            if status != expected:
                failures.append(f"{at}: 状態が {status}（期待は {expected}）")
            if output is None:
                continue
            kind, data = output
            hashes.append(f"{name} {index} {kind} {hashlib.sha256(data).hexdigest()}")
            if kind == "response":
                check_response(at, step, json.loads(data), failures)

        if session is not None:
            call_fn(fn_cancel, session)
            drop_session()

    compare_hashes(hashes, failures)

    summary = f"Wasmtime 経由の適合テスト: コンポーネント {component_path.stat().st_size} バイト、テストの組 {len(cases)} 件、ハッシュ {len(hashes)} 件"
    print(summary)
    if failures:
        print("期待と違った:\n" + "\n".join(failures), file=sys.stderr)
        return 1
    print("ネイティブおよびコアモジュールと同じ一覧になった")
    return 0


if __name__ == "__main__":
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8")
    sys.exit(main())
