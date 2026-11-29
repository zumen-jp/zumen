"""winget（zumen-jp.zumen）向けの version / defaultLocale / locale / installer YAML を決定的に生成・検証する。"""

import argparse
import hashlib
import json
import re
from pathlib import Path

from c_package import parse_version
from package import VERSION, read_archive, require, write_archive

REPO = "zumen-jp/zumen"
PACKAGE_ID = "zumen-jp.zumen"
MANIFEST_VERSION = "1.28.0"
MINIMUM_OS_VERSION = "10.0.20348.0"
WINGET_TARGETS = (("x64", "win-x64"), ("arm64", "win-arm64"))
SHA256_UPPER = re.compile(r"^[0-9A-F]{64}\Z")
SHORT_DESCRIPTION_EN = "Open-source CAD, BIM, civil, and point-cloud CLI and MCP server"
SHORT_DESCRIPTION_JA = "日本の建設データ（図面・BIM・土木・点群）を扱う CLI と MCP サーバー"
TAGS = ("cad", "dxf", "dwg", "sxf", "jww", "bim", "ifc", "cli", "mcp")


def version_from_tag(tag):
    require(tag.startswith("v"), f"タグは v で始める: {tag}")
    version = tag[1:]
    parse_version(version)
    return version


def manifest_rel_dir(version):
    parse_version(version)
    return Path("manifests") / PACKAGE_ID[0].lower() / "zumen-jp" / "zumen" / version


def release_url(version, rid, *, repo=REPO):
    return f"https://github.com/{repo}/releases/download/v{version}/zumen-{version}-{rid}.zip"


def checksums_from_assets(assets_dir, version):
    digests = {}
    for _, rid in WINGET_TARGETS:
        stem = f"zumen-{version}-{rid}"
        archive = assets_dir / f"{stem}.zip"
        require(archive.is_file(), f"winget 用の CLI アーカイブがない: {archive.name}")
        entries = read_archive(archive)
        for member in ("zumen.exe", "LICENSE-MIT", "LICENSE-APACHE", "THIRD_PARTY_LICENSES", "zumen.exe.cdx.json"):
            require(f"{stem}/{member}" in entries, f"{archive.name} に {member} がない")
        digests[rid] = hashlib.sha256(archive.read_bytes()).hexdigest().upper()
    return digests


def normalize_checksums(checksums):
    expected_rids = tuple(rid for _, rid in WINGET_TARGETS)
    require(set(checksums) == set(expected_rids),
            f"winget のチェックサムは {expected_rids} の 2 対象をそろえる")
    normalized = {}
    for rid in expected_rids:
        value = checksums[rid].strip().upper()
        require(SHA256_UPPER.fullmatch(value) is not None, f"{rid} の SHA-256 が 64 桁の 16 進でない: {value!r}")
        normalized[rid] = value
    require(len(set(normalized.values())) == len(expected_rids),
            "異なるアーキテクチャの SHA-256 が重複している")
    return normalized


