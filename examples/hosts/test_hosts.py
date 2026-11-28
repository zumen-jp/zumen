"""ホストアプリ連携例（examples/hosts/）の構文検査・実実行・期待値照合スクリプト。

ローカルの `zumen` CLI と C ABI ライブラリ（`zumen_abi1.dll` 等）を使って、
手元で実行可能な連携例を実際に動かし、期待値と照合する。

使い方:
  python examples/hosts/test_hosts.py target/debug/zumen.exe target/debug/zumen_abi1.dll
"""

from __future__ import annotations

import json
import os
from pathlib import Path
import py_compile
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parents[1]
SAMPLE_DXF = REPO_ROOT / "samples/dwg/zumen-layout-r2000_ascii.dxf"
SAMPLE_JWW = REPO_ROOT / "samples/jww/ezjww-geometry.jww"
SAMPLE_IFC = REPO_ROOT / "samples/ifc/text2bim/sample_model.ifc"
PROFILE_MLIT = REPO_ROOT / "profiles/mlit-cad/2025-12/profile.json"
EXPECTED_TIER3 = (REPO_ROOT / "examples/tier3/expected.txt").read_text(encoding="utf-8").replace("\r\n", "\n")


def run_checked(cmd: list[str], *, env: dict[str, str] | None = None, cwd: Path | None = None, timeout: int = 120) -> str:
    res = subprocess.run(
        cmd,
        env=env,
        cwd=cwd,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        timeout=timeout,
    )
    if res.returncode != 0:
        raise AssertionError(
            f"コマンドが失敗した (exit={res.returncode}): {cmd}\nstdout:\n{res.stdout}\nstderr:\n{res.stderr}"
        )
    return res.stdout.replace("\r\n", "\n")


def check_syntax() -> None:
    # Python 構文チェック
    py_files = sorted(HERE.rglob("*.py")) + sorted((REPO_ROOT / "examples/jwcad-ext").rglob("*.py"))
    for path in py_files:
        py_compile.compile(str(path), doraise=True)
    print(f"PASS: Python py_compile ({len(py_files)} files)")

    # Node.js 構文チェック
    mjs_files = sorted((HERE / "web").glob("*.mjs"))
    for path in mjs_files:
        run_checked(["node", "--check", str(path)])
    print(f"PASS: Node.js --check ({len(mjs_files)} files)")

    # AutoLISP 括弧バランス・主要定義チェック
    lsp_path = HERE / "autocad/zumen_check.lsp"
    lsp_text = lsp_path.read_text(encoding="utf-8")
    depth = 0
    in_string = False
    escaped = False
    for line in lsp_text.splitlines():
        for ch in line:
            if not in_string and ch == ";":
                break
            if escaped:
                escaped = False
                continue
            if ch == "\\" and in_string:
                escaped = True
                continue
            if ch == '"':
                in_string = not in_string
                continue
            if not in_string:
                if ch == "(":
                    depth += 1
                elif ch == ")":
                    depth -= 1
                    if depth < 0:
                        raise AssertionError(f"{lsp_path} で閉じ括弧が多すぎる")
    if in_string or depth != 0:
        raise AssertionError(f"{lsp_path} の括弧または文字列が閉じていない (depth={depth}, in_string={in_string})")
    for sym in ("zumen-inspect", "zumen-convert-dxf"):
        if sym not in lsp_text:
            raise AssertionError(f"{lsp_path} に {sym} がない")
    print("PASS: AutoLISP 括弧・定義チェック (zumen_check.lsp)")

    # VBA ASCII 専用・engine="process" 契約チェック
    vba_path = HERE / "excel/ZumenExcelProcess.bas"
    vba_raw = vba_path.read_bytes()
    try:
        vba_text = vba_raw.decode("ascii")
    except UnicodeDecodeError as exc:
        raise AssertionError(f"{vba_path} に非 ASCII 文字が含まれている: {exc}") from exc
    for token in ('""engine"":""process""', "ZumenInspectDrawingProcess", "ZumenWriteSummaryToActiveSheet"):
        if token not in vba_text:
            raise AssertionError(f"{vba_path} に {token} がない")
    print("PASS: VBA ASCII・契約チェック (ZumenExcelProcess.bas)")

    # PowerShell AST 構文チェック
    shell = shutil.which("pwsh") or shutil.which("powershell")
    if shell:
        ps_file = REPO_ROOT / "examples/jwcad-ext/jwcad-zumen.ps1"
        expr = (
            "$errs = $null; "
            f"[System.Management.Automation.Language.Parser]::ParseFile('{ps_file}', [ref]$null, [ref]$errs) | Out-Null; "
            "if ($errs -and $errs.Count -gt 0) { $errs | ForEach-Object { Write-Error $_.Message }; exit 1 }"
        )
        run_checked([shell, "-NoProfile", "-Command", expr])
        print("PASS: PowerShell AST 構文チェック (jwcad-zumen.ps1)")

    # SketchUp Ruby 構文チェック（ruby がある場合は ruby -c、ない場合は構造検査）
    rb_path = HERE / "sketchup/zumen_stdio.rb"
    ruby = shutil.which("ruby")
    if ruby:
        run_checked([ruby, "-c", str(rb_path)])
        print("PASS: Ruby -c 構文チェック (zumen_stdio.rb)")
    else:
        rb_text = rb_path.read_text(encoding="utf-8")
        for token in ('"serve", "--stdio"', "ZumenSketchUpExample", "import_into_sketchup"):
            if token not in rb_text:
                raise AssertionError(f"{rb_path} に {token} がない")
        print("INFO: ruby 未導入のため構造チェックのみ実施 (zumen_stdio.rb)")


