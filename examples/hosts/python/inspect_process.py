"""公開パッケージまたは CLI の process 形態で図面を要約する Python の連携例。

ホストアプリ（Python 3.12 以降の Dynamo・pyRevit、Python 3.9 などの古い環境を含む）から
安全に図面を読むため、子プロセスの `zumen serve --stdio` または PyPI `zumen` の
`engine: "process"` を既定にする（決定 0013）。

使い方:
  # CLI を直接子プロセスで呼ぶ（標準ライブラリのみ、Python 3.9 以降で動作）
  python examples/hosts/python/inspect_process.py --cli zumen samples/dwg/zumen-layout-r2000_ascii.dxf

  # PyPI の zumen パッケージを engine="process" で呼ぶ（Python 3.12 以降）
  python examples/hosts/python/inspect_process.py --mode package --cli zumen samples/dwg/zumen-layout-r2000_ascii.dxf
"""

from __future__ import annotations

import argparse
import base64
import json
from pathlib import Path
import subprocess
import sys
from typing import Any, Mapping, Optional

DEFAULT_BUDGET: dict[str, int] = {
    "input_bytes": 64 * 1024 * 1024,
    "decoded_bytes": 256 * 1024 * 1024,
}
DEFAULT_TIME_LIMIT_MS = 30_000


class StdioProcessSession:
    """`zumen serve --stdio` と 1 行 1 メッセージの JSON-RPC 2.0 で通信するセッション。"""

    def __init__(self, cli_path: str) -> None:
        self._proc = subprocess.Popen(
            [cli_path, "serve", "--stdio"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
        self._next_id = 1

    def _rpc(self, method: str, params: Mapping[str, Any]) -> dict[str, Any]:
        assert self._proc.stdin is not None and self._proc.stdout is not None
        req_id = self._next_id
        self._next_id += 1
        payload = json.dumps(
            {"jsonrpc": "2.0", "id": req_id, "method": method, "params": params},
            ensure_ascii=False,
            separators=(",", ":"),
        )
        self._proc.stdin.write((payload + "\n").encode("utf-8"))
        self._proc.stdin.flush()
        while True:
            line = self._proc.stdout.readline()
            if not line:
                stderr = self._proc.stderr.read().decode("utf-8", errors="replace") if self._proc.stderr else ""
                raise RuntimeError(f"zumen serve --stdio が応答前に終了した: {stderr.strip()}")
            message = json.loads(line.decode("utf-8"))
            if message.get("id") != req_id:
                continue
            if "error" in message:
                raise RuntimeError(f"{method} が JSON-RPC エラーを返した: {message['error']}")
            return message["result"]

    def push(self, name: str, data: bytes) -> None:
        result = self._rpc("push", {"name": name, "base64": base64.b64encode(data).decode("ascii")})
        if result.get("status") != "ok":
            raise RuntimeError(f"push が {result.get('status')} を返した")

    def call(self, request: Mapping[str, Any]) -> dict[str, Any]:
        result = self._rpc("call", {"request": request})
        if result.get("status") != "ok":
            raise RuntimeError(f"{request.get('op')} が {result.get('status')} を返した: {result.get('response')}")
        return json.loads(result["response"])

    def take(self, blob_id: int) -> bytes:
        result = self._rpc("take", {"blob": blob_id})
        if result.get("status") != "ok":
            raise RuntimeError(f"take({blob_id}) が {result.get('status')} を返した")
        return base64.b64decode(result["base64"])

    def close(self) -> None:
        try:
            if self._proc.stdin is not None and not self._proc.stdin.closed:
                self._proc.stdin.close()
            self._proc.wait(timeout=5)
        except Exception:
            self._proc.kill()
            self._proc.wait(timeout=5)

    def __enter__(self) -> StdioProcessSession:
        return self

    def __exit__(self, *_: object) -> None:
        self.close()


def inspect_via_stdio(
    cli_path: str,
    drawing_path: Path,
    *,
    budget: Mapping[str, int] = DEFAULT_BUDGET,
    time_limit_ms: int = DEFAULT_TIME_LIMIT_MS,
) -> dict[str, Any]:
    """標準入出力 JSON-RPC で図面を開き、形式・要素数・空間・用紙・診断を返す。"""
    name = drawing_path.name
    data = drawing_path.read_bytes()
    with StdioProcessSession(cli_path) as session:
        session.push(name, data)
        opened = session.call(
            {"v": 1, "op": "open", "input": name, "budget": dict(budget), "time_limit_ms": time_limit_ms}
        )
        doc = opened["result"]["doc"]
        drawing = session.call(
            {"v": 1, "op": "drawing", "doc": doc, "budget": dict(budget), "time_limit_ms": time_limit_ms}
        )
        entities = session.call(
            {"v": 1, "op": "entities", "doc": doc, "limit": 1, "budget": dict(budget), "time_limit_ms": time_limit_ms}
        )
        return {
            "format": opened["result"]["format"],
            "entities": entities["result"]["total"],
            "spaces": len(drawing["result"].get("spaces", [])),
            "sheets": len(drawing["result"].get("sheets", [])),
            "diagnostics": opened.get("diagnostics", []) + drawing.get("diagnostics", []),
        }


def inspect_via_package(
    cli_path: str,
    drawing_path: Path,
    *,
    library_path: Optional[str] = None,
    budget: Mapping[str, int] = DEFAULT_BUDGET,
    time_limit_ms: int = DEFAULT_TIME_LIMIT_MS,
) -> dict[str, Any]:
    """PyPI の `zumen` パッケージを `engine: "process"` で呼び、図面を要約する。"""
    from zumen import load  # 公開パッケージ（pip install zumen）

    core = load(library_path)
    options = {"v": 1, "engine": "process", "process_path": str(Path(cli_path).resolve())}
    name = drawing_path.name
    data = drawing_path.read_bytes()
    with core.open(options) as session:
        session.push(name, data)
        opened = session.call(
            {"v": 1, "op": "open", "input": name, "budget": dict(budget), "time_limit_ms": time_limit_ms}
        )
        doc = opened["result"]["doc"]
        drawing = session.call(
            {"v": 1, "op": "drawing", "doc": doc, "budget": dict(budget), "time_limit_ms": time_limit_ms}
        )
        entities = session.call(
            {"v": 1, "op": "entities", "doc": doc, "limit": 1, "budget": dict(budget), "time_limit_ms": time_limit_ms}
        )
        return {
            "format": opened["result"]["format"],
            "entities": entities["result"]["total"],
            "spaces": len(drawing["result"].get("spaces", [])),
            "sheets": len(drawing["result"].get("sheets", [])),
            "diagnostics": opened.get("diagnostics", []) + drawing.get("diagnostics", []),
        }


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="zumen を process 形態で呼び出して図面を要約する")
    parser.add_argument("drawing", type=Path, help="開く図面ファイル（DXF・DWG・JWW・SXF など）")
    parser.add_argument("--cli", required=True, help="zumen CLI 実行ファイルのパス")
    parser.add_argument("--mode", choices=("stdio", "package"), default="stdio", help="呼び出し経路")
    parser.add_argument("--library", default=None, help="mode=package で手元の C ABI ライブラリを使うときのパス")
    parser.add_argument("--json", action="store_true", help="要約全体を JSON で出力する")
    args = parser.parse_args(argv)

    if args.mode == "package":
        summary = inspect_via_package(args.cli, args.drawing, library_path=args.library)
    else:
        summary = inspect_via_stdio(args.cli, args.drawing)

    if args.json:
        print(json.dumps(summary, ensure_ascii=False))
    else:
        print(f"format {summary['format']}")
        print(f"entities {summary['entities']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
