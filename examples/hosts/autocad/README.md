# AutoCAD・Civil 3D からの連携例（.NET 8・.NET 10・AutoLISP）

AutoCAD・Civil 3D から、.NET プラグインまたは AutoLISP で公開パッケージの zumen を `process` 形態で呼び出す例です。

## 構成の選び方

| 対象環境 | 推奨する経路 | 例 |
| --- | --- | --- |
| AutoCAD・Civil 3D 2025〜2027（.NET 8・.NET 10） | NuGet `Zumen` の `engine: "process"` + `zumen.exe` | [ZumenAutoCadBridge.cs](ZumenAutoCadBridge.cs) |
| AutoCAD 2024 以前（.NET Framework 4.8） | `System.Diagnostics.Process` から 64 bit の `zumen serve --stdio` | [../dotnet-process/README.md](../dotnet-process/README.md) |
| AutoLISP（Windows 版 AutoCAD） | `WScript.Shell` から `zumen.exe` + `jq.exe` | [zumen_check.lsp](zumen_check.lsp)・[../../tier3/autolisp/cli.lsp](../../tier3/autolisp/cli.lsp) |

## .NET での導入と組み込み

1. プラグインのプロジェクトへ `dotnet add package Zumen` を追加し、`zumen.exe`（[GitHub Release](https://github.com/zumen-jp/zumen/releases)）を配置します。
2. [ZumenAutoCadBridge.cs](ZumenAutoCadBridge.cs) は AutoCAD のマネージド SDK に依存せず、要素数の取得・プロファイルチェック（`check`）・JWW や SXF からの DXF 変換（`convert`）を子プロセスで完結させます。利用側の `[CommandMethod]` から `InspectAndCheck` や `ConvertToDxf` を呼び出します。

## AutoLISP での導入と実機検証

Windows 版 AutoCAD では、`zumen.exe` と `jq.exe` を用意して `zumen_check.lsp` を読み込みます。既存の最小検証スクリプト [../../tier3/autolisp/verify.py](../../tier3/autolisp/verify.py) は AutoCAD 2027（Core Console）で `samples/dwg/zumen-layout-r2000_ascii.dxf` を開き、`examples/tier3/expected.txt` と一致することを確認済みです（[docs/tier3.md](../../../docs/tier3.md#autolisp)）。

## 単体検証と期待値

AutoCAD を起動せずに、[../test_hosts.py](../test_hosts.py) で `ZumenAutoCadBridge.cs` のビルド・実行と `zumen_check.lsp` の括弧バランス・CLI 呼び出し形式を確かめられます。

- `samples/dwg/zumen-layout-r2000_ascii.dxf`（`profiles/mlit-cad/2025-12/profile.json` を指定）: `Format = "dxf"`、`EntityTotal = 2`、チェックの指摘件数が整数で返る（自動検査の指摘有無はチェック結果として確認します）。
- `samples/jww/ezjww-geometry.jww` を `ConvertToDxf` に渡すと、DXF のバイト列（`SECTION`・`EOF` を含む）が返ります。
