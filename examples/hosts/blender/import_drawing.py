"""Blender 5.1 以降（Python 3.13）向けの zumen process 形態連携例。

`zumen serve --stdio` で図面（DXF・DWG・JWW・SXF）を開き、線分・折れ線・円・円弧を
Blender の `mesh.from_pydata` に渡せる頂点列と辺列へ展開する。
`bpy` がある環境（Blender 内）ではコレクションとメッシュオブジェクトを生成し、
Blender 外から単体実行した場合は抽出した幾何の要約を標準出力に書く。

使い方（単体検証）:
  python examples/hosts/blender/import_drawing.py --cli zumen samples/dwg/zumen-layout-r2000_ascii.dxf
"""

from __future__ import annotations

import argparse
import base64
import json
import math
from pathlib import Path
import subprocess
import sys
from typing import Any, Mapping

CIRCLE_SEGMENTS = 32
DEFAULT_BUDGET = {"input_bytes": 64 * 1024 * 1024, "decoded_bytes": 256 * 1024 * 1024}


def _rpc(proc: subprocess.Popen[bytes], req_id: int, method: str, params: Mapping[str, Any]) -> dict[str, Any]:
    assert proc.stdin is not None and proc.stdout is not None
    line = json.dumps(
        {"jsonrpc": "2.0", "id": req_id, "method": method, "params": params},
        ensure_ascii=False,
        separators=(",", ":"),
    )
    proc.stdin.write((line + "\n").encode("utf-8"))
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


def _call(proc: subprocess.Popen[bytes], req_id: int, request: Mapping[str, Any]) -> dict[str, Any]:
    reply = _rpc(proc, req_id, "call", {"request": request})
    if reply.get("status") != "ok":
        raise RuntimeError(f"{request.get('op')} が {reply.get('status')} を返した: {reply.get('response')}")
    return json.loads(reply["response"])


def _geometry_to_polylines(geometry: Mapping[str, Any]) -> list[list[tuple[float, float, float]]]:
    """zumen の geometry を 3D 座標（Z=0）の折れ線列へ変換する。"""
    shape = geometry.get("shape")
    if shape == "line":
        s = geometry["start"]
        e = geometry["end"]
        return [[(float(s[0]), float(s[1]), 0.0), (float(e[0]), float(e[1]), 0.0)]]
    if shape == "polyline":
        pts = [(float(p[0]), float(p[1]), 0.0) for p in geometry["points"]]
        if geometry.get("closed") and len(pts) >= 2:
            pts.append(pts[0])
        return [pts] if len(pts) >= 2 else []
    if shape == "circle":
        cx, cy = float(geometry["center"][0]), float(geometry["center"][1])
        r = float(geometry["radius"])
        ring = [
            (cx + r * math.cos(2.0 * math.pi * i / CIRCLE_SEGMENTS), cy + r * math.sin(2.0 * math.pi * i / CIRCLE_SEGMENTS), 0.0)
            for i in range(CIRCLE_SEGMENTS)
        ]
        ring.append(ring[0])
        return [ring]
    if shape == "arc":
        cx, cy = float(geometry["center"][0]), float(geometry["center"][1])
        r = float(geometry["radius"])
        start = math.radians(float(geometry["start_angle"]))
        end = math.radians(float(geometry["end_angle"]))
        sweep = end - start
        if sweep <= 0.0:
            sweep += 2.0 * math.pi
        steps = max(2, int(math.ceil(CIRCLE_SEGMENTS * sweep / (2.0 * math.pi))))
        return [
            [
                (cx + r * math.cos(start + sweep * i / steps), cy + r * math.sin(start + sweep * i / steps), 0.0)
                for i in range(steps + 1)
            ]
        ]
    return []


def extract_mesh_data(
    cli_path: str,
    drawing_path: Path,
    *,
    scale_to_meters: float = 0.001,
) -> dict[str, Any]:
    """図面を process 形態で読み込み、Blender メッシュ用の頂点・辺データを返す。"""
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

        vertices: list[tuple[float, float, float]] = []
        edges: list[tuple[int, int]] = []
        offset = 0
        req_id = 3
        total = 0
        while True:
            page = _call(
                proc,
                req_id,
                {
                    "v": 1,
                    "op": "entities",
                    "doc": doc,
                    "fields": ["kind", "layer", "geometry"],
                    "offset": offset,
                    "limit": 500,
                    "budget": DEFAULT_BUDGET,
                },
            )
            req_id += 1
            result = page["result"]
            total = result["total"]
            for item in result["items"]:
                geom = item.get("geometry")
                if not geom:
                    continue
                for poly in _geometry_to_polylines(geom):
                    base = len(vertices)
                    for x, y, z in poly:
                        vertices.append((x * scale_to_meters, y * scale_to_meters, z * scale_to_meters))
                    for i in range(len(poly) - 1):
                        edges.append((base + i, base + i + 1))
            if "next_offset" not in result:
                break
            offset = result["next_offset"]

        return {
            "format": opened["result"]["format"],
            "entities": total,
            "vertices": vertices,
            "edges": edges,
            "diagnostics": opened.get("diagnostics", []),
        }
    finally:
        if proc.stdin is not None and not proc.stdin.closed:
            proc.stdin.close()
        proc.wait(timeout=5)


def import_into_blender(cli_path: str, drawing_path: Path, scale_to_meters: float = 0.001) -> dict[str, Any]:
    """Blender 内で実行された場合はメッシュオブジェクトを作成し、要約を返す。"""
    data = extract_mesh_data(cli_path, drawing_path, scale_to_meters=scale_to_meters)
    try:
        import bpy  # type: ignore[import-not-found]
    except ImportError:
        return data

    mesh = bpy.data.meshes.new(drawing_path.stem)
    mesh.from_pydata(data["vertices"], data["edges"], [])
    mesh.update()
    obj = bpy.data.objects.new(drawing_path.stem, mesh)
    bpy.context.collection.objects.link(obj)
    return data


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="Blender 向けに図面の線分・円をメッシュ頂点・辺へ展開する")
    parser.add_argument("drawing", type=Path, help="開く図面ファイル")
    parser.add_argument("--cli", required=True, help="zumen CLI 実行ファイルのパス")
    parser.add_argument("--scale", type=float, default=0.001, help="mm から m への換算倍率（既定: 0.001）")
    parser.add_argument("--json", action="store_true", help="頂点数・辺数を含む JSON を出力する")
    args = parser.parse_args(argv)

    data = import_into_blender(args.cli, args.drawing, scale_to_meters=args.scale)
    if args.json:
        print(
            json.dumps(
                {
                    "format": data["format"],
                    "entities": data["entities"],
                    "vertex_count": len(data["vertices"]),
                    "edge_count": len(data["edges"]),
                    "diagnostics": data["diagnostics"],
                },
                ensure_ascii=False,
            )
        )
    else:
        print(f"format {data['format']}")
        print(f"entities {data['entities']}")
        print(f"vertices {len(data['vertices'])}")
        print(f"edges {len(data['edges'])}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
