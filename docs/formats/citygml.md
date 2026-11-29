# CityGML

CityGML 2.0（台帳の `citygml_2_0`）の 3D 都市モデル（PLATEAU の製品仕様書と i-UR の拡張を含む、台帳の `plateau_5_1`）を読み、地理の領域モデルに移す規則を記録します。実装は `crates/zumen-citygml`、モデルは `crates/zumen-geo` です。API では、`open` が XML の根の `CityModel` と名前空間で見分けて開き、`geo` の op に `doc`（と、中身を見る地物の `id`）を渡して、地物の型ごとの数と地物の属性・形の要約を返します。仕様の本文とスキーマは写しません（`formats/ledger.toml`）。

## 対象

- CityGML 2.0 の名前空間（`http://www.opengis.net/citygml/2.0`）の文書。PLATEAU の 3D 都市モデルは、このバージョンで書く。CityGML 3.0 は、まだ読まない。
- 文字コードは UTF-8 と Shift_JIS を読む（`zumen-xml`）。
- 配布のアーカイブ（ZIP）は、まだ開かない。中の `.gml` を 1 つずつ開く。
- 書き戻しと書き出しは作らない（[書かない形式](https://zumen.dev/formats/#no-write)）。書き出すと、読んだバイト列をそのまま書く。PLATEAU の書きは既存のツールで足りている。PLATEAU の `.gml` を直して同じ形で返す要望か、CAD から CityGML を作る要望が来たら見直す。そのときは 2.0 より 3.0 の読みを先に考える。

## 判定

- 最初の要素が CityGML 2.0 の名前空間の `CityModel` なら CityGML とする（`Signature::XmlRoot`）。

## 座標系

- 文書で初めに `srsName` を持つ要素（ふつうは `gml:boundedBy` の `gml:Envelope`）の値を、文書の座標系にする。`srsDimension` も、その要素の値を既定にする。
- PLATEAU の EPSG:6697（JGD2011 の経緯度と JGD2011 の標高の複合）は、経緯度の座標系と JGD2011 の標高にする。ほかは `zumen-crs` の `Crs::from_name` で読む（JGD2011 の経緯度・WGS 84 の経緯度・平面直角座標系の系など）。
- 座標系がないか読めなければ、`citygml.crs.unsupported` を返し、座標系を不明にして形を移さない。地物と属性は移す。
- 座標は `srsName` の座標系の軸の順のまま読む。経緯度は（緯度・経度・標高）、平面直角座標系は（X = 北・Y = 東・標高）。3D の形の点は、地図の空間なら（東・北・標高）の順に直す。

## 地物

- `core:cityObjectMember`（と `gml:featureMember`）の子を地物にする。型は、名前空間の接頭辞をつけた元の名前（`bldg:Building`・`tran:Road` など）。接頭辞は、名前空間ごとに決めた名前（`core`・`bldg`・`tran`・`luse`・`dem`・`brid`・`tun`・`frn`・`veg`・`wtr`・`grp`・`gen`・`app`・`gml`）にし、知らない名前空間（i-UR の `uro`・`urf` など）は文書の接頭辞を使う。
- ID の規則のバージョン（`capabilities` の `id_rules`）は 1 とする。ID は `gml:id` を使い、なければ親の地物の ID と型と親の中の順の番号（`bldg_1/bldg:BuildingPart/0`）から作る。親のない地物は、型と文書の中の順の番号から作る（[ID と編集の前提条件](../../schema/README.md#id-と編集の前提条件)）。
- 地物の中の性質の子の要素で、`gml:id` を持つか LOD の形の性質を持つもの（建築物の部分・境界の面・付属物・交通の領域など）は、子の地物にし、親の地物の番号を持つ。子の地物は親の後に並ぶ。
- `gml:name` を名前にし、`gml:description` は属性にする。`gml:boundedBy` は読まない。
- 性質 `class`（`bldg:class` など）の値を、分類コードにする。

## 属性

- 文字だけを持つ性質は、接頭辞をつけた名前の属性にする。値の型は、次の順に決める。
  - `codeSpace` があればコード（一覧の名前と値の文字）。コードの一覧は読まない。
  - `uom` があれば単位つきの量。数でなければ `citygml.value.invalid` を返す。
  - `true`・`false` は真偽、`YYYY-MM-DD` は日付、先頭が 0 でない整数は整数、小数点のある数は実数。どれでもなければ文字。先頭が 0 の数字の並び（番号やコード）は、文字のままにする。
- 文字がなく `xlink:href` だけを持つ性質は、参照の文字を属性にする。
- 子の要素を持つが地物でないもの（i-UR のデータ型 `uro:BuildingDetailAttribute` など）は、葉の性質を、外の性質から `/` でつないだ名前の属性にする（`uro:buildingDetailAttribute/uro:surveyYear`）。データ型の要素の名前は入れない。
- 汎用の属性（`gen:stringAttribute`・`intAttribute`・`doubleAttribute`・`dateAttribute`・`uriAttribute`・`measureAttribute`）は、`gen:` と `name` の名前の属性にし、型は要素の種類から決める。属性の組（`gen:genericAttributeSet`）は、組の名前を `/` でつなぐ。`name` か `gen:value` がないか、値が型に合わなければ `citygml.value.invalid` を返す。

## 形

- `lod` と数字（0〜4）で始まる性質を、その LOD の形にする。中身がなく `xlink:href` だけなら、引いた先の形にする。
- `gml:Point`・`gml:MultiPoint` は点、`gml:LineString`・`gml:MultiCurve`・`gml:CompositeCurve` は線、`gml:Polygon` は面（外周と穴）にする。
- `gml:Solid`・`gml:MultiSurface`・`gml:CompositeSurface`・`gml:Shell`・`gml:Surface`・`gml:TriangulatedSurface`・`gml:Tin`・`gml:OrientableSurface` は、面の集まり（`zumen-geom3d` の `Shape::FaceSet`）にし、評価しない。`gml:Solid` だけを閉じた面の集まりにする。`gml:MultiSolid`・`gml:CompositeSolid` は、立体ごとの面の集まりにする。
- `gml:OrientableSurface` の `orientation="-"` は、輪を逆に回す。`gml:Solid` の内側の殻（`gml:interior`）は、面の集まりで表せないので `citygml.element.unsupported` を返す。
- 輪の閉じる点（初めと同じ終わりの点）は除く。点が 3 つに満たない面は `citygml.value.invalid` を返す。
- 座標は `gml:posList` と `gml:pos` を読む。点の次元は要素の `srsDimension`、なければ文書の既定（3）。値の数が次元で割り切れないか数でなければ、`citygml.value.invalid` を返す。2 次元の点は標高を持たない。
- 形の中の `xlink:href` は、同じ文書の `gml:id`（`#` のあと）を引く。ほかの文書を指すものと、ない ID は `citygml.reference.unsupported` を返す。参照は 32 段まで引く。
- 暗黙の形（`lodXImplicitRepresentation` の `core:ImplicitGeometry`）は、`relativeGMLGeometry` の面の集まりを、`transformationMatrix`（4 行 4 列、行の順）の上の 3 行と `referencePoint` の点で置く `Shape::Mapped` にする。行列の平行移動に基準点の座標を足し、座標系の単位の違いは直さない。
- ほかの GML の形（`gml:Curve` の区間など）は、`citygml.element.unsupported` を返す。

## 移さない要素

- `CityModel` の子の、地物の性質でないもの（`app:appearanceMember` など）は、`citygml.element.unsupported` を返す。見た目（テクスチャ・色）は読まない。

## 上限

- 要素の数は、地物と形の要素ごとに予算（`Elements`）で数え、座標の点の数は `Segments` で数える。

## 確かめた度合い

自作の UTF-16LE・UTF-16BE で、建物の名前・属性・形と、原本の出所の位置を検査します。未知の名前空間の日本語の接頭辞も比較します。文字コードの扱いは [XML の規則](xml.md)に従います。UTF-16 の検査範囲は `synthetic` です。

自作の Shift_JIS で、未知の名前空間の日本語の接頭辞・地物の型・属性名を Unicode で返すことを検査します。`gml:id` がない地物の ID は、従来の名前のバイト表現を ID の入力として保ちます。main `b8c101e1` で同じ自作入力から得た ID を固定値に使い、表示名の修正で ID を変えません。[適合テスト](../../bindings/conformance/cases/xml_shift_jis_geo.json)でも旧 ID から地物を取得します。型と属性名を含む適合テストの応答ハッシュは、修正後の値から決まります。この確認は `synthetic` です。

| 形式 | 向き | 段 |
| --- | --- | --- |
| `citygml` | 読み | `external` |

読みの `external` は、沼津市の公開 CityGML 2.0 の土地利用と浸水想定区域で、GDAL 3.12.4 の GML ドライバーと地物の ID・輪・軸順・標高を照らした範囲です。対象と比較した値を[下の検証結果](#公開原本の座標と-lod)に示します。段の意味は[形式台帳の書き方](../../formats/README.md#確かめた度合い)にあります。

## PLATEAU の公開原本での読み取り

[PLATEAU GIS Converter の試料の出典と利用条件](https://github.com/Project-PLATEAU/PLATEAU-GIS-Converter/blob/e1c8feff7d8ff3e132230d6c21eaed4879e4a235/nusamai-plateau/tests/data/LICENSE.txt)を確認し、無改変の CityGML 2.0 原本 3 件をリポジトリ外に置きました。main の `e11b2552` を Windows でビルドし、`zumen geo <ファイル>` と `zumen geo <ファイル> --id <gml:id>` で確かめました。

| 公開原本 | XML の最上位の地物の種類と数 | `geo` の地物総数 |
| --- | --- | --- |
| [横須賀市の建築物](https://github.com/Project-PLATEAU/PLATEAU-GIS-Converter/blob/e1c8feff7d8ff3e132230d6c21eaed4879e4a235/nusamai-plateau/tests/data/yokosuka-shi/udx/bldg/52397519_bldg_6697_op.gml) | `bldg:Building` 13 | 38 |
| [沼津市の土地利用](https://github.com/Project-PLATEAU/PLATEAU-GIS-Converter/blob/e1c8feff7d8ff3e132230d6c21eaed4879e4a235/nusamai-plateau/tests/data/numazu-shi/udx/luse/523836_luse_6668_op.gml) | `luse:LandUse` 225 | 225 |
| [沼津市の浸水想定区域](https://github.com/Project-PLATEAU/PLATEAU-GIS-Converter/blob/e1c8feff7d8ff3e132230d6c21eaed4879e4a235/nusamai-plateau/tests/data/numazu-shi/udx/fld/52385721_fld_6697_l1_op.gml) | `wtr:WaterBody` 3 | 3 |

Python の標準 XML パーサーで数えた最上位の地物の型ごとの数と、`gml:id` 241 件が `geo` の結果と一致しました。建築物の 38 件には部位・境界面と i-UR の `uro:BuildingDataQualityAttribute` 14 件を含みます。3 原本とも `gml:Envelope` の `srsName` は EPSG:6697 で、応答は経緯度 EPSG:6668 と高さ EPSG:6695 を示しました。診断は 0 件でした。

その後の `13865477` では、この 3 原本の `open`・`geo` と最上位地物 241 件の `geo(id)` を照らし、Windows ネイティブと WASI で計 247 応答がバイト単位で一致しました。建築物の `open` では `app:appearanceMember` を 1 件診断しました。[入力・診断・実行環境](https://github.com/zumen-jp/zumen/issues/504#issuecomment-6982136024)

## 公開原本の座標と LOD

上の 3 原本と、同じ配布元の[沼津市の道路](https://github.com/Project-PLATEAU/PLATEAU-GIS-Converter/blob/e1c8feff7d8ff3e132230d6c21eaed4879e4a235/nusamai-plateau/tests/data/numazu-shi/udx/tran/52385608_tran_6697_op.gml)を使いました。Python 3.14.8 の ElementTree で地物の `gml:id` と LOD を読み、面・外周・穴を文書順にたどりました。同一文書の参照を解決し、閉じる点を除いた緯度・経度・標高の 64 ビットを公開 Rust API の `GeoModel` と照合しました。

| 原本 | 形を持つ地物 | LOD ごとの形 | 面 | 頂点 |
| --- | ---: | --- | ---: | ---: |
| 横須賀市の建築物 | 23 | 0 が 14、1 が 14、2 が 12 | 1,393 | 5,277 |
| 沼津市の土地利用 | 225 | 1 が 225 | 227 | 21,859 |
| 沼津市の浸水想定区域 | 3 | 1 が 3 | 142 | 426 |
| 沼津市の道路 | 913 | 1 が 523、3 が 390 | 20,169 | 65,477 |

4 原本で地物 ID・LOD・面と輪の順序・全座標が一致しました。面と頂点の数には、親と子が同じ面を参照する場合の両方を含みます。道路の最上位地物は 549 件です。閉じる点を除くと 2 頂点しかない外周が原本に 28 件あり、親から参照した分と合わせて 56 面を除く `citygml.value.invalid` の件数も一致しました。地理モデルから取り出したこれらの値は Windows ネイティブと WASI（Node.js 24.22.2）で全バイトが一致しました。

外部の GIS 実装との照合では、土地利用と浸水の 228 地物・369 面・22,285 頂点について、GDAL の順（経度・緯度・標高）を対応づけて緯度・経度・標高を比較しました。土地利用の最大差は緯度で 7.11 × 10⁻¹⁵ 度、経度で 2.85 × 10⁻¹⁴ 度以下で、標高は一致しました。浸水は 3 成分とも一致し、標高は 10.85〜11.19 m でした。GDAL は平面の EPSG:6668 を返し、高さ基準と LOD は独立の項目として返しません。建築物・道路の値の比較先は原本の XML です。PLATEAU VIEW・QGIS での表示は未確認です。[照合手順](../../xtask/verify/citygml/README.md)
