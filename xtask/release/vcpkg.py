"""vcpkg 向けの port（vcpkg.json・portfile.cmake・CMake 設定・usage）を決定的に生成・検証する。"""

import argparse
import json
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

import c_package
from licenses import ROOT
from package import OWN_LICENSES, VERSION, require, target_for
from recipe_common import (
    HOMEPAGE,
    LICENSE_EXPRESSION,
    REPO,
    check_text_hygiene,
    hash_file,
    normalize_sha512,
    rust_toolchain_version,
    version_from_tag,
)

PORT_NAME = "zumen"
DESCRIPTION = "Open-source CAD, BIM, civil, and point-cloud C/C++ ABI library"
SUPPORTS_EXPR = (
    "(windows & (x64 | arm64) & !uwp & !static) | "
    "(linux & (x64 | arm64) & !static) | "
    "(osx & arm64 & !static)"
)
GIT_TREE_HEX = re.compile(r"^[0-9a-f]{40}\Z")


def render_vcpkg_json(version, *, repo=REPO):
    c_package.parse_version(version)
    doc = {
        "name": PORT_NAME,
        "version-semver": version,
        "description": DESCRIPTION,
        "homepage": HOMEPAGE,
        "documentation": f"https://github.com/{repo}/blob/v{version}/bindings/c/README.md",
        "license": LICENSE_EXPRESSION,
        "supports": SUPPORTS_EXPR,
    }
    return json.dumps(doc, ensure_ascii=False, indent=2) + "\n"


def render_usage():
    return (
        "zumen provides CMake targets:\n\n"
        "  find_package(Zumen CONFIG REQUIRED)\n"
        "  target_link_libraries(main PRIVATE Zumen::zumen) # C11 ABI\n"
        "  target_link_libraries(main PRIVATE Zumen::cpp)   # C++17 header wrapper\n"
    )


def render_vcpkg_cmake_config(version, *, windows, linux):
    """vcpkg 配置先（share/zumen/ZumenConfig.cmake）向けの CMake 設定を生成する。

    c_package.render_cmake_config と同じ Zumen::zumen / Zumen::cpp・変数群を提供する。
    share/zumen はプレフィックスから 2 階層下（../..）のため、相対解決だけ配置先に合わせる。
    """
    rid = "win-x64" if windows else ("linux-x64" if linux else "osx-arm64")
    base = c_package.render_cmake_config(target_for(rid), version).decode("utf-8")
    updated = base.replace(
        'get_filename_component(_zumen_prefix "${CMAKE_CURRENT_LIST_DIR}/../../.." ABSOLUTE)',
        'get_filename_component(_zumen_prefix "${CMAKE_CURRENT_LIST_DIR}/../.." ABSOLUTE)',
        1,
    )
    require(updated != base, "ZumenConfig.cmake の相対プレフィックス解決の変換に失敗した")
    return updated


