"""Pyodide 向けの純 Python wheel（zumen_pyodide）生成・検証と wasm 橋渡し検査を行う。"""

import argparse
import base64
import csv
import hashlib
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
import zipfile
from email.parser import BytesParser
from pathlib import Path

from c_package import parse_version
from licenses import ROOT
from package import OWN_LICENSES, VERSION, require
from recipe_common import HOMEPAGE, LICENSE_EXPRESSION, REPO, representative_conformance_spec

DIST_NAME = "zumen-pyodide"
WHEEL_PREFIX = "zumen_pyodide"
WHEEL_TAG = "py3-none-any"


def _record(name, data):
    digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode("ascii")
    return f"{name},sha256={digest},{len(data)}"


def build_wheel(output_dir, *, version=VERSION, source_root=ROOT):
    """ネイティブバイナリを含まない Pyodide 用純 Python wheel を決定的に生成・検証する。"""
    parse_version(version)
    py_dir = source_root / "bindings" / "python"
    project = tomllib.loads((py_dir / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    readme = (py_dir / "README.md").read_text(encoding="utf-8")

    files = []
    pkg_dir = py_dir / "zumen"
    py_files = sorted(p for p in pkg_dir.iterdir() if p.is_file() and p.suffix == ".py")
    require(any(p.name == "pyodide.py" for p in py_files), "bindings/python/zumen/pyodide.py がない")
    for path in py_files:
        files.append((f"zumen/{path.name}", path.read_bytes()))

    info = f"{WHEEL_PREFIX}-{version}.dist-info"
    metadata = [
        "Metadata-Version: 2.4",
        f"Name: {DIST_NAME}",
        f"Version: {version}",
        "Summary: Pyodide (browser WebAssembly) pure-Python adapter and scene readers for zumen",
        f"License-Expression: {LICENSE_EXPRESSION}",
        "License-File: LICENSE-MIT",
        "License-File: LICENSE-APACHE",
        f"Requires-Python: {project['requires-python']}",
        "Classifier: Programming Language :: Python :: 3",
        "Classifier: Environment :: WebAssembly",
        "Classifier: Environment :: WebAssembly :: Emscripten",
        "Classifier: Topic :: Scientific/Engineering",
        f"Project-URL: Homepage, {HOMEPAGE}",
        f"Project-URL: Repository, https://github.com/{REPO}",
        "Description-Content-Type: text/markdown",
        "",
        readme,
    ]
    wheel_meta = [
        "Wheel-Version: 1.0",
        "Generator: zumen xtask/release/pyodide.py",
        "Root-Is-Purelib: true",
        f"Tag: {WHEEL_TAG}",
        "",
    ]

    for lic in OWN_LICENSES:
        files.append((f"{info}/licenses/{lic}", (source_root / lic).read_bytes()))
    files.append((f"{info}/METADATA", "\n".join(metadata).encode("utf-8")))
    files.append((f"{info}/WHEEL", "\n".join(wheel_meta).encode("utf-8")))
    records = [_record(name, data) for name, data in files] + [f"{info}/RECORD,,"]
    files.append((f"{info}/RECORD", ("\n".join(records) + "\n").encode("utf-8")))

    output_dir = Path(output_dir)
    output_dir.mkdir(parents=True, exist_ok=True)
    wheel_path = output_dir / f"{WHEEL_PREFIX}-{version}-{WHEEL_TAG}.whl"
    with zipfile.ZipFile(wheel_path, "w", zipfile.ZIP_DEFLATED) as archive:
        for name, data in files:
            entry = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
            entry.external_attr = 0o644 << 16
            entry.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(entry, data)
    verify_wheel(wheel_path, expected_version=version, source_root=source_root)
    return wheel_path


def verify_wheel(path, *, expected_version=VERSION, source_root=ROOT):
    path = Path(path)
    parse_version(expected_version)
    expected_name = f"{WHEEL_PREFIX}-{expected_version}-{WHEEL_TAG}.whl"
    require(path.name == expected_name, f"Pyodide wheel のファイル名が {expected_name} でない: {path.name}")
    info = f"{WHEEL_PREFIX}-{expected_version}.dist-info"
    with zipfile.ZipFile(path) as archive:
        names = archive.namelist()
        require(len(names) == len(set(names)), "Pyodide wheel 内に重複ファイルがある")
        require(not any(name.startswith("zumen/_native/") for name in names),
                "Pyodide 用純 Python wheel にネイティブ共有ライブラリを含めない")
        for required_mod in ("__init__.py", "constants.py", "messages.py", "pyodide.py", "scene.py", "scene3d.py"):
            require(f"zumen/{required_mod}" in names, f"Pyodide wheel に zumen/{required_mod} がない")
        for lic in OWN_LICENSES:
            key = f"{info}/licenses/{lic}"
            require(key in names and archive.read(key) == (source_root / lic).read_bytes(),
                    f"Pyodide wheel の {lic} が原本と一致しない")
        metadata = BytesParser().parsebytes(archive.read(f"{info}/METADATA"))
        require(metadata["Metadata-Version"] == "2.4", "METADATA の版が 2.4 でない")
        require(metadata["Name"] == DIST_NAME, f"METADATA の Name が {DIST_NAME} でない")
        require(metadata["Version"] == expected_version, "METADATA の Version が一致しない")
        require(metadata["License-Expression"] == LICENSE_EXPRESSION, "METADATA の License-Expression が違う")
        require(set(metadata.get_all("License-File", [])) == set(OWN_LICENSES), "METADATA の License-File が不足している")
        wheel = BytesParser().parsebytes(archive.read(f"{info}/WHEEL"))
        require(wheel["Root-Is-Purelib"] == "true" and wheel["Tag"] == WHEEL_TAG, "WHEEL メタデータが purelib py3-none-any でない")
        record = list(csv.reader(io.StringIO(archive.read(f"{info}/RECORD").decode("utf-8"))))
        require(len(record) == len(names) and {row[0] for row in record} == set(names), "RECORD に抜けか余分がある")
        for name, digest, size in record:
            if name == f"{info}/RECORD":
                require(not digest and not size, "RECORD 自身のハッシュは空にする")
            else:
                content = archive.read(name)
                actual = base64.urlsafe_b64encode(hashlib.sha256(content).digest()).rstrip(b"=").decode("ascii")
                require(digest == f"sha256={actual}" and size == str(len(content)), f"RECORD の {name} が一致しない")
    return {"wheel": path.name, "version": expected_version, "tag": WHEEL_TAG}


def verify_with_wasm(wasm_path, *, node=None, pyodide_path=None, version=VERSION, source_root=ROOT):
    """実 zumen_abi1.wasm と Node.js・Pyodide wheel で橋渡し契約と代表適合ハッシュを検証する。"""
    node_exe = node or shutil.which("node")
    require(node_exe is not None, "node が見つからない")
    wasm_path = Path(wasm_path).resolve()
    require(wasm_path.is_file(), f"wasm ファイルが見つからない: {wasm_path}")
    spec = representative_conformance_spec(source_root)

    with tempfile.TemporaryDirectory(prefix="zumen-pyodide-verify-") as temporary:
        stage = Path(temporary)
        wheel = build_wheel(stage / "wheels", version=version, source_root=source_root)
        unpacked = stage / "site"
        with zipfile.ZipFile(wheel) as archive:
            archive.extractall(unpacked)
        report_json = stage / "wasm-report.json"
        cmd = [
            node_exe,
            str(source_root / "bindings/python/pyodide/verify.mjs"),
            str(wasm_path),
            "--out-json",
            str(report_json),
            "--wheel",
            str(wheel),
        ]
        if pyodide_path:
            cmd.extend(["--pyodide", str(pyodide_path)])
        subprocess.run(cmd, cwd=source_root, check=True)
        report = json.loads(report_json.read_text(encoding="utf-8"))

        # 生成した wheel から純 Python の zumen.pyodide + read_scene を隔離実行し、実 wasm の応答・blob を照合する
        probe = (
            "import base64, hashlib, json\n"
            "from zumen import ZumenError, read_scene\n"
            "from zumen.pyodide import wrap_js\n"
            f"report = json.loads({json.dumps(json.dumps(report))})\n"
            f"spec = json.loads({json.dumps(json.dumps(spec))})\n"
            "class JsErr(Exception):\n"
            "    def __init__(self, op, code, status, raw_bytes):\n"
            "        self.operation, self.code, self.status, self.bytes = op, code, status, raw_bytes\n"
            "class ReplaySession:\n"
            "    def __init__(self):\n"
            "        self.closed = False\n"
            "        self.pushed = {}\n"
            "        self._blob = base64.b64decode(report['scene_blob_b64'])\n"
            "    def push(self, name, data):\n"
            "        self.pushed[bytes(name).decode('utf-8')] = bytes(data)\n"
            "    def callBytes(self, req):\n"
            "        obj = json.loads(bytes(req).decode('utf-8'))\n"
            "        op = obj['op']\n"
            "        if op == 'capabilities':\n"
            "            return base64.b64decode(report['capabilities_b64'])\n"
            "        if op == 'open' and obj.get('input') == 'missing.dxf':\n"
            "            raise JsErr('zm_call', 1, 'failed', base64.b64decode(report['failed_error_b64']))\n"
            "        if op == 'open':\n"
            "            assert self.pushed[spec['dxf_name']] == spec['dxf_text'].encode('utf-8')\n"
            "            assert self.pushed[spec['palette_name']] == spec['palette_text'].encode('utf-8')\n"
            "            return base64.b64decode(report['open_b64'])\n"
            "        if op == 'scene':\n"
            "            return base64.b64decode(report['scene_response_b64'])\n"
            "        raise AssertionError(f'unexpected op: {op}')\n"
            "    def take(self, blob):\n"
            "        assert blob == 0\n"
            "        return self._blob\n"
            "    def cancel(self): pass\n"
            "    def close(self): self.closed = True\n"
            "class ReplayZumen:\n"
            "    broken = False\n"
            "    def abiVersion(self): return 1\n"
            "    def open(self, options=None): return ReplaySession()\n"
            "z = wrap_js(ReplayZumen())\n"
            "assert z.abi_version() == 1 and not z.broken\n"
            "with z.open() as s:\n"
            "    caps = s.call_bytes(json.dumps(spec['capabilities_request'], separators=(',', ':')))\n"
            "    assert hashlib.sha256(caps).hexdigest() == spec['capabilities_sha256']\n"
            "    s.push(spec['dxf_name'], spec['dxf_text'])\n"
            "    s.push(spec['palette_name'], spec['palette_text'])\n"
            "    opened = s.call_bytes(json.dumps(spec['open_request'], separators=(',', ':')))\n"
            "    assert hashlib.sha256(opened).hexdigest() == spec['open_sha256']\n"
            "    sc_resp = s.call_bytes(json.dumps(spec['scene_request'], separators=(',', ':')))\n"
            "    assert hashlib.sha256(sc_resp).hexdigest() == spec['scene_response_sha256']\n"
            "    blob = s.take(0)\n"
            "    assert hashlib.sha256(blob).hexdigest() == spec['scene_blob_sha256']\n"
            "    scene = read_scene(blob)\n"
            "    assert scene.rows('chunk_origins') == 1 and scene.rows('text_xy') == 1 and scene.rows('point_xy') == 1\n"
            "    try:\n"
            "        s.call({'v': 1, 'op': 'open', 'input': 'missing.dxf'})\n"
            "    except ZumenError as err:\n"
            "        assert err.status == 'failed' and (err.response or {}).get('diagnostics')\n"
            "    else:\n"
            "        raise AssertionError('ZumenError was not raised')\n"
            "assert s.closed\n"
        )
        env = {**os.environ, "PYTHONPATH": str(unpacked), "PYTHONUTF8": "1"}
        subprocess.run([sys.executable, "-c", probe], env=env, check=True)
    return {
        "wheel": f"{WHEEL_PREFIX}-{version}-{WHEEL_TAG}.whl",
        "capabilities_sha256": report["capabilities_sha256"],
        "scene_blob_sha256": report["scene_blob_sha256"],
        "pyodide_runtime_verified": report["pyodide_runtime_verified"],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)

    bw = commands.add_parser("build-wheel")
    bw.add_argument("--version", default=VERSION)
    bw.add_argument("--out", type=Path, required=True)

    vw = commands.add_parser("verify-wheel")
    vw.add_argument("wheel", type=Path)
    vw.add_argument("--version", default=VERSION)

    vm = commands.add_parser("verify-wasm")
    vm.add_argument("wasm", type=Path)
    vm.add_argument("--version", default=VERSION)
    vm.add_argument("--node")
    vm.add_argument("--pyodide")

    args = parser.parse_args()
    if args.command == "build-wheel":
        path = build_wheel(args.out.resolve(), version=args.version)
        print(f"Pyodide wheel を生成・検証した: {path}")
    elif args.command == "verify-wheel":
        info = verify_wheel(args.wheel.resolve(), expected_version=args.version)
        print(f"Pyodide wheel を検証した: {info['wheel']}")
    else:
        summary = verify_with_wasm(
            args.wasm,
            node=args.node,
            pyodide_path=args.pyodide,
            version=args.version,
        )
        print(
            f"Pyodide wheel・wasm 橋渡しを検証した: {summary['wheel']} "
            f"(scene_blob={summary['scene_blob_sha256'][:12]}, pyodide_runtime={summary['pyodide_runtime_verified']})"
        )


if __name__ == "__main__":
    main()
