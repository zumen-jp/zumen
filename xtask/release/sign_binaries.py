"""Windows（Authenticode）と macOS（Developer ID・公証）の配布バイナリ署名・検証ツール（#957）。

Python 3.11 以降の標準ライブラリだけで動作し、未署名・時刻印欠落・アーカイブ内バイナリの
取りこぼしをすべて失敗（fail-closed）で止める。証明書パスワードや Apple 認証情報などの
秘密値は環境変数または鍵ファイルから受け取り、標準出力・標準エラー・例外メッセージへ出力しない。
"""

from __future__ import annotations

import argparse
import base64
import csv
import gzip
import hashlib
import io
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tarfile
import tempfile
import zipfile
from pathlib import Path
from typing import Any, Callable, Mapping, Sequence

WINDOWS_BINARY_SUFFIXES = (".exe", ".dll")
MACOS_LIBRARY_SUFFIXES = (".dylib",)
ARCHIVE_SUFFIXES = (".whl", ".nupkg", ".zip", ".tar.gz", ".tgz")
STAPLE_SUFFIXES = (".app", ".dmg", ".pkg")

MACHO_SINGLE_MAGICS = {
    b"\xfe\xed\xfa\xce": (">", False),
    b"\xce\xfa\xed\xfe": ("<", False),
    b"\xfe\xed\xfa\xcf": (">", True),
    b"\xcf\xfa\xed\xfe": ("<", True),
}
MACHO_FAT_MAGICS = {
    b"\xca\xfe\xba\xbe": (">", 20),
    b"\xbe\xba\xfe\xca": ("<", 20),
    b"\xca\xfe\xba\xbf": (">", 32),
    b"\xbf\xba\xfe\xca": ("<", 32),
}
MH_EXECUTE = 2
MH_DYLIB = 6

SENSITIVE_FLAGS = {"/p", "--password", "--key-id", "--issuer", "--apple-id"}
HEX_THUMBPRINT_RE = re.compile(r"^(?:[0-9a-fA-F]{40}|[0-9a-fA-F]{64})$")
RUNTIME_FLAG_RE = re.compile(r"flags=0x[0-9a-fA-F]+\([^)]*\bruntime\b[^)]*\)")
DEFAULT_DESCRIPTION = "zumen"
DEFAULT_DESCRIPTION_URL = "https://zumen.dev"
DEFAULT_AZURE_TIMESTAMP_URL = "http://timestamp.acs.microsoft.com"
MAX_ARCHIVE_MEMBER_BYTES = 512 * 1024 * 1024


def require(condition: object, message: str) -> None:
    if not condition:
        raise ValueError(message)


