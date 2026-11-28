"""conda-forge 向けのソースビルドレシピ（recipe.yaml・meta.yaml・ビルド/テストスクリプト）を生成・検証する。"""

import argparse
import ast
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from c_package import parse_version
from licenses import ROOT
from package import VERSION, require
from recipe_common import (
    HOMEPAGE,
    LICENSE_EXPRESSION,
    REPO,
    check_text_hygiene,
    hash_file,
    normalize_sha256,
    representative_conformance_spec,
    rust_toolchain_version,
    source_archive_url,
    version_from_tag,
)

SUMMARY = "Python bindings for zumen (CAD, BIM, civil, and point-cloud core)"
DEFAULT_MAINTAINERS = ("zumen-jp",)
VALID_FORMATS = ("rattler", "conda-build", "all")
MAINTAINER_PATTERN = re.compile(r"^[A-Za-z0-9](?:[A-Za-z0-9-]{0,38})\Z")


def normalize_maintainers(maintainers):
    items = tuple(maintainers) if maintainers else DEFAULT_MAINTAINERS
    require(len(items) > 0, "recipe-maintainers を 1 件以上指定する")
    for handle in items:
        require(MAINTAINER_PATTERN.fullmatch(handle) is not None, f"GitHub ハンドルの形式が不正: {handle!r}")
    return items


def render_build_script():
    """conda-forge のビルド工程で zumen-abi をソースビルドし Python パッケージを配置するスクリプト。"""
    return '''"""conda-forge ビルド工程: zumen-abi をソースビルドし site-packages へ zumen を配置する。"""

import base64
import hashlib
import os
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path


def target_library_name(cargo_target):
    target = (cargo_target or "").lower()
    if "windows" in target or (not target and sys.platform == "win32"):
        return "zumen_abi1.dll"
    if "apple" in target or "darwin" in target or (not target and sys.platform == "darwin"):
        return "libzumen_abi1.dylib"
    return "libzumen_abi1.so"


def record_line(rel_path, data):
    digest = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode("ascii")
    return f"{rel_path},sha256={digest},{len(data)}"


def main():
    src_dir = Path(os.environ.get("SRC_DIR", os.getcwd())).resolve()
    sp_dir = Path(os.environ["SP_DIR"]).resolve()
    cargo_target = os.environ.get("CARGO_BUILD_TARGET", "").strip()
    skip_bundle = os.environ.get("ZUMEN_CONDA_SKIP_LICENSE_BUNDLE", "") == "1"
    prebuilt = os.environ.get("ZUMEN_CONDA_PREBUILT_LIBRARY", "").strip()

    if not skip_bundle:
        subprocess.run(
            ["cargo-bundle-licenses", "--format", "yaml", "--output", str(src_dir / "THIRDPARTY.yml")],
            cwd=src_dir,
            check=True,
        )

    lib_name = target_library_name(cargo_target)
    if prebuilt:
        built_lib = Path(prebuilt).resolve()
        if not built_lib.is_file():
            raise FileNotFoundError(f"指定したライブラリが見つからない: {built_lib}")
    else:
        env = dict(os.environ)
        if ("apple-darwin" in cargo_target or (not cargo_target and sys.platform == "darwin")):
            env.setdefault("MACOSX_DEPLOYMENT_TARGET", "14.0")
        cmd = ["cargo", "build", "--release", "--locked", "-p", "zumen-abi"]
        if cargo_target:
            cmd.extend(["--target", cargo_target])
        subprocess.run(cmd, cwd=src_dir, env=env, check=True)
        target_root = Path(env.get("CARGO_TARGET_DIR", src_dir / "target"))
        built_lib = (target_root / cargo_target / "release" / lib_name) if cargo_target else (target_root / "release" / lib_name)
        if not built_lib.is_file():
            raise FileNotFoundError(f"ビルド済みライブラリが見つからない: {built_lib}")

    py_dir = src_dir / "bindings" / "python"
    project = tomllib.loads((py_dir / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    name = project["name"]
    version = project["version"]
    readme = (py_dir / "README.md").read_text(encoding="utf-8")

    pkg_dest = sp_dir / "zumen"
    native_dest = pkg_dest / "_native"
    dist_info = sp_dir / f"{name}-{version}.dist-info"
    licenses_dest = dist_info / "licenses"
    if pkg_dest.exists():
        shutil.rmtree(pkg_dest)
    if dist_info.exists():
        shutil.rmtree(dist_info)
    native_dest.mkdir(parents=True, exist_ok=True)
    licenses_dest.mkdir(parents=True, exist_ok=True)

    installed = []
    for src_py in sorted((py_dir / "zumen").glob("*.py")):
        data = src_py.read_bytes()
        (pkg_dest / src_py.name).write_bytes(data)
        installed.append((f"zumen/{src_py.name}", data))

    lib_bytes = built_lib.read_bytes()
    (native_dest / lib_name).write_bytes(lib_bytes)
    installed.append((f"zumen/_native/{lib_name}", lib_bytes))

    license_files = ["LICENSE-MIT", "LICENSE-APACHE"]
    for lic in license_files:
        data = (src_dir / lic).read_bytes()
        (licenses_dest / lic).write_bytes(data)
        installed.append((f"{dist_info.name}/licenses/{lic}", data))
    third_party = src_dir / "THIRDPARTY.yml"
    if third_party.is_file():
        data = third_party.read_bytes()
        (licenses_dest / "THIRDPARTY.yml").write_bytes(data)
        installed.append((f"{dist_info.name}/licenses/THIRDPARTY.yml", data))
        license_files.append("THIRDPARTY.yml")

    metadata_lines = [
        "Metadata-Version: 2.4",
        f"Name: {name}",
        f"Version: {version}",
        f"Summary: {project['description']}",
        f"License-Expression: {project['license']}",
        *(f"License-File: {lic}" for lic in license_files),
        f"Requires-Python: {project['requires-python']}",
        *(f"Classifier: {c}" for c in project.get("classifiers", [])),
        *(f"Project-URL: {k}, {v}" for k, v in project.get("urls", {}).items()),
        "Description-Content-Type: text/markdown",
        "",
        readme,
    ]
    metadata_bytes = ("\\n".join(metadata_lines)).encode("utf-8")
    (dist_info / "METADATA").write_bytes(metadata_bytes)
    installed.append((f"{dist_info.name}/METADATA", metadata_bytes))

    installer_bytes = b"conda\\n"
    (dist_info / "INSTALLER").write_bytes(installer_bytes)
    installed.append((f"{dist_info.name}/INSTALLER", installer_bytes))

    records = [record_line(rel, data) for rel, data in installed]
    records.append(f"{dist_info.name}/RECORD,,")
    (dist_info / "RECORD").write_bytes(("\\n".join(records) + "\\n").encode("utf-8"))


if __name__ == "__main__":
    main()
'''


