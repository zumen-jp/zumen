# Blender からの連携例

Blender 5.1 以降（Python 3.13）から、`zumen serve --stdio`（`process` 形態）で図面（DXF・DWG・JWW・SXF）を読み込み、Blender の `bpy.data.meshes` へ頂点と辺を取り込む例です。

## 導入

1. [GitHub Release](https://github.com/zumen-jp/zumen/releases) から `zumen` CLI を配置します。
2. Blender の同梱 Python に PyPI の `zumen` を足して `engine: "process"` で呼ぶこともできますが、`import_drawing.py` は標準ライブラリだけで `zumen serve --stdio` と通信するため、アドオンへ外部依存を追加せずに動かせます。すべての `open`・`entities` 要求で `budget`（`input_bytes: 67108864`・`decoded_bytes: 268435456`）と `time_limit_ms: 30000` を明示します。

## 実行

Blender 外の通常の Python で動作と抽出結果を確かめる場合です。

```bash
python examples/hosts/blender/import_drawing.py --cli zumen samples/dwg/zumen-layout-r2000_ascii.dxf
```

ヘッドレス Blender から直接スクリプトとして実行する場合は、Blender 自身の引数とスクリプト引数を `--` で区切ります（PowerShell では `'--'` と引用符で囲みます）。

```powershell
& "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe" `
  --background --factory-startup --python-exit-code 1 `
  --python examples/hosts/blender/import_drawing.py '--' `
  --cli target/debug/zumen.exe --json samples/dwg/zumen-layout-r2000_ascii.dxf
```

Blender の Scripting ワークスペースから呼び出す場合は、`import_into_blender("/path/to/zumen", Path("/path/to/drawing.dxf"))` を実行すると、現在のコレクションへ新しいメッシュオブジェクトが追加されます（既定は mm から m への `0.001` 倍換算）。

## ヘッドレス実機検証

Blender 5.1 以降がある環境では、[verify.py](verify.py) で `--background --factory-startup --python-exit-code 1` による実機検証を再現できます。

```powershell
cargo build -p zumen-cli --locked
python examples/hosts/blender/verify.py target/debug/zumen.exe "C:\Program Files\Blender Foundation\Blender 5.1\blender.exe"
python examples/hosts/blender/verify.py target/debug/zumen.exe "C:\Program Files\Blender Foundation\Blender 5.2\blender.exe"
```

Blender 5.1.2（`hash=ec6e62d40fa9`、Python 3.13.9）および Blender 5.2.3 LTS（`hash=e13b728c6880`、Python 3.13.13）でのヘッドレス実機検証結果（#960）は次のとおりです。

- `--python import_drawing.py -- --cli ... --json` 直接実行（`samples/dwg/zumen-layout-r2000_ascii.dxf`）: 両バージョンとも `format dxf`・`entities 2`・`vertex_count 38`・`edge_count 36`、オブジェクト・メッシュ名 `zumen-layout-r2000_ascii` で終了コード 0 でした。
- `bpy.data.meshes`・`bpy.data.objects` 生成（`samples/dwg/zumen-layout-r2000_ascii.dxf`、閉じた 4 頂点の折れ線 1 件と円 1 件）: 両バージョンとも 38 頂点・36 辺・0 面、外接箱 `[0.0, 0.0, 0.0]`〜`[0.2, 0.1, 0.0]` m、`mesh.validate()` で修復対象なしでした。
- `bpy.data.meshes`・`bpy.data.objects` 生成（`samples/jww/ezjww-geometry.jww`、空白を含むフォルダー経由、線分 2・円 1・円弧 1 を含む全 9 要素）: 両バージョンとも 57 頂点・53 辺・0 面、外接箱 `[-0.048, 0.02, 0.0]`〜`[0.04, 0.04, 0.0]` m、`mesh.validate()` で修復対象なしでした。
- 異常系・上限検査: `budget`（`input_bytes: 16`）超過および壊れた DXF で `RuntimeError`、存在しないファイルで `FileNotFoundError` となり、不要なメッシュ・オブジェクトを残さず終了しました。

## 期待値

`samples/dwg/zumen-layout-r2000_ascii.dxf`（閉じた 4 頂点の折れ線 1 件と円 1 件）を通常実行すると、次の出力になります。

```text
format dxf
entities 2
vertices 38
edges 36
```
