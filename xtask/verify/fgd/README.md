# 基盤地図情報（GML・ZIP）の外部・独立照合

国土地理院の基盤地図情報（基本項目・数値標高モデル DEM・配布 ZIP アーカイブ）について、GDAL（`pyogrio` の GML/JPGIS ドライバー）・Shapely・独立 XML/DEM 計算・MIT 実装 `geoign/gsi-dem-converter` と `zumen serve --stdio` を突き合わせます（#955）。国土地理院の登録制実データはリポジトリに同梱しません。

## 依存

- Python 3（`pyogrio`（GDAL 入り）・`shapely`・`numpy`）
- 任意: `geoign/gsi-dem-converter`（MIT、リポジトリ外に展開して `--gsi-dem-converter` で指定）

## 実行

```powershell
cargo build --locked -p zumen-cli --bin zumen
python -m unittest discover -s xtask/verify/fgd -p "test_*.py"
python xtask/verify/fgd/check.py --cli target/debug/zumen.exe `
  --gsi-dem-converter /path/to/gsi-dem-converter
```

利用者自身が国土地理院の基盤地図情報ダウンロードサービスから取得した実データ（リポジトリ外の `.xml`・`.zip`）がある場合は、位置引数で追加すると同じ手順で照合できます。

```powershell
python xtask/verify/fgd/check.py --cli target/debug/zumen.exe `
  --gsi-dem-converter /path/to/gsi-dem-converter `
  C:\path\outside\repo\FG-GML-533945-RdEdg-20250801-0001.xml `
  C:\path\outside\repo\FG-GML-533945-DEM5A-20250801-0001.xml
```

## 確認の範囲と限界

- 基本項目: `RdEdg`・`BldA`・`Cntr`・`ElevPt`・`AdmBdry`/`AdmArea`（`xlink:href` と `OrientableCurve orientation="-"` による輪の結合）を GDAL（`pyogrio`）および独立計算と照合し、地物 ID・型・2D 幾何（Hausdorff 距離 `1e-12` 度以内）・`alti` 属性の Z 展開を検査します。
- DEM 区画: 格子サイズ・欠損値（`データなし,-9999.`）・複数構成点種別・セル中心座標・三角形数と全頂点標高を独立計算および `gsi-dem-converter` と照合します。
- アーカイブ: 単層と入れ子 ZIP（`FG-GML-*.zip`）の統合読み取りを検査します。
- QGIS 4.4.0 で合成 4 種の原本と GeoJSON 出力の ID・種別・経緯度・標高を照合しました。登録制実データと基盤地図情報ビューアーでの比較が残っています。[QGIS での実行手順](../geojson/README.md#qgis-の地図と地物を照合する)