def render_manifests(version, checksums, *, repo=REPO):
    parse_version(version)
    digests = normalize_checksums(checksums)

    version_yaml = "\n".join([
        f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.version.{MANIFEST_VERSION}.schema.json",
        "",
        f"PackageIdentifier: {PACKAGE_ID}",
        f"PackageVersion: {version}",
        "DefaultLocale: en-US",
        "ManifestType: version",
        f"ManifestVersion: {MANIFEST_VERSION}",
    ]) + "\n"

    default_locale_yaml = "\n".join([
        f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.defaultLocale.{MANIFEST_VERSION}.schema.json",
        "",
        f"PackageIdentifier: {PACKAGE_ID}",
        f"PackageVersion: {version}",
        "PackageLocale: en-US",
        "Publisher: zumen-jp",
        "PublisherUrl: https://zumen.dev",
        f"PublisherSupportUrl: https://github.com/{repo}/issues",
        "PackageName: zumen",
        f"PackageUrl: https://github.com/{repo}",
        "License: MIT OR Apache-2.0",
        f"LicenseUrl: https://github.com/{repo}/blob/v{version}/LICENSE-MIT",
        f"ShortDescription: {SHORT_DESCRIPTION_EN}",
        f"ReleaseNotesUrl: https://github.com/{repo}/releases/tag/v{version}",
        "Tags:",
        *(f"- {tag}" for tag in TAGS),
        "ManifestType: defaultLocale",
        f"ManifestVersion: {MANIFEST_VERSION}",
    ]) + "\n"

    ja_locale_yaml = "\n".join([
        f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.locale.{MANIFEST_VERSION}.schema.json",
        "",
        f"PackageIdentifier: {PACKAGE_ID}",
        f"PackageVersion: {version}",
        "PackageLocale: ja-JP",
        "Publisher: zumen-jp",
        "PublisherUrl: https://zumen.dev",
        f"PublisherSupportUrl: https://github.com/{repo}/issues",
        "PackageName: zumen",
        f"PackageUrl: https://github.com/{repo}",
        f"ShortDescription: {SHORT_DESCRIPTION_JA}",
        f"ReleaseNotesUrl: https://github.com/{repo}/releases/tag/v{version}",
        "ManifestType: locale",
        f"ManifestVersion: {MANIFEST_VERSION}",
    ]) + "\n"

    installer_lines = [
        f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.installer.{MANIFEST_VERSION}.schema.json",
        "",
        f"PackageIdentifier: {PACKAGE_ID}",
        f"PackageVersion: {version}",
        f"MinimumOSVersion: {MINIMUM_OS_VERSION}",
        "InstallerType: zip",
        "NestedInstallerType: portable",
        "Installers:",
    ]
    for arch, rid in WINGET_TARGETS:
        installer_lines.extend([
            f"- Architecture: {arch}",
            f"  InstallerUrl: {release_url(version, rid, repo=repo)}",
            f"  InstallerSha256: {digests[rid]}",
            "  NestedInstallerFiles:",
            f"  - RelativeFilePath: zumen-{version}-{rid}\\zumen.exe",
            "    PortableCommandAlias: zumen",
        ])
    installer_lines.extend([
        "ManifestType: installer",
        f"ManifestVersion: {MANIFEST_VERSION}",
    ])
    installer_yaml = "\n".join(installer_lines) + "\n"

    return {
        f"{PACKAGE_ID}.yaml": version_yaml,
        f"{PACKAGE_ID}.locale.en-US.yaml": default_locale_yaml,
        f"{PACKAGE_ID}.locale.ja-JP.yaml": ja_locale_yaml,
        f"{PACKAGE_ID}.installer.yaml": installer_yaml,
    }


def parse_manifest_yaml(text):
    """winget マニフェストの限定 YAML 構文を厳格に読む（標準ライブラリのみ）。"""
    require("\r" not in text and "\t" not in text, "winget YAML は LF 改行と半角空白インデントにする")
    require(text.endswith("\n"), "winget YAML の末尾に改行がない")
    lines = text.splitlines()
    require(lines and lines[0].startswith("# yaml-language-server: $schema="),
            "winget YAML の先頭にスキーマ宣言コメントがない")
    schema = lines[0].removeprefix("# yaml-language-server: $schema=").strip()

    data = {}
    index = 1
    while index < len(lines):
        line = lines[index]
        require(line == line.rstrip(), f"winget YAML の行末に余分な空白がある: {line!r}")
        if not line or line.startswith("#"):
            index += 1
            continue
        require(not line.startswith(" "), f"想定外のインデントがある: {line!r}")
        key, sep, value = line.partition(":")
        require(sep == ":" and key and " " not in key, f"YAML キーの形式が不正: {line!r}")
        require(key not in data, f"YAML キーが重複している: {key}")
        value = value.strip()
        index += 1
        if value:
            data[key] = value
            continue
        # 値がない場合はシーケンス（Tags または Installers）
        items = []
        while index < len(lines):
            sub = lines[index]
            if not sub or sub.startswith("#"):
                index += 1
                continue
            if not sub.startswith("- "):
                break
            entry_text = sub[2:]
            if ":" not in entry_text:
                items.append(entry_text)
                index += 1
                continue
            entry = {}
            ek, _, ev = entry_text.partition(":")
            entry[ek.strip()] = ev.strip()
            index += 1
            while index < len(lines) and lines[index].startswith("  "):
                nested_line = lines[index][2:]
                if nested_line.startswith("- "):
                    break
                nk, nsep, nv = nested_line.partition(":")
                require(nsep == ":", f"ネストした YAML の形式が不正: {lines[index]!r}")
                nk = nk.strip()
                nv = nv.strip()
                require(nk not in entry, f"ネストした YAML キーが重複している: {nk}")
                index += 1
                if nv:
                    entry[nk] = nv
                else:
                    sub_items = []
                    while index < len(lines) and lines[index].startswith("  - "):
                        sub_entry = {}
                        sk, ssep, sv = lines[index][4:].partition(":")
                        require(ssep == ":", f"ネストしたリストの形式が不正: {lines[index]!r}")
                        sub_entry[sk.strip()] = sv.strip()
                        index += 1
                        while index < len(lines) and lines[index].startswith("    "):
                            sk2, ssep2, sv2 = lines[index][4:].partition(":")
                            require(ssep2 == ":", f"ネストした項目の形式が不正: {lines[index]!r}")
                            sub_entry[sk2.strip()] = sv2.strip()
                            index += 1
                        sub_items.append(sub_entry)
                    require(sub_items, f"{nk} のリストが空")
                    entry[nk] = sub_items
            items.append(entry)
        require(items, f"{key} の値が空")
        data[key] = items
    return schema, data