def test_python_examples(cli: Path, library: Path) -> None:
    # 1. Python stdio モード
    out_stdio = run_checked([sys.executable, str(HERE / "python/inspect_process.py"), "--cli", str(cli), str(SAMPLE_DXF)])
    if out_stdio != EXPECTED_TIER3:
        raise AssertionError(f"python stdio 出力不一致:\n{out_stdio!r} != {EXPECTED_TIER3!r}")
    print("PASS: Python stdio 形態 (inspect_process.py --mode stdio)")

    # 2. Python パッケージ engine="process" モード（リポジトリの bindings/python + C ABI DLL を使用）
    env = dict(os.environ)
    py_bind = str(REPO_ROOT / "bindings/python")
    env["PYTHONPATH"] = py_bind + (os.pathsep + env["PYTHONPATH"] if env.get("PYTHONPATH") else "")
    out_pkg = run_checked(
        [
            sys.executable,
            str(HERE / "python/inspect_process.py"),
            "--mode", "package",
            "--cli", str(cli),
            "--library", str(library),
            str(SAMPLE_DXF),
        ],
        env=env,
    )
    if out_pkg != EXPECTED_TIER3:
        raise AssertionError(f"python package process 出力不一致:\n{out_pkg!r} != {EXPECTED_TIER3!r}")
    print("PASS: Python package engine='process' 形態 (inspect_process.py --mode package)")

    # 3. Blender 連携例
    out_blender = run_checked([sys.executable, str(HERE / "blender/import_drawing.py"), "--cli", str(cli), str(SAMPLE_DXF)])
    expected_blender = "format dxf\nentities 2\nvertices 38\nedges 36\n"
    if out_blender != expected_blender:
        raise AssertionError(f"blender 出力不一致:\n{out_blender!r} != {expected_blender!r}")
    print("PASS: Blender process 形態 (import_drawing.py)")

    # 4. Rhino / Grasshopper Python 連携例
    out_rhino = run_checked(
        [sys.executable, str(HERE / "rhino-grasshopper/gh_zumen_process.py"), "--cli", str(cli), str(SAMPLE_DXF)]
    )
    expected_rhino = "format dxf\nentities 2\nlines 4\ncircles 1\n"
    if out_rhino != expected_rhino:
        raise AssertionError(f"rhino-grasshopper 出力不一致:\n{out_rhino!r} != {expected_rhino!r}")
    print("PASS: Rhino / Grasshopper Python process 形態 (gh_zumen_process.py)")

    # 5. QGIS 連携例（合成 SIMA -> GeoJSON）
    sima_sample = (
        "G00,01,テスト測量,\r\n"
        "A00,\r\n"
        "A01,1,P1,100.000,200.000,10.000,\r\n"
        "A01,2,P2,110.000,200.000,10.000,\r\n"
        "A01,3,P3,110.000,210.000,10.000,\r\n"
        "A99,\r\n"
        "D00,10,区画1,1,\r\n"
        "B01,1,P1,\r\n"
        "B01,2,P2,\r\n"
        "B01,3,P3,\r\n"
        "D99,\r\n"
    )
    with tempfile.TemporaryDirectory(prefix="zumen-qgis-test-") as tmp:
        sim_path = Path(tmp) / "survey.sim"
        out_geojson = Path(tmp) / "survey.geojson"
        sim_path.write_bytes(sima_sample.encode("cp932"))
        out_qgis = run_checked(
            [sys.executable, str(HERE / "qgis/load_geojson.py"), "--cli", str(cli), "--out", str(out_geojson), str(sim_path)]
        )
        geo = json.loads(out_geojson.read_text(encoding="utf-8"))
        if geo.get("type") != "FeatureCollection" or len(geo.get("features", [])) < 1:
            raise AssertionError(f"QGIS 変換後の GeoJSON が不正: {geo}")
        expected_qgis = f"format sima\nfeatures {len(geo['features'])}\n"
        if out_qgis != expected_qgis:
            raise AssertionError(f"QGIS 出力不一致:\n{out_qgis!r} != {expected_qgis!r}")
        print(f"PASS: QGIS process 形態 + GeoJSON 変換 (load_geojson.py, features={len(geo['features'])})")