def render_cmake_config_template(version):
    """portfile.cmake が configure_file(... @ONLY) で実環境向け ZumenConfig.cmake を作るテンプレート。"""
    c_package.parse_version(version)
    return "\n".join([
        "# zumen C/C++ ABI パッケージ設定（vcpkg port 生成ファイル）。",
        "# 使い方: find_package(Zumen CONFIG REQUIRED) / target_link_libraries(<target> PRIVATE Zumen::zumen)",
        "",
        "if(DEFINED CMAKE_SIZEOF_VOID_P AND NOT CMAKE_SIZEOF_VOID_P EQUAL 8)",
        "    set(Zumen_FOUND FALSE)",
        '    set(Zumen_NOT_FOUND_MESSAGE "Zumen supports 64-bit platforms only.")',
        "    return()",
        "endif()",
        "",
        'get_filename_component(_zumen_prefix "${CMAKE_CURRENT_LIST_DIR}/../.." ABSOLUTE)',
        'set(_zumen_include_dir "${_zumen_prefix}/include")',
        'set(_zumen_lib_dir "${_zumen_prefix}/lib")',
        'set(_zumen_is_windows "@ZUMEN_IS_WINDOWS@")',
        'set(_zumen_is_linux "@ZUMEN_IS_LINUX@")',
        "",
        "if(_zumen_is_windows)",
        '    set(_zumen_runtime_library "${_zumen_prefix}/bin/@ZUMEN_LIBRARY_NAME@")',
        '    set(_zumen_implib "${_zumen_lib_dir}/@ZUMEN_LIBRARY_NAME@.lib")',
        '    foreach(_zumen_required "${_zumen_include_dir}/zumen.h" "${_zumen_runtime_library}" "${_zumen_implib}")',
        '        if(NOT EXISTS "${_zumen_required}")',
        "            set(Zumen_FOUND FALSE)",
        '            set(Zumen_NOT_FOUND_MESSAGE "Missing Zumen file: ${_zumen_required}")',
        "            return()",
        "        endif()",
        "    endforeach()",
        "    unset(_zumen_required)",
        "",
        "    if(NOT TARGET Zumen::zumen)",
        "        add_library(Zumen::zumen SHARED IMPORTED)",
        "        set_target_properties(Zumen::zumen PROPERTIES",
        '            INTERFACE_INCLUDE_DIRECTORIES "${_zumen_include_dir}"',
        '            IMPORTED_LOCATION "${_zumen_runtime_library}"',
        '            IMPORTED_IMPLIB "${_zumen_implib}"',
        "        )",
        "    endif()",
        '    set(_zumen_runtime_out "${_zumen_runtime_library}")',
        "else()",
        '    set(_zumen_library "${_zumen_lib_dir}/@ZUMEN_LIBRARY_NAME@")',
        '    foreach(_zumen_required "${_zumen_include_dir}/zumen.h" "${_zumen_library}")',
        '        if(NOT EXISTS "${_zumen_required}")',
        "            set(Zumen_FOUND FALSE)",
        '            set(Zumen_NOT_FOUND_MESSAGE "Missing Zumen file: ${_zumen_required}")',
        "            return()",
        "        endif()",
        "    endforeach()",
        "    unset(_zumen_required)",
        "",
        "    if(NOT TARGET Zumen::zumen)",
        "        add_library(Zumen::zumen SHARED IMPORTED)",
        "        set_target_properties(Zumen::zumen PROPERTIES",
        '            INTERFACE_INCLUDE_DIRECTORIES "${_zumen_include_dir}"',
        '            IMPORTED_LOCATION "${_zumen_library}"',
        "        )",
        "        if(_zumen_is_linux)",
        "            set_target_properties(Zumen::zumen PROPERTIES IMPORTED_NO_SONAME TRUE)",
        "        endif()",
        "    endif()",
        '    set(_zumen_runtime_out "${_zumen_library}")',
        "endif()",
        "",
        "if(NOT TARGET Zumen::cpp)",
        "    add_library(Zumen::cpp INTERFACE IMPORTED)",
        "    set_target_properties(Zumen::cpp PROPERTIES",
        '        INTERFACE_LINK_LIBRARIES "Zumen::zumen"',
        '        INTERFACE_COMPILE_FEATURES "cxx_std_17"',
        "    )",
        "endif()",
        "",
        f'set(Zumen_VERSION "{version}")',
        "set(Zumen_ABI_VERSION 1)",
        'set(Zumen_INCLUDE_DIRS "${_zumen_include_dir}")',
        'set(Zumen_LIBRARY_DIRS "${_zumen_lib_dir}")',
        "set(Zumen_LIBRARIES Zumen::zumen)",
        'set(Zumen_RUNTIME_LIBRARY "${_zumen_runtime_out}")',
        "unset(_zumen_prefix)",
        "unset(_zumen_include_dir)",
        "unset(_zumen_lib_dir)",
        "unset(_zumen_is_windows)",
        "unset(_zumen_is_linux)",
        "unset(_zumen_runtime_out)",
        "unset(_zumen_runtime_library)",
        "unset(_zumen_implib)",
        "unset(_zumen_library)",
    ]) + "\n"


