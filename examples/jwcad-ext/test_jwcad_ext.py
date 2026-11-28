"""Jw_cad 外部変形補助スクリプト（examples/jwcad-ext）の自動テスト。

合成の JWC_TEMP.TXT（Shift_JIS / CP932・CRLF）を入力として `jwcad-zumen.ps1` と
ローカルの `zumen` CLI を実際に動かし、次を検証する。

1. `selection-to-dxf` モード:
   - CP932 の日本語文字・座標・線分・円・円弧・点・コメント行・未対応行を処理できること
   - 出力の JWC_TEMP.TXT が CP932 + CRLF であり、期待出力と完全一致すること
   - 出力された DXF を `zumen` CLI で再読し、6 要素と日本語文字 `"主構造ライン"` が往復すること
2. `check-file` モード（公開 JWW サンプル + mlit-cad プロファイル）:
   - `samples/jww/ezjww-geometry.jww` を開き、`profiles/mlit-cad/2025-12/profile.json` で
     プロファイルチェックした注記が CP932 + CRLF で JWC_TEMP.TXT に返ること
3. `check-file -ImportGeometry` モード（公開 DXF サンプル）:
   - `samples/dwg/zumen-layout-r2000_ascii.dxf` の折れ線 4 辺と円 1 件が
     Jw_cad 外部変形記法で JWC_TEMP.TXT に出力され、期待出力と完全一致すること

使い方:
  python examples/jwcad-ext/test_jwcad_ext.py target/debug/zumen.exe
"""

from __future__ import annotations

import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parents[1]
PS_SCRIPT = HERE / "jwcad-zumen.ps1"
FIXTURES = HERE / "fixtures"


def find_powershell() -> str:
    for candidate in ("pwsh", "powershell"):
        found = shutil.which(candidate)
        if found:
            return found
    raise RuntimeError("pwsh または powershell が見つからない")


def write_cp932_crlf(path: Path, text_utf8: str) -> None:
    normalized = text_utf8.replace("\r\n", "\n").replace("\n", "\r\n")
    path.write_bytes(normalized.encode("cp932"))


def read_cp932_strict(path: Path) -> tuple[bytes, str]:
    raw = path.read_bytes()
    if b"\n" in raw and b"\r\n" not in raw:
        raise AssertionError(f"{path} の改行が CRLF でない")
    # 単独の LF が混ざっていないことも確認する
    if b"\n" in raw.replace(b"\r\n", b""):
        raise AssertionError(f"{path} に LF 単独の改行が混在している")
    text = raw.decode("cp932")
    return raw, text.replace("\r\n", "\n")


def run_ps(shell: str, args: list[str]) -> None:
    cmd = [shell, "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", str(PS_SCRIPT), *args]
    res = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=60)
    if res.returncode != 0:
        raise AssertionError(
            f"jwcad-zumen.ps1 が失敗した (exit={res.returncode})\nstdout:\n{res.stdout}\nstderr:\n{res.stderr}"
        )


def test_selection_to_dxf(shell: str, cli: Path) -> None:
    input_utf8 = (FIXTURES / "input_selection_utf8.txt").read_text(encoding="utf-8")
    expected_utf8 = (FIXTURES / "expected_selection_utf8.txt").read_text(encoding="utf-8").replace("\r\n", "\n")

    with tempfile.TemporaryDirectory(prefix="zumen-jwcad-sel-") as tmp:
        work = Path(tmp)
        temp_txt = work / "JWC_TEMP.TXT"
        out_dxf = work / "selection.dxf"
        write_cp932_crlf(temp_txt, input_utf8)

        run_ps(
            shell,
            [
                "-Mode", "selection-to-dxf",
                "-Cli", str(cli),
                "-TempFile", str(temp_txt),
                "-OutDxf", str(out_dxf),
            ],
        )

        _, actual_text = read_cp932_strict(temp_txt)
        if actual_text != expected_utf8:
            raise AssertionError(
                f"selection-to-dxf の JWC_TEMP.TXT が期待と一致しない\n--- 期待 ---\n{expected_utf8}\n--- 実際 ---\n{actual_text}"
            )

        if not out_dxf.is_file() or out_dxf.stat().st_size == 0:
            raise AssertionError("出力 DXF ファイルが生成されていない")

        # 出力 DXF を zumen CLI で読み直し、6 要素と日本語文字を確認する
        reopened = subprocess.run(
            [str(cli), "entities", str(out_dxf), "--fields", '["kind","geometry"]'],
            capture_output=True,
            timeout=30,
            check=True,
        )
        payload = json.loads(reopened.stdout.decode("utf-8"))
        total = payload["result"]["total"]
        if total != 6:
            raise AssertionError(f"再読 DXF の要素数が 6 でない: {total}")
        shapes = [item["geometry"]["shape"] for item in payload["result"]["items"]]
        expected_shapes = ["line", "line", "circle", "arc", "point", "text"]
        if shapes != expected_shapes:
            raise AssertionError(f"再読 DXF の図形並びが期待と異なる: {shapes} != {expected_shapes}")
        text_item = payload["result"]["items"][-1]["geometry"]
        if text_item["content"] != "主構造ライン":
            raise AssertionError(f"CP932 日本語文字が往復していない: {text_item['content']!r}")
        if abs(text_item["height"] - 3.0) > 1e-6:
            raise AssertionError(f"cn3 の文字高が 3.0 でない: {text_item['height']}")