def sha256_hex(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def redact_secrets(text: str, secrets: Sequence[str] = ()) -> str:
    """ログ・例外メッセージから秘密値と秘密引数を必ず伏せる。"""
    sanitized = text
    for secret in sorted({s for s in secrets if s}, key=len, reverse=True):
        sanitized = sanitized.replace(secret, "[REDACTED]")
    return sanitized


def sanitize_command(command: Sequence[str], secrets: Sequence[str] = ()) -> list[str]:
    result: list[str] = []
    redact_next = False
    for token in command:
        if redact_next:
            result.append("[REDACTED]")
            redact_next = False
            continue
        lower = token.lower()
        if lower in SENSITIVE_FLAGS:
            result.append(token)
            redact_next = True
            continue
        if "=" in token and token.split("=", 1)[0].lower() in SENSITIVE_FLAGS:
            flag = token.split("=", 1)[0]
            result.append(f"{flag}=[REDACTED]")
            continue
        result.append(redact_secrets(token, secrets))
    return result


def run_tool(
    command: Sequence[str],
    *,
    secrets: Sequence[str] = (),
    cwd: Path | None = None,
    timeout: int = 600,
) -> subprocess.CompletedProcess[str]:
    """外部署名ツールを実行し、失敗時に秘密値を漏らさず例外を送出する。"""
    completed = subprocess.run(
        list(command),
        cwd=cwd,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=timeout,
        check=False,
    )
    if completed.returncode != 0:
        safe_cmd = " ".join(sanitize_command(command, secrets))
        detail = redact_secrets((completed.stderr or completed.stdout or "").strip(), secrets)
        if len(detail) > 1000:
            detail = detail[:1000] + "..."
        raise RuntimeError(
            f"コマンドが失敗した（終了コード {completed.returncode}）: {safe_cmd}"
            + (f"\n{detail}" if detail else "")
        )
    return completed


def is_pe(data: bytes) -> bool:
    """PE ヘッダー（MZ + PE\\0\\0）を持つ Windows 実行ファイル・DLL か判定する。"""
    if len(data) < 64 or data[:2] != b"MZ":
        return False
    pe_offset = struct.unpack_from("<I", data, 0x3C)[0]
    return pe_offset + 4 <= len(data) and data[pe_offset : pe_offset + 4] == b"PE\x00\x00"


def is_macho(data: bytes, *, name: str = "") -> bool:
    """Mach-O（単一または Fat/Universal）バイナリか判定する。Java .class は除外する。"""
    if len(data) < 4:
        return False
    magic = data[:4]
    if magic in MACHO_SINGLE_MAGICS:
        return len(data) >= 28
    if magic in MACHO_FAT_MAGICS:
        if name.lower().endswith((".class", ".jar")):
            return False
        if len(data) < 8:
            return False
        endian, entry_size = MACHO_FAT_MAGICS[magic]
        nfat_arch = struct.unpack_from(f"{endian}I", data, 4)[0]
        return 1 <= nfat_arch <= 16 and len(data) >= 8 + nfat_arch * entry_size
    return False


def macho_kind(data: bytes, *, name: str = "") -> str:
    """Mach-O が共有ライブラリ（dylib）か実行ファイルかを返す。"""
    if name.lower().endswith(".dylib"):
        return "macho-dylib"
    if len(data) >= 16 and data[:4] in MACHO_SINGLE_MAGICS:
        endian, _ = MACHO_SINGLE_MAGICS[data[:4]]
        filetype = struct.unpack_from(f"{endian}I", data, 12)[0]
        if filetype == MH_DYLIB:
            return "macho-dylib"
        if filetype == MH_EXECUTE:
            return "macho-executable"
    return "macho-binary"


def archive_kind_for(name: str) -> str | None:
    lower = name.lower()
    if lower.endswith(".whl"):
        return "wheel"
    if lower.endswith(".nupkg"):
        return "nupkg"
    if lower.endswith(".zip"):
        return "zip"
    if lower.endswith((".tar.gz", ".tgz")):
        return "tar.gz"
    return None


def validate_member_name(name: str) -> str:
    require(bool(name) and "\x00" not in name, f"不正なアーカイブ内パス: {name!r}")
    normalized = name.replace("\\", "/")
    require(not normalized.startswith("/"), f"アーカイブ内に絶対パスがある: {name!r}")
    parts = normalized.split("/")
    require(all(part not in ("", ".", "..") for part in parts), f"アーカイブ内に不正な相対パスがある: {name!r}")
    require(not re.match(r"^[A-Za-z]:", parts[0]), f"アーカイブ内にドライブ指定がある: {name!r}")
    return normalized


def read_archive_entries(path: Path) -> tuple[str, dict[str, tuple[bytes, int]]]:
    """アーカイブの全通常ファイルと POSIX 権限を安全に読み出す。"""
    kind = archive_kind_for(path.name)
    require(kind is not None, f"未対応のアーカイブ形式: {path.name}")
    entries: dict[str, tuple[bytes, int]] = {}
    if kind in ("wheel", "nupkg", "zip"):
        with zipfile.ZipFile(path) as archive:
            for info in archive.infolist():
                if info.is_dir():
                    continue
                member = validate_member_name(info.filename)
                require(member not in entries, f"アーカイブ内の名前が重複している: {path.name}:{member}")
                require(info.file_size <= MAX_ARCHIVE_MEMBER_BYTES, f"アーカイブ内ファイルが上限を超えている: {member}")
                data = archive.read(info)
                mode = (info.external_attr >> 16) & 0o777
                if mode == 0:
                    mode = 0o644
                entries[member] = (data, mode)
    else:
        with tarfile.open(path, "r:gz") as archive:
            for info in archive.getmembers():
                if info.isdir():
                    continue
                require(info.isfile(), f"tar 内に通常ファイル以外の項目がある: {path.name}:{info.name}")
                member = validate_member_name(info.name)
                require(member not in entries, f"tar 内の名前が重複している: {path.name}:{member}")
                require(info.size <= MAX_ARCHIVE_MEMBER_BYTES, f"tar 内ファイルが上限を超えている: {member}")
                extracted = archive.extractfile(info)
                require(extracted is not None, f"tar 内ファイルを読み出せない: {member}")
                data = extracted.read()
                mode = (info.mode & 0o777) or 0o644
                entries[member] = (data, mode)
    return kind, entries


def write_archive_entries(path: Path, kind: str, entries: Mapping[str, tuple[bytes, int]]) -> None:
    """端末時刻や所有者を含めない決定的なアーカイブとして書き出す。"""
    if kind in ("wheel", "nupkg", "zip"):
        with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as archive:
            for name in sorted(entries):
                data, mode = entries[name]
                info = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
                info.external_attr = (mode & 0o777) << 16
                info.compress_type = zipfile.ZIP_DEFLATED
                archive.writestr(info, data)
    else:
        with path.open("wb") as raw, gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as compressed:
            with tarfile.open(fileobj=compressed, mode="w") as archive:
                for name in sorted(entries):
                    data, mode = entries[name]
                    info = tarfile.TarInfo(name)
                    info.size = len(data)
                    info.mode = mode & 0o777
                    info.mtime = 0
                    info.uid = 0
                    info.gid = 0
                    info.uname = ""
                    info.gname = ""
                    archive.addfile(info, io.BytesIO(data))


def classify_binary(name: str, data: bytes, platform: str) -> str | None:
    """対象プラットフォームの署名対象バイナリなら形式種別を返し、壊れた該当拡張子は拒む。"""
    lower = name.lower()
    if platform == "windows":
        if lower.endswith(WINDOWS_BINARY_SUFFIXES):
            require(is_pe(data), f"Windows バイナリ拡張子だが有効な PE でない: {name}")
            return "pe"
        if is_pe(data):
            return "pe"
        return None
    if platform == "macos":
        if lower.endswith(MACOS_LIBRARY_SUFFIXES):
            require(is_macho(data, name=name), f"macOS ライブラリ拡張子だが有効な Mach-O でない: {name}")
            return "macho-dylib"
        if is_macho(data, name=name):
            return macho_kind(data, name=name)
        return None
    raise ValueError(f"未対応のプラットフォーム: {platform}")


def iter_root_files(root: Path) -> list[tuple[str, Path]]:
    """root 配下の全通常ファイルを相対 POSIX パス昇順で列挙する。"""
    resolved = root.resolve()
    require(resolved.exists(), f"対象パスが見つからない: {root}")
    if resolved.is_file():
        return [(resolved.name, resolved)]
    require(resolved.is_dir(), f"対象パスがファイルでもディレクトリでもない: {root}")
    found: list[tuple[str, Path]] = []
    for path in resolved.rglob("*"):
        if path.is_symlink():
            raise ValueError(f"シンボリックリンクは署名対象ルートに置けない: {path.relative_to(resolved).as_posix()}")
        if path.is_file():
            found.append((path.relative_to(resolved).as_posix(), path))
    found.sort(key=lambda item: item[0])
    return found


def discover_binaries(
    root: Path,
    platform: str,
    *,
    require_non_empty: bool = False,
) -> dict[str, Any]:
    """ディレクトリまたはファイル内の署名対象バイナリ（直接・アーカイブ内）を決定的に列挙する。"""
    require(platform in ("windows", "macos"), f"未対応のプラットフォーム: {platform}")
    entries: list[dict[str, Any]] = []
    archives_with_binaries: set[str] = set()

    for rel, path in iter_root_files(root):
        kind = archive_kind_for(path.name)
        if kind is not None:
            _, members = read_archive_entries(path)
            for member in sorted(members):
                data, _ = members[member]
                fmt = classify_binary(member, data, platform)
                if fmt is not None:
                    archives_with_binaries.add(rel)
                    entries.append(
                        {
                            "archive_kind": kind,
                            "container": rel,
                            "format": fmt,
                            "member": member,
                            "sha256": sha256_hex(data),
                            "size": len(data),
                        }
                    )
            continue

        data = path.read_bytes()
        fmt = classify_binary(rel, data, platform)
        if fmt is not None:
            entries.append(
                {
                    "archive_kind": None,
                    "container": rel,
                    "format": fmt,
                    "member": None,
                    "sha256": sha256_hex(data),
                    "size": len(data),
                }
            )

    entries.sort(key=lambda item: (item["container"], item["member"] or ""))
    if require_non_empty:
        require(len(entries) > 0, f"{platform} 向けの署名対象バイナリが 1 件も見つからない")

    direct_count = sum(1 for item in entries if item["member"] is None)
    nested_count = len(entries) - direct_count
    return {
        "entries": entries,
        "platform": platform,
        "summary": {
            "archives_with_binaries": len(archives_with_binaries),
            "direct_binaries": direct_count,
            "nested_binaries": nested_count,
            "total_binaries": len(entries),
        },
    }


def _update_cyclonedx_hash(raw_sbom: bytes, new_sha256: str, label: str) -> bytes:
    """CycloneDX SBOM の起点コンポーネント SHA-256 を署名後の値へ更新する。"""
    doc = json.loads(raw_sbom.decode("utf-8"))
    require(doc.get("bomFormat") == "CycloneDX", f"CycloneDX 形式でない SBOM: {label}")
    metadata = doc.get("metadata")
    require(isinstance(metadata, dict) and isinstance(metadata.get("component"), dict), f"SBOM の起点が不正: {label}")
    metadata["component"]["hashes"] = [{"alg": "SHA-256", "content": new_sha256}]
    return (json.dumps(doc, ensure_ascii=False, sort_keys=True, separators=(",", ":")) + "\n").encode("utf-8")


def _companion_sbom_keys(member: str, kind: str, all_names: Mapping[str, Any]) -> list[str]:
    candidates = [member + ".cdx.json"]
    if kind == "wheel":
        basename = Path(member).name
        for name in sorted(all_names):
            if name.endswith(f".dist-info/sboms/{basename}.cdx.json"):
                candidates.append(name)
    return [key for key in candidates if key in all_names]


def _recompute_wheel_record(entries: dict[str, tuple[bytes, int]], archive_name: str) -> None:
    record_keys = [name for name in sorted(entries) if name.endswith(".dist-info/RECORD")]
    require(len(record_keys) == 1, f"wheel の RECORD が一意でない: {archive_name}")
    record_key = record_keys[0]
    buf = io.StringIO()
    writer = csv.writer(buf, lineterminator="\n")
    for name in sorted(entries):
        if name == record_key:
            writer.writerow([name, "", ""])
        else:
            data, _ = entries[name]
            digest_b64 = base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b"=").decode("ascii")
            writer.writerow([name, f"sha256={digest_b64}", str(len(data))])
    _, record_mode = entries[record_key]
    entries[record_key] = (buf.getvalue().encode("utf-8"), record_mode)


