"""C・C++ 向けのヘッダー、CMake 設定、pkg-config、共有ライブラリをまとめて梱包し検証する。"""

import argparse
import os
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

import sbom
from build import read_receipt
from licenses import ROOT, read_info
from linux_abi import verify_linux
from package import OWN_LICENSES, VERSION, read_archive, require, target_for, write_archive

HEADERS = (
    "zumen.h",
    "zumen.hpp",
    "zumen_scene.h",
    "zumen_scene3d.h",
    "zumen_scene3d_reader.h",
)
SEMVER = re.compile(
    r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)"
    r"(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?\Z"
)
REQUIRED_SYMBOLS = (
    "zm_abi_version",
    "zm_session_new",
    "zm_push",
    "zm_call",
    "zm_take",
    "zm_cancel",
    "zm_session_close",
    "zm_free",
)


def parse_version(version):
    match = SEMVER.fullmatch(version)
    require(match is not None, f"C/C++ 配布物のバージョンが SemVer でない: {version}")
    return int(match[1]), int(match[2]), int(match[3])


def exported_symbols(header_bytes):
    text = header_bytes.decode("utf-8-sig")
    symbols = sorted(set(re.findall(r"\bZM_CALL\s+(zm_[a-z0-9_]+)\s*\(", text)))
    require(set(REQUIRED_SYMBOLS) <= set(symbols), "zumen.h から必須の C ABI 関数を読めない")
    return symbols


def render_def(library_name, symbols):
    lines = [f"LIBRARY {library_name}", "EXPORTS", *(f"    {name}" for name in symbols)]
    return ("\n".join(lines) + "\n").encode("ascii")


def render_cmake_config(target, version):
    parse_version(version)
    rid = target["rid"]
    library = target["library"]
    windows = rid.startswith("win-")
    linux = rid.startswith("linux-")

    lines = [
        "# zumen C/C++ ABI パッケージ設定（生成ファイル）。",
        "# 使い方: find_package(Zumen REQUIRED) / target_link_libraries(<target> PRIVATE Zumen::zumen)",
        "",
        "if(DEFINED CMAKE_SIZEOF_VOID_P AND NOT CMAKE_SIZEOF_VOID_P EQUAL 8)",
        "    set(Zumen_FOUND FALSE)",
        '    set(Zumen_NOT_FOUND_MESSAGE "Zumen supports 64-bit platforms only.")',
        "    return()",
        "endif()",
        "",
        'get_filename_component(_zumen_prefix "${CMAKE_CURRENT_LIST_DIR}/../../.." ABSOLUTE)',
        'set(_zumen_include_dir "${_zumen_prefix}/include")',
        'set(_zumen_lib_dir "${_zumen_prefix}/lib")',
    ]
    if windows:
        implib = f"{library}.lib"
        lines.extend([
            f'set(_zumen_runtime_library "${{_zumen_prefix}}/bin/{library}")',
            f'set(_zumen_implib "${{_zumen_lib_dir}}/{implib}")',
            'foreach(_zumen_required "${_zumen_include_dir}/zumen.h" "${_zumen_runtime_library}" "${_zumen_implib}")',
            '    if(NOT EXISTS "${_zumen_required}")',
            "        set(Zumen_FOUND FALSE)",
            '        set(Zumen_NOT_FOUND_MESSAGE "Missing Zumen file: ${_zumen_required}")',
            "        return()",
            "    endif()",
            "endforeach()",
            "unset(_zumen_required)",
            "",
            "if(NOT TARGET Zumen::zumen)",
            "    add_library(Zumen::zumen SHARED IMPORTED)",
            "    set_target_properties(Zumen::zumen PROPERTIES",
            '        INTERFACE_INCLUDE_DIRECTORIES "${_zumen_include_dir}"',
            '        IMPORTED_LOCATION "${_zumen_runtime_library}"',
            '        IMPORTED_IMPLIB "${_zumen_implib}"',
            "    )",
            "endif()",
        ])
        runtime_var = "_zumen_runtime_library"
    else:
        lines.extend([
            f'set(_zumen_library "${{_zumen_lib_dir}}/{library}")',
            'foreach(_zumen_required "${_zumen_include_dir}/zumen.h" "${_zumen_library}")',
            '    if(NOT EXISTS "${_zumen_required}")',
            "        set(Zumen_FOUND FALSE)",
            '        set(Zumen_NOT_FOUND_MESSAGE "Missing Zumen file: ${_zumen_required}")',
            "        return()",
            "    endif()",
            "endforeach()",
            "unset(_zumen_required)",
            "",
            "if(NOT TARGET Zumen::zumen)",
            "    add_library(Zumen::zumen SHARED IMPORTED)",
            "    set_target_properties(Zumen::zumen PROPERTIES",
            '        INTERFACE_INCLUDE_DIRECTORIES "${_zumen_include_dir}"',
            '        IMPORTED_LOCATION "${_zumen_library}"',
        ])
        if linux:
            lines.append("        IMPORTED_NO_SONAME TRUE")
        lines.extend([
            "    )",
            "endif()",
        ])
        runtime_var = "_zumen_library"

    lines.extend([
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
        f'set(Zumen_RUNTIME_LIBRARY "${{{runtime_var}}}")',
        "unset(_zumen_prefix)",
        "unset(_zumen_include_dir)",
        "unset(_zumen_lib_dir)",
    ])
    if windows:
        lines.extend(["unset(_zumen_runtime_library)", "unset(_zumen_implib)"])
    else:
        lines.append("unset(_zumen_library)")
    return ("\n".join(lines) + "\n").encode("utf-8")


