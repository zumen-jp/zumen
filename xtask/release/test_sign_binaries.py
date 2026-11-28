"""Windows・macOS コード署名・公証・検証スクリプト（sign_binaries.py）の単体テスト。"""

from __future__ import annotations

import base64
import csv
import hashlib
import io
import json
import os
import struct
import subprocess
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

import sign_binaries


def pe_fixture(tag: bytes = b"base") -> bytes:
    """最小の有効な PE ヘッダー（MZ + e_lfanew + PE\\0\\0）を返す。"""
    dos = bytearray(0x80)
    dos[0:2] = b"MZ"
    struct.pack_into("<I", dos, 0x3C, 0x80)
    return bytes(dos) + b"PE\x00\x00" + b"\x64\x86" + tag


def macho_fixture(filetype: int = sign_binaries.MH_EXECUTE, tag: bytes = b"base") -> bytes:
    """最小の有効な 64 bit little-endian Mach-O ヘッダーを返す。"""
    header = struct.pack("<IIIIIII", 0xFEEDFACF, 0x0100000C, 0, filetype, 0, 0, 0)
    return header + tag


def elf_fixture(tag: bytes = b"linux") -> bytes:
    return b"\x7fELF\x02\x01\x01\x00" + b"\x00" * 56 + tag


def java_class_fixture() -> bytes:
    """0xCAFEBABE で始まる Java 21 .class ヘッダー（Mach-O Fat と誤認させない）。"""
    return struct.pack(">IHH", 0xCAFEBABE, 0, 65) + b"\x00" * 32


def make_sbom(artifact: str, binary: bytes) -> bytes:
    doc = {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "version": 1,
        "metadata": {
            "component": {
                "bom-ref": f"urn:zumen:cargo:local:{artifact}@0.4.0",
                "hashes": [{"alg": "SHA-256", "content": sign_binaries.sha256_hex(binary)}],
                "name": artifact,
                "type": "library",
                "version": "0.4.0",
            }
        },
        "components": [],
        "dependencies": [],
    }
    return (json.dumps(doc, ensure_ascii=False, sort_keys=True, separators=(",", ":")) + "\n").encode("utf-8")


def build_wheel_bytes(lib_name: str, lib_bytes: bytes, version: str = "0.4.0") -> dict[str, tuple[bytes, int]]:
    dist = f"zumen-{version}.dist-info"
    entries: dict[str, tuple[bytes, int]] = {
        f"zumen/_native/{lib_name}": (lib_bytes, 0o644),
        "zumen/__init__.py": (b"__version__ = '0.4.0'\n", 0o644),
        f"{dist}/METADATA": (b"Metadata-Version: 2.4\nName: zumen\nVersion: 0.4.0\n", 0o644),
        f"{dist}/WHEEL": (b"Wheel-Version: 1.0\nTag: py3-none-any\n", 0o644),
        f"{dist}/sboms/{lib_name}.cdx.json": (make_sbom(lib_name, lib_bytes), 0o644),
        f"{dist}/RECORD": (b"", 0o644),
    }
    sign_binaries._recompute_wheel_record(entries, "fixture.whl")
    return entries


