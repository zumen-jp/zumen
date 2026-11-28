"""Conan 2.x 向けのレシピ（conanfile.py・conandata.yml・config.yml・test_package/）を生成・検証する。"""

import argparse
import ast
import json
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

import c_package
from licenses import ROOT
from package import VERSION, require, target_for
from recipe_common import (
    HOMEPAGE,
    LICENSE_EXPRESSION,
    REPO,
    check_text_hygiene,
    hash_file,
    normalize_sha256,
    representative_conformance_spec,
    rust_toolchain_version,
    source_archive_url,
    version_from_tag,
)

RECIPE_NAME = "zumen"
DESCRIPTION = "Open-source CAD, BIM, civil, and point-cloud C/C++ ABI library"


def _cpp_string_literal(text):
    """UTF-8 文字列を、文字コード設定に依存しない純 ASCII の C++17 文字列リテラルへ変換する。"""
    out = ['"']
    for byte in text.encode("utf-8"):
        if byte == ord("\\"):
            out.append("\\\\")
        elif byte == ord('"'):
            out.append('\\"')
        elif byte == ord("\n"):
            out.append("\\n")
        elif byte == ord("\r"):
            out.append("\\r")
        elif byte == ord("\t"):
            out.append("\\t")
        elif 0x20 <= byte <= 0x7E:
            out.append(chr(byte))
        else:
            out.append(f"\\{byte:03o}")
    out.append('"')
    return "".join(out)


def render_config_yml(version):
    c_package.parse_version(version)
    return "\n".join([
        "versions:",
        f'  "{version}":',
        "    folder: all",
    ]) + "\n"


def render_conandata_yml(version, source_sha256, *, repo=REPO):
    c_package.parse_version(version)
    digest = normalize_sha256(source_sha256, "conandata sha256")
    url = source_archive_url(version, repo=repo)
    return "\n".join([
        "sources:",
        f'  "{version}":',
        f'    url: "{url}"',
        f'    sha256: "{digest}"',
    ]) + "\n"