def test_check_file_jww_with_profile(shell: str, cli: Path) -> None:
    jww_sample = REPO_ROOT / "samples/jww/ezjww-geometry.jww"
    profile_json = REPO_ROOT / "profiles/mlit-cad/2025-12/profile.json"
    with tempfile.TemporaryDirectory(prefix="zumen-jwcad-chk-") as tmp:
        work = Path(tmp)
        temp_txt = work / "JWC_TEMP.TXT"
        write_cp932_crlf(temp_txt, "hq\nhp1 25 40\n")

        run_ps(
            shell,
            [
                "-Mode", "check-file",
                "-Cli", str(cli),
                "-TempFile", str(temp_txt),
                "-TargetFile", str(jww_sample),
                "-Profile", str(profile_json),
            ],
        )

        _, actual_text = read_cp932_strict(temp_txt)
        lines = actual_text.strip().splitlines()
        if lines[0] != "hq":
            raise AssertionError(f"先頭行が hq でない: {lines[0]!r}")
        if not lines[1].startswith("h#zumen: ezjww-geometry.jww (jww) 要素 9 件 / 指摘 "):
            raise AssertionError(f"ステータス行が期待と異なる: {lines[1]!r}")
        note = lines[-1]
        if not note.startswith('ch 25 40 1 0 "zumen: file=ezjww-geometry.jww format=jww entities=9 findings='):
            raise AssertionError(f"注記行が期待と異なる: {note!r}")


def test_import_geometry_dxf(shell: str, cli: Path) -> None:
    dxf_sample = REPO_ROOT / "samples/dwg/zumen-layout-r2000_ascii.dxf"
    expected_utf8 = (FIXTURES / "expected_import_dxf_utf8.txt").read_text(encoding="utf-8").replace("\r\n", "\n")

    with tempfile.TemporaryDirectory(prefix="zumen-jwcad-imp-") as tmp:
        work = Path(tmp)
        temp_txt = work / "JWC_TEMP.TXT"
        write_cp932_crlf(temp_txt, "hq\nhp1 10 80\n")

        run_ps(
            shell,
            [
                "-Mode", "check-file",
                "-Cli", str(cli),
                "-TempFile", str(temp_txt),
                "-TargetFile", str(dxf_sample),
                "-ImportGeometry",
            ],
        )

        _, actual_text = read_cp932_strict(temp_txt)
        if actual_text != expected_utf8:
            raise AssertionError(
                f"ImportGeometry の JWC_TEMP.TXT が期待と一致しない\n--- 期待 ---\n{expected_utf8}\n--- 実際 ---\n{actual_text}"
            )


def main(argv: list[str]) -> int:
    if len(argv) != 1:
        raise SystemExit("使い方: python examples/jwcad-ext/test_jwcad_ext.py <zumen CLI のパス>")
    cli = Path(argv[0]).resolve()
    if not cli.is_file():
        raise SystemExit(f"zumen CLI が見つからない: {cli}")

    shell = find_powershell()
    test_selection_to_dxf(shell, cli)
    print("PASS: selection-to-dxf (CP932 + CRLF + DXF 往復 6 要素 + 未対応行カウント)")
    test_check_file_jww_with_profile(shell, cli)
    print("PASS: check-file (ezjww-geometry.jww + mlit-cad 2025-12 プロファイルチェック)")
    test_import_geometry_dxf(shell, cli)
    print("PASS: check-file -ImportGeometry (zumen-layout-r2000_ascii.dxf -> JWC_TEMP.TXT 幾何出力)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
