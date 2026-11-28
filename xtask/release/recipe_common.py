"""conda-forge・Pyodide・vcpkg・Conan 配布レシピ生成・検証の共通補助。"""

import hashlib
import json
import re
import tomllib
from pathlib import Path

from c_package import parse_version
from licenses import ROOT
from package import require

REPO = "zumen-jp/zumen"
HOMEPAGE = "https://zumen.dev"
LICENSE_EXPRESSION = "MIT OR Apache-2.0"
SHA256_HEX = re.compile(r"^[0-9a-f]{64}\Z")
SHA512_HEX = re.compile(r"^[0-9a-f]{128}\Z")


def rust_toolchain_version(source_root=ROOT):
    data = tomllib.loads((source_root / "rust-toolchain.toml").read_text(encoding="utf-8"))
    channel = data["toolchain"]["channel"]
    parse_version(channel)
    return channel


def python_requires(source_root=ROOT):
    data = tomllib.loads((source_root / "bindings/python/pyproject.toml").read_text(encoding="utf-8"))
    return data["project"]["requires-python"]


def version_from_tag(tag):
    require(tag.startswith("v"), f"タグは v で始める: {tag}")
    version = tag[1:]
    parse_version(version)
    return version


def source_archive_url(version, *, repo=REPO):
    parse_version(version)
    return f"https://github.com/{repo}/archive/refs/tags/v{version}.tar.gz"


def normalize_sha256(value, label="SHA-256"):
    normalized = value.strip().lower()
    require(SHA256_HEX.fullmatch(normalized) is not None, f"{label} が 64 桁の 16 進でない: {value!r}")
    return normalized


def normalize_sha512(value, label="SHA-512"):
    normalized = value.strip().lower()
    require(SHA512_HEX.fullmatch(normalized) is not None, f"{label} が 128 桁の 16 進でない: {value!r}")
    return normalized


def hash_file(path, algorithm="sha256"):
    hasher = hashlib.new(algorithm)
    with Path(path).open("rb") as handle:
        for chunk in iter(lambda: handle.read(65536), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def conformance_hashes(source_root=ROOT):
    """bindings/conformance/hashes.txt から (case, step, kind) -> sha256 を読む。"""
    hashes = {}
    path = source_root / "bindings/conformance/hashes.txt"
    for raw in path.read_text(encoding="utf-8").splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split()
        require(len(parts) == 4, f"hashes.txt の行が不正: {raw!r}")
        case, step, kind, digest = parts
        hashes[(case, int(step), kind)] = normalize_sha256(digest, f"hashes.txt {case}:{step}")
    return hashes


def representative_conformance_spec(source_root=ROOT):
    """代表操作（capabilities + scene.json 0..4）の入力と期待ハッシュを返す。"""
    hashes = conformance_hashes(source_root)
    scene_case = json.loads((source_root / "bindings/conformance/cases/scene.json").read_text(encoding="utf-8"))
    steps = scene_case["steps"]
    require(len(steps) >= 5, "scene.json の手順が不足している")
    dxf_push = steps[0]["push"]
    palette_push = steps[1]["push"]
    open_call = steps[2]["call"]
    scene_call = steps[3]["call"]
    return {
        "capabilities_request": {"v": 1, "op": "capabilities"},
        "capabilities_sha256": hashes[("capabilities", 0, "response")],
        "dxf_name": dxf_push["name"],
        "dxf_text": dxf_push["text"],
        "palette_name": palette_push["name"],
        "palette_text": palette_push["text"],
        "open_request": open_call,
        "open_sha256": hashes[("scene", 2, "response")],
        "scene_request": scene_call,
        "scene_response_sha256": hashes[("scene", 3, "response")],
        "scene_blob_sha256": hashes[("scene", 4, "blob")],
    }


def check_text_hygiene(text, label):
    require("\r" not in text and "\t" not in text, f"{label} は LF 改行と半角空白インデントにする")
    require(text.endswith("\n"), f"{label} の末尾に改行がない")
    for line in text.splitlines():
        require(line == line.rstrip(), f"{label} の行末に余分な空白がある: {line!r}")