def verify_manifests(files, *, expected_version=None, expected_checksums=None, repo=REPO):
    expected_names = {
        f"{PACKAGE_ID}.yaml",
        f"{PACKAGE_ID}.locale.en-US.yaml",
        f"{PACKAGE_ID}.locale.ja-JP.yaml",
        f"{PACKAGE_ID}.installer.yaml",
    }
    require(set(files) == expected_names, f"winget マニフェストのファイル構成が違う: {sorted(files)}")

    parsed = {}
    for name, text in files.items():
        parsed[name] = parse_manifest_yaml(text)

    ver_schema, ver = parsed[f"{PACKAGE_ID}.yaml"]
    require(ver_schema == f"https://aka.ms/winget-manifest.version.{MANIFEST_VERSION}.schema.json",
            "version マニフェストのスキーマ URL が違う")
    require(ver.get("ManifestType") == "version" and ver.get("DefaultLocale") == "en-US",
            "version マニフェストの種別か既定ロケールが違う")
    version = ver.get("PackageVersion", "")
    parse_version(version)
    if expected_version is not None:
        require(version == expected_version, f"PackageVersion が期待と違う: {version} != {expected_version}")

    for name, (_, doc) in parsed.items():
        require(doc.get("PackageIdentifier") == PACKAGE_ID, f"{name} の PackageIdentifier が違う")
        require(doc.get("PackageVersion") == version, f"{name} の PackageVersion が一致しない")
        require(doc.get("ManifestVersion") == MANIFEST_VERSION, f"{name} の ManifestVersion が違う")

    en_schema, en = parsed[f"{PACKAGE_ID}.locale.en-US.yaml"]
    require(en_schema == f"https://aka.ms/winget-manifest.defaultLocale.{MANIFEST_VERSION}.schema.json",
            "defaultLocale マニフェストのスキーマ URL が違う")
    require(en.get("ManifestType") == "defaultLocale" and en.get("PackageLocale") == "en-US",
            "defaultLocale の種別かロケールが違う")
    require(en.get("License") == "MIT OR Apache-2.0", "winget の License が違う")
    require(en.get("LicenseUrl") == f"https://github.com/{repo}/blob/v{version}/LICENSE-MIT", "LicenseUrl が違う")
    require(en.get("ReleaseNotesUrl") == f"https://github.com/{repo}/releases/tag/v{version}", "ReleaseNotesUrl が違う")
    require(isinstance(en.get("Tags"), list) and len(en["Tags"]) >= 3, "Tags が不足している")

    ja_schema, ja = parsed[f"{PACKAGE_ID}.locale.ja-JP.yaml"]
    require(ja_schema == f"https://aka.ms/winget-manifest.locale.{MANIFEST_VERSION}.schema.json",
            "ja-JP locale マニフェストのスキーマ URL が違う")
    require(ja.get("ManifestType") == "locale" and ja.get("PackageLocale") == "ja-JP",
            "ja-JP locale の種別かロケールが違う")
    require(bool(ja.get("ShortDescription")), "ja-JP の ShortDescription が空")

    inst_schema, inst = parsed[f"{PACKAGE_ID}.installer.yaml"]
    require(inst_schema == f"https://aka.ms/winget-manifest.installer.{MANIFEST_VERSION}.schema.json",
            "installer マニフェストのスキーマ URL が違う")
    require(inst.get("ManifestType") == "installer"
            and inst.get("InstallerType") == "zip"
            and inst.get("NestedInstallerType") == "portable"
            and inst.get("MinimumOSVersion") == MINIMUM_OS_VERSION,
            "installer マニフェストの基本項目が違う")
    installers = inst.get("Installers")
    require(isinstance(installers, list) and len(installers) == len(WINGET_TARGETS),
            "Installers の件数が 2 アーキテクチャでない")

    extracted = {}
    for entry, (arch, rid) in zip(installers, WINGET_TARGETS):
        require(entry.get("Architecture") == arch, f"Installers のアーキテクチャ順が違う: {entry.get('Architecture')}")
        require(entry.get("InstallerUrl") == release_url(version, rid, repo=repo), f"{rid} の InstallerUrl が違う")
        digest = entry.get("InstallerSha256", "")
        require(SHA256_UPPER.fullmatch(digest) is not None, f"{rid} の InstallerSha256 が大文字 64 桁の 16 進でない")
        nested = entry.get("NestedInstallerFiles")
        expected_nested = [{"RelativeFilePath": f"zumen-{version}-{rid}\\zumen.exe", "PortableCommandAlias": "zumen"}]
        require(nested == expected_nested, f"{rid} の NestedInstallerFiles が違う: {nested}")
        extracted[rid] = digest
    normalize_checksums(extracted)
    if expected_checksums is not None:
        require(extracted == normalize_checksums(expected_checksums), "winget の SHA-256 が期待値と一致しない")
    return {"version": version, "checksums": extracted}


