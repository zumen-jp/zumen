"""conda-forge レシピ生成・検証スクリプトの単体テスト。"""

import base64
import csv
import hashlib
import io
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import conda_forge
import licenses
import package


SAMPLE_SHA256 = "a1" * 32


class CondaForgeTests(unittest.TestCase):
    def test_rattler_and_legacy_recipes_are_deterministic_and_verify(self):
        for fmt in ("rattler", "conda-build"):
            with self.subTest(fmt=fmt):
                first = conda_forge.render_recipe_files("0.4.0", SAMPLE_SHA256, fmt=fmt)
                second = conda_forge.render_recipe_files("0.4.0", SAMPLE_SHA256.upper(), fmt=fmt)
                self.assertEqual(first, second)
                info = conda_forge.verify_recipe_files(
                    first, expected_version="0.4.0", expected_sha256=SAMPLE_SHA256
                )
                self.assertEqual(info["format"], fmt)
                self.assertEqual(info["version"], "0.4.0")
                self.assertEqual(info["sha256"], SAMPLE_SHA256)

    def test_generate_all_separates_rattler_and_conda_build_dirs(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            written = conda_forge.generate(
                package.VERSION, SAMPLE_SHA256, root / "out", fmt="all", maintainers=("alice-dev",)
            )
            self.assertEqual(
                written,
                [
                    root / "out" / "rattler" / "recipes" / "zumen",
                    root / "out" / "conda-build" / "recipes" / "zumen",
                ],
            )
            for dest in written:
                files = {p.name: p.read_text(encoding="utf-8") for p in dest.iterdir() if p.is_file()}
                conda_forge.verify_recipe_files(
                    files, expected_version=package.VERSION, expected_sha256=SAMPLE_SHA256
                )
                self.assertIn("- alice-dev", files.get("recipe.yaml") or files["meta.yaml"])

    def test_build_script_stages_python_package_and_valid_record_from_prebuilt(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            written = conda_forge.generate(package.VERSION, SAMPLE_SHA256, root / "recipe", fmt="rattler")
            recipe_dir = written[0]
            lib_name = (
                "zumen_abi1.dll"
                if sys.platform == "win32"
                else ("libzumen_abi1.dylib" if sys.platform == "darwin" else "libzumen_abi1.so")
            )
            fake_lib = root / lib_name
            fake_lib.write_bytes(b"synthetic native abi library")
            sp_dir = root / "site-packages"
            sp_dir.mkdir()
            env = {
                **os.environ,
                "SRC_DIR": str(licenses.ROOT),
                "SP_DIR": str(sp_dir),
                "ZUMEN_CONDA_SKIP_LICENSE_BUNDLE": "1",
                "ZUMEN_CONDA_PREBUILT_LIBRARY": str(fake_lib),
            }
            subprocess.run([sys.executable, str(recipe_dir / "build_zumen.py")], env=env, check=True)

            self.assertEqual((sp_dir / "zumen" / "_native" / lib_name).read_bytes(), fake_lib.read_bytes())
            dist_info = sp_dir / f"zumen-{package.VERSION}.dist-info"
            self.assertEqual((dist_info / "INSTALLER").read_bytes(), b"conda\n")
            self.assertTrue((dist_info / "licenses" / "LICENSE-MIT").is_file())
            self.assertTrue((dist_info / "licenses" / "LICENSE-APACHE").is_file())
            record_rows = list(csv.reader(io.StringIO((dist_info / "RECORD").read_text(encoding="utf-8"))))
            self.assertTrue(any(row[0] == f"zumen/_native/{lib_name}" for row in record_rows))
            for rel, digest, size in record_rows:
                if rel.endswith("/RECORD"):
                    self.assertEqual((digest, size), ("", ""))
                else:
                    data = (sp_dir / rel).read_bytes()
                    expected = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode("ascii")
                    self.assertEqual(digest, f"sha256={expected}")
                    self.assertEqual(size, str(len(data)))

    def test_rejects_mixed_formats_bad_sha_bad_license_and_invalid_maintainer(self):
        with self.assertRaisesRegex(ValueError, "64 桁"):
            conda_forge.render_recipe_files("0.4.0", "short")
        with self.assertRaisesRegex(ValueError, "GitHub ハンドル"):
            conda_forge.render_recipe_files("0.4.0", SAMPLE_SHA256, maintainers=("bad handle!",))

        rattler = conda_forge.render_recipe_files("0.4.0", SAMPLE_SHA256, fmt="rattler")
        legacy = conda_forge.render_recipe_files("0.4.0", SAMPLE_SHA256, fmt="conda-build")
        mixed = {**rattler, "meta.yaml": legacy["meta.yaml"]}
        with self.assertRaisesRegex(ValueError, "どちらか一方"):
            conda_forge.verify_recipe_files(mixed)

        bad_sha = dict(rattler)
        bad_sha["recipe.yaml"] = bad_sha["recipe.yaml"].replace(SAMPLE_SHA256, "A" * 64)
        with self.assertRaisesRegex(ValueError, "小文字"):
            conda_forge.verify_recipe_files(bad_sha)

        bad_lic = dict(rattler)
        bad_lic["recipe.yaml"] = bad_lic["recipe.yaml"].replace("MIT OR Apache-2.0", "GPL-3.0")
        with self.assertRaisesRegex(ValueError, "license"):
            conda_forge.verify_recipe_files(bad_lic)

        bad_test = dict(rattler)
        bad_test["run_test.py"] = bad_test["run_test.py"].replace("EXPECTED_SCENE_BLOB_SHA256", "REMOVED")
        with self.assertRaisesRegex(ValueError, "ハッシュ照合"):
            conda_forge.verify_recipe_files(bad_test)


if __name__ == "__main__":
    unittest.main()