def render_pkgconfig_template(version):
    c_package.parse_version(version)
    return "\n".join([
        "prefix=${pcfiledir}/../..",
        "exec_prefix=${prefix}",
        "libdir=${exec_prefix}/lib",
        "includedir=${prefix}/include",
        "",
        "Name: zumen",
        "Description: zumen C/C++ ABI library",
        f"URL: https://github.com/{REPO}",
        f"Version: {version}",
        "Libs: -L${libdir} @ZUMEN_PC_LIB@",
        "Cflags: -I${includedir}",
    ]) + "\n"


def render_portfile(version, source_sha512, *, repo=REPO, source_root=ROOT):
    c_package.parse_version(version)
    digest = normalize_sha512(source_sha512, "vcpkg SHA512")
    owner, repo_name = repo.split("/", 1)
    rust_ver = rust_toolchain_version(source_root)
    headers_block = "\n".join(f'        "${{SOURCE_PATH}}/bindings/c/include/{h}"' for h in c_package.HEADERS)
    return "\n".join([
        "# zumen vcpkg portfile（生成ファイル）。",
        "# C ABI の共有ライブラリはリリースビルド 1 本で Debug / Release の両消費者からリンクできる。",
        "set(VCPKG_BUILD_TYPE release)",
        "vcpkg_check_linkage(ONLY_DYNAMIC_LIBRARY)",
        "",
        "vcpkg_from_github(",
        "    OUT_SOURCE_PATH SOURCE_PATH",
        f"    REPO {owner}/{repo_name}",
        '    REF "v${VERSION}"',
        f"    SHA512 {digest}",
        "    HEAD_REF main",
        ")",
        "",
        'if(VCPKG_TARGET_IS_WINDOWS AND VCPKG_TARGET_ARCHITECTURE STREQUAL "x64")',
        '    set(ZUMEN_RUST_TARGET "x86_64-pc-windows-msvc")',
        '    set(ZUMEN_LIBRARY_NAME "zumen_abi1.dll")',
        "    set(ZUMEN_IS_WINDOWS 1)",
        "    set(ZUMEN_IS_LINUX 0)",
        '    set(ZUMEN_PC_LIB "-lzumen_abi1.dll")',
        'elseif(VCPKG_TARGET_IS_WINDOWS AND VCPKG_TARGET_ARCHITECTURE STREQUAL "arm64")',
        '    set(ZUMEN_RUST_TARGET "aarch64-pc-windows-msvc")',
        '    set(ZUMEN_LIBRARY_NAME "zumen_abi1.dll")',
        "    set(ZUMEN_IS_WINDOWS 1)",
        "    set(ZUMEN_IS_LINUX 0)",
        '    set(ZUMEN_PC_LIB "-lzumen_abi1.dll")',
        'elseif(VCPKG_TARGET_IS_LINUX AND VCPKG_TARGET_ARCHITECTURE STREQUAL "x64")',
        '    set(ZUMEN_RUST_TARGET "x86_64-unknown-linux-gnu")',
        '    set(ZUMEN_LIBRARY_NAME "libzumen_abi1.so")',
        "    set(ZUMEN_IS_WINDOWS 0)",
        "    set(ZUMEN_IS_LINUX 1)",
        '    set(ZUMEN_PC_LIB "-lzumen_abi1")',
        'elseif(VCPKG_TARGET_IS_LINUX AND VCPKG_TARGET_ARCHITECTURE STREQUAL "arm64")',
        '    set(ZUMEN_RUST_TARGET "aarch64-unknown-linux-gnu")',
        '    set(ZUMEN_LIBRARY_NAME "libzumen_abi1.so")',
        "    set(ZUMEN_IS_WINDOWS 0)",
        "    set(ZUMEN_IS_LINUX 1)",
        '    set(ZUMEN_PC_LIB "-lzumen_abi1")',
        'elseif(VCPKG_TARGET_IS_OSX AND VCPKG_TARGET_ARCHITECTURE STREQUAL "arm64")',
        '    set(ZUMEN_RUST_TARGET "aarch64-apple-darwin")',
        '    set(ZUMEN_LIBRARY_NAME "libzumen_abi1.dylib")',
        "    set(ZUMEN_IS_WINDOWS 0)",
        "    set(ZUMEN_IS_LINUX 0)",
        '    set(ZUMEN_PC_LIB "-lzumen_abi1")',
        "else()",
        '    message(FATAL_ERROR "Unsupported vcpkg triplet for zumen: ${TARGET_TRIPLET} (requires 64-bit Windows/Linux or arm64 macOS)")',
        "endif()",
        "",
        "find_program(ZUMEN_CARGO cargo REQUIRED)",
        "find_program(ZUMEN_RUSTC rustc REQUIRED)",
        "execute_process(",
        '    COMMAND "${ZUMEN_RUSTC}" --version',
        "    OUTPUT_VARIABLE ZUMEN_RUSTC_OUT",
        "    OUTPUT_STRIP_TRAILING_WHITESPACE",
        "    RESULT_VARIABLE ZUMEN_RUSTC_RC",
        ")",
        "if(NOT ZUMEN_RUSTC_RC EQUAL 0)",
        '    message(FATAL_ERROR "Failed to run rustc --version")',
        "endif()",
        'string(REGEX MATCH "[0-9]+\\.[0-9]+\\.[0-9]+" ZUMEN_RUSTC_VERSION "${ZUMEN_RUSTC_OUT}")',
        f'if(ZUMEN_RUSTC_VERSION VERSION_LESS "{rust_ver}")',
        f'    message(FATAL_ERROR "zumen requires Rust >= {rust_ver} (found ${{ZUMEN_RUSTC_VERSION}})")',
        "endif()",
        "",
        'set(ZUMEN_CARGO_TARGET_DIR "${CURRENT_BUILDTREES_DIR}/${TARGET_TRIPLET}-rel/cargo-target")',
        'set(ENV{CARGO_TARGET_DIR} "${ZUMEN_CARGO_TARGET_DIR}")',
        "if(VCPKG_TARGET_IS_OSX)",
        '    set(ENV{MACOSX_DEPLOYMENT_TARGET} "14.0")',
        "endif()",
        "",
        "vcpkg_execute_build_process(",
        '    COMMAND "${ZUMEN_CARGO}" build --release --locked -p zumen-abi --target "${ZUMEN_RUST_TARGET}"',
        '    WORKING_DIRECTORY "${SOURCE_PATH}"',
        '    LOGNAME "cargo-build-${TARGET_TRIPLET}"',
        ")",
        "",
        'set(ZUMEN_OUT_DIR "${ZUMEN_CARGO_TARGET_DIR}/${ZUMEN_RUST_TARGET}/release")',
        "file(INSTALL",
        headers_block,
        '    DESTINATION "${CURRENT_PACKAGES_DIR}/include"',
        ")",
        "",
        "if(ZUMEN_IS_WINDOWS)",
        '    file(INSTALL "${ZUMEN_OUT_DIR}/${ZUMEN_LIBRARY_NAME}" DESTINATION "${CURRENT_PACKAGES_DIR}/bin")',
        '    file(INSTALL "${ZUMEN_OUT_DIR}/${ZUMEN_LIBRARY_NAME}.lib" DESTINATION "${CURRENT_PACKAGES_DIR}/lib")',
        '    file(INSTALL "${CMAKE_CURRENT_LIST_DIR}/zumen_abi1.def" DESTINATION "${CURRENT_PACKAGES_DIR}/lib")',
        "else()",
        '    file(INSTALL "${ZUMEN_OUT_DIR}/${ZUMEN_LIBRARY_NAME}" DESTINATION "${CURRENT_PACKAGES_DIR}/lib")',
        "endif()",
        "",
        "configure_file(",
        '    "${CMAKE_CURRENT_LIST_DIR}/ZumenConfig.cmake.in"',
        '    "${CURRENT_PACKAGES_DIR}/share/${PORT}/ZumenConfig.cmake"',
        "    @ONLY",
        ")",
        "file(INSTALL",
        '    "${CMAKE_CURRENT_LIST_DIR}/ZumenConfigVersion.cmake"',
        '    "${CMAKE_CURRENT_LIST_DIR}/usage"',
        '    DESTINATION "${CURRENT_PACKAGES_DIR}/share/${PORT}"',
        ")",
        "configure_file(",
        '    "${CMAKE_CURRENT_LIST_DIR}/zumen.pc.in"',
        '    "${CURRENT_PACKAGES_DIR}/lib/pkgconfig/zumen.pc"',
        "    @ONLY",
        ")",
        "vcpkg_fixup_pkgconfig()",
        "",
        "vcpkg_install_copyright(",
        "    FILE_LIST",
        '        "${SOURCE_PATH}/LICENSE-MIT"',
        '        "${SOURCE_PATH}/LICENSE-APACHE"',
        ")",
    ]) + "\n"