def test_web_and_autolisp_and_vba_contract(cli: Path, library: Path) -> None:
    # 1. Node.js openProcess（Web / Next.js サーバー側）
    out_node = run_checked(["node", str(HERE / "web/node-process-check.mjs"), str(cli), str(SAMPLE_DXF)])
    if out_node != EXPECTED_TIER3:
        raise AssertionError(f"Node.js openProcess 出力不一致:\n{out_node!r} != {EXPECTED_TIER3!r}")
    print("PASS: Web / Next.js Node.js openProcess (node-process-check.mjs)")

    # 2. SketchUp Ruby 実行（ruby が導入されている環境のみ）
    ruby = shutil.which("ruby")
    if ruby:
        out_rb = run_checked([ruby, str(HERE / "sketchup/zumen_stdio.rb"), str(cli), str(SAMPLE_DXF)])
        if out_rb != EXPECTED_TIER3:
            raise AssertionError(f"Ruby zumen_stdio.rb 出力不一致:\n{out_rb!r} != {EXPECTED_TIER3!r}")
        print("PASS: SketchUp Ruby stdio 形態 (zumen_stdio.rb)")

    # 3. AutoLISP が呼ぶ CLI コマンドと jq フィルターの照合
    open_json = run_checked([str(cli), "open", str(SAMPLE_DXF)])
    ent_json = run_checked([str(cli), "entities", str(SAMPLE_DXF), "--limit", "1"])
    jq = shutil.which("jq")
    if jq:
        fmt = subprocess.run([jq, "-er", ".result.format"], input=open_json, capture_output=True, text=True, check=True).stdout.strip()
        total = subprocess.run([jq, "-er", ".result.total"], input=ent_json, capture_output=True, text=True, check=True).stdout.strip()
    else:
        fmt = json.loads(open_json)["result"]["format"]
        total = str(json.loads(ent_json)["result"]["total"])
    observed_lsp = f"format {fmt}\nentities {total}\n"
    if observed_lsp != EXPECTED_TIER3:
        raise AssertionError(f"AutoLISP CLI コマンド結果不一致: {observed_lsp!r}")
    with tempfile.TemporaryDirectory(prefix="zumen-lsp-conv-") as tmp:
        conv_json = run_checked([str(cli), "convert", str(SAMPLE_JWW), "--format", "dxf", "--to", "converted.dxf", "--blobs", tmp])
        conv = json.loads(conv_json)
        if conv["result"]["doc"] != "converted.dxf" or not list(Path(tmp).glob("*.file")):
            raise AssertionError(f"AutoLISP convert コマンド結果が不正: {conv}")
    print("PASS: AutoLISP CLI 呼び出し・jq フィルター・DXF 変換照合")

    # 4. VBA7 の OpenSession JSON（engine="process"）契約を C ABI DLL で直接検証
    sys.path.insert(0, str(REPO_ROOT / "bindings/python"))
    try:
        from zumen import load as load_native  # type: ignore[import-not-found]
    finally:
        sys.path.pop(0)
    core = load_native(str(library))
    opts_json = json.dumps({"v": 1, "engine": "process", "process_path": str(cli)})
    with core.open(opts_json) as session:
        session.push(SAMPLE_DXF.name, SAMPLE_DXF.read_bytes())
        opened = json.loads(session.call_bytes(json.dumps({"v": 1, "op": "open", "input": SAMPLE_DXF.name, "time_limit_ms": 30000})))
        entities = json.loads(session.call_bytes(json.dumps({"v": 1, "op": "entities", "doc": SAMPLE_DXF.name, "limit": 1, "time_limit_ms": 30000})))
        if opened["result"]["format"] != "dxf" or entities["result"]["total"] != 2:
            raise AssertionError(f"VBA7 契約呼び出し結果不一致: {opened}, {entities}")
    print("PASS: Excel VBA7 engine='process' C ABI 契約検証")


