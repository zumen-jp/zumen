"""梱包の抜け・取り違えを確かめる。合成のバイナリは一時ディレクトリだけに置く。"""

import hashlib
import json
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

import dart_package
import go_module
import licenses
import package
import sbom
from test_linux_abi import elf_fixture


def notice(directory, kind, target):
    directory.mkdir(parents=True)
    content = f"test {kind} {target}\n".encode() + (licenses.ROOT / "LICENSE-MIT").read_bytes()
    info = {"package": f"zumen-{kind}", "target": target, "features": "default", "sha256": hashlib.sha256(content).hexdigest(),
            "license_expression": licenses.license_expression(["MIT"]),
            "dependencies": [{"name": "fixture", "version": "0.0.0", "licenses": ["MIT"]}]}
    (directory / "THIRD_PARTY_LICENSES").write_bytes(content)
    (directory / "license-info.json").write_text(json.dumps(info), encoding="utf-8")
    platform = next(t for t in licenses.TARGETS if t["target"] == target)
    filename = platform["library" if kind == "abi" else "exe"]
    ref = sbom.bom_ref("local", info["package"], package.VERSION)
    deps = [{"ref": ref, "dependsOn": []}]
    meta = {"component": {"bom-ref": ref, "scope": "required"}, "properties": [
        {"name": k, "value": v} for k, v in {"zumen:crate": info["package"], "zumen:artifact": filename,
        "zumen:features": "default", "zumen:commit": "fixture", "zumen:lock-sha256": "fixture",
        "cdx:rustc:sbom:target:triple": target}.items()]}
    (directory / sbom.DRAFT).write_bytes(sbom.encode({"metadata": meta, "components": [], "dependencies": deps}))
    return info, content


WASM_REF = sbom.bom_ref("local", "zumen-abi", package.VERSION)


def wasm_graph():
    """合成の wasm は依存の表を持たないので、取り出した結果を決めておく。"""
    return patch("sbom.extracted_graph", return_value=(WASM_REF, {WASM_REF: ("runtime", set())}))


def wasm_artifacts(artifacts):
    """配る wasm の全部を合成し、ライセンス本文・SBOM と一緒に置く。"""
    artifacts.mkdir()
    content = b"wasm third party\n" + (licenses.ROOT / "LICENSE-MIT").read_bytes()
    (artifacts / "THIRD_PARTY_LICENSES").write_bytes(content)
    documents = {}
    for module, target, filename, name in licenses.WASM_BUILDS:
        directory = artifacts / "licenses" / "wasm" / name
        directory.mkdir(parents=True)
        features = "default" if module == "default" else module
        info = {"package": "zumen-abi", "target": target, "features": features,
                "sha256": hashlib.sha256(content).hexdigest(),
                "license_expression": licenses.license_expression(["MIT"]),
                "dependencies": [{"name": "fixture", "version": "0.0.0", "licenses": ["MIT"]}]}
        (directory / "THIRD_PARTY_LICENSES").write_bytes(content)
        (directory / "license-info.json").write_text(json.dumps(info), encoding="utf-8")
        meta = {"component": {"bom-ref": WASM_REF, "scope": "required"}, "properties": [
            {"name": k, "value": v} for k, v in {"zumen:crate": "zumen-abi", "zumen:artifact": filename,
            "zumen:features": features, "zumen:commit": "fixture", "zumen:lock-sha256": "fixture",
            "cdx:rustc:sbom:target:triple": target}.items()]}
        (directory / sbom.DRAFT).write_bytes(sbom.encode({"metadata": meta, "components": [],
                                                          "dependencies": [{"ref": WASM_REF, "dependsOn": []}]}))
        binary = f"synthetic wasm {filename}".encode()
        (artifacts / filename).write_bytes(binary)
        with wasm_graph():
            documents["sboms/" + filename + ".cdx.json"] = sbom.bind(directory, info, filename, binary)
    package.write_archive(artifacts / package.WASM_BOMS, documents, None)
    return content, documents