def _resolve_container_path(root: Path, container: str) -> Path:
    resolved = root.resolve()
    if resolved.is_file():
        require(container == resolved.name, f"単一ファイル対象と不一致: {container}")
        return resolved
    return resolved / Path(container)


def _repack_archive(
    archive_path: Path,
    platform: str,
    sign_and_verify: Callable[[Path, str], None],
    *,
    update_sbom: bool = True,
) -> list[dict[str, Any]]:
    """アーカイブ内の対象バイナリを展開して署名・検証し、SBOM と wheel RECORD を更新して決定的に再梱包する。"""
    kind, entries = read_archive_entries(archive_path)
    if kind == "nupkg":
        require(
            ".signature.p7s" not in entries,
            f"既存の NuGet パッケージ署名（.signature.p7s）が壊れるため、内包バイナリは NuGet 署名前に署名してください: {archive_path.name}",
        )

    signed_members: list[dict[str, Any]] = []
    with tempfile.TemporaryDirectory(prefix="zumen-sign-repack-") as tmp:
        stage = Path(tmp)
        for index, member in enumerate(sorted(entries)):
            data, mode = entries[member]
            fmt = classify_binary(member, data, platform)
            if fmt is None:
                continue
            work_dir = stage / f"item-{index:04d}"
            work_dir.mkdir()
            binary_path = work_dir / Path(member).name
            binary_path.write_bytes(data)
            if os.name != "nt":
                binary_path.chmod(mode | 0o600)
            sign_and_verify(binary_path, fmt)
            updated = binary_path.read_bytes()
            new_hash = sha256_hex(updated)
            entries[member] = (updated, mode)

            updated_sboms: list[str] = []
            if update_sbom:
                for sbom_key in _companion_sbom_keys(member, kind, entries):
                    sbom_data, sbom_mode = entries[sbom_key]
                    entries[sbom_key] = (_update_cyclonedx_hash(sbom_data, new_hash, sbom_key), sbom_mode)
                    updated_sboms.append(sbom_key)

            signed_members.append(
                {
                    "format": fmt,
                    "member": member,
                    "sha256": new_hash,
                    "size": len(updated),
                    "updated_sboms": updated_sboms,
                }
            )

    require(len(signed_members) > 0, f"再梱包対象アーカイブに署名対象バイナリがない: {archive_path.name}")
    if kind == "wheel":
        _recompute_wheel_record(entries, archive_path.name)

    with tempfile.NamedTemporaryFile(dir=archive_path.parent, prefix=".zumen-repack-", suffix=archive_path.suffix, delete=False) as handle:
        tmp_archive = Path(handle.name)
    try:
        write_archive_entries(tmp_archive, kind, entries)
        tmp_archive.replace(archive_path)
    except Exception:
        tmp_archive.unlink(missing_ok=True)
        raise

    return signed_members


# ── Windows（Authenticode）署名・検証 ───────────────────────────────────────


def validate_azure_metadata(dmdf: Path) -> dict[str, Any]:
    """Azure Artifact Signing（Trusted Signing）の dmdf JSON 必須項目を検証する。"""
    require(dmdf.is_file(), f"Azure Artifact Signing のメタデータ JSON が見つからない: {dmdf}")
    data = json.loads(dmdf.read_text(encoding="utf-8"))
    require(isinstance(data, dict), "Azure Artifact Signing のメタデータ JSON がオブジェクトでない")
    for key in ("Endpoint", "CodeSigningAccountName", "CertificateProfileName"):
        val = data.get(key)
        require(isinstance(val, str) and bool(val.strip()), f"Azure Artifact Signing メタデータに {key} がない")
    return data


