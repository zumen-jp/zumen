# 3D Tiles 1.1

[OGC 3D Tiles 1.1 仕様（OGC 22-025r4）](https://docs.ogc.org/cs/22-025r4/22-025r4.html)および [glTF 2.0 仕様](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html)に従い、`zumen-scene3d` が既知の座標参照系を持つ建物（地図変換付き IFC）・地物（CityGML など）・点群（LAS・LAZ など）・地形（J-LandXML の TIN・GeoTIFF の DEM）から、`tileset.json` と GLB タイル群（`.glb`）を決定的に書き出します。3D Tiles の読み取りは持ちません。

## 座標系と高さ基準

- **WGS 84 ECEF と局所 ENU 座標**: 既定（`coordinate_mode = "ecef"`）では、平面直角座標系 1〜19 系（EPSG:6669〜6687）・JGD2011 / JGD2024 経緯度（EPSG:6668）・WGS 84 経緯度（EPSG:4326）・UTM（WGS 84: EPSG:32601〜32760、JGD2011: EPSG:6688〜6692）の座標を `zumen-crs` の `libm` 換算で WGS 84 地心直交座標（ECEF、メートル）へ変換します。シーンの測地重心に局所 ENU（東・北・上の右手 Z 上）接平面を置き、根タイルの `transform`（4×4 列優先変換行列）へ記録します。各コンテンツタイルは自身の中心への平行移動 `transform` を持ち、GLB 内の頂点はタイル中心からの相対座標として `f32` の桁落ちを防ぎます。
- **glTF の軸の向き**: 3D Tiles 1.1 仕様（Section 6.5.2.3）のとおり、GLB コンテンツは glTF 2.0 の Y が上（`(e, n, u) -> (e, u, -n)`）で書き出し、タイル境界体積（`boundingVolume.box`）は 3D Tiles の Z が上の局所座標で計算します。
- **不明な座標系・高さ基準の扱い**: 水平の座標参照系または高さの基準が不明、もしくは非対応（JGD2000・日本測地系など）の入力は推測せず診断（`tiles3d.crs.missing`・`tiles3d.crs.unsupported`・`tiles3d.height-datum.missing`・`tiles3d.height-datum.unsupported`）で拒みます。`coordinate_mode = "local"` を明示したときだけ、単位行列（および局所平行移動）を用いた局所 Z 上座標で書き出し、`tiles3d.crs.assumed` を記録します。
- **標高とジオイド高**: 入力が標高（T.P.、EPSG:6695・11317 など）を持つとき、利用者が渡した ISG 2.0 のジオイド格子（`geoid`）で楕円体高へ換算できます。格子を渡さず `geoid_offset` を指定したとき、または両方省略したときは近似の理由を `tiles3d.height.approximated` で診断します。

## 空間分割とタイル内容

- **決定的な四分木・八分木分割**: `quadtree`（メッシュの既定）または `octree`（点群の既定）で、`max_depth`・`max_tiles`・`max_triangles_per_tile`・`max_points_per_tile` と共有予算 `Cx` に従い決定的に分割します。親タイルの `boundingVolume`（`box` または `region`）は子タイルの実際の量子化後 `f32` 頂点からボトムアップで計算し、すべての子とコンテンツ頂点が親の境界体積に収まることを保ちます。`geometricError` は葉タイルを `0`、内部タイルと `tileset.geometricError` を単調減少で設定します。
- **メッシュタイル**: #940 と同じ純 Rust の GLB 符号化を使い、色・透明度（`BLEND`）ごとのプリミティブに加え、`include_metadata = true`（既定）では `EXT_mesh_features`（`_FEATURE_ID_0`）と `EXT_structural_metadata` のプロパティ表に `id`・`class`・`name`・階情報を保持します。
- **点群タイル**: glTF 2.0 の `POINTS` プリミティブ（`mode = 0`）で `POSITION` と色（`COLOR_0`、16 ビット正規化 `VEC4 UNSIGNED_SHORT`）を書き出し、`intensity`・`classification` を持つときは暗黙の feature ID による `EXT_mesh_features` と `EXT_structural_metadata` に格納します。

## 確かめた度合い

| 形式 | 向き | 段 |
| --- | --- | --- |
| `tiles3d` | 書き | `external` |

地図変換付き合成 IFC4（平面直角座標系 EPSG:6677・UTM EPSG:32654）・公開 IFC（`samples/ifc/text2bim/sample_model.ifc` の局所モード）・合成 CityGML 2.0（PLATEAU EPSG:6697 の `box`/`region`・WGS 84 EPSG:4326）・合成 LAS 1.2 点群（八分木 `POINTS` GLB）・合成 J-LandXML TIN・合成 GeoTIFF DEM・空タイルセットの計 10 件（GLB タイル計 26 件）を、Cesium 公式の `3d-tiles-validator` 0.6.1・Khronos 公式の `glTF-Validator` 2.0.0-dev.3.10・`CesiumJS` 1.147.0 で検証しました（詳細は [台帳](../../formats/ledger.toml)）。3D Tiles の読み取り、暗黙タイリング（`implicitTiling`）・旧 B3DM/PNTS 形式・テクスチャ・実機ブラウザーでの表示確認は対象外または未確認です。