def render_run_test(version, *, source_root=ROOT):
    """パッケージ導入後の代表操作と共通適合ハッシュ照合スクリプト（run_test.py）。"""
    parse_version(version)
    spec = representative_conformance_spec(source_root)
    return (
        '"""conda-forge パッケージ導入後の代表操作・適合ハッシュ検査（生成ファイル）。"""\n\n'
        "import hashlib\n"
        "import json\n"
        "from zumen import ABI_VERSION, VERSION, ZumenError, load, read_scene\n\n"
        f"EXPECTED_VERSION = {version!r}\n"
        f"EXPECTED_CAPS_SHA256 = {spec['capabilities_sha256']!r}\n"
        f"EXPECTED_OPEN_SHA256 = {spec['open_sha256']!r}\n"
        f"EXPECTED_SCENE_RESP_SHA256 = {spec['scene_response_sha256']!r}\n"
        f"EXPECTED_SCENE_BLOB_SHA256 = {spec['scene_blob_sha256']!r}\n"
        f"DXF_NAME = {spec['dxf_name']!r}\n"
        f"DXF_TEXT = {spec['dxf_text']!r}\n"
        f"PALETTE_NAME = {spec['palette_name']!r}\n"
        f"PALETTE_TEXT = {spec['palette_text']!r}\n"
        f"OPEN_REQUEST = {json.dumps(spec['open_request'], ensure_ascii=False, sort_keys=True)}\n"
        f"SCENE_REQUEST = {json.dumps(spec['scene_request'], ensure_ascii=False, sort_keys=True)}\n\n"
        "def sha256_hex(data: bytes) -> str:\n"
        "    return hashlib.sha256(data).hexdigest()\n\n"
        "def dumps(obj) -> bytes:\n"
        '    return json.dumps(obj, ensure_ascii=False, separators=(",", ":")).encode("utf-8")\n\n'
        "def main() -> None:\n"
        "    assert VERSION == EXPECTED_VERSION, f'unexpected VERSION: {VERSION}'\n"
        "    z = load()\n"
        "    assert z.abi_version() == ABI_VERSION == 1\n"
        "    with z.open() as session:\n"
        '        caps_bytes = session.call_bytes(dumps({"v": 1, "op": "capabilities"}))\n'
        "        caps = json.loads(caps_bytes)\n"
        '        assert caps["result"]["abi"] == 1\n'
        '        assert caps["result"]["package"] == EXPECTED_VERSION\n'
        "        assert sha256_hex(caps_bytes) == EXPECTED_CAPS_SHA256, 'capabilities hash mismatch'\n\n"
        '        session.push(DXF_NAME, DXF_TEXT.encode("utf-8"))\n'
        '        session.push(PALETTE_NAME, PALETTE_TEXT.encode("utf-8"))\n'
        "        open_bytes = session.call_bytes(dumps(OPEN_REQUEST))\n"
        "        assert sha256_hex(open_bytes) == EXPECTED_OPEN_SHA256, 'open hash mismatch'\n"
        "        scene_bytes = session.call_bytes(dumps(SCENE_REQUEST))\n"
        "        assert sha256_hex(scene_bytes) == EXPECTED_SCENE_RESP_SHA256, 'scene response hash mismatch'\n"
        "        blob = session.take(0)\n"
        "        assert sha256_hex(blob) == EXPECTED_SCENE_BLOB_SHA256, 'scene blob hash mismatch'\n"
        "        scene = read_scene(blob)\n"
        '        assert scene.rows("chunk_origins") == 1\n'
        '        assert scene.rows("text_xy") == 1\n'
        '        assert scene.rows("point_xy") == 1\n\n'
        "        try:\n"
        '            session.call({"v": 1, "op": "open", "input": "missing.dxf"})\n'
        "        except ZumenError as err:\n"
        '            assert err.status == "failed" and (err.response or {}).get("diagnostics")\n'
        "        else:\n"
        "            raise AssertionError('missing input did not raise ZumenError')\n\n"
        '    print(f"zumen {VERSION}: conda-forge smoke + conformance hash checks passed")\n\n'
        'if __name__ == "__main__":\n'
        "    main()\n"
    )