def generate(version, checksums, output_dir, *, repo=REPO):
    files = render_manifests(version, checksums, repo=repo)
    verify_manifests(files, expected_version=version, expected_checksums=checksums, repo=repo)
    dest_dir = output_dir / manifest_rel_dir(version)
    dest_dir.mkdir(parents=True, exist_ok=True)
    for name, content in sorted(files.items()):
        (dest_dir / name).write_bytes(content.encode("utf-8"))
    return dest_dir


def package(version, checksums, output_dir, *, repo=REPO):
    """zumen-winget-<バージョン>.tar.gz（manifests/z/zumen-jp/zumen/<バージョン>/*.yaml）を作成・検証する。"""
    files = render_manifests(version, checksums, repo=repo)
    verify_manifests(files, expected_version=version, expected_checksums=checksums, repo=repo)
    rel = manifest_rel_dir(version).as_posix()
    expected = {f"{rel}/{name}": content.encode("utf-8") for name, content in sorted(files.items())}
    output_dir = Path(output_dir)
    output_dir.mkdir(parents=True, exist_ok=True)
    archive = output_dir / f"zumen-winget-{version}.tar.gz"
    write_archive(archive, expected, None)
    packed = read_archive(archive)
    require(packed == expected, "winget 用アーカイブの中身が予定と違う")
    verify_manifests(
        {name.removeprefix(f"{rel}/"): data.decode("utf-8") for name, data in packed.items()},
        expected_version=version,
        expected_checksums=checksums,
        repo=repo,
    )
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
    ver.add_argument("directory", type=Path)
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
            dest_dir = generate(version, checksums, args.out.resolve())
            print(f"winget マニフェストを生成・検証した: {dest_dir}")
        else:
            archive = package(version, checksums, args.out.resolve())
            print(f"winget 用アーカイブを生成・検証した: {archive}")
    else:
        expected_version = version_from_tag(args.tag) if args.tag else None
        expected_checksums = json.loads(args.checksums.read_text(encoding="utf-8")) if args.checksums else None
        directory = args.directory.resolve()
        files = {p.name: p.read_text(encoding="utf-8") for p in sorted(directory.glob("*.yaml"))}
        info = verify_manifests(files, expected_version=expected_version, expected_checksums=expected_checksums)
        print(f"winget マニフェストを検証した: {PACKAGE_ID} {info['version']}")


if __name__ == "__main__":
    main()