def render_conanfile_py(*, source_root=ROOT):
    rust_ver = rust_toolchain_version(source_root)
    headers_tuple = ", ".join(repr(h) for h in c_package.HEADERS)
    return f'''"""zumen Conan 2.x レシピ（生成ファイル）。"""

import os
import re
import shutil
import subprocess

from conan import ConanFile
from conan.errors import ConanException, ConanInvalidConfiguration
from conan.tools.files import copy, get
from conan.tools.layout import basic_layout

required_conan_version = ">=2.0"

RUST_MIN_VERSION = {rust_ver!r}
HEADERS = ({headers_tuple})
RUST_TARGETS = {{
    ("Windows", "x86_64"): ("x86_64-pc-windows-msvc", "zumen_abi1.dll"),
    ("Windows", "armv8"): ("aarch64-pc-windows-msvc", "zumen_abi1.dll"),
    ("Linux", "x86_64"): ("x86_64-unknown-linux-gnu", "libzumen_abi1.so"),
    ("Linux", "armv8"): ("aarch64-unknown-linux-gnu", "libzumen_abi1.so"),
    ("Macos", "armv8"): ("aarch64-apple-darwin", "libzumen_abi1.dylib"),
}}


def _parse_semver(text):
    match = re.search(r"([0-9]+)\\.([0-9]+)\\.([0-9]+)", text)
    if not match:
        return None
    return (int(match.group(1)), int(match.group(2)), int(match.group(3)))


class ZumenConan(ConanFile):
    name = {RECIPE_NAME!r}
    description = {DESCRIPTION!r}
    license = {LICENSE_EXPRESSION!r}
    url = "https://github.com/conan-io/conan-center-index"
    homepage = {HOMEPAGE!r}
    topics = ("cad", "dxf", "dwg", "sxf", "jww", "bim", "ifc", "civil", "pointcloud")
    package_type = "shared-library"
    settings = "os", "arch", "compiler", "build_type"

    def _target_spec(self):
        return RUST_TARGETS.get((str(self.settings.os), str(self.settings.arch)))

    def configure(self):
        # C ABI 共有ライブラリとヘッダー専用 C++17 ラッパーのため、C++ 標準ライブラリの差分で ID を分けない
        self.settings.rm_safe("compiler.cppstd")
        self.settings.rm_safe("compiler.libcxx")

    def layout(self):
        basic_layout(self, src_folder="src")

    def validate(self):
        if self._target_spec() is None:
            raise ConanInvalidConfiguration(
                f"zumen supports 64-bit Windows/Linux (x86_64, armv8) and macOS armv8 only "
                f"(got os={{self.settings.os}}, arch={{self.settings.arch}})"
            )

    def source(self):
        get(self, **self.conan_data["sources"][self.version], strip_root=True)

    def _check_rust_toolchain(self):
        cargo = shutil.which("cargo")
        rustc = shutil.which("rustc")
        if not cargo or not rustc:
            raise ConanException(f"zumen requires cargo and rustc >= {{RUST_MIN_VERSION}} on PATH")
        out = subprocess.check_output([rustc, "--version"], text=True).strip()
        found = _parse_semver(out)
        required = _parse_semver(RUST_MIN_VERSION)
        if found is None or required is None or found < required:
            raise ConanException(f"zumen requires Rust >= {{RUST_MIN_VERSION}} (found {{out}})")
        return cargo

    def build(self):
        spec = self._target_spec()
        if spec is None:
            raise ConanInvalidConfiguration("Unsupported target")
        rust_target, _ = spec
        cargo = self._check_rust_toolchain()
        env = dict(os.environ)
        env["CARGO_TARGET_DIR"] = os.path.join(self.build_folder, "cargo-target")
        if str(self.settings.os) == "Macos":
            env.setdefault("MACOSX_DEPLOYMENT_TARGET", "14.0")
        subprocess.run(
            [cargo, "build", "--release", "--locked", "-p", "zumen-abi", "--target", rust_target],
            cwd=self.source_folder,
            env=env,
            check=True,
        )

    def package(self):
        spec = self._target_spec()
        if spec is None:
            raise ConanInvalidConfiguration("Unsupported target")
        rust_target, lib_name = spec
        for lic in ("LICENSE-MIT", "LICENSE-APACHE"):
            copy(self, lic, src=self.source_folder, dst=os.path.join(self.package_folder, "licenses"))
        third_party = os.path.join(self.source_folder, "THIRD_PARTY_LICENSES")
        if os.path.isfile(third_party):
            copy(
                self,
                "THIRD_PARTY_LICENSES",
                src=self.source_folder,
                dst=os.path.join(self.package_folder, "licenses"),
            )

        include_src = os.path.join(self.source_folder, "bindings", "c", "include")
        include_dst = os.path.join(self.package_folder, "include")
        for header in HEADERS:
            copy(self, header, src=include_src, dst=include_dst)

        out_dir = os.path.join(self.build_folder, "cargo-target", rust_target, "release")
        if str(self.settings.os) == "Windows":
            copy(self, lib_name, src=out_dir, dst=os.path.join(self.package_folder, "bin"))
            copy(self, f"{{lib_name}}.lib", src=out_dir, dst=os.path.join(self.package_folder, "lib"))
        else:
            copy(self, lib_name, src=out_dir, dst=os.path.join(self.package_folder, "lib"))

    def package_info(self):
        self.cpp_info.set_property("cmake_file_name", "Zumen")
        self.cpp_info.set_property("cmake_target_name", "Zumen::zumen")
        self.cpp_info.set_property("pkg_config_name", "zumen")

        lib_base = "zumen_abi1.dll" if str(self.settings.os) == "Windows" else "zumen_abi1"
        self.cpp_info.components["zumen"].set_property("cmake_target_name", "Zumen::zumen")
        self.cpp_info.components["zumen"].set_property("pkg_config_name", "zumen")
        self.cpp_info.components["zumen"].libs = [lib_base]
        self.cpp_info.components["zumen"].includedirs = ["include"]

        self.cpp_info.components["cpp"].set_property("cmake_target_name", "Zumen::cpp")
        self.cpp_info.components["cpp"].requires = ["zumen"]
'''


def render_test_package_conanfile():
    return '''"""zumen Conan 2.x test_package レシピ（生成ファイル）。"""

import os

from conan import ConanFile
from conan.tools.build import can_run
from conan.tools.cmake import CMake, cmake_layout


class ZumenTestConan(ConanFile):
    settings = "os", "compiler", "build_type", "arch"
    generators = "CMakeDeps", "CMakeToolchain"

    def requirements(self):
        self.requires(self.tested_reference_str)

    def layout(self):
        cmake_layout(self)

    def build(self):
        cmake = CMake(self)
        cmake.configure()
        cmake.build()

    def test(self):
        if can_run(self):
            for name in ("example_c", "example"):
                cmd = os.path.join(self.cpp.build.bindir, name)
                self.run(cmd, env="conanrun")
'''


