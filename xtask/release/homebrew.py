"""Homebrew tap（zumen-jp/tap/zumen）向けの Formula/zumen.rb を決定的に生成・検証する。"""

import argparse
import hashlib
import json
import re
import shutil
import subprocess
from pathlib import Path

from c_package import parse_version
from package import VERSION, read_archive, require, write_archive

REPO = "zumen-jp/zumen"
TAP_REPO = "zumen-jp/homebrew-tap"
HOMEPAGE = "https://zumen.dev"
FORMULA_DESC = "Open-source CAD, BIM, civil, and point-cloud CLI and MCP server"
HOMEBREW_RIDS = ("osx-arm64", "linux-x64", "linux-arm64")
SHA256_HEX = re.compile(r"^[0-9a-f]{64}\Z")


def version_from_tag(tag):
    require(tag.startswith("v"), f"タグは v で始める: {tag}")
    version = tag[1:]
    parse_version(version)
    return version


def release_url(version, rid, *, repo=REPO):
    return f"https://github.com/{repo}/releases/download/v{version}/zumen-{version}-{rid}.tar.gz"


def checksums_from_assets(assets_dir, version):
    digests = {}
    for rid in HOMEBREW_RIDS:
        stem = f"zumen-{version}-{rid}"
        archive = assets_dir / f"{stem}.tar.gz"
        require(archive.is_file(), f"Homebrew 用の CLI アーカイブがない: {archive.name}")
        entries = read_archive(archive)
        for member in ("zumen", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "THIRD_PARTY_LICENSES", "zumen.cdx.json"):
            require(f"{stem}/{member}" in entries, f"{archive.name} に {member} がない")
        digests[rid] = hashlib.sha256(archive.read_bytes()).hexdigest()
    return digests


def normalize_checksums(checksums):
    require(set(checksums) == set(HOMEBREW_RIDS),
            f"Homebrew のチェックサムは {HOMEBREW_RIDS} の 3 対象をそろえる")
    normalized = {}
    for rid in HOMEBREW_RIDS:
        value = checksums[rid].strip().lower()
        require(SHA256_HEX.fullmatch(value) is not None, f"{rid} の SHA-256 が 64 桁の 16 進でない: {value!r}")
        normalized[rid] = value
    require(len(set(normalized.values())) == len(HOMEBREW_RIDS),
            "異なるプラットフォームの SHA-256 が重複している")
    return normalized


def render_formula(version, checksums, *, repo=REPO):
    parse_version(version)
    digests = normalize_checksums(checksums)
    lines = [
        "class Zumen < Formula",
        f'  desc "{FORMULA_DESC}"',
        f'  homepage "{HOMEPAGE}"',
        f'  version "{version}"',
        '  license any_of: ["MIT", "Apache-2.0"]',
        "",
        "  on_macos do",
        "    on_arm do",
        f'      url "{release_url(version, "osx-arm64", repo=repo)}"',
        f'      sha256 "{digests["osx-arm64"]}"',
        "    end",
        "  end",
        "",
        "  on_linux do",
        "    on_intel do",
        f'      url "{release_url(version, "linux-x64", repo=repo)}"',
        f'      sha256 "{digests["linux-x64"]}"',
        "    end",
        "",
        "    on_arm do",
        f'      url "{release_url(version, "linux-arm64", repo=repo)}"',
        f'      sha256 "{digests["linux-arm64"]}"',
        "    end",
        "  end",
        "",
        "  def install",
        '    bin.install "zumen"',
        '    doc.install "README.md"',
        '    prefix.install "LICENSE-MIT", "LICENSE-APACHE", "THIRD_PARTY_LICENSES", "zumen.cdx.json"',
        "  end",
        "",
        "  test do",
        '    assert_match "zumen #{version}", shell_output("#{bin}/zumen --version")',
        '    output = shell_output("#{bin}/zumen capabilities")',
        "    assert_match '\"abi\":1', output",
        "  end",
        "end",
    ]
    return "\n".join(lines) + "\n"