def build_windows_sign_command(
    target: Path,
    *,
    signtool: str = "signtool",
    timestamp_url: str,
    dlib: Path | None = None,
    dmdf: Path | None = None,
    pfx: Path | None = None,
    pfx_password: str | None = None,
    thumbprint: str | None = None,
    machine_store: bool = False,
    description: str = DEFAULT_DESCRIPTION,
    description_url: str = DEFAULT_DESCRIPTION_URL,
) -> tuple[list[str], list[str]]:
    """signtool sign コマンドと伏せるべき秘密値一覧を組み立てる。"""
    require(
        bool(timestamp_url) and timestamp_url.startswith(("https://", "http://")),
        "RFC 3161 時刻印 URL（--timestamp-url）には http:// または https:// を指定してください",
    )

    has_azure = dlib is not None or dmdf is not None
    has_pfx = pfx is not None
    has_thumbprint = bool(thumbprint)
    modes = sum(1 for flag in (has_azure, has_pfx, has_thumbprint) if flag)
    require(
        modes == 1,
        "Windows 署名方式は Azure Artifact Signing（--dlib と --dmdf）、--pfx、--thumbprint のいずれか 1 つだけを指定してください",
    )

    cmd = [signtool, "sign", "/v", "/fd", "SHA256", "/tr", timestamp_url, "/td", "SHA256"]
    secrets: list[str] = []

    if description:
        cmd.extend(["/d", description])
    if description_url:
        cmd.extend(["/du", description_url])

    if has_azure:
        require(dlib is not None and dmdf is not None, "Azure Artifact Signing には --dlib と --dmdf の両方が必要")
        require(dlib.is_file(), f"Trusted Signing dlib が見つからない: {dlib}")
        validate_azure_metadata(dmdf)
        cmd.extend(["/dlib", str(dlib), "/dmdf", str(dmdf)])
    elif has_pfx:
        assert pfx is not None
        require(pfx.is_file(), f"PFX 証明書ファイルが見つからない: {pfx}")
        cmd.extend(["/f", str(pfx)])
        if pfx_password is not None:
            require(bool(pfx_password), "PFX パスワード環境変数が空である")
            cmd.extend(["/p", pfx_password])
            secrets.append(pfx_password)
    else:
        assert thumbprint is not None
        require(HEX_THUMBPRINT_RE.fullmatch(thumbprint) is not None, "証明書のサムプリントは 40 桁または 64 桁の 16 進数で指定してください")
        cmd.extend(["/sha1", thumbprint])
        if machine_store:
            cmd.append("/sm")

    cmd.append(str(target))
    return cmd, secrets


def parse_windows_verify_output(output: str, *, expected_subject: str | None = None, label: str = "") -> dict[str, Any]:
    """signtool verify /pa /v の出力を厳格に検査し、未署名や時刻印欠落を拒む。"""
    lower = output.lower()
    require("signtool error:" not in lower, f"signtool verify がエラーを報告した: {label}")
    require(
        "successfully verified:" in lower or "number of files successfully verified: 1" in lower,
        f"signtool verify の検証成功を確認できない: {label}",
    )
    require(
        "the file is not timestamped" not in lower and "not timestamped" not in lower,
        f"Authenticode 署名に時刻印がない: {label}",
    )
    has_timestamp = (
        "the signature is timestamped:" in lower
        or "timestamp verified by:" in lower
        or "rfc 3161" in lower
    )
    require(has_timestamp, f"Authenticode 署名の時刻印を出力から確認できない: {label}")

    if expected_subject is not None:
        subject_lines = [line.strip() for line in output.splitlines() if "issued to:" in line.lower()]
        require(
            any(expected_subject in line for line in subject_lines),
            f"証明書サブジェクトに期待値（{expected_subject}）が含まれない: {label}",
        )

    return {"timestamped": True, "verified": True}


def verify_windows_file(
    target: Path,
    *,
    signtool: str = "signtool",
    expected_subject: str | None = None,
    label: str | None = None,
) -> dict[str, Any]:
    """単一の Windows バイナリを signtool verify /pa /v で検証する。"""
    display = label or target.name
    data = target.read_bytes()
    require(is_pe(data), f"有効な PE バイナリでない: {display}")
    completed = run_tool([signtool, "verify", "/pa", "/v", str(target)])
    combined = (completed.stdout or "") + "\n" + (completed.stderr or "")
    parsed = parse_windows_verify_output(combined, expected_subject=expected_subject, label=display)
    return {
        "path": display,
        "sha256": sha256_hex(data),
        **parsed,
    }


def sign_windows_root(
    root: Path,
    *,
    signtool: str = "signtool",
    timestamp_url: str,
    dlib: Path | None = None,
    dmdf: Path | None = None,
    pfx: Path | None = None,
    pfx_password: str | None = None,
    thumbprint: str | None = None,
    machine_store: bool = False,
    description: str = DEFAULT_DESCRIPTION,
    description_url: str = DEFAULT_DESCRIPTION_URL,
    expected_subject: str | None = None,
    repack: bool = False,
    update_sbom: bool = True,
) -> dict[str, Any]:
    """ルート配下の Windows バイナリを署名し、直後に検証する。"""
    manifest = discover_binaries(root, "windows", require_non_empty=True)
    nested = [entry for entry in manifest["entries"] if entry["member"] is not None]
    if nested and not repack:
        containers = sorted({entry["container"] for entry in nested})
        raise ValueError(
            "アーカイブ内に未署名の Windows バイナリが残っているため停止した"
            f"（--repack を指定するか梱包前のディレクトリを指定してください）: {', '.join(containers)}"
        )

    def sign_and_verify(path: Path, _fmt: str) -> None:
        cmd, secrets = build_windows_sign_command(
            path,
            signtool=signtool,
            timestamp_url=timestamp_url,
            dlib=dlib,
            dmdf=dmdf,
            pfx=pfx,
            pfx_password=pfx_password,
            thumbprint=thumbprint,
            machine_store=machine_store,
            description=description,
            description_url=description_url,
        )
        run_tool(cmd, secrets=secrets)
        verify_windows_file(path, signtool=signtool, expected_subject=expected_subject)

    results: list[dict[str, Any]] = []
    seen_archives: set[str] = set()
    for entry in manifest["entries"]:
        container = entry["container"]
        container_path = _resolve_container_path(root, container)
        if entry["member"] is None:
            sign_and_verify(container_path, entry["format"])
            updated = container_path.read_bytes()
            new_hash = sha256_hex(updated)
            updated_sboms: list[str] = []
            if update_sbom:
                sibling_sbom = container_path.with_name(container_path.name + ".cdx.json")
                if sibling_sbom.is_file():
                    sibling_sbom.write_bytes(_update_cyclonedx_hash(sibling_sbom.read_bytes(), new_hash, sibling_sbom.name))
                    updated_sboms.append(sibling_sbom.name)
            results.append(
                {
                    "container": container,
                    "member": None,
                    "sha256": new_hash,
                    "size": len(updated),
                    "updated_sboms": updated_sboms,
                }
            )
        elif container not in seen_archives:
            seen_archives.add(container)
            repacked = _repack_archive(container_path, "windows", sign_and_verify, update_sbom=update_sbom)
            for item in repacked:
                results.append({"container": container, **item})

    results.sort(key=lambda item: (item["container"], item["member"] or ""))
    return {"platform": "windows", "signed_count": len(results), "results": results}


