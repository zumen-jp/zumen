"""C・C++ の CMake 設定と pkg-config の生成・梱包・検証を確かめる。"""

import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import c_package
import licenses
import package
import sbom
from test_linux_abi import elf_fixture
from test_package import notice


class CPackageTests(unittest.TestCase):
    def test_exported_symbols_cover_c_abi_header(self):
        header = (licenses.ROOT / "bindings/c/include/zumen.h").read_bytes()
        symbols = c_package.exported_symbols(header)
        for name in c_package.REQUIRED_SYMBOLS:
            self.assertIn(name, symbols)
        self.assertIn("zm_take_arrow", symbols)
        def_text = c_package.render_def("zumen_abi1.dll", symbols).decode("ascii")
        self.assertTrue(def_text.startswith("LIBRARY zumen_abi1.dll\nEXPORTS\n"))
        self.assertIn("    zm_abi_version\n", def_text)

    def test_package_c_generates_relocatable_cmake_and_pkgconfig_for_all_targets(self):
        for target in licenses.TARGETS:
            rid = target["rid"]
            with self.subTest(rid=rid), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                built = root / "built"
                built.mkdir()
                if rid == "linux-x64":
                    library = elf_fixture(("GLIBC_2.34",), 62)
                elif rid == "linux-arm64":
                    library = elf_fixture(("GLIBC_2.34",), 183)
                else:
                    library = f"synthetic {rid} abi".encode()
                (built / target["library"]).write_bytes(library)
                if rid.startswith("win-"):
                    (built / (target["library"] + ".lib")).write_bytes(b"synthetic implib")
                notices = root / "licenses" / "native" / rid
                notice(notices / "abi", "abi", target["target"])
                ref = sbom.bom_ref("local", "zumen-abi", package.VERSION)
                receipt = {
                    "package": "zumen-abi",
                    "target": target["target"],
                    "features": "default",
                    "artifact": target["library"],
                    "sha256": sbom.digest(library),
                    "commit": "fixture",
                    "lock": "fixture",
                    "compiled": [ref],
                    "root": ref,
                    "tree": {ref: ["runtime", []]},
                }
                (built / (target["library"] + ".build.json")).write_bytes(sbom.encode(receipt))
                out = root / "out"
                with patch("sbom.extracted_graph", return_value=(ref, {ref: ("runtime", set())})):
                    archive = c_package.package_c(rid, built, root, out)
                entries = package.read_archive(archive)
                stem = f"zumen-c-{package.VERSION}-{rid}"
                for header in c_package.HEADERS:
                    self.assertIn(f"{stem}/include/{header}", entries)
                config = entries[f"{stem}/lib/cmake/Zumen/ZumenConfig.cmake"].decode("utf-8")
                version_cfg = entries[f"{stem}/lib/cmake/Zumen/ZumenConfigVersion.cmake"].decode("utf-8")
                pc = entries[f"{stem}/lib/pkgconfig/zumen.pc"].decode("utf-8")
                self.assertIn("Zumen::zumen", config)
                self.assertIn("Zumen::cpp", config)
                self.assertIn(f'set(Zumen_VERSION "{package.VERSION}")', config)
                self.assertIn(f'set(PACKAGE_VERSION "{package.VERSION}")', version_cfg)
                self.assertIn("prefix=${pcfiledir}/../..", pc)
                self.assertIn(f"Version: {package.VERSION}", pc)
                if rid.startswith("win-"):
                    self.assertIn(f"{stem}/bin/{target['library']}", entries)
                    self.assertIn(f"{stem}/lib/{target['library']}.lib", entries)
                    self.assertIn(f"{stem}/lib/zumen_abi1.def", entries)
                    self.assertIn("IMPORTED_IMPLIB", config)
                    self.assertIn("-lzumen_abi1.dll", pc)
                else:
                    self.assertIn(f"{stem}/lib/{target['library']}", entries)
                    self.assertIn("-lzumen_abi1", pc)
                    if rid.startswith("linux-"):
                        self.assertIn("IMPORTED_NO_SONAME TRUE", config)
                    else:
                        self.assertNotIn("IMPORTED_NO_SONAME", config)

    def test_windows_without_import_library_is_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            target = package.target_for("win-x64")
            built = root / "built"
            built.mkdir()
            library = b"synthetic dll"
            (built / target["library"]).write_bytes(library)
            notice(root / "licenses" / "native" / "win-x64" / "abi", "abi", target["target"])
            ref = sbom.bom_ref("local", "zumen-abi", package.VERSION)
            receipt = {
                "package": "zumen-abi",
                "target": target["target"],
                "features": "default",
                "artifact": target["library"],
                "sha256": sbom.digest(library),
                "commit": "fixture",
                "lock": "fixture",
                "compiled": [ref],
                "root": ref,
                "tree": {ref: ["runtime", []]},
            }
            (built / (target["library"] + ".build.json")).write_bytes(sbom.encode(receipt))
            with patch("sbom.extracted_graph", return_value=(ref, {ref: ("runtime", set())})), \
                    self.assertRaisesRegex(ValueError, "zumen_abi1.dll.lib"):
                c_package.package_c("win-x64", built, root, root / "out")

    def test_cmake_version_config_handles_0x_and_1x_semantics(self):
        zero = c_package.render_cmake_config_version("0.4.2").decode("utf-8")
        self.assertIn('if("0" EQUAL 0)', zero)
        self.assertIn('PACKAGE_FIND_VERSION_MINOR EQUAL "4"', zero)
        one = c_package.render_cmake_config_version("1.2.3").decode("utf-8")
        self.assertIn('if("1" EQUAL 0)', one)
        self.assertIn('PACKAGE_FIND_VERSION_MAJOR EQUAL "1"', one)
        with self.assertRaisesRegex(ValueError, "SemVer"):
            c_package.render_cmake_config_version("not-a-version")

    def test_tampered_archive_is_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            target = package.target_for("linux-x64")
            library = elf_fixture(("GLIBC_2.34",), 62)
            notice_dir = root / "licenses" / "native" / "linux-x64" / "abi"
            info, abi_notice = notice(notice_dir, "abi", target["target"])
            ref = sbom.bom_ref("local", "zumen-abi", package.VERSION)
            abi_bom = sbom.bind(notice_dir, info, target["library"], library)
            with patch("sbom.extracted_graph", return_value=(ref, {ref: ("runtime", set())})):
                archive = c_package.package_c_from_native("linux-x64", library, abi_notice, abi_bom, root / "out")
            entries = package.read_archive(archive)
            stem = f"zumen-c-{package.VERSION}-linux-x64"
            entries[f"{stem}/lib/pkgconfig/zumen.pc"] += b"# tampered\n"
            package.write_archive(archive, entries, None)
            with patch("sbom.extracted_graph", return_value=(ref, {ref: ("runtime", set())})), \
                    self.assertRaisesRegex(ValueError, "中身"):
                c_package.verify_c_archive(archive, target, package.VERSION, library, abi_notice, abi_bom)


    def test_pack_local_c_archive_generates_cmake_layout_without_sbom(self):
        for rid in ("linux-x64", "osx-arm64", "win-x64"):
            target = package.target_for(rid)
            with self.subTest(rid=rid), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                lib_path = root / target["library"]
                lib_path.write_bytes(b"synthetic abi binary")
                implib_path = None
                if rid.startswith("win-"):
                    implib_path = root / (target["library"] + ".lib")
                    implib_path.write_bytes(b"synthetic implib")
                archive = c_package.pack_local_c_archive(rid, lib_path, root / "out", implib_path=implib_path)
                entries = package.read_archive(archive)
                stem = f"zumen-c-{package.VERSION}-{rid}"
                for header in c_package.HEADERS:
                    self.assertIn(f"{stem}/include/{header}", entries)
                self.assertIn(f"{stem}/lib/cmake/Zumen/ZumenConfig.cmake", entries)
                self.assertIn(f"{stem}/lib/cmake/Zumen/ZumenConfigVersion.cmake", entries)
                self.assertIn(f"{stem}/lib/pkgconfig/zumen.pc", entries)
                if rid.startswith("win-"):
                    self.assertIn(f"{stem}/bin/{target['library']}", entries)
                    self.assertIn(f"{stem}/lib/{target['library']}.lib", entries)
                    self.assertIn(f"{stem}/lib/zumen_abi1.def", entries)
                else:
                    self.assertIn(f"{stem}/lib/{target['library']}", entries)

        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            lib_path = root / "zumen_abi1.dll"
            lib_path.write_bytes(b"synthetic dll")
            with self.assertRaisesRegex(ValueError, "インポートライブラリ"):
                c_package.pack_local_c_archive("win-x64", lib_path, root / "out")


if __name__ == "__main__":
    unittest.main()