def render_test_package_cmake():
    return "\n".join([
        "cmake_minimum_required(VERSION 3.20)",
        "project(zumen_conan_test LANGUAGES C CXX)",
        "",
        "find_package(Zumen CONFIG REQUIRED)",
        "",
        "add_executable(example_c src/example.c)",
        "set_target_properties(example_c PROPERTIES",
        "    C_STANDARD 11",
        "    C_STANDARD_REQUIRED ON",
        "    C_EXTENSIONS OFF",
        ")",
        "target_link_libraries(example_c PRIVATE Zumen::zumen)",
        "",
        "add_executable(example src/example.cpp)",
        "set_target_properties(example PROPERTIES",
        "    CXX_STANDARD 17",
        "    CXX_STANDARD_REQUIRED ON",
        "    CXX_EXTENSIONS OFF",
        ")",
        "target_link_libraries(example PRIVATE Zumen::cpp)",
        "",
        "if(MSVC)",
        "    target_compile_options(example_c PRIVATE /W4 /WX /utf-8)",
        "    target_compile_options(example PRIVATE /W4 /WX /utf-8 /EHsc)",
        "else()",
        "    target_compile_options(example_c PRIVATE -Wall -Wextra -Wpedantic -Werror)",
        "    target_compile_options(example PRIVATE -Wall -Wextra -Wpedantic -Werror)",
        "endif()",
        "",
        "if(WIN32)",
        "    foreach(target example_c example)",
        "        add_custom_command(TARGET ${target} POST_BUILD",
        "            COMMAND ${CMAKE_COMMAND} -E copy_if_different",
        '                "$<TARGET_FILE:Zumen::zumen>"',
        '                "$<TARGET_FILE_DIR:${target}>"',
        "        )",
        "    endforeach()",
        "else()",
        "    set_target_properties(example_c example PROPERTIES",
        '        BUILD_RPATH "$<TARGET_FILE_DIR:Zumen::zumen>"',
        "    )",
        "endif()",
    ]) + "\n"


def render_test_package_example_c():
    return """/* Conan test_package minimal C11 check (Zumen::zumen) */

#include <stdio.h>
#include <string.h>

#include "zumen.h"

int main(void) {
    static const char caps[] = "{\\"v\\":1,\\"op\\":\\"capabilities\\"}";
    zm_session *session = NULL;
    zm_buf response = {NULL, 0};

    if (zm_abi_version() != (uint32_t)ZM_ABI_VERSION) {
        fprintf(stderr, "ABI version mismatch\\n");
        return 1;
    }
    if (zm_session_new(NULL, 0, &session) != ZM_OK || session == NULL) {
        fprintf(stderr, "zm_session_new failed\\n");
        return 2;
    }
    if (zm_call(session, (const uint8_t *)caps, sizeof caps - 1, &response) != ZM_OK || response.ptr == NULL) {
        fprintf(stderr, "capabilities call failed\\n");
        zm_free(&response);
        zm_session_close(session);
        return 3;
    }
    zm_free(&response);
    zm_session_close(session);
    return 0;
}
"""