def verify_formula(text, *, expected_version=None, expected_checksums=None, repo=REPO, check_ruby=True):
    require("\r" not in text and "\t" not in text, "Formula は LF 改行と半角空白インデントにする")
    require(text.endswith("\n"), "Formula の末尾に改行がない")

    lines = text.splitlines()
    depth = 0
    for line in lines:
        require(line == line.rstrip(), f"Formula の行末に余分な空白がある: {line!r}")
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        if stripped == "end":
            depth -= 1
            require(depth >= 0, "Formula の end が対応していない")
        elif stripped.startswith(("class ", "def ")) or stripped.endswith(" do"):
            depth += 1
    require(depth == 0, "Formula のブロック（class / def / do / end）が閉じていない")

    desc_match = re.search(r'^  desc "([^"]+)"$', text, re.MULTILINE)
    require(desc_match is not None, "Formula に desc がない")
    desc = desc_match[1]
    require(len(desc) <= 80 and not desc.endswith(".") and not desc.lower().startswith(("zumen", "a ", "an ", "the ")),
            f"Formula の desc が Homebrew 規約に合わない: {desc!r}")

    require(f'  homepage "{HOMEPAGE}"' in lines, "Formula の homepage が違う")
    require('  license any_of: ["MIT", "Apache-2.0"]' in lines, "Formula の license 指定が違う")

    version_match = re.search(r'^  version "([^"]+)"$', text, re.MULTILINE)
    require(version_match is not None, "Formula に version がない")
    version = version_match[1]
    parse_version(version)
    if expected_version is not None:
        require(version == expected_version, f"Formula の version が期待と違う: {version} != {expected_version}")

    # プラットフォームブロック（on_macos/on_arm、on_linux/on_intel、on_linux/on_arm）の url と sha256 を照合する
    found = {}
    context = []
    pending_url = None
    for line in lines:
        stripped = line.strip()
        if stripped in ("on_macos do", "on_linux do", "on_arm do", "on_intel do"):
            context.append(stripped[:-3])
        elif stripped == "end":
            if context:
                context.pop()
            pending_url = None
        elif stripped.startswith('url "') and stripped.endswith('"'):
            pending_url = stripped[5:-1]
        elif stripped.startswith('sha256 "') and stripped.endswith('"'):
            require(pending_url is not None, "sha256 の直前に url がない")
            key = tuple(context)
            require(key not in found, f"同じプラットフォーム定義が重複している: {key}")
            found[key] = (pending_url, stripped[8:-1])
            pending_url = None

    expected_blocks = {
        ("on_macos", "on_arm"): "osx-arm64",
        ("on_linux", "on_intel"): "linux-x64",
        ("on_linux", "on_arm"): "linux-arm64",
    }
    require(set(found) == set(expected_blocks), f"Formula のプラットフォーム定義が不足または過剰: {sorted(found)}")
    extracted = {}
    for block, rid in expected_blocks.items():
        url, digest = found[block]
        require(url == release_url(version, rid, repo=repo), f"{rid} の URL が違う: {url}")
        require(SHA256_HEX.fullmatch(digest) is not None, f"{rid} の SHA-256 が不正: {digest}")
        extracted[rid] = digest
    normalize_checksums(extracted)
    if expected_checksums is not None:
        require(extracted == normalize_checksums(expected_checksums), "Formula の SHA-256 が期待値と一致しない")

    for snippet in (
        'bin.install "zumen"',
        'prefix.install "LICENSE-MIT", "LICENSE-APACHE", "THIRD_PARTY_LICENSES", "zumen.cdx.json"',
        "test do",
    ):
        require(snippet in text, f"Formula に必須の記述がない: {snippet}")

    if check_ruby:
        ruby = shutil.which("ruby")
        if ruby is not None:
            result = subprocess.run([ruby, "-c", "-"], input=text.encode("utf-8"), capture_output=True, check=False)
            require(result.returncode == 0, f"ruby -c が失敗した: {result.stderr.decode('utf-8', 'replace')}")
    return {"version": version, "checksums": extracted}


def generate(version, checksums, output_dir, *, repo=REPO):
    text = render_formula(version, checksums, repo=repo)
    verify_formula(text, expected_version=version, expected_checksums=checksums, repo=repo)
    destination = output_dir / "Formula" / "zumen.rb"
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_bytes(text.encode("utf-8"))
    return destination


def package(version, checksums, output_dir, *, repo=REPO):
    """zumen-homebrew-<バージョン>.tar.gz（Formula/zumen.rb）を決定的に作成・検証する。"""
    text = render_formula(version, checksums, repo=repo)
    verify_formula(text, expected_version=version, expected_checksums=checksums, repo=repo)
    files = {"Formula/zumen.rb": text.encode("utf-8")}
    output_dir = Path(output_dir)
    output_dir.mkdir(parents=True, exist_ok=True)
    archive = output_dir / f"zumen-homebrew-{version}.tar.gz"
    write_archive(archive, files, None)
    packed = read_archive(archive)
    require(packed == files, "Homebrew 用アーカイブの中身が予定と違う")
    verify_formula(packed["Formula/zumen.rb"].decode("utf-8"), expected_version=version, expected_checksums=checksums,
                   repo=repo)
    return archive


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)

    for cmd_name in ("generate", "package"):
        cmd = commands.add_parser(cmd_name)
        cmd.add_argument("--tag", default=f"v{VERSION}")
        source = cmd.add_mutually_exclusive_group(required=True)
        source.add_argument("--assets", type=Path)
        source.add_argument("--checksums", type=Path)
        cmd.add_argument("--out", type=Path, required=True)

    ver = commands.add_parser("verify")
    ver.add_argument("formula", type=Path)
    ver.add_argument("--tag")
    ver.add_argument("--checksums", type=Path)

    args = parser.parse_args()
    if args.command in ("generate", "package"):
        version = version_from_tag(args.tag)
        if args.assets is not None:
            checksums = checksums_from_assets(args.assets.resolve(), version)
        else:
            checksums = json.loads(args.checksums.read_text(encoding="utf-8"))
        if args.command == "generate":
            destination = generate(version, checksums, args.out.resolve())
            print(f"Formula を生成・検証した: {destination}")
        else:
            archive = package(version, checksums, args.out.resolve())
            print(f"Homebrew 用アーカイブを生成・検証した: {archive}")
    else:
        expected_version = version_from_tag(args.tag) if args.tag else None
        expected_checksums = json.loads(args.checksums.read_text(encoding="utf-8")) if args.checksums else None
        info = verify_formula(
            args.formula.read_text(encoding="utf-8"),
            expected_version=expected_version,
            expected_checksums=expected_checksums,
        )
        print(f"Formula を検証した: zumen {info['version']}")


if __name__ == "__main__":
    main()
