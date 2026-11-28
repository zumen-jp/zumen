"""AutoCAD Core Console で examples/hosts/autocad/zumen_check.lsp を実機検証する（#960）。

使い方:
    python examples/hosts/autocad/verify.py target/debug/zumen.exe "C:\\Program Files\\Autodesk\\AutoCAD 2027\\accoreconsole.exe"

自作スクリプト（zumen_check.lsp）と公開サンプル（zumen-layout-r2000_ascii.dxf・ezjww-geometry.jww）
だけを使い、製品の付属ファイルは参照しない。変換後の DXF も Core Console の `AUDIT _N` で確かめる。
"""

from __future__ import annotations

import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

SUMMARY_RE = re.compile(r"^\D*(\d+)\D+(\d+)$")


def decode_console(raw: bytes) -> str:
    if raw.count(b"\0") > len(raw) // 4:
        return raw.decode("utf-16-le", "replace")
    return raw.decode("mbcs" if os.name == "nt" else "utf-8", "replace")


def console_lines(text: str) -> list[str]:
    return [line.rstrip("\r").rpartition("\r")[2].strip() for line in text.split("\n")]


def parse_audit(text: str) -> tuple[int, int] | None:
    lines = console_lines(text)
    try:
        i = lines.index("Z960-AUDIT-BEGIN")
        j = lines.index("Z960-AUDIT-END", i)
    except ValueError:
        return None
    matches = [m for m in (SUMMARY_RE.match(line) for line in lines[i + 1 : j]) if m]
    if not matches:
        return None
    errors, fixed = int(matches[-1][1]), int(matches[-1][2])
    return (errors, fixed) if fixed <= errors else None


def extract_block(text: str, tag: str) -> str:
    _, begin, rem = text.partition(f"\nZ960-{tag}-BEGIN\n")
    body, end, _ = rem.partition(f"Z960-{tag}-END\n")
    if not begin or not end:
        raise SystemExit(f"AutoLISP の {tag} 出力を取得できなかった。")
    return body


