"""ヘッドレス Blender（5.1 / 5.2 以降）で examples/hosts/blender/import_drawing.py を実機検証する（#960）。

使い方:
    python examples/hosts/blender/verify.py target/debug/zumen.exe "C:\\Program Files\\Blender Foundation\\Blender 5.1\\blender.exe"
    python examples/hosts/blender/verify.py target/debug/zumen.exe "C:\\Program Files\\Blender Foundation\\Blender 5.2\\blender.exe"

常に `--background --factory-startup --python-exit-code 1` で非対話実行し、
公開サンプル（zumen-layout-r2000_ascii.dxf・ezjww-geometry.jww）から
`bpy.data.meshes` と `bpy.data.objects` が期待どおり生成されること、座標・頂点数・辺数、
`budget` / `time_limit_ms` 超過および異常入力時のエラー処理を確かめる。
"""

from __future__ import annotations

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HARNESS_SCRIPT = r'''
import json
import math
import os
from pathlib import Path
import sys

import bpy

sys.path.insert(0, os.environ["Z960_BLENDER_DIR"])
import import_drawing as mod

cli = os.environ["Z960_CLI"]
dxf = Path(os.environ["Z960_DXF"])
jww_spaced = Path(os.environ["Z960_JWW_SPACED"])
missing = Path(os.environ["Z960_MISSING"])
corrupt = Path(os.environ["Z960_CORRUPT"])
report_path = Path(os.environ["Z960_REPORT"])


def bbox(mesh):
    xs = [v.co.x for v in mesh.vertices]
    ys = [v.co.y for v in mesh.vertices]
    zs = [v.co.z for v in mesh.vertices]
    return {
        "min": [round(min(xs), 6), round(min(ys), 6), round(min(zs), 6)],
        "max": [round(max(xs), 6), round(max(ys), 6), round(max(zs), 6)],
    }


def assert_close_vec(actual, expected, label, tol=1e-6):
    for a, e in zip(actual, expected):
        if not math.isclose(a, e, abs_tol=tol):
            raise AssertionError(f"{label} 座標不一致: {actual} != {expected}")


# 1. DXF（閉じた 4 頂点の折れ線 + 円）
dxf_res = mod.import_into_blender(cli, dxf)
dxf_obj = bpy.data.objects[dxf_res["object_name"]]
dxf_mesh = bpy.data.meshes[dxf_res["mesh_name"]]
assert dxf_obj.data == dxf_mesh
assert dxf_obj.name in bpy.context.collection.objects
assert dxf_res["format"] == "dxf", dxf_res
assert dxf_res["entities"] == 2, dxf_res
assert len(dxf_mesh.vertices) == 38, len(dxf_mesh.vertices)
assert len(dxf_mesh.edges) == 36, len(dxf_mesh.edges)
assert len(dxf_mesh.polygons) == 0, len(dxf_mesh.polygons)
assert not dxf_mesh.validate(verbose=False), "DXF メッシュに不正な幾何がある"

expected_poly = [
    (0.0, 0.0, 0.0),
    (0.2, 0.0, 0.0),
    (0.2, 0.1, 0.0),
    (0.0, 0.1, 0.0),
    (0.0, 0.0, 0.0),
]
for idx, exp in enumerate(expected_poly):
    v = dxf_mesh.vertices[idx].co
    assert_close_vec((v.x, v.y, v.z), exp, f"DXF polyline[{idx}]")
dxf_bbox = bbox(dxf_mesh)
assert_close_vec(dxf_bbox["min"], [0.0, 0.0, 0.0], "DXF bbox min")
assert_close_vec(dxf_bbox["max"], [0.2, 0.1, 0.0], "DXF bbox max")

# 2. JWW（空白入りパス。線分 2・円 1・円弧 1 を含む全 9 要素）
jww_res = mod.import_into_blender(cli, jww_spaced)
jww_obj = bpy.data.objects[jww_res["object_name"]]
jww_mesh = bpy.data.meshes[jww_res["mesh_name"]]
assert jww_obj.data == jww_mesh
assert jww_obj.name in bpy.context.collection.objects
assert jww_res["format"] == "jww", jww_res
assert jww_res["entities"] == 9, jww_res
assert len(jww_mesh.vertices) == 57, len(jww_mesh.vertices)
assert len(jww_mesh.edges) == 53, len(jww_mesh.edges)
assert len(jww_mesh.polygons) == 0, len(jww_mesh.polygons)
assert not jww_mesh.validate(verbose=False), "JWW メッシュに不正な幾何がある"

expected_lines = [
    (0.01, 0.02, 0.0),
    (0.04, 0.02, 0.0),
    (0.01, 0.02, 0.0),
    (0.01, 0.04, 0.0),
]
for idx, exp in enumerate(expected_lines):
    v = jww_mesh.vertices[idx].co
    assert_close_vec((v.x, v.y, v.z), exp, f"JWW line[{idx}]")
jww_bbox = bbox(jww_mesh)
assert_close_vec(jww_bbox["min"], [-0.048, 0.02, 0.0], "JWW bbox min")
assert_close_vec(jww_bbox["max"], [0.04, 0.04, 0.0], "JWW bbox max")

objects_before_errors = set(bpy.data.objects.keys())
meshes_before_errors = set(bpy.data.meshes.keys())

# 3. budget（input_bytes 上限超過）の拒否
budget_error = None
try:
    mod.import_into_blender(
        cli,
        dxf,
        budget={"input_bytes": 16, "decoded_bytes": 16},
        time_limit_ms=5_000,
    )
except RuntimeError as exc:
    budget_error = str(exc)
assert budget_error is not None, "input_bytes 上限超過が拒まれなかった"

# 4. 存在しないファイルの拒否
missing_error = None
try:
    mod.import_into_blender(cli, missing)
except FileNotFoundError as exc:
    missing_error = str(exc)
assert missing_error is not None, "存在しないファイルで FileNotFoundError にならなかった"

# 5. 壊れたファイルの拒否
corrupt_error = None
try:
    mod.import_into_blender(cli, corrupt)
except RuntimeError as exc:
    corrupt_error = str(exc)
assert corrupt_error is not None, "壊れたファイルで RuntimeError にならなかった"

# エラー経路で不要なオブジェクト・メッシュが残らないこと
assert set(bpy.data.objects.keys()) == objects_before_errors
assert set(bpy.data.meshes.keys()) == meshes_before_errors

build_hash = bpy.app.build_hash.decode("ascii", errors="replace") if isinstance(bpy.app.build_hash, bytes) else str(bpy.app.build_hash)
report = {
    "blender_version": bpy.app.version_string,
    "blender_build_hash": build_hash,
    "python_version": sys.version.split()[0],
    "dxf": {
        "format": dxf_res["format"],
        "entities": dxf_res["entities"],
        "vertices": len(dxf_mesh.vertices),
        "edges": len(dxf_mesh.edges),
        "bbox": dxf_bbox,
        "object_name": dxf_obj.name,
        "mesh_name": dxf_mesh.name,
    },
    "jww": {
        "format": jww_res["format"],
        "entities": jww_res["entities"],
        "vertices": len(jww_mesh.vertices),
        "edges": len(jww_mesh.edges),
        "bbox": jww_bbox,
        "object_name": jww_obj.name,
        "mesh_name": jww_mesh.name,
    },
    "budget_rejected": True,
    "missing_rejected": True,
    "corrupt_rejected": True,
}
report_path.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
'''


