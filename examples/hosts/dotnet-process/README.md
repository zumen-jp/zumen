# .NET からの `process` 形態共通例（`zumen serve --stdio`）

Revit・AutoCAD・Civil 3D・Rhino・Excel・Unity などの .NET ホストから、追加の NuGet 依存なしで `zumen serve --stdio` を子プロセス起動して図面（DXF・DWG・JWW・SXF）や IFC を開く最小実装です。

NuGet の公開パッケージ `Zumen`（v0.4.0 以降）の型付き API を `engine: "process"` で使う構成は、各ホスト別フォルダー（`revit/`・`autocad/`・`rhino-grasshopper/`・`excel/`）のブリッジ実装を参照してください。

## 導入

1. .NET 8 または .NET 10 SDK を用意します（このサンプルはローカル環境に合わせて `net10.0` を指定しており、Revit・AutoCAD 2025〜2026 向けでは `net8.0` に切り替えられます）。
2. [GitHub Release](https://github.com/zumen-jp/zumen/releases) から `zumen` CLI を配置します。

## 実行と期待値

```bash
dotnet run --project examples/hosts/dotnet-process -- target/debug/zumen samples/dwg/zumen-layout-r2000_ascii.dxf
```

Windows では `target/debug/zumen.exe` を渡します。公開サンプル `samples/dwg/zumen-layout-r2000_ascii.dxf` に対して、次の 2 行が出力されます。

```text
format dxf
entities 2
```

IFC（`samples/ifc/text2bim/sample_model.ifc` など）を渡した場合は、`format ifc` と `schema <IFC スキーマ名>` が出力されます。
