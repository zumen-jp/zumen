"""Rhino / Grasshopper 向けの Python process 形態連携例。

Rhino 8 の組み込み CPython 3.9（PyPI zumen の下限 3.12 未満）と、Python 3.12 以降の
両方で同じコードが動くよう、標準ライブラリだけで `zumen serve --stdio` を起動する。
Grasshopper の Python 3 スクリプトコンポーネントに貼る場合は、`Rhino.Geometry` が
使えるときに線分・円を Rhino 幾何へ変換して出力できる。

使い方（単体検証）:
  python examples/hosts/rhino-grasshopper/gh_zumen_process.py --cli zumen samples/dwg/zumen-layout-r2000_ascii.dxf
"""

from __future__ import annotations

import argparse
import base64
import json
from pathlib import Path
import subprocess
import sys
from typing import Any, Dict, List, Mapping, Tuple

DEFAULT_BUDGET = {"input_bytes": 64 * 1024 * 1024, "decoded_bytes": 256 * 1024 * 1024}


def _rpc(proc: subprocess.Popen, req_id: int, method: str, params: Mapping[str, Any]) -> Dict[str, Any]:
    assert proc.stdin is not None and proc.stdout is not None
    payload = json.dumps(
        {"jsonrpc": "2.0", "id": req_id, "method": method, "params": params},
        ensure_ascii=False,
        separators=(",", ":"),
    )
    proc.stdin.write((payload + "\n").encode("utf-8"))
    proc.stdin.flush()
    while True:
        raw = proc.stdout.readline()
        if not raw:
            raise RuntimeError(f"zumen serve --stdio が {method} の応答前に終了した")
        msg = json.loads(raw.decode("utf-8"))
        if msg.get("id") != req_id:
            continue
        if "error" in msg:
            raise RuntimeError(f"{method} エラー: {msg['error']}")
        return msg["result"]


def _call(proc: subprocess.Popen, req_id: int, request: Mapping[str, Any]) -> Dict[str, Any]:
    reply = _rpc(proc, req_id, "call", {"request": request})
    if reply.get("status") != "ok":
        raise RuntimeError(f"{request.get('op')} が {reply.get('status')} を返した: {reply.get('response')}")
    return json.loads(reply["response"])


def extract_for_grasshopper(cli_path: str, drawing_path: Path) -> Dict[str, Any]:
    """図面から線分・折れ線・円・円弧を取り出し、Grasshopper 出力向けの辞書を返す。"""
    proc = subprocess.Popen(
        [cli_path, "serve", "--stdio"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    try:
        name = drawing_path.name
        pushed = _rpc(proc, 1, "push", {"name": name, "base64": base64.b64encode(drawing_path.read_bytes()).decode("ascii")})
        if pushed.get("status") != "ok":
            raise RuntimeError(f"push 失敗: {pushed}")
        opened = _call(proc, 2, {"v": 1, "op": "open", "input": name, "budget": DEFAULT_BUDGET, "time_limit_ms": 30_000})
        doc = opened["result"]["doc"]
        entities = _call(
            proc,
            3,
            {"v": 1, "op": "entities", "doc": doc, "fields": ["kind", "layer", "geometry"], "limit": 1000, "budget": DEFAULT_BUDGET},
        )

        lines: List[Tuple[Tuple[float, float, float], Tuple[float, float, float]]] = []
        circles: List[Tuple[Tuple[float, float, float], float]] = []
        for item in entities["result"]["items"]:
            geom = item.get("geometry") or {}
            shape = geom.get("shape")
            if shape == "line":
                s, e = geom["start"], geom["end"]
                lines.append(((float(s[0]), float(s[1]), 0.0), (float(e[0]), float(e[1]), 0.0)))
            elif shape == "polyline":
                pts = [(float(p[0]), float(p[1]), 0.0) for p in geom["points"]]
                for i in range(len(pts) - 1):
                    lines.append((pts[i], pts[i + 1]))
                if geom.get("closed") and len(pts) >= 2:
                    lines.append((pts[-1], pts[0]))
            elif shape == "circle":
                c = geom["center"]
                circles.append(((float(c[0]), float(c[1]), 0.0), float(geom["radius"])))

        return {
            "format": opened["result"]["format"],
            "entities": entities["result"]["total"],
            "lines": lines,
            "circles": circles,
            "diagnostics": opened.get("diagnostics", []),
        }
    finally:
        if proc.stdin is not None and not proc.stdin.closed:
            proc.stdin.close()
        proc.wait(timeout=5)


def to_rhino_geometry(extracted: Dict[str, Any]) -> Dict[str, Any]:
    """Rhino 内で実行された場合は `Rhino.Geometry` の曲線へ変換する。"""
    try:
        import Rhino.Geometry as rg  # type: ignore[import-not-found]
    except ImportError:
        return extracted

    rhino_lines = [rg.Line(rg.Point3d(*s), rg.Point3d(*e)) for s, e in extracted["lines"]]
    rhino_circles = [rg.Circle(rg.Point3d(*c), r) for c, r in extracted["circles"]]
    return {**extracted, "rhino_lines": rhino_lines, "rhino_circles": rhino_circles}


def main(argv: List[str]) -> int:
    parser = argparse.ArgumentParser(description="Rhino / Grasshopper 向けに図面の線分・円を抽出する")
    parser.add_argument("drawing", type=Path, help="開く図面ファイル")
    parser.add_argument("--cli", required=True, help="zumen CLI 実行ファイルのパス")
    args = parser.parse_args(argv)

    data = to_rhino_geometry(extract_for_grasshopper(args.cli, args.drawing))
    print(f"format {data['format']}")
    print(f"entities {data['entities']}")
    print(f"lines {len(data['lines'])}")
    print(f"circles {len(data['circles'])}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