def build_release_tree(root: Path) -> None:
    """package.py・release.yml の配置を再現したテスト用アーティファクトツリーを作る。"""
    win_dll_x64 = pe_fixture(b"win-x64-dll")
    win_dll_arm64 = pe_fixture(b"win-arm64-dll")
    win_exe_x64 = pe_fixture(b"win-x64-exe")
    managed_dll_8 = pe_fixture(b"managed-net8")
    managed_dll_10 = pe_fixture(b"managed-net10")
    mac_dylib = macho_fixture(sign_binaries.MH_DYLIB, b"osx-arm64-dylib")
    mac_cli = macho_fixture(sign_binaries.MH_EXECUTE, b"osx-arm64-cli")
    linux_so = elf_fixture(b"linux-x64-so")
    linux_cli = elf_fixture(b"linux-x64-cli")

    # 直接配置 native/{rid}/
    (root / "native" / "win-x64").mkdir(parents=True)
    (root / "native" / "win-x64" / "zumen_abi1.dll").write_bytes(win_dll_x64)
    (root / "native" / "win-x64" / "zumen_abi1.dll.cdx.json").write_bytes(make_sbom("zumen_abi1.dll", win_dll_x64))

    (root / "native" / "win-arm64").mkdir(parents=True)
    (root / "native" / "win-arm64" / "zumen_abi1.dll").write_bytes(win_dll_arm64)

    (root / "native" / "osx-arm64").mkdir(parents=True)
    (root / "native" / "osx-arm64" / "libzumen_abi1.dylib").write_bytes(mac_dylib)
    (root / "native" / "osx-arm64" / "libzumen_abi1.dylib.cdx.json").write_bytes(make_sbom("libzumen_abi1.dylib", mac_dylib))

    (root / "native" / "linux-x64").mkdir(parents=True)
    (root / "native" / "linux-x64" / "libzumen_abi1.so").write_bytes(linux_so)

    # CLI アーカイブ
    sign_binaries.write_archive_entries(
        root / "zumen-0.4.0-win-x64.zip",
        "zip",
        {
            "zumen-0.4.0-win-x64/zumen.exe": (win_exe_x64, 0o755),
            "zumen-0.4.0-win-x64/zumen.exe.cdx.json": (make_sbom("zumen.exe", win_exe_x64), 0o644),
            "zumen-0.4.0-win-x64/README.md": (b"# zumen\n", 0o644),
        },
    )
    sign_binaries.write_archive_entries(
        root / "zumen-0.4.0-osx-arm64.tar.gz",
        "tar.gz",
        {
            "zumen-0.4.0-osx-arm64/zumen": (mac_cli, 0o755),
            "zumen-0.4.0-osx-arm64/zumen.cdx.json": (make_sbom("zumen", mac_cli), 0o644),
            "zumen-0.4.0-osx-arm64/README.md": (b"# zumen\n", 0o644),
        },
    )
    sign_binaries.write_archive_entries(
        root / "zumen-0.4.0-linux-x64.tar.gz",
        "tar.gz",
        {
            "zumen-0.4.0-linux-x64/zumen": (linux_cli, 0o755),
            "zumen-0.4.0-linux-x64/README.md": (b"# zumen\n", 0o644),
        },
    )

    # C/C++ アーカイブ（Windows はインポートライブラリ .dll.lib も含む）
    sign_binaries.write_archive_entries(
        root / "zumen-c-0.4.0-win-x64.zip",
        "zip",
        {
            "zumen-c-0.4.0-win-x64/bin/zumen_abi1.dll": (win_dll_x64, 0o644),
            "zumen-c-0.4.0-win-x64/bin/zumen_abi1.dll.cdx.json": (make_sbom("zumen_abi1.dll", win_dll_x64), 0o644),
            "zumen-c-0.4.0-win-x64/lib/zumen_abi1.dll.lib": (b"!<arch>\nimplib", 0o644),
            "zumen-c-0.4.0-win-x64/include/zumen.h": (b"int zm_abi_version(void);\n", 0o644),
        },
    )
    sign_binaries.write_archive_entries(
        root / "zumen-c-0.4.0-osx-arm64.tar.gz",
        "tar.gz",
        {
            "zumen-c-0.4.0-osx-arm64/lib/libzumen_abi1.dylib": (mac_dylib, 0o644),
            "zumen-c-0.4.0-osx-arm64/lib/libzumen_abi1.dylib.cdx.json": (make_sbom("libzumen_abi1.dylib", mac_dylib), 0o644),
        },
    )

    # VBA ZIP
    sign_binaries.write_archive_entries(
        root / "zumen-vba-0.4.0-win-x64.zip",
        "zip",
        {
            "zumen-vba-0.4.0-win-x64/zumen_abi1.dll": (win_dll_x64, 0o644),
            "zumen-vba-0.4.0-win-x64/zumen_abi1.dll.cdx.json": (make_sbom("zumen_abi1.dll", win_dll_x64), 0o644),
            "zumen-vba-0.4.0-win-x64/ZumenNative.bas": (b"Option Explicit\r\n", 0o644),
        },
    )

    # Python wheels
    (root / "wheels").mkdir()
    sign_binaries.write_archive_entries(
        root / "wheels" / "zumen-0.4.0-py3-none-win_amd64.whl",
        "wheel",
        build_wheel_bytes("zumen_abi1.dll", win_dll_x64),
    )
    sign_binaries.write_archive_entries(
        root / "wheels" / "zumen-0.4.0-py3-none-macosx_14_0_arm64.whl",
        "wheel",
        build_wheel_bytes("libzumen_abi1.dylib", mac_dylib),
    )

    # NuGet パッケージ
    sign_binaries.write_archive_entries(
        root / "Zumen.0.4.0.nupkg",
        "nupkg",
        {
            "Zumen.nuspec": (b"<package/>", 0o644),
            "lib/net8.0/Zumen.dll": (managed_dll_8, 0o644),
            "lib/net10.0/Zumen.dll": (managed_dll_10, 0o644),
            "runtimes/win-x64/native/zumen_abi1.dll": (win_dll_x64, 0o644),
            "runtimes/win-x64/native/zumen_abi1.dll.cdx.json": (make_sbom("zumen_abi1.dll", win_dll_x64), 0o644),
            "runtimes/win-arm64/native/zumen_abi1.dll": (win_dll_arm64, 0o644),
            "runtimes/osx-arm64/native/libzumen_abi1.dylib": (mac_dylib, 0o644),
            "runtimes/linux-x64/native/libzumen_abi1.so": (linux_so, 0o644),
        },
    )

    # 誤認しやすい非対象ファイル（Java .class 入り ZIP）
    sign_binaries.write_archive_entries(
        root / "zumen-maven-0.4.0.zip",
        "zip",
        {"dev/zumen/Zumen.class": (java_class_fixture(), 0o644)},
    )