def render_rattler_recipe(version, source_sha256, *, repo=REPO, maintainers=DEFAULT_MAINTAINERS, source_root=ROOT):
    parse_version(version)
    digest = normalize_sha256(source_sha256, "source sha256")
    rust_ver = rust_toolchain_version(source_root)
    handles = normalize_maintainers(maintainers)
    lines = [
        "schema_version: 1",
        "",
        "context:",
        "  name: zumen",
        f'  version: "{version}"',
        "",
        "package:",
        "  name: ${{ name|lower }}",
        "  version: ${{ version }}",
        "",
        "source:",
        f"  url: https://github.com/{repo}/archive/refs/tags/v${{{{ version }}}}.tar.gz",
        f"  sha256: {digest}",
        "",
        "build:",
        "  number: 0",
        "  skip:",
        '    - match(python, "<3.12")',
        "    - osx and x86_64",
        "    - not (x86_64 or arm64 or aarch64)",
        "  script:",
        "    - python ${{ RECIPE_DIR }}/build_zumen.py",
        "",
        "requirements:",
        "  build:",
        "    - ${{ compiler('c') }}",
        "    - ${{ stdlib('c') }}",
        f"    - ${{{{ compiler('rust') }}}} >={rust_ver}",
        "    - cargo-bundle-licenses",
        "    - if: build_platform != target_platform",
        "      then:",
        "        - python",
        "        - cross-python_${{ target_platform }}",
        "  host:",
        "    - python",
        "  run:",
        "    - python",
        "",
        "tests:",
        "  - python:",
        "      imports:",
        "        - zumen",
        "      pip_check: true",
        "  - files:",
        "      recipe:",
        "        - run_test.py",
        "    script:",
        "      - python run_test.py",
        "",
        "about:",
        f"  homepage: {HOMEPAGE}",
        f"  repository: https://github.com/{repo}",
        f"  documentation: https://github.com/{repo}/blob/v${{{{ version }}}}/bindings/python/README.md",
        f"  license: {LICENSE_EXPRESSION}",
        "  license_file:",
        "    - LICENSE-MIT",
        "    - LICENSE-APACHE",
        "    - THIRDPARTY.yml",
        f'  summary: "{SUMMARY}"',
        "  description: |",
        "    zumen reads, inspects, and writes CAD, BIM, civil, and point-cloud data",
        "    through a single deterministic Rust core and C ABI.",
        "",
        "extra:",
        "  recipe-maintainers:",
        *(f"    - {handle}" for handle in handles),
    ]
    return "\n".join(lines) + "\n"