def render_port_files(version, source_sha512, *, repo=REPO, source_root=ROOT):
    header_bytes = (source_root / "bindings/c/include/zumen.h").read_bytes()
    def_text = c_package.render_def("zumen_abi1.dll", c_package.exported_symbols(header_bytes)).decode("ascii")
    return {
        "vcpkg.json": render_vcpkg_json(version, repo=repo),
        "portfile.cmake": render_portfile(version, source_sha512, repo=repo, source_root=source_root),
        "ZumenConfig.cmake.in": render_cmake_config_template(version),
        "ZumenConfigVersion.cmake": c_package.render_cmake_config_version(version).decode("utf-8"),
        "zumen.pc.in": render_pkgconfig_template(version),
        "zumen_abi1.def": def_text,
        "usage": render_usage(),
    }


def render_registry_files(version, git_tree):
    """自前 vcpkg Git レジストリ用の versions/baseline.json と versions/z-/zumen.json を生成する。"""
    c_package.parse_version(version)
    tree = git_tree.strip().lower()
    require(GIT_TREE_HEX.fullmatch(tree) is not None, f"git-tree が 40 桁の 16 進でない: {git_tree!r}")
    baseline = {
        "default": {
            PORT_NAME: {
                "baseline": version,
                "port-version": 0,
            }
        }
    }
    port_versions = {
        "versions": [
            {
                "git-tree": tree,
                "version-semver": version,
                "port-version": 0,
            }
        ]
    }
    return {
        "versions/baseline.json": json.dumps(baseline, ensure_ascii=False, indent=2) + "\n",
        "versions/z-/zumen.json": json.dumps(port_versions, ensure_ascii=False, indent=2) + "\n",
    }