def verify_windows_root(
    root: Path,
    *,
    signtool: str = "signtool",
    expected_subject: str | None = None,
) -> dict[str, Any]:
    """ルート配下の全 Windows バイナリ（直接・アーカイブ内すべて）の署名と時刻印を検証する。"""
    manifest = discover_binaries(root, "windows", require_non_empty=True)
    verified: list[dict[str, Any]] = []
    archive_cache: dict[str, dict[str, tuple[bytes, int]]] = {}

    with tempfile.TemporaryDirectory(prefix="zumen-verify-win-") as tmp:
        stage = Path(tmp)
        for index, entry in enumerate(manifest["entries"]):
            container = entry["container"]
            member = entry["member"]
            container_path = _resolve_container_path(root, container)
            if member is None:
                res = verify_windows_file(container_path, signtool=signtool, expected_subject=expected_subject, label=container)
                verified.append({"container": container, "member": None, **res})
            else:
                if container not in archive_cache:
                    _, archive_cache[container] = read_archive_entries(container_path)
                data, _ = archive_cache[container][member]
                work_dir = stage / f"item-{index:04d}"
                work_dir.mkdir()
                extracted = work_dir / Path(member).name
                extracted.write_bytes(data)
                res = verify_windows_file(
                    extracted,
                    signtool=signtool,
                    expected_subject=expected_subject,
                    label=f"{container}:{member}",
                )
                verified.append({"container": container, "member": member, **res})

    return {"platform": "windows", "verified_count": len(verified), "results": verified}


# ── macOS（Developer ID・公証）署名・公証・検証 ──────────────────────────────


def build_macos_sign_command(
    target: Path,
    *,
    identity: str,
    codesign: str = "codesign",
    entitlements: Path | None = None,
    keychain: Path | None = None,
) -> list[str]:
    require(bool(identity and identity.strip()), "macOS 署名 ID（--identity）を指定してください")
    cmd = [codesign, "--force", "--options", "runtime", "--timestamp", "--sign", identity.strip()]
    if entitlements is not None:
        require(entitlements.is_file(), f"entitlements ファイルが見つからない: {entitlements}")
        cmd.extend(["--entitlements", str(entitlements)])
    if keychain is not None:
        cmd.extend(["--keychain", str(keychain)])
    cmd.append(str(target))
    return cmd


def parse_macos_display_output(
    output: str,
    *,
    expected_authority: str = "Developer ID Application:",
    label: str = "",
) -> dict[str, Any]:
    """codesign --display --verbose=4 の出力から Hardened Runtime・時刻印・Developer ID を確認する。"""
    require("Signature=adhoc" not in output, f"ad-hoc 署名は配布対象として認められない: {label}")
    require(RUNTIME_FLAG_RE.search(output) is not None, f"Hardened Runtime（runtime フラグ）が付いていない: {label}")

    timestamp_lines = [
        line.split("=", 1)[1].strip()
        for line in output.splitlines()
        if line.startswith("Timestamp=")
    ]
    require(
        bool(timestamp_lines) and all(val.lower() != "none" and bool(val) for val in timestamp_lines),
        f"Apple セキュア時刻印（Timestamp=）が確認できない: {label}",
    )

    authorities = [
        line.split("=", 1)[1].strip()
        for line in output.splitlines()
        if line.startswith("Authority=")
    ]
    if expected_authority:
        require(
            any(expected_authority in auth for auth in authorities),
            f"期待する署名機関（{expected_authority}）が確認できない: {label}",
        )

    return {
        "authorities": authorities,
        "hardened_runtime": True,
        "timestamp": timestamp_lines[0],
        "verified": True,
    }


def verify_macos_file(
    target: Path,
    *,
    codesign: str = "codesign",
    spctl: str = "spctl",
    expected_authority: str = "Developer ID Application:",
    check_spctl: bool = False,
    label: str | None = None,
) -> dict[str, Any]:
    """単一の macOS バイナリを codesign（および必要に応じ spctl）で厳格に検証する。"""
    display = label or target.name
    data = target.read_bytes()
    require(is_macho(data, name=target.name), f"有効な Mach-O バイナリでない: {display}")
    fmt = macho_kind(data, name=target.name)

    run_tool([codesign, "--verify", "--deep", "--strict", "--verbose=2", str(target)])
    displayed = run_tool([codesign, "--display", "--verbose=4", str(target)])
    combined = (displayed.stdout or "") + "\n" + (displayed.stderr or "")
    parsed = parse_macos_display_output(combined, expected_authority=expected_authority, label=display)

    spctl_assessed = False
    if check_spctl and fmt != "macho-dylib":
        assessed = run_tool([spctl, "--assess", "--type", "execute", "--verbose=4", str(target)])
        spctl_out = ((assessed.stdout or "") + "\n" + (assessed.stderr or "")).lower()
        require("rejected" not in spctl_out, f"spctl がバイナリを拒否した: {display}")
        require("accepted" in spctl_out, f"spctl の承認出力を確認できない: {display}")
        spctl_assessed = True

    return {
        "format": fmt,
        "path": display,
        "sha256": sha256_hex(data),
        "spctl_assessed": spctl_assessed,
        **parsed,
    }


