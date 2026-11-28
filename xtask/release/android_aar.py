"""Android 用の AAR（AndroidManifest.xml・classes.jar・jni/{arm64-v8a,x86_64}/libzumen_abi1.so・ライセンス・SBOM）を組み立て・検証する。"""

import argparse
import io
import json
import struct
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

import sbom
from build import read_receipt
from licenses import ROOT, read_info
from package import OWN_LICENSES, VERSION, require, write_archive

ANDROID_ABIS = {
    "arm64-v8a": ("aarch64-linux-android", 183),
    "x86_64": ("x86_64-linux-android", 62),
}
LIBRARY = "libzumen_abi1.so"
ANDROID_NS = "{http://schemas.android.com/apk/res/android}"
MIN_SDK = "31"
PACKAGE_NAME = "dev.zumen"
JNA_VERSION = "5.19.1"
MANIFEST_PATH = ROOT / "bindings/java/android/AndroidManifest.xml"
PROGUARD_PATH = ROOT / "bindings/java/android/consumer-rules.pro"


def verify_android_elf(binary, abi):
    """Android 用の共有ライブラリ（ELF64・ET_DYN・ABI 一致・GLIBC 非依存）を確かめる。"""
    require(abi in ANDROID_ABIS, f"対応していない Android ABI: {abi}")
    _, expected_machine = ANDROID_ABIS[abi]
    require(len(binary) >= 64 and binary[:7] == b"\x7fELF\x02\x01\x01",
            f"{abi} の共有ライブラリが little-endian ELF64 でない")
    e_type, e_machine = struct.unpack_from("<HH", binary, 16)
    require(e_type == 3, f"{abi} の共有ライブラリが共有オブジェクト（ET_DYN）でない")
    require(e_machine == expected_machine,
            f"{abi} の ELF アーキテクチャが違う（期待 {expected_machine}、実際 {e_machine}）")

    # セクションヘッダーがある場合は、デスクトップ GNU Linux の GLIBC_* 要求が混入していないことも確かめる。
    e_shoff, = struct.unpack_from("<Q", binary, 40)
    e_shentsize, e_shnum = struct.unpack_from("<HH", binary, 58)
    if e_shoff and e_shnum:
        require(e_shentsize == 64 and e_shoff + e_shentsize * e_shnum <= len(binary),
                f"{abi} の ELF セクションヘッダーが不正")
        sections = [struct.unpack_from("<IIQQQQIIQQ", binary, e_shoff + i * 64) for i in range(e_shnum)]
        for section in sections:
            if section[1] == 0x6ffffffe:  # SHT_GNU_verneed
                link = section[6]
                require(0 < link < e_shnum and sections[link][1] == 3, f"{abi} の ELF 文字列セクションが不正")
                str_off, str_size = sections[link][4], sections[link][5]
                require(str_off + str_size <= len(binary), f"{abi} の ELF 文字列セクションの範囲が不正")
                strings = binary[str_off:str_off + str_size]
                require(b"GLIBC_" not in strings, f"{abi} の共有ライブラリに GNU Linux（GLIBC）の要求が混ざっている")


def verify_manifest(xml_bytes):
    root = ET.fromstring(xml_bytes)
    require(root.tag == "manifest", "AndroidManifest.xml のルート要素が manifest でない")
    require(root.get("package") == PACKAGE_NAME, f"AndroidManifest.xml の package が {PACKAGE_NAME} でない")
    uses_sdk = root.find("uses-sdk")
    require(uses_sdk is not None and uses_sdk.get(f"{ANDROID_NS}minSdkVersion") == MIN_SDK,
            f"AndroidManifest.xml の android:minSdkVersion が {MIN_SDK} でない")