def render_meta_yaml(version, source_sha256, *, repo=REPO, maintainers=DEFAULT_MAINTAINERS, source_root=ROOT):
    parse_version(version)
    digest = normalize_sha256(source_sha256, "source sha256")
    rust_ver = rust_toolchain_version(source_root)
    handles = normalize_maintainers(maintainers)
    lines = [
        '{% set name = "zumen" %}',
        f'{{% set version = "{version}" %}}',
        "",
        "package:",
        "  name: {{ name|lower }}",
        "  version: {{ version }}",
        "",
        "source:",
        f"  url: https://github.com/{repo}/archive/refs/tags/v{{{{ version }}}}.tar.gz",
        f"  sha256: {digest}",
        "",
        "build:",
        "  number: 0",
        "  skip: true  # [py<312 or (osx and x86_64) or not (x86_64 or arm64 or aarch64)]",
        "",
        "requirements:",
        "  build:",
        "    - {{ compiler('c') }}",
        "    - {{ stdlib('c') }}",
        f"    - {{{{ compiler('rust') }}}} >={rust_ver}",
        "    - cargo-bundle-licenses",
        "    - python                                 # [build_platform != target_platform]",
        "    - cross-python_{{ target_platform }}     # [build_platform != target_platform]",
        "  host:",
        "    - python",
        "  run:",
        "    - python",
        "",
        "test:",
        "  imports:",
        "    - zumen",
        "  requires:",
        "    - pip",
        "  commands:",
        "    - pip check",
        "",
        "about:",
        f"  home: {HOMEPAGE}",
        f"  dev_url: https://github.com/{repo}",
        f"  doc_url: https://github.com/{repo}/blob/v{{{{ version }}}}/bindings/python/README.md",
        f"  license: {LICENSE_EXPRESSION}",
        "  license_file:",
        "    - LICENSE-MIT",
        "    - LICENSE-APACHE",
        "    - THIRDPARTY.yml",
        f'  summary: "{SUMMARY}"',
        "  description: |",
        "    zumen reads, inspects, and writes CAD, BIM, civil, and point-cloud data",
        "    through a single deterministic Rust core and C ABI.",
        "",
        "extra:",
        "  recipe-maintainers:",
        *(f"    - {handle}" for handle in handles),
    ]
    return "\n".join(lines) + "\n"


def render_build_sh():
    return (
        "#!/usr/bin/env bash\n"
        "set -euo pipefail\n"
        '"${PYTHON}" "${RECIPE_DIR}/build_zumen.py"\n'
    )


def render_bld_bat():
    return (
        "@echo off\n"
        '"%PYTHON%" "%RECIPE_DIR%\\build_zumen.py"\n'
        "if errorlevel 1 exit 1\n"
    )


def render_recipe_files(version, source_sha256, *, fmt="rattler", repo=REPO,
                        maintainers=DEFAULT_MAINTAINERS, source_root=ROOT):
    require(fmt in ("rattler", "conda-build"), f"未対応のレシピ形式: {fmt}")
    files = {
        "build_zumen.py": render_build_script(),
        "run_test.py": render_run_test(version, source_root=source_root),
    }
    if fmt == "rattler":
        files["recipe.yaml"] = render_rattler_recipe(
            version, source_sha256, repo=repo, maintainers=maintainers, source_root=source_root
        )
    else:
        files["meta.yaml"] = render_meta_yaml(
            version, source_sha256, repo=repo, maintainers=maintainers, source_root=source_root
        )
        files["build.sh"] = render_build_sh()
        files["bld.bat"] = render_bld_bat()
    return files