def render_test_package_example_cpp(*, source_root=ROOT):
    """代表操作と共通適合ハッシュ（capabilities + scene.json 0..4）を照合する C++17 テスト。"""
    spec = representative_conformance_spec(source_root)
    caps_req = json.dumps(spec["capabilities_request"], ensure_ascii=False, separators=(",", ":"))
    open_req = json.dumps(spec["open_request"], ensure_ascii=False, separators=(",", ":"))
    scene_req = json.dumps(spec["scene_request"], ensure_ascii=False, separators=(",", ":"))
    return (
        "// Conan test_package C++17 conformance check (Zumen::cpp)\n\n"
        "#include <array>\n"
        "#include <cstdint>\n"
        "#include <cstring>\n"
        "#include <iomanip>\n"
        "#include <iostream>\n"
        "#include <sstream>\n"
        "#include <string>\n"
        "#include <string_view>\n"
        "#include <vector>\n\n"
        '#include "zumen.hpp"\n\n'
        "namespace {\n\n"
        "uint32_t rotr(uint32_t value, unsigned bits) {\n"
        "    return (value >> bits) | (value << (32u - bits));\n"
        "}\n\n"
        "std::string sha256_hex(const uint8_t *data, std::size_t len) {\n"
        "    static constexpr std::array<uint32_t, 64> k = {\n"
        "        0x428a2f98u, 0x71374491u, 0xb5c0fbcfu, 0xe9b5dba5u, 0x3956c25bu, 0x59f111f1u, 0x923f82a4u, 0xab1c5ed5u,\n"
        "        0xd807aa98u, 0x12835b01u, 0x243185beu, 0x550c7dc3u, 0x72be5d74u, 0x80deb1feu, 0x9bdc06a7u, 0xc19bf174u,\n"
        "        0xe49b69c1u, 0xefbe4786u, 0x0fc19dc6u, 0x240ca1ccu, 0x2de92c6fu, 0x4a7484aau, 0x5cb0a9dcu, 0x76f988dau,\n"
        "        0x983e5152u, 0xa831c66du, 0xb00327c8u, 0xbf597fc7u, 0xc6e00bf3u, 0xd5a79147u, 0x06ca6351u, 0x14292967u,\n"
        "        0x27b70a85u, 0x2e1b2138u, 0x4d2c6dfcu, 0x53380d13u, 0x650a7354u, 0x766a0abbu, 0x81c2c92eu, 0x92722c85u,\n"
        "        0xa2bfe8a1u, 0xa81a664bu, 0xc24b8b70u, 0xc76c51a3u, 0xd192e819u, 0xd6990624u, 0xf40e3585u, 0x106aa070u,\n"
        "        0x19a4c116u, 0x1e376c08u, 0x2748774cu, 0x34b0bcb5u, 0x391c0cb3u, 0x4ed8aa4au, 0x5b9cca4fu, 0x682e6ff3u,\n"
        "        0x748f82eeu, 0x78a5636fu, 0x84c87814u, 0x8cc70208u, 0x90befffau, 0xa4506cebu, 0xbef9a3f7u, 0xc67178f2u,\n"
        "    };\n"
        "    std::array<uint32_t, 8> h = {\n"
        "        0x6a09e667u, 0xbb67ae85u, 0x3c6ef372u, 0xa54ff53au,\n"
        "        0x510e527fu, 0x9b05688cu, 0x1f83d9abu, 0x5be0cd19u,\n"
        "    };\n"
        "    std::vector<uint8_t> msg(data, data + len);\n"
        "    msg.push_back(0x80u);\n"
        "    while ((msg.size() % 64u) != 56u) {\n"
        "        msg.push_back(0u);\n"
        "    }\n"
        "    uint64_t bit_len = static_cast<uint64_t>(len) * 8u;\n"
        "    for (int shift = 56; shift >= 0; shift -= 8) {\n"
        "        msg.push_back(static_cast<uint8_t>((bit_len >> shift) & 0xffu));\n"
        "    }\n"
        "    for (std::size_t off = 0; off < msg.size(); off += 64u) {\n"
        "        std::array<uint32_t, 64> w{};\n"
        "        for (std::size_t i = 0; i < 16u; ++i) {\n"
        "            w[i] = (static_cast<uint32_t>(msg[off + i * 4u]) << 24u) |\n"
        "                   (static_cast<uint32_t>(msg[off + i * 4u + 1u]) << 16u) |\n"
        "                   (static_cast<uint32_t>(msg[off + i * 4u + 2u]) << 8u) |\n"
        "                   static_cast<uint32_t>(msg[off + i * 4u + 3u]);\n"
        "        }\n"
        "        for (std::size_t i = 16u; i < 64u; ++i) {\n"
        "            uint32_t s0 = rotr(w[i - 15u], 7u) ^ rotr(w[i - 15u], 18u) ^ (w[i - 15u] >> 3u);\n"
        "            uint32_t s1 = rotr(w[i - 2u], 17u) ^ rotr(w[i - 2u], 19u) ^ (w[i - 2u] >> 10u);\n"
        "            w[i] = w[i - 16u] + s0 + w[i - 7u] + s1;\n"
        "        }\n"
        "        uint32_t a = h[0], b = h[1], c = h[2], d = h[3], e = h[4], f = h[5], g = h[6], hh = h[7];\n"
        "        for (std::size_t i = 0; i < 64u; ++i) {\n"
        "            uint32_t s1 = rotr(e, 6u) ^ rotr(e, 11u) ^ rotr(e, 25u);\n"
        "            uint32_t ch = (e & f) ^ ((~e) & g);\n"
        "            uint32_t t1 = hh + s1 + ch + k[i] + w[i];\n"
        "            uint32_t s0 = rotr(a, 2u) ^ rotr(a, 13u) ^ rotr(a, 22u);\n"
        "            uint32_t maj = (a & b) ^ (a & c) ^ (b & c);\n"
        "            uint32_t t2 = s0 + maj;\n"
        "            hh = g; g = f; f = e; e = d + t1;\n"
        "            d = c; c = b; b = a; a = t1 + t2;\n"
        "        }\n"
        "        h[0] += a; h[1] += b; h[2] += c; h[3] += d;\n"
        "        h[4] += e; h[5] += f; h[6] += g; h[7] += hh;\n"
        "    }\n"
        "    std::ostringstream oss;\n"
        "    oss << std::hex << std::setfill('0');\n"
        "    for (uint32_t word : h) {\n"
        "        oss << std::setw(8) << word;\n"
        "    }\n"
        "    return oss.str();\n"
        "}\n\n"
        "bool check_hash(const char *label, const zumen::Bytes &bytes, std::string_view expected) {\n"
        "    std::string actual = sha256_hex(bytes.data(), bytes.size());\n"
        "    if (actual != expected) {\n"
        '        std::cerr << label << " hash mismatch: actual=" << actual << " expected=" << expected << "\\n";\n'
        "        return false;\n"
        "    }\n"
        "    return true;\n"
        "}\n\n"
        "}  // namespace\n\n"
        "int main() {\n"
        "    try {\n"
        "        zumen::Session session = zumen::Session::open();\n"
        f"        zumen::Bytes caps = session.call({_cpp_string_literal(caps_req)});\n"
        f'        if (!check_hash("capabilities", caps, {_cpp_string_literal(spec["capabilities_sha256"])})) return 1;\n\n'
        f"        session.push({_cpp_string_literal(spec['dxf_name'])}, {_cpp_string_literal(spec['dxf_text'])});\n"
        f"        session.push({_cpp_string_literal(spec['palette_name'])}, {_cpp_string_literal(spec['palette_text'])});\n"
        f"        zumen::Bytes opened = session.call({_cpp_string_literal(open_req)});\n"
        f'        if (!check_hash("scene.open", opened, {_cpp_string_literal(spec["open_sha256"])})) return 2;\n\n'
        f"        zumen::Bytes scene_resp = session.call({_cpp_string_literal(scene_req)});\n"
        f'        if (!check_hash("scene.call", scene_resp, {_cpp_string_literal(spec["scene_response_sha256"])})) return 3;\n\n'
        "        zumen::Bytes blob = session.take(0);\n"
        f'        if (!check_hash("scene.blob", blob, {_cpp_string_literal(spec["scene_blob_sha256"])})) return 4;\n\n'
        "        zumen::Scene scene = zumen::Scene::read(blob);\n"
        "        if (scene.column<double>(ZM_SCENE_SECTION_CHUNK_ORIGINS).rows() != 1u ||\n"
        "            scene.column<float>(ZM_SCENE_SECTION_TEXT_XY).rows() != 1u ||\n"
        "            scene.column<float>(ZM_SCENE_SECTION_POINT_XY).rows() != 1u) {\n"
        '            std::cerr << "unexpected scene section rows\\n";\n'
        "            return 5;\n"
        "        }\n"
        "        return 0;\n"
        "    } catch (const std::exception &error) {\n"
        '        std::cerr << error.what() << "\\n";\n'
        "        return 6;\n"
        "    }\n"
        "}\n"
    )