def render_cmake_config_version(version):
    major, minor, _ = parse_version(version)
    lines = [
        "# zumen C/C++ ABI バージョン照合設定（生成ファイル）。",
        f'set(PACKAGE_VERSION "{version}")',
        "",
        "if(DEFINED CMAKE_SIZEOF_VOID_P AND NOT CMAKE_SIZEOF_VOID_P EQUAL 8)",
        "    set(PACKAGE_VERSION_UNSUITABLE TRUE)",
        "    return()",
        "endif()",
        "",
        "if(PACKAGE_VERSION VERSION_LESS PACKAGE_FIND_VERSION)",
        "    set(PACKAGE_VERSION_COMPATIBLE FALSE)",
        "else()",
        f'    if("{major}" EQUAL 0)',
        f'        if(PACKAGE_FIND_VERSION_MAJOR EQUAL 0 AND (PACKAGE_FIND_VERSION_COUNT LESS 2 OR PACKAGE_FIND_VERSION_MINOR EQUAL "{minor}"))',
        "            set(PACKAGE_VERSION_COMPATIBLE TRUE)",
        "        else()",
        "            set(PACKAGE_VERSION_COMPATIBLE FALSE)",
        "        endif()",
        "    else()",
        f'        if(PACKAGE_FIND_VERSION_MAJOR EQUAL "{major}")',
        "            set(PACKAGE_VERSION_COMPATIBLE TRUE)",
        "        else()",
        "            set(PACKAGE_VERSION_COMPATIBLE FALSE)",
        "        endif()",
        "    endif()",
        "    if(PACKAGE_FIND_VERSION STREQUAL PACKAGE_VERSION)",
        "        set(PACKAGE_VERSION_EXACT TRUE)",
        "    endif()",
        "endif()",
    ]
    return ("\n".join(lines) + "\n").encode("utf-8")


def render_pkgconfig(target, version):
    parse_version(version)
    lib_flag = "-lzumen_abi1.dll" if target["rid"].startswith("win-") else "-lzumen_abi1"
    lines = [
        "prefix=${pcfiledir}/../..",
        "exec_prefix=${prefix}",
        "libdir=${exec_prefix}/lib",
        "includedir=${prefix}/include",
        "",
        "Name: zumen",
        "Description: zumen C/C++ ABI library",
        "URL: https://github.com/zumen-jp/zumen",
        f"Version: {version}",
        f"Libs: -L${{libdir}} {lib_flag}",
        "Cflags: -I${includedir}",
    ]
    return ("\n".join(lines) + "\n").encode("utf-8")


