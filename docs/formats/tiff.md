# TIFF・GeoTIFF の読み書き

スキャンした完成図、SXF や CAD のラスター参照画像、UAV 写真測量のオルソ画像、数値標高モデル（DEM）の GeoTIFF を `zumen-tiff` で読みます（#877）。地理参照したページを TIFF とワールドファイルに、標高格子を Float32 GeoTIFF に書き出せます（#974）。

## 典拠と範囲

- クラシック TIFF（32 ビットオフセット）は Adobe の TIFF Revision 6.0（1992-06-03）に従う。先頭 4 バイトがリトルエンディアンの `II*\0`（`49 49 2A 00`）またはビッグエンディアンの `MM\0*`（`4D 4D 00 2A`）の入力を判定し、BigTIFF（マジック `43`）はまだ扱わず `tiff.format.unsupported`（`reason = "bigtiff"`）を診断して拒む。
- CCITT Group 4 の 2 値符号化は TIFF 6.0 の Section 10・11 と ITU-T Recommendation T.6（11/1988）に従う。
- 地理座標の参照とアフィン変換は OGC GeoTIFF Standard 1.1（`19-008r4`、2019-09-14）に従う。欠損値のタグ `GDAL_NODATA`（42113）は GDAL・GeoTIFF の実運用に合わせて ASCII 文字列の数値を解釈する（推定）。

## L0・L1 のレコードと IFD

- レコード 0 は先頭 8 バイトのファイルヘッダー（`0..8`）、レコード `1..=N` は各 IFD のディレクトリ本体（件数 2 バイト＋タグ項目 `12 × count` バイト＋次 IFD オフセット 4 バイト）のバイト範囲とする。`FileModel` のレコード一覧は開始オフセット昇順で非重複になるよう並べる。
- 次の IFD オフセットをたどるときは訪問済みオフセットの集合で循環を検出し、循環や範囲外のオフセットは `tiff.file.invalid` にする。
- ストリップ配置（`StripOffsets` 273・`RowsPerStrip` 278・`StripByteCounts` 279）とタイル配置（`TileWidth` 322・`TileLength` 323・`TileOffsets` 324・`TileByteCounts` 325）の両方を読む。`PlanarConfiguration`（284）は `1`（Chunky）と `2`（Planar）の両方を扱う。`Orientation`（274）は `1`〜`8` を画素の向きと GeoTIFF の座標変換に反映する。

## 圧縮方式と展開の予算

各ストリップ・タイルの展開では、出力バッファーを伸ばす前に `Cx` の `DecodedBytes` と `Work` を検査します。小さな圧縮列が巨大な展開サイズを主張する入力（展開爆弾）は、メモリを確保する前に `budget.decoded-bytes.exceeded` で決定的に止まります。

- `1`: 無圧縮
- `4`: CCITT Group 4（`T6Options` 293 の非圧縮拡張モードは未対応として診断する。`FillOrder` 266 の `1` MSB 先頭と `2` LSB 先頭に対応）
- `5`: LZW（TIFF 6.0 Section 13 の MSB 先頭・early-change 9〜12 ビット符号）
- `8`・`32946`: Deflate（RFC 1950 の zlib ラッパーと Adler-32 検査。`32946` で生の RFC 1951 ストリームが置かれた入力も読む）
- `32773`: PackBits（TIFF 6.0 Section 9）

