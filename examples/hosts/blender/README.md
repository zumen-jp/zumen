# Blender からの連携例

Blender 5.1 以降（Python 3.13）から、`zumen serve --stdio`（`process` 形態）で図面（DXF・DWG・JWW・SXF）を読み込み、Blender の `bpy.data.meshes` へ頂点と辺を取り込む例です。

## 導入

1. [GitHub Release](https://github.com/zumen-jp/zumen/releases) から `zumen` CLI を配置します。
2. Blender の同梱 Python に PyPI の `zumen` を足して `engine: "process"` で呼ぶこともできますが、`import_drawing.py` は標準ライブラリだけで `zumen serve --stdio` と通信するため、アドオンへ外部依存を追加せずに動かせます。

## 実行

Blender 外の通常の Python で動作と抽出結果を確かめる場合です。

```bash
python examples/hosts/blender/import_drawing.py --cli zumen samples/dwg/zumen-layout-r2000_ascii.dxf
```

Blender の Scripting ワークスペースから呼び出す場合は、`import_into_blender("/path/to/zumen", Path("/path/to/drawing.dxf"))` を実行すると、現在のコレクションへ新しいメッシュオブジェクトが追加されます（既定は mm から m への `0.001` 倍換算）。

## 期待値

`samples/dwg/zumen-layout-r2000_ascii.dxf`（閉じた 4 頂点の折れ線 1 件と円 1 件）を入力すると、次の出力になります。

```text
format dxf
entities 2
vertices 38
edges 36
```
