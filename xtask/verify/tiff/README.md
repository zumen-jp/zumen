# TIFF・GeoTIFF の外部照合

`zumen-tiff` の読み取り・PNG 復号・領域モデル変換を [rasterio](https://github.com/rasterio/rasterio)（GDAL）・[Pillow](https://github.com/python-pillow/Pillow) 13.0.0（libtiff・libpng）・[tifffile](https://github.com/cgohlke/tifffile) 2026.11.12 と照らします（`#877`・`#955`）。外部ツールのソースとバイナリはリポジトリに置かず、Cargo の依存にも加えません。

## 公開サンプルの照合（`check_samples.py`）

`samples/tiff/` に登録した第三者の MIT 公開 GeoTIFF 5 件（Development Seed `geotiff-test-data`）を、`zumen` CLI の `open`・`geo`・`raster`・`convert`（GeoJSON）と、rasterio（GDAL）・tifffile・Pillow でそれぞれ読み込み、ページ数・画像寸法・全ページの RGBA8 画素（差 0）・CRS（EPSG コード）・GeoTIFF 外周座標（`PixelIsArea`・`PixelIsPoint`、差 10⁻¹² 度以内）を照合します。末尾に任意のローカル GeoTIFF パスを渡せば、平面直角座標系の DEM を含む手元の実データも照合できます。

```powershell
uv venv --no-python-downloads target/tiff-venv
uv pip install --python target/tiff-venv/Scripts/python.exe --only-binary :all: rasterio==1.5.2 pillow==13.0.0 tifffile==2026.11.12 shapely==2.2.0 numpy==2.5.4
cargo build --locked -p zumen-cli --bin zumen
target/tiff-venv/Scripts/python.exe -I -m unittest discover -s xtask/verify/tiff -p "test_*.py"
target/tiff-venv/Scripts/python.exe -I xtask/verify/tiff/check_samples.py --cli target/debug/zumen.exe
```

## 合成入力の網羅照合（`verify.py`・`crates/zumen-tiff/tests/external.rs`）

`crates/zumen-tiff/tests/external.rs` が、別の Python プロセスで動く `verify.py` に 10 種の合成 TIFF・GeoTIFF を出力させてコアで読み、復号した PNG の全画素と、GeoTIFF の外周座標・DEM 点群の座標と標高を検査します。

```powershell
uv venv --no-python-downloads target/tiff-venv
uv pip install --python target/tiff-venv/Scripts/python.exe --only-binary :all: pillow==13.0.0 tifffile==2026.11.12 numpy==2.5.4
$env:ZUMEN_TIFF_PYTHON = (Resolve-Path target/tiff-venv/Scripts/python.exe).Path
cargo test --locked -p zumen-tiff --test external -- --nocapture
```

ほかの環境では、既存の Python に付く venv も使えます。

```bash
python3 -m venv target/tiff-venv
target/tiff-venv/bin/python -m pip install --only-binary :all: pillow==13.0.0 tifffile==2026.11.12 numpy==2.5.4
ZUMEN_TIFF_PYTHON="$PWD/target/tiff-venv/bin/python" cargo test --locked -p zumen-tiff --test external -- --nocapture
```

`ZUMEN_TIFF_PYTHON` がなければ `python` を使います。Python または Pillow・tifffile がないときは外部照合だけを飛ばし、理由をテストの出力に書きます。`ZUMEN_TIFF_PYTHON` または `ZUMEN_TIFF_REQUIRED` を指定したときは、不在も失敗にします。バージョン違い・起動の失敗・画素や座標の食い違いは、指定の有無によらず失敗です。

## 入力と比較する値

- 公開サンプル（`samples/tiff/`、5 件）の照合:
  - `devseed-uint8-rgb-deflate-cog.tif`（128×128 RGB 8 bit・タイル分割 DEFLATE・2 IFD の COG・`PixelIsArea`・`EPSG:4326`）
  - `devseed-pixel-as-point.tif`（42×42 1 バンド uint8・タイル分割 DEFLATE・`PixelIsPoint`・`GDAL_NODATA=0`・`EPSG:4326`）
  - `devseed-uint16-lzw-pred2.tif`（256×256 1 バンド uint16・タイル分割 LZW・`Predictor=2`・2 IFD・リトルエンディアン・`EPSG:4326`）
  - `devseed-uint16-lzw-pred2-be.tif`（256×256 1 バンド uint16・タイル分割 LZW・`Predictor=2`・2 IFD・ビッグエンディアン・`EPSG:4326`）
  - `devseed-uint8-alpha-deflate-cog.tif`（256×256 グレースケール＋アルファ・タイル分割 DEFLATE・3 IFD の COG・`EPSG:4326`）
- 合成入力（`verify.py`、10 種）の照合:
  - Pillow（libtiff）が出力した LZW RGB・PackBits グレースケール・CCITT Group 4（ITU-T T.6）2 値・Adobe Deflate RGBA・8-bit パレット LZW、ならびに tifffile が出力したタイル分割 `Predictor = 2` RGB・16-bit 面分離（`PlanarConfiguration = 2`）RGB・2 ページ構成 TIFF を `Tiff::read` と `encode_raster_png` で PNG に復号し、`verify.py --verify-png` が Pillow（libpng）で開いて全画素の RGBA8 値が一致することを確かめる。
  - tifffile が出力した JGD2011 平面直角 IX 系（`EPSG:6677`）のオルソ画像（`PixelIsArea`）と Float32 単バンド DEM（`EPSG:6677`・標高基準 `EPSG:6695`・`PixelIsPoint`・`GDAL_NODATA = "-9999.0"`・`NaN` セル混在）を `Lift::<GeoModel>::lift` と `Lift::<PointCloud>::lift` で読み、外周座標・欠損除外後の全点数・各点の `(northing, easting, height)` が一致することを確かめる。

## ツールの権利

- [Pillow 13.0.0 のライセンス](https://github.com/python-pillow/Pillow/blob/13.0.0/LICENSE)（MIT-CMU、2026-11-13 確認）
- [tifffile 2026.11.12 のライセンス](https://github.com/cgohlke/tifffile/blob/v2026.11.12/LICENSE)（BSD-3-Clause、2026-11-13 確認）
- [rasterio 1.5.2 のライセンス](https://github.com/rasterio/rasterio/blob/1.5.2/LICENSE.txt)（BSD-3-Clause、2026-11-28 確認）
- [GDAL のライセンス](https://gdal.org/en/stable/license.html)（MIT/X11、2026-11-28 確認）

いずれも別に導入するテストのツールであり、リポジトリには同梱しません。