def c_archive_files(target, version, library, abi_notice, abi_bom, *, implib=None, source_root=ROOT):
    c_dir = source_root / "bindings/c"
    include_dir = c_dir / "include"
    files = {name: (source_root / name).read_bytes() for name in OWN_LICENSES}
    files["THIRD_PARTY_LICENSES"] = abi_notice
    files["README.md"] = (c_dir / "README.md").read_bytes()
    for header in HEADERS:
        files[f"include/{header}"] = (include_dir / header).read_bytes()
    lib_name = target["library"]
    bom_name = lib_name + ".cdx.json"
    if target["rid"].startswith("win-"):
        require(implib is not None and len(implib) > 0, "Windows の C/C++ 配布物にはインポートライブラリが要る")
        files[f"bin/{lib_name}"] = library
        files[f"bin/{bom_name}"] = abi_bom
        files[f"lib/{lib_name}.lib"] = implib
        files["lib/zumen_abi1.def"] = render_def(lib_name, exported_symbols(files["include/zumen.h"]))
    else:
        files[f"lib/{lib_name}"] = library
        files[f"lib/{bom_name}"] = abi_bom
    files["lib/cmake/Zumen/ZumenConfig.cmake"] = render_cmake_config(target, version)
    files["lib/cmake/Zumen/ZumenConfigVersion.cmake"] = render_cmake_config_version(version)
    files["lib/pkgconfig/zumen.pc"] = render_pkgconfig(target, version)
    return files


def verify_c_archive(path, target, version, library, abi_notice, abi_bom, *, implib=None, source_root=ROOT):
    rid = target["rid"]
    stem = f"zumen-c-{version}-{rid}"
    expected_name = stem + (".zip" if rid.startswith("win-") else ".tar.gz")
    require(path.name == expected_name, f"C/C++ 配布物のファイル名が {expected_name} でない")
    inner = c_archive_files(target, version, library, abi_notice, abi_bom, implib=implib, source_root=source_root)
    expected = {f"{stem}/{name}": content for name, content in inner.items()}
    packed = read_archive(path)
    require(packed == expected, "C/C++ アーカイブの中身が予定と違う")
    lib_dir = "bin" if rid.startswith("win-") else "lib"
    lib_key = f"{stem}/{lib_dir}/{target['library']}"
    bom_key = lib_key + ".cdx.json"
    verify_linux(packed[lib_key], target)
    sbom.verify(packed[lib_key], packed[bom_key], abi_bom)

    config_text = packed[f"{stem}/lib/cmake/Zumen/ZumenConfig.cmake"].decode("utf-8")
    require("Zumen::zumen" in config_text and "Zumen::cpp" in config_text, "ZumenConfig.cmake のターゲット定義が不足している")
    require("CMAKE_CURRENT_LIST_DIR" in config_text, "ZumenConfig.cmake が相対配置でない")
    pc_text = packed[f"{stem}/lib/pkgconfig/zumen.pc"].decode("utf-8")
    require("${pcfiledir}/../.." in pc_text and f"Version: {version}" in pc_text, "zumen.pc の内容が不正")
    return packed


def package_c_from_native(rid, library, abi_notice, abi_bom, output, *, implib=None, version=VERSION, source_root=ROOT):
    target = target_for(rid)
    verify_linux(library, target)
    stem = f"zumen-c-{version}-{rid}"
    inner = c_archive_files(target, version, library, abi_notice, abi_bom, implib=implib, source_root=source_root)
    contents = {f"{stem}/{name}": content for name, content in inner.items()}
    output.mkdir(parents=True, exist_ok=True)
    archive = output / (stem + (".zip" if rid.startswith("win-") else ".tar.gz"))
    write_archive(archive, contents, None)
    verify_c_archive(archive, target, version, library, abi_notice, abi_bom, implib=implib, source_root=source_root)
    return archive


