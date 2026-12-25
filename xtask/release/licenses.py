"""crate・target ごとの依存のライセンスを作る（決定 0269）。Python 3.11 以降、標準ライブラリだけを使う。"""

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REPOSITORY = "https://github.com/zumen-jp/zumen"
ABOUT_VERSION = "cargo-about 0.9.3"
PLACEHOLDER = re.compile(r"<year>|<copyright holders>|<owner>", re.IGNORECASE)
MANIFESTS = {"abi": "crates/zumen-abi/Cargo.toml", "cli": "bindings/cli/Cargo.toml"}
TARGETS = json.loads((Path(__file__).parent / "targets.json").read_text(encoding="utf-8"))
WASM = "wasm32-unknown-unknown"
MODULES = ("default", "drawing", "bim", "civil", "pointcloud")
SWIFT_SLICES = {"macos-arm64": "aarch64-apple-darwin", "ios-arm64": "aarch64-apple-ios",
                "ios-arm64-simulator": "aarch64-apple-ios-sim"}
SWIFT_LIBRARY = "libzumen_abi1.a"
ANDROID_SLICES = {"arm64-v8a": "aarch64-linux-android", "x86_64": "x86_64-linux-android"}
ANDROID_LIBRARY = "libzumen_abi1.so"


def feature_args(module, package):
    # 名前を crate で限る。限らないと cargo metadata が、同じ名前の feature を workspace の別 member でも有効にする
    return [] if module == "default" else ["--no-default-features", "--features", f"{package}/{module}"]


def wasm_name(module):
    return "zumen_abi1" + ("" if module == "default" else "_" + module) + ".wasm"


# 共有メモリでスレッドを使う図面版（#965）。既定の wasm とは target が違うので、ライセンスと SBOM を別に持つ
WASM_THREADS = "wasm32-wasip1-threads"
# 配る wasm の (module, target, 配るファイル名, licenses/wasm の下のディレクトリ)
WASM_BUILDS = (*((module, WASM, wasm_name(module), "abi" if module == "default" else module) for module in MODULES),
               ("drawing", WASM_THREADS, "zumen_abi1_drawing_threads.wasm", "drawing_threads"))


def license_expression(ids):
    """このリポジトリの選択式を保ち、同梱する第三者のライセンスを AND で併記する。"""
    project = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["license"]
    return " AND ".join([f"({project})", *sorted(set(ids))])


def third_party(data):
    """本文の置換と抜けを拒み、端末のパスを持たない台帳にする。"""
    expected = {
        (entry["package"]["name"], entry["package"]["version"])
        for entry in data["crates"]
        if entry["package"].get("repository") != REPOSITORY
    }
    found = {}
    for license_ in data["licenses"]:
        users = [entry["crate"] for entry in license_["used_by"] if entry["crate"].get("repository") != REPOSITORY]
        if users and PLACEHOLDER.search(license_["text"]):
            raise ValueError("第三者のライセンスが SPDX の定型の文に代わっている。about.toml の clarify を確認する")
        for crate in users:
            found.setdefault((crate["name"], crate["version"]), set()).add(license_["id"])
    if not expected or set(found) != expected:
        raise ValueError("第三者の crate の一覧と、ライセンス本文の一覧が一致しない")
    return [{"name": name, "version": version, "licenses": sorted(ids)} for (name, version), ids in sorted(found.items())]


def cargo_wrapper(directory, target):
    """cargo-about は .cargo/config.toml の rustflags（wasm の +simd128 など）を読まずに cfg を評価するため、
    Cargo 自身の --filter-platform で絞った解決結果を渡し、二重の target 式フィルタを無効にする。
    """
    cargo = shutil.which("cargo") or "cargo"
    script = directory / "cargo_filter.py"
    script.write_text(
        "import json, subprocess, sys\n"
        f"cargo, target = {cargo!r}, {target!r}\n"
        "args = sys.argv[1:]\n"
        "if args and args[0] == 'metadata' and '--filter-platform' not in args:\n"
        "    res = subprocess.run([cargo, *args, '--filter-platform', target], capture_output=True)\n"
        "    if res.returncode != 0:\n"
        "        sys.stderr.buffer.write(res.stderr)\n"
        "        sys.exit(res.returncode)\n"
        "    data = json.loads(res.stdout)\n"
        "    for pkg in data.get('packages', ()):\n"
        "        for dep in pkg.get('dependencies', ()):\n"
        "            dep['target'] = None\n"
        "    for node in data.get('resolve', {}).get('nodes', ()):\n"
        "        for dep in node.get('deps', ()):\n"
        "            for kind in dep.get('dep_kinds', ()):\n"
        "                kind['target'] = None\n"
        "    sys.stdout.buffer.write(json.dumps(data).encode('utf-8'))\n"
        "    sys.exit(0)\n"
        "sys.exit(subprocess.call([cargo, *args]))\n",
        encoding="utf-8",
    )
    if os.name == "nt":
        launcher = directory / "cargo_filter.cmd"
        launcher.write_text(f'@"{sys.executable}" "{script}" %*\r\n', encoding="utf-8")
        return launcher
    launcher = directory / "cargo_filter"
    launcher.write_text(f'#!/bin/sh\nexec "{sys.executable}" "{script}" "$@"\n', encoding="utf-8")
    launcher.chmod(0o755)
    return launcher