def verify_classes_jar(jar_bytes, *, source_root=ROOT):
    api = source_root / "bindings/java/src/main/java"
    expected_sources = {p.relative_to(api).as_posix() for p in api.rglob("*.java")}
    require(bool(expected_sources), "Java ラッパーのソースが見つからない")
    with zipfile.ZipFile(io.BytesIO(jar_bytes)) as jar:
        files = [member.filename for member in jar.infolist() if not member.is_dir()]
        require(len(files) == len(set(files)), "classes.jar に同名のファイルがある")
        class_files = [name for name in files if name.endswith(".class")]
        require(bool(class_files), "classes.jar にクラスファイルがない")
        for name in class_files:
            data = jar.read(name)
            require(data[:4] == b"\xca\xfe\xba\xbe", f"classes.jar の {name} が有効な class ファイルでない")
        classes = {name.removesuffix(".class").split("$")[0] + ".java" for name in class_files}
        require(classes == expected_sources, "classes.jar のクラス集合と Java ソースの組が違う")


def render_android_pom(version=VERSION):
    return (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<project xmlns="http://maven.apache.org/POM/4.0.0"\n'
        '         xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"\n'
        '         xsi:schemaLocation="http://maven.apache.org/POM/4.0.0 https://maven.apache.org/xsd/maven-4.0.0.xsd">\n'
        "  <modelVersion>4.0.0</modelVersion>\n"
        "  <groupId>dev.zumen</groupId>\n"
        "  <artifactId>zumen-android</artifactId>\n"
        f"  <version>{version}</version>\n"
        "  <packaging>aar</packaging>\n"
        "  <name>zumen-android</name>\n"
        "  <description>zumen の C ABI と JNA ラッパーをまとめた Android AAR（API 31 以上）</description>\n"
        "  <url>https://github.com/zumen-jp/zumen</url>\n"
        "  <licenses>\n"
        "    <license>\n"
        "      <name>MIT License</name>\n"
        "      <url>https://opensource.org/license/mit</url>\n"
        "    </license>\n"
        "    <license>\n"
        "      <name>Apache License, Version 2.0</name>\n"
        "      <url>https://www.apache.org/licenses/LICENSE-2.0</url>\n"
        "    </license>\n"
        "  </licenses>\n"
        "  <dependencies>\n"
        "    <dependency>\n"
        "      <groupId>net.java.dev.jna</groupId>\n"
        "      <artifactId>jna</artifactId>\n"
        f"      <version>{JNA_VERSION}</version>\n"
        "      <type>aar</type>\n"
        "    </dependency>\n"
        "  </dependencies>\n"
        "</project>\n"
    ).encode("utf-8")


def expected_aar_entries():
    entries = {
        "AndroidManifest.xml",
        "classes.jar",
        "proguard.txt",
        "R.txt",
        *(f"META-INF/{name}" for name in OWN_LICENSES),
    }
    for abi in ANDROID_ABIS:
        entries.update({
            f"jni/{abi}/{LIBRARY}",
            f"META-INF/licenses/{abi}/THIRD_PARTY_LICENSES",
            f"META-INF/sboms/{abi}/{LIBRARY}.cdx.json",
        })
    return entries


def verify_aar(aar_path, *, source_root=ROOT):
    own = {f"META-INF/{name}": (source_root / name).read_bytes() for name in OWN_LICENSES}
    expected_manifest = (source_root / "bindings/java/android/AndroidManifest.xml").read_bytes()
    expected_proguard = (source_root / "bindings/java/android/consumer-rules.pro").read_bytes()

    with zipfile.ZipFile(aar_path) as archive:
        names = [member.filename for member in archive.infolist() if not member.is_dir()]
        require(len(names) == len(set(names)), "AAR に同名のファイルが複数ある")
        require(set(names) == expected_aar_entries(), f"AAR の収録ファイルが予定と違う: {sorted(names)}")
        manifest = archive.read("AndroidManifest.xml")
        require(manifest == expected_manifest, "AAR の AndroidManifest.xml が原本と違う")
        verify_manifest(manifest)
        require(archive.read("proguard.txt") == expected_proguard, "AAR の proguard.txt が原本と違う")
        verify_classes_jar(archive.read("classes.jar"), source_root=source_root)
        for key, content in own.items():
            require(archive.read(key) == content, f"AAR の {key} がリポジトリの原本と違う")

        for abi, (triple, _) in ANDROID_ABIS.items():
            binary = archive.read(f"jni/{abi}/{LIBRARY}")
            verify_android_elf(binary, abi)
            notice_bytes = archive.read(f"META-INF/licenses/{abi}/THIRD_PARTY_LICENSES")
            require(len(notice_bytes) > 0, f"AAR の {abi} ライセンス本文が空")
            bom_bytes = archive.read(f"META-INF/sboms/{abi}/{LIBRARY}.cdx.json")
            doc = json.loads(bom_bytes)
            props = sbom.properties(doc)
            require(props.get("cdx:rustc:sbom:target:triple") == triple,
                    f"AAR の {abi} SBOM の target が {triple} でない")
            require(props.get("zumen:artifact") == LIBRARY and props.get("zumen:crate") == "zumen-abi",
                    f"AAR の {abi} SBOM の対象情報が違う")
            sbom.verify(binary, bom_bytes, bom_bytes)


