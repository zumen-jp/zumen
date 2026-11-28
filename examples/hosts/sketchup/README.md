# SketchUp（Ruby）からの連携例

SketchUp 2024 以降（Ruby 3.2、Tier 3）から、標準ライブラリの `Open3.popen3` で `zumen serve --stdio` を子プロセスとして起動し、DXF・DWG・JWW・SXF を安全に読み込む例です。

## なぜ `process` 形態を使うか

Ruby からは Fiddle で C ABI を直接呼ぶこともできます（[examples/tier3/ruby/c_abi.rb](../../tier3/ruby/c_abi.rb)）。ただし SketchUp 拡張の内部では、大きな図面や壊れた入力によるメモリ不足が SketchUp 本体に影響しないよう、`zumen serve --stdio` でプロセスを分ける構成を推奨します（決定 0013）。

## 導入

1. [GitHub Release](https://github.com/zumen-jp/zumen/releases) から `zumen` CLI を配置します。
2. 追加の Ruby gem は不要です（標準ライブラリの `base64`・`json`・`open3` のみ）。

## 実行

Ruby 3.2 以降のコマンドラインから単体で動作確認できます。

```bash
ruby examples/hosts/sketchup/zumen_stdio.rb zumen samples/dwg/zumen-layout-r2000_ascii.dxf
```

SketchUp の Ruby Console からは、`load "/path/to/zumen_stdio.rb"` のあとに `ZumenSketchUpExample.import_into_sketchup("/path/to/zumen", "/path/to/drawing.dxf")` を呼ぶと、線分・折れ線・円がアクティブモデルへ追加されます。

## 期待値

`samples/dwg/zumen-layout-r2000_ascii.dxf` を入力すると、`examples/tier3/expected.txt` と同じ次の 2 行が出力されます。

```text
format dxf
entities 2
```
