# TIFF・GeoTIFF の外部照合

`zumen-tiff` の読み取り・PNG 復号・領域モデル変換を [rasterio](https://github.com/rasterio/rasterio)（GDAL）・[Pillow](https://github.com/python-pillow/Pillow) 13.0.0（libtiff・libpng）・[tifffile](https://github.com/cgohlke/tifffile) 2026.12.12 と照らします（`#877`・`#955`）。外部ツールのソースとバイナリはリポジトリに置かず、Cargo の依存にも加えません。

## 公開サンプルの照合（`check_samples.py`）

`samples/tiff/` に登録した第三者の MIT 公開 GeoTIFF 5 件（Development Seed `geotiff-test-data`）を、`zumen` CLI の `open`・`geo`・`raster`・`convert`（GeoJSON）と、rasterio（GDAL）・tifffile・Pillow でそれぞれ読み込み、ページ数・画像寸法・全ページの RGBA8 画素（差 0）・CRS（EPSG コード）・GeoTIFF 外周座標（`PixelIsArea`・`PixelIsPoint`、差 10⁻¹² 度以内）を照合します。末尾に任意のローカル GeoTIFF パスを渡せば、平面直角座標系の DEM を含む手元の実データも照合できます。

```powershell
uv venv --no-python-downloads target/tiff-venv
uv pip install --python target/tiff-venv/Scripts/python.exe --only-binary :all: rasterio==1.5.2 pillow==13.0.0 tifffile==2026.12.12 shapely==2.2.0 numpy==2.5.5
cargo build --locked -p zumen-cli --bin zumen
target/tiff-venv/Scripts/python.exe -I -m unittest discover -s xtask/verify/tiff -p "test_*.py"
target/tiff-venv/Scripts/python.exe -I xtask/verify/tiff/check_samples.py --cli target/debug/zumen.exe
```

## 合成入力の網羅照合（`verify.py`・`crates/zumen-tiff/tests/external.rs`）

`crates/zumen-tiff/tests/external.rs` が、別の Python プロセスで動く `verify.py` に 10 種の合成 TIFF・GeoTIFF を出力させてコアで読み、復号した PNG の全画素と、GeoTIFF の外周座標・DEM 点群の座標と標高を検査します。

```powershell
uv venv --no-python-downloads target/tiff-venv
uv pip install --python target/tiff-venv/Scripts/python.exe --only-binary :all: pillow==13.0.0 tifffile==2026.12.12 numpy==2.5.5
$env:ZUMEN_TIFF_PYTHON = (Resolve-Path target/tiff-venv/Scripts/python.exe).Path
cargo test --locked -p zumen-tiff --test external -- --nocapture
```

ほかの環境では、既存の Python に付く venv も使えます。

```bash
python3 -m venv target/tiff-venv
target/tiff-venv/bin/python -m pip install --only-binary :all: pillow==13.0.0 tifffile==2026.12.12 numpy==2.5.5
ZUMEN_TIFF_PYTHON="$PWD/target/tiff-venv/bin/python" cargo test --locked -p zumen-tiff --test external -- --nocapture
```

`ZUMEN_TIFF_PYTHON` がなければ `python` を使います。Python または Pillow・tifffile がないときと、決まったバージョンでないときは外部照合だけを飛ばし、理由をテストの出力に書きます。`ZUMEN_TIFF_PYTHON` または `ZUMEN_TIFF_REQUIRED` を指定したときは、どちらも失敗にします。起動の失敗・画素や座標の食い違いは、指定の有無によらず失敗です。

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

## 書き出した TIFF の照合

`check_export.py` は GDAL で回転・せん断のある 4 列×3 行の格子を作り、公開 `raster` 操作で 2 列×2 行を切り出します。`PixelIsArea` と `PixelIsPoint` の各入力から TIFF＋TFW と Float32 GeoTIFF を書き、GDAL で全画素、欠損マスク、座標変換、標本型を照合します。GeoTIFF は EPSG とセル基準も検査します。

```powershell
uv run --no-project --no-python-downloads --python 3.14 --with rasterio==1.5.2 python -I xtask/verify/tiff/check_export.py --cli target/debug/zumen.exe --gdalinfo gdalinfo
```

QGIS で表示を確かめるときは引数 `--qgis-dir <新しいフォルダー>` を足します。QGIS で `source-Area.tif` と `geotiff-Area.tif` を読み、出力が元の第 2〜3 行・第 2〜3 列に重なり、左上の値が 5、右下が NoData になることを確かめます。`tiff-Area.tif` は同名の TFW を隣に置いたまま EPSG:6677 を指定し、同じ位置と値を確かめます。`Point` の組でも同じ操作をします。

## 公開サンプルの QGIS 照合

QGIS と NumPy を使える Python 環境で、次を実行します。

```powershell
$env:QT_QPA_PLATFORM = "offscreen"
python xtask/verify/tiff/check_qgis_samples.py --cli target/debug/zumen.exe
```

QGIS 4.4.0 で公開 5 件を作業フォルダーのコピーから開き、第 1 ページの全 214,756 画素を比較しました。QGIS の各バンドから得た RGBA と `raster` の PNG、QGIS の EPSG:4326 の範囲と GeoJSON の外枠が一致しました。各原本と TIFF＋TFW の出力を同じ配色・範囲で描いた地図も全画素が一致しました。

## 熱海市伊豆山の実測 UAV オルソ

2021 年 7 月 6 日に株式会社東日が計測し、静岡県交通基盤部が公開した確定値データを使います。配布元の CC BY 4.0・ODbL のうち CC BY 4.0 に従い、原本は検証者が取得します。[データの出典と利用条件](https://www.geospatial.jp/ckan/dataset/20210703-atami-dronelazer)・[オルソ画像](https://www.geospatial.jp/ckan/dataset/20210703-atami-dronelazer/resource/d50917b1-66a6-4b77-803a-9a53c432dda8)・[DSM・DEM 画像](https://www.geospatial.jp/ckan/dataset/20210703-atami-dronelazer/resource/ce10fa44-3c17-4e35-ac0f-791fef1c483b)

| 配布 ZIP | メンバー | バイト数 | SHA-256 |
| --- | --- | ---: | --- |
| `05_Izusan_ortho2.zip` | `2cm/2cm-5-3.tif` | 3,303,719 | `d80241de0445c9d48fb9afc685cccf59ec77b46bdb3f51dbf2a6edd13866e90d` |
| 同上 | `2cm/2cm-5-3.tfw` | 58 | `39daa5737bc4297c8b4ec7144e8272e0d86749e512ee140a671539efe0f78642` |
| `03_AnalysisMap2.zip` | `NF2239.tif` | 36,001,656 | `55f3e15a6e527d08c5d6b3cf26834cd507e0d384ebfb78524b97ba3c55f01196` |
| 同上 | `NF2239.tfw` | 70 | `b52daf00a4346e254d3bdbd552085490a024160c829beeae2c09df369f690b57` |

4 ファイルを同じフォルダーに置き、QGIS・GDAL・NumPy が入った Python で実行します。

```powershell
$env:QT_QPA_PLATFORM = "offscreen"
python xtask/verify/tiff/check_atami.py <原本のフォルダー> --cli target/debug/zumen.exe
```

オルソは 7,904 列 × 10,000 行、LZW 圧縮の 8 bit RGBA で、第 1 ページの左上画素中心は東距 52,854.31143085642 m、北距 −97,679.65141306864 m です。列方向は +0.02 m、行方向は −0.02 m です。埋め込みの JGD2000 平面直角 VIII 系を保持して `open.world_file` で同梱の TFW を指定します。`open` では 7 IFD を復号するため、`work` と `decoded_bytes` の上限をそれぞれ 2,000,000,000 に指定しました。

GDAL 3.13.3・QGIS 4.4.0 で第 1 ページの原本外枠と `entities` で読んだ外周ポリラインの範囲を照合しました。GDAL と `geo` の水平 EPSG は 2450 で、QGIS は同じ系名を表示しました。0 始まりの（列, 行）が (80, 9816) と (90, 9880) の地点から各 64 × 64 画素を `raster` で TIFF＋TFW に書き出し、全 RGBA、TFW の 6 係数、QGIS での配置を照合しました。全 8,192 画素のうち不透明 7,225・透明 967 画素です。切り出しを開き直した PNG と GDAL の原本画素は最大差 0、出力と原本を同一範囲・同一配色で描いた QGIS 地図も 2 窓とも全画素が一致しました。座標の絶対許容差は 10⁻⁸ m です。

分析画像 `NF2239.tif` は 4,000 列 × 3,000 行で、0.1 m 間隔の TFW が付きます。GDAL は 8 bit の赤・緑・青バンドを読み、全 12,000,000 画素で 3 成分が同値でした。画像自体に水平 CRS と数値標高バンドはなく、標高照合の件数には含めていません。

## Copernicus GLO-90 の標高格子

北緯 35 度・東経 139 度の公開タイルをリポジトリ外に取得し、QGIS の Python 環境で照合します。原本は衛星観測に基づくデジタル表層モデル（DSM）です。[原本の GeoTIFF](https://copernicus-dem-90m.s3.amazonaws.com/Copernicus_DSM_COG_30_N35_00_E139_00_DEM/Copernicus_DSM_COG_30_N35_00_E139_00_DEM.tif)・[配布元と利用条件](https://doi.org/10.5270/ESA-c5d3d65)

```sh
python check_copernicus.py --cli <zumen> <ダウンロードした原本.tif>
```

SHA-256 は `9bc9107eb2ae331b30c4acfef0d88fe65b1fa0282ddc54ad49fd4a97bc21dbcc` です。Deflate・`Predictor=3` の第 1 ページから、公開 `raster` で非圧縮の Float32 GeoTIFF を書き出しました。GDAL 3.13.3 で原本と出力の全 1,200 × 1,200 セルを比較し、QGIS 4.4.0 のデータプロバイダーで出力を開き直しました。全標高のビット列、GDAL の有効マスク、EPSG:4326、`PixelIsPoint` と格子の位置が一致しました。標高は −4.3626313 m から 1,732.9828 m でした。

## ツールの権利

- [Pillow 13.0.0 のライセンス](https://github.com/python-pillow/Pillow/blob/13.0.0/LICENSE)（MIT-CMU、2026-11-13 確認）
- [tifffile 2026.12.12 のライセンス](https://github.com/cgohlke/tifffile/blob/v2026.12.12/LICENSE)（BSD-3-Clause、2026-12-25 確認）
- [rasterio 1.5.2 のライセンス](https://github.com/rasterio/rasterio/blob/1.5.2/LICENSE.txt)（BSD-3-Clause、2026-11-28 確認）
- [GDAL のライセンス](https://gdal.org/en/stable/license.html)（MIT/X11、2026-11-28 確認）

いずれも別に導入するテストのツールであり、リポジトリには同梱しません。

QGIS の Python 環境から `python check_qgis.py <出力フォルダー>` を実行すると、TIFF＋TFW と GeoTIFF の 4 格子を地図に描き、回転・せん断した座標での 3 画素の色と NoData の透過を照らします。QGIS 4.4.0 の Windows 版で一致しました。