def package_c(rid, built, licenses, output, *, version=VERSION, source_root=ROOT):
    target = target_for(rid)
    notice_root = licenses / "licenses" / "native" / rid / "abi"
    abi_info, abi_notice = read_info(notice_root, "zumen-abi", target["target"])
    library = (built / target["library"]).read_bytes()
    verify_linux(library, target)
    read_receipt(built, notice_root, abi_info, target["library"], library)
    abi_bom = sbom.bind(notice_root, abi_info, target["library"], library)
    implib = None
    if rid.startswith("win-"):
        implib_path = built / (target["library"] + ".lib")
        require(implib_path.is_file(), f"{implib_path.name} がビルド出力にない")
        implib = implib_path.read_bytes()
    return package_c_from_native(rid, library, abi_notice, abi_bom, output, implib=implib, version=version,
                                 source_root=source_root)


def pack_local_c_archive(rid, library_path, output, *, implib_path=None, version=VERSION, source_root=ROOT):
    """非公開のローカル・CI 検証向けに、ビルド済み共有ライブラリから C/C++ アーカイブを組む。

    リリース用の `package_c` と同じ CMake 設定・pkg-config・ヘッダー配置を生成し、`verify-cmake` へ渡せる。
    """
    target = target_for(rid)
    library = Path(library_path).read_bytes()
    c_dir = source_root / "bindings/c"
    include_dir = c_dir / "include"
    inner = {name: (source_root / name).read_bytes() for name in OWN_LICENSES}
    inner["README.md"] = (c_dir / "README.md").read_bytes()
    for header in HEADERS:
        inner[f"include/{header}"] = (include_dir / header).read_bytes()
    lib_name = target["library"]
    if rid.startswith("win-"):
        require(implib_path is not None and Path(implib_path).is_file(),
                "Windows の C/C++ 検証アーカイブにはインポートライブラリ（.dll.lib）が必要")
        inner[f"bin/{lib_name}"] = library
        inner[f"lib/{lib_name}.lib"] = Path(implib_path).read_bytes()
        inner["lib/zumen_abi1.def"] = render_def(lib_name, exported_symbols(inner["include/zumen.h"]))
    else:
        inner[f"lib/{lib_name}"] = library
    inner["lib/cmake/Zumen/ZumenConfig.cmake"] = render_cmake_config(target, version)
    inner["lib/cmake/Zumen/ZumenConfigVersion.cmake"] = render_cmake_config_version(version)
    inner["lib/pkgconfig/zumen.pc"] = render_pkgconfig(target, version)

    stem = f"zumen-c-{version}-{rid}"
    contents = {f"{stem}/{name}": content for name, content in inner.items()}
    output.mkdir(parents=True, exist_ok=True)
    archive = output / (stem + (".zip" if rid.startswith("win-") else ".tar.gz"))
    write_archive(archive, contents, None)
    packed = read_archive(archive)
    require(packed == contents, "ローカル検証用 C/C++ アーカイブの中身が予定と違う")
    config_text = packed[f"{stem}/lib/cmake/Zumen/ZumenConfig.cmake"].decode("utf-8")
    require("Zumen::zumen" in config_text and "Zumen::cpp" in config_text, "ZumenConfig.cmake のターゲット定義が不足している")
    require("CMAKE_CURRENT_LIST_DIR" in config_text, "ZumenConfig.cmake が相対配置でない")
    pc_text = packed[f"{stem}/lib/pkgconfig/zumen.pc"].decode("utf-8")
    require("${pcfiledir}/../.." in pc_text and f"Version: {version}" in pc_text, "zumen.pc の内容が不正")
    return archive


def find_built_executable(build_dir, name):
    suffix = ".exe" if os.name == "nt" else ""
    candidates = [
        build_dir / (name + suffix),
        build_dir / "Release" / (name + suffix),
        build_dir / "Debug" / (name + suffix),
    ]
    for candidate in candidates:
        if candidate.is_file():
            return candidate
    raise ValueError(f"CMake がビルドした実行ファイルが見つからない: {name}")