def verify_port_files(files, *, expected_version=None, expected_sha512=None, repo=REPO, source_root=ROOT):
    expected_names = {
        "vcpkg.json",
        "portfile.cmake",
        "ZumenConfig.cmake.in",
        "ZumenConfigVersion.cmake",
        "zumen.pc.in",
        "zumen_abi1.def",
        "usage",
    }
    require(set(files) == expected_names, f"vcpkg port のファイル構成が違う: {sorted(files)}")
    for name, text in files.items():
        check_text_hygiene(text, name)

    manifest = json.loads(files["vcpkg.json"])
    require(manifest.get("name") == PORT_NAME, "vcpkg.json の name が zumen でない")
    version = manifest.get("version-semver", "")
    c_package.parse_version(version)
    if expected_version is not None:
        require(version == expected_version, f"vcpkg.json のバージョンが期待と違う: {version} != {expected_version}")
    require(manifest.get("license") == LICENSE_EXPRESSION, "vcpkg.json の license が違う")
    require(manifest.get("homepage") == HOMEPAGE, "vcpkg.json の homepage が違う")
    require(manifest.get("supports") == SUPPORTS_EXPR, "vcpkg.json の supports 式が違う")
    require(manifest.get("documentation") == f"https://github.com/{repo}/blob/v{version}/bindings/c/README.md",
            "vcpkg.json の documentation URL が違う")

    portfile = files["portfile.cmake"]
    sha_match = re.search(r"^\s+SHA512 ([0-9a-fA-F]+)$", portfile, re.MULTILINE)
    require(sha_match is not None, "portfile.cmake に SHA512 がない")
    digest = normalize_sha512(sha_match[1], "portfile SHA512")
    require(sha_match[1] == digest, "portfile.cmake の SHA512 は小文字 16 進にする")
    if expected_sha512 is not None:
        require(digest == normalize_sha512(expected_sha512), "portfile.cmake の SHA512 が期待値と一致しない")

    rust_ver = rust_toolchain_version(source_root)
    for snippet in (
        "vcpkg_check_linkage(ONLY_DYNAMIC_LIBRARY)",
        f"REPO {repo}",
        'REF "v${VERSION}"',
        "x86_64-pc-windows-msvc",
        "aarch64-pc-windows-msvc",
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "aarch64-apple-darwin",
        f'VERSION_LESS "{rust_ver}"',
        "build --release --locked -p zumen-abi",
        "ZumenConfig.cmake",
        "ZumenConfigVersion.cmake",
        "vcpkg_fixup_pkgconfig()",
        "vcpkg_install_copyright(",
    ):
        require(snippet in portfile, f"portfile.cmake に必須の記述がない: {snippet}")

    config_in = files["ZumenConfig.cmake.in"]
    for snippet in (
        "Zumen::zumen",
        "Zumen::cpp",
        "${CMAKE_CURRENT_LIST_DIR}/../..",
        f'set(Zumen_VERSION "{version}")',
        "IMPORTED_NO_SONAME TRUE",
        "IMPORTED_IMPLIB",
    ):
        require(snippet in config_in, f"ZumenConfig.cmake.in に必須の記述がない: {snippet}")

    ver_cmake = files["ZumenConfigVersion.cmake"]
    require(ver_cmake == c_package.render_cmake_config_version(version).decode("utf-8"),
            "ZumenConfigVersion.cmake が c_package.py の生成物と一致しない")

    pc_in = files["zumen.pc.in"]
    require(f"Version: {version}" in pc_in and "prefix=${pcfiledir}/../.." in pc_in, "zumen.pc.in の内容が不正")

    header_bytes = (source_root / "bindings/c/include/zumen.h").read_bytes()
    expected_def = c_package.render_def("zumen_abi1.dll", c_package.exported_symbols(header_bytes)).decode("ascii")
    require(files["zumen_abi1.def"] == expected_def, "zumen_abi1.def が bindings/c/include/zumen.h と一致しない")

    require("find_package(Zumen CONFIG REQUIRED)" in files["usage"] and "Zumen::zumen" in files["usage"],
            "usage ファイルの内容が不足している")
    return {"version": version, "sha512": digest}