def _extract_json_line(stdout: str) -> dict[str, object]:
    for line in stdout.splitlines():
        text = line.strip()
        if text.startswith("{") and text.endswith("}"):
            return json.loads(text)
    raise SystemExit(f"import_drawing.py --json の JSON 出力が見つからない:\n{stdout}")


def main(cli: str, blender: str) -> None:
    here = Path(__file__).resolve().parent
    repo_root = here.parents[2]
    dxf_sample = repo_root / "samples/dwg/zumen-layout-r2000_ascii.dxf"
    jww_sample = repo_root / "samples/jww/ezjww-geometry.jww"
    import_script = here / "import_drawing.py"

    cli_path = Path(cli).resolve()
    blender_path = Path(blender).resolve()
    if not cli_path.is_file():
        raise SystemExit(f"zumen CLI が見つからない: {cli_path}")
    if not blender_path.is_file():
        raise SystemExit(f"Blender 実行ファイルが見つからない: {blender_path}")

    with tempfile.TemporaryDirectory(prefix="zumen-host-blender-") as directory:
        work = Path(directory)
        dxf_copy = work / dxf_sample.name
        shutil.copyfile(dxf_sample, dxf_copy)
        spaced_dir = work / "dir with spaces"
        spaced_dir.mkdir()
        jww_spaced = spaced_dir / jww_sample.name
        shutil.copyfile(jww_sample, jww_spaced)
        corrupt_path = work / "corrupt.dxf"
        corrupt_path.write_bytes(b"NOT A VALID DXF\x00\xff\xfe")

        # 1. import_drawing.py を `--python ... -- <引数>` で直接ヘッドレス実行する
        direct_run = subprocess.run(
            [
                str(blender_path),
                "--background",
                "--factory-startup",
                "--python-exit-code",
                "1",
                "--python",
                str(import_script),
                "--",
                "--cli",
                str(cli_path),
                "--json",
                str(dxf_copy),
            ],
            cwd=work,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=120,
            check=False,
        )
        if direct_run.returncode != 0:
            raise SystemExit(
                f"Blender 直接実行が失敗した (exit={direct_run.returncode}):\n"
                f"stdout:\n{direct_run.stdout}\nstderr:\n{direct_run.stderr}"
            )
        direct_json = _extract_json_line(direct_run.stdout)
        if (
            direct_json.get("format") != "dxf"
            or direct_json.get("entities") != 2
            or direct_json.get("vertex_count") != 38
            or direct_json.get("edge_count") != 36
            or direct_json.get("object_name") != dxf_copy.stem
            or direct_json.get("mesh_name") != dxf_copy.stem
        ):
            raise SystemExit(f"Blender 直接実行の JSON が期待値と一致しない: {direct_json}")

        # 2. bpy.data.meshes / bpy.data.objects・座標・budget・エラー処理を一括検証する
        harness_path = work / "verify_bpy.py"
        harness_path.write_text(HARNESS_SCRIPT, encoding="utf-8", newline="\n")
        report_path = work / "report.json"
        env = dict(
            os.environ,
            Z960_BLENDER_DIR=str(here),
            Z960_CLI=str(cli_path),
            Z960_DXF=str(dxf_copy),
            Z960_JWW_SPACED=str(jww_spaced),
            Z960_MISSING=str(work / "missing.dxf"),
            Z960_CORRUPT=str(corrupt_path),
            Z960_REPORT=str(report_path),
        )
        bpy_run = subprocess.run(
            [
                str(blender_path),
                "--background",
                "--factory-startup",
                "--python-exit-code",
                "1",
                "--python",
                str(harness_path),
            ],
            cwd=work,
            env=env,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=120,
            check=False,
        )
        if bpy_run.returncode != 0 or not report_path.is_file():
            raise SystemExit(
                f"Blender bpy 検証が失敗した (exit={bpy_run.returncode}):\n"
                f"stdout:\n{bpy_run.stdout}\nstderr:\n{bpy_run.stderr}"
            )
        report = json.loads(report_path.read_text(encoding="utf-8"))

    print(f"blender={report['blender_version']} (hash={report['blender_build_hash']}, python={report['python_version']})")
    print(f"direct_cli=ok (object={direct_json['object_name']}, vertices={direct_json['vertex_count']}, edges={direct_json['edge_count']})")
    print(
        f"dxf={report['dxf']['format']} entities={report['dxf']['entities']} "
        f"vertices={report['dxf']['vertices']} edges={report['dxf']['edges']} "
        f"bbox={report['dxf']['bbox']['min']}..{report['dxf']['bbox']['max']}"
    )
    print(
        f"jww={report['jww']['format']} entities={report['jww']['entities']} "
        f"vertices={report['jww']['vertices']} edges={report['jww']['edges']} "
        f"bbox={report['jww']['bbox']['min']}..{report['jww']['bbox']['max']}"
    )
    print(
        f"errors=budget:{report['budget_rejected']} "
        f"missing:{report['missing_rejected']} "
        f"corrupt:{report['corrupt_rejected']}"
    )


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("verify.py <zumen.exe> <blender.exe>")
    main(sys.argv[1], sys.argv[2])