def verify_cmake_consumer(archive_path, *, expected_version=VERSION, cmake=None, source_root=ROOT):
    cmake_exe = cmake or shutil.which("cmake")
    require(cmake_exe is not None, "cmake が見つからない")
    packed = read_archive(archive_path)
    roots = {name.split("/", 1)[0] for name in packed}
    require(len(roots) == 1, "C/C++ アーカイブの最上位ディレクトリが一意でない")
    stem = next(iter(roots))
    consumer_src = source_root / "bindings/c/tests/cmake"
    with tempfile.TemporaryDirectory(prefix="zumen-cmake-check-") as temporary:
        stage = Path(temporary)
        for name, data in packed.items():
            dest = stage / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)
        prefix = stage / stem
        build_dir = stage / "build"
        subprocess.run(
            [cmake_exe, "-S", str(consumer_src), "-B", str(build_dir),
             f"-DCMAKE_PREFIX_PATH={prefix}", f"-DZUMEN_EXPECTED_VERSION={expected_version}"],
            check=True,
        )
        subprocess.run([cmake_exe, "--build", str(build_dir), "--config", "Release"], check=True)
        for binary in ("zumen_c_consumer", "zumen_cpp_consumer"):
            exe = find_built_executable(build_dir, binary)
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
            exe = find_built_executable(conf_build, binary)
            subprocess.run([str(exe)], check=True)

        if os.name != "nt" and shutil.which("pkg-config"):
            pc_env = {**os.environ, "PKG_CONFIG_PATH": str(prefix / "lib" / "pkgconfig")}
            subprocess.run(
                ["pkg-config", f"--exact-version={expected_version}", "zumen"],
                env=pc_env,
                check=True,
            )
            pc_flags = subprocess.check_output(
                ["pkg-config", "--cflags", "--libs", "zumen"],
                env=pc_env,
                text=True,
            )
            require("-lzumen_abi1" in pc_flags and "include" in pc_flags, f"pkg-config の出力が不正: {pc_flags!r}")

        bad_build = stage / "build-wrong-version"
        wrong = subprocess.run(
            [cmake_exe, "-S", str(consumer_src), "-B", str(bad_build),
             f"-DCMAKE_PREFIX_PATH={prefix}", "-DZUMEN_EXPECTED_VERSION=99.0.0"],
            capture_output=True, text=True, check=False,
        )
        require(wrong.returncode != 0, "互換のないバージョン要求を ZumenConfigVersion.cmake が拒まなかった")
    print(f"{archive_path.name}: CMake find_package(Zumen {expected_version}) の C11・C++17 リンク・適合ハッシュと実行を確認した")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    pack = commands.add_parser("package")
    pack.add_argument("--rid", required=True)
    pack.add_argument("--built", type=Path, required=True)
    pack.add_argument("--licenses", type=Path, required=True)
    pack.add_argument("--out", type=Path, required=True)
    local_pack = commands.add_parser("pack-local")
    local_pack.add_argument("--rid", required=True)
    local_pack.add_argument("--library", type=Path, required=True)
    local_pack.add_argument("--implib", type=Path)
    local_pack.add_argument("--out", type=Path, required=True)
    local_pack.add_argument("--version", default=VERSION)
    verify = commands.add_parser("verify-cmake")
    verify.add_argument("archive", type=Path)
    verify.add_argument("--version", default=VERSION)
    verify.add_argument("--cmake")
    args = parser.parse_args()
    if args.command == "package":
        archive = package_c(args.rid, args.built.resolve(), args.licenses.resolve(), args.out.resolve())
        print(f"{args.rid}: {archive.name} を梱包・検証した")
    elif args.command == "pack-local":
        archive = pack_local_c_archive(
            args.rid,
            args.library.resolve(),
            args.out.resolve(),
            implib_path=args.implib.resolve() if args.implib else None,
            version=args.version,
        )
        print(f"{args.rid}: {archive.name} をローカル検証用に組んだ")
    else:
        verify_cmake_consumer(args.archive.resolve(), expected_version=args.version, cmake=args.cmake)


if __name__ == "__main__":
    main()