def verify_wheel_record(path: Path) -> None:
    with zipfile.ZipFile(path) as archive:
        names = archive.namelist()
        record_name = next(name for name in names if name.endswith(".dist-info/RECORD"))
        rows = list(csv.reader(io.StringIO(archive.read(record_name).decode("utf-8"))))
        assert {row[0] for row in rows} == set(names), "RECORD の項目集合が一致しない"
        for name, digest, size in rows:
            if name == record_name:
                assert digest == "" and size == ""
            else:
                content = archive.read(name)
                expected = "sha256=" + base64.urlsafe_b64encode(hashlib.sha256(content).digest()).rstrip(b"=").decode("ascii")
                assert digest == expected and size == str(len(content)), f"RECORD 不一致: {name}"


class InventoryTests(unittest.TestCase):
    def test_inventory_discovers_all_windows_and_macos_binaries_deterministically(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            build_release_tree(root)

            win_first = sign_binaries.discover_binaries(root, "windows", require_non_empty=True)
            win_second = sign_binaries.discover_binaries(root, "windows", require_non_empty=True)
            self.assertEqual(
                json.dumps(win_first, sort_keys=True),
                json.dumps(win_second, sort_keys=True),
            )
            win_pairs = [(e["container"], e["member"]) for e in win_first["entries"]]
            self.assertEqual(
                win_pairs,
                [
                    ("Zumen.0.4.0.nupkg", "lib/net10.0/Zumen.dll"),
                    ("Zumen.0.4.0.nupkg", "lib/net8.0/Zumen.dll"),
                    ("Zumen.0.4.0.nupkg", "runtimes/win-arm64/native/zumen_abi1.dll"),
                    ("Zumen.0.4.0.nupkg", "runtimes/win-x64/native/zumen_abi1.dll"),
                    ("native/win-arm64/zumen_abi1.dll", None),
                    ("native/win-x64/zumen_abi1.dll", None),
                    ("wheels/zumen-0.4.0-py3-none-win_amd64.whl", "zumen/_native/zumen_abi1.dll"),
                    ("zumen-0.4.0-win-x64.zip", "zumen-0.4.0-win-x64/zumen.exe"),
                    ("zumen-c-0.4.0-win-x64.zip", "zumen-c-0.4.0-win-x64/bin/zumen_abi1.dll"),
                    ("zumen-vba-0.4.0-win-x64.zip", "zumen-vba-0.4.0-win-x64/zumen_abi1.dll"),
                ],
            )
            self.assertEqual(win_first["summary"], {
                "archives_with_binaries": 5,
                "direct_binaries": 2,
                "nested_binaries": 8,
                "total_binaries": 10,
            })

            mac = sign_binaries.discover_binaries(root, "macos", require_non_empty=True)
            mac_pairs = [(e["container"], e["member"], e["format"]) for e in mac["entries"]]
            self.assertEqual(
                mac_pairs,
                [
                    ("Zumen.0.4.0.nupkg", "runtimes/osx-arm64/native/libzumen_abi1.dylib", "macho-dylib"),
                    ("native/osx-arm64/libzumen_abi1.dylib", None, "macho-dylib"),
                    ("wheels/zumen-0.4.0-py3-none-macosx_14_0_arm64.whl", "zumen/_native/libzumen_abi1.dylib", "macho-dylib"),
                    ("zumen-0.4.0-osx-arm64.tar.gz", "zumen-0.4.0-osx-arm64/zumen", "macho-executable"),
                    ("zumen-c-0.4.0-osx-arm64.tar.gz", "zumen-c-0.4.0-osx-arm64/lib/libzumen_abi1.dylib", "macho-dylib"),
                ],
            )
            self.assertEqual(mac["summary"], {
                "archives_with_binaries": 4,
                "direct_binaries": 1,
                "nested_binaries": 4,
                "total_binaries": 5,
            })

    def test_inventory_rejects_empty_corrupt_and_traversal(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            with self.assertRaisesRegex(ValueError, "1 件も見つからない"):
                sign_binaries.discover_binaries(root, "windows", require_non_empty=True)
            empty_ok = sign_binaries.discover_binaries(root, "windows", require_non_empty=False)
            self.assertEqual(empty_ok["summary"]["total_binaries"], 0)

            (root / "broken.dll").write_bytes(b"not-a-pe")
            with self.assertRaisesRegex(ValueError, "有効な PE でない"):
                sign_binaries.discover_binaries(root, "windows")
            (root / "broken.dll").unlink()

            (root / "broken.dylib").write_bytes(b"not-a-macho")
            with self.assertRaisesRegex(ValueError, "有効な Mach-O でない"):
                sign_binaries.discover_binaries(root, "macos")
            (root / "broken.dylib").unlink()

            bad_zip = root / "evil.zip"
            with zipfile.ZipFile(bad_zip, "w") as zf:
                zf.writestr("../escape.dll", pe_fixture())
            with self.assertRaisesRegex(ValueError, "不正な相対パス"):
                sign_binaries.discover_binaries(root, "windows")


class WindowsSigningTests(unittest.TestCase):
    def test_windows_sign_command_modes_and_validation(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            target = root / "zumen.exe"
            target.write_bytes(pe_fixture())
            dlib = root / "Azure.CodeSigning.Dlib.dll"
            dlib.write_bytes(pe_fixture(b"dlib"))
            dmdf = root / "metadata.json"
            dmdf.write_text(
                json.dumps(
                    {
                        "Endpoint": "https://jpw.codesigning.azure.net/",
                        "CodeSigningAccountName": "zumen-signing",
                        "CertificateProfileName": "zumen-public",
                    }
                ),
                encoding="utf-8",
            )
            pfx = root / "cert.pfx"
            pfx.write_bytes(b"pfx-bytes")

            cmd, secrets = sign_binaries.build_windows_sign_command(
                target,
                timestamp_url="http://timestamp.acs.microsoft.com",
                dlib=dlib,
                dmdf=dmdf,
            )
            self.assertEqual(cmd[:8], ["signtool", "sign", "/v", "/fd", "SHA256", "/tr", "http://timestamp.acs.microsoft.com", "/td"])
            self.assertIn("/dlib", cmd)
            self.assertIn("/dmdf", cmd)
            self.assertEqual(secrets, [])

            cmd_pfx, secrets_pfx = sign_binaries.build_windows_sign_command(
                target,
                timestamp_url="https://timestamp.digicert.com",
                pfx=pfx,
                pfx_password="pw-secret-value",
            )
            self.assertIn("/f", cmd_pfx)
            self.assertIn("/p", cmd_pfx)
            self.assertEqual(secrets_pfx, ["pw-secret-value"])

            cmd_sha, _ = sign_binaries.build_windows_sign_command(
                target,
                timestamp_url="https://timestamp.digicert.com",
                thumbprint="a" * 40,
                machine_store=True,
            )
            self.assertIn("/sha1", cmd_sha)
            self.assertIn("/sm", cmd_sha)

            # 複数方式・未指定・不正 URL・不正サムプリント・メタデータ欠落を拒む
            with self.assertRaisesRegex(ValueError, "いずれか 1 つ"):
                sign_binaries.build_windows_sign_command(target, timestamp_url="https://tsa.example")
            with self.assertRaisesRegex(ValueError, "いずれか 1 つ"):
                sign_binaries.build_windows_sign_command(
                    target, timestamp_url="https://tsa.example", pfx=pfx, thumbprint="a" * 40
                )
            with self.assertRaisesRegex(ValueError, "http:// または https://"):
                sign_binaries.build_windows_sign_command(
                    target, timestamp_url="ftp://bad.example", thumbprint="a" * 40
                )
            with self.assertRaisesRegex(ValueError, "40 桁または 64 桁"):
                sign_binaries.build_windows_sign_command(
                    target, timestamp_url="https://tsa.example", thumbprint="not-hex"
                )
            bad_dmdf = root / "bad.json"
            bad_dmdf.write_text(json.dumps({"Endpoint": "https://example"}), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "CodeSigningAccountName"):
                sign_binaries.build_windows_sign_command(
                    target, timestamp_url="http://timestamp.acs.microsoft.com", dlib=dlib, dmdf=bad_dmdf
                )

    def test_windows_repack_signs_all_archives_updates_sboms_and_wheel_record(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            build_release_tree(root)
            dlib = root / "Azure.CodeSigning.Dlib.dll"
            dlib.write_bytes(pe_fixture(b"dlib"))
            dmdf = root / "metadata.json"
            dmdf.write_text(
                json.dumps(
                    {
                        "Endpoint": "https://jpw.codesigning.azure.net/",
                        "CodeSigningAccountName": "zumen-acct",
                        "CertificateProfileName": "zumen-prof",
                    }
                ),
                encoding="utf-8",
            )

            # --repack なしではアーカイブ内の未署名バイナリを見逃さず停止する
            with self.assertRaisesRegex(ValueError, "--repack"):
                sign_binaries.sign_windows_root(
                    root,
                    timestamp_url="http://timestamp.acs.microsoft.com",
                    dlib=dlib,
                    dmdf=dmdf,
                    repack=False,
                )

            calls: list[list[str]] = []

            def fake_run(cmd, **kwargs):
                calls.append(list(cmd))
                path = Path(cmd[-1])
                if cmd[1] == "sign":
                    # 署名によるバイト列変化を模擬する
                    path.write_bytes(path.read_bytes() + b"\x00SIGNED_AUTHENTICODE")
                    return subprocess.CompletedProcess(cmd, 0, stdout="Successfully signed\n", stderr="")
                if cmd[1] == "verify":
                    data = path.read_bytes()
                    if b"SIGNED_AUTHENTICODE" not in data:
                        return subprocess.CompletedProcess(cmd, 1, stdout="", stderr="SignTool Error: No signature found.")
                    return subprocess.CompletedProcess(
                        cmd,
                        0,
                        stdout=(
                            "Verifying: " + str(path) + "\n"
                            "Issued to: Zumen Example Signer\n"
                            "The signature is timestamped: Sun Nov 29 00:00:00 2026\n"
                            "Timestamp Verified by:\n"
                            "Successfully verified: " + str(path) + "\n"
                        ),
                        stderr="",
                    )
                raise AssertionError(cmd)

            with patch("subprocess.run", side_effect=fake_run):
                # dlib 自身は root 外に置かないと対象に入るため別フォルダーへ移す
                support = Path(tmp) / ".."
                dlib_ext = Path(tempfile.mkdtemp()) / "Azure.CodeSigning.Dlib.dll"
                dmdf_ext = dlib_ext.parent / "metadata.json"
                dlib_ext.write_bytes(dlib.read_bytes())
                dmdf_ext.write_bytes(dmdf.read_bytes())
                dlib.unlink()
                dmdf.unlink()
                try:
                    summary = sign_binaries.sign_windows_root(
                        root,
                        timestamp_url="http://timestamp.acs.microsoft.com",
                        dlib=dlib_ext,
                        dmdf=dmdf_ext,
                        expected_subject="Zumen Example Signer",
                        repack=True,
                    )
                    self.assertEqual(summary["signed_count"], 10)

                    # 全 wheel RECORD・SBOM ハッシュ・決定性タイムスタンプを確認する
                    wheel_path = root / "wheels" / "zumen-0.4.0-py3-none-win_amd64.whl"
                    verify_wheel_record(wheel_path)
                    with zipfile.ZipFile(wheel_path) as zf:
                        for info in zf.infolist():
                            self.assertEqual(info.date_time, (1980, 1, 1, 0, 0, 0))
                        signed_dll = zf.read("zumen/_native/zumen_abi1.dll")
                        sbom_doc = json.loads(zf.read("zumen-0.4.0.dist-info/sboms/zumen_abi1.dll.cdx.json"))
                        self.assertEqual(
                            sbom_doc["metadata"]["component"]["hashes"],
                            [{"alg": "SHA-256", "content": sign_binaries.sha256_hex(signed_dll)}],
                        )

                    loose_dll = (root / "native" / "win-x64" / "zumen_abi1.dll").read_bytes()
                    loose_sbom = json.loads((root / "native" / "win-x64" / "zumen_abi1.dll.cdx.json").read_text(encoding="utf-8"))
                    self.assertEqual(
                        loose_sbom["metadata"]["component"]["hashes"],
                        [{"alg": "SHA-256", "content": sign_binaries.sha256_hex(loose_dll)}],
                    )

                    # verify-windows が直接・アーカイブ内すべての署名を通すことを確認する
                    verified = sign_binaries.verify_windows_root(root, expected_subject="Zumen Example Signer")
                    self.assertEqual(verified["verified_count"], 10)
                finally:
                    dlib_ext.unlink(missing_ok=True)
                    dmdf_ext.unlink(missing_ok=True)
                    dlib_ext.parent.rmdir()

    def test_windows_rejects_unsigned_untimestamped_signed_nupkg_and_redacts_secrets(self) -> None:
        with self.assertRaisesRegex(ValueError, "時刻印がない"):
            sign_binaries.parse_windows_verify_output(
                "Successfully verified: foo.exe\nThe file is not timestamped.\n",
                label="foo.exe",
            )
        with self.assertRaisesRegex(ValueError, "時刻印を出力から確認できない"):
            sign_binaries.parse_windows_verify_output(
                "Successfully verified: foo.exe\n",
                label="foo.exe",
            )
        with self.assertRaisesRegex(ValueError, "証明書サブジェクト"):
            sign_binaries.parse_windows_verify_output(
                "Issued to: Other Org\nThe signature is timestamped: 2026-11-29\nSuccessfully verified: foo.exe\n",
                expected_subject="Zumen Project",
                label="foo.exe",
            )

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            exe = root / "zumen.exe"
            exe.write_bytes(pe_fixture())
            pfx = root / "cert.pfx"
            pfx.write_bytes(b"pfx")
            secret_pw = "ULTRA-SECRET-PFX-PASSWORD-999"

            def fail_echo_secret(cmd, **kwargs):
                return subprocess.CompletedProcess(
                    cmd,
                    1,
                    stdout="",
                    stderr=f"SignTool Error: invalid password {secret_pw} for /p {secret_pw}",
                )

            with patch("subprocess.run", side_effect=fail_echo_secret):
                with self.assertRaises(RuntimeError) as ctx:
                    sign_binaries.sign_windows_root(
                        exe,
                        timestamp_url="https://timestamp.digicert.com",
                        pfx=pfx,
                        pfx_password=secret_pw,
                    )
            self.assertNotIn(secret_pw, str(ctx.exception))
            self.assertIn("[REDACTED]", str(ctx.exception))

            # 既に .signature.p7s がある .nupkg の再梱包を拒む
            signed_nupkg = root / "Zumen.0.4.0.nupkg"
            sign_binaries.write_archive_entries(
                signed_nupkg,
                "nupkg",
                {
                    "lib/net10.0/Zumen.dll": (pe_fixture(), 0o644),
                    ".signature.p7s": (b"existing-nuget-signature", 0o644),
                },
            )
            with self.assertRaisesRegex(ValueError, r"\.signature\.p7s"):
                sign_binaries._repack_archive(signed_nupkg, "windows", lambda p, f: None)


class MacosSigningAndNotaryTests(unittest.TestCase):
    def _fake_codesign(self, *, runtime: bool = True, timestamp: bool = True, adhoc: bool = False, spctl_accept: bool = True):
        def runner(cmd, **kwargs):
            tool = Path(cmd[0]).name
            target = Path(cmd[-1])
            if tool == "codesign" and "--sign" in cmd:
                target.write_bytes(target.read_bytes() + b"\x00SIGNED_MACHO")
                return subprocess.CompletedProcess(cmd, 0, stdout="", stderr="")
            if tool == "codesign" and "--verify" in cmd:
                if b"SIGNED_MACHO" not in target.read_bytes():
                    return subprocess.CompletedProcess(cmd, 1, stdout="", stderr="code object is not signed at all")
                return subprocess.CompletedProcess(cmd, 0, stdout="", stderr=f"{target}: valid on disk\n")
            if tool == "codesign" and "--display" in cmd:
                lines = [f"Executable={target}"]
                if adhoc:
                    lines.append("Signature=adhoc")
                lines.append("CodeDirectory v=20500 size=512 flags=0x10000(runtime)" if runtime else "CodeDirectory v=20400 size=512 flags=0x0(none)")
                lines.append("Authority=Developer ID Application: Zumen Example (TEAM123456)")
                if timestamp:
                    lines.append("Timestamp=2026/11/29 00:00:00")
                return subprocess.CompletedProcess(cmd, 0, stdout="", stderr="\n".join(lines) + "\n")
            if tool == "spctl":
                if spctl_accept:
                    return subprocess.CompletedProcess(cmd, 0, stdout="", stderr=f"{target}: accepted\nsource=Notarized Developer ID\n")
                return subprocess.CompletedProcess(cmd, 3, stdout="", stderr=f"{target}: rejected\n")
            if tool == "xcrun" and cmd[1] == "notarytool":
                return subprocess.CompletedProcess(
                    cmd,
                    0,
                    stdout=json.dumps({"id": "00000000-1111-2222-3333-444444444444", "status": "Accepted"}),
                    stderr="",
                )
            if tool == "xcrun" and cmd[1] == "stapler":
                return subprocess.CompletedProcess(cmd, 0, stdout="The staple and validate action worked!\n", stderr="")
            raise AssertionError(cmd)

        return runner

    def test_macos_repack_notarize_and_verify_end_to_end(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "artifacts"
            root.mkdir()
            build_release_tree(root)

            # --repack なしはアーカイブ内の未署名 macOS バイナリで停止する
            with self.assertRaisesRegex(ValueError, "--repack"):
                sign_binaries.sign_macos_root(
                    root,
                    identity="Developer ID Application: Zumen Example (TEAM123456)",
                    repack=False,
                )

            runner = self._fake_codesign()
            spctl_targets: list[str] = []

            def spy_runner(cmd, **kwargs):
                if Path(cmd[0]).name == "spctl":
                    spctl_targets.append(Path(cmd[-1]).name)
                return runner(cmd, **kwargs)

            key_file = Path(tmp) / "AuthKey.p8"
            key_file.write_text("-----BEGIN PRIVATE KEY-----\nDUMMY\n-----END PRIVATE KEY-----\n", encoding="utf-8")
            receipt_path = Path(tmp) / "notary-receipt.json"

            with patch("subprocess.run", side_effect=spy_runner):
                signed = sign_binaries.sign_macos_root(
                    root,
                    identity="Developer ID Application: Zumen Example (TEAM123456)",
                    repack=True,
                )
                self.assertEqual(signed["signed_count"], 5)

                # wheel RECORD と tar.gz 実行権限・mtime=0 を検証する
                verify_wheel_record(root / "wheels" / "zumen-0.4.0-py3-none-macosx_14_0_arm64.whl")
                with tarfile.open(root / "zumen-0.4.0-osx-arm64.tar.gz", "r:gz") as tf:
                    cli_member = tf.getmember("zumen-0.4.0-osx-arm64/zumen")
                    self.assertEqual(cli_member.mode & 0o777, 0o755)
                    self.assertEqual(cli_member.mtime, 0)
                    cli_bytes = tf.extractfile(cli_member).read()
                    cli_sbom = json.loads(tf.extractfile("zumen-0.4.0-osx-arm64/zumen.cdx.json").read())
                    self.assertEqual(
                        cli_sbom["metadata"]["component"]["hashes"],
                        [{"alg": "SHA-256", "content": sign_binaries.sha256_hex(cli_bytes)}],
                    )

                # 公証を実行してレシートを生成する
                receipt = sign_binaries.notarize_macos_root(
                    root,
                    key=key_file,
                    key_id="KEYID12345",
                    issuer="ISSUER-UUID-67890",
                    receipt_out=receipt_path,
                )
                self.assertEqual(receipt["status"], "Accepted")
                self.assertEqual(len(receipt["binaries"]), 5)
                receipt_text = receipt_path.read_text(encoding="utf-8")
                self.assertNotIn("KEYID12345", receipt_text)
                self.assertNotIn("ISSUER-UUID-67890", receipt_text)

                # verify-macos（spctl は Mach-O 実行ファイルのみ・全 5 バイナリを公証レシート照合）
                verified = sign_binaries.verify_macos_root(
                    root,
                    check_spctl=True,
                    notary_receipt=receipt_path,
                )
                self.assertEqual(verified["verified_count"], 5)
                self.assertEqual(spctl_targets, ["zumen"])

                # 公証後にバイナリが改変されたらレシート照合で失敗する
                dylib = root / "native" / "osx-arm64" / "libzumen_abi1.dylib"
                dylib.write_bytes(dylib.read_bytes() + b"TAMPERED")
                with self.assertRaisesRegex(ValueError, "公証レシートに一致するバイナリ SHA-256 がない"):
                    sign_binaries.verify_macos_root(root, notary_receipt=receipt_path)

    def test_macos_rejects_missing_runtime_timestamp_adhoc_notary_invalid_and_redacts_secrets(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cli = root / "zumen"
            cli.write_bytes(macho_fixture(sign_binaries.MH_EXECUTE) + b"\x00SIGNED_MACHO")

            with patch("subprocess.run", side_effect=self._fake_codesign(runtime=False)):
                with self.assertRaisesRegex(ValueError, "Hardened Runtime"):
                    sign_binaries.verify_macos_file(cli)

            with patch("subprocess.run", side_effect=self._fake_codesign(timestamp=False)):
                with self.assertRaisesRegex(ValueError, "時刻印"):
                    sign_binaries.verify_macos_file(cli)

            with patch("subprocess.run", side_effect=self._fake_codesign(adhoc=True)):
                with self.assertRaisesRegex(ValueError, "ad-hoc"):
                    sign_binaries.verify_macos_file(cli)

            # 単体 Mach-O への --staple は明確に拒む
            with self.assertRaisesRegex(ValueError, "xcrun stapler"):
                sign_binaries.notarize_macos_root(cli, keychain_profile="zumen-notary", staple=True)

            # notarytool が Invalid を返したら失敗する
            base = self._fake_codesign()

            def invalid_notary(cmd, **kwargs):
                if Path(cmd[0]).name == "xcrun":
                    return subprocess.CompletedProcess(
                        cmd,
                        0,
                        stdout=json.dumps({"id": "bad-sub-id", "status": "Invalid"}),
                        stderr="",
                    )
                return base(cmd, **kwargs)

            with patch("subprocess.run", side_effect=invalid_notary):
                with self.assertRaisesRegex(ValueError, "受理されなかった"):
                    sign_binaries.notarize_macos_root(cli, keychain_profile="zumen-notary")

            # notarytool 失敗時に Apple パスワードと Apple ID を例外メッセージへ漏らさない
            secret_apple_id = "secret-apple-id@example.invalid"
            secret_apple_pw = "abcd-efgh-ijkl-mnop-SECRET"

            def failing_notary(cmd, **kwargs):
                if Path(cmd[0]).name == "xcrun":
                    return subprocess.CompletedProcess(
                        cmd,
                        1,
                        stdout="",
                        stderr=f"auth failed for {secret_apple_id} password={secret_apple_pw}",
                    )
                return base(cmd, **kwargs)

            with patch("subprocess.run", side_effect=failing_notary):
                with self.assertRaises(RuntimeError) as ctx:
                    sign_binaries.notarize_macos_root(
                        cli,
                        apple_id=secret_apple_id,
                        team_id="TEAM123456",
                        apple_password=secret_apple_pw,
                    )
            self.assertNotIn(secret_apple_id, str(ctx.exception))
            self.assertNotIn(secret_apple_pw, str(ctx.exception))
            self.assertIn("[REDACTED]", str(ctx.exception))

            # .dmg への --staple は stapler staple + validate まで通す
            dmg = root / "zumen-0.4.0.dmg"
            dmg.write_bytes(b"fake-dmg-content")
            stapler_calls: list[list[str]] = []

            def spy_dmg(cmd, **kwargs):
                if Path(cmd[0]).name == "xcrun" and cmd[1] == "stapler":
                    stapler_calls.append(list(cmd))
                return base(cmd, **kwargs)

            with patch("subprocess.run", side_effect=spy_dmg):
                receipt = sign_binaries.notarize_macos_root(dmg, keychain_profile="zumen-notary", staple=True)
            self.assertTrue(receipt["stapled"])
            self.assertEqual([c[2] for c in stapler_calls], ["staple", "validate"])

    def test_cli_entrypoints_fail_closed_on_missing_pfx_password_env(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            exe = root / "zumen.exe"
            exe.write_bytes(pe_fixture())
            pfx = root / "cert.pfx"
            pfx.write_bytes(b"pfx")
            with patch.dict(os.environ, {}, clear=True):
                with self.assertRaisesRegex(ValueError, "WINDOWS_SIGN_PFX_PASSWORD"):
                    sign_binaries.main(["sign-windows", "--root", str(exe), "--pfx", str(pfx)])


if __name__ == "__main__":
    unittest.main()
