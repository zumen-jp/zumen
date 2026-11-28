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

Windows 版 AutoCAD では、`zumen.exe` と `jq.exe` を用意して [zumen_check.lsp](zumen_check.lsp) を読み込みます。`zumen_check.lsp` は Windows の引数解釈規則（`CommandLineToArgvW`）に沿って引数を引用符で囲むため、空白を含むパスや `(getvar "DWGPREFIX")` のような末尾に `\` を持つフォルダーも安全に渡せます。すべての呼び出しで `--budget`（`input_bytes: 67108864`・`decoded_bytes: 268435456`）と `--time_limit_ms 30000` を明示します。

AutoCAD Core Console（`accoreconsole.exe`）がある環境では、[verify.py](verify.py) で `zumen_check.lsp` の実機検証を再現できます（最小検証の [../../tier3/autolisp/verify.py](../../tier3/autolisp/verify.py) は [docs/tier3.md](../../../docs/tier3.md#autolisp) を参照）。

```powershell
cargo build -p zumen-cli --locked
python examples/hosts/autocad/verify.py target/debug/zumen.exe "C:\Program Files\Autodesk\AutoCAD 2027\accoreconsole.exe"
```

AutoCAD 2027 Core Console（`26.0 X.118.0.0 (UNICODE)`）での検証結果（#960）は次のとおりです。

- `zumen-inspect`（`samples/dwg/zumen-layout-r2000_ascii.dxf`、通常パスおよび空白を含むパス）: `format dxf`・`entities 2` が返り、[../../tier3/expected.txt](../../tier3/expected.txt) と一致しました。
- `zumen-inspect`（存在しないパス）: 異常終了せず `nil` を返しました。
- `zumen-convert-dxf`（`samples/jww/ezjww-geometry.jww`、出力先に `(getvar "DWGPREFIX")` を指定）: `converted.dxf`（35,131 バイト、SHA-256 `4e3f708ad0df447146289e1f9a2304b27663c52d415e66aa39df27fa68ce370a`）を生成し、出力した DXF を AutoCAD 2027 Core Console で開き直した `_.AUDIT _N` は誤り 0 件・修復 0 件でした。

## 単体検証と期待値

AutoCAD を起動せずに、[../test_hosts.py](../test_hosts.py) で `ZumenAutoCadBridge.cs` のビルド・実行と `zumen_check.lsp` の括弧バランス・CLI 呼び出し形式を確かめられます。

- `samples/dwg/zumen-layout-r2000_ascii.dxf`（`profiles/mlit-cad/2025-12/profile.json` を指定）: `Format = "dxf"`、`EntityTotal = 2`、チェックの指摘件数が整数で返る（自動検査の指摘有無はチェック結果として確認します）。
- `samples/jww/ezjww-geometry.jww` を `ConvertToDxf` に渡すと、DXF のバイト列（`SECTION`・`EOF` を含む）が返ります。
