"""QGIS 3.44 LTR 以降（Python 3.12）向けの zumen process 形態連携例。

SIMA・拡張 DM・CityGML・基盤地図情報（GML）・GeoJSON・GeoTIFF を `zumen serve --stdio` で
開き、`geo` の要約と `convert`（`format: "geojson"`）の GeoJSON バイト列を取得する。
QGIS の Python コンソール（`qgis.core` がある環境）では、書き出した GeoJSON を
`QgsVectorLayer` としてプロジェクトへ追加する。

使い方（単体検証）:
  python examples/hosts/qgis/load_geojson.py --cli zumen --out converted.geojson input.sim
"""

from __future__ import annotations

import argparse
import base64
import json
from pathlib import Path
import subprocess
import sys
import tempfile
from typing import Any, Mapping, Optional

DEFAULT_BUDGET = {"input_bytes": 64 * 1024 * 1024, "decoded_bytes": 256 * 1024 * 1024}


def _rpc(proc: subprocess.Popen[bytes], req_id: int, method: str, params: Mapping[str, Any]) -> dict[str, Any]:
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


def _call(proc: subprocess.Popen[bytes], req_id: int, request: Mapping[str, Any]) -> dict[str, Any]:
    reply = _rpc(proc, req_id, "call", {"request": request})
    if reply.get("status") != "ok":
        raise RuntimeError(f"{request.get('op')} が {reply.get('status')} を返した: {reply.get('response')}")
    return json.loads(reply["response"])


def convert_to_geojson(
    cli_path: str,
    source_path: Path,
    *,
    explicit_format: Optional[str] = None,
) -> dict[str, Any]:
    """地理・測量ファイルを process 形態で開き、geo 要約と GeoJSON バイト列を返す。"""
    proc = subprocess.Popen(
        [cli_path, "serve", "--stdio"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    try:
        name = source_path.name
        pushed = _rpc(proc, 1, "push", {"name": name, "base64": base64.b64encode(source_path.read_bytes()).decode("ascii")})
        if pushed.get("status") != "ok":
            raise RuntimeError(f"push 失敗: {pushed}")

        open_req: dict[str, Any] = {
            "v": 1,
            "op": "open",
            "input": name,
            "budget": DEFAULT_BUDGET,
            "time_limit_ms": 30_000,
        }
        if explicit_format:
            open_req["format"] = explicit_format

        opened = _call(proc, 2, open_req)
        doc = opened["result"]["doc"]
        geo = _call(proc, 3, {"v": 1, "op": "geo", "doc": doc, "budget": DEFAULT_BUDGET})
        converted = _call(
            proc,
            4,
            {"v": 1, "op": "convert", "doc": doc, "format": "geojson", "to": "out.geojson", "budget": DEFAULT_BUDGET},
        )
        blobs = converted.get("blobs", [])
        if not blobs:
            raise RuntimeError("convert が GeoJSON の blob を返さなかった")
        taken = _rpc(proc, 5, "take", {"blob": blobs[0]["id"]})
        if taken.get("status") != "ok":
            raise RuntimeError(f"take 失敗: {taken}")
        geojson_bytes = base64.b64decode(taken["base64"])
        geojson_obj = json.loads(geojson_bytes.decode("utf-8"))
        return {
            "format": opened["result"]["format"],
            "crs": geo["result"].get("crs"),
            "feature_count": len(geojson_obj.get("features", [])),
            "geojson_bytes": geojson_bytes,
            "diagnostics": opened.get("diagnostics", []) + converted.get("diagnostics", []),
        }
    finally:
        if proc.stdin is not None and not proc.stdin.closed:
            proc.stdin.close()
        proc.wait(timeout=5)


def load_into_qgis(
    cli_path: str,
    source_path: Path,
    *,
    explicit_format: Optional[str] = None,
    output_path: Optional[Path] = None,
) -> dict[str, Any]:
    """GeoJSON を書き出し、QGIS 環境ならベクターレイヤとして登録する。"""
    result = convert_to_geojson(cli_path, source_path, explicit_format=explicit_format)
    target = output_path
    if target is None:
        tmp = tempfile.NamedTemporaryFile(prefix="zumen-qgis-", suffix=".geojson", delete=False)
        target = Path(tmp.name)
        tmp.close()
    target.write_bytes(result["geojson_bytes"])
    result["output_path"] = str(target)

    try:
        from qgis.core import QgsProject, QgsVectorLayer  # type: ignore[import-not-found]
    except ImportError:
        return result

    layer = QgsVectorLayer(str(target), source_path.stem, "ogr")
    if layer.isValid():
        QgsProject.instance().addMapLayer(layer)
    return result


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="QGIS 向けに地理・測量データを GeoJSON へ変換する")
    parser.add_argument("source", type=Path, help="開く地理・測量ファイル（SIMA・CityGML・拡張 DM・GeoJSON など）")
    parser.add_argument("--cli", required=True, help="zumen CLI 実行ファイルのパス")
    parser.add_argument("--format", default=None, help="判定マーカーのない形式を明示するときに指定（geojson・extdm）")
    parser.add_argument("--out", type=Path, default=None, help="GeoJSON の書き出し先")
    args = parser.parse_args(argv)

    result = load_into_qgis(args.cli, args.source, explicit_format=args.format, output_path=args.out)
    print(f"format {result['format']}")
    print(f"features {result['feature_count']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
