# GeoJSON の公開サンプル外部照合

`samples/geojson/` に登録した第三者の公開 GeoJSON 5 件（rasterio・Turf.js・georust/geojson）と任意のローカル GeoJSON について、`zumen` CLI の `open`（`format: "geojson"`）・`geo`・`convert`（`format: "geojson"` の往復書き出し）を [Shapely](https://github.com/shapely/shapely)（GEOS）および [pyogrio](https://github.com/geopandas/pyogrio)（GDAL OGR GeoJSON ドライバー）と照合します（`#955`）。

合成入力での平面直角逆投影・3D 立体近似・7 種幾何の書き出し照合は [Shapely の外部照合](../shapely/README.md) に置いています。外部ツールのソースとバイナリはリポジトリに含めず、Cargo の依存にも加えません。

## 実行

```powershell
uv venv --no-python-downloads target/geojson-venv
uv pip install --python target/geojson-venv/Scripts/python.exe --only-binary :all: shapely==2.2.0 pyogrio==0.13.0 numpy==2.5.4
cargo build --locked -p zumen-cli --bin zumen
target/geojson-venv/Scripts/python.exe -I -m unittest discover -s xtask/verify/geojson -p "test_*.py"
target/geojson-venv/Scripts/python.exe -I xtask/verify/geojson/check.py --cli target/debug/zumen.exe
```

末尾にローカルの `.geojson` パスを渡すと、手元の GeoJSON ファイルも同じ基準で照合できます。

## QGIS の地図と地物を照合する

QGIS の Python 環境で次を実行します。地図ウィンドウを開かずに描くときは Qt の `offscreen` を使います。

```powershell
$env:QT_QPA_PLATFORM = "offscreen"
python xtask/verify/geojson/check_qgis.py --cli target/debug/zumen.exe
```

QGIS 4.4.0 で次を照合しました（2026-11-29）。

- GeoJSON の公開 5 件を原本と書き戻しの両方で開き、11 地物・137 頂点の図形、XY・Z、原本の属性、座標系を照合しました。地図レンダラーで同じ記号と範囲を使い、256×256 の全画素を比べました。着色画素の位置は全件一致し、穴あき MultiPolygon の境界の RGBA 成分に最大 1 階調の差がありました。残り 4 件は同色でした。
- 基盤地図情報の合成 GML 4 件（道路縁・建築物・等高線・標高点）を QGIS の OGR で開き、変換後の GeoJSON と ID・種別・経緯度を照合しました。等高線・標高点では原本の標高属性と出力各頂点の Z も照合しました。
- SIMA 適合テストの合成 `.sim` を QGIS の区切りテキストとして開き、A01 の北・東・標高を割り当てました。3 測点の番号・名・標高と、QGIS で変換した経緯度（許容差 10⁻⁹ 度）が GeoJSON 出力と一致しました。画地・路線・SIMA 専用プラグインでの入出力は別の検証対象です。

## 入力と比較する値

- `samples/geojson/rasterio-issue1446.geojson`（BSD-3-Clause、Mapbox）: 複数の `LineString`・整数 `fid` と文字列 `uuid` 属性・旧版 `crs` メンバー（`geojson.crs.dropped`）を持つ `FeatureCollection`
- `samples/geojson/turf-multipoly-with-hole.geojson`（MIT、Turf.js）: `bbox` と穴あき `MultiPolygon` を持つ `Feature`
- `samples/geojson/turf-multiline.geojson`（MIT、Turf.js）: 連続重複頂点を含む `MultiLineString` の `Feature`
- `samples/geojson/turf-multipoint.geojson`（MIT、Turf.js）: `MultiPoint` の `Feature`
- `samples/geojson/georust-point-3d.geojson`（MIT、georust/geojson）: 3 次元座標を持つ単体 `Point`

比較項目は次のとおりです。

- CRS（`EPSG:4326`）・地物件数・図形種別・2D 座標と 3D 標高（Z）の一致（許容差 10⁻¹² 度・10⁻¹² m）
- 書き出した面図形の妥当性（`shapely.is_valid`）と RFC 7946 3.1.6 の右手の法則（外周反時計回り・穴時計回り）
- 属性値（`null`・配列は仕様どおり診断して除外）と GDAL OGR GeoJSON ドライバーでの往復再読一致

## ツールの権利

- [Shapely 2.2.0 のライセンス](https://github.com/shapely/shapely/blob/2.2.0/LICENSE.txt)（BSD-3-Clause、2026-11-13 確認）
- [pyogrio 0.13.0 のライセンス](https://github.com/geopandas/pyogrio/blob/v0.13.0/LICENSE)（MIT、2026-11-28 確認）
- [GDAL のライセンス](https://gdal.org/en/stable/license.html)（MIT/X11、2026-11-28 確認）

いずれも別に導入するテストのツールであり、リポジトリには同梱しません。
