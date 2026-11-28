# Revit からの連携例（.NET 8・.NET 10）

Revit 2025〜2027（.NET 8・.NET 10）のアドインから、公開 NuGet パッケージ `Zumen` の `engine: "process"` を使い、Revit 本体と分離した子プロセスで DXF・DWG・JWW・SXF・IFC を読み取る例です。

## 導入

アドインのプロジェクトに NuGet の `Zumen` を追加し、同じ出力フォルダーまたは指定パスに `zumen.exe`（[GitHub Release](https://github.com/zumen-jp/zumen/releases)）を配置します。

```bash
dotnet add package Zumen
```

- Revit 2025・2026 は `net8.0`、Revit 2026 更新後・2027 は `net10.0` を対象にします（[docs/support.md](../../../docs/support.md#ホストアプリ)）。
- .NET Framework 4.8 の Revit 2024 以前では、NuGet `Zumen` の代わりに 64 bit の `zumen serve --stdio` を `System.Diagnostics.Process` から呼び出します（[../dotnet-process/README.md](../dotnet-process/README.md)）。
- Dynamo 4.x・pyRevit 7（CPython 3.12）からは [../python/README.md](../python/README.md) の例をそのまま使えます。

## Revit 外部コマンドへの組み込み

[ZumenRevitBridge.cs](ZumenRevitBridge.cs) は Revit API に依存しない純粋なサービス層として書いています。利用側のアドインプロジェクトで `IExternalCommand.Execute` から次のように呼び出します（商用 SDK の DLL はリポジトリに含めていません）。

```csharp
var bridge = new ZumenRevitBridge(Path.Combine(addonDir, "zumen.exe"));
var drawing = bridge.InspectDrawing(selectedPath);
// drawing.Format, drawing.EntityTotal, drawing.DiagnosticCount を TaskDialog 等へ表示する
```

`Engine = Engine.Process` により、受け取ったファイルで異常終了やメモリ超過が起きても子プロセスだけが終了し、作業中の Revit モデルを失いません（Windows では子プロセスに 8 GiB のメモリ上限が付きます）。

## 単体検証と期待値

Revit 本体を起動せずに、[../test_hosts.py](../test_hosts.py) で `ZumenRevitBridge.cs` をビルド・実行して動作を確かめられます。

- `samples/dwg/zumen-layout-r2000_ascii.dxf`: `Format = "dxf"`、`EntityTotal = 2`
- `samples/ifc/text2bim/sample_model.ifc`: `Format = "ifc"`、`Schema = "IFC2X3"`（入力 IFC の `FILE_SCHEMA`）