def sign_macos_root(
    root: Path,
    *,
    identity: str,
    codesign: str = "codesign",
    entitlements: Path | None = None,
    keychain: Path | None = None,
    expected_authority: str = "Developer ID Application:",
    repack: bool = False,
    update_sbom: bool = True,
) -> dict[str, Any]:
    """ルート配下の macOS バイナリに Hardened Runtime + 時刻印付き署名を付与し直後に検証する。"""
    manifest = discover_binaries(root, "macos", require_non_empty=True)
    nested = [entry for entry in manifest["entries"] if entry["member"] is not None]
    if nested and not repack:
        containers = sorted({entry["container"] for entry in nested})
        raise ValueError(
            "アーカイブ内に未署名の macOS バイナリが残っているため停止した"
            f"（--repack を指定するか梱包前のディレクトリを指定してください）: {', '.join(containers)}"
        )

    def sign_and_verify(path: Path, _fmt: str) -> None:
        cmd = build_macos_sign_command(
            path,
            identity=identity,
            codesign=codesign,
            entitlements=entitlements,
            keychain=keychain,
        )
        run_tool(cmd)
        verify_macos_file(
            path,
            codesign=codesign,
            expected_authority=expected_authority,
            check_spctl=False,
        )

    results: list[dict[str, Any]] = []
    seen_archives: set[str] = set()
    for entry in manifest["entries"]:
        container = entry["container"]
        container_path = _resolve_container_path(root, container)
        if entry["member"] is None:
            sign_and_verify(container_path, entry["format"])
            updated = container_path.read_bytes()
            new_hash = sha256_hex(updated)
            updated_sboms: list[str] = []
            if update_sbom:
                sibling_sbom = container_path.with_name(container_path.name + ".cdx.json")
                if sibling_sbom.is_file():
                    sibling_sbom.write_bytes(_update_cyclonedx_hash(sibling_sbom.read_bytes(), new_hash, sibling_sbom.name))
                    updated_sboms.append(sibling_sbom.name)
            results.append(
                {
                    "container": container,
                    "member": None,
                    "sha256": new_hash,
                    "size": len(updated),
                    "updated_sboms": updated_sboms,
                }
            )
        elif container not in seen_archives:
            seen_archives.add(container)
            repacked = _repack_archive(container_path, "macos", sign_and_verify, update_sbom=update_sbom)
            for item in repacked:
                results.append({"container": container, **item})

    results.sort(key=lambda item: (item["container"], item["member"] or ""))
    return {"platform": "macos", "signed_count": len(results), "results": results}


def build_notary_auth_args(
    *,
    key: Path | None = None,
    key_id: str | None = None,
    issuer: str | None = None,
    keychain_profile: str | None = None,
    keychain: Path | None = None,
    apple_id: str | None = None,
    team_id: str | None = None,
    apple_password: str | None = None,
) -> tuple[list[str], list[str]]:
    """xcrun notarytool submit 用の認証引数と伏せる秘密値一覧を返す。"""
    has_api_key = key is not None or bool(key_id) or bool(issuer)
    has_profile = bool(keychain_profile)
    has_apple_id = bool(apple_id) or bool(team_id) or bool(apple_password)
    modes = sum(1 for flag in (has_api_key, has_profile, has_apple_id) if flag)
    require(
        modes == 1,
        "Apple 公証の認証方式は API 鍵（--key と --key-id-env と --issuer-env）、--keychain-profile、Apple ID のいずれか 1 つだけを指定してください",
    )

    secrets: list[str] = []
    if has_api_key:
        require(key is not None and key.is_file(), "App Store Connect API 鍵ファイル（--key）が見つからない")
        require(bool(key_id and key_id.strip()), "API 鍵 ID（--key-id-env）が未設定である")
        require(bool(issuer and issuer.strip()), "Issuer ID（--issuer-env）が未設定である")
        assert key is not None and key_id is not None and issuer is not None
        secrets.extend([key_id, issuer])
        return ["--key", str(key), "--key-id", key_id, "--issuer", issuer], secrets

    if has_profile:
        assert keychain_profile is not None
        args = ["--keychain-profile", keychain_profile]
        if keychain is not None:
            args.extend(["--keychain", str(keychain)])
        return args, secrets

    require(bool(apple_id and apple_id.strip()), "Apple ID（--apple-id-env）が未設定である")
    require(bool(team_id and team_id.strip()), "Team ID（--team-id-env）が未設定である")
    require(bool(apple_password and apple_password.strip()), "App 用パスワード（--password-env）が未設定である")
    assert apple_id is not None and team_id is not None and apple_password is not None
    secrets.extend([apple_id, apple_password])
    return ["--apple-id", apple_id, "--team-id", team_id, "--password", apple_password], secrets