def run_about(command, env=None):
    result = subprocess.run(command, cwd=ROOT, env=env, capture_output=True, text=True, encoding="utf-8", check=False)
    if result.returncode:
        raise ValueError("cargo-about が失敗した\n" + result.stderr)
    if re.search(r"WARN|ERROR", result.stderr, re.IGNORECASE):
        raise ValueError("cargo-about が警告を出した。about.toml の clarify とライセンスを確認する\n" + result.stderr)
    return result


def generate(tool, kind, target, output, module="default"):
    output.mkdir(parents=True, exist_ok=True)
    package = "zumen-abi" if kind == "abi" else "zumen-cli"
    args = [tool, "about", "generate", "--config", "about.toml", "--manifest-path", MANIFESTS[kind],
            "--target", target, "--locked", "--fail", *feature_args(module, package)]
    with tempfile.TemporaryDirectory(prefix="zumen-licenses-") as temporary:
        stage = Path(temporary)
        env = {**os.environ, "CARGO": str(cargo_wrapper(stage, target))}
        raw = stage / "raw.json"
        rendered = stage / "licenses.txt"
        run_about([*args, "--format", "json", "--output-file", str(raw)], env)
        dependencies = third_party(json.loads(raw.read_text(encoding="utf-8")))
        run_about([*args, "--output-file", str(rendered), "about.hbs"], env)
        text = rendered.read_text(encoding="utf-8")
        if PLACEHOLDER.search(text) or any(f"- {dep['name']} {dep['version']}" not in text for dep in dependencies):
            raise ValueError("ライセンス本文に定型の文か crate の抜けがある")
        text = f"対象 crate: {package}\n対象 target: {target}\n\n{text}"
        content = text.encode("utf-8")
        info = {
            "package": package, "target": target, "features": module,
            "license_expression": license_expression(license_ for dep in dependencies for license_ in dep["licenses"]),
            "sha256": hashlib.sha256(content).hexdigest(), "dependencies": dependencies,
        }
        (output / "THIRD_PARTY_LICENSES").write_bytes(content)
        (output / "license-info.json").write_text(json.dumps(info, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{package} / {target}: 第三者の crate {len(dependencies)} 件")


def read_info(directory, package=None, target=None, module="default"):
    directory = Path(directory)
    content = (directory / "THIRD_PARTY_LICENSES").read_bytes()
    info = json.loads((directory / "license-info.json").read_text(encoding="utf-8"))
    if hashlib.sha256(content).hexdigest() != info["sha256"]:
        raise ValueError("ライセンス本文のハッシュが台帳と一致しない")
    if package is not None and info["package"] != package:
        raise ValueError("ライセンスの crate が違う")
    if target is not None and info["target"] != target:
        raise ValueError("ライセンスの target が違う")
    if info.get("features") != module:
        raise ValueError("ライセンスの feature が違う")
    if info["license_expression"] != license_expression(license_ for dep in info["dependencies"] for license_ in dep["licenses"]):
        raise ValueError("ライセンスの式が依存の一覧と一致しない")
    return info, content


SCOPES = ("all", "android", "linux-x64-cli")


def planned_targets(output, *, only="all", include_android=False):
    """生成対象 (kind, target, module, directory) の一覧を返す。"""
    if only == "android":
        return [("abi", triple, "default", output / "licenses" / "android" / abi) for abi, triple in ANDROID_SLICES.items()]
    if only == "linux-x64-cli":
        target = next(t for t in TARGETS if t["rid"] == "linux-x64")
        return [("cli", target["target"], "default", output / "licenses" / "native" / "linux-x64" / "cli")]
    if only != "all":
        raise ValueError(f"未対応の生成対象: {only}")

    plan = []
    for module, target, _, directory in WASM_BUILDS:
        plan.append(("abi", target, module, output / "licenses" / "wasm" / directory))
    for target in TARGETS:
        for kind in MANIFESTS:
            plan.append((kind, target["target"], "default", output / "licenses" / "native" / target["rid"] / kind))
    for identifier, triple in SWIFT_SLICES.items():
        plan.append(("abi", triple, "default", output / "licenses" / "swift" / identifier))
    if include_android:
        for abi, triple in ANDROID_SLICES.items():
            plan.append(("abi", triple, "default", output / "licenses" / "android" / abi))
    return plan


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--cargo-about", default=shutil.which("cargo-about"))
    parser.add_argument("--android", action="store_true", help="Android（arm64-v8a・x86_64）用のライセンス本文も生成する")
    parser.add_argument("--only", choices=SCOPES, default="all", help="一部の検証対象だけを生成する")
    args = parser.parse_args()
    if not args.cargo_about or run_about([args.cargo_about, "--version"]).stdout.strip() != ABOUT_VERSION:
        parser.error("cargo-about 0.9.3 を入れ、PATH か --cargo-about で指定する")
    output = args.output.resolve()
    for kind, target, module, directory in planned_targets(output, only=args.only, include_android=args.android):
        generate(args.cargo_about, kind, target, directory, module)
    if args.only == "all":
        shutil.copyfile(output / "licenses" / "wasm" / "abi" / "THIRD_PARTY_LICENSES", output / "THIRD_PARTY_LICENSES")


if __name__ == "__main__":
    main()
