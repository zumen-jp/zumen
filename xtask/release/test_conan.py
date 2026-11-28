"""Conan 2.x レシピ生成・検証スクリプトの単体テスト。"""

import sys
import tempfile
import types
import unittest
from pathlib import Path

import conan
import package


SAMPLE_SHA256 = "a2" * 32


def _load_conanfile_class(source_text):
    """Conan 2.x の最小スタブを差し込んで生成済み conanfile.py の振る舞いを確かめる。"""
    class StubConanException(Exception):
        pass

    class StubConanInvalidConfiguration(StubConanException):
        pass

    class StubSettings:
        def __init__(self, os_name, arch):
            self.os = os_name
            self.arch = arch
            self.removed = []

        def rm_safe(self, key):
            self.removed.append(key)

    class StubComponent:
        def __init__(self):
            self.properties = {}
            self.libs = []
            self.includedirs = []
            self.requires = []

        def set_property(self, key, value):
            self.properties[key] = value

    class StubCppInfo:
        def __init__(self):
            self.properties = {}
            self.components = {}

        def set_property(self, key, value):
            self.properties[key] = value

    class _ComponentDict(dict):
        def __missing__(self, key):
            value = StubComponent()
            self[key] = value
            return value

    class StubConanFile:
        def __init__(self, os_name="Linux", arch="x86_64"):
            self.settings = StubSettings(os_name, arch)
            self.cpp_info = StubCppInfo()
            self.cpp_info.components = _ComponentDict()

    stub_conan = types.ModuleType("conan")
    stub_conan.ConanFile = StubConanFile
    stub_errors = types.ModuleType("conan.errors")
    stub_errors.ConanException = StubConanException
    stub_errors.ConanInvalidConfiguration = StubConanInvalidConfiguration
    stub_tools = types.ModuleType("conan.tools")
    stub_files = types.ModuleType("conan.tools.files")
    stub_files.copy = lambda *a, **k: None
    stub_files.get = lambda *a, **k: None
    stub_layout = types.ModuleType("conan.tools.layout")
    stub_layout.basic_layout = lambda *a, **k: None

    injected = {
        "conan": stub_conan,
        "conan.errors": stub_errors,
        "conan.tools": stub_tools,
        "conan.tools.files": stub_files,
        "conan.tools.layout": stub_layout,
    }
    previous = {name: sys.modules.get(name) for name in injected}
    try:
        sys.modules.update(injected)
        namespace = {}
        exec(compile(source_text, "conanfile.py", "exec"), namespace)
        return namespace["ZumenConan"], StubConanInvalidConfiguration
    finally:
        for name, old in previous.items():
            if old is None:
                sys.modules.pop(name, None)
            else:
                sys.modules[name] = old


class ConanTests(unittest.TestCase):
    def test_recipe_generation_is_deterministic_and_verifies(self):
        first = conan.render_recipe_files(package.VERSION, SAMPLE_SHA256)
        second = conan.render_recipe_files(package.VERSION, SAMPLE_SHA256.upper())
        self.assertEqual(first, second)
        info = conan.verify_recipe_files(first, expected_version=package.VERSION, expected_sha256=SAMPLE_SHA256)
        self.assertEqual(info["version"], package.VERSION)
        self.assertEqual(info["sha256"], SAMPLE_SHA256)
        # example.cpp はロケール非依存の純 ASCII（非 ASCII UTF-8 は 8 進エスケープ）にする
        first["all/test_package/src/example.cpp"].encode("ascii")

    def test_generate_writes_conan_center_index_layout(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            recipe_root = conan.generate(package.VERSION, SAMPLE_SHA256, root / "cci")
            self.assertEqual(recipe_root, root / "cci" / "recipes" / "zumen")
            files = {
                p.relative_to(recipe_root).as_posix(): p.read_text(encoding="utf-8")
                for p in recipe_root.rglob("*")
                if p.is_file()
            }
            conan.verify_recipe_files(files, expected_version=package.VERSION, expected_sha256=SAMPLE_SHA256)

    def test_generated_conanfile_validates_targets_and_exposes_cmake_targets(self):
        files = conan.render_recipe_files(package.VERSION, SAMPLE_SHA256)
        cls, invalid_exc = _load_conanfile_class(files["all/conanfile.py"])

        supported = (
            ("Windows", "x86_64", "zumen_abi1.dll"),
            ("Windows", "armv8", "zumen_abi1.dll"),
            ("Linux", "x86_64", "zumen_abi1"),
            ("Linux", "armv8", "zumen_abi1"),
            ("Macos", "armv8", "zumen_abi1"),
        )
        for os_name, arch, expected_lib in supported:
            with self.subTest(os=os_name, arch=arch):
                inst = cls(os_name, arch)
                inst.configure()
                self.assertEqual(inst.settings.removed, ["compiler.cppstd", "compiler.libcxx"])
                inst.validate()
                inst.package_info()
                self.assertEqual(inst.cpp_info.properties["cmake_file_name"], "Zumen")
                self.assertEqual(inst.cpp_info.properties["cmake_target_name"], "Zumen::zumen")
                self.assertEqual(inst.cpp_info.properties["pkg_config_name"], "zumen")
                self.assertEqual(inst.cpp_info.components["zumen"].libs, [expected_lib])
                self.assertEqual(inst.cpp_info.components["cpp"].properties["cmake_target_name"], "Zumen::cpp")
                self.assertEqual(inst.cpp_info.components["cpp"].requires, ["zumen"])

        for os_name, arch in (("Windows", "x86"), ("Macos", "x86_64"), ("Linux", "x86")):
            with self.subTest(unsupported=(os_name, arch)), self.assertRaises(invalid_exc):
                cls(os_name, arch).validate()

    def test_rejects_bad_sha256_wrong_version_and_missing_test_package(self):
        with self.assertRaisesRegex(ValueError, "64 桁"):
            conan.render_recipe_files(package.VERSION, "not-hex")

        base = conan.render_recipe_files(package.VERSION, SAMPLE_SHA256)
        missing = dict(base)
        del missing["all/test_package/src/example.cpp"]
        with self.assertRaisesRegex(ValueError, "ファイル構成"):
            conan.verify_recipe_files(missing)

        bad_sha = dict(base)
        bad_sha["all/conandata.yml"] = bad_sha["all/conandata.yml"].replace(SAMPLE_SHA256, SAMPLE_SHA256.upper())
        with self.assertRaisesRegex(ValueError, "小文字"):
            conan.verify_recipe_files(bad_sha)

        bad_ver = dict(base)
        bad_ver["config.yml"] = bad_ver["config.yml"].replace(package.VERSION, "9.9.9")
        with self.assertRaisesRegex(ValueError, "期待と違う"):
            conan.verify_recipe_files(bad_ver, expected_version=package.VERSION)

        bad_target = dict(base)
        bad_target["all/conanfile.py"] = bad_target["all/conanfile.py"].replace("Zumen::cpp", "Zumen::wrong")
        with self.assertRaisesRegex(ValueError, "Zumen::cpp"):
            conan.verify_recipe_files(bad_target)


if __name__ == "__main__":
    unittest.main()