def notarize_macos_root(
    root: Path,
    *,
    xcrun: str = "xcrun",
    codesign: str = "codesign",
    expected_authority: str = "Developer ID Application:",
    key: Path | None = None,
    key_id: str | None = None,
    issuer: str | None = None,
    keychain_profile: str | None = None,
    keychain: Path | None = None,
    apple_id: str | None = None,
    team_id: str | None = None,
    apple_password: str | None = None,
    staple: bool = False,
    receipt_out: Path | None = None,
) -> dict[str, Any]:
    """署名済みの macOS バイナリを検証し、公証 ZIP を作って xcrun notarytool submit --wait で公証する。"""
    auth_args, secrets = build_notary_auth_args(
        key=key,
        key_id=key_id,
        issuer=issuer,
        keychain_profile=keychain_profile,
        keychain=keychain,
        apple_id=apple_id,
        team_id=team_id,
        apple_password=apple_password,
    )

    if staple:
        require(
            root.suffix.lower() in STAPLE_SUFFIXES,
            "xcrun stapler は .app・.dmg・.pkg のみに適用できる。単体の Mach-O CLI と .dylib は公証レシートと spctl で照合してください",
        )

    notarized_records: list[dict[str, Any]] = []
    with tempfile.TemporaryDirectory(prefix="zumen-notary-") as tmp:
        stage = Path(tmp)
        if root.is_file() and root.suffix.lower() in (".dmg", ".pkg"):
            submission_path = root.resolve()
            notarized_records.append(
                {
                    "container": submission_path.name,
                    "format": root.suffix.lower().lstrip("."),
                    "member": None,
                    "sha256": sha256_hex(submission_path.read_bytes()),
                }
            )
        else:
            manifest = discover_binaries(root, "macos", require_non_empty=True)
            archive_cache: dict[str, dict[str, tuple[bytes, int]]] = {}
            submission_files: dict[str, tuple[bytes, int]] = {}
            for index, entry in enumerate(manifest["entries"]):
                container = entry["container"]
                member = entry["member"]
                container_path = _resolve_container_path(root, container)
                if member is None:
                    data = container_path.read_bytes()
                    mode = (container_path.stat().st_mode & 0o777) or (0o755 if entry["format"] != "macho-dylib" else 0o644)
                    verify_macos_file(
                        container_path,
                        codesign=codesign,
                        expected_authority=expected_authority,
                        check_spctl=False,
                        label=container,
                    )
                    zip_member = f"direct/{container}"
                else:
                    if container not in archive_cache:
                        _, archive_cache[container] = read_archive_entries(container_path)
                    data, mode = archive_cache[container][member]
                    work_dir = stage / f"verify-{index:04d}"
                    work_dir.mkdir()
                    extracted = work_dir / Path(member).name
                    extracted.write_bytes(data)
                    verify_macos_file(
                        extracted,
                        codesign=codesign,
                        expected_authority=expected_authority,
                        check_spctl=False,
                        label=f"{container}:{member}",
                    )
                    zip_member = f"nested/{container}/{member}"

                submission_files[zip_member] = (data, mode)
                notarized_records.append(
                    {
                        "container": container,
                        "format": entry["format"],
                        "member": member,
                        "sha256": sha256_hex(data),
                    }
                )

            submission_path = stage / "zumen-notary-submission.zip"
            write_archive_entries(submission_path, "zip", submission_files)

        cmd = [xcrun, "notarytool", "submit", str(submission_path), "--wait", "--output-format", "json", *auth_args]
        completed = run_tool(cmd, secrets=secrets, timeout=1800)
        try:
            payload = json.loads(completed.stdout)
        except json.JSONDecodeError as exc:
            raise RuntimeError("notarytool の応答を JSON として解釈できない") from exc
        require(isinstance(payload, dict), "notarytool の応答形式が不正")
        status = payload.get("status")
        submission_id = payload.get("id")
        require(
            status == "Accepted" and isinstance(submission_id, str) and bool(submission_id.strip()),
            f"Apple 公証が受理されなかった（status={status!r}, id={submission_id!r}）",
        )

    if staple:
        run_tool([xcrun, "stapler", "staple", str(root)])
        run_tool([xcrun, "stapler", "validate", str(root)])

    notarized_records.sort(key=lambda item: (item["container"], item["member"] or ""))
    receipt = {
        "binaries": notarized_records,
        "platform": "macos",
        "stapled": staple,
        "status": status,
        "submission_id": submission_id,
    }
    if receipt_out is not None:
        receipt_out.parent.mkdir(parents=True, exist_ok=True)
        receipt_out.write_text(
            json.dumps(receipt, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
            encoding="utf-8",
        )
    return receipt


def verify_notary_receipt(receipt_path: Path, verified_entries: Sequence[Mapping[str, Any]]) -> dict[str, Any]:
    """公証レシートの status と全 macOS バイナリの SHA-256 一致を照合する。"""
    require(receipt_path.is_file(), f"公証レシートが見つからない: {receipt_path}")
    receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    require(isinstance(receipt, dict), "公証レシートの形式が不正")
    require(receipt.get("status") == "Accepted", f"公証レシートが Accepted でない: {receipt.get('status')!r}")
    submission_id = receipt.get("submission_id")
    require(isinstance(submission_id, str) and bool(submission_id.strip()), "公証レシートに submission_id がない")
    binaries = receipt.get("binaries")
    require(isinstance(binaries, list) and len(binaries) > 0, "公証レシートにバイナリ一覧がない")

    covered_hashes = {
        item["sha256"]
        for item in binaries
        if isinstance(item, dict) and isinstance(item.get("sha256"), str)
    }
    for entry in verified_entries:
        require(
            entry["sha256"] in covered_hashes,
            f"公証レシートに一致するバイナリ SHA-256 がない: {entry['path']}",
        )
    return {"submission_id": submission_id, "status": "Accepted"}


def verify_macos_root(
    root: Path,
    *,
    codesign: str = "codesign",
    spctl: str = "spctl",
    expected_authority: str = "Developer ID Application:",
    check_spctl: bool = False,
    notary_receipt: Path | None = None,
) -> dict[str, Any]:
    """ルート配下の全 macOS バイナリ（直接・アーカイブ内すべて）の署名と公証を検証する。"""
    manifest = discover_binaries(root, "macos", require_non_empty=True)
    verified: list[dict[str, Any]] = []
    archive_cache: dict[str, dict[str, tuple[bytes, int]]] = {}

    with tempfile.TemporaryDirectory(prefix="zumen-verify-macos-") as tmp:
        stage = Path(tmp)
        for index, entry in enumerate(manifest["entries"]):
            container = entry["container"]
            member = entry["member"]
            container_path = _resolve_container_path(root, container)
            if member is None:
                res = verify_macos_file(
                    container_path,
                    codesign=codesign,
                    spctl=spctl,
                    expected_authority=expected_authority,
                    check_spctl=check_spctl,
                    label=container,
                )
                verified.append({"container": container, "member": None, **res})
            else:
                if container not in archive_cache:
                    _, archive_cache[container] = read_archive_entries(container_path)
                data, mode = archive_cache[container][member]
                work_dir = stage / f"item-{index:04d}"
                work_dir.mkdir()
                extracted = work_dir / Path(member).name
                extracted.write_bytes(data)
                if os.name != "nt":
                    extracted.chmod(mode | 0o600)
                res = verify_macos_file(
                    extracted,
                    codesign=codesign,
                    spctl=spctl,
                    expected_authority=expected_authority,
                    check_spctl=check_spctl,
                    label=f"{container}:{member}",
                )
                verified.append({"container": container, "member": member, **res})

    receipt_info = None
    if notary_receipt is not None:
        receipt_info = verify_notary_receipt(notary_receipt, verified)

    return {
        "notary_receipt": receipt_info,
        "platform": "macos",
        "results": verified,
        "verified_count": len(verified),
    }


def _env_or_none(var_name: str | None) -> str | None:
    if not var_name:
        return None
    return os.environ.get(var_name)


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)

    inv = sub.add_parser("inventory", help="署名対象バイナリ（直接・アーカイブ内）を決定的に列挙して JSON を出力する")
    inv.add_argument("--root", type=Path, required=True, help="検査対象のディレクトリまたはファイル")
    inv.add_argument("--platform", choices=("windows", "macos"), required=True)
    inv.add_argument("--allow-empty", action="store_true", help="対象バイナリが 0 件でも失敗にしない")

    sw = sub.add_parser("sign-windows", help="Windows バイナリへ Authenticode 署名と RFC 3161 時刻印を付与する")
    sw.add_argument("--root", type=Path, required=True)
    sw.add_argument("--signtool", default="signtool")
    sw.add_argument("--timestamp-url", default=DEFAULT_AZURE_TIMESTAMP_URL)
    sw.add_argument("--dlib", type=Path, help="Azure Artifact Signing の Azure.CodeSigning.Dlib.dll")
    sw.add_argument("--dmdf", type=Path, help="Azure Artifact Signing の metadata.json")
    sw.add_argument("--pfx", type=Path, help="PFX 証明書ファイル")
    sw.add_argument("--password-env", default="WINDOWS_SIGN_PFX_PASSWORD", help="PFX パスワードを読む環境変数名")
    sw.add_argument("--thumbprint", help="Windows 証明書ストアのサムプリント（SHA-1/SHA-256 16 進数）")
    sw.add_argument("--machine-store", action="store_true", help="証明書ストアに /sm（ローカルコンピューター）を使う")
    sw.add_argument("--description", default=DEFAULT_DESCRIPTION)
    sw.add_argument("--description-url", default=DEFAULT_DESCRIPTION_URL)
    sw.add_argument("--expected-subject", help="署名直後の検証で期待する証明書サブジェクト部分一致")
    sw.add_argument("--repack", action="store_true", help="アーカイブ内のバイナリを署名し、SBOM と wheel RECORD を更新して再梱包する")
    sw.add_argument("--no-update-sbom", action="store_true", help="隣接する .cdx.json の SHA-256 を更新しない")

    vw = sub.add_parser("verify-windows", help="Windows バイナリ（直接・アーカイブ内）の Authenticode 署名と時刻印を検証する")
    vw.add_argument("--root", type=Path, required=True)
    vw.add_argument("--signtool", default="signtool")
    vw.add_argument("--expected-subject", help="期待する証明書サブジェクト部分一致")

    sm = sub.add_parser("sign-macos", help="macOS バイナリへ Developer ID 署名（Hardened Runtime・時刻印付き）を付与する")
    sm.add_argument("--root", type=Path, required=True)
    sm.add_argument("--identity", help="署名 ID（省略時は環境変数 APPLE_DEVELOPER_ID_APPLICATION）")
    sm.add_argument("--codesign", default="codesign")
    sm.add_argument("--entitlements", type=Path)
    sm.add_argument("--keychain", type=Path)
    sm.add_argument("--expected-authority", default="Developer ID Application:")
    sm.add_argument("--repack", action="store_true", help="アーカイブ内のバイナリを署名し、SBOM と wheel RECORD を更新して再梱包する")
    sm.add_argument("--no-update-sbom", action="store_true", help="隣接する .cdx.json の SHA-256 を更新しない")

    nm = sub.add_parser("notary-macos", help="署名済み macOS バイナリを xcrun notarytool submit --wait で公証する")
    nm.add_argument("--root", type=Path, required=True)
    nm.add_argument("--xcrun", default="xcrun")
    nm.add_argument("--codesign", default="codesign")
    nm.add_argument("--expected-authority", default="Developer ID Application:")
    nm.add_argument("--key", type=Path, help="App Store Connect API 鍵（.p8）")
    nm.add_argument("--key-id-env", default="APPLE_NOTARY_KEY_ID")
    nm.add_argument("--issuer-env", default="APPLE_NOTARY_ISSUER_ID")
    nm.add_argument("--keychain-profile", help="notarytool のキーチェーンプロファイル名")
    nm.add_argument("--keychain", type=Path)
    nm.add_argument("--apple-id-env")
    nm.add_argument("--team-id-env")
    nm.add_argument("--password-env")
    nm.add_argument("--staple", action="store_true", help=".app・.dmg・.pkg へ公証チケットをステープルする")
    nm.add_argument("--receipt-out", type=Path, help="公証レシート JSON の出力先")

    vm = sub.add_parser("verify-macos", help="macOS バイナリ（直接・アーカイブ内）の署名・Hardened Runtime・時刻印・公証を検証する")
    vm.add_argument("--root", type=Path, required=True)
    vm.add_argument("--codesign", default="codesign")
    vm.add_argument("--spctl", default="spctl")
    vm.add_argument("--expected-authority", default="Developer ID Application:")
    vm.add_argument("--spctl-assess", action="store_true", help="Mach-O 実行ファイルへ spctl --assess --type execute も実行する")
    vm.add_argument("--notary-receipt", type=Path, help="notary-macos が生成した公証レシート JSON を照合する")

    return parser