def verify_recipe_files(files, *, expected_version=None, expected_sha256=None, repo=REPO, source_root=ROOT):
    has_rattler = "recipe.yaml" in files
    has_legacy = "meta.yaml" in files
    require(has_rattler ^ has_legacy, "1 つのレシピディレクトリには recipe.yaml か meta.yaml のどちらか一方だけを置く")
    fmt = "rattler" if has_rattler else "conda-build"
    expected_keys = {"recipe.yaml", "build_zumen.py", "run_test.py"} if fmt == "rattler" else {
        "meta.yaml", "build_zumen.py", "run_test.py", "build.sh", "bld.bat"
    }
    require(set(files) == expected_keys, f"conda-forge レシピのファイル構成が違う: {sorted(files)}")

    for name, text in files.items():
        check_text_hygiene(text, name)

    # Python スクリプトの構文と必須要素を確認
    for py_name in ("build_zumen.py", "run_test.py"):
        tree = ast.parse(files[py_name], filename=py_name)
        compile(tree, py_name, "exec")
    require('"cargo", "build"' in files["build_zumen.py"] and "cargo-bundle-licenses" in files["build_zumen.py"],
            "build_zumen.py にソースビルドとライセンス収集の手順がない")
    require("EXPECTED_SCENE_BLOB_SHA256" in files["run_test.py"] and "read_scene" in files["run_test.py"],
            "run_test.py に代表操作とハッシュ照合がない")

    rust_ver = rust_toolchain_version(source_root)
    if fmt == "rattler":
        yaml_text = files["recipe.yaml"]
        require(yaml_text.startswith("schema_version: 1\n"), "recipe.yaml の先頭が schema_version: 1 でない")
        ver_match = re.search(r'^  version: "([^"]+)"$', yaml_text, re.MULTILINE)
        require(ver_match is not None, "recipe.yaml に version がない")
        version = ver_match[1]
        expected_url = f"https://github.com/{repo}/archive/refs/tags/v${{{{ version }}}}.tar.gz"
        for snippet in (
            f"  url: {expected_url}",
            '    - match(python, "<3.12")',
            "    - osx and x86_64",
            "    - ${{ compiler('c') }}",
            "    - ${{ stdlib('c') }}",
            f"    - ${{{{ compiler('rust') }}}} >={rust_ver}",
            "    - cargo-bundle-licenses",
            "        - zumen",
            "      pip_check: true",
            "      - python run_test.py",
            f"  license: {LICENSE_EXPRESSION}",
            "    - LICENSE-MIT",
            "    - LICENSE-APACHE",
            "    - THIRDPARTY.yml",
            "  recipe-maintainers:",
        ):
            require(snippet in yaml_text, f"recipe.yaml に必須の記述がない: {snippet}")
    else:
        yaml_text = files["meta.yaml"]
        ver_match = re.search(r'^\{% set version = "([^"]+)" %\}$', yaml_text, re.MULTILINE)
        require(ver_match is not None, "meta.yaml に version がない")
        version = ver_match[1]
        expected_url = f"https://github.com/{repo}/archive/refs/tags/v{{{{ version }}}}.tar.gz"
        for snippet in (
            f"  url: {expected_url}",
            "skip: true  # [py<312 or (osx and x86_64) or not (x86_64 or arm64 or aarch64)]",
            "    - {{ compiler('c') }}",
            "    - {{ stdlib('c') }}",
            f"    - {{{{ compiler('rust') }}}} >={rust_ver}",
            "    - cargo-bundle-licenses",
            "    - zumen",
            "    - pip check",
            f"  license: {LICENSE_EXPRESSION}",
            "    - LICENSE-MIT",
            "    - LICENSE-APACHE",
            "    - THIRDPARTY.yml",
            "  recipe-maintainers:",
        ):
            require(snippet in yaml_text, f"meta.yaml に必須の記述がない: {snippet}")
        require("build_zumen.py" in files["build.sh"] and "build_zumen.py" in files["bld.bat"],
                "build.sh / bld.bat が build_zumen.py を呼んでいない")

    parse_version(version)
    if expected_version is not None:
        require(version == expected_version, f"バージョンが期待と違う: {version} != {expected_version}")
    sha_match = re.search(r"^  sha256: ([0-9a-fA-F]+)$", yaml_text, re.MULTILINE)
    require(sha_match is not None, "レシピに sha256 がない")
    digest = normalize_sha256(sha_match[1], "recipe sha256")
    require(sha_match[1] == digest, "レシピの sha256 は小文字 16 進にする")
    if expected_sha256 is not None:
        require(digest == normalize_sha256(expected_sha256), "レシピの sha256 が期待値と一致しない")
    require(f"EXPECTED_VERSION = {version!r}" in files["run_test.py"], "run_test.py の期待バージョンが一致しない")
    return {"format": fmt, "version": version, "sha256": digest, "source_url": source_archive_url(version, repo=repo)}