def generate(version, source_sha512, output_dir, *, repo=REPO, git_tree=None, source_root=ROOT):
    files = render_port_files(version, source_sha512, repo=repo, source_root=source_root)
    verify_port_files(files, expected_version=version, expected_sha512=source_sha512, repo=repo, source_root=source_root)
    output_dir = Path(output_dir)
    port_dir = output_dir / "ports" / PORT_NAME
    port_dir.mkdir(parents=True, exist_ok=True)
    for name, content in sorted(files.items()):
        (port_dir / name).write_bytes(content.encode("utf-8"))
    if git_tree is not None:
        for rel, content in sorted(render_registry_files(version, git_tree).items()):
            dest = output_dir / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(content.encode("utf-8"))
    return port_dir


def verify_cmake_integration(port_dir, library_path, rid, *, implib_path=None, cmake=None, source_root=ROOT):
    """vcpkg port の配置構造（share/zumen/ZumenConfig.cmake）を再現し、実 CMake で C11・C++17 をリンク実行する。"""
    cmake_exe = cmake or shutil.which("cmake")
    require(cmake_exe is not None, "cmake が見つからない")
    port_dir = Path(port_dir).resolve()
    files = {p.name: p.read_text(encoding="utf-8") for p in sorted(port_dir.iterdir()) if p.is_file()}
    info = verify_port_files(files, source_root=source_root)
    version = info["version"]
    target = target_for(rid)
    windows = rid.startswith("win-")
    linux = rid.startswith("linux-")
    lib_name = target["library"]

    with tempfile.TemporaryDirectory(prefix="zumen-vcpkg-cmake-") as temporary:
        stage = Path(temporary)
        prefix = stage / "installed"
        (prefix / "include").mkdir(parents=True)
        (prefix / "lib" / "pkgconfig").mkdir(parents=True)
        (prefix / "share" / PORT_NAME).mkdir(parents=True)

        for header in c_package.HEADERS:
            shutil.copyfile(source_root / "bindings/c/include" / header, prefix / "include" / header)

        if windows:
            require(implib_path is not None and Path(implib_path).is_file(),
                    "Windows の vcpkg 検証にはインポートライブラリ（.dll.lib）が必要")
            (prefix / "bin").mkdir(parents=True)
            shutil.copyfile(library_path, prefix / "bin" / lib_name)
            shutil.copyfile(implib_path, prefix / "lib" / (lib_name + ".lib"))
            (prefix / "lib" / "zumen_abi1.def").write_text(files["zumen_abi1.def"], encoding="utf-8")
            pc_lib = "-lzumen_abi1.dll"
        else:
            shutil.copyfile(library_path, prefix / "lib" / lib_name)
            pc_lib = "-lzumen_abi1"

        rendered_cfg = (
            files["ZumenConfig.cmake.in"]
            .replace("@ZUMEN_IS_WINDOWS@", "1" if windows else "0")
            .replace("@ZUMEN_IS_LINUX@", "1" if linux else "0")
            .replace("@ZUMEN_LIBRARY_NAME@", lib_name)
        )
        (prefix / "share" / PORT_NAME / "ZumenConfig.cmake").write_text(rendered_cfg, encoding="utf-8")
        (prefix / "share" / PORT_NAME / "ZumenConfigVersion.cmake").write_text(
            files["ZumenConfigVersion.cmake"], encoding="utf-8"
        )
        (prefix / "share" / PORT_NAME / "usage").write_text(files["usage"], encoding="utf-8")
        copyright_text = "\n\n".join((source_root / lic).read_text(encoding="utf-8") for lic in OWN_LICENSES)
        (prefix / "share" / PORT_NAME / "copyright").write_text(copyright_text, encoding="utf-8")
        rendered_pc = files["zumen.pc.in"].replace("@ZUMEN_PC_LIB@", pc_lib)
        (prefix / "lib" / "pkgconfig" / "zumen.pc").write_text(rendered_pc, encoding="utf-8")

        consumer_src = source_root / "bindings/c/tests/cmake"
        build_dir = stage / "build"
        subprocess.run(
            [cmake_exe, "-S", str(consumer_src), "-B", str(build_dir),
             f"-DCMAKE_PREFIX_PATH={prefix}", f"-DZUMEN_EXPECTED_VERSION={version}"],
            check=True,
        )
        subprocess.run([cmake_exe, "--build", str(build_dir), "--config", "Release"], check=True)
        for binary in ("zumen_c_consumer", "zumen_cpp_consumer"):
            exe = c_package.find_built_executable(build_dir, binary)
            subprocess.run([str(exe)], check=True)

        # 代表操作・適合ハッシュ照合（find_package(Zumen CONFIG REQUIRED) 経由）
        import conan

        conf_src = stage / "conformance-check"
        (conf_src / "src").mkdir(parents=True)
        (conf_src / "CMakeLists.txt").write_text(conan.render_test_package_cmake(), encoding="utf-8")
        (conf_src / "src" / "example.c").write_text(conan.render_test_package_example_c(), encoding="utf-8")
        (conf_src / "src" / "example.cpp").write_text(
            conan.render_test_package_example_cpp(source_root=source_root), encoding="utf-8"
        )
        conf_build = stage / "build-conformance"
        subprocess.run(
            [cmake_exe, "-S", str(conf_src), "-B", str(conf_build), f"-DCMAKE_PREFIX_PATH={prefix}"],
            check=True,
        )
        subprocess.run([cmake_exe, "--build", str(conf_build), "--config", "Release"], check=True)
        for binary in ("example_c", "example"):
            exe = c_package.find_built_executable(conf_build, binary)
            subprocess.run([str(exe)], check=True)

        bad_build = stage / "build-wrong-version"
        wrong = subprocess.run(
            [cmake_exe, "-S", str(consumer_src), "-B", str(bad_build),
             f"-DCMAKE_PREFIX_PATH={prefix}", "-DZUMEN_EXPECTED_VERSION=99.0.0"],
            capture_output=True, text=True, check=False,
        )
        require(wrong.returncode != 0, "互換のないバージョン要求を vcpkg の ZumenConfigVersion.cmake が拒まなかった")
    return info


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)

    gen = commands.add_parser("generate")
    gen.add_argument("--tag", default=f"v{VERSION}")
    source = gen.add_mutually_exclusive_group(required=True)
    source.add_argument("--source-sha512")
    source.add_argument("--source-archive", type=Path)
    gen.add_argument("--git-tree", help="自前 Git レジストリ用の versions/ も生成する場合に 40 桁 SHA を指定")
    gen.add_argument("--out", type=Path, required=True)

    ver = commands.add_parser("verify")
    ver.add_argument("directory", type=Path)
    ver.add_argument("--tag")
    ver.add_argument("--source-sha512")

    vc = commands.add_parser("verify-cmake")
    vc.add_argument("directory", type=Path)
    vc.add_argument("--rid", required=True)
    vc.add_argument("--library", type=Path, required=True)
    vc.add_argument("--implib", type=Path)
    vc.add_argument("--cmake")

    args = parser.parse_args()
    if args.command == "generate":
        version = version_from_tag(args.tag)
        digest = hash_file(args.source_archive, "sha512") if args.source_archive else args.source_sha512
        dest = generate(version, digest, args.out.resolve(), git_tree=args.git_tree)
        print(f"vcpkg port を生成・検証した: {dest}")
    elif args.command == "verify":
        directory = args.directory.resolve()
        files = {p.name: p.read_text(encoding="utf-8") for p in sorted(directory.iterdir()) if p.is_file()}
        expected_version = version_from_tag(args.tag) if args.tag else None
        info = verify_port_files(files, expected_version=expected_version, expected_sha512=args.source_sha512)
        print(f"vcpkg port を検証した: {PORT_NAME} {info['version']}")
    else:
        info = verify_cmake_integration(
            args.directory,
            args.library.resolve(),
            args.rid,
            implib_path=args.implib.resolve() if args.implib else None,
            cmake=args.cmake,
        )
        print(f"vcpkg 配置の CMake find_package(Zumen {info['version']}) リンク・実行を確認した")


if __name__ == "__main__":
    main()
