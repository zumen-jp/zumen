# QGIS からの連携例

QGIS 3.44 LTR 以降（Python 3.12）から、`zumen serve --stdio`（`process` 形態）で SIMA・拡張 DM・CityGML・基盤地図情報（GML）・GeoJSON・GeoTIFF を開き、GeoJSON へ変換して `QgsVectorLayer` として読み込む例です。

## 導入

1. [GitHub Release](https://github.com/zumen-jp/zumen/releases) から `zumen` CLI を配置します。
2. `load_geojson.py` は Python 標準ライブラリだけで子プロセスの `zumen` と通信するため、QGIS の Python 環境に追加の依存を入れずに動かせます。PyPI の `zumen` パッケージを OSGeo4W Shell から入れて `engine: "process"` で呼ぶ構成にも切り替えられます。

## 実行

QGIS 外の通常の Python で変換結果を確かめる場合です。

```bash
python examples/hosts/qgis/load_geojson.py --cli zumen --out converted.geojson survey.sim
```

見分けるマーカーのない形式（`geojson`・`extdm`）を開く場合は `--format geojson` や `--format extdm` を付けます。QGIS の Python コンソールでは `load_into_qgis("/path/to/zumen", Path("/path/to/survey.sim"))` を呼ぶと、現在のプロジェクトへベクターレイヤが追加されます。

## 期待値

測量点 3 点と画地 1 件を含む合成 SIMA 入力（または GeoJSON 入力）を渡すと、次のように形式と変換された地物の件数を出力し、`--out` で指定した先に有効な GeoJSON の `FeatureCollection` を書き出します。

```text
format sima
features 4
```