def generate(version, source_sha256, output_dir, *, fmt="rattler", repo=REPO,
             maintainers=DEFAULT_MAINTAINERS, source_root=ROOT):
    require(fmt in VALID_FORMATS, f"未対応の形式: {fmt}")
    targets = ("rattler", "conda-build") if fmt == "all" else (fmt,)
    written = []
    for target_fmt in targets:
        files = render_recipe_files(
            version, source_sha256, fmt=target_fmt, repo=repo, maintainers=maintainers, source_root=source_root
        )
        verify_recipe_files(files, expected_version=version, expected_sha256=source_sha256,
                            repo=repo, source_root=source_root)
        dest_dir = (output_dir / target_fmt / "recipes" / "zumen") if fmt == "all" else (output_dir / "recipes" / "zumen")
        dest_dir.mkdir(parents=True, exist_ok=True)
        for name, content in sorted(files.items()):
            path = dest_dir / name
            path.write_bytes(content.encode("utf-8"))
            if name == "build.sh" and os.name != "nt":
                path.chmod(0o755)
        written.append(dest_dir)
    return written


def verify_local_build(recipe_dir, *, prebuilt_library=None, run_conformance=False, source_root=ROOT):
    """conda-forge ビルドスクリプト（build_zumen.py）と run_test.py を手元の Python で実実行する。"""
    recipe_dir = Path(recipe_dir).resolve()
    files = {p.name: p.read_text(encoding="utf-8") for p in sorted(recipe_dir.iterdir()) if p.is_file()}
    info = verify_recipe_files(files, source_root=source_root)

    with tempfile.TemporaryDirectory(prefix="zumen-conda-local-") as temporary:
        sp_dir = Path(temporary) / "site-packages"
        sp_dir.mkdir(parents=True)
        env = {
            **os.environ,
            "SRC_DIR": str(source_root),
            "SP_DIR": str(sp_dir),
            "ZUMEN_CONDA_SKIP_LICENSE_BUNDLE": "1",
        }
        if prebuilt_library is not None:
            env["ZUMEN_CONDA_PREBUILT_LIBRARY"] = str(Path(prebuilt_library).resolve())
        subprocess.run([sys.executable, str(recipe_dir / "build_zumen.py")], env=env, check=True)

        test_env = {**os.environ, "PYTHONPATH": str(sp_dir), "PYTHONUTF8": "1"}
        subprocess.run([sys.executable, str(recipe_dir / "run_test.py")], env=test_env, check=True)

        if run_conformance:
            native_libs = list((sp_dir / "zumen" / "_native").iterdir())
            require(len(native_libs) == 1, "配置先の zumen/_native に共有ライブラリが 1 つでない")
            subprocess.run(
                [sys.executable, str(source_root / "bindings/python/tests/conformance.py"), str(native_libs[0])],
                env=test_env,
                check=True,
            )
    return info


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)

    gen = commands.add_parser("generate")
    gen.add_argument("--tag", default=f"v{VERSION}")
    source = gen.add_mutually_exclusive_group(required=True)
    source.add_argument("--source-sha256")
    source.add_argument("--source-archive", type=Path)
    gen.add_argument("--format", choices=VALID_FORMATS, default="rattler")
    gen.add_argument("--maintainer", action="append", dest="maintainers")
    gen.add_argument("--out", type=Path, required=True)

    ver = commands.add_parser("verify")
    ver.add_argument("directory", type=Path)
    ver.add_argument("--tag")
    ver.add_argument("--source-sha256")

    local = commands.add_parser("verify-local")
    local.add_argument("directory", type=Path)
    local.add_argument("--prebuilt-library", type=Path)
    local.add_argument("--conformance", action="store_true")

    args = parser.parse_args()
    if args.command == "generate":
        version = version_from_tag(args.tag)
        digest = hash_file(args.source_archive, "sha256") if args.source_archive else args.source_sha256
        written = generate(version, digest, args.out.resolve(), fmt=args.format, maintainers=args.maintainers)
        for path in written:
            print(f"conda-forge レシピを生成・検証した: {path}")
    elif args.command == "verify":
        directory = args.directory.resolve()
        files = {p.name: p.read_text(encoding="utf-8") for p in sorted(directory.iterdir()) if p.is_file()}
        expected_version = version_from_tag(args.tag) if args.tag else None
        info = verify_recipe_files(files, expected_version=expected_version, expected_sha256=args.source_sha256)
        print(f"conda-forge レシピを検証した: {info['format']} zumen {info['version']}")
    else:
        info = verify_local_build(
            args.directory,
            prebuilt_library=args.prebuilt_library,
            run_conformance=args.conformance,
        )
        print(f"conda-forge ローカル配置と代表操作を検証した: zumen {info['version']}")


if __name__ == "__main__":
    main()