def render_recipe_files(version, source_sha256, *, repo=REPO, source_root=ROOT):
    return {
        "config.yml": render_config_yml(version),
        "all/conandata.yml": render_conandata_yml(version, source_sha256, repo=repo),
        "all/conanfile.py": render_conanfile_py(source_root=source_root),
        "all/test_package/conanfile.py": render_test_package_conanfile(),
        "all/test_package/CMakeLists.txt": render_test_package_cmake(),
        "all/test_package/src/example.c": render_test_package_example_c(),
        "all/test_package/src/example.cpp": render_test_package_example_cpp(source_root=source_root),
    }


def verify_recipe_files(files, *, expected_version=None, expected_sha256=None, repo=REPO, source_root=ROOT):
    expected_keys = {
        "config.yml",
        "all/conandata.yml",
        "all/conanfile.py",
        "all/test_package/conanfile.py",
        "all/test_package/CMakeLists.txt",
        "all/test_package/src/example.c",
        "all/test_package/src/example.cpp",
    }
    require(set(files) == expected_keys, f"Conan レシピのファイル構成が違う: {sorted(files)}")
    for name, text in files.items():
        check_text_hygiene(text, name)

    cfg_match = re.search(r'^  "([^"]+)":\n    folder: all$', files["config.yml"], re.MULTILINE)
    require(cfg_match is not None, "config.yml にバージョンと folder: all の定義がない")
    version = cfg_match[1]
    c_package.parse_version(version)
    if expected_version is not None:
        require(version == expected_version, f"config.yml のバージョンが期待と違う: {version} != {expected_version}")

    expected_url = source_archive_url(version, repo=repo)
    data_text = files["all/conandata.yml"]
    require(f'  "{version}":' in data_text and f'    url: "{expected_url}"' in data_text,
            "conandata.yml のバージョンまたは URL が一致しない")
    sha_match = re.search(r'^    sha256: "([0-9a-fA-F]+)"$', data_text, re.MULTILINE)
    require(sha_match is not None, "conandata.yml に sha256 がない")
    digest = normalize_sha256(sha_match[1], "conandata sha256")
    require(sha_match[1] == digest, "conandata.yml の sha256 は小文字 16 進にする")
    if expected_sha256 is not None:
        require(digest == normalize_sha256(expected_sha256), "conandata.yml の sha256 が期待値と一致しない")

    for py_name in ("all/conanfile.py", "all/test_package/conanfile.py"):
        tree = ast.parse(files[py_name], filename=py_name)
        compile(tree, py_name, "exec")

    conanfile = files["all/conanfile.py"]
    rust_ver = rust_toolchain_version(source_root)
    for snippet in (
        'required_conan_version = ">=2.0"',
        f"RUST_MIN_VERSION = {rust_ver!r}",
        'package_type = "shared-library"',
        f"license = {LICENSE_EXPRESSION!r}",
        'set_property("cmake_file_name", "Zumen")',
        'set_property("cmake_target_name", "Zumen::zumen")',
        'set_property("cmake_target_name", "Zumen::cpp")',
        'set_property("pkg_config_name", "zumen")',
        "def validate(self):",
        "def package_info(self):",
        "ConanInvalidConfiguration",
    ):
        require(snippet in conanfile, f"conanfile.py に必須の Conan 2.x 記述がない: {snippet}")

    test_conanfile = files["all/test_package/conanfile.py"]
    for snippet in ("CMakeDeps", "CMakeToolchain", "cmake_layout", "can_run", "tested_reference_str"):
        require(snippet in test_conanfile, f"test_package/conanfile.py に必須の記述がない: {snippet}")

    cmake_text = files["all/test_package/CMakeLists.txt"]
    for snippet in ("find_package(Zumen CONFIG REQUIRED)", "Zumen::zumen", "Zumen::cpp"):
        require(snippet in cmake_text, f"test_package/CMakeLists.txt に必須の記述がない: {snippet}")

    spec = representative_conformance_spec(source_root)
    example_cpp = files["all/test_package/src/example.cpp"]
    for digest_key in ("capabilities_sha256", "open_sha256", "scene_response_sha256", "scene_blob_sha256"):
        require(spec[digest_key] in example_cpp, f"test_package/src/example.cpp に {digest_key} がない")

    return {"version": version, "sha256": digest, "source_url": expected_url}


