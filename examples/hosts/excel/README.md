# Excel からの連携例（VBA7・.NET）

Windows の Excel（Microsoft 365・Office LTSC 2024、64 bit）から、VBA7 または .NET で `engine: "process"` を指定し、Excel 本体から分離した子プロセスで図面を読む例です。

## 1. VBA7（64 bit Excel）

### 導入

1. [GitHub Release](https://github.com/zumen-jp/zumen/releases) から `zumen-vba-<バージョン>-win-x64.zip` と Windows x64 版の `zumen.exe` を取得し、利用者が管理する同じフォルダーに展開します。
2. 展開先フォルダーを `PATH` に含めた PowerShell から Excel を起動します（[bindings/vba/README.md](../../../bindings/vba/README.md#導入)）。
3. VBE の「ファイル」→「ファイルのインポート」で、ZIP 同梱の 6 ファイル（`ZumenNative.bas`・`ZumenRuntime.bas`・`ZumenSession.cls`・`ZumenScene.cls`・`ZumenScene3DLayout.bas`・`ZumenScene3D.cls`）に加えて [ZumenExcelProcess.bas](ZumenExcelProcess.bas) を取り込みます。文字化けを防ぐため、コードは ASCII のみで記述しています。

### 実行と期待値

VBE のイミディエイトウィンドウから次を実行します。

```vb
ZumenExcelProcess.ZumenWriteSummaryToActiveSheet "C:\tools\zumen\zumen.exe", "C:\work\zumen-layout-r2000_ascii.dxf"
```

アクティブシートの `B1` に `0`（`ZM_OK`）、`B2` に `"format":"dxf"` を含む `open` の応答 JSON、`B3` に `"total":2` を含む `entities` の応答 JSON が書き出されます。

- 32 bit の Excel や DLL を置けない環境では、同じ PC で 64 bit の `zumen serve --http` を起動するか、PowerShell 経由で `zumen` CLI を呼び出します（[examples/tier3/powershell/http.ps1](../../tier3/powershell/http.ps1)）。
- 64 bit Excel 実機での VBE コンパイルと全適合手順の検証結果は [bindings/vba/README.md](../../../bindings/vba/README.md#実機の検証結果) にあります。

## 2. .NET 64 bit（アドイン・集計ツール）

NuGet の `Zumen` パッケージと `zumen.exe` を使う [ZumenExcelBridge.cs](ZumenExcelBridge.cs) は、図面の形式・要素総数・レイヤ一覧を UTF-8 の TSV 文字列として出力します。Excel を起動せずに [../test_hosts.py](../test_hosts.py) でビルドと実行を検証でき、`samples/dwg/zumen-layout-r2000_ascii.dxf` に対して見出し行とレイヤ行（`dxf`・要素数 `2`）を返します。
