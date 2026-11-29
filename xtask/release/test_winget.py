"""winget マニフェスト生成・検証スクリプトの単体テスト。"""

import hashlib
import tempfile
import unittest
from pathlib import Path

import package
import winget


SAMPLE_DIGESTS = {
    "win-x64": "a" * 64,
    "win-arm64": "b" * 64,
}


class WingetTests(unittest.TestCase):
    def test_generate_is_deterministic_and_verifies(self):
        first = winget.render_manifests("0.4.0", SAMPLE_DIGESTS)
        second = winget.render_manifests("0.4.0", {k: v.upper() for k, v in SAMPLE_DIGESTS.items()})
        self.assertEqual(first, second)
        info = winget.verify_manifests(first, expected_version="0.4.0", expected_checksums=SAMPLE_DIGESTS)
        self.assertEqual(info["version"], "0.4.0")
        self.assertEqual(info["checksums"], {k: v.upper() for k, v in SAMPLE_DIGESTS.items()})

    def test_generate_from_zip_archives_writes_winget_pkgs_layout(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            assets = root / "assets"
            assets.mkdir()
            expected = {}
            for _, rid in winget.WINGET_TARGETS:
                stem = f"zumen-0.4.0-{rid}"
                archive = assets / f"{stem}.zip"
                files = {
                    f"{stem}/{name}": f"{rid}-{name}".encode()
                    for name in ("zumen.exe", "LICENSE-MIT", "LICENSE-APACHE",
                                 "THIRD_PARTY_LICENSES", "zumen.exe.cdx.json")
                }
                package.write_archive(archive, files, f"{stem}/zumen.exe")
                expected[rid] = hashlib.sha256(archive.read_bytes()).hexdigest().upper()
            digests = winget.checksums_from_assets(assets, "0.4.0")
            self.assertEqual(digests, expected)
            dest = winget.generate("0.4.0", digests, root / "winget-pkgs")
            self.assertEqual(dest, root / "winget-pkgs" / "manifests" / "z" / "zumen-jp" / "zumen" / "0.4.0")
            loaded = {p.name: p.read_text(encoding="utf-8") for p in dest.glob("*.yaml")}
            winget.verify_manifests(loaded, expected_version="0.4.0", expected_checksums=expected)
            archive = winget.package("0.4.0", digests, root / "dist")
            self.assertEqual(archive.name, "zumen-winget-0.4.0.tar.gz")
            packed = package.read_archive(archive)
            prefix = "manifests/z/zumen-jp/zumen/0.4.0/"
            self.assertEqual(set(packed), {prefix + name for name in loaded})
            for name, content in loaded.items():
                self.assertEqual(packed[prefix + name].decode("utf-8"), content)

    def test_rejects_mismatched_version_lowercase_sha_duplicate_sha_and_missing_file(self):
        with self.assertRaisesRegex(ValueError, "重複"):
            winget.render_manifests("0.4.0", {"win-x64": "A" * 64, "win-arm64": "A" * 64})
        with self.assertRaisesRegex(ValueError, "64 桁"):
            winget.render_manifests("0.4.0", {"win-x64": "short", "win-arm64": "B" * 64})

        base = winget.render_manifests("0.4.0", SAMPLE_DIGESTS)
        missing = dict(base)
        del missing[f"{winget.PACKAGE_ID}.locale.ja-JP.yaml"]
        with self.assertRaisesRegex(ValueError, "ファイル構成"):
            winget.verify_manifests(missing)

        bad_ver = dict(base)
        bad_ver[f"{winget.PACKAGE_ID}.installer.yaml"] = bad_ver[f"{winget.PACKAGE_ID}.installer.yaml"].replace(
            "PackageVersion: 0.4.0", "PackageVersion: 0.4.1"
        )
        with self.assertRaisesRegex(ValueError, "PackageVersion"):
            winget.verify_manifests(bad_ver)

        bad_sha = dict(base)
        bad_sha[f"{winget.PACKAGE_ID}.installer.yaml"] = bad_sha[f"{winget.PACKAGE_ID}.installer.yaml"].replace(
            "A" * 64, "a" * 64
        )
        with self.assertRaisesRegex(ValueError, "大文字"):
            winget.verify_manifests(bad_sha)

        bad_path = dict(base)
        bad_path[f"{winget.PACKAGE_ID}.installer.yaml"] = bad_path[f"{winget.PACKAGE_ID}.installer.yaml"].replace(
            "zumen.exe", "other.exe", 1
        )
        with self.assertRaisesRegex(ValueError, "NestedInstallerFiles"):
            winget.verify_manifests(bad_path)


if __name__ == "__main__":
    unittest.main()