`Predictor`（317）は `1`（予測なし）、`2`（8 ビット・16 ビット整数の水平差分）、`3`（LZW・Deflate で圧縮した単バンドの Float32・Float64 の予測）に対応します。JPEG 圧縮（`6`・`7`）など未対応の圧縮方式は `tiff.compression.unsupported` を記録します。 `3` の出典は Adobe DNG 仕様の「Predictor」が引く TIFF Technical Note 3 です。バイト面の並びと行ごとの復元は GDAL が作った両バイト順の既知の標高と、下記の Copernicus 原本で照合しました。[Adobe TIFF Technical Note 3 の 3〜5 ページ](http://chriscox.org/TIFFTN3d1.pdf#page=3)・[Adobe DNG 1.7.1.0 の参考文献](https://helpx.adobe.com/content/dam/help/en/photoshop/pdf/DNG_Spec_1_7_1_0.pdf#page=10)・[GDAL の圧縮と予測方式](https://gdal.org/en/stable/drivers/raster/gtiff.html#creation-options)

## 画素表現と `raster` 操作

対応する画素表現は次のとおりです。

- 白黒 2 値（1 ビット、`PhotometricInterpretation` `0` WhiteIsZero・`1` BlackIsZero）
- グレースケール（4・8・16 ビット、アルファの `ExtraSamples` 338 を含む）
- パレットカラー（4・8 ビット、`PhotometricInterpretation = 3`、`ColorMap` 320）
- RGB・RGBA（各チャネル 8・16 ビット、`PhotometricInterpretation = 2`、`ExtraSamples` `1` 乗算済みアルファ・`2` 非乗算アルファ）
- 単バンドの数値標高格子（`SampleFormat` 339 の符号なし整数 8・16・32 ビット、符号付き整数 8・16・32 ビット、IEEE 754 浮動小数点 32・64 ビット）

公開 API の `raster` 操作は、開いた TIFF 文書の `page`（1 始まり、既定は 1）を RGBA8・非インターレースの PNG に符号化し、`BlobKind::Image` の blob として返します。`max_side` を指定したときは、元の長辺が `max_side` を超える場合に限り縦横比を保って縮小し、`MAX_PNG_PIXELS`（16,777,216 画素）以内に収めます。単バンドの数値標高格子を `raster` で画像化するときは、`GDAL_NODATA` と非有限値を透明にし、有効な最小値〜最大値をグレースケールに正規化して可視化します。

## GeoTIFF の座標参照系とアフィン変換

- `GeoKeyDirectoryTag`（34735）・`GeoDoubleParamsTag`（34736）・`GeoAsciiParamsTag`（34737）から次のキーを読む。
  - `GTModelTypeGeoKey`（1024）
  - `GTRasterTypeGeoKey`（1025）: `1` `RasterPixelIsArea`（既定）と `2` `RasterPixelIsPoint`
  - `GeographicTypeGeoKey`（2048）・`ProjectedCSTypeGeoKey`（3072）: `zumen_crs::Crs::from_epsg` で解決し、未対応コードは `tiff.crs.unsupported` を記録する
  - `VerticalCSTypeGeoKey`（4096）: `zumen_crs::VerticalCrs::from_epsg` で解決する
- 画素座標 `(col, row)` からモデル座標 `(X, Y)` への変換は、`ModelTransformationTag`（34264、4×4 行列）または `ModelPixelScaleTag`（33550）＋`ModelTiepointTag`（33922）から 2 次元アフィン変換を組む。GeoTIFF の慣例に従い、モデル座標の `X` を東方向（経緯度では経度）、`Y` を北方向（経緯度では緯度）とする。
- セルの代表点は `RasterPixelIsArea` では `(col + 0.5, row + 0.5)`、`RasterPixelIsPoint` では `(col, row)` とし、画像全体の外枠は `RasterPixelIsArea` では `(0, 0)`〜`(width, height)`、`RasterPixelIsPoint` では `(-0.5, -0.5)`〜`(width - 0.5, height - 0.5)` とする。

## 領域モデルへの持ち上げ

- **`Drawing2D`**: 各ページ（IFD）を `ModelSpace` に持ち上げる。投影座標系（平面直角座標系）の GeoTIFF は `Unit::Meter` で実座標の四隅に `Shape::Underlay`（`UnderlayKind::Image`、`path = "."`、`page = "<1始まりのページ番号>"`）と外枠の閉じた `Shape::Polyline`（レイヤ `"境界"`）を置く。非 GeoTIFF では `XResolution`（282）・`YResolution`（283）・`ResolutionUnit`（296、`2` インチ・`3` センチメートル）が正の有限値なら `Unit::Millimeter` に換算し、解像度が決まらなければ `Unit::Unknown` でピクセル寸法のまま配置する。これにより図面ビューの表示・距離計測と DXF への変換が動く。
- **`GeoModel`**: 先頭ページに有効な GeoTIFF の座標参照系と外枠変換があるとき、四隅を閉じた `Form::Area` の地物 1 件と画像のメタデータ属性（幅・高さ・バンド数・ビット深さ・圧縮方式・ページ数）を持つ `GeoModel` に持ち上げる。座標系がないときは `tiff.crs.missing` を記録する。これにより `geo` 操作と GeoJSON・SIMA への変換が動く。
- **`PointCloud`**: 単バンドの数値格子で、平面直角座標系の GeoTIFF 変換がある最初の IFD から、`GDAL_NODATA` と非有限値を除いた各セル代表点の `(northing, easting, height)` を集めて `Octree` を構築する。除いたセルは、理由（`nodata`・`non-finite`・`unreadable`）ごとの数を `tiff.cell.dropped` で知らせる。経緯度座標系の DEM は平面距離（メートル）を仮定せず `tiff.grid.unsupported`（`reason = "geographic-crs"`）を記録する。これにより `pointcloud` 操作と `deviation`（J-LandXML の設計 TIN との標高差検査）がそのまま動く。

## 3D のシーン

平面直角座標系の DEM を持つ文書の `scene3d` は、外枠の `GeoModel` でなく、上の `PointCloud` を点群の `scene3d` と同じ点の区画（ZMS3 1.1）で返す（#896）。点は `pointcloud` と同じ八分木の節の順で選び、`limit`・`tolerance`・`box` を点群と同じ意味で受ける。`map` は地図の座標系の EPSG 名と恒等変換、`height_crs` は `VerticalCSTypeGeoKey` の EPSG のコードで、座標と標高は変換しない。

`surface` に真を渡すと、同じ標高格子を点でなく地形の面（ZMS3 1.0 のメッシュ）で返す（#896、マイナーバージョン 105）。

- 頂点はセル代表点。隣り合う 4 つの格子点がどれも点にできれば、対角線で分けた 2 個の三角形、3 つなら 1 個の三角形を作る。nodata・非有限値・読めないセルは面に含めず、点と同じ `tiff.cell.dropped` で数を知らせる。三角形は上から見て反時計回りに並べる。稜線は返さない。
- `tolerance` は頂点の間隔（メートル）で、セル代表点の間隔の整数倍のうち、これ以上でもっとも細かい間隔に間引く。最後の行と列は必ず頂点にする。結果の `tolerance` は使った間隔。
- `limit` は頂点にする格子点の数の上限。超えれば間引く間隔を 2 倍ずつ広げ、格子の長い辺まで広げても超えれば何も返さず、`truncated` を真にする。
- 面は 128 間隔四方の区画ごとに、1 つの要素・塊・メッシュにする。要素の ID は区画の初めの格子点の行と列の `r<行>c<列>`、クラスは `dem`。隣の区画とは縁の頂点を共有する。`box` は区画の範囲が重なる要素を選ぶ。色は読み手が決める代替色。
- 座標系と高さの基準は点と同じく変換しない。

経緯度座標系の DEM と、DEM でない GeoTIFF（オルソ画像など）の `scene3d` は、これまでどおり `GeoModel` の地物の道を通る。外枠の `Form::Area` は高さを持たないので、形を除いた診断を返す。これらには `surface` を指定できない。

## TIFF とワールドファイル・GeoTIFF の書き出し

`open.world_file` に `{"input":"map.tfw","crs":6677}` を渡すと、先頭ページの表示画素に TFW のアフィン変換を適用します。`input` はあらかじめ登録した入力名です。TFW には左上画素の中心と、列・行の増分があり、回転・せん断も指定できます。埋め込みの変換がある場合は指定した TFW を優先します。`crs` は任意で、省略時は元の水平 EPSG を使います。TFW 単独で座標系を推定しません。[GDAL の World File 仕様](https://gdal.org/en/stable/drivers/raster/wld.html)

`raster` の `format` は既定の `png`、`tiff`、`geotiff` から選びます。TIFF の L1 ページを直接書き分ける経路です。`page` は 1 始まり、`window` は向きを反映したページの左上から数える `column`・`row`（0 始まり）と `width`・`height` です。省略すればページ全体を出します。

- `tiff` は元の標本型・ビット深さ・各画素の値・色表・アルファ・NoData を保つ無圧縮 TIFF と、切り出した左上の画素中心に合わせた TFW を返します。画像は `blob`、TFW は `world_file_blob` で取り出し、同じ基底名の `.tif` と `.tfw` に保存します。TIFF と TFW の組には CRS が入らないため、受け手で座標系を指定します。
- `geotiff` は単バンドの標高格子を Float32 に丸めます。元の水平 EPSG・既知の鉛直 EPSG・セル基準・アフィンを格納し、欠損セルは NaN と `GDAL_NODATA` にそろえます。水平座標系が不明な格子や、Float32 の有限範囲を超える標高は診断して停止します。
- 出力は選んだページ 1 枚の無圧縮ストリップです。元の文書と ID は保ちます。切り出し範囲と出力バイト数を確かめて予算を適用し、失敗・予算超過・中断時に部分出力は登録しません。リサンプリング・座標系変換、元ファイルの任意の追加タグの保存、BigTIFF・JPEG 圧縮の出力は対象外です。

## 確かめた度合い

| 形式 | 向き | 段 |
| --- | --- | --- |
| `tiff` | 読み | `application` |
| `tiff` | 書き | `application` |

段の意味は[形式台帳の書き方](../../formats/README.md#確かめた度合い)に、根拠は[形式と権利の一覧](README.md#format-tiff)にあります。

- 単体テスト（`crates/zumen-tiff/tests/tiff.rs`）で、両エンディアン・複数 IFD・循環 IFD・ストリップとタイル・Chunky と Planar・全対応圧縮方式と `Predictor=2`・全対応色空間とビット深さ・GeoTIFF の座標変換（`PixelIsArea`・`PixelIsPoint`）・`Drawing2D`・`GeoModel`・`PointCloud` への持ち上げ・`raster` の PNG 出力と縮小・展開爆弾に対する `DecodedBytes` 予算停止・決定性を確かめた。
- 外部実装との照合テスト（`crates/zumen-tiff/tests/external.rs`・`xtask/verify/tiff/verify.py`）で、Pillow 13.0.0 と tifffile 2026.11.12 が生成した各圧縮方式（無圧縮・PackBits・LZW・Deflate・CCITT Group 4）・タイル配置・16 ビット RGB・複数ページ・GeoTIFF オルソ・Float32 DEM（`GDAL_NODATA` 付き）を読み、`raster` が出力した PNG の全画素、外枠座標、DEM 点群の座標と標高を照合した。

- 書き出しは公開サンプル 5 件の第 1 ページの切り出しと、回転・せん断のある合成格子の 4 組を GDAL 3.12.2 と照合し、全画素とアフィンを確認しました。Float32 GeoTIFF は欠損マスク・水平 EPSG・セル基準も一致しました。QGIS 4.4.0 の地図レンダラーで、4 出力の画素中心の色と欠損の透過が一致しました。[照合手順](../../xtask/verify/tiff/README.md#書き出した-tiff-の照合)

## 公開サンプルと外部照合（#955）

2026-11-28 に、第三者の MIT ライセンス公開 GeoTIFF サンプル 5 件（`developmentseed/geotiff-test-data` コミット `79d1c42e83e336e5922e8c71f37cec2955cc7aa8`）を `samples/tiff/` と `samples/ledger.toml` へ登録し、[公開サンプル照合キット](../../xtask/verify/tiff/README.md)（`check_samples.py`）で `zumen serve --stdio` と外部実装を突き合わせました。

- 照合に使った外部実装: `rasterio` 1.5.2（同梱 GDAL 3.12.2）・`tifffile` 2026.11.12・`Pillow` 13.0.0（Python 3.14.8）。
- 照合結果: 5 ファイル・計 10 ページ（IFD）すべてについて、RGB 8 bit タイル DEFLATE COG・`PixelIsPoint`＋`GDAL_NODATA=0`・uint16 LZW＋`Predictor=2`（リトルエンディアンおよびビッグエンディアン `MM\0*`）・グレースケール＋アルファ 3 ページ COG の全画素が最大差 0 で一致し、GeoJSON 外枠（`PixelIsPoint` の半画素シフトを含む）も GDAL と最大差 `0.0` 度で一致しました。
- 併せて、`ZUMEN_TIFF_PYTHON` 経由で `cargo test --locked -p zumen-tiff --test external` を再実行し、合成の全圧縮方式（CCITT Group 4 を含む）と Float32 DEM の一致を再確認しました。
- 2026-11-29 に QGIS 4.4.0 で公開 5 件の第 1 ページを開き、元バンド値から得た全 214,756 画素の RGBA が `raster` の PNG と一致し、EPSG:4326 の外枠も一致しました。同じ配色・範囲で元画像と TIFF＋TFW 出力を描いた地図は全画素が一致しました。[QGIS の照合手順](../../xtask/verify/tiff/README.md#公開サンプルの-qgis-照合)
- 同日、静岡県交通基盤部が公開した熱海市伊豆山の実測 UAV オルソ（2 cm、7,904 × 10,000 画素、JGD2000 平面直角 VIII 系）の TIFF・TFW を開き、原本の外枠と切り出した 2 窓の座標を GDAL 3.13.3・QGIS 4.4.0 と照合しました。TIFF＋TFW の出力と、開き直した PNG は不透明 7,225・透明 967 画素の全 RGBA が原本と一致し、QGIS での 2 窓の表示も一致しました。同じ計測の分析画像 `NF2239.tif` は 8 bit RGB の全 3 成分が同値で、数値標高の検証対象から除きました。[静岡県の公開データ](https://www.geospatial.jp/ckan/dataset/20210703-atami-dronelazer)・[配布メンバー・SHA-256・照合条件](../../xtask/verify/tiff/README.md#熱海市伊豆山の実測-uav-オルソ)
- 関東地方の衛星観測に基づく Copernicus GLO-90 の DSM（3 秒間隔、`Predictor=3`）を開き、GeoTIFF に書き出しました。GDAL 3.13.3 と QGIS 4.4.0 で第 1 ページ全 144 万セルの Float32 値がビット単位で一致しました。水平 EPSG、セルの位置、GDAL の有効マスクも一致しました。[出典と照合手順](../../xtask/verify/tiff/README.md#copernicus-glo-90-の標高格子)
