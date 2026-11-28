# Rhino・Grasshopper からの連携例

Rhino 8 以降および Grasshopper から、Python 3 または .NET（C#）で `process` 形態の zumen を呼び出す例です。

## 構成の選び方

- **Python（Rhino 8 の CPython 3.9 を含む）**: `gh_zumen_process.py` は標準ライブラリだけで `zumen serve --stdio` を起動するため、PyPI `zumen` の下限（Python 3.12）未満の Rhino 8 組み込み Python でもそのまま動きます。
- **.NET 8 以降（C# スクリプトコンポーネント・Rhino プラグイン）**: NuGet の `Zumen` パッケージを導入し、`SessionOptions { V = 1, Engine = Engine.Process, ProcessPath = cliPath }` で子プロセス分離して呼びます（.NET の実行可能な共通実装は [../dotnet-process/README.md](../dotnet-process/README.md) を参照してください）。

## 導入

1. [GitHub Release](https://github.com/zumen-jp/zumen/releases) から `zumen` CLI を取得します。
2. C# から NuGet のラッパーを使う場合は、プロジェクトまたは Grasshopper C# コンポーネントに `Zumen`（v0.4.0 以降）を追加します。商用の Rhino SDK ファイルはこのリポジトリに同梱していません。

## 実行

手元の Python で `gh_zumen_process.py` の抽出結果を確かめる場合です。

```bash
python examples/hosts/rhino-grasshopper/gh_zumen_process.py --cli zumen samples/dwg/zumen-layout-r2000_ascii.dxf
```

Grasshopper の Python 3 コンポーネントでは、`extract_for_grasshopper(cli_path, Path(drawing_path))` の結果を `to_rhino_geometry(...)` に渡すと、`Rhino.Geometry.Line` と `Rhino.Geometry.Circle` の一覧を得られます。

## 期待値

`samples/dwg/zumen-layout-r2000_ascii.dxf` を入力すると、閉じた矩形折れ線（4 辺）と円 1 件が抽出され、次の出力になります。

```text
format dxf
entities 2
lines 4
circles 1
```
