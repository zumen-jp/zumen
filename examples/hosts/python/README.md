# Python からの `process` 形態連携例

Python 3.12 以降の環境（通常の Python・Dynamo 4.x・pyRevit 7・ArcGIS Pro など）と、Python 3.9 などの古い組み込み Python の両方から、子プロセス（`process` 形態）で安全に zumen を呼ぶ例です。

## 導入

公開パッケージと CLI 実行ファイルを用意します。

```bash
pip install zumen
```

`zumen` CLI は [GitHub Release](https://github.com/zumen-jp/zumen/releases)（または `cargo install zumen-cli`）から取得します。`--mode stdio` は標準ライブラリだけで動くため、`pip install zumen` を使えない古い Python 環境でも利用できます。

## 実行

CLI を直接 `zumen serve --stdio` で起動する経路です。

```bash
python examples/hosts/python/inspect_process.py --cli zumen samples/dwg/zumen-layout-r2000_ascii.dxf
```

PyPI の `zumen` パッケージから `engine: "process"` で子プロセスを起こす経路です。

```bash
python examples/hosts/python/inspect_process.py --mode package --cli zumen samples/dwg/zumen-layout-r2000_ascii.dxf
```

リポジトリの手元ビルドで確かめる場合は、`PYTHONPATH=bindings/python` と `--library target/debug/zumen_abi1.dll`（Linux は `.so`、macOS は `.dylib`）を指定します。

## 期待値

公開サンプル `samples/dwg/zumen-layout-r2000_ascii.dxf` を渡すと、`examples/tier3/expected.txt` と同じ次の 2 行が出力されます。

```text
format dxf
entities 2
```

`--json` を付けると、`format`・`entities`・`spaces`・`sheets`・`diagnostics` を含む JSON を出力します。
