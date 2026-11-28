"""vcpkg port 生成・検証スクリプトの単体テスト。"""

import json
import tempfile
import unittest
from pathlib import Path

import c_package
import package
import vcpkg


SAMPLE_SHA512 = "a" * 128
SAMPLE_GIT_TREE = "b" * 40


class VcpkgTests(unittest.TestCase):
    def test_port_generation_is_deterministic_and_matches_c_package_contract(self):
        first = vcpkg.render_port_files(package.VERSION, SAMPLE_SHA512)
        second = vcpkg.render_port_files(package.VERSION, SAMPLE_SHA512.upper())
        self.assertEqual(first, second)
        info = vcpkg.verify_port_files(first, expected_version=package.VERSION, expected_sha512=SAMPLE_SHA512)
        self.assertEqual(info["version"], package.VERSION)
        self.assertEqual(info["sha512"], SAMPLE_SHA512)

        # c_package.py とバージョン設定・ターゲット名・.def が整合する
        self.assertEqual(
            first["ZumenConfigVersion.cmake"],
            c_package.render_cmake_config_version(package.VERSION).decode("utf-8"),
        )
        self.assertIn("Zumen::zumen", first["ZumenConfig.cmake.in"])
        self.assertIn("Zumen::cpp", first["ZumenConfig.cmake.in"])
        self.assertIn("${CMAKE_CURRENT_LIST_DIR}/../..", first["ZumenConfig.cmake.in"])
        self.assertIn("zm_abi_version", first["zumen_abi1.def"])

    def test_generate_writes_overlay_port_and_optional_git_registry(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            port_dir = vcpkg.generate(package.VERSION, SAMPLE_SHA512, root / "reg", git_tree=SAMPLE_GIT_TREE)
            self.assertEqual(port_dir, root / "reg" / "ports" / "zumen")
            files = {p.name: p.read_text(encoding="utf-8") for p in port_dir.iterdir() if p.is_file()}
            vcpkg.verify_port_files(files, expected_version=package.VERSION, expected_sha512=SAMPLE_SHA512)

            baseline = json.loads((root / "reg" / "versions" / "baseline.json").read_text(encoding="utf-8"))
            self.assertEqual(baseline["default"]["zumen"]["baseline"], package.VERSION)
            versions = json.loads((root / "reg" / "versions" / "z-" / "zumen.json").read_text(encoding="utf-8"))
            self.assertEqual(versions["versions"][0]["git-tree"], SAMPLE_GIT_TREE)
            self.assertEqual(versions["versions"][0]["version-semver"], package.VERSION)

    def test_rejects_bad_sha512_uppercase_hash_wrong_version_and_tampered_files(self):
        with self.assertRaisesRegex(ValueError, "128 桁"):
            vcpkg.render_port_files(package.VERSION, "a" * 64)
        with self.assertRaisesRegex(ValueError, "40 桁"):
            vcpkg.render_registry_files(package.VERSION, "short")

        base = vcpkg.render_port_files(package.VERSION, SAMPLE_SHA512)
        missing = dict(base)
        del missing["usage"]
        with self.assertRaisesRegex(ValueError, "ファイル構成"):
            vcpkg.verify_port_files(missing)

        bad_sha = dict(base)
        bad_sha["portfile.cmake"] = bad_sha["portfile.cmake"].replace(SAMPLE_SHA512, SAMPLE_SHA512.upper())
        with self.assertRaisesRegex(ValueError, "小文字"):
            vcpkg.verify_port_files(bad_sha)

        bad_ver = dict(base)
        bad_ver["vcpkg.json"] = bad_ver["vcpkg.json"].replace(f'"{package.VERSION}"', '"9.9.9"')
        with self.assertRaisesRegex(ValueError, "期待と違う"):
            vcpkg.verify_port_files(bad_ver, expected_version=package.VERSION)

        bad_def = dict(base)
        bad_def["zumen_abi1.def"] += "    fake_symbol\n"
        with self.assertRaisesRegex(ValueError, "zumen_abi1.def"):
            vcpkg.verify_port_files(bad_def)

        bad_cfg = dict(base)
        bad_cfg["ZumenConfig.cmake.in"] = bad_cfg["ZumenConfig.cmake.in"].replace("Zumen::cpp", "Zumen::other")
        with self.assertRaisesRegex(ValueError, "Zumen::cpp"):
            vcpkg.verify_port_files(bad_cfg)


if __name__ == "__main__":
    unittest.main()