def test_dotnet_examples(cli: Path, library: Path) -> None:
    dotnet = shutil.which("dotnet")
    if not dotnet:
        print("INFO: dotnet 未導入のため .NET 実行検証を省略")
        return

    # 1. 外部依存なしの dotnet-process プロジェクトを実行
    out_dxf = run_checked(
        [dotnet, "run", "--project", str(HERE / "dotnet-process"), "--", str(cli), str(SAMPLE_DXF)],
        cwd=REPO_ROOT,
    )
    if out_dxf != EXPECTED_TIER3:
        raise AssertionError(f"dotnet-process DXF 出力不一致:\n{out_dxf!r} != {EXPECTED_TIER3!r}")
    out_ifc = run_checked(
        [dotnet, "run", "--project", str(HERE / "dotnet-process"), "--", str(cli), str(SAMPLE_IFC)],
        cwd=REPO_ROOT,
    )
    if not out_ifc.startswith("format ifc\nschema "):
        raise AssertionError(f"dotnet-process IFC 出力不正:\n{out_ifc!r}")
    print("PASS: .NET dotnet-process ビルド・実行 (DXF & IFC)")

    # 2. Revit・AutoCAD・Rhino・Excel・Unity の全 C# ブリッジを一時プロジェクトでビルド・実実行
    zumen_csproj = (REPO_ROOT / "bindings/dotnet/Zumen/Zumen.csproj").resolve()
    bridges = [
        HERE / "revit/ZumenRevitBridge.cs",
        HERE / "autocad/ZumenAutoCadBridge.cs",
        HERE / "rhino-grasshopper/ZumenRhinoBridge.cs",
        HERE / "excel/ZumenExcelBridge.cs",
        HERE / "unity/ZumenUnityBridge.cs",
    ]
    with tempfile.TemporaryDirectory(prefix="zumen-dotnet-bridges-") as tmp:
        work = Path(tmp)
        for src in bridges:
            shutil.copyfile(src, work / src.name)
        (work / "BridgeTest.csproj").write_text(
            f"""<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>enable</Nullable>
    <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
  </PropertyGroup>
  <ItemGroup>
    <ProjectReference Include="{zumen_csproj}" />
  </ItemGroup>
</Project>
""",
            encoding="utf-8",
        )
        (work / "Program.cs").write_text(
            """using System;
using System.Text;
using ZumenHostExamples.AutoCad;
using ZumenHostExamples.Excel;
using ZumenHostExamples.Revit;
using ZumenHostExamples.Rhino;
using ZumenHostExamples.Unity;

var cli = args[0];
var dll = args[1];
var dxf = args[2];
var jww = args[3];
var ifc = args[4];
var profile = args[5];

var revit = new ZumenRevitBridge(cli, dll);
var rDraw = revit.InspectDrawing(dxf);
if (rDraw.Format != "dxf" || rDraw.EntityTotal != 2) throw new Exception($"Revit DXF mismatch: {rDraw}");
var rIfc = revit.InspectIfc(ifc);
if (rIfc.Format != "ifc" || string.IsNullOrEmpty(rIfc.Schema)) throw new Exception($"Revit IFC mismatch: {rIfc}");

var acad = new ZumenAutoCadBridge(cli, dll);
var aCheck = acad.InspectAndCheck(dxf, profile);
if (aCheck.Format != "dxf" || aCheck.EntityTotal != 2) throw new Exception($"AutoCAD check mismatch: {aCheck}");
var convertedDxf = Encoding.UTF8.GetString(acad.ConvertToDxf(jww));
if (!convertedDxf.Contains("SECTION") || !convertedDxf.Contains("EOF")) throw new Exception("AutoCAD JWW->DXF invalid");

var rhino = new ZumenRhinoBridge(cli, dll);
var rhSum = rhino.InspectDrawing(dxf);
if (rhSum.Format != "dxf" || rhSum.EntityTotal != 2 || rhSum.LayerCount < 1) throw new Exception($"Rhino mismatch: {rhSum}");

var excel = new ZumenExcelBridge(cli, dll);
var tsv = excel.ExportLayersTsv(dxf);
if (!tsv.Contains("file\\tformat\\tentities\\tlayer_id\\tlayer_name") || !tsv.Contains("\\tdxf\\t2\\t"))
    throw new Exception($"Excel TSV mismatch: {tsv}");

var unity = new ZumenUnityBridge(cli);
var scene = unity.LoadSceneBlob(dxf);
if (scene.Format != "dxf" || scene.EntityTotal != 2 || !ZumenUnityBridge.HasValidSceneMagic(scene.SceneBlob))
    throw new Exception($"Unity scene mismatch: {scene.Format}/{scene.EntityTotal}/{scene.SceneBlob.Length}");

Console.WriteLine($"OK revit={rIfc.Schema} acadFindings={aCheck.FindingTotal} rhinoLayers={rhSum.LayerCount} unityBlob={scene.SceneBlob.Length}");
""",
            encoding="utf-8",
        )
        out = run_checked(
            [
                dotnet,
                "run",
                "--project", str(work / "BridgeTest.csproj"),
                "--",
                str(cli),
                str(library),
                str(SAMPLE_DXF),
                str(SAMPLE_JWW),
                str(SAMPLE_IFC),
                str(PROFILE_MLIT),
            ],
            cwd=work,
            timeout=180,
        )
        if not out.startswith("OK "):
            raise AssertionError(f".NET ブリッジ検証出力不正: {out!r}")
        print(f"PASS: .NET ホスト 5 ブリッジ（Revit・AutoCAD・Rhino・Excel・Unity）ビルド・実実行 ({out.strip()})")


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        raise SystemExit("使い方: python examples/hosts/test_hosts.py <zumen CLI> <zumen_abi1 ライブラリ>")
    cli = Path(argv[0]).resolve()
    library = Path(argv[1]).resolve()
    if not cli.is_file():
        raise SystemExit(f"zumen CLI が見つからない: {cli}")
    if not library.is_file():
        raise SystemExit(f"zumen_abi1 ライブラリが見つからない: {library}")

    check_syntax()
    test_python_examples(cli, library)
    test_web_and_autolisp_and_vba_contract(cli, library)
    test_dotnet_examples(cli, library)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