def main(argv: Sequence[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    if args.command == "inventory":
        result = discover_binaries(args.root, args.platform, require_non_empty=not args.allow_empty)
    elif args.command == "sign-windows":
        pfx_password = None
        if args.pfx is not None and args.password_env:
            pfx_password = os.environ.get(args.password_env)
            require(
                bool(pfx_password),
                f"PFX パスワード環境変数 {args.password_env} が未設定または空である（無パスワード PFX の場合は --password-env '' を明示してください）",
            )
        result = sign_windows_root(
            args.root,
            signtool=args.signtool,
            timestamp_url=args.timestamp_url,
            dlib=args.dlib,
            dmdf=args.dmdf,
            pfx=args.pfx,
            pfx_password=pfx_password,
            thumbprint=args.thumbprint,
            machine_store=args.machine_store,
            description=args.description,
            description_url=args.description_url,
            expected_subject=args.expected_subject,
            repack=args.repack,
            update_sbom=not args.no_update_sbom,
        )
    elif args.command == "verify-windows":
        result = verify_windows_root(
            args.root,
            signtool=args.signtool,
            expected_subject=args.expected_subject,
        )
    elif args.command == "sign-macos":
        identity = args.identity or os.environ.get("APPLE_DEVELOPER_ID_APPLICATION", "")
        result = sign_macos_root(
            args.root,
            identity=identity,
            codesign=args.codesign,
            entitlements=args.entitlements,
            keychain=args.keychain,
            expected_authority=args.expected_authority,
            repack=args.repack,
            update_sbom=not args.no_update_sbom,
        )
    elif args.command == "notary-macos":
        use_api_key = args.key is not None
        result = notarize_macos_root(
            args.root,
            xcrun=args.xcrun,
            codesign=args.codesign,
            expected_authority=args.expected_authority,
            key=args.key,
            key_id=_env_or_none(args.key_id_env) if use_api_key else None,
            issuer=_env_or_none(args.issuer_env) if use_api_key else None,
            keychain_profile=args.keychain_profile,
            keychain=args.keychain,
            apple_id=_env_or_none(args.apple_id_env),
            team_id=_env_or_none(args.team_id_env),
            apple_password=_env_or_none(args.password_env),
            staple=args.staple,
            receipt_out=args.receipt_out,
        )
    elif args.command == "verify-macos":
        result = verify_macos_root(
            args.root,
            codesign=args.codesign,
            spctl=args.spctl,
            expected_authority=args.expected_authority,
            check_spctl=args.spctl_assess,
            notary_receipt=args.notary_receipt,
        )
    else:
        raise ValueError(f"未対応のサブコマンド: {args.command}")

    print(json.dumps(result, ensure_ascii=False, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (ValueError, RuntimeError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        raise SystemExit(1) from exc