def package_aar(classes_jar, jni_dir, licenses_dir, output_dir, *, version=VERSION, source_root=ROOT):
    manifest = (source_root / "bindings/java/android/AndroidManifest.xml").read_bytes()
    proguard = (source_root / "bindings/java/android/consumer-rules.pro").read_bytes()
    verify_manifest(manifest)
    jar_bytes = Path(classes_jar).read_bytes()
    verify_classes_jar(jar_bytes, source_root=source_root)

    files = {
        "AndroidManifest.xml": manifest,
        "classes.jar": jar_bytes,
        "proguard.txt": proguard,
        "R.txt": b"",
        **{f"META-INF/{name}": (source_root / name).read_bytes() for name in OWN_LICENSES},
    }
    for abi, (triple, _) in ANDROID_ABIS.items():
        abi_dir = Path(jni_dir) / abi
        lib_path = abi_dir / LIBRARY
        require(lib_path.is_file(), f"Android {abi} の共有ライブラリがない: {lib_path}")
        binary = lib_path.read_bytes()
        verify_android_elf(binary, abi)

        notice_dir = Path(licenses_dir) / "licenses" / "android" / abi
        info, notice_bytes = read_info(notice_dir, "zumen-abi", triple)
        if (abi_dir / (LIBRARY + ".build.json")).is_file():
            read_receipt(abi_dir, notice_dir, info, LIBRARY, binary)
        bom_bytes = sbom.bind(notice_dir, info, LIBRARY, binary)

        files[f"jni/{abi}/{LIBRARY}"] = binary
        files[f"META-INF/licenses/{abi}/THIRD_PARTY_LICENSES"] = notice_bytes
        files[f"META-INF/sboms/{abi}/{LIBRARY}.cdx.json"] = bom_bytes

    output_dir.mkdir(parents=True, exist_ok=True)
    aar_path = output_dir / f"zumen-android-{version}.aar"
    write_archive(aar_path, files, None)
    verify_aar(aar_path, source_root=source_root)
    pom_path = output_dir / f"zumen-android-{version}.pom"
    pom_path.write_bytes(render_android_pom(version))
    return aar_path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)

    pack = commands.add_parser("package")
    pack.add_argument("--classes-jar", type=Path, required=True)
    pack.add_argument("--jni", type=Path, required=True, help="arm64-v8a/ と x86_64/ を持つディレクトリ")
    pack.add_argument("--licenses", type=Path, required=True)
    pack.add_argument("--out", type=Path, required=True)
    pack.add_argument("--version", default=VERSION)

    ver = commands.add_parser("verify")
    ver.add_argument("aar", type=Path)

    args = parser.parse_args()
    if args.command == "package":
        aar = package_aar(args.classes_jar.resolve(), args.jni.resolve(), args.licenses.resolve(),
                          args.out.resolve(), version=args.version)
        print(f"Android AAR を組み立て・検証した: {aar.name}")
    else:
        verify_aar(args.aar.resolve())
        print(f"Android AAR を検証した: {args.aar.name}")


if __name__ == "__main__":
    main()
