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