class PackageTests(unittest.TestCase):
    def test_dart_pubspec_omits_only_the_source_publish_guard(self):
        source = (package.ROOT / "bindings/dart/pubspec.yaml").read_bytes().splitlines(keepends=True)
        self.assertEqual(source.count(b"publish_to: none\n"), 1)
        source.remove(b"publish_to: none\n")
        self.assertEqual(dart_package.dart_files()["pubspec.yaml"], b"".join(source))

    def test_colored_cargo_about_warning_is_rejected(self):
        result = subprocess.CompletedProcess([], 0, "", "\x1b[33mWARN\x1b[0m changed clarify checksum")
        with patch("licenses.subprocess.run", return_value=result), self.assertRaisesRegex(ValueError, "警告"):
            licenses.run_about(["cargo-about", "about", "generate"])

    def test_cargo_about_failure_keeps_the_reason(self):
        result = subprocess.CompletedProcess([], 1, "", "fixture failure")
        with patch("licenses.subprocess.run", return_value=result), self.assertRaisesRegex(ValueError, "fixture failure"):
            licenses.run_about(["cargo-about", "about", "generate"])

    def test_cargo_wrapper_filters_platform_and_clears_target_predicates(self):
        with tempfile.TemporaryDirectory() as temporary:
            stage = Path(temporary)
            fake_cargo = stage / "fake_cargo.py"
            fake_cargo.write_text(
                "import json, sys\n"
                "assert '--filter-platform' in sys.argv and 'wasm32-unknown-unknown' in sys.argv\n"
                "print(json.dumps({\n"
                "    'packages': [{'dependencies': [{'name': 'simdutf8', 'target': 'cfg(target_feature = \"simd128\")'}]}],\n"
                "    'resolve': {'nodes': [{'deps': [{'dep_kinds': [{'kind': None, 'target': 'cfg(target_feature = \"simd128\")'}]}]}]},\n"
                "}))\n",
                encoding="utf-8",
            )
            fake_launcher = stage / ("fake_cargo.cmd" if sys.platform == "win32" else "fake_cargo")
            if sys.platform == "win32":
                fake_launcher.write_text(f'@"{sys.executable}" "{fake_cargo}" %*\r\n', encoding="utf-8")
            else:
                fake_launcher.write_text(f'#!/bin/sh\nexec "{sys.executable}" "{fake_cargo}" "$@"\n', encoding="utf-8")
                fake_launcher.chmod(0o755)
            with patch("licenses.shutil.which", return_value=str(fake_launcher)):
                wrapper = licenses.cargo_wrapper(stage, "wasm32-unknown-unknown")
            out = json.loads(subprocess.check_output([str(wrapper), "metadata", "--format-version", "1"], text=True))
            self.assertIsNone(out["packages"][0]["dependencies"][0]["target"])
            self.assertIsNone(out["resolve"]["nodes"][0]["deps"][0]["dep_kinds"][0]["target"])

    def test_wrong_target_crate_and_changed_text_are_rejected(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary) / "notice"
            notice(directory, "abi", "x86_64-pc-windows-msvc")
            with self.assertRaisesRegex(ValueError, "target"):
                licenses.read_info(directory, "zumen-abi", "aarch64-pc-windows-msvc")
            with self.assertRaisesRegex(ValueError, "crate"):
                licenses.read_info(directory, "zumen-cli", "x86_64-pc-windows-msvc")
            (directory / "THIRD_PARTY_LICENSES").write_bytes(b"changed")
            with self.assertRaisesRegex(ValueError, "ハッシュ"):
                licenses.read_info(directory)

    def test_missing_body_and_spdx_placeholder_are_rejected(self):
        crate = {"name": "fixture", "version": "0.0.0", "repository": "https://example.test/fixture"}
        data = {"crates": [{"package": crate}], "licenses": []}
        with self.assertRaisesRegex(ValueError, "一致"):
            licenses.third_party(data)
        data["licenses"] = [{"id": "MIT", "text": "Copyright <year> <copyright holders>", "used_by": [{"crate": crate}]}]
        with self.assertRaisesRegex(ValueError, "定型"):
            licenses.third_party(data)

    def test_archives_and_wheel_keep_the_correct_notices(self):
        # 2 種類の圧縮を試す。実バイナリの 7 target は package-check.yml が同じ関数で確かめる。
        for rid in ("win-x64", "linux-x64"):
            with self.subTest(rid=rid), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                target = package.target_for(rid)
                built = root / "built"
                built.mkdir()
                library = elf_fixture() if rid == "linux-x64" else b"synthetic library for packaging tests"
                (built / target["library"]).write_bytes(library)
                if rid.startswith("win-"):
                    (built / (target["library"] + ".lib")).write_bytes(b"synthetic import library")
                executable = elf_fixture(executable=True) if rid == "linux-x64" else b"synthetic CLI for packaging tests"
                (built / target["exe"]).write_bytes(executable)
                notices = root / "licenses" / "native" / rid
                info, abi = notice(notices / "abi", "abi", target["target"])
                _, cli = notice(notices / "cli", "cli", target["target"])
                output = root / "out"
                for kind, filename in (("abi", target["library"]), ("cli", target["exe"])):
                    ref = sbom.bom_ref("local", "zumen-" + kind, package.VERSION)
                    receipt = {"package": "zumen-" + kind, "target": target["target"], "features": "default",
                               "artifact": filename, "sha256": sbom.digest((built / filename).read_bytes()),
                               "commit": "fixture", "lock": "fixture", "compiled": [ref],
                               "root": ref, "tree": {ref: ["runtime", []]}}
                    (built / (filename + ".build.json")).write_bytes(sbom.encode(receipt))

                def extract_fixture(binary):
                    name = "zumen-abi" if binary == library else "zumen-cli"
                    ref = sbom.bom_ref("local", name, package.VERSION)
                    return ref, {ref: ("runtime", set())}

                with patch("sbom.extracted_graph", side_effect=extract_fixture):
                    package.package_native(rid, built, root, output)
                self.assertEqual((output / "native" / rid / "THIRD_PARTY_LICENSES").read_bytes(), abi)
                extension = ".zip" if rid == "win-x64" else ".tar.gz"
                archive = output / f"zumen-{package.VERSION}-{rid}{extension}"
                self.assertEqual(package.read_archive(archive)[f"zumen-{package.VERSION}-{rid}/THIRD_PARTY_LICENSES"], cli)
                c_archive = output / f"zumen-c-{package.VERSION}-{rid}{extension}"
                c_entries = package.read_archive(c_archive)
                c_stem = f"zumen-c-{package.VERSION}-{rid}"
                self.assertIn(f"{c_stem}/lib/cmake/Zumen/ZumenConfig.cmake", c_entries)
                self.assertIn(f"{c_stem}/lib/cmake/Zumen/ZumenConfigVersion.cmake", c_entries)
                self.assertIn(f"{c_stem}/lib/pkgconfig/zumen.pc", c_entries)
                self.assertEqual(c_entries[f"{c_stem}/THIRD_PARTY_LICENSES"], abi)
                wheel = next((output / "wheels").glob("*.whl"))
                with zipfile.ZipFile(wheel) as source:
                    entries = {name: source.read(name) for name in source.namelist()}
                notice_name = f"zumen-{package.VERSION}.dist-info/licenses/THIRD_PARTY_LICENSES"
                self.assertEqual(entries[notice_name], abi)
                abi_bom = (output / "native" / rid / (target["library"] + ".cdx.json")).read_bytes()
                self.assertEqual(entries[f"zumen-{package.VERSION}.dist-info/sboms/{target['library']}.cdx.json"], abi_bom)
                vba_name = f"zumen-vba-{package.VERSION}-win-x64"
                if rid == "win-x64":
                    source = licenses.ROOT / "bindings/vba"
                    expected = {name: (licenses.ROOT / name).read_bytes() for name in ("LICENSE-MIT", "LICENSE-APACHE")}
                    expected.update({"zumen_abi1.dll": library, "zumen_abi1.dll.cdx.json": abi_bom,
                                     "THIRD_PARTY_LICENSES": abi, "README.md": (source / "README.md").read_bytes()})
                    for filename in ("ZumenNative.bas", "ZumenRuntime.bas", "ZumenSession.cls", "ZumenScene.cls",
                                     "ZumenScene3DLayout.bas", "ZumenScene3D.cls"):
                        expected[filename] = (source / filename).read_text(encoding="ascii").replace("\n", "\r\n").encode("ascii")
                    self.assertEqual(package.read_archive(output / (vba_name + ".zip")),
                                     {f"{vba_name}/{name}": content for name, content in expected.items()})
                else:
                    self.assertFalse(list(output.glob("zumen-vba-*.zip")))
                # 本文があっても RECORD に載っていなければ拒む。
                record_name = f"zumen-{package.VERSION}.dist-info/RECORD"
                entries[record_name] = b"\n".join(line for line in entries[record_name].splitlines()
                                                  if not line.startswith(notice_name.encode())) + b"\n"
                with zipfile.ZipFile(wheel, "w") as corrupt:
                    for name, content in entries.items():
                        corrupt.writestr(name, content)
                with self.assertRaisesRegex(ValueError, "RECORD"):
                    package.verify_wheel(wheel, target, library, abi, info["license_expression"], abi_bom)

    def test_standalone_wheel_rejects_another_target_notice(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            library = root / "zumen_abi1.dll"
            library.write_bytes(b"synthetic library")
            notice(root / "notice", "abi", "aarch64-pc-windows-msvc")
            result = subprocess.run([sys.executable, str(licenses.ROOT / "bindings/python/build_wheel.py"),
                                     str(library), "win_amd64", str(root / "out"), "--licenses", str(root / "notice")],
                                    capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertFalse((root / "out").exists())

    def test_linux_libraries_and_cli_above_the_floor_are_not_packaged(self):
        for rid, machine in (("linux-x64", 62), ("linux-arm64", 183)):
            for newer in ("abi", "cli"):
                with self.subTest(rid=rid, newer=newer), tempfile.TemporaryDirectory() as temporary:
                    root = Path(temporary)
                    target = package.target_for(rid)
                    built = root / "built"
                    built.mkdir()
                    for kind, filename in (("abi", target["library"]), ("cli", target["exe"])):
                        versions = ("GLIBC_2.38",) if kind == newer else ("GLIBC_2.34",)
                        (built / filename).write_bytes(elf_fixture(versions, machine, executable=kind == "cli"))
                        notice(root / "licenses" / "native" / rid / kind, kind, target["target"])
                    with self.assertRaisesRegex(ValueError, "GLIBC_2.38"):
                        package.package_native(rid, built, root, root / "out")
                    self.assertFalse((root / "out").exists())

    def test_standalone_linux_wheel_does_not_hide_a_newer_runtime_with_an_old_tag(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            library = root / "libzumen_abi1.so"
            library.write_bytes(elf_fixture(("GLIBC_2.38",)))
            notice(root / "notice", "abi", "x86_64-unknown-linux-gnu")
            result = subprocess.run([sys.executable, str(licenses.ROOT / "bindings/python/build_wheel.py"),
                                     str(library), "manylinux_2_34_x86_64", str(root / "out"),
                                     "--licenses", str(root / "notice")], capture_output=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(b"GLIBC_2.38", result.stderr)
            self.assertFalse((root / "out").exists())


    def test_npm_packages_pack_all_four_with_licenses_and_metadata(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            artifacts, out = root / "artifacts", root / "out"
            wasm_artifacts(artifacts)
            with wasm_graph():
                package.package_npm(artifacts, out)
            expected_names = {
                f"zumen-jp-zumen-{package.VERSION}.tgz",
                f"zumen-jp-view2d-{package.VERSION}.tgz",
                f"zumen-jp-view3d-{package.VERSION}.tgz",
                f"zumen-jp-react-{package.VERSION}.tgz",
            }
            self.assertEqual({p.name for p in out.glob("*.tgz")}, expected_names)
            for slug in ("view2d", "view3d", "react"):
                entries = package.read_archive(out / f"zumen-jp-{slug}-{package.VERSION}.tgz")
                self.assertEqual(entries["package/LICENSE-MIT"], (licenses.ROOT / "LICENSE-MIT").read_bytes())
                self.assertEqual(entries["package/LICENSE-APACHE"], (licenses.ROOT / "LICENSE-APACHE").read_bytes())
                self.assertFalse(any(name.startswith(("package/test/", "package/example/")) for name in entries))

    def test_go_module_packs_the_default_wasm_and_rejects_another_sbom(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            artifacts, out = root / "artifacts", root / "out"
            content, documents = wasm_artifacts(artifacts)
            name = "zumen_abi1.wasm"
            run, tested = subprocess.run, []

            def without_go(command, **options):
                # 合成の wasm は動かないので、Go の試験だけを置き換える。git ls-files はそのまま呼ぶ。
                if command[0] != "go":
                    return run(command, **options)
                tested.append({path.name for path in options["cwd"].iterdir()})
                return subprocess.CompletedProcess(command, 0)

            with wasm_graph(), patch("go_module.subprocess.run", side_effect=without_go):
                go_module.package_go(artifacts, out)
            archive = out / f"zumen-go-{package.VERSION}.tar.gz"
            packed = package.read_archive(archive)
            self.assertEqual(packed[name], (artifacts / name).read_bytes())
            self.assertEqual(packed[name + ".cdx.json"], documents["sboms/" + name + ".cdx.json"])
            self.assertEqual(packed["THIRD_PARTY_LICENSES"], content)
            self.assertFalse(any(path.endswith("_test.go") for path in packed))
            self.assertEqual(len(tested), 1)
            self.assertLess(set(packed), tested[0])

            archive.unlink()
            other = documents["sboms/zumen_abi1_drawing.wasm.cdx.json"]
            package.write_archive(artifacts / package.WASM_BOMS, {**documents, "sboms/" + name + ".cdx.json": other}, None)
            with wasm_graph(), patch("go_module.subprocess.run", side_effect=without_go), self.assertRaises(ValueError):
                go_module.package_go(artifacts, out)
            self.assertFalse(archive.exists())

    def test_npm_metadata_rejects_private_wrong_version_repo_and_runtime_deps(self):
        base = {
            "name": "@zumen-jp/view3d",
            "version": package.VERSION,
            "license": "MIT OR Apache-2.0",
            "type": "module",
            "repository": {"type": "git", "url": package.NPM_REPOSITORY_URL, "directory": "packages/view3d"},
            "exports": {".": {"types": "./src/index.d.ts", "default": "./src/index.js"}},
            "peerDependencies": {"@zumen-jp/zumen": f"^{package.VERSION}", "three": ">=0.187.0 <0.189.0"},
        }
        packed = {"package/src/index.d.ts": b"", "package/src/index.js": b""}
        package.verify_npm_metadata(base, "@zumen-jp/view3d", "packages/view3d", packed)
        cases = (
            ({**base, "private": True}, "private"),
            ({**base, "version": "0.1.0"}, "version"),
            ({**base, "repository": {**base["repository"], "directory": "bindings/js"}}, "repository"),
            ({**base, "dependencies": {"three": "0.187.0"}}, "バンドル依存"),
            ({**base, "peerDependencies": {"@zumen-jp/zumen": "^0.1.0"}}, "peerDependencies"),
            ({**base, "exports": {".": {"types": "./src/missing.d.ts", "default": "./src/index.js"}}}, "exports"),
        )
        for broken, pattern in cases:
            with self.subTest(pattern=pattern), self.assertRaisesRegex(ValueError, pattern):
                package.verify_npm_metadata(broken, "@zumen-jp/view3d", "packages/view3d", packed)


if __name__ == "__main__":
    unittest.main()
