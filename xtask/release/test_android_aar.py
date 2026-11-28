"""Android AAR 梱包・検証スクリプトの単体テスト。"""

import hashlib
import io
import json
import struct
import tempfile
import unittest
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path
from unittest.mock import patch

import android_aar
import licenses
import package
import sbom
from test_linux_abi import elf_fixture


def android_elf_fixture(machine):
    """最小の ELF64 共有オブジェクト（ET_DYN・GLIBC なし）を作る。"""
    header = bytearray(64)
    header[:7] = b"\x7fELF\x02\x01\x01"
    struct.pack_into("<HH", header, 16, 3, machine)
    return bytes(header)


def synthetic_classes_jar():
    api = licenses.ROOT / "bindings/java/src/main/java"
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as jar:
        for path in sorted(api.rglob("*.java")):
            rel = path.relative_to(api).as_posix().removesuffix(".java") + ".class"
            jar.writestr(rel, b"\xca\xfe\xba\xbe\x00\x00\x00\x3d")
    return buf.getvalue()


def android_notice(directory, triple):
    directory.mkdir(parents=True, exist_ok=True)
    content = f"android notice {triple}\n".encode() + (licenses.ROOT / "LICENSE-MIT").read_bytes()
    info = {
        "package": "zumen-abi",
        "target": triple,
        "features": "default",
        "sha256": hashlib.sha256(content).hexdigest(),
        "license_expression": licenses.license_expression(["MIT"]),
        "dependencies": [{"name": "fixture", "version": "0.0.0", "licenses": ["MIT"]}],
    }
    (directory / "THIRD_PARTY_LICENSES").write_bytes(content)
    (directory / "license-info.json").write_text(json.dumps(info), encoding="utf-8")
    ref = sbom.bom_ref("local", "zumen-abi", package.VERSION)
    meta = {
        "component": {"bom-ref": ref, "scope": "required"},
        "properties": [
            {"name": k, "value": v}
            for k, v in {
                "zumen:crate": "zumen-abi",
                "zumen:artifact": android_aar.LIBRARY,
                "zumen:features": "default",
                "zumen:commit": "fixture",
                "zumen:lock-sha256": "fixture",
                "cdx:rustc:sbom:target:triple": triple,
            }.items()
        ],
    }
    (directory / sbom.DRAFT).write_bytes(
        sbom.encode({"metadata": meta, "components": [], "dependencies": [{"ref": ref, "dependsOn": []}]})
    )
    return info, content, ref


class AndroidAarTests(unittest.TestCase):
    def test_package_and_verify_aar_succeeds_with_both_abis(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            jar_path = root / "classes.jar"
            jar_path.write_bytes(synthetic_classes_jar())
            jni = root / "jni"
            refs = {}
            for abi, (triple, machine) in android_aar.ANDROID_ABIS.items():
                lib_dir = jni / abi
                lib_dir.mkdir(parents=True)
                lib_bytes = android_elf_fixture(machine)
                (lib_dir / android_aar.LIBRARY).write_bytes(lib_bytes)
                _, _, ref = android_notice(root / "licenses" / "android" / abi, triple)
                refs[abi] = ref
            ref = next(iter(refs.values()))
            with patch("sbom.extracted_graph", return_value=(ref, {ref: ("runtime", set())})):
                aar = android_aar.package_aar(jar_path, jni, root, root / "out")
            self.assertEqual(aar.name, f"zumen-android-{package.VERSION}.aar")
            pom = root / "out" / f"zumen-android-{package.VERSION}.pom"
            self.assertTrue(pom.is_file())
            parsed_pom = ET.fromstring(pom.read_bytes())
            self.assertEqual(parsed_pom.findtext("{*}packaging"), "aar")
            self.assertEqual(parsed_pom.findtext("{*}artifactId"), "zumen-android")

    def test_rejects_swapped_arch_glibc_binary_and_missing_classes(self):
        with self.assertRaisesRegex(ValueError, "アーキテクチャ"):
            android_aar.verify_android_elf(android_elf_fixture(62), "arm64-v8a")
        with self.assertRaisesRegex(ValueError, "GLIBC"):
            android_aar.verify_android_elf(elf_fixture(("GLIBC_2.34",), 62), "x86_64")

        bad_jar = io.BytesIO()
        with zipfile.ZipFile(bad_jar, "w") as zf:
            zf.writestr("dev/zumen/Zumen.class", b"\xca\xfe\xba\xbe")
        with self.assertRaisesRegex(ValueError, "組が違う"):
            android_aar.verify_classes_jar(bad_jar.getvalue())

    def test_rejects_tampered_aar_entry(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            jar_path = root / "classes.jar"
            jar_path.write_bytes(synthetic_classes_jar())
            jni = root / "jni"
            for abi, (triple, machine) in android_aar.ANDROID_ABIS.items():
                (jni / abi).mkdir(parents=True)
                (jni / abi / android_aar.LIBRARY).write_bytes(android_elf_fixture(machine))
                _, _, ref = android_notice(root / "licenses" / "android" / abi, triple)
            with patch("sbom.extracted_graph", return_value=(ref, {ref: ("runtime", set())})):
                aar = android_aar.package_aar(jar_path, jni, root, root / "out")
            entries = package.read_archive(aar)
            entries["jni/x86_64/libzumen_abi1.so"] += b"\x00"
            package.write_archive(aar, entries, None)
            with patch("sbom.extracted_graph", return_value=(ref, {ref: ("runtime", set())})), \
                    self.assertRaisesRegex(ValueError, "ハッシュ"):
                android_aar.verify_aar(aar)


if __name__ == "__main__":
    unittest.main()
