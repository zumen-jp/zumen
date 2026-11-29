"""Homebrew Formula 生成・検証スクリプトの単体テスト。"""

import hashlib
import tempfile
import unittest
from pathlib import Path

import homebrew
import package


SAMPLE_DIGESTS = {
    "osx-arm64": "1" * 64,
    "linux-x64": "2" * 64,
    "linux-arm64": "3" * 64,
}


class HomebrewTests(unittest.TestCase):
    def test_generate_is_deterministic_and_verifies(self):
        first = homebrew.render_formula("0.4.0", SAMPLE_DIGESTS)
        second = homebrew.render_formula("0.4.0", {k: v.upper() for k, v in SAMPLE_DIGESTS.items()})
        self.assertEqual(first, second)
        info = homebrew.verify_formula(first, expected_version="0.4.0", expected_checksums=SAMPLE_DIGESTS)
        self.assertEqual(info["version"], "0.4.0")
        self.assertEqual(info["checksums"], SAMPLE_DIGESTS)

    def test_generate_from_archives_computes_real_sha256(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            assets = root / "assets"
            assets.mkdir()
            expected = {}
            for rid in homebrew.HOMEBREW_RIDS:
                stem = f"zumen-0.4.0-{rid}"
                archive = assets / f"{stem}.tar.gz"
                files = {
                    f"{stem}/{name}": f"{rid}-{name}".encode()
                    for name in ("zumen", "README.md", "LICENSE-MIT", "LICENSE-APACHE",
                                 "THIRD_PARTY_LICENSES", "zumen.cdx.json")
                }
                package.write_archive(archive, files, f"{stem}/zumen")
                expected[rid] = hashlib.sha256(archive.read_bytes()).hexdigest()
            digests = homebrew.checksums_from_assets(assets, "0.4.0")
            self.assertEqual(digests, expected)
            out = homebrew.generate("0.4.0", digests, root / "tap")
            self.assertEqual(out, root / "tap" / "Formula" / "zumen.rb")
            homebrew.verify_formula(out.read_text(encoding="utf-8"), expected_version="0.4.0",
                                    expected_checksums=expected)
            archive = homebrew.package("0.4.0", digests, root / "dist")
            self.assertEqual(archive.name, "zumen-homebrew-0.4.0.tar.gz")
            packed = package.read_archive(archive)
            self.assertEqual(set(packed), {"Formula/zumen.rb"})
            self.assertEqual(packed["Formula/zumen.rb"], out.read_bytes())

    def test_rejects_bad_digests_duplicates_and_broken_syntax(self):
        with self.assertRaisesRegex(ValueError, "重複"):
            homebrew.render_formula("0.4.0", {rid: "a" * 64 for rid in homebrew.HOMEBREW_RIDS})
        with self.assertRaisesRegex(ValueError, "64 桁"):
            homebrew.render_formula("0.4.0", {**SAMPLE_DIGESTS, "osx-arm64": "not-hex"})

        formula = homebrew.render_formula("0.4.0", SAMPLE_DIGESTS)
        for mutated, pattern in (
            (formula.replace("end\n", "", 1), "閉じていない"),
            (formula.replace('version "0.4.0"', 'version "0.5.0"'), "期待と違う"),
            (formula.replace("MIT", "GPL-3.0"), "license"),
            (formula.replace("zumen-0.4.0-osx-arm64.tar.gz", "zumen-0.4.0-osx-x64.tar.gz"), "URL"),
        ):
            with self.subTest(pattern=pattern), self.assertRaisesRegex(ValueError, pattern):
                homebrew.verify_formula(mutated, expected_version="0.4.0", check_ruby=False)


if __name__ == "__main__":
    unittest.main()