def main(cli: str, console: str) -> None:
    here = Path(__file__).resolve().parent
    repo_root = here.parents[2]
    drawing = repo_root / "samples/dwg/zumen-layout-r2000_ascii.dxf"
    jww = repo_root / "samples/jww/ezjww-geometry.jww"
    expected = (repo_root / "examples/tier3/expected.txt").read_text(encoding="utf-8").replace("\r\n", "\n")
    source = (here / "zumen_check.lsp").read_text(encoding="utf-8")
    # 自作の式だけをスクリプトに埋める。製品の信頼するフォルダー設定は変えない。
    forms = "\n".join(line for line in source.splitlines() if line.strip() and not line.lstrip().startswith(";"))

    script = forms + r"""
(princ (strcat "\nZ960-VERSION-BEGIN\n" (getvar "ACADVER") " " (getvar "_VERNUM") "\nZ960-VERSION-END\n"))
(setq obs-inspect (zumen-inspect (getenv "Z960_EXE") (getenv "Z960_DXF")))
(princ (strcat "\nZ960-INSPECT-BEGIN\n" (if obs-inspect obs-inspect "NIL\n") "Z960-INSPECT-END\n"))
(setq obs-space (zumen-inspect (getenv "Z960_EXE") (getenv "Z960_DXF_SPACE")))
(princ (strcat "\nZ960-SPACE-BEGIN\n" (if obs-space obs-space "NIL\n") "Z960-SPACE-END\n"))
(setq obs-missing (zumen-inspect (getenv "Z960_EXE") (getenv "Z960_MISSING")))
(princ (strcat "\nZ960-MISSING-BEGIN\n" (if obs-missing obs-missing "NIL") "\nZ960-MISSING-END\n"))
(setq obs-conv (zumen-convert-dxf (getenv "Z960_EXE") (getenv "Z960_JWW") (getvar "DWGPREFIX")))
(princ (strcat "\nZ960-CONV-BEGIN\n" (if obs-conv obs-conv "NIL") "\nZ960-CONV-END\n"))
_.QUIT _Y
"""

    audit_script = "\n".join(
        [
            '(progn (princ "\\nZ960-OPEN ") (princ (getvar "DWGNAME")) (princ "\\n") (princ))',
            '(progn (princ "\\nZ960-AUDIT-BEGIN\\n") (princ))',
            "_.AUDIT _N",
            '(progn (princ "\\nZ960-AUDIT-END\\n") (princ))',
            "_.QUIT _Y",
            "",
        ]
    )

    cli_path = Path(cli).resolve()
    console_path = Path(console).resolve()
    if not cli_path.is_file():
        raise SystemExit("zumen CLI が見つからない。")
    if not console_path.is_file():
        raise SystemExit("accoreconsole.exe が見つからない。")

    with tempfile.TemporaryDirectory(prefix="zumen-host-autocad-") as directory:
        work = Path(directory)
        sample = work / drawing.name
        shutil.copyfile(drawing, sample)
        spaced_dir = work / "dir with spaces"
        spaced_dir.mkdir()
        sample_space = spaced_dir / drawing.name
        shutil.copyfile(drawing, sample_space)
        jww_copy = work / jww.name
        shutil.copyfile(jww, jww_copy)

        batch = work / "verify.scr"
        batch.write_text(script, encoding="ascii", newline="\n")
        env = dict(
            os.environ,
            Z960_EXE=str(cli_path),
            Z960_DXF=str(sample),
            Z960_DXF_SPACE=str(sample_space),
            Z960_MISSING=str(work / "missing.dxf"),
            Z960_JWW=str(jww_copy),
        )
        run = subprocess.run(
            [str(console_path), "/i", str(sample), "/s", str(batch)],
            cwd=work,
            env=env,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            timeout=90,
            check=True,
        )
        text = decode_console(run.stdout).replace("\r\n", "\n")
        version = extract_block(text, "VERSION").strip()
        observed = extract_block(text, "INSPECT")
        observed_space = extract_block(text, "SPACE")
        observed_missing = extract_block(text, "MISSING").strip()
        observed_conv = extract_block(text, "CONV").strip()

        if observed != expected:
            raise SystemExit(f"zumen-inspect 不一致: {observed!r} != {expected!r}")
        if observed_space != expected:
            raise SystemExit(f"空白入りパスでの zumen-inspect 不一致: {observed_space!r} != {expected!r}")
        if observed_missing != "NIL":
            raise SystemExit(f"存在しない図面で nil が返らなかった: {observed_missing!r}")
        if observed_conv != "converted.dxf":
            raise SystemExit(f"zumen-convert-dxf 不一致: {observed_conv!r}")

        blob_path = work / "0.file"
        if not blob_path.is_file():
            raise SystemExit("zumen-convert-dxf の出力 blob (0.file) が生成されなかった。")
        converted_bytes = blob_path.read_bytes()
        if b"SECTION" not in converted_bytes or b"EOF" not in converted_bytes:
            raise SystemExit("変換後の DXF 出力が不正。")
        converted_sha = hashlib.sha256(converted_bytes).hexdigest()

        # 変換後の DXF をそのまま Core Console で開き、AUDIT _N が 0/0 であることを確認する。
        audit_dir = work / "audit"
        audit_dir.mkdir()
        converted_dxf = audit_dir / "converted.dxf"
        converted_dxf.write_bytes(converted_bytes)
        audit_scr = audit_dir / "audit.scr"
        audit_scr.write_text(audit_script, encoding="ascii", newline="\n")
        audit_run = subprocess.run(
            [str(console_path), "/i", str(converted_dxf), "/s", str(audit_scr)],
            cwd=audit_dir,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            timeout=90,
            check=True,
        )
        audit_text = decode_console(audit_run.stdout).replace("\r\n", "\n")
        counts = parse_audit(audit_text)
        if counts != (0, 0):
            raise SystemExit(f"変換後 DXF の AUDIT 結果が 0/0 でない: {counts}")

    print(f"version={version}")
    print(f"inspect={observed.strip().replace(chr(10), ', ')}")
    print(f"inspect_spaced=ok")
    print(f"inspect_missing=nil")
    print(f"convert_doc={observed_conv}")
    print(f"convert_bytes={len(converted_bytes)}")
    print(f"convert_sha256={converted_sha}")
    print(f"convert_audit={counts[0]}/{counts[1]}")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("verify.py <zumen.exe> <accoreconsole.exe>")
    main(sys.argv[1], sys.argv[2])