def generate(version, source_sha256, output_dir, *, repo=REPO, source_root=ROOT):
    files = render_recipe_files(version, source_sha256, repo=repo, source_root=source_root)
    verify_recipe_files(files, expected_version=version, expected_sha256=source_sha256,
                        repo=repo, source_root=source_root)
    recipe_root = Path(output_dir) / "recipes" / RECIPE_NAME
    for rel, content in sorted(files.items()):
        dest = recipe_root / rel
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(content.encode("utf-8"))
    return recipe_root


def verify_test_package_cmake(recipe_root, library_path, rid, *, implib_path=None, cmake=None, source_root=ROOT):
    """生成した test_package（CMakeLists.txt・example.c・example.cpp）を実 CMake でビルド・実行する。"""
    cmake_exe = cmake or shutil.which("cmake")
    require(cmake_exe is not None, "cmake が見つからない")
    recipe_root = Path(recipe_root).resolve()
    files = {
        p.relative_to(recipe_root).as_posix(): p.read_text(encoding="utf-8")
        for p in sorted(recipe_root.rglob("*"))
        if p.is_file()
    }
    info = verify_recipe_files(files, source_root=source_root)
    version = info["version"]
    target = target_for(rid)
    windows = rid.startswith("win-")
    lib_name = target["library"]

    with tempfile.TemporaryDirectory(prefix="zumen-conan-cmake-") as temporary:
        stage = Path(temporary)
        prefix = stage / "prefix"
        (prefix / "include").mkdir(parents=True)
        (prefix / "lib" / "cmake" / "Zumen").mkdir(parents=True)
        for header in c_package.HEADERS:
            shutil.copyfile(source_root / "bindings/c/include" / header, prefix / "include" / header)
        if windows:
            require(implib_path is not None and Path(implib_path).is_file(),
                    "Windows の Conan test_package 検証にはインポートライブラリ（.dll.lib）が必要")
            (prefix / "bin").mkdir(parents=True)
            shutil.copyfile(library_path, prefix / "bin" / lib_name)
            shutil.copyfile(implib_path, prefix / "lib" / (lib_name + ".lib"))
        else:
            shutil.copyfile(library_path, prefix / "lib" / lib_name)
        (prefix / "lib" / "cmake" / "Zumen" / "ZumenConfig.cmake").write_bytes(
            c_package.render_cmake_config(target, version)
        )
        (prefix / "lib" / "cmake" / "Zumen" / "ZumenConfigVersion.cmake").write_bytes(
            c_package.render_cmake_config_version(version)
        )

        test_src = recipe_root / "all" / "test_package"
        build_dir = stage / "build"
        subprocess.run(
            [cmake_exe, "-S", str(test_src), "-B", str(build_dir), f"-DCMAKE_PREFIX_PATH={prefix}"],
            check=True,
        )
        subprocess.run([cmake_exe, "--build", str(build_dir), "--config", "Release"], check=True)
        for binary in ("example_c", "example"):
            exe = c_package.find_built_executable(build_dir, binary)
            subprocess.run([str(exe)], check=True)
    return info


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)

    gen = commands.add_parser("generate")
    gen.add_argument("--tag", default=f"v{VERSION}")
    source = gen.add_mutually_exclusive_group(required=True)
    source.add_argument("--source-sha256")
    source.add_argument("--source-archive", type=Path)
    gen.add_argument("--out", type=Path, required=True)

    ver = commands.add_parser("verify")
    ver.add_argument("directory", type=Path)
    ver.add_argument("--tag")
    ver.add_argument("--source-sha256")

    vc = commands.add_parser("verify-cmake")
    vc.add_argument("directory", type=Path)
    vc.add_argument("--rid", required=True)
    vc.add_argument("--library", type=Path, required=True)
    vc.add_argument("--implib", type=Path)
    vc.add_argument("--cmake")

    args = parser.parse_args()
    if args.command == "generate":
        version = version_from_tag(args.tag)
        digest = hash_file(args.source_archive, "sha256") if args.source_archive else args.source_sha256
        dest = generate(version, digest, args.out.resolve())
        print(f"Conan 2.x レシピを生成・検証した: {dest}")
    elif args.command == "verify":
        recipe_root = args.directory.resolve()
        files = {
            p.relative_to(recipe_root).as_posix(): p.read_text(encoding="utf-8")
            for p in sorted(recipe_root.rglob("*"))
            if p.is_file()
        }
        expected_version = version_from_tag(args.tag) if args.tag else None
        info = verify_recipe_files(files, expected_version=expected_version, expected_sha256=args.source_sha256)
        print(f"Conan 2.x レシピを検証した: {RECIPE_NAME} {info['version']}")
    else:
        info = verify_test_package_cmake(
            args.directory,
            args.library.resolve(),
            args.rid,
            implib_path=args.implib.resolve() if args.implib else None,
            cmake=args.cmake,
        )
        print(f"Conan test_package（C11・C++17 代表操作ハッシュ照合）を検証した: {RECIPE_NAME} {info['version']}")


if __name__ == "__main__":
    main()
