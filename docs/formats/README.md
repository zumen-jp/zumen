<!-- formats/ledger.toml から cargo xtask codegen で生成。直接編集しない。 -->

# 形式と権利の一覧

[権利の台帳](../../formats/ledger.toml)から生成しています。ここにあるのは実装を置く方針であり、読み書きできる形式の一覧ではありません。変更の手順は [台帳の書き方](../../formats/README.md)、図面の要素の対応は [Drawing2D の対応表](drawing2d-mapping.md)を参照してください。

- 権利: `public` は実装の公開に第三者の許諾が不要、`permission` は契約・会員・許諾が必要、`unknown` は条件が未確認です。
- 置き場所: `core` はコア、`plugin` は外部のプラグイン、`none` は実装しない方針です。
- 読み・書き: コアの実装を確かめた度合い（[台帳の書き方](../../formats/README.md#確かめた度合い)）です。`synthetic` は、仕様とテストの中で作ったファイル（書きは自前の読み取り）だけで確かめたものです。公開サンプルや受け取った図面を読んでも、値を照らしていなければ `synthetic` です。`external` は、自前で作っていないファイルを読み、外部の実装が読んだ値かファイルに添えられた値と照らしたものです（書きは、書いたファイルを外部の実装が読み、書いた値と合ったもの）。`application` は、その形式の基準になるソフトで開いて確かめたものです。確かめた方法のうちもっとも強いものを示すので、その方法で確かめたのは一部の規則だけのことがあります。範囲は形式ごとの記録と、形式の文書の「確かめた度合い」の節にあります。空欄は、その向きをコアで実装していないことを示します。
- 台帳は判断した時点の記録です。URL の到達や権利の変更は、生成時に再確認していません。

## 一覧

| キー | 名前 | 系統 | 領域 | 権利 | 置き場所 | 読み | 書き |
| --- | --- | --- | --- | --- | --- | --- | --- |
| [bcf](#format-bcf) | BCF | bcf | review | `public` | `core` | `external` | `external` |
| [bebridge](#format-bebridge) | BE-Bridge | bebridge | building | `unknown` | `none` |  |  |
| [boring](#format-boring) | ボーリング交換用データ（BED） | boring | delivery | `public` | `core` | `external` |  |
| [cedxm](#format-cedxm) | CEDXM | cedxm | building | `permission` | `none` |  |  |
| [citygml](#format-citygml) | CityGML（PLATEAU の 3D 都市モデルと i-UR を含む） | citygml | geo | `public` | `core` | `external` |  |
| [csv](#format-csv) | CSV | csv | delivery | `public` | `none` |  |  |
| [delivery](#format-delivery) | 電子納品の管理ファイル（INDEX\_C.XML・PHOTO.XML など） | delivery | delivery | `public` | `core` | `external` | `external` |
| [dwg](#format-dwg) | DWG | acad | drawing | `public` | `core` | `application` | `application` |
| [dxf](#format-dxf) | DXF | acad | drawing | `public` | `core` | `application` | `application` |
| [e57](#format-e57) | E57（ASTM E2807） | e57 | pointcloud | `public` | `core` | `external` |  |
| [express](#format-express) | EXPRESS のスキーマ（ISO 10303-11。IFC のスキーマなど） | express | building | `public` | `core` | `external` |  |
| [extdm](#format-extdm) | 拡張 DM（公共測量標準図式数値地形図データファイル） | extdm | geo | `public` | `core` | `external` |  |
| [fgd](#format-fgd) | 基盤地図情報（GML） | fgd | geo | `public` | `core` | `synthetic` |  |
| [geojson](#format-geojson) | GeoJSON | geojson | geo | `public` | `core` | `application` | `application` |
| [gltf](#format-gltf) | glTF 2.0（GLB） | gltf | building・civil・geo・pointcloud | `public` | `core` |  | `external` |
| [ids](#format-ids) | IDS（Information Delivery Specification） | ids | building | `public` | `core` | `external` |  |
| [ifc](#format-ifc) | IFC | ifc | building・civil | `public` | `core` | `external` | `application` |
| [isg](#format-isg) | ISG 形式（ジオイド高と基準面補正量の格子） | isg | geo | `public` | `core` | `external` |  |
| [jpeg](#format-jpeg) | 工事写真（JPEG と Exif・XMP） | jpeg | delivery | `public` | `core` | `external` |  |
| [jwc](#format-jwc) | JWC（Jw\_cad for DOS の図面） | jwcad | drawing | `public` | `none` |  |  |
| [jws](#format-jws) | JWS（Jw\_cad の図形） | jwcad | drawing | `public` | `none` |  |  |
| [jww](#format-jww) | JWW（Jw\_cad for Windows の図面） | jwcad | drawing | `public` | `core` | `application` | `application` |
| [kokuban](#format-kokuban) | 電子小黒板の情報と信憑性確認（改ざん検知） | jpeg | delivery | `permission` | `none` |  |  |
| [landxml](#format-landxml) | J-LandXML（LandXML 1.2 に準じた 3 次元設計データ交換標準） | landxml | civil | `public` | `core` | `external` | `external` |
| [las](#format-las) | LAS・LAZ | las | pointcloud | `public` | `core` | `external` | `external` |
| [obj](#format-obj) | Wavefront OBJ | obj | building・civil・geo・pointcloud | `public` | `core` |  | `external` |
| [par](#format-par) | TKY2JGD・PatchJGD のパラメーターのファイル（座標の補正量の格子） | par | geo | `public` | `core` | `external` |  |
| [pdf](#format-pdf) | PDF | pdf | drawing | `unknown` | `none` |  |  |
| [ply](#format-ply) | PLY（点群） | ply | pointcloud | `public` | `core` | `application` |  |
| [png](#format-png) | PNG | png | drawing | `public` | `core` |  | `external` |
| [saf](#format-saf) | SXF の属性ファイル（SAF） | sxf | drawing・delivery | `public` | `core` | `application` |  |
| [sima](#format-sima) | SIMA 共通フォーマット | sima | drawing・civil・geo | `public` | `core` | `external` | `external` |
| [stbridge](#format-stbridge) | ST-Bridge | stbridge | building | `public` | `core` | `external` | `external` |
| [stem](#format-stem) | Stem（設備機器ライブラリデータ交換仕様） | stem | building | `unknown` | `none` |  |  |
| [stl](#format-stl) | STL（バイナリ） | stl | building・civil・geo・pointcloud | `public` | `core` |  | `external` |
| [svg](#format-svg) | SVG | svg | drawing | `public` | `core` |  | `external` |
| [sxf](#format-sxf) | SXF（SFC・P21 と、それを ZIP に入れた SFZ・P2Z） | sxf | drawing | `public` | `core` | `application` | `application` |
| [tiff](#format-tiff) | TIFF・GeoTIFF | tiff | drawing・geo・pointcloud | `public` | `core` | `application` | `application` |
| [tiles3d](#format-tiles3d) | 3D Tiles 1.1 | tiles3d | building・civil・geo・pointcloud | `public` | `core` |  | `external` |
| [xlsx](#format-xlsx) | Excel の表（xlsx） | xlsx | delivery | `public` | `none` |  |  |
| [xyz](#format-xyz) | XYZ（座標を並べた点群のテキスト） | xyz | pointcloud | `public` | `core` | `external` | `external` |

## 仕様の入手先

### spec-bcf_api_3_0

- 名前: BCF-API
- 公開元: buildingSMART International
- 版: 3.0（v3.0、2021-06-18）
- 入手の条件: 無償公開
- 入手先: [BCF-API](https://github.com/buildingSMART/BCF-API/tree/release_3_0)
- 確認日: 2026-10-31
- 補足: 文書と JSON のスキーマは CC BY-ND 4.0。実装についての記述はない。2.1 のブランチには、ライセンスの記述がない

### spec-bcf_xml_2_1

- 名前: BCF-XML
- 公開元: buildingSMART International
- 版: 2.1（v2.1、2017-01-16）
- 入手の条件: 無償公開
- 入手先: [BCF-XML](https://github.com/buildingSMART/BCF-XML/tree/release_2_1)
- 確認日: 2026-10-31
- 補足: ブランチ release\_2\_1 には、ライセンスの記述がない。buildingSMART の今の説明は BCF 全体を CC BY-ND 4.0 とし、BCF-XML の LICENSE は 2022-03 に CC BY-NC-ND 4.0 から CC BY-ND 4.0 へ直された。zumen-jp/zumen#440 で、3.0 と同じ扱いで実装してよいと判断した（2026-11-02）

### spec-bcf_xml_3_0

- 名前: BCF-XML
- 公開元: buildingSMART International
- 版: 3.0（v3.0、2021-06-18）
- 入手の条件: 無償公開
- 入手先: [BCF-XML](https://github.com/buildingSMART/BCF-XML/tree/release_3_0)
- 確認日: 2026-10-31
- 補足: 文書と XSD は CC BY-ND 4.0。実装についての記述はない

### spec-bebridge_6_1

- 名前: 設備 CAD データ交換仕様 BE-Bridge
- 公開元: C-CADEC（一般財団法人建設業振興基金）
- 版: Ver.6.1（2014-04）
- 入手の条件: 無償公開
- 入手先: [設備 CAD データ交換仕様 BE-Bridge](https://www.kensetsu-kikin.or.jp/assets/img/database/database27.pdf)
- 確認日: 2026-10-24
- 補足: 最新の版ではない。最終の版は BE-Bridge Ver.7・Stem Ver.10（どちらも 2015-04）。管理は C-CADEC から建築保全センター（2015-04）、BIM ライブラリーコンソーシアム（2015-10）、BIM ライブラリ技術研究組合（BLCJ、2019-08）へ移り、BLCJ は 2026-03-30 に解散を議決した。解散の後の権利の行き先と、Ver.7 の入手先は見つからなかった（2026-11-02）

### spec-cedxm

- 名前: CEDXM ファイルフォーマット
- 公開元: 特定非営利活動法人シーデクセマ評議会
- 版: Ver. 10.00（2024-03 更新）
- 入手の条件: 会員などに限定
- 入手先: [CEDXM ファイルフォーマット](https://www.cedxm.com/)
- 確認日: 2026-11-10
- 補足: 入会案内のページは、最新版のダウンロードを会員の特典とし、非会員には配らないとする。入会は法人が主で、入会申込書を出し、入会金と年会費（それぞれ 8 万円）を払う。会員の条件（定款・会則など）は公開のページに見当たらず、入会でその条件に同意するかと、その条件が AI での利用を禁じるかは確かめられない。そのため、エージェントは本文を読まない（zumen-jp/zumen#677）。形式は place = none で、入手もしていない（zumen-jp/zumen#675）

### spec-citygml_2_0

- 名前: OGC City Geography Markup Language (CityGML) Encoding Standard（OGC 12-019）
- 公開元: Open Geospatial Consortium
- 版: 2.0（2012-04-04）
- 入手の条件: 無償公開
- 入手先: [OGC City Geography Markup Language (CityGML) Encoding Standard（OGC 12-019）](https://docs.ogc.org/is/12-019/12-019.pdf)
- 確認日: 2026-11-01

### spec-citygml_3_0_gml

- 名前: OGC City Geography Markup Language (CityGML) 3.0 Part 2: GML Encoding Standard（OGC 21-006r2）
- 公開元: Open Geospatial Consortium
- 版: 3.0（2023-06-20）
- 入手の条件: 無償公開
- 入手先: [OGC City Geography Markup Language (CityGML) 3.0 Part 2: GML Encoding Standard（OGC 21-006r2）](https://docs.ogc.org/is/21-006r2/21-006r2.html)
- 確認日: 2026-11-01
- 補足: 概念モデルは Part 1（OGC 20-010）

### spec-copc_1_0

- 名前: Cloud Optimized Point Cloud Specification
- 公開元: Hobu, Inc.
- 版: 1.0
- 入手の条件: 無償公開
- 入手先: [Cloud Optimized Point Cloud Specification](https://copc.io/)
- 確認日: 2026-11-18
- 補足: 仕様のページを読んだ。ページは All rights reserved と書き、仕様を置く GitHub のリポジトリは MIT。本文は写さない

### spec-dxf_2026

- 名前: DXF Reference
- 公開元: Autodesk
- 版: AutoCAD 2026
- 入手の条件: 無償公開
- 入手先: [DXF Reference](https://help.autodesk.com/cloudhelp/2026/ENU/AutoCAD-DXF/files/GUID-235B22E0-A567-4CF6-92D3-38A2306D73F3.htm)
- 確認日: 2026-10-24

### spec-e57_astm_e2807

- 名前: ASTM E2807 Standard Specification for 3D Imaging Data Exchange, Version 1.0
- 公開元: ASTM International
- 版: E2807-11(2026)（2026-06-05）
- 入手の条件: 有償
- 入手先: [ASTM E2807 Standard Specification for 3D Imaging Data Exchange, Version 1.0](https://store.astm.org/e2807-11r26.html)
- 確認日: 2026-11-01
- 補足: 買う。販売のページは、規格を AI で扱うことを禁じる。本文は読まない

### spec-ecma_376_5

- 名前: ECMA-376 Office Open XML File Formats
- 公開元: Ecma International
- 版: 第 5 版（Part 1 は 2016-12、Part 2 は 2021-12）
- 入手の条件: 無償公開
- 入手先: [ECMA-376 Office Open XML File Formats](https://ecma-international.org/publications-and-standards/standards/ecma-376/)
- 確認日: 2026-11-01

### spec-ed_boring_r8_2

- 名前: 地質・土質調査成果電子納品要領（ボーリング交換用データ BED0500.DTD を含む）
- 公開元: 国土交通省
- 版: 令和 8 年 2 月
- 入手の条件: 無償公開
- 入手先: [地質・土質調査成果電子納品要領（ボーリング交換用データ BED0500.DTD を含む）](https://www.cals-ed.go.jp/cri_point/)
- 確認日: 2026-11-01
- 補足: DTD は <https://www.cals-ed.go.jp/cri_dtdxml/> の boring\_R8.2.zip に入っている

### spec-ed_const_r8_2

- 名前: 工事完成図書の電子納品等要領
- 公開元: 国土交通省
- 版: 令和 8 年 2 月（令和 8 年 4 月 1 日から契約する工事に適用）
- 入手の条件: 無償公開
- 入手先: [工事完成図書の電子納品等要領](https://www.cals-ed.go.jp/cri_point/)
- 確認日: 2026-11-01
- 補足: 管理ファイルの DTD と作成例は <https://www.cals-ed.go.jp/cri_dtdxml/> に置く。頁の転載と改変を禁じるので、DTD は同梱しない

### spec-ed_design_r8_2

- 名前: 土木設計業務等の電子納品要領
- 公開元: 国土交通省
- 版: 令和 8 年 2 月
- 入手の条件: 無償公開
- 入手先: [土木設計業務等の電子納品要領](https://www.cals-ed.go.jp/cri_point/)
- 確認日: 2026-11-01

### spec-ed_eizen_r3

- 名前: 営繕工事電子納品要領・建築設計業務等電子納品要領
- 公開元: 国土交通省大臣官房官庁営繕部
- 版: 令和 3 年改定（令和 3 年 3 月 26 日、国営施第 19 号）
- 入手の条件: 無償公開
- 入手先: [営繕工事電子納品要領・建築設計業務等電子納品要領](https://www.mlit.go.jp/gobuild/gobuild_tk2_000017.html)
- 確認日: 2026-11-28
- 補足: 営繕工事（<https://www.mlit.go.jp/common/001396114.pdf>）と建築設計業務等（<https://www.mlit.go.jp/common/001396115.pdf>）の要領 PDF は同意の操作なしで公開され、表紙は国土交通省の利用ルール（<https://www.mlit.go.jp/link.html>、公共データ利用規約第 1.0 版）を参照する（適用外一覧に該当なし）。管理ファイルの DTD と XML 記入例は各要領 PDF の付属資料 1・2 に掲載される。別に、電子成果品作成支援・検査システム Ver4.2 のページ（<https://www.mlit.go.jp/gobuild/gobuild_cals_densiseikahin4.2_00001.html>、2026-03-24 公開、令和 8 年度契約向けでも令和 3 年改定が現行）のダウンロードの節に DTD・XML 記入例の ZIP があるが、同じ節にシステムをダウンロードした場合に利用許諾条件（<https://www.mlit.go.jp/common/001224071.pdf>。第三者配布・派生物の生成と配布を禁じ、AI での利用の記述はない）へ同意したとみなす旨の記載があるため、ZIP は未取得。要領 PDF 付属資料 1.2 の DRAW\_B04.DTD 印字誤りと配布 ZIP の差異は未確認

### spec-ed_photo_r5_3

- 名前: デジタル写真管理情報基準
- 公開元: 国土交通省
- 版: 令和 5 年 3 月（正誤の修正 2023-12-01）
- 入手の条件: 無償公開
- 入手先: [デジタル写真管理情報基準](https://www.cals-ed.go.jp/cri_point/)
- 確認日: 2026-11-01

### spec-exif_3_1

- 名前: CIPA DC-008 Exchangeable image file format for digital still cameras: Exif
- 公開元: 一般社団法人カメラ映像機器工業会（CIPA）
- 版: DC-008-2026（Exif 3.1、2026-01-30）
- 入手の条件: 無償公開
- 入手先: [CIPA DC-008 Exchangeable image file format for digital still cameras: Exif](https://www.cipa.jp/e/std/std-sec.html)
- 確認日: 2026-11-01
- 補足: XMP での Exif は CIPA DC-010-2026

### spec-extdm_a1_291

- 名前: 拡張ディジタルマッピング実装規約（案）改訂版（技術資料 A1-No.291）
- 公開元: 国土地理院
- 版: 平成 17 年 3 月
- 入手の条件: 無償公開
- 入手先: [拡張ディジタルマッピング実装規約（案）改訂版（技術資料 A1-No.291）](https://www.gsi.go.jp/common/000258819.pdf)
- 確認日: 2026-11-01
- 補足: 平成 20 年の作業規程の準則の改正で「公共測量標準図式数値地形図データファイル仕様」に改めた。国土地理院の技術資料は、特段の記載がなければ PDL 1.0 を準用する

### spec-extdm_furoku7

- 名前: 作業規程の準則の付録 7「公共測量標準図式」（数値地形図データファイル仕様を含む）
- 公開元: 国土地理院
- 版: 2026-02 の更新
- 入手の条件: 無償公開
- 入手先: [作業規程の準則の付録 7「公共測量標準図式」（数値地形図データファイル仕様を含む）](https://www.gsi.go.jp/gijyutukanri/gijyutukanri41018.html)
- 確認日: 2026-11-02
- 補足: 拡張 DM の今の正本。A1-No.291 の実装規約を改めたもの。技術資料は、特段の記載がなければ PDL 1.0 を準用する

### spec-fgd_dl_4_1

- 名前: 基盤地図情報ダウンロードデータファイル仕様書
- 公開元: 国土地理院
- 版: Ver4.1（2023-03-31）
- 入手の条件: 無償公開
- 入手先: [基盤地図情報ダウンロードデータファイル仕様書](https://fgd.gsi.go.jp/otherdata/spec/FGD_DLFileSpecV4.1.pdf)
- 確認日: 2026-11-01
- 補足: GML のスキーマ（JPGIS2014）も同じ所に置く。データの入手には利用者の登録が要る

### spec-fgd_dl_5_2

- 名前: 基盤地図情報ダウンロードデータファイル仕様書
- 公開元: 国土地理院
- 版: 第 5.2 版（2025-07）
- 入手の条件: 無償公開
- 入手先: [基盤地図情報ダウンロードデータファイル仕様書](https://service.gsi.go.jp/kiban/app/help/)
- 確認日: 2026-11-02
- 補足: 2025-04-01 に fgd.gsi.go.jp から service.gsi.go.jp/kiban へ移った。2025-07-31 からのデータが使う版で、座標参照系が JGD2011 から JGD2024 に変わる。GML のスキーマは Ver5.1（FGD\_GMLSchemaV5.1.zip）に対応する。service.gsi.go.jp はこの作業の環境に 403 を返すので、Internet Archive の 2025-08-14 の写しで確かめた。第 5.3 版もある

### spec-fgd_dl_5_3

- 名前: 基盤地図情報ダウンロードデータファイル仕様書
- 公開元: 国土地理院
- 版: 第 5.3 版（2026-07-31）
- 入手の条件: 無償公開
- 入手先: [基盤地図情報ダウンロードデータファイル仕様書](https://service.gsi.go.jp/kiban/app/help/)
- 確認日: 2026-11-03
- 補足: DEM 種別に 1m メッシュ（標高）を、DEM 構成点種別に海水底面・内水底面を足した版。GML のスキーマは Ver5.1（FGD\_GMLSchemaV5.1.zip）のまま。service.gsi.go.jp はこの作業の環境に 403 を返すので、Internet Archive の 2026-10-25 の写しで確かめた

### spec-geotiff_1_1

- 名前: OGC GeoTIFF Standard（OGC 19-008r4）
- 公開元: Open Geospatial Consortium
- 版: 1.1（2019-09-14）
- 入手の条件: 無償公開
- 入手先: [OGC GeoTIFF Standard（OGC 19-008r4）](https://docs.ogc.org/is/19-008r4/19-008r4.html)
- 確認日: 2026-11-13
- 補足: OGC の公開の実装標準。ログインや同意なしに無償で読め、誰もがロイヤリティなしで実装できるとする。仕様の本文は同梱しない

### spec-gltf_2_0

- 名前: glTF 2.0 Specification
- 公開元: The Khronos Group Inc.
- 版: 2.0.1
- 入手の条件: 無償公開
- 入手先: [glTF 2.0 Specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html)
- 確認日: 2026-11-28
- 補足: Khronos Group が無償で公開する 3D 形式の仕様（ISO/IEC 12113:2022 と同じ内容だが、Khronos が自ら公開する文書を読む）。仕様文書は CC-BY 4.0 で公開され、ロイヤリティフリーの実装を認める。仕様の本文は同梱しない

### spec-ids_1_0

- 名前: Information Delivery Specification（IDS）
- 公開元: buildingSMART International
- 版: 1.0.0（2024-06-03）
- 入手の条件: 無償公開
- 入手先: [Information Delivery Specification（IDS）](https://github.com/buildingSMART/IDS)
- 確認日: 2026-10-31
- 補足: 文書と XSD は CC BY-ND 4.0。実装についての記述はない

### spec-ifc_2x3_tc1

- 名前: IFC2x Edition 3 Technical Corrigendum 1
- 公開元: buildingSMART International
- 版: IFC2x3 TC1（2007）
- 入手の条件: 無償公開
- 入手先: [IFC2x Edition 3 Technical Corrigendum 1](https://standards.buildingsmart.org/IFC/RELEASE/IFC2x3/TC1/HTML/)
- 確認日: 2026-10-31
- 補足: 文書の著作権の注記は CC BY-NC-ND 4.0 で、ライセンスの外の使い方には事前の書面の同意が要るとする。実装についての記述はない。2026-10-31 はサイトが自動の取得を拒み、Internet Archive の 2026-03-27 の写しで確かめた。zumen-jp/zumen#440 で、文書もスキーマも同梱・改変せず、実体と属性の並びなどの事実だけを実装に使うので、この注記の条件に触れないと判断した

### spec-ifc_4_0_2_1

- 名前: Industry Foundation Classes Version 4.0 - Addendum 2 - Technical Corrigendum 1
- 公開元: buildingSMART International
- 版: IFC 4.0.2.1（IFC4 ADD2 TC1。ISO 16739-1:2018 と同じ内容）
- 入手の条件: 無償公開
- 入手先: [Industry Foundation Classes Version 4.0 - Addendum 2 - Technical Corrigendum 1](https://standards.buildingsmart.org/IFC/RELEASE/IFC4/ADD2_TC1/HTML/)
- 確認日: 2026-10-31
- 補足: 文書の著作権の注記は CC BY-NC-ND 4.0 で、ライセンスの外の使い方には事前の書面の同意が要るとする。実装についての記述はない。2026-10-31 はサイトが自動の取得を拒み、Internet Archive の 2026-10-12 の写しで確かめた。zumen-jp/zumen#440 で、文書もスキーマも同梱・改変せず、実体と属性の並びなどの事実だけを実装に使うので、この注記の条件に触れないと判断した

### spec-ifc_4_3_2

- 名前: IFC 4.3.2 Documentation
- 公開元: buildingSMART International
- 版: IFC 4.3.2.0（ISO 16739-1:2024 と同じ構造と意味）
- 入手の条件: 無償公開
- 入手先: [IFC 4.3.2 Documentation](https://ifc43-docs.standards.buildingsmart.org/)
- 確認日: 2026-10-24

### spec-isg_2_0

- 名前: The ISG-format (version 2.0)
- 公開元: International Service for the Geoid
- 版: 2.0（2020-06-25）
- 入手の条件: 無償公開
- 入手先: [The ISG-format (version 2.0)](https://www.isgeoid.polimi.it/Geoid/ISG_format_v20_20200625.pdf)
- 確認日: 2026-10-31

### spec-iso_10303_11_2004

- 名前: ISO 10303-11:2004 Industrial automation systems and integration — Product data representation and exchange — Part 11: Description methods: The EXPRESS language reference manual
- 公開元: ISO
- 版: 第 2 版（2004-11）。2025 年の見直しで確認され、今も有効
- 入手の条件: 有償
- 入手先: [ISO 10303-11:2004 Industrial automation systems and integration — Product data representation and exchange — Part 11: Description methods: The EXPRESS language reference manual](https://www.iso.org/standard/38047.html)
- 確認日: 2026-11-09
- 補足: ISO が PDF と冊子で売る（CHF 227）。販売のページに、実装を制限する記述はない。ISO の利用許諾（End Customer Licence Agreement、2026-05-29 の改定）は、出版物（一部を含む）へのアクセスでも同意したとし、7(b) で、別の許諾がなければ、出版物を AI・機械学習のために読み・使い・処理することを禁じる。法定のテキスト・データマイニングの例外（EU の指令 2019/790 の 4 条など）にも頼れないとする。そのため、本文は買わず（買えば利用許諾に同意する）、OBP のプレビューも読まない（zumen-jp/zumen#529・zumen-jp/zumen#677）。ISO のサイトの注記（ページの下の折りたたまれた部分）は、使う者が ISO の著作権の条件を受け入れることを前提とし、ISO Open data のものを除き、ISO の内容を機械学習・AI に使うこと（モデルの学習と、AI のツールに応答を作らせるためのアクセスと使用）を禁じ、出版物の使用と複製に書面の許諾が要るとする。販売のページなどのサイトのページは、formats/README.md の「資料を読む条件」（zumen-jp/zumen#677）のとおり、この注記によらず読む。書誌の事実は、2026-11-09 に www.iso.org のページで確かめた

### spec-iso_10303_21_2016

- 名前: ISO 10303-21:2016 Industrial automation systems and integration — Product data representation and exchange — Part 21: Implementation methods: Clear text encoding of the exchange structure
- 公開元: ISO
- 版: 第 3 版（2016-03）。2022 年の見直しで確認され、今も有効。前の版の ISO 10303-21:2002 は廃止
- 入手の条件: 有償
- 入手先: [ISO 10303-21:2016 Industrial automation systems and integration — Product data representation and exchange — Part 21: Implementation methods: Clear text encoding of the exchange structure](https://www.iso.org/standard/63141.html)
- 確認日: 2026-11-10
- 補足: 交換構造（STEP のファイル）の書き方。zumen-step が字句を読み書きし、SXF の SFC・P21 と IFC の IFC-SPF の土台にする（docs/formats/sxf.md・docs/formats/ifc.md）。ISO が売る（販売のページの形式は HTML だけで、CHF 44）。ISO の無償の規格の一覧（standards.iso.org/ittf）は閉じ、無償のものは ISO の店で 0 の価格で配るとするが、この規格は有償。販売のページに、実装を制限する記述はない。ISO の利用許諾（End Customer Licence Agreement）は、出版物（一部を含む）へのアクセスでも同意したとし、7(b) で AI・機械学習のために読むことを禁じるので、本文は買わず、プレビュー（Read sample）を含めて読まない（zumen-jp/zumen#677）。ページの下の注記は、iso\_10303\_11\_2004 の項と同じ。読む元は、学習済みの知識、SXF の仕様書（STEP AP202 サブセット編・SFC 編）と IFC の文書（IFC-SPF の説明）、寛容なライセンスの実装。zumen-step を作ったときに何を読んだかの記録はない。SXF と IFC の形式の項の specs には入れない。両形式の権利は、それぞれの仕様で判断していて、この項を足しても変えない（zumen-jp/zumen#675）。書誌の事実と注記は、2026-11-10 に www.iso.org のページを利用者のブラウザーの拡張で開いて確かめた

### spec-iso_32000_2_2020

- 名前: ISO 32000-2:2020（PDF 2.0）
- 公開元: ISO
- 版: 第 2 版（2020-12）。2026 年の見直しで確認され、今も有効
- 入手の条件: 無償公開
- 入手先: [ISO 32000-2:2020（PDF 2.0）](https://pdfa.org/sponsored-standards/)
- 確認日: 2026-11-09
- 補足: PDF Association が、Adobe・Apryse・Foxit の後援で、無償で配っている（pdfa-inc.org の店の 0 ドルの手続きで受け取る。Errata Collection 3 を含む版と、ISO/TS 32001〜32005、PDF Association の文書の束）。ISO からは買う。店の EULA は、ダウンロードかアクセスで同意したとし、個人の、1 台のコンピューターでだけ使えるライセンスで、ネットワークでの使用と、結合・翻案・翻訳・改変を禁じる。AI を名指しする条項はない。中身は ISO の出版物で、ISO の利用許諾（End Customer Licence Agreement、2026-05-29 の改定）の 7(b) は、別の許諾がなければ、出版物を AI・機械学習のために読み・使い・処理することを禁じる。無償版に ISO の利用許諾が当たるかと、手続きの画面のほかの条件、PDF の表紙の注記は確かめていない。エージェントは、利用者が条件を確かめて決めるまで本文を読まない（zumen-jp/zumen#674・zumen-jp/zumen#677）。ISO の出版物なので、ISO の OBP のプレビューも読まない（zumen-jp/zumen#677）。書誌の事実は、2026-11-09 に www.iso.org のページで確かめた

### spec-itu_t_6

- 名前: ITU-T Recommendation T.6 Facsimile coding schemes and coding control functions for Group 4 facsimile apparatus
- 公開元: ITU-T
- 版: 11/1988
- 入手の条件: 無償公開
- 入手先: [ITU-T Recommendation T.6 Facsimile coding schemes and coding control functions for Group 4 facsimile apparatus](https://www.itu.int/rec/T-REC-T.6)
- 確認日: 2026-11-13
- 補足: 無償で配る ITU-T の勧告（ISO・IEC との共同の有償文書ではない）。TIFF 6.0 の Compression = 4（CCITT Group 4）が参照する 2 次元符号化を定める。仕様の本文は同梱しない

### spec-jlandxml_1_8

- 名前: LandXML 1.2 に準じた 3 次元設計データ交換標準（案）（J-LandXML）
- 公開元: 一般社団法人 OCF（監修: 国土技術政策総合研究所）
- 版: Ver.1.8（令和 8 年 7 月）
- 入手の条件: 無償公開
- 入手先: [LandXML 1.2 に準じた 3 次元設計データ交換標準（案）（J-LandXML）](https://ocf.or.jp/j-landxml/standard/)
- 確認日: 2026-11-01
- 補足: PDF に XSD の本文を載せる。著作権と複製の記述は見当たらない。国土交通省も同じ PDF を載せる

### spec-jpeg_t81

- 名前: ITU-T T.81 Digital compression and coding of continuous-tone still images
- 公開元: ITU-T
- 版: 09/92
- 入手の条件: 有償
- 入手先: [ITU-T T.81 Digital compression and coding of continuous-tone still images](https://www.itu.int/rec/T-REC-T.81)
- 確認日: 2026-11-10
- 補足: ITU のページは、ISO・IEC との共同の文書（ISO/IEC 10918-1 と同じ）で、取り決めにより有償でだけ配る（sales@itu.int に問い合わせる）とする。無償で配る ITU-T の勧告には当たらない。訂正 1（2004-01）も有効。ITU のサイトの著作権のページは、複製に許諾が要るとするが、AI での利用を名指しする記述はない。買うときの条件は公開のページに見当たらず、AI での利用を禁じるかは確かめられないので、エージェントは本文を読まない（zumen-jp/zumen#675・zumen-jp/zumen#677）。JPEG の展開は寛容なライセンスの crate に任せ、zumen は Exif と XMP のセグメントだけを読むので、本文は要らない

### spec-jpgis_2_1

- 名前: 地理情報標準プロファイル（JPGIS）Ver.2.1 標準スキーマ
- 公開元: 国土地理院
- 版: 2.1（2009-05）
- 入手の条件: 無償公開
- 入手先: [地理情報標準プロファイル（JPGIS）Ver.2.1 標準スキーマ](https://www.gsi.go.jp/GIS/jpgis/standardSchemas2.1_2009-05/jpsRoot.xsd)
- 確認日: 2026-11-13
- 補足: SIMA の JPGIS 版 XML Schema（jsima102.xsd）が参照する空間・基本型の標準スキーマ。ログインや同意の操作なしに無償で公開されており、実装を制限する記述はない。XSD ファイル自体は同梱しない

### spec-jsima_201_2026

- 名前: JSIMA201:2026 SIMA 測量データ共通フォーマット
- 公開元: 一般社団法人日本測量機器工業会（JSIMA）
- 版: Ver.04.2（2026）
- 入手の条件: 有償
- 入手先: [JSIMA201:2026 SIMA 測量データ共通フォーマット](https://www.jsima.or.jp/jsima/index.html)
- 確認日: 2026-11-13
- 補足: 会員でない人にも書籍として頒布する（申込書を FAX で送り先払い）。頒布のページに実装を制限する記述はない。購入時の利用条件（AI での利用の可否を含む）は未確認のため、エージェントは本文を入手せず読まない（formats/README.md の「資料を読む条件」・zumen-jp/zumen#374）

### spec-jsima_jpgis_1_0_2

- 名前: 測量データ交換フォーマット SIMA XML Schema（JPGIS 版）
- 公開元: 一般社団法人日本測量機器工業会（JSIMA）
- 版: 1.0.2（2012-06、jsima102.xsd）
- 入手の条件: 無償公開
- 入手先: [測量データ交換フォーマット SIMA XML Schema（JPGIS 版）](https://www.jsima.or.jp/JSIMASchema/201004/jsima102.xsd)
- 確認日: 2026-11-13
- 補足: ログインや同意の操作なしに無償でダウンロードできる XML Schema。実装を制限する記述はない。XSD ファイル自体はリポジトリに同梱しない

### spec-jww_7_02

- 名前: Jw\_cad のデータ形式（jwdatafmt.txt）
- 公開元: Jw\_cad
- 版: Jw\_cad 7.02（データの版 700）
- 入手の条件: 無償公開
- 入手先: [Jw\_cad のデータ形式（jwdatafmt.txt）](https://www.jwcad.net/jwdatafmt.txt)
- 確認日: 2026-10-24

### spec-kokuban_jcomsia

- 名前: デジタル工事写真の小黒板情報連携機能の実装規約と信憑性確認（改ざん検知機能）
- 公開元: 一般社団法人施工管理ソフトウェア産業協会（J-COMSIA）
- 版: Ver.1.1（版の日付は確かめられない）
- 入手の条件: 会員などに限定
- 入手先: [デジタル工事写真の小黒板情報連携機能の実装規約と信憑性確認（改ざん検知機能）](https://www.jcomsia.org/kokuban)
- 確認日: 2026-11-10
- 補足: 公開の文書は見つからない。協会が検定を受けるソフトの作り手に出すものとみられる（推定）。入会案内のページは、入会に定款 6 条による入会申込書と誓約書兼同意書の提出と理事会の承認が要り、部会（年 10 万円）に参加すると部会の成果物を使えるとする（年会費は 10 万円）。誓約書兼同意書は開いておらず、成果物の利用の条件も公開のページに見当たらないので、AI での利用を禁じるかは確かめられない。そのため、エージェントは本文を読まない（zumen-jp/zumen#677）。形式は place = none で、入手もしていない（zumen-jp/zumen#675）

### spec-las_1_4_r15

- 名前: LAS Specification
- 公開元: ASPRS（American Society for Photogrammetry and Remote Sensing）
- 版: 1.4 R15（2019-07-09）
- 入手の条件: 無償公開
- 入手先: [LAS Specification](https://github.com/ASPRSorg/LAS)
- 確認日: 2026-11-01
- 補足: OGC のコミュニティ標準でもある。リポジトリにライセンスの記述はない

### spec-laz_1_4

- 名前: LAZ Specification 1.4（OGC 24-070r1）
- 公開元: Open Geospatial Consortium
- 版: 1.4（2026-09-03 公表）
- 入手の条件: 無償公開
- 入手先: [LAZ Specification 1.4（OGC 24-070r1）](https://docs.ogc.org/cs/24-070r1/24-070r1.pdf)
- 確認日: 2026-11-01
- 補足: OGC の公表は、誰でも入手して実装できるとする

### spec-ods_dwg_5_4_1

- 名前: Open Design Specification for .dwg files
- 公開元: Open Design Alliance
- 版: 5.4.1
- 入手の条件: 無償公開
- 入手先: [Open Design Specification for .dwg files](https://opendesign.com/files/guestdownloads/OpenDesign_Specification_for_.dwg_files.pdf)
- 確認日: 2026-10-24

### spec-plateau_5_1

- 名前: 3D 都市モデル標準製品仕様書（i-UR の拡張を含む）
- 公開元: 国土交通省都市局
- 版: 第 5.1 版（2026-03-31）
- 入手の条件: 無償公開
- 入手先: [3D 都市モデル標準製品仕様書（i-UR の拡張を含む）](https://www.mlit.go.jp/plateau/libraries/handbooks/)
- 確認日: 2026-11-01
- 補足: サイトの内容は PDL 1.0。CityGML 3.0 に合わせた応用スキーマの案も公開している

### spec-png_3

- 名前: Portable Network Graphics (PNG) Specification (Third Edition)
- 公開元: W3C
- 版: W3C Recommendation 24 June 2025
- 入手の条件: 無償公開
- 入手先: [Portable Network Graphics (PNG) Specification (Third Edition)](https://www.w3.org/TR/png-3/)
- 確認日: 2026-11-06
- 補足: W3C が公開する勧告。Abstract は patent-free と記し、W3C Patent Policy に従う。仕様と参照コードの本文は同梱しない

### spec-rfc_4180

- 名前: RFC 4180 Common Format and MIME Type for Comma-Separated Values (CSV) Files
- 公開元: IETF
- 版: 2005-10
- 入手の条件: 無償公開
- 入手先: [RFC 4180 Common Format and MIME Type for Comma-Separated Values (CSV) Files](https://www.rfc-editor.org/rfc/rfc4180)
- 確認日: 2026-11-01

### spec-rfc_7946

- 名前: RFC 7946 The GeoJSON Format
- 公開元: IETF
- 版: 2016-08
- 入手の条件: 無償公開
- 入手先: [RFC 7946 The GeoJSON Format](https://www.rfc-editor.org/rfc/rfc7946)
- 確認日: 2026-11-13
- 補足: IETF の標準化過程の RFC（BCP 78・IETF Trust Legal Provisions に従う）。誰でも無償で読め、実装を制限する記述はない。仕様の本文は同梱しない

### spec-seikakaitei_r7_4

- 名前: 公共測量成果改定マニュアル（国土地理院技術資料 A1-No.337）
- 公開元: 国土地理院
- 版: 令和 7 年 4 月
- 入手の条件: 無償公開
- 入手先: [公共測量成果改定マニュアル（国土地理院技術資料 A1-No.337）](https://www.gsi.go.jp/shidou/data/seikakaiteimanual.pdf)
- 確認日: 2026-11-09
- 補足: PatchJGD とその補正パラメーターで公共測量成果を補正する方法を定める。第 3 条の解説は、補正パラメーターの格子点を 3 次メッシュのコードの末位 2 桁が 00・05・50・55 のメッシュの南西の隅（緯度 150 秒・経度 225 秒の倍数）とし、補正量を秒の緯度差・経度差とメートルの標高差で表すとする。同じ地区に地震ごとのファイルが複数あれば、成果を得た時期より後のものを古い年代順に当てるとし、どのファイルを当てるかは利用者が選ぶとする。パラメーターのファイルの書式（ヘッダー・列・文字コード）は示さない（第 14 条などの入力フォーマットは、補正する点の一覧の書式）。2026-11-09 に確かめた国土地理院の技術資料の一覧は、この資料に当てはめる利用規約を区分 2 の国土地理院コンテンツ利用規約とする。一覧は <https://www.gsi.go.jp/REPORT/TECHNICAL/gsigijutsu1.htm> にある

### spec-stbridge_2_1_1

- 名前: ST-Bridge XML ファイル仕様書
- 公開元: buildingSMART Japan
- 版: ver.2.1.1（2026-04-15。公開は 2026-07-29）
- 入手の条件: 無償公開
- 入手先: [ST-Bridge XML ファイル仕様書](https://www.building-smart.or.jp/meeting/buildall/structural-design/)
- 確認日: 2026-10-24

### spec-svg_1_1

- 名前: Scalable Vector Graphics (SVG) 1.1 (Second Edition)
- 公開元: W3C
- 版: W3C Recommendation 16 August 2011
- 入手の条件: 無償公開
- 入手先: [Scalable Vector Graphics (SVG) 1.1 (Second Edition)](https://www.w3.org/TR/SVG11/)
- 確認日: 2026-11-06
- 補足: 公開された W3C 勧告。Status of This Document は W3C Patent Policy (5 February 2004) に従う作業と記す。リンク先の文書ライセンスは、実装のために一部をソフトウェアへ組み込むことを認める。仕様の本文・コードは同梱しない

### spec-sxf_3_1

- 名前: SXF Ver.3.1 仕様書
- 公開元: 国土交通省
- 版: Ver.3.1 第 2 版（2009-06）
- 入手の条件: 無償公開
- 入手先: [SXF Ver.3.1 仕様書](https://www.cals-ed.go.jp/sxf_ver3-1_specification_draft/)
- 確認日: 2026-11-02
- 補足: 本体は LZH のアーカイブ（sxf\_v31\_r2.lzh）で、概要編・STEP AP202 サブセット編・フィーチャ仕様編・共通既定義要素編・附属書（SFC 編・共通属性セット編・属性付加機構編）・実装規約の PDF を収める。属性ファイル（SAF）は属性付加機構編が定める。サイトの規約は無断の転載と改変を禁じ、HTML 以外のファイルへの直接のリンクを控えるよう求めるが、実装を制限する記述はない

### spec-sxf_display_r7_12

- 名前: SXF 表示機能及び確認機能要件書（案）
- 公開元: 国土交通省
- 版: 令和 7 年 12 月版
- 入手の条件: 無償公開
- 入手先: [SXF 表示機能及び確認機能要件書（案）](https://www.cals-ed.go.jp/sxf_ver3-1_specification_draft/)
- 確認日: 2026-10-24
- 補足: 2026-10-24 はサイトにつながらず、Internet Archive の 2026-02-04 の写しで確かめた

### spec-tiff_6_0

- 名前: TIFF Revision 6.0
- 公開元: Adobe Developers Association
- 版: Revision 6.0 Final（1992-06-03）
- 入手の条件: 無償公開
- 入手先: [TIFF Revision 6.0](https://www.itu.int/itudoc/itu-t/com16/tiff-fx/docs/tiff6.pdf)
- 確認日: 2026-11-13
- 補足: 冒頭の TIFF Specification Notice が、仕様に準拠するソフトウェアをロイヤリティなしで作る許諾を示す。ITU-T が無償で公開する PDF で確かめた。仕様の本文は同梱しない

### spec-tiles3d_1_1

- 名前: OGC 3D Tiles 1.1（OGC 22-025r4）
- 公開元: Open Geospatial Consortium
- 版: 1.1（2023-01-31）
- 入手の条件: 無償公開
- 入手先: [OGC 3D Tiles 1.1（OGC 22-025r4）](https://docs.ogc.org/cs/22-025r4/22-025r4.html)
- 確認日: 2026-11-28
- 補足: OGC が無償で公開するコミュニティ標準。ログインや同意なしに無償で読め、誰もがロイヤリティなしで非差別的に実装できるとする。仕様の本文は同梱しない

### spec-tky2jgd_2001

- 名前: 世界測地系移行のための座標変換ソフトウェア“TKY2JGD”
- 公開元: 国土地理院
- 版: 国土地理院時報 No.97（2001）、31〜57 ページ。著者は飛田幹男
- 入手の条件: 無償公開
- 入手先: [世界測地系移行のための座標変換ソフトウェア“TKY2JGD”](https://www.gsi.go.jp/common/000040231.pdf)
- 確認日: 2026-11-09
- 補足: パラメーターのファイル（TKY2JGD.par）の構造を表 2 に、例を表 1 に載せる。ヘッダーは 2 行。データの行は、3 次メッシュのコード（8 バイト）と緯度・経度の補正量（秒、9 バイトずつ）を半角の空白で区切る。格子の間隔は緯度 30 秒・経度 45 秒で、格子点は 3 次メッシュの南西の隅。補間は、点を囲む 4 つの格子点の双一次（3.3 節）。本文は写さない

### spec-xmp_2012

- 名前: XMP Specification Part 1
- 公開元: Adobe
- 版: 2012-04
- 入手の条件: 無償公開
- 入手先: [XMP Specification Part 1](https://github.com/adobe/XMP-Toolkit-SDK)
- 確認日: 2026-11-01
- 補足: XMP Specification Public Patent License で出している。ISO 16684-1:2019 は有償

## 形式ごとの根拠と記録

### format-bcf

- 名前: BCF
- 権利の根拠: 3.0 の文書と XSD・JSON のスキーマは CC BY-ND 4.0 で、実装についての記述はない（IFC 4.3 の文書と同じ扱い）。スキーマは同梱しない。2.1 にはライセンスの記述がないが、3.0 と同じ扱いにする（zumen-jp/zumen#440）。商標の注記（buildingSMART・openBIM・IFC）は BCF を挙げていない
- 仕様: [bcf\_xml\_2\_1](#spec-bcf_xml_2_1)、[bcf\_xml\_3\_0](#spec-bcf_xml_3_0)、[bcf\_api\_3\_0](#spec-bcf_api_3_0)
- 実装の根拠: spec
- 権利の根拠にした文書: [IFC4 ADD2 TC1 の文書の著作権の注記（商標の注記を含む）](https://standards.buildingsmart.org/IFC/RELEASE/IFC4/ADD2_TC1/HTML/copyright.htm)（確認日: 2026-10-31）
- サンプルの出どころ: 公開 Apache-2.0 BCF サンプル 2 点（samples/bcf/、出所とライセンスは samples/ledger.toml）
- 読みの確かめた度合い: `external`（確認日: 2026-11-28）
- 読みの確かめた範囲: 公開 Apache-2.0 BCF サンプル 2 点（samples/bcf/bcf-toolkit-super21.bcfzip・super30.bcfzip）と Smino.Bcf.Toolkit 3.2.0 で新規生成した BCF 2.1・3.0 を zumen で読み、指摘・コメント・視点の GUID と参照・値、透視と平行のカメラ、切断面（ClippingPlanes）、6/8 桁 ARGB 色（Coloring）、選択要素、可視性例外（DefaultVisibility + Exceptions）、文書参照（DocumentReference(s)）、独自 TopicStatus、未知 XML 要素・属性、4 文字コード変種（UTF-8 BOM・UTF-16LE BOM・UTF-16BE BOM・Shift\_JIS）を Smino.Bcf.Toolkit の出力と照合した（xtask/verify/bcf/read\_external.py、全 14 ケース、#956。既存の自作往復 3 ケースは check.py、#522）。BIM 製品の表示と製品書き出し BCF の再読は未確認
- 読みで使った公開サンプル: [samples/bcf/](../../samples/bcf/)
- 読みで照らした外部の実装: Smino.Bcf.Toolkit 3.2.0
- 書きの確かめた度合い: `external`（確認日: 2026-11-28）
- 書きの確かめた範囲: 自作 BCF 2.1 の編集出力と 2.1・3.0 の新規出力 3 ファイル（12 指摘・画像 4 枚、check.py、#522）に加え、公開 Apache-2.0 サンプル 2 点と Toolkit 生成 BCF 2.1・3.0 からの編集書き戻しを Smino.Bcf.Toolkit 3.2.0 で再読し、未知 XML 要素・属性・DocumentReference(s)・添付文書・documents.xml・extensions.xml・project.bcfp・BimSnippet の保持、宙ぶらりん参照の review.reference.missing 拒否、および非 UTF-8 topic 編集時の bcf.encoding.unsupported 拒否（未変更時は原本保持）を確認した（xtask/verify/bcf/read\_external.py、#956）。BIM 製品の表示は未確認（Autodesk Build 取り込み 4 件は #686）
- 書きで照らした外部の実装: Smino.Bcf.Toolkit 3.2.0
- issue: [zumen-jp/zumen#429](https://github.com/zumen-jp/zumen/issues/429)
- issue: [zumen-jp/zumen#454](https://github.com/zumen-jp/zumen/issues/454)
- issue: [zumen-jp/zumen#956](https://github.com/zumen-jp/zumen/issues/956)
- 形式の文書: [docs/formats/bcf.md](../../docs/formats/bcf.md)

### format-bebridge

- 名前: BE-Bridge
- 権利の根拠: Ver.6.1 の仕様書は公開されていて、条件の記述はない。2015-04 に建築保全センターが Stem・BE-Bridge を承継した。承継した側の条件と、最新の版の入手先は見つからなかった。管理を引き継いだ BLCJ は 2026-03-30 に解散を議決し、権利の行き先が分からない。最終の版から更新がなく、建築と設備の受け渡しは IFC へ移っているので、作らず、問い合わせもしない（2026-11-17、zumen-jp/zumen#401）
- 仕様: [bebridge\_6\_1](#spec-bebridge_6_1)
- 権利の根拠にした文書: [BIM ライブラリーコンソーシアム「BLC-BIM オブジェクト標準（Version1.0）報告書」（2018-10-04）の「1.4 Stem、BE-Bridge 等の承継」](https://blcj.or.jp/wp/wp-content/uploads/2020/03/blcj_bim_standard_v1.pdf)（確認日: 2026-10-24）
- issue: [zumen-jp/zumen#401](https://github.com/zumen-jp/zumen/issues/401)

### format-boring

- 名前: ボーリング交換用データ（BED）
- 権利の根拠: 国土交通省が要領と DTD を無償で公開している。実装を制限する記述はない。DTD は転載が禁じられているので同梱しない
- 仕様: [ed\_boring\_r8\_2](#spec-ed_boring_r8_2)
- 実装の根拠: spec
- 権利の根拠にした文書: [KuniJiban の利用規約](https://www.kunijiban.pwri.go.jp/jp/terms.html)（確認日: 2026-11-18）
- サンプルの出どころ: samples/boring/（国土地盤情報検索サイト KuniJiban の BED0210 のボーリング 1 本。規約は複製と頒布を認め、地盤情報であることの表示を求める）・テストの中で作る
- 読みの確かめた度合い: `external`（確認日: 2026-11-18）
- 読みの確かめた範囲: 国土交通省が BED0500.DTD とともに配るボーリング交換用データの作成例 1 件（地質の令和 8 年 2 月の版）を、lxml 6.1.3 に DTD で検証させ、lxml が読んだ要素の値と、コアが読む適用規格・公開フラグ・調査基本情報・位置・測地系・住所・期間・孔口標高・総削孔長・角度・方位と、地層・色調・観察記事・標準貫入試験・孔内水位の記録を照らした（crates/zumen-geology/tests/dtd.rs、#505）。external の根拠はこの作成例で、転載が禁じられているので同梱せず、利用者が入手したものを手元で読む。Shift\_JIS の対応の違う 8 字は WHATWG の側にそろえて比べた。ほかの読みは、要領とテストの中で作ったボーリング交換用データ（crates/zumen-geology/tests）で確かめた。旧版（BED0400・BED0300・BED0210）の要素の名前は各版の DTD の宣言と照らし、合成の入力で読みを確かめた。公開サンプル（KuniJiban の BED0210、Shift\_JIS）は、Python の標準の XML の読みで読んだ値と比べた（crates/zumen-geology/tests/samples.rs）。期待の値はテストに書いたもので、CI で外部の実装を動かしてはいない（#505）
- 読みで使った公開サンプル: [https://www.cals-ed.go.jp/cri\_dtdxml/](https://www.cals-ed.go.jp/cri_dtdxml/)・[samples/boring/](../../samples/boring/)
- 読みで照らした外部の実装: lxml 6.1.3
- issue: [zumen-jp/zumen#390](https://github.com/zumen-jp/zumen/issues/390)
- 形式の文書: [docs/formats/boring.md](../../docs/formats/boring.md)

### format-cedxm

- 名前: CEDXM
- 権利の根拠: 評議会の Q&amp;A は、形式を会員にだけ開示し、会員だけが使う、とする。会員は、読み書きするソフトを自由に作って売れる。実装を公開すると、会員でない人に形式を開示することになる。入会は法人が主で、入会金と年会費がそれぞれ 8 万円。オープンソースの実装は見つからない。評議会が公開の実装を認めない限り作らない（zumen-jp/zumen#401、2026-11-02）
- 仕様: [cedxm](#spec-cedxm)
- 権利の根拠にした文書: [シーデクセマ評議会の Q&amp;A](https://www.cedxm.com/about/faq/)（確認日: 2026-10-24）
- issue: [zumen-jp/zumen#401](https://github.com/zumen-jp/zumen/issues/401)

### format-citygml

- 名前: CityGML（PLATEAU の 3D 都市モデルと i-UR を含む）
- 権利の根拠: OGC が CityGML を、国土交通省が PLATEAU の製品仕様書（サイトの内容は PDL 1.0）を無償で公開している。実装を制限する記述はない。3D 都市モデルのデータの権利は各自治体にあり、測量法に注意するよう書かれているので、データは同梱しない
- 仕様: [citygml\_2\_0](#spec-citygml_2_0)、[citygml\_3\_0\_gml](#spec-citygml_3_0_gml)、[plateau\_5\_1](#spec-plateau_5_1)
- 実装の根拠: spec
- 権利の根拠にした文書: [PLATEAU のサイトポリシー](https://www.mlit.go.jp/plateau/site-policy/)（確認日: 2026-11-01）
- 照合に使う候補: PLATEAU VIEW・QGIS
- サンプルの出どころ: PLATEAU のデータ（G 空間情報センター。多くは政府標準利用規約 2.0）。大きいので ZUMEN\_SAMPLES に置く。再配布できる 5 MB 未満の公式のサンプルは見つかっていない
- 読みの確かめた度合い: `external`（確認日: 2026-11-21）
- 読みの確かめた範囲: 沼津市の公開 CityGML 2.0（土地利用・浸水）で GDAL の GML ドライバーと 228 地物の ID、369 面の輪と 22,285 頂点の軸順・標高を照合した。建築物と道路を含む 4 原本は XML から LOD と座標を別に読み、ネイティブと WASI の地理モデルの値も比較した。PLATEAU VIEW と QGIS での表示は未確認
- 読みで使った公開サンプル: [https://github.com/Project-PLATEAU/PLATEAU-GIS-Converter/blob/e1c8feff7d8ff3e132230d6c21eaed4879e4a235/nusamai-plateau/tests/data/numazu-shi/udx/luse/523836\_luse\_6668\_op.gml](https://github.com/Project-PLATEAU/PLATEAU-GIS-Converter/blob/e1c8feff7d8ff3e132230d6c21eaed4879e4a235/nusamai-plateau/tests/data/numazu-shi/udx/luse/523836_luse_6668_op.gml)・[https://github.com/Project-PLATEAU/PLATEAU-GIS-Converter/blob/e1c8feff7d8ff3e132230d6c21eaed4879e4a235/nusamai-plateau/tests/data/numazu-shi/udx/fld/52385721\_fld\_6697\_l1\_op.gml](https://github.com/Project-PLATEAU/PLATEAU-GIS-Converter/blob/e1c8feff7d8ff3e132230d6c21eaed4879e4a235/nusamai-plateau/tests/data/numazu-shi/udx/fld/52385721_fld_6697_l1_op.gml)
- 読みで照らした外部の実装: GDAL GML 3.12.4
- 既知の crate: nusamai-citygml・ecitygml-io
- issue: [zumen-jp/zumen#379](https://github.com/zumen-jp/zumen/issues/379)
- 形式の文書: [docs/formats/citygml.md](../../docs/formats/citygml.md)

### format-csv

- 名前: CSV
- 権利の根拠: IETF の RFC で、誰でも読める。実装を制限する記述はない
- 仕様: [rfc\_4180](#spec-rfc_4180)
- issue: [zumen-jp/zumen#391](https://github.com/zumen-jp/zumen/issues/391)
- 補足: 汎用の区切りテキストは各言語・アプリの側で扱い、コアでは実装しない

### format-delivery

- 名前: 電子納品の管理ファイル（INDEX\_C.XML・PHOTO.XML など）
- 権利の根拠: 国土交通省が要領・基準と DTD を誰でも無償で入手できる形で公開している。実装を制限する記述はない。電子納品の頁は転載と改変を禁じるので、DTD・作成例・本文は写さず同梱しない
- 仕様: [ed\_const\_r8\_2](#spec-ed_const_r8_2)、[ed\_design\_r8\_2](#spec-ed_design_r8_2)、[ed\_eizen\_r3](#spec-ed_eizen_r3)、[ed\_photo\_r5\_3](#spec-ed_photo_r5_3)
- 実装の根拠: spec
- 権利の根拠にした文書: [国土交通省 電子納品に関する要領・基準の「リンク・著作権」](https://www.cals-ed.go.jp/copyright/)（確認日: 2026-11-01）
- 照合に使う候補: 国土交通省の電子納品チェックシステム（手元でだけ使う）
- サンプルの出どころ: 再配布を認める公開サンプルは見つかっていない。国土交通省の作成例は転載が禁じられているので、リポジトリのテストの入力はテストの中で作る。作成例は、利用者が入手したものを手元で読んで DTD で照らす（xtask/verify/dtd/README.md）
- 読みの確かめた度合い: `external`（確認日: 2026-11-21）
- 読みの確かめた範囲: 国土交通省が DTD とともに配る管理ファイルの作成例 46 件（工事・業務・地質の令和 8 年 2 月の版の INDEX\_C・INDEX\_D・REGISTER 2 版・MEET・PLAN・OTHRS・REPORT・OPENREP・BORING・COREPIC・GRNDTST・OTHRFLS、電気通信設備と機械設備の工事・業務の令和 8 年 2 月の版の 27 件、測量の令和 7 年の版の SURVEY・SURV\_DOC・SURV\_KTN と、令和 4 年 3 月の版の工事の束の PHOTO・DRAWINGF・DRAWINGS）を、lxml 6.1.3 に要領の DTD で検証させ、lxml が読んだ文書型宣言と要素の順・深さ・名前・値がコアの読みとすべて合うことを確かめた（crates/zumen-delivery/tests/dtd.rs、#505）。external の根拠はこの作成例で、転載が禁じられているので同梱せず、利用者が入手したものを手元で読む。Shift\_JIS の対応の違う 8 字は WHATWG の側にそろえて比べた。ほかの読みは、要領・基準とテストの中で作った成果品と管理ファイル（crates/zumen-delivery/tests）で確かめた。機械設備の作成例のない台帳は 108 種で自作入力の文書型宣言と要素の木を lxml と照合した。受け取った成果品、電子納品チェックシステムとの照合はまだ（#505）
- 読みで使った公開サンプル: [https://www.cals-ed.go.jp/cri\_dtdxml/](https://www.cals-ed.go.jp/cri_dtdxml/)
- 読みで照らした外部の実装: lxml 6.1.3
- 書きの確かめた度合い: `external`（確認日: 2026-11-21）
- 書きの確かめた範囲: 既存の管理 XML の文字の更新と記録の追加。国土交通省の管理ファイルの作成例 46 件で、DTD が文字を許す項目の値を、文字参照にする記号と日本語を含む値にすべて置き換えて書くものと、DTD が親の中で単独の繰り返しを許す最後の子の記録を写して親の末尾に足すものを、lxml 6.1.3 が要領の DTD の検証に通し、読んだ木が書いた木と合うことを確かめた（crates/zumen-delivery/tests/dtd.rs、#505）。機械設備の作成例のない台帳 108 種も自作入力を使い、値の更新と記録の追加を各 DTD で検証した。自作の符号化・BOM 7 通りで元の範囲と宣言、ファイル参照とプロファイルの再照合、予算停止を検査した（#866）。XML 自体は Python 3.14・Expat 2.8.5 で別に照合した。コアは DTD を処理しないので、繰り返せない記録を足したり、DTD が子の要素だけを許す項目に文字を書いたりすると検証に通らない。電子納品チェックシステムでの検証はまだ
- 書きで照らした外部の実装: lxml 6.1.3
- issue: [zumen-jp/zumen#383](https://github.com/zumen-jp/zumen/issues/383)
- issue: [zumen-jp/zumen#384](https://github.com/zumen-jp/zumen/issues/384)
- issue: [zumen-jp/zumen#388](https://github.com/zumen-jp/zumen/issues/388)
- 形式の文書: [docs/formats/delivery.md](../../docs/formats/delivery.md)

### format-dwg

- 名前: DWG
- 権利の根拠: Autodesk は仕様を出していない。Open Design Alliance が公開する仕様書は、自分の責任で使うものとし、実装を制限する記述はない。DWG は Autodesk の商標。GPL の実装（LibreDWG）のソースは読まない
- 仕様: [ods\_dwg\_5\_4\_1](#spec-ods_dwg_5_4_1)
- 実装の根拠: spec・inferred・reference
- 参照した実装: [ACadSharp](https://github.com/DomCR/ACadSharp)（MIT）
- 参照した実装: [ezdwg](https://github.com/monozukuri-ai/ezdwg)（MIT）
- 照合に使う候補: ODA File Converter・DWG TrueView
- サンプルの出どころ: 公開サンプルの DWG（samples/dwg）。zumen-jp が AutoCAD 2027 で作った図面で、CC0 1.0。同じ図面を AutoCAD で書いた DXF と比べる。出所とライセンスは samples/ledger.toml・ACadSharp のテストの図面（MIT）。同じ図面を DXF にしたものと比べる・ezdwg のテストの図面（MIT）
- 読みの確かめた度合い: `application`（確認日: 2026-12-25）
- 読みの確かめた範囲: AutoCAD 2027 で作った R2000・R2004・R2013・R2018 の DWG（samples/dwg）を、AutoCAD が同じ図面から書いた DXF と比べ、オブジェクトの種類・所有者・値が合うことをテストで確かめる。R2007（AC1021）は、RS 復号・LZ77 展開・UTF-16LE 文字列ストリームの読みを合成テストと手元の AutoCAD R2007 DWG（対の DXF との表・図面モデルの比較と ACadSharp 3.8.0 での照合）で確かめた（#874）。毎晩の CI で、公開サンプルの DWG（samples/dwg）を ACadSharp 3.8.67 でも読み、画層・図形の種類と画層・モデル空間の形の値が zumen の読みと同じことと、要素にならない図形の数が移さなかったことを言う診断の件数を超えないことを確かめる（xtask/verify、#528）。公開サンプルと ACadSharp の照合は 2026-12-25 にやり直した。R2007 と AutoCAD の照合は 2026-11-13 までのもの
- 読みで使った公開サンプル: [samples/dwg/](../../samples/dwg/)
- 読みで照らした外部の実装: ACadSharp 3.8.67
- 読みで開いたソフト: AutoCAD 2027
- 書きの確かめた度合い: `application`（確認日: 2026-12-25）
- 書きの確かめた範囲: AutoCAD 2027（accoreconsole）で、AutoCAD で作った R2000・R2004・R2010・R2018 の DWG に、引出線の置き換え・変換・追加を当てて書き戻したものを開き、監査の誤りが 0 で、形・矢印・注記が当てた値と合うことを確かめた。R2004・R2010・R2013・R2018 は組み直したコンテナーも開けた（#345）。R2007（AC1021）は読み取り専用とし、変更と apply は dwg.edit.unsupported で断る（#874）。点の置き換え・変換・追加も 2026-11-02 に開いて確かめた（#342、5654dff）。2026-11-13 には、点・図形・画層・線種・文字スタイルなどを書き戻した R2000・R2004・R2013・R2018 の DWG 20 ファイルを同じソフトで開き、監査の誤りが 0 で、照らした値が当てた値と合うことを確かめた（#342・#156・#316・#723・#701・#683、18eb79ee）。種類・操作・版ごとの範囲と照らしていない値は docs/formats/dwg.md の「確かめた度合い」にある。寸法・表の書き戻し、属性の文字の位置と画面での見え方は確かめていない（#314）。R2018 で足した MTEXT の位置と幅を次の apply で変えても AutoCAD が変更前の値を読む食い違いは未解決（#880）。書き戻した DWG は、毎晩の CI で ACadSharp 3.8.67 で読み、通知が入力より増えないことと、変更で決めた形・画層・色が ACadSharp の読んだ値と合うことを確かめる（xtask/verify、#528）。ACadSharp との照合は 2026-12-25 にやり直した。AutoCAD での確認は 2026-11-13 までのもの
- 書きで照らした外部の実装: ACadSharp 3.8.67
- 書きで開いたソフト: AutoCAD 2027
- 形式の文書: [docs/formats/dwg.md](../../docs/formats/dwg.md)

### format-dxf

- 名前: DXF
- 権利の根拠: Autodesk が DXF Reference を公開している。実装を制限する記述はない。DXF と AutoCAD は Autodesk の商標
- 仕様: [dxf\_2026](#spec-dxf_2026)
- 実装の根拠: spec・inferred・reference
- 参照した実装: [ezdxf](https://ezdxf.mozman.at/)（MIT）
- 照合に使う候補: ezdxf・ODA File Converter・DWG TrueView
- サンプルの出どころ: 公開サンプルの DXF（samples/dxf・samples/dwg）。ezdxf の例は MIT、zumen-jp が AutoCAD 2027 で作った図面は CC0 1.0。出所とライセンスは samples/ledger.toml・ACadSharp のテストの図面（MIT）・ezdwg のテストの図面（MIT）・自治体などが公開する図面。再配布できるかは確かめていない
- 読みの確かめた度合い: `application`（確認日: 2026-11-13）
- 読みの確かめた範囲: AutoCAD 2027 で作った R2000〜R2018 の DXF（samples/dwg）で、レイアウトの用紙・弧長寸法・反転した切り抜きを、AutoCAD が書いた値と比べた（決定 0208・0228・0229）。TEXT の高さと位置合わせは、AutoCAD 2027 が計算した置く点と比べた（決定 0246）。R12（AC1009）と R2007（AC1021）を含む公開サンプルの DXF（samples/dxf・samples/dwg）と手元の AutoCAD R12・R2007 DXF を ezdxf 1.4.5 でも読み、画層・図形の種類・モデル空間の形の値（TEXT の位置合わせ・幅の倍率・斜体・反転を含む）が zumen の読みと同じことと、図形を黙って捨てていないことを確かめる（xtask/verify、#511・#874）
- 読みで使った公開サンプル: [samples/dxf/](../../samples/dxf/)・[samples/dwg/](../../samples/dwg/)
- 読みで照らした外部の実装: ezdxf 1.4.5
- 読みで開いたソフト: AutoCAD 2027
- 書きの確かめた度合い: `application`（確認日: 2026-11-16）
- 書きの確かめた範囲: AutoCAD 2027（accoreconsole）で、AutoCAD で作った R2000・R2004・R2010・R2018 の DXF に、引出線の置き換え・変換・追加と MULTILEADER の線の置き換えを当てて書き戻したものを開き、監査の誤りが 0 で、形・矢印・注記が当てた値と合うことを確かめた（#345）。点の置き換え・変換・追加も 2026-11-02 に開いて確かめた（#342、5654dff）。2026-11-13 には、点・図形・画層・線種・文字スタイルなどを書き戻した R2000・R2004・R2013・R2018 の DXF 18 ファイルを同じソフトで開き、監査の誤りが 0 で、照らした値が当てた値と合うことを確かめた（#342・#156・#316・#723・#683、18eb79ee）。種類・操作・版ごとの範囲と照らしていない値は docs/formats/dxf.md と docs/formats/dwg.md の「確かめた度合い」にある。寸法・表の書き戻し、属性の文字の位置と画面での見え方は確かめていない（#314）。切り抜きを持つ INSERT の削除で所有者のない拡張辞書などが残る食い違いは未解決（#881）。convert（決定 0206）で書いた DXF は、2026-11-13 に 1 回、検証キットの 46 ファイルを AutoCAD 2027（accoreconsole）で開き、監査の誤りが 0 で、要素の種類・画層・形の値が、書いた DXF の zumen の読みと合うことを確かめた（#879。変換の元の図面と同じに見えるかは、確かめていない）。書き戻した DXF と convert で書いた DXF は、毎晩の CI で ezdxf 1.4.5 で読み、書き戻しでは監査の誤りが入力より増えず変更で決めた形・画層・色が合い、convert では監査の誤りと修復が 0 で各 TABLE の宣言件数と実件数も合うことを確かめる（xtask/verify、#509・#511・#874）。空の文書の create は、2026-11-16 に既定と全 6 単位、および線・円・文字・画層を足した計 14 ファイルを ezdxf 1.4.5 で照らし、単位・表・レイアウト参照・図形が一致し、監査の誤りと修復が 0 だった（#857、xtask/verify/check\_create.py）。この作成の経路は AutoCAD で確かめていない
- 書きで照らした外部の実装: ezdxf 1.4.5
- 書きで開いたソフト: AutoCAD 2027
- 形式の文書: [docs/formats/dxf.md](../../docs/formats/dxf.md)

### format-e57

- 名前: E57（ASTM E2807）
- 権利の根拠: 仕様は ASTM が売り、実装を制限する記述はない。販売のページが規格を AI で扱うことを禁じるので、本文は読まず、寛容なライセンスの公開の実装とサンプルから読む
- 仕様: [e57\_astm\_e2807](#spec-e57_astm_e2807)
- 実装の根拠: reference
- 権利の根拠にした文書: [libE57Format-test-data の README（ライセンス）](https://github.com/asmaloney/libE57Format-test-data)（確認日: 2026-11-01）
- 参照した実装: [libE57Format](https://github.com/asmaloney/libE57Format)（BSL-1.0）
- 参照した実装: [e57（Rust）](https://github.com/cry-inc/e57)（MIT）
- 照合に使う候補: pye57 0.6.0（libE57Format）・CloudCompare
- サンプルの出どころ: samples/e57/libe57-coloured-cube-double.e57・samples/e57/libe57-coloured-cube-float.e57（libE57Format の合成立方体、CC0 1.0）
- 読みの確かめた度合い: `external`（確認日: 2026-12-28）
- 読みの確かめた範囲: libE57Format が作った公開の合成立方体 2 件（E57 1.0、座標 float64/float32、各 7680 点）を pye57 0.6.0 と照合した。点数・順序・全座標・RGB の 16 ビット換算・範囲が一致し、CRS 欠落の診断と属性の不在を確認した。公開 API の全点の応答・診断は適合テストでネイティブと wasm のハッシュを比べる。実測点群・球座標・姿勢・複数スキャン・座標系・そのほかの属性・無効点・画像・CloudCompare の表示は未確認（#504）。依存する e57 crate の読みだけを外部照合には数えない
- 読みで使った公開サンプル: [samples/e57/](../../samples/e57/)
- 読みで照らした外部の実装: pye57 0.6.0
- 既知の crate: e57
- issue: [zumen-jp/zumen#373](https://github.com/zumen-jp/zumen/issues/373)
- 形式の文書: [docs/formats/e57.md](../../docs/formats/e57.md)

### format-express

- 名前: EXPRESS のスキーマ（ISO 10303-11。IFC のスキーマなど）
- 権利の根拠: ISO が規格を売っていて、販売のページに実装を制限する記述はない。実装を制限しないと示す ISO の公式の文書は見つからなかったので、利用者が権利を判断した（zumen-jp/zumen#529、2026-11-09）。ISO の利用許諾が出版物を AI で扱うことを禁じ、出版物の一部へのアクセスでも同意したとするので、台帳の e57 と同じく、ISO の本文は買わず、OBP のプレビューも読まない（zumen-jp/zumen#677）。この台帳の作業（zumen-jp/zumen#529・zumen-jp/zumen#666・zumen-jp/zumen#677）では、本文を買わず、プレビューも読んでいないので、利用許諾（組み込みなどの権利を含めない 4 節と 6(b) を含む）に同意していない。読み取りを足した zumen-jp/zumen#450 が何を読んだかの記録はない。公開された EXPRESS のスキーマ（IFC など）と、寛容なライセンスの実装から読む。EXPRESS のスキーマは同梱しない
- 仕様: [iso\_10303\_11\_2004](#spec-iso_10303_11_2004)
- 実装の根拠: inferred
- 権利の根拠にした文書: [ISO の Licence Agreement（2026-05-29 の改定）](https://www.iso.org/terms-conditions-licence-agreement.html)（確認日: 2026-11-09）
- 文書の補足: 出版物の使用は End Customer Licence Agreement に従い、出版物（一部を含む）へのアクセス・ダウンロード・使用でも同意したとする。4 節は、許す使い方に、読み・参照することと、中身を社内の業務・製品・サービスで理解・評価・適用することを含めるとし、別の許諾がなければ、複製・配布・翻案・組み込み・デジタルの統合・派生物を作る権利は含まない。6(b) は、出版物をソフトウェア・データモデル・AI のツールなどに統合・埋め込み・符号化・構造化・変換・運用化することに、別の許諾を求める。7(b) は、別の許諾がなければ、出版物を AI・機械学習のために読み・使い・処理することを禁じ、法定のテキスト・データマイニングの例外にも頼れないとする
- 照合に使う候補: IfcOpenShell（依存にせず、別に入れて使う）
- サンプルの出どころ: buildingSMART International が公開する IFC の EXPRESS のスキーマ。Git・パッケージ・テストに入れない。テストの中で小さなスキーマを書く
- 読みの確かめた度合い: `external`（確認日: 2026-11-16）
- 読みの確かめた範囲: buildingSMART の固定コミットの IFC2X3 TC1・IFC4 ADD2 TC1・IFC4X3 ADD2 を実行時だけ取得し、同じスキーマを読んだ IfcOpenShell と 2305 実体・4455 明示属性の名前・抽象指定・上位型・順序・省略可否・直接指す型名・集まりの種別と上下限を照合した。Windows と毎晩用 CI の Linux で一致した。公開 IFC 12 件の validate では明示属性の欠落 53 件の場所・型・属性・理由が一致し、外部だけの逆属性 33 件・ヘッダー 5 件・規則 639 件を対象範囲の差として別計上した。IFC4X3 の外部入力はヘッダーの版名だけを IFC4X3\_ADD2 に変えた写し。スキーマ・全宣言・一時の IFC は同梱しない（xtask/verify/express、#663）。型の別名定義・列挙と選択の全項目・導出と逆属性の宣言・継承属性の再宣言は宣言の外部照合の対象外。型不正・集まりの違反・循環・予算・中断・破損入力は小さな自作スキーマの合成検査にとどまる。WHERE・UNIQUE・RULE は評価しない。汎用の STEP の検証や wasm の同一入力照合へは広げない
- 読みで使った公開サンプル: [https://raw.githubusercontent.com/buildingSMART/Standards-builds/dcf43f7f167b2cdf8007c1ea1ceec32de772f44f/IFC/RELEASE/IFC2x3/TC1/EXPRESS/IFC2X3\_TC1.exp](https://raw.githubusercontent.com/buildingSMART/Standards-builds/dcf43f7f167b2cdf8007c1ea1ceec32de772f44f/IFC/RELEASE/IFC2x3/TC1/EXPRESS/IFC2X3_TC1.exp)・[https://raw.githubusercontent.com/buildingSMART/Standards-builds/dcf43f7f167b2cdf8007c1ea1ceec32de772f44f/IFC/RELEASE/IFC4/ADD2\_TC1/EXPRESS/IFC4.exp](https://raw.githubusercontent.com/buildingSMART/Standards-builds/dcf43f7f167b2cdf8007c1ea1ceec32de772f44f/IFC/RELEASE/IFC4/ADD2_TC1/EXPRESS/IFC4.exp)・[https://raw.githubusercontent.com/buildingSMART/Standards-builds/dcf43f7f167b2cdf8007c1ea1ceec32de772f44f/IFC/RELEASE/IFC4\_3/HTML/IFC4X3\_ADD2.exp](https://raw.githubusercontent.com/buildingSMART/Standards-builds/dcf43f7f167b2cdf8007c1ea1ceec32de772f44f/IFC/RELEASE/IFC4_3/HTML/IFC4X3_ADD2.exp)
- 読みで照らした外部の実装: IfcOpenShell 0.9.0.post1
- issue: [zumen-jp/zumen#410](https://github.com/zumen-jp/zumen/issues/410)
- issue: [zumen-jp/zumen#529](https://github.com/zumen-jp/zumen/issues/529)
- issue: [zumen-jp/zumen#663](https://github.com/zumen-jp/zumen/issues/663)
- issue: [zumen-jp/zumen#668](https://github.com/zumen-jp/zumen/issues/668)
- issue: [zumen-jp/zumen#669](https://github.com/zumen-jp/zumen/issues/669)
- 形式の文書: [docs/formats/express.md](../../docs/formats/express.md)
- 補足: IFC をスキーマに照らしてチェックする validate と IDS の属性解決のためだけに読み、汎用 STEP・EXPRESS 処理系へは拡張しない。読み取りを足した PR（zumen-jp/zumen#450）は、参照した実装を記録していないので、実装の根拠は推定にする。寛容なライセンスの実装を参照したら、basis に reference を、references にその実装を足す

### format-extdm

- 名前: 拡張 DM（公共測量標準図式数値地形図データファイル）
- 権利の根拠: 国土地理院が実装規約を技術資料として無償で公開している。技術資料は、特段の記載がなければ公共データ利用規約（PDL 1.0）を準用する。実装を制限する記述はない
- 仕様: [extdm\_furoku7](#spec-extdm_furoku7)、[extdm\_a1\_291](#spec-extdm_a1_291)
- 実装の根拠: spec
- 権利の根拠にした文書: [国土地理院の技術資料の利用規約](https://www.gsi.go.jp/REPORT/TECHNICAL/riyoukiyaku_gijutsushiryou.html)（確認日: 2026-11-01）
- 照合に使う候補: 基盤地図情報ビューアー（拡張 DM で書き出せる。手元でだけ使う）
- サンプルの出どころ: 再配布を認める公開サンプルは見つかっていない（自治体 DM は測量法 43・44 条手続きが要るため非同梱）。テストの中で作る
- 読みの確かめた度合い: `external`（確認日: 2026-11-29）
- 読みの確かめた範囲: 実装規約とテスト内レコード（crates/zumen-extdm/tests）に加え、xtask/verify/extdm/check.py で I・M・H・E1〜E8・G・T を独立 84 バイトパーサー＋pyproj 3.8.0（3.5e-13 度以内）および Apache-2.0 の dm-converter 1.0.0（分類コード・注記・幾何種別一致）と照合するキットを整備した（#955）。牧之原市の CC BY 公開地形図（1:2,500、非測量用途は手続不要）から索引と 4 図郭をリポジトリ外で読み、1,123 要素（E1・E2・E5・E6・E7）の分類コード、座標、注記を独立パーサー・pyproj および dm-converter 1.0.0 と照合した。独立計算との差は最大 4.27e-14 度、外部実装との各座標成分の差は最大 5.0e-8 度。外部実装が閉じた E2 を面にした 1 件は輪にそろえ、E6 を始点と角度にした 1 件は始点を照合。基盤地図情報ビューアーが出力した DM は未確認（#955）
- 読みで照らした外部の実装: dm-converter 1.0.0・pyproj 3.8.0
- issue: [zumen-jp/zumen#378](https://github.com/zumen-jp/zumen/issues/378)
- issue: [zumen-jp/zumen#955](https://github.com/zumen-jp/zumen/issues/955)
- 形式の文書: [docs/formats/extdm.md](../../docs/formats/extdm.md)

### format-fgd

- 名前: 基盤地図情報（GML）
- 権利の根拠: 国土地理院がファイル仕様書と GML のスキーマを無償で公開している。実装を制限する記述はない。基盤地図情報は測量成果で、データの複製と使用には測量法の承認（基盤地図情報は無償で承認する）が要る場合があるので、データは同梱せず利用者が渡す（決定 0019 のジオイド・モデルと同じ扱い）
- 仕様: [fgd\_dl\_5\_3](#spec-fgd_dl_5_3)、[fgd\_dl\_5\_2](#spec-fgd_dl_5_2)、[fgd\_dl\_4\_1](#spec-fgd_dl_4_1)
- 実装の根拠: spec
- 権利の根拠にした文書: [国土地理院「測量成果の複製・使用承認の Q&amp;A」](https://www.gsi.go.jp/LAW/2930-qa.html)（確認日: 2026-11-01）
- 照合に使う候補: 基盤地図情報ビューアー・QGIS
- サンプルの出どころ: 利用者が国土地理院から入手したデータ。Git・パッケージ・テストに入れない。テストの中で小さな GML を作る
- 読みの確かめた度合い: `synthetic`（確認日: 2026-11-29）
- 読みの確かめた範囲: ファイル仕様書とテスト内 GML・ZIP（crates/zumen-fgd/tests）に加え、xtask/verify/fgd/check.py で合成の基本項目 4 種を pyogrio 0.13.0（GDAL 3.12.4）と誤差 0.0 度・Z 展開一致、DEM5A を MIT の gsi-dem-converter＋独立計算と標高誤差 0.0 で照合し、利用者ローカルの .xml/.zip 実データを位置引数で照合できるキットを整備した（#955）。QGIS 4.4.0 でも合成 4 種の元 GML と GeoJSON 出力の地物 ID・種別・経緯度、等高線・標高点の高さを照合した。登録制実データ・基盤地図情報ビューアーでの比較は未実施（#504）
- issue: [zumen-jp/zumen#378](https://github.com/zumen-jp/zumen/issues/378)
- issue: [zumen-jp/zumen#955](https://github.com/zumen-jp/zumen/issues/955)
- 形式の文書: [docs/formats/fgd.md](../../docs/formats/fgd.md)

### format-geojson

- 名前: GeoJSON
- 権利の根拠: IETF の RFC 7946 として無償で公開されており、BCP 78 と IETF Trust Legal Provisions に従い実装を制限する記述はない（2026-11-13 確認）。仕様の本文は同梱しない
- 仕様: [rfc\_7946](#spec-rfc_7946)
- 実装の根拠: spec
- 権利の根拠にした文書: [IETF Trust Legal Provisions Relating to IETF Documents](https://trustee.ietf.org/license-info)（確認日: 2026-11-13）
- 文書の補足: RFC 7946 の Copyright Notice が参照する IETF Trust の規定。標準の実装を制限する条項はない
- 照合に使う候補: Shapely・QGIS
- サンプルの出どころ: 公開 GeoJSON サンプル 5 件（samples/geojson/、rasterio BSD-3-Clause・Turf.js MIT・georust/geojson MIT、出所とライセンスは samples/ledger.toml）
- 読みの確かめた度合い: `application`（確認日: 2026-11-29）
- 読みの確かめた範囲: 第三者の公開 GeoJSON サンプル 5 件（samples/geojson/、FeatureCollection 7 地物＋旧版 crs の geojson.crs.dropped・穴あき MultiPolygon・MultiLineString・MultiPoint・3D 単体 Point）を Shapely 2.2.0（GEOS 3.14.1）および pyogrio 0.13.0（GDAL 3.12.4）と照合し、最大座標誤差 0.0 度・is\_valid・RFC 7946 右手則・3D Z・属性が一致した（xtask/verify/geojson/check.py、#955）。境界条件・6 種の予算・中断・決定性は単体テスト（crates/zumen-geojson/tests/geojson.rs・external.rs）でも確かめた。QGIS 4.4.0 で同じ公開 5 件（11 地物・137 頂点）を開き、往復出力と図形・XYZ・属性・CRS が一致した。256×256 の描画で着色画素の位置は全件一致、RGBA 各成分は最大 1 階調差（xtask/verify/geojson/check\_qgis.py、#955）
- 読みで使った公開サンプル: [samples/geojson/](../../samples/geojson/)
- 読みで照らした外部の実装: Shapely 2.2.0・pyogrio (GDAL) 0.13.0 (GDAL 3.12.4)
- 読みで開いたソフト: QGIS 4.4.0
- 書きの確かめた度合い: `application`（確認日: 2026-11-29）
- 書きの確かめた範囲: WGS 84・JGD2011 経緯度・JGD2011 平面直角座標系（逆投影）の GeoModel（点・線・穴あき面・右手の法則・3D 立体の面近似・属性）から書いた GeoJSON および公開 5 サンプルの書き戻しを、Shapely 2.2.0（GEOS 3.14.1）および pyogrio 0.13.0（GDAL 3.12.4）に読ませ、有効な図形（is\_valid）と座標（最大誤差 0.0 度）・向き・3D 標高・属性の一致を確かめた（xtask/verify/shapely・xtask/verify/geojson、#876・#955）。QGIS 4.4.0 で公開 5 件の往復出力を開き、原本と 11 地物の図形・137 頂点の XYZ・属性・CRS を照合した。256×256 の描画で着色画素の位置は全件一致、RGBA 各成分は最大 1 階調差（xtask/verify/geojson/check\_qgis.py、#955）
- 書きで照らした外部の実装: Shapely 2.2.0・pyogrio (GDAL) 0.13.0 (GDAL 3.12.4)
- 書きで開いたソフト: QGIS 4.4.0
- 既知の crate: geojson
- issue: [zumen-jp/zumen#504](https://github.com/zumen-jp/zumen/issues/504)
- issue: [zumen-jp/zumen#876](https://github.com/zumen-jp/zumen/issues/876)
- issue: [zumen-jp/zumen#955](https://github.com/zumen-jp/zumen/issues/955)
- 形式の文書: [docs/formats/geojson.md](../../docs/formats/geojson.md)

### format-gltf

- 名前: glTF 2.0（GLB）
- 権利の根拠: Khronos Group が仕様を無償で公開し、実装を制限していない。仕様の公開ページ（registry.khronos.org）を 2026-11-28 に確認した。仕様の本文は同梱しない
- 仕様: [gltf\_2\_0](#spec-gltf_2_0)
- 実装の根拠: spec
- 照合に使う候補: glTF-Validator・trimesh・pygltflib
- サンプルの出どころ: 書き出し専用の派生出力のため、テスト内で作った 3D シーンおよび公開 IFC・CityGML サンプルから書き出して検証する
- 書きの確かめた度合い: `external`（確認日: 2026-11-28）
- 書きの確かめた範囲: 建物（公開 IFC: samples/ifc/text2bim/sample\_model.ifc・samples/ifc/nakano/nakano\_Outside.ifc・samples/ifc/bim-whale/TallBuilding.ifc、公開 ST-Bridge: samples/stbridge/hoaryfox-sample-building.stb、合成 IFC）・地物（合成 CityGML）・地形（合成 J-LandXML TIN・合成 GeoTIFF DEM）・空シーンの計 9 件から書き出した GLB を、Khronos 公式 glTF-Validator 2.0.0-dev.3.10 で検証し全件エラー 0・警告 0・情報 0・ヒント 0 を確認した。さらに pygltflib 1.16.5 と trimesh 5.2.2 で頂点数・三角形数・単位法線・accessor の min/max・ノード名・PBR 色と透明度（BLEND）・原点移動の記録・範囲の一致を照合した（#940）。ネイティブと wasm のバイト完全一致、予算停止・中断の原子性は適合テストと単体テストで確かめた。glTF 2.0 の読み取りとテクスチャ・アニメーション・拡張の書き出し、実機 3D ビューアーでの表示確認はまだ
- 書きで照らした外部の実装: glTF-Validator 2.0.0-dev.3.10・pygltflib 1.16.5・trimesh 5.2.2
- issue: [zumen-jp/zumen#940](https://github.com/zumen-jp/zumen/issues/940)
- 形式の文書: [docs/formats/gltf.md](../../docs/formats/gltf.md)

### format-ids

- 名前: IDS（Information Delivery Specification）
- 権利の根拠: 文書と XSD は CC BY-ND 4.0 で、実装についての記述はない（IFC 4.3 の文書と同じ扱い）。XSD と、そこから生成したコードは同梱しない。照合は文書の記述から書く
- 仕様: [ids\_1\_0](#spec-ids_1_0)
- 実装の根拠: spec
- 権利の根拠にした文書: [IDS のリポジトリのライセンス（LICENSE）](https://github.com/buildingSMART/IDS/blob/development/LICENSE)（確認日: 2026-10-31）
- サンプルの出どころ: 公開 MIT IDS サンプル 3 点（samples/ids/、出所とライセンスは samples/ledger.toml）
- 読みの確かめた度合い: `external`（確認日: 2026-11-28）
- 読みの確かめた範囲: 公開第三者 MIT IDS 3 点（samples/ids/）と公開 IFC4・IFC4X3（GNI model\_9/model\_125、林野庁 wood-office-architecture）および該当合成 IFC4 の全仕様で IfcTester 0.9.0・IfcOpenShell 0.9.0.post1 と 100% 一致（未対応 0 件）。全 6 facet（entity・attribute・classification・property・material・partOf）・全制限（enumeration・pattern・bounds・length）・cardinality・minOccurs/maxOccurs を IFC2X3・IFC4・IFC4X3\_ADD2 で照合し（xtask/verify/ids/facets.py、全 10 ケース 204 仕様、#956）、IDS 1.0 仕様と IfcTester 0.9.0 の実装差 4 件（attribute SI 換算・IFCMASSMEASURE kg 基準・optional attribute の $ 許容・maxOccurs=0 の不適合一覧）と未保持項目による保守 unknown 2 件（分類親参照・Category/LayerSetName あり時の材料不一致）を要素単位で明示検証した。UTF-8・UTF-16LE・UTF-16BE の公開 IFC2X3 名前要件 6 仕様も一致（xtask/verify/ids/check.py、#522）。BIM 製品 GUI での IDS 実行・表示は未確認
- 読みで使った公開サンプル: [samples/ids/](../../samples/ids/)
- 読みで照らした外部の実装: IfcTester 0.9.0・IfcOpenShell 0.9.0.post1
- issue: [zumen-jp/zumen#411](https://github.com/zumen-jp/zumen/issues/411)
- issue: [zumen-jp/zumen#956](https://github.com/zumen-jp/zumen/issues/956)
- 形式の文書: [docs/formats/ids.md](../../docs/formats/ids.md)

### format-ifc

- 名前: IFC
- 権利の根拠: 文書は CC BY-ND 4.0 で、ライセンスの外の使い方には事前の書面の同意が要る。実装についての記述はない。buildingSMART International は、自らの検証のツールを MIT で公開している。スキーマと、そこから生成したコードは同梱しない。IFC2X3 TC1 と IFC4 ADD2 TC1 の文書は CC BY-NC-ND 4.0 だが、文書を複製・改変・頒布せず事実だけを使う実装は許諾の対象の行為に当たらない（CC 4.0 の 8(a)）。IFC 4.3 の開発リポジトリの LICENSE.md は、文書をソフトウェアの開発に使ってよいと明記し、buildingSMART の今の説明は IFC 全体を CC BY-ND 4.0 とする（zumen-jp/zumen#440、2026-11-02）。IFC は buildingSMART International の商標
- 仕様: [ifc\_4\_3\_2](#spec-ifc_4_3_2)、[ifc\_2x3\_tc1](#spec-ifc_2x3_tc1)、[ifc\_4\_0\_2\_1](#spec-ifc_4_0_2_1)
- 実装の根拠: spec
- 権利の根拠にした文書: [IFC 4.3.x の文書の表紙（ライセンスと連絡の注意）](https://github.com/buildingSMART/IFC4.x-development/blob/master/content/cover.md)（確認日: 2026-10-24）
- 権利の根拠にした文書: [IFC4 ADD2 TC1 の文書の著作権の注記（IFC2X3 TC1 も同じ文面）](https://standards.buildingsmart.org/IFC/RELEASE/IFC4/ADD2_TC1/HTML/copyright.htm)（確認日: 2026-10-31）
- 文書の補足: Internet Archive の写しで確かめた
- 権利の根拠にした文書: [buildingSMART International の Intellectual Property Policy（2021-06）](https://www.buildingsmart.org/wp-content/uploads/2021/06/bSI-Intellectual-Property-Policy.pdf)（確認日: 2026-10-31）
- 文書の補足: 実装の許諾の記述はない。Internet Archive の 2022-03-02 の写しで確かめた
- 権利の根拠にした文書: [buildingSMART International の検証のツール（validate）](https://github.com/buildingSMART/validate)（確認日: 2026-10-24）
- 照合に使う候補: IfcOpenShell（依存にせず、毎晩の CI で別に入れて使う）・buildingSMART の ifc-gherkin-rules（MIT。依存にせず、毎晩の CI で別に入れて使う）
- サンプルの出どころ: 公開サンプルの IFC 12 件（samples/ifc。林野庁・中野区・GNI BIM Dataset・BIM Whale・Text2BIM。出所とライセンスは samples/ledger.toml、#412）・許諾の要る国内の BIM ソフトの書き出しは #513 で足す
- 読みの確かめた度合い: `external`（確認日: 2026-11-11）
- 読みの確かめた範囲: 公開サンプルの IFC 12 件（samples/ifc）を建物モデルに写し、毎晩の CI で IfcOpenShell が同じファイルから読んだ値と照らす。照らすのは、実体のクラス・GlobalId・名前・所属の先と型・プロジェクトの空間への変換・開口・プロパティと数量の値（crates/zumen-ifc/tests/ifcopenshell/samples.py、#412・#512）。手元の照合では、12 件とも食い違いは 0。必要時の曲線の getter は、合成の IFC2X3 の 9 曲線・IFC4 と IFC4X3 の各 10 曲線、公開サンプル gni/model\_9 の 1 曲線で、元の属性の座標・方向の比・半径・ベクトルの大きさ・添字・区間の向き・切る位置を IfcOpenShell と照らし、食い違いは 0（crates/zumen-ifc/tests/ifcopenshell/curves.py、#419）。公開サンプルの IndexedPolyCurve 1 件を読みの external とし、自作した 29 件は synthetic の範囲で外部の実装とも照合したものとする。単位・診断・予算・幾何の評価は、この外部の曲線の照合には含めない。要素から形状表現・共有写像元をたどる L1 の getter は、合成 3 版の各 9 項目と補助レコード各 8 件、公開サンプルの柱の 6 項目と補助レコード 16 件で、参照と元の配置・写像の属性、曲線の点を IfcOpenShell と照らした（product\_shapes.py、#419）。公開の表現と写像は external、合成は synthetic の範囲で外部の実装とも照合したものとする。配置・写像・単位の適用と立体・断面の型への変換はしていない。既存の形の葉から押し出し・閉じた断面・外輪を取得する経路は、合成各版 2 件と公開の柱 1 件、計 7 件で、未適用の深さ・方向・配置と断面の名前・参照・外輪、SI 単位の名前・接頭辞を IfcOpenShell と照らし、食い違いは 0（extrusions.py、#419）。公開 1 件は external、合成 6 件は synthetic とする。配置・写像・単位の適用や自己交差・面積・形の評価、ほかの立体・断面の対応を検証した結果ではない。形の項目に直接付く面の表示は、合成各版 2 件と公開の柱 1 件、計 7 件で、色・透明度・Rendering の全属性と出所の参照を IfcOpenShell と照らし、食い違いは 0（styles.py、#419）。公開 1 件は external、合成 6 件は synthetic とする。表示・材質・レイヤ・写像による継承と反射の式は評価しない。診断と全 Kind の予算使用量はネイティブと WASI のバイト列を比較する。Building の Style 成分と形の意味値の Hash は未実装。通り芯から U/V/W 軸と曲線を取得する経路は、合成 3 Grid の 20 軸・26 曲線と公開 1 Grid の 21 軸・21 曲線で、配置と表現の参照・レイアウト・所属と順序・タグ・SameSense・曲線の元属性と共有を IfcOpenShell と照らし、食い違いは 0（grids.py、#419）。公開 1 Grid は external、合成 3 Grid は synthetic とする。単位・補助レコード・診断・予算と、配置・反転・幾何の評価は外部照合に含めない。各軸の CurveGraph 内の共有と複数軸間の同一出所を区別し、Building/Hash は未統合。別の複合 Grid の全 Part とローカル属性の所属確認、未知の属性配置の拒否、追加 Part の予算と停止位置は、合成の 3 版で native/WASI の記録を照合する synthetic の範囲。判定・インスタンスのグラフ・壊れた所の扱いと、上に記した属性以外の値は、外部の実装と照らしていない。公開サンプル 12 件は、自前のテストでも L1 で読み、変えずに書くと元のバイト列に戻ることと、写さない値の診断の code・実体のクラス・件数を確かめる（crates/zumen-ifc/tests/samples.rs）。壊れた所の扱いと ifcZIP は、仕様とテストの中で作った IFC-SPF と ifcZIP（crates/zumen-ifc/tests）だけで確かめた。許諾の要る国内の BIM ソフトの書き出しは #513 で足す
- 読みで使った公開サンプル: [samples/ifc/](../../samples/ifc/)
- 読みで照らした外部の実装: IfcOpenShell 0.9.0.post1
- 書きの確かめた度合い: `application`（確認日: 2026-12-28）
- 書きの確かめた範囲: building\_apply でプロパティ・名前・説明を変えて書いた IFC4 と IFC2X3 を IfcOpenShell で開き、変更が見え、スキーマと EXPRESS の規則の検査の誤りが増えないことを、毎晩の CI で確かめる（#482、決定 0244）。空間・通り芯・型・要素・関係を足し・除き・置き直した IFC（#897）、変更だけで作った 2 階建てとそれを直した IFC（#898）、create のひな形と合成および公開サンプルから convert した IFC（#395）の 3 版は、IfcOpenShell 0.9.0.post1 の検査（スキーマと EXPRESS の規則、buildingSMART の validate が呼ぶスキーマ検査と同じ）と GlobalId・空間の親子・配置・所属・単位・型・関係・層・開口を引いた体積の照合（crates/zumen-ifc/tests/ifcopenshell/author.py）、buildingSMART の validate が使う ifc-gherkin-rules の規則（gherkin.py）にかけ、毎晩の CI で誤りがないことを確かめる。ifc-gherkin-rules の警告は、試験の入力に座標参照系がないことの GRF003 だけを許す。公開サンプル 12 件から 3 版へ convert した 36 件も手元の IfcOpenShell 0.9.0.post1 で調べ、元の nakano 5 件が持つ IfcPositiveRatioMeasure(0.) の規則違反のほかにスキーマ・規則の誤りが 0 件なことを確かめた。公開モデル各 1 件の名前・説明・プロパティの編集は、FreeCAD 1.1.4 で IFC4 と IFC2X3 の値・形・配置・対象外の壁を照らした。同じ視点の表示は一致し、読み込み時の誤りと警告は増えず、再保存をキットで読み直した差は両版とも 0 件。IFC4 は FZKViewer でも確認した（#526）。さらに新規作成（create + building\_apply）の 2 階建て 3 版（IFC2X3・IFC4・IFC4X3\_ADD2、計 9 件）と convert 出力 10 件（新規作成 IFC4・GNI model\_9・Text2BIM・ST-Bridge hoaryfox-sample-building からの 3 版変換）を IfcOpenShell 0.9.0.post1（express\_rules=True、全 19 件で誤り 0・警告 0、形状・配置・材料・プロパティ・数量・決定性一致）と FreeCAD 1.1.4（Native IFC・同梱 IfcOpenShell 0.8.4、新規作成 6 件＋変換 10 件の階層・OCCT 立体数・体積・外形寸法・版間一致と、新規作成 6 件の FreeCAD 再保存→author.py observe 往復差 0 件）で照合した（xtask/verify/ifc/external/author\_convert\_check.py、#956）。FZKViewer・Revit・Archicad の GUI での新規作成・変換・IFC4X3 表示は未導入のため残件。ifc-gherkin-rules との照合は 2026-12-28 にやり直した。FreeCAD での確認は 2026-11-28、FZKViewer での確認は 2026-11-16 までのもの
- 書きで照らした外部の実装: IfcOpenShell 0.9.0.post1・ifc-gherkin-rules 60ae91f02a9aea6fa96f9bcf123c186de89a94f8（IfcOpenShell 0.8.5 で動かす。buildingSMART/validate e440689006ffc55d8b3b81097bed7f339ff10fef と同じスキーマ・規則検査）
- 書きで開いたソフト: FreeCAD 1.1.4・FZKViewer 6.5.1 Build 2587
- 形式の文書: [docs/formats/ifc.md](../../docs/formats/ifc.md)

### format-isg

- 名前: ISG 形式（ジオイド高と基準面補正量の格子）
- 権利の根拠: ISG が書式の文書を公開している。実装を制限する記述はない。国土地理院のジオイド・モデル（JPGEO2024 など）は基本測量の測量成果で、複製と使用に測量法の承認が要る場合があるので、同梱せず利用者が渡す（決定 0019）
- 仕様: [isg\_2\_0](#spec-isg_2_0)
- 実装の根拠: spec
- 権利の根拠にした文書: [「ジオイド2024日本とその周辺」と「基準面補正パラメータ」の説明書（2026 年 4 月）](https://www.gsi.go.jp/common/000277542.pdf)（確認日: 2026-10-31）
- 照合に使う候補: 国土地理院のジオイド高計算サービス（ジオイド2024日本とその周辺）・国土地理院の内挿計算プログラム（geoidcalc。ISG 形式のモデルと一緒に配られる）
- サンプルの出どころ: 利用者が国土地理院から入手したジオイド・モデル。Git・パッケージ・テストに入れない
- 読みの確かめた度合い: `external`（確認日: 2026-11-20）
- 読みの確かめた範囲: 国土地理院のジオイド高・基準面補正量・統合の 3 モデルを読み、内挿計算プログラムと各 43 点で照合した。値を比べた点はすべて 0.1 mm 以内で合った。ジオイド高の外周の 4 点では、外周を含める zumen だけが値を返した。モデル別の件数と最大差は docs/formats/crs.md の「内挿計算プログラムとの照合」にある（#438）。ほかのヘッダーの表記、壊れた入力と予算の扱いは合成の格子で確かめた
- 読みで使った受け取った図面: 国土地理院の ISG 形式のモデル 3 件
- 読みで照らした外部の実装: 国土地理院の内挿計算プログラム geoidcalc\_win64 1.3.1
- 形式の文書: [docs/formats/crs.md](../../docs/formats/crs.md)

### format-jpeg

- 名前: 工事写真（JPEG と Exif・XMP）
- 権利の根拠: Exif は CIPA が、XMP は Adobe が無償で公開している。JPEG の ITU-T T.81 は有償だが実装の制限はなく、画素の展開は寛容なライセンスの crate に任せ、zumen は Exif と XMP のセグメントだけを読む
- 仕様: [jpeg\_t81](#spec-jpeg_t81)、[exif\_3\_1](#spec-exif_3_1)、[xmp\_2012](#spec-xmp_2012)
- 実装の根拠: spec
- サンプルの出どころ: 個人情報（氏名・住所・連絡先・機種の番号など）を含まないよう、テストの中で作るか、CC0 などで公開された写真を入れる。位置は公の施設のものに限る
- 読みの確かめた度合い: `external`（確認日: 2026-11-18）
- 読みの確かめた範囲: Wikimedia Commons の CC0 の写真 1 件（iPhone 6s の Exif・GPS と GIMP 2.10 の XMP）を、Pillow 13.0.0 で読んだ Exif の値と、Pillow が取り出した XMP のパケットを Python の Expat で読んだ値と照らした（crates/zumen-photo/tests/external.rs、#505）。画素数・向き・撮影の日時・作り手と型・GPS の位置・高さ・向きと基準・測地系と、XMP の名前空間・名前・値を比べた。external の根拠はこの公開サンプル。テストの中で作った 4 つの JPEG（II と MM、南西、海面より下、時差、緯度だけ、UTF-8 でない値、配列・入れ子・空白の XMP）も同じく照らした。XMP の性質の選び方（属性・文字だけの子・配列の最初の項目）は zumen の規則で、Python の側で同じ規則を書いて照らしている。電子小黒板の写真・拡張の XMP・縮小画像の IFD・MakerNote・基準になるソフトとの照合はまだ（#505）
- 読みで使った公開サンプル: [samples/jpeg/](../../samples/jpeg/)
- 読みで照らした外部の実装: Pillow 13.0.0
- issue: [zumen-jp/zumen#387](https://github.com/zumen-jp/zumen/issues/387)
- 形式の文書: [docs/formats/jpeg.md](../../docs/formats/jpeg.md)

### format-jwc

- 名前: JWC（Jw\_cad for DOS の図面）
- 権利の根拠: 公式の説明は見つからない。今の Jw\_cad も開いて保存できる形式。実装を制限する記述はない
- 仕様: 登録なし
- 補足: 今の Jw\_cad で JWW に変換できるため、コアでは実装しない

### format-jws

- 名前: JWS（Jw\_cad の図形）
- 権利の根拠: 公式の説明は見つからない。Jw\_cad の掲示板に投稿された説明（版 2.30）がある。実装を制限する記述はない
- 仕様: 登録なし
- 補足: 単体の図面交換形式ではなく Jw\_cad 内の登録図形のため、コアでは実装しない。掲示板の説明: <https://www.jwcad.net/log/consult2/consult2-0610-12/thread17752.htm>

### format-jww

- 名前: JWW（Jw\_cad for Windows の図面）
- 権利の根拠: Jw\_cad が、データ形式の説明を公開している。実装を制限する記述はない
- 仕様: [jww\_7\_02](#spec-jww_7_02)
- 実装の根拠: spec・reference
- 参照した実装: [ezjww](https://github.com/monozukuri-ai/ezjww)（MIT）
- 照合に使う候補: Jw\_cad
- サンプルの出どころ: Jw\_cad に付くサンプル・ezjww のリポジトリにある図面
- 読みの確かめた度合い: `application`（確認日: 2026-12-25）
- 読みの確かめた範囲: 公開サンプルの JWW（samples/jww/ezjww-geometry.jww）とテストの中で作った JWW を毎晩の CI で ezjww 0.8.1 でも読み、レイヤ・要素の種類（円ソリッドを含む）・線と点と円と円弧の形・黙って捨てない診断の場所が zumen の読みと合うことを確かめる（xtask/verify、#528・#874）。受け取った図面（JWW 10 件）と公開サンプルを読んで図面モデルに移し、書き戻して読み直せることもテスト（crates/zumen-jww/tests/samples.rs）で確かめた（#289）。Jw\_cad 10.3.6.0 が書いた JWW の 2 点について、線分の始点からの位置・印番号・回転・倍率を公開 API で読んで照合した（#342）。ezjww との照合は 2026-12-25 にやり直した。Jw\_cad での確認は 2026-11-21 までのもの
- 読みで使った公開サンプル: [samples/jww/](../../samples/jww/)
- 読みで使った受け取った図面: JWW 10 件
- 読みで照らした外部の実装: ezjww 0.8.1
- 読みで開いたソフト: Jw\_cad 10.3.6.0
- 書きの確かめた度合い: `application`（確認日: 2026-12-25）
- 書きの確かめた範囲: テストの中で作った JWW と受け取った図面に書き戻し、自前の読み取りで読み直して、変えた要素が求めた値になることを確かめた。毎晩の CI で、テストの中で作った JWW に点・線分・円・円弧を足して書き戻したファイルを ezjww 0.8.1 で読み、変更で決めた形・レイヤ・ペンの番号が、ezjww の読んだ値と合うことを確かめる（xtask/verify、#528・#702）。従来の編集の外部照合は追加の書き戻しを対象とする。普通点と記号点を書き戻した JWW を Jw\_cad 10.3.6.0 で開き、座標の出力で位置・記号の番号・角度・倍率を照合した（#342）。新しい JWW 700 への変換（#360）は、合成 DXF の線・円・円弧・折れ線を分けた線分・文字・点、RGB・線幅・レイヤと線種の番号を ezjww 0.8.1 と照らす（xtask/verify/check\_convert\_cad.py）。破線の列は ezjww の API が返さず、自前の再読で確かめる。実機の表示は未確認。ezjww との照合は 2026-12-25 にやり直した。Jw\_cad での確認は 2026-11-21 までのもの
- 書きで照らした外部の実装: ezjww 0.8.1
- 書きで開いたソフト: Jw\_cad 10.3.6.0
- 形式の文書: [docs/formats/jww.md](../../docs/formats/jww.md)

### format-kokuban

- 名前: 電子小黒板の情報と信憑性確認（改ざん検知）
- 権利の根拠: J-COMSIA の実装規約は公開されておらず、協会の会員か検定を受けるソフトの作り手に出すものとみられる。改ざん検知は SHA-256 のハッシュを使うとだけ公開している。zumen は規約を持たない。実務の確認は検定に合格したソフトで行うので、zumen は改ざんの検知を作らず、問い合わせもしない。小黒板の情報の読み取りは Exif・XMP の読み取り（zumen-jp/zumen#387）で扱う（2026-11-17、zumen-jp/zumen#389）
- 仕様: [kokuban\_jcomsia](#spec-kokuban_jcomsia)
- 権利の根拠にした文書: [J-COMSIA の合格ソフトの一覧（信憑性確認の Ver.1 と Ver.1.1）](https://www.jcomsia.org/kokuban/software/?v=2)（確認日: 2026-11-01）
- 権利の根拠にした文書: [J-COMSIA の入会の案内](https://www.jcomsia.org/nyukai/)（確認日: 2026-11-01）
- 照合に使う候補: J-COMSIA の信憑性チェックツール（利用の登録が要る）
- issue: [zumen-jp/zumen#389](https://github.com/zumen-jp/zumen/issues/389)

### format-landxml

- 名前: J-LandXML（LandXML 1.2 に準じた 3 次元設計データ交換標準）
- 権利の根拠: OCF と国土交通省が仕様の PDF を誰でも無償で入手できる形で公開している。実装を制限する記述はない。元の LandXML 1.2 のスキーマは同梱しない
- 仕様: [jlandxml\_1\_8](#spec-jlandxml_1_8)
- 実装の根拠: spec
- 照合に使う候補: 国土交通省の基準に対応した 3 次元設計データの閲覧ソフト（iLEX など。手元でだけ使う）
- サンプルの出どころ: Apache-2.0 の公開 LandXML 1.2 サンプル 3 件（samples/landxml/、出所とライセンスは samples/ledger.toml）・農林水産省の公開 J-LandXML 2 原本（01\_hojo-seichi.xml・02\_douro-keihan.xml、配布元 URL を参照）
- 読みの確かめた度合い: `external`（確認日: 2026-11-28）
- 読みの確かめた範囲: 農林水産省の 2 原本（01\_hojo-seichi.xml および V-nasClair 書き出しの 02\_douro-keihan.xml）について、座標系・3 路線の平面線形・縦断・AlignPIs・CgPoints・ProfSurf・SuperelevationConfig・横断 135 測点・Roadways 3 件・TIN 4 面（900 頂点・1,493 面）を独立 XML 解析と照合し誤差 0.0 m で一致した（xtask/verify/landxml/check\_full.py、#955）。さらに Apache-2.0 の公開 LandXML 1.2 サンプル 3 件（samples/landxml/kotin-{spirals,profile,crosssects}.xml）を SciPy 1.18.1 数値積分および XML 添付の &lt;End&gt; 座標と照合し、クロソイド・ブロス・コサイン 17 点が 8.5e-7 m 以内、縦断 40 点が誤差 0.0、横断 6 測点・8 線・20 点が一致した。片勾配・IP・基準点・地盤縦断・横断属性・高さ基準・Roadways の細部・予算・native/wasm 一致は自作の入力でも確かめた。Autodesk Civil 3D・iLEX・V-nasClair などの実機ソフト対話照合は未実施（#504・#955）
- 読みで使った公開サンプル: [samples/landxml/](../../samples/landxml/)・[https://www.maff.go.jp/j/nousin/sekkei/01\_hojo-seichi.xml](https://www.maff.go.jp/j/nousin/sekkei/01_hojo-seichi.xml)・[https://www.maff.go.jp/j/nousin/sekkei/02\_douro-keihan.xml](https://www.maff.go.jp/j/nousin/sekkei/02_douro-keihan.xml)
- 読みで照らした、ファイルに添えられた値: KoTIN spirals.xml の SpiralReference 終点座標（samples/landxml/kotin-spirals.xml）・農林水産省 01\_hojo-seichi.xml・02\_douro-keihan.xml（V-nasClair 書き出し）の全要素・TIN・断面・Roadways 原本値
- 読みで照らした外部の実装: SciPy 1.18.1
- 書きの確かめた度合い: `external`（確認日: 2026-11-29）
- 書きの確かめた範囲: 1.8 の新規文書 4 件（公開 KoTIN の線形・縦断・横断と自作 TIN）を KoTIN 1.0.0 配布版の読み手で開き、TIN の全頂点と面参照を照合した。公開サンプルと SciPy で線形の終点・縦断・横断の 31 項目と TIN 重心の標高を照合し、xmllint で XML を検査し、OCF Ver.1.8 付録の XSD と照合した。元の XML の TIN・PVI・横断の点だけを変更する編集は合成入力で検査した。商用 CAD 表示と納品案件ごとの検定は未実施（#976）
- 書きで照らした外部の実装: KoTIN 1.0.0・SciPy 1.18.1・libxml2 2.15.4
- issue: [zumen-jp/zumen#366](https://github.com/zumen-jp/zumen/issues/366)
- issue: [zumen-jp/zumen#368](https://github.com/zumen-jp/zumen/issues/368)
- issue: [zumen-jp/zumen#955](https://github.com/zumen-jp/zumen/issues/955)
- issue: [zumen-jp/zumen#976](https://github.com/zumen-jp/zumen/issues/976)
- 形式の文書: [docs/formats/landxml.md](../../docs/formats/landxml.md)

### format-las

- 名前: LAS・LAZ
- 権利の根拠: ASPRS が LAS の仕様を、OGC が LAZ の仕様を無償で公開している。OGC は LAZ を誰でも実装できるとする。LAZ を展開する LASzip と Rust の laz は、どちらも Apache-2.0
- 仕様: [las\_1\_4\_r15](#spec-las_1_4_r15)、[laz\_1\_4](#spec-laz_1_4)、[copc\_1\_0](#spec-copc_1_0)
- 実装の根拠: spec・inferred・reference
- 権利の根拠にした文書: [OGC の LAZ 1.4 コミュニティ標準の公表](https://www.ogc.org/announcement/ogc-announces-publication-of-the-laz-1-4-community-standard/)（確認日: 2026-11-01）
- 権利の根拠にした文書: [LASzip のリポジトリ（ライセンス）](https://github.com/LASzip/LASzip)（確認日: 2026-11-01）
- 文書の補足: GitHub のライセンスの判定は Apache-2.0
- 参照した実装: [LASzip](https://github.com/LASzip/LASzip)（Apache-2.0）
- 参照した実装: [laz-rs](https://github.com/tmontaigu/laz-rs)（Apache-2.0）
- 照合に使う候補: CloudCompare・PDAL・LAStools の lasinfo・laspy
- サンプルの出どころ: PDAL の test/data/las/synthetic\_test.las（BSD-3-Clause、合成の 1 点。samples/las/pdal-synthetic.las）・PDAL の test/data/laz/simple.laz（BSD-3-Clause、LAZ の 1065 点。samples/las/pdal-simple.laz）
- 読みの確かめた度合い: `external`（確認日: 2026-11-18）
- 読みの確かめた範囲: PDAL が作った公開サンプル 1 件（非圧縮 LAS 1.2、点形式 3、synthetic フラグを持つ 1 点）を laspy 2.7.0 と照合した。ヘッダーの点数・尺度・原点・範囲と、座標・強度・分類・反射・GPS 時刻・RGB を比較した。実測の点群は使っていない。自前の合成 LAS 1.2 の点形式 0〜3、1.3 の 4・5、1.4 の 6〜10 も同じ値を比較し、LAZ 1.0〜1.4（順序圧縮 v1/v2・層別圧縮 v3/v4・固定長と可変長のチャンク）も lazrs が圧縮した合成データから元の LAS と同じ点レコードを展開できることと、壊れた入力でパニックしないことを確かめた（#510）。PDAL の LAZ の公開サンプル 1 件（LAS 1.2、点形式 3、順序圧縮の 1065 点）も laspy 2.7.0 と lazrs 0.9.0 で読んだ値と全点を照合した（#504）。external の根拠は PDAL の 2 つの公開サンプル。公開サンプルの応答・診断は適合テストでネイティブと wasm のハッシュを比較する。座標系・VLR/EVLR の内容・落とす属性・波形の外部データ・層別圧縮の LAZ と COPC の公開サンプル・5 MB 超の実データ・基準になるアプリとの照合はまだ（#371・#504）
- 読みで使った公開サンプル: [samples/las/](../../samples/las/)
- 読みで照らした外部の実装: laspy 2.7.0・lazrs 0.9.0
- 書きの確かめた度合い: `external`（確認日: 2026-11-29）
- 書きの確かめた範囲: 非圧縮 LAS 1.4 の形式 6・7 を laspy で読み直し、座標・強度・分類・反射・時刻・色・範囲を照合。形式 7 の 2 点は PDAL での座標・強度・色、laspy と pyproj での平面 IX 系・鉛直基準も照らす。LAZ の書きは対象外
- 書きで照らした外部の実装: laspy 2.7.0・PDAL 2.10.2
- 既知の crate: las・laz
- issue: [zumen-jp/zumen#371](https://github.com/zumen-jp/zumen/issues/371)
- issue: [zumen-jp/zumen#504](https://github.com/zumen-jp/zumen/issues/504)
- issue: [zumen-jp/zumen#804](https://github.com/zumen-jp/zumen/issues/804)
- 形式の文書: [docs/formats/las.md](../../docs/formats/las.md)

### format-obj

- 名前: Wavefront OBJ
- 権利の根拠: Wavefront Technologies が公開文書で示したテキストの 3D 形式であり、広く公開の事実上の標準として実装を制限する記述はない。米国議会図書館の形式解説（FDD000507）を 2026-11-28 に確認した
- 仕様: 登録なし
- 実装の根拠: inferred
- 権利の根拠にした文書: [Library of Congress Format Description: Wavefront OBJ File Format (FDD000507)](https://www.loc.gov/preservation/digital/formats/fdd/fdd000507.shtml)（確認日: 2026-11-28）
- 文書の補足: Wavefront OBJ の構文と公開経緯をまとめた公的機関の解説
- 照合に使う候補: trimesh
- サンプルの出どころ: 書き出し専用の派生出力のため、テスト内で作った 3D シーンおよび公開 IFC・CityGML サンプルから書き出して検証する
- 書きの確かめた度合い: `external`（確認日: 2026-11-28）
- 書きの確かめた範囲: 公開 IFC 3 件・公開 ST-Bridge 1 件・合成 IFC・合成 CityGML・合成 J-LandXML TIN・合成 GeoTIFF DEM・空シーンの計 9 件から書き出した Wavefront OBJ を、trimesh 5.2.2 と独立 Python リーダーで読み込み、頂点数・三角形数・単位法線・o/g グループ・原点コメント・範囲が書き出し結果および GLB・STL と一致することを照合した（#940）。色・透明度・メタデータ非対応は scene3d.export-attribute.dropped で明示する。ネイティブと wasm のバイト完全一致、予算停止・中断の原子性は適合テストと単体テストで確かめた。OBJ・MTL の読み取り、.mtl の出力、実機ソフトでの表示確認はまだ
- 書きで照らした外部の実装: trimesh 5.2.2
- issue: [zumen-jp/zumen#940](https://github.com/zumen-jp/zumen/issues/940)
- 形式の文書: [docs/formats/obj.md](../../docs/formats/obj.md)

### format-par

- 名前: TKY2JGD・PatchJGD のパラメーターのファイル（座標の補正量の格子）
- 権利の根拠: 持ち主の国土地理院が、パラメーターのファイルのデータの行の書式（TKY2JGD の論文の表 2）と、PatchJGD の補正パラメーターの格子点の置き方と単位（公共測量成果改定マニュアル）を公開している。PatchJGD のファイルのヘッダーの書式を定めた文書は見当たらず、国土地理院が載せる各ファイルのヘッダーの例から推定する（basis の inferred）。国土地理院コンテンツ利用規約は、特段の記載がなければ公共データ利用規約（第 1.0 版）を当てはめ、実装を制限する記述はない（zumen-jp/zumen#529、2026-11-09）。パラメーターのファイルは同梱せず、利用者が渡す（決定 0019・0237）
- 仕様: [tky2jgd\_2001](#spec-tky2jgd_2001)、[seikakaitei\_r7\_4](#spec-seikakaitei_r7_4)
- 実装の根拠: spec・inferred
- 権利の根拠にした文書: [国土地理院コンテンツ利用規約](https://www.gsi.go.jp/kikakuchousei/kikakuchousei40182.html)（確認日: 2026-11-09）
- 文書の補足: 令和 7 年 11 月 20 日の改正。特段の記載がなければ、公共データ利用規約（第 1.0 版）を当てはめる。測量法による基本測量成果・公共測量成果の複製と使用の承認は、別に要る
- 権利の根拠にした文書: [国土地理院の TKY2JGD のダウンロードのページ](https://www.gsi.go.jp/sokuchikijun/tky2jgd_download.html)（確認日: 2026-11-09）
- 文書の補足: パラメーターのファイル（TKY2JGD.par の Ver.2.1.1・2.1.2 など）と、プログラム開発用の TKY2JGD のソースコードを配る。ソースコードは国土地理院コンテンツ利用規約に従う。書式と、申請の要否の記述はない。プログラムの配布は 2017-06-05 に終え、測量計算サイトの TKY2JGD を案内する
- 照合に使う候補: 国土地理院の測量計算サイト（TKY2JGD・PatchJGD）・jgdtrans 0.3.1（dev の依存。テストの中で作った格子で、読んだ格子点・補間の値・変換した座標を照らす。決定 0286）
- サンプルの出どころ: 利用者が国土地理院から入手したパラメーターのファイル。Git・パッケージ・テストに入れない。テストの中で合成の格子を作る
- 読みの確かめた度合い: `external`（確認日: 2026-11-19）
- 読みの確かめた範囲: 国土地理院の TKY2JGD.par（Ver.2.1.2）・tokachi2003.par・kumamoto2026\_BL.par を読み、ファイルごとに 19 点を測量計算サイトの Web 版 TKY2JGD（Ver.1.3.80）・Web 版 PatchJGD（Ver.1.0.1）の 1 点ごとの計算に入れ、結果の経緯度と ShiftGrid::correction で直した経緯度を比べた。四隅のそろった格子点の上・格子の線の上・格子の中と、南か西の側だけが欠けた線の上の 42 点は、差が表示の桁（0.00001 秒）の中で 0。四隅のそろわない際の点と格子の外の点は、サイトも zumen も補間しない（PatchJGD の際の点は、サイトが補正せず、zumen は診断して直さない）。パラメーターのファイルは利用者の手元に置き、点の位置と値は書かない（#664、docs/formats/crs.md の「測量計算サイトとの照合」）。2026-11-21 に経緯度の一括計算でも同じ 57 点を照らした。平面直角座標の一括計算は十勝の第 13 系と熊本の第 2 系を各 2 点照らし、座標成分の差の最大は TKY2JGD が 0.0001 m、同じ中間座標からの PatchJGD が 0.0000 m。サイトの第 1 段の結果を第 2 段に渡した結果と、段の間で丸めない to\_jgd2011 の差の最大は 0.0002 m。ほかの規則は、TKY2JGD の論文の表 2 と同じ項目の並びの合成の格子（桁の幅と行の終わりが表 2 と違うものと、表 2 の桁の幅のもの）と、行の終わりが CR+LF で長いヘッダーに UTF-8 でない行を含む合成の格子（crates/zumen-crs/tests/datum.rs・jgdtrans.rs）で、ヘッダーの読み飛ばし・壊れた行（初めのデータの行の後の UTF-8 でない行を含む）・格子点を数える予算・隣り合う格子点からの間隔の見分け（3 次メッシュの間隔と、公共測量成果改定マニュアル（令和 7 年 4 月）の 5 倍の間隔。格子点が 1 つだけのものや 15 倍の間隔のものは読まない）・双一次の補間（5 倍の格子の南端を含む）・複数の PatchJGD のファイルを古い順に当てる変換と、その作業量の上限や中断の合図で止まること・JGD2000 の成果に当てるファイルと JGD2011 の成果の改定のファイルを分けて受け、JGD2011 の座標には改定のファイルだけを当てること（#678）を確かめた（決定 0286）。テストの中で作った格子を jgdtrans 0.3.1 にも読ませ、読んだ格子点・補間の値・変換した座標を照らした（自前で作った格子なので、段の根拠にしない）。国土地理院のファイル 3 件の間隔・ヘッダー・ファイルの終わりの形は 2026-11-18 に確かめた（#664）
- 読みで使った公開サンプル: [https://www.gsi.go.jp/sokuchikijun/tky2jgd\_download.html](https://www.gsi.go.jp/sokuchikijun/tky2jgd_download.html)・[https://www.gsi.go.jp/sokuchikijun/sokuchikijun41012.html](https://www.gsi.go.jp/sokuchikijun/sokuchikijun41012.html)
- 読みで照らした外部の実装: 国土地理院の測量計算サイトの Web 版 TKY2JGD 1.3.80・国土地理院の測量計算サイトの Web 版 PatchJGD 1.0.1
- 既知の crate: jgdtrans
- issue: [zumen-jp/zumen#471](https://github.com/zumen-jp/zumen/issues/471)
- issue: [zumen-jp/zumen#529](https://github.com/zumen-jp/zumen/issues/529)
- issue: [zumen-jp/zumen#664](https://github.com/zumen-jp/zumen/issues/664)
- issue: [zumen-jp/zumen#670](https://github.com/zumen-jp/zumen/issues/670)
- issue: [zumen-jp/zumen#678](https://github.com/zumen-jp/zumen/issues/678)
- issue: [zumen-jp/zumen#679](https://github.com/zumen-jp/zumen/issues/679)
- 形式の文書: [docs/formats/crs.md](../../docs/formats/crs.md)
- 補足: PatchJGD のファイルのヘッダーの行数と文字コード（UTF-8・Shift\_JIS）は、ファイルのバージョンで違う。2026-11-09 に確かめた国土地理院の座標補正パラメータファイルの更新の履歴では、noto2024\_BL.par の Ver.1.0.1 がヘッダーを 14 行から 15 行に、noto2024\_02BL.par の Ver.1.0.1 が文字コードを UTF-8 から Shift\_JIS に直した。初めのデータの行の前をヘッダーとして読まないのは、これに合わせた推定。更新の履歴と、ファイルと各ファイルのヘッダーの一覧へのリンクは、docs/formats/crs.md の「座標の補正量の格子」にある

### format-pdf

- 名前: PDF
- 権利の根拠: ISO の規格で、PDF Association が無償で配っている。配るページと店の EULA に、実装を制限する記述はない。ISO の利用許諾（ECLA）は、4 節で、組み込み・デジタルの統合・派生物を作る権利を許す使い方に含めず、6(b) で、出版物をソフトウェア・データモデル・AI のツールなどに統合・符号化・構造化・運用化することに別の許諾を求め、7(b) で AI での利用を禁じる。無償版に ECLA が当たるかは未確認で、コアでは PDF を実装しない
- 仕様: [iso\_32000\_2\_2020](#spec-iso_32000_2_2020)
- 権利の根拠にした文書: [PDF Association の告知「ISO 32000-2（PDF 2.0）を無償で入手できる」（2023-04-05）](https://pdfa.org/announcing-no-cost-access-to-iso-32000-2-pdf-2-0/)（確認日: 2026-11-09）
- 文書の補足: Adobe・Apryse・Foxit の後援で、PDF Association が店の 0 ドルの手続きで配る。自動の取得は拒まれるので、2026-11-09 にブラウザーの拡張で開いて確かめた。配るページと告知に、利用の条件は書かれていない。店の条件は EULA にある（手続きの画面のほかの条件と PDF の表紙の注記は確かめていない）
- 権利の根拠にした文書: [PDF Association の店の End User License Agreement](https://www.pdfa-inc.org/eula/)（確認日: 2026-11-09）
- 文書の補足: ANSI の推奨の文に基づく。ダウンロードかアクセスで同意したとする。個人の、非独占の、譲渡できないライセンスで、1 台のコンピューターでだけ使え、複数のコンピューターやネットワークでの使用を許さない。結合・翻案・翻訳・改変を禁じ、権利は表紙に書かれた著作権者が持つとする。AI・機械学習を名指しする条項と、実装を制限する条項はない。手続きの画面のほかの条件と PDF の表紙の注記は確かめていない（zumen-jp/zumen#674）
- 権利の根拠にした文書: [ISO の Licence Agreement（2026-05-29 の改定）](https://www.iso.org/terms-conditions-licence-agreement.html)（確認日: 2026-11-09）
- 文書の補足: 出版物の使用は End Customer Licence Agreement に従い、出版物（一部を含む）へのアクセス・ダウンロード・使用でも同意したとする。4 節は、許す使い方に、読み・参照することと、中身を社内の業務・製品・サービスで理解・評価・適用することを含めるとし、別の許諾がなければ、複製・配布・翻案・組み込み・デジタルの統合・派生物を作る権利は含まない。6(b) は、出版物をソフトウェア・データモデル・AI のツールなどに統合・埋め込み・符号化・構造化・変換・運用化することに、別の許諾を求める。7(b) は、別の許諾がなければ、出版物を AI・機械学習のために読み・使い・処理することを禁じ、法定のテキスト・データマイニングの例外にも頼れないとする。無償版に当たるかは確かめていない（zumen-jp/zumen#674）
- issue: [zumen-jp/zumen#674](https://github.com/zumen-jp/zumen/issues/674)
- 補足: PDF 単体の閲覧・読み取りはアプリの側（pdf.js など）で扱い、DXF・DWG の PDFUNDERLAY の描画は @zumen-jp/view2d が呼び出し側から受け取る pdf.js に任せる

### format-ply

- 名前: PLY（点群）
- 権利の根拠: 持ち主の公式の仕様はない。Greg Turk の説明と、それを写した公開の解説で読む。利用の制限の記述はない
- 仕様: 登録なし
- 実装の根拠: inferred
- 権利の根拠にした文書: [Paul Bourke「PLY - Polygon File Format」](https://paulbourke.net/dataformats/ply/)（確認日: 2026-11-01）
- 照合に使う候補: CloudCompare・MeshLab
- サンプルの出どころ: samples/ply/（PDAL の 4 頂点・2 面の公開サンプル）・テストの中で作る
- 読みの確かめた度合い: `application`（確認日: 2026-11-18）
- 読みの確かめた範囲: PDAL の公開 ASCII PLY 1 件を MeshLab 2025.07 で開き、2 面の表示と ASCII 出力の 4 頂点の順序・座標を確かめた。コアでは同じ 4 頂点を ply-rs 0.1.3 とビットで照合し、面を移さない診断を確認した。自作の ASCII・両バイト順の座標と属性は別に検査した。実測点群、バイナリの公開サンプルと属性、法線や面のモデル化、CloudCompare での照合は未確認
- 読みで使った公開サンプル: [samples/ply/](../../samples/ply/)
- 読みで照らした外部の実装: ply-rs 0.1.3
- 読みで開いたソフト: MeshLab 2025.07
- issue: [zumen-jp/zumen#373](https://github.com/zumen-jp/zumen/issues/373)
- issue: [zumen-jp/zumen#809](https://github.com/zumen-jp/zumen/issues/809)
- 形式の文書: [docs/formats/ply.md](../../docs/formats/ply.md)

### format-png

- 名前: PNG
- 権利の根拠: W3C が仕様を公開し、実装を制限していない。勧告の Abstract と Status of This Document、RF の実装を可能にする特許方針と勧告の著作権表示のライセンスを 2026-11-06 に確認した
- 仕様: [png\_3](#spec-png_3)
- 実装の根拠: spec
- 権利の根拠にした文書: [W3C Patent Policy](https://www.w3.org/policies/patent-policy/)（確認日: 2026-11-06）
- 文書の補足: 勧告の実装を Royalty-Free で可能にする特許方針。PNG 勧告の Status of This Document が準拠を記す
- 権利の根拠にした文書: [W3C Software and Document License (2023)](https://www.w3.org/copyright/software-license-2023/)（確認日: 2026-11-06）
- 文書の補足: 勧告の著作権表示が指定するライセンス。複製にライセンス通知の全文と既存の権利・免責の表示を含め、改変した場合は変更を示す条件で、目的を問わず無償で複製・改変・配布を認める
- 書きの確かめた度合い: `external`（確認日: 2026-11-06）
- 書きの確かめた範囲: RGBA 8 bit、非インターレース、非圧縮 DEFLATE の静止画。Chromium と zlib で寸法・RGBA・CRC・Adler-32 を照らした。穴・字形・描画順・通常と反転のクリップ・余白・半透明を含む。Canvas の半透明の RGB の丸めだけ 1 まで認める。外部画像・閲覧側ごとの色管理・アンチエイリアスの一致は対象外。PNG を読む実装は持たない
- 書きで照らした外部の実装: Chromium 156.0.8078.4・zlib (Node.js) 1.3.2.1-motley-285e94b
- issue: [zumen-jp/zumen#604](https://github.com/zumen-jp/zumen/issues/604)
- 形式の文書: [docs/formats/png.md](../../docs/formats/png.md)

### format-saf

- 名前: SXF の属性ファイル（SAF）
- 権利の根拠: SXF Ver.3.1 仕様書の附属書（属性付加機構）に含まれ、SXF と同じ扱い。実装を制限する記述はない。附属書の名前は解説の記事で確かめた
- 仕様: [sxf\_3\_1](#spec-sxf_3_1)
- 実装の根拠: spec
- 照合に使う候補: SXF ブラウザ
- 読みの確かめた度合い: `application`（確認日: 2026-11-21）
- 読みの確かめた範囲: 同名幹の SAF を持つ SFZ の無圧縮・deflate の 2 組で、線分の識別番号と 2 属性の名前・値を編集前後に DynaCAD で照合した（#494）。拡張子付きの SAF は同じソフトで表示されない。P2Z の表示は未確認（#902）。文字コードと未知の要素の診断は自作のサンプルで検査した
- 読みで開いたソフト: DynaCAD ビューアー 9.00.00
- issue: [zumen-jp/zumen#386](https://github.com/zumen-jp/zumen/issues/386)
- 形式の文書: [docs/formats/sxf.md](../../docs/formats/sxf.md)

### format-sima

- 名前: SIMA 共通フォーマット
- 権利の根拠: 日本測量機器工業会（JSIMA）は JPGIS 版の XML Schema（jsima102.xsd）を無償で公開し、冊子（JSIMA201:2026）の頒布ページにも実装を制限する記述はない。利用者の承認（2026-11-12、zumen-jp/zumen#374）に基づき、有償の冊子は入手・参照せず、無償公開の JPGIS 版スキーマと寛容なライセンスの公開実装（MIT の sima2geojson.rb）・慣用の区切り形式の推定で public としてコアに実装する。スキーマは同梱しない
- 仕様: [jsima\_jpgis\_1\_0\_2](#spec-jsima_jpgis_1_0_2)、[jpgis\_2\_1](#spec-jpgis_2_1)、[jsima\_201\_2026](#spec-jsima_201_2026)
- 実装の根拠: spec・inferred・reference
- 権利の根拠にした文書: [JSIMA「規格・書籍紹介」](https://www.jsima.or.jp/jsima/index.html)（確認日: 2026-11-13）
- 権利の根拠にした文書: [国立国会図書館サーチの「SIMA 共通フォーマット」JSIMA 203:2000（Ver.02）](https://iss.ndl.go.jp/books/R100000002-I000009976754-00)（確認日: 2026-11-01）
- 参照した実装: [sima2geojson.rb](https://github.com/KMR-zoar/sima2geojson.rb)（MIT）
- 照合に使う候補: QGIS
- サンプルの出どころ: 再配布条件と個人情報の不在を確認した第三者の実測公開サンプルは見つかっていない（#504・#955）。テストの中で合成の SIMA（カンマ区切り \`.sim\` と JPGIS 版 XML）を作り、MIT 実装（shikichi-sima・sima2geojson.js）と公式スキーマで照合する
- 読みの確かめた度合い: `external`（確認日: 2026-11-29）
- 読みの確かめた範囲: テストの中で組み立てたカンマ区切り \`.sim\`（Shift\_JIS・UTF-8・UTF-8 BOM、G00・G99・Z00・座標 A00/A01/A99・画地 D00/B01/D99・路線 F00/B01/C00/C01/C02/C99/F99）と JPGIS 版 XML（jsima102.xsd 全地物種別）を crates/zumen-sima/tests/sima.rs で検証し、さらに xtask/verify/sima/check.py で MIT 実装 shikichi-sima 生成 Shift\_JIS \`.sim\`（G99 終端・日本語画地名あり、6 測点・2 画地）を sima2geojson.js 0.2.3・独立パーサーと照合、路線（190 m・6 点）を SciPy 1.18.1 と 4.92e-8 m 以内で照合、JPGIS XML を公式 jsima102.xsd+jpsRoot.xsd（lxml 6.2.0）検証のうえ pyproj 3.8.0 と 3.13e-13 度で照合した（#955）。QGIS 4.4.0 の区切りテキストで適合テストの A01 3 点を開き、GeoJSON 出力の点名・番号・経緯度・標高を照合した。法務省の登記所備付地図データを GEONEX が加工した公開 SIMA 2 件をリポジトリ外で開き、QGIS 4.4.0 で点の番号・名・東北座標・標高を照合した。図郭上の点の補正前 308 点・12 画地 257 頂点、補正後 286 点・12 画地 226 頂点で、B01 の独立参照解決と図面の頂点順・閉合、地理モデルの画地番号・名が一致した。C03・Z01 は未対応診断、座標系は提供元表記の EPSG:6677。現場の測量機器による原本・実測 JPGIS XML・測量 CAD の入出力は未確認（#955）
- 読みで照らした外部の実装: QGIS の区切りテキスト 4.4.0
- 書きの確かめた度合い: `external`（確認日: 2026-11-28）
- 書きの確かめた範囲: L1 モデルの無変更往復と、図面（Drawing2D）・土木（CivilModel）・地理（GeoModel）からカンマ区切り \`.sim\`（G00・A00/A01/A99・D00/B01/D99・F00/C00/C01/C02/C99/F99、北 X・東 Y 変換）への書き出しを crates/zumen-sima/tests/sima.rs で検証し、さらに zumen 出力 \`.sim\`（4 測点・1 画地）を MIT の独立実装 sima2geojson.js 0.2.3 で黒箱読解して全点・ポリゴン頂点が zumen GeoJSON と最大 9.95e-14 度・pyproj 3.8.0 と最大 3.41e-13 度で一致することを確認した（xtask/verify/sima/check.py、#955）。商用測量 CAD・QGIS 実機で開く照合は未実施（#504）
- 書きで照らした外部の実装: sima2geojson.js 0.2.3
- issue: [zumen-jp/zumen#374](https://github.com/zumen-jp/zumen/issues/374)
- issue: [zumen-jp/zumen#504](https://github.com/zumen-jp/zumen/issues/504)
- issue: [zumen-jp/zumen#955](https://github.com/zumen-jp/zumen/issues/955)
- 形式の文書: [docs/formats/sima.md](../../docs/formats/sima.md)

### format-stbridge

- 名前: ST-Bridge
- 権利の根拠: buildingSMART Japan が仕様書と XML Schema を登録なしで公開し、利用や実装の条件を書いていない。構造設計小委員会の頁は、ST-Bridge を関連ソフトに組み込むことを推進すると書く。MIT の実装（HoaryFox・STBDotNet・STB-DiffChecker）が、契約に触れずに公開されている。STB-KIT（MPL-2.0）は同会との利用許諾契約に基づくと書くが、仕様書の記述を参照・転記した部分についての記述で、実装の公開に契約が要るとは示していない。zumen は仕様書と XSD を同梱せず、要素名・属性名と節の番号だけを参照する。問い合わせずに public とした（2026-11-17、利用者の判断、zumen-jp/zumen#400）。非公開のプラグイン（zumen-jp/stbridge）にあった実装をコアへ移した
- 仕様: [stbridge\_2\_1\_1](#spec-stbridge_2_1_1)
- 実装の根拠: spec
- 権利の根拠にした文書: [STB-KIT の README「ST-Bridge および IFC との関係」](https://github.com/taisei-oss/stb-kit)（確認日: 2026-11-17）
- 権利の根拠にした文書: [buildingSMART Japan 構造設計小委員会の頁（ST-Bridge の仕様書と XML Schema の配布、活動内容）](https://www.building-smart.or.jp/meeting/buildall/structural-design/)（確認日: 2026-11-17）
- 権利の根拠にした文書: [HoaryFox（MIT の ST-Bridge の読み込み）](https://github.com/hrntsm/HoaryFox)（確認日: 2026-11-17）
- 権利の根拠にした文書: [STBDotNet（MIT の ST-Bridge の読み書き）](https://github.com/hrntsm/STBDotNet)（確認日: 2026-11-17）
- 権利の根拠にした文書: [STB-DiffChecker（MIT の ST-Bridge の比較）](https://github.com/NS-NS/STB-DiffChecker)（確認日: 2026-11-17）
- 照合に使う候補: STBDotNet・HoaryFox・STB-DiffChecker
- サンプルの出どころ: HoaryFox の Samples（MIT）・STB-DiffChecker の TestData（MIT）
- 読みの確かめた度合い: `external`（確認日: 2026-11-18）
- 読みの確かめた範囲: 2.0 系と 2.1 系を読み、建物モデルへ移す。柱・梁・ブレース・スラブ・壁は、矩形・円・I 形・角形鋼管・円形鋼管と板の断面を押し出した形を持つ（鋼材の丸みは入れない）。MIT の公開サンプルの HoaryFox の 2.0.2 の鉄骨の架構を STBDotNet 0.2.3 でも読み、部材 307・階 6 の数と ID・名前、部材・階・断面・鋼材の規格の属性の値 4492 個と参照、部材の配置の原点と材軸の向きを照らし、食い違いは 0（xtask/verify/stbridge、毎晩の CI）。external の根拠はこの 1 件。XML Schema に合わせて書いた合成のサンプル 2 件（2.1 の架構、Shift\_JIS の 2.0 の壁と開口）と STB-DiffChecker の 2.1.0 の一組は、部材の数・種類・配置・開口・診断と形の評価を自前の試験で確かめた synthetic の範囲。断面の形の寸法と位置、局所の X の向き、階への所属は外部の実装と照らしていない。開口の形・部材の端のずれ・ハンチ・配筋は移さない。書き戻さない
- 読みで使った公開サンプル: [samples/stbridge/](../../samples/stbridge/)
- 読みで照らした外部の実装: STBDotNet 0.2.3
- 書きの確かめた度合い: `external`（確認日: 2026-11-29）
- 書きの確かめた範囲: 公開サンプル 2 件と合成サンプル 2 件から、構造節点・階・平行通り芯・一定断面の部材を 2.0.2 の XML に書き、公式 XSD で検査し、STBDotNet と STB-DiffChecker で読み直した。HoaryFox の節点 126・階 6・通り芯 10・部材 307・断面 60・鋼材規格 59 の属性と参照が STBDotNet で一致した。書き出す版は 2.0.2。構造計算ソフトでの取り込みは未確認
- 書きで照らした外部の実装: STBDotNet 0.2.3・STB-DiffChecker 2fb1230
- 既知の crate: stb-parser
- issue: [zumen-jp/zumen#400](https://github.com/zumen-jp/zumen/issues/400)
- issue: [zumen-jp/zumen#402](https://github.com/zumen-jp/zumen/issues/402)
- 形式の文書: [docs/formats/stbridge.md](../../docs/formats/stbridge.md)

### format-stem

- 名前: Stem（設備機器ライブラリデータ交換仕様）
- 権利の根拠: C-CADEC が作り、2015-04 に建築保全センターが承継した。最終の版は Ver.10（2015-04）。管理を引き継いだ BLCJ は 2026-03-30 に解散を議決した。仕様書の入手先と条件は見つからなかった。BE-Bridge と同じく、作らず、問い合わせもしない（2026-11-17、zumen-jp/zumen#401）
- 仕様: 登録なし
- 権利の根拠にした文書: [BIM ライブラリーコンソーシアム「BLC-BIM オブジェクト標準（Version1.0）報告書」（2018-10-04）の「1.4 Stem、BE-Bridge 等の承継」](https://blcj.or.jp/wp/wp-content/uploads/2020/03/blcj_bim_standard_v1.pdf)（確認日: 2026-10-24）
- issue: [zumen-jp/zumen#401](https://github.com/zumen-jp/zumen/issues/401)

### format-stl

- 名前: STL（バイナリ）
- 権利の根拠: 3D Systems が公開した光造形向け三角形メッシュ形式であり、広く公開の事実上の標準として実装を制限する記述はない。米国議会図書館の形式解説（FDD000505）を 2026-11-28 に確認した
- 仕様: 登録なし
- 実装の根拠: inferred
- 権利の根拠にした文書: [Library of Congress Format Description: STL (STereoLithography) File Format, Binary (FDD000505)](https://www.loc.gov/preservation/digital/formats/fdd/fdd000505.shtml)（確認日: 2026-11-28）
- 文書の補足: バイナリ STL の 80 バイトヘッダー・三角形数・50 バイト三角形レコードの構造をまとめた公的機関の解説
- 照合に使う候補: trimesh
- サンプルの出どころ: 書き出し専用の派生出力のため、テスト内で作った 3D シーンおよび公開 IFC・CityGML サンプルから書き出して検証する
- 書きの確かめた度合い: `external`（確認日: 2026-11-28）
- 書きの確かめた範囲: 公開 IFC 3 件・公開 ST-Bridge 1 件・合成 IFC・合成 CityGML・合成 J-LandXML TIN・合成 GeoTIFF DEM・空シーンの計 9 件から書き出したバイナリ STL を、trimesh 5.2.2 と独立 Python リーダーで読み込み、80 バイト固定ヘッダー・三角形数・50 バイト三角形レコード長・属性 0・単位法線と外積の向き・範囲が書き出し結果および GLB・OBJ と一致することを照合した（#940）。色・要素 ID・メタデータ・原点非対応は scene3d.export-attribute.dropped で明示する。ネイティブと wasm のバイト完全一致、予算停止・中断の原子性は適合テストと単体テストで確かめた。STL の読み取り、ASCII STL の書き出し、実機ソフトでの表示確認はまだ
- 書きで照らした外部の実装: trimesh 5.2.2
- issue: [zumen-jp/zumen#940](https://github.com/zumen-jp/zumen/issues/940)
- 形式の文書: [docs/formats/stl.md](../../docs/formats/stl.md)

### format-svg

- 名前: SVG
- 権利の根拠: W3C が仕様を公開し、実装を制限していない。勧告の実装を RF で可能にする特許方針と、実装に利用できる文書ライセンスを 2026-11-06 に確認した
- 仕様: [svg\_1\_1](#spec-svg_1_1)
- 実装の根拠: spec
- 権利の根拠にした文書: [W3C Patent Policy, 5 February 2004](https://www.w3.org/Consortium/Patent-Policy-20040205/)（確認日: 2026-11-06）
- 文書の補足: SVG 1.1 の勧告が準拠を記す特許方針。勧告の実装を RF で可能にすることを目的に定める
- 権利の根拠にした文書: [W3C Document License](https://www.w3.org/copyright/document-license-2023/)（確認日: 2026-11-06）
- 文書の補足: SVG 1.1 の勧告の文書の利用条件からたどれるライセンス。仕様の実装を容易にするため、一部をソフトウェアへ組み込めるとする。本文とコードは同梱しない
- 書きの確かめた度合い: `external`（確認日: 2026-11-06）
- 書きの確かめた範囲: 合成シーンから書いた SVG を Chromium で読み、寸法・描画順・面の穴・字形・通常と反転の切り抜きを画素と照らした。点記号の細部と閲覧側ごとのアンチエイリアスは照合していない。API 接続は #603、PNG は #604。SVG を読む実装は持たない
- 書きで照らした外部の実装: Chromium 156.0.8078.4
- issue: [zumen-jp/zumen#602](https://github.com/zumen-jp/zumen/issues/602)
- issue: [zumen-jp/zumen#603](https://github.com/zumen-jp/zumen/issues/603)
- issue: [zumen-jp/zumen#604](https://github.com/zumen-jp/zumen/issues/604)
- 形式の文書: [docs/formats/svg.md](../../docs/formats/svg.md)

### format-sxf

- 名前: SXF（SFC・P21 と、それを ZIP に入れた SFZ・P2Z）
- 権利の根拠: 国土交通省が、開発者向けに仕様書を公開している。実装を制限する記述はない。頁の転載と改変は禁じているので、仕様の本文は写さない
- 仕様: [sxf\_3\_1](#spec-sxf_3_1)、[sxf\_display\_r7\_12](#spec-sxf_display_r7_12)
- 実装の根拠: spec・inferred・reference
- 権利の根拠にした文書: [国土交通省 電子納品に関する要領・基準の「リンク・著作権」](https://www.cals-ed.go.jp/copyright/)（確認日: 2026-10-24）
- 文書の補足: サイトにつながらず、Internet Archive の 2026-05-13 の写しで確かめた
- 参照した実装: [ezsxf](https://github.com/monozukuri-ai/ezsxf)（MIT）
- 照合に使う候補: Jw\_cad・SXF ブラウザ
- サンプルの出どころ: ezsxf のリポジトリにある公開の図面
- 読みの確かめた度合い: `application`（確認日: 2026-12-25）
- 読みの確かめた範囲: 公開サンプルの SFC（samples/sxf/ezsxf-writer-all-features.sfc）とテストの中で作った SFC・P21 を毎晩の CI で ezsxf 0.3.10 でも読み、レイヤ・要素の種類・用紙と属性付加機構の作図グループへの所属・線と円と点マーカーの形・黙って捨てない診断の場所が zumen の読みと合うことを確かめる（xtask/verify、#528・#874）。受け取った図面（SFC 1 件・P21 1 件）と公開サンプルを読み、要素の ID がインスタンスの番号で重ならないことと、書き戻して読み直せることもテスト（crates/zumen-sxf/tests/samples.rs）で確かめた（#288・#290）。同じ番号の SFC フィーチャも出所のレコードで区別し、用紙への所属は元の番号で比べる（#553）。型付き SFC の 2 点を DynaCAD で選択し、Jw\_cad の書き出しで位置・印・回転・倍率・赤が一致した（#342）。ezsxf との照合は 2026-12-25 にやり直した。Jw\_cad と DynaCAD ビューアーでの確認は 2026-11-21 までのもの
- 読みで使った公開サンプル: [samples/sxf/](../../samples/sxf/)
- 読みで使った受け取った図面: SFC 1 件・P21 1 件
- 読みで照らした外部の実装: ezsxf 0.3.10
- 読みで開いたソフト: Jw\_cad 10.3.6.0・DynaCAD ビューアー 9.00.00
- 書きの確かめた度合い: `application`（確認日: 2026-12-25）
- 書きの確かめた範囲: テストの中で作った SFC・P21 と受け取った図面に書き戻し、自前の読み取りで読み直して、変えた要素が求めた値になることを確かめた。毎晩の CI で、テストの中で作った SFC・P21 に点を足して書き戻したファイルを ezsxf 0.3.10 で読み、変更で決めた形・レイヤと、SFC の色（既定義色の番号）が、ezsxf の読んだ値と合うことを確かめる（xtask/verify、#528）。P21 では、点マーカーの種類を比べない。ezsxf は P21 の文字列のエスケープを戻さないので、P21 のレイヤの名前は、照合がファイルのバイトから戻す。Shift\_JIS のレイヤ「図枠」へ追加した 2 点の所属を照らし、書き戻したファイルに元の名前のバイトが残ることを確かめた（#552）。従来の編集の照合は点の書き戻しを対象とする。Jw\_cad が保存した SFC・P21 に点を移動・追加し、Jw\_cad で両方を開いた。SFC に再出力して、移動・追加・非対象の 3 点の位置・印・回転・倍率・赤と、元の線分と円を照合した（#342）。SFZ・P2Z の 8 組は ZIP の非対象の項目・SAF・図形を Python と ezsxf で照合した（#494）。新しい P21 への変換（#360）は、合成 DXF の線・円・円弧・折れ線・文字・点、色・線種・線幅・レイヤの参照を ezsxf 0.3.10 の解析値と照らす（xtask/verify/check\_convert\_cad.py）。P21 の文字エスケープは検証キットで戻す。ブラウザーでの表示は未確認。ezsxf との照合は 2026-12-25 にやり直した。Jw\_cad と DynaCAD ビューアーでの確認は 2026-11-21 までのもの
- 書きで照らした外部の実装: ezsxf 0.3.10
- 書きで開いたソフト: Jw\_cad 10.3.6.0・DynaCAD ビューアー 9.00.00
- issue: [zumen-jp/zumen#385](https://github.com/zumen-jp/zumen/issues/385)
- 形式の文書: [docs/formats/sxf.md](../../docs/formats/sxf.md)

### format-tiff

- 名前: TIFF・GeoTIFF
- 権利の根拠: Adobe の TIFF 6.0 は仕様に準拠するソフトウェアをロイヤリティなしで作る許諾を明記し、OGC の GeoTIFF 1.1（19-008r4）と ITU-T T.6 も無償で公開されており実装を制限しない。LZW の基本特許も満了している
- 仕様: [tiff\_6\_0](#spec-tiff_6_0)、[geotiff\_1\_1](#spec-geotiff_1_1)、[itu\_t\_6](#spec-itu_t_6)
- 実装の根拠: spec・inferred
- 権利の根拠にした文書: [OGC GeoTIFF Standard の案内ページ](https://www.ogc.org/standards/geotiff/)（確認日: 2026-11-13）
- 文書の補足: OGC 19-008r4（GeoTIFF 1.1）を無償の公開標準として案内する
- 照合に使う候補: tifffile・Pillow・QGIS
- サンプルの出どころ: MIT の公開 GeoTIFF サンプル 5 件（samples/tiff/、developmentseed/geotiff-test-data、出所とライセンスは samples/ledger.toml）
- 読みの確かめた度合い: `application`（確認日: 2026-11-29）
- 読みの確かめた範囲: 第三者の MIT 公開 GeoTIFF サンプル 5 件・計 10 IFD（samples/tiff/、RGB DEFLATE COG・PixelIsPoint+GDAL\_NODATA=0・uint16 LZW+Predictor=2 LE/BE・Gray+Alpha 3-IFD COG）を rasterio 1.5.2（GDAL 3.12.2）・tifffile 2026.11.12・Pillow 13.0.0 と照合し、全画素最大差 0・GeoJSON 外枠最大差 0.0 度で一致した（xtask/verify/tiff/check\_samples.py、#955）。さらに単体・外部合成テスト（crates/zumen-tiff/tests/{tiff,external}.rs）で全対応圧縮方式（CCITT Group 4 含む）・Float32 DEM・展開爆弾の DecodedBytes 予算停止・決定性を確かめた。QGIS 4.4.0 で公開 5 件の第 1 ページを開き、全 214,756 画素の RGBA と EPSG:4326 の外枠を照合し、元画像と TIFF＋TFW 出力の地図表示も全画素一致した（xtask/verify/tiff/check\_qgis\_samples.py、#955）。熱海市伊豆山の実測 UAV オルソ（EPSG:2450）の外枠と 2 窓 8,192 画素、Copernicus GLO-90（衛星観測の DSM、Float32、Predictor=3、EPSG:4326）の第 1 ページ全 144 万セルを GDAL 3.13.3・QGIS 4.4.0 と照合した（#955）
- 読みで使った公開サンプル: [samples/tiff/](../../samples/tiff/)
- 読みで照らした外部の実装: rasterio (GDAL) 1.5.2 (GDAL 3.12.2)・tifffile 2026.11.12・Pillow 13.0.0
- 読みで開いたソフト: QGIS 4.4.0
- 書きの確かめた度合い: `application`（確認日: 2026-11-29）
- 書きの確かめた範囲: raster の無圧縮 TIFF と TFW は公開 GeoTIFF 5 件を切り出し、全画素と座標変換を GDAL で照合。回転・せん断を持つ合成格子 2 種（PixelIsArea・PixelIsPoint）から TIFF と Float32 GeoTIFF を 4 組書き、全画素・欠損マスク・座標を GDAL で照合。GeoTIFF の水平 EPSG・セル基準も一致した。QGIS 4.4.0 の地図レンダラーで合成 4 出力の画素中心と欠損の透過を照合（#974）。公開 5 件の各第 1 ページの TIFF＋TFW 出力も元画像と地図表示が全画素一致。実測 UAV オルソの 2 窓で全 8,192 画素と TFW の位置、Copernicus GLO-90 の DSM を書いた GeoTIFF で全 144 万セルの Float32 ビット列・格子の位置と有効マスクが一致（#955）
- 書きで照らした外部の実装: rasterio (GDAL) 1.5.2 (GDAL 3.12.2)
- 書きで開いたソフト: QGIS 4.4.0
- 既知の crate: tiff・geotiff
- issue: [zumen-jp/zumen#504](https://github.com/zumen-jp/zumen/issues/504)
- issue: [zumen-jp/zumen#877](https://github.com/zumen-jp/zumen/issues/877)
- issue: [zumen-jp/zumen#955](https://github.com/zumen-jp/zumen/issues/955)
- 形式の文書: [docs/formats/tiff.md](../../docs/formats/tiff.md)

### format-tiles3d

- 名前: 3D Tiles 1.1
- 権利の根拠: OGC がコミュニティ標準（OGC 22-025r4）として無償で公開し、ロイヤリティフリーの実装を認めている。GLB タイル内容は Khronos glTF 2.0 仕様に従う。公開ページを 2026-11-28 に確認した。仕様の本文は同梱しない
- 仕様: [tiles3d\_1\_1](#spec-tiles3d_1_1)、[gltf\_2\_0](#spec-gltf_2_0)
- 実装の根拠: spec
- 照合に使う候補: 3d-tiles-validator・CesiumJS
- サンプルの出どころ: 書き出し専用の派生出力のため、既知の座標参照系を持つ合成および公開の IFC・CityGML・LAS・J-LandXML・GeoTIFF サンプルから書き出して検証する
- 書きの確かめた度合い: `external`（確認日: 2026-11-28）
- 書きの確かめた範囲: 建物（地図変換付き合成 IFC4 の平面直角座標系 EPSG:6677・UTM EPSG:32654、公開 IFC samples/ifc/text2bim/sample\_model.ifc の局所モード）・地物（合成 PLATEAU CityGML 2.0 EPSG:6697 の box/region・WGS 84 EPSG:4326 ENU）・点群（合成 LAS 1.2 EPSG:6677+6695 の八分木 POINTS GLB）・地形（合成 J-LandXML TIN・合成 GeoTIFF DEM）・空タイルセットの計 10 件（GLB タイル計 26 件）を、Cesium 公式 3d-tiles-validator 0.6.1 および Khronos 公式 glTF-Validator 2.0.0-dev.3.10 で検証し、tileset.json（asset.version 1.1・boundingVolume.box/region・transform・geometricError・content.uri）と全 GLB タイル（メッシュ・POINTS・EXT\_mesh\_features・EXT\_structural\_metadata）で全件エラー 0・警告 0 を確認した。さらに CesiumJS 1.147.0 で GLB 頂点の Y 上→Z 上変換と root.transform 合成後の WGS 84 経緯度・楕円体高が入力座標および ISG 2.0 ジオイド高と一致することを照合した（#941）。ネイティブと wasm の全出力バイト一致、予算停止・中断の原子性は適合テストと単体テストで確かめた。3D Tiles の読み取り、暗黙タイリング（implicitTiling）・B3DM/PNTS 旧形式・テクスチャ・実機 CesiumJS ブラウザー描画確認はまだ
- 書きで照らした外部の実装: 3d-tiles-validator 0.6.1・glTF-Validator 2.0.0-dev.3.10・CesiumJS 1.147.0
- issue: [zumen-jp/zumen#941](https://github.com/zumen-jp/zumen/issues/941)
- 形式の文書: [docs/formats/tiles3d.md](../../docs/formats/tiles3d.md)

### format-xlsx

- 名前: Excel の表（xlsx）
- 権利の根拠: Ecma International が ECMA-376 を無償で公開している。実装を制限する記述はない
- 仕様: [ecma\_376\_5](#spec-ecma_376_5)
- issue: [zumen-jp/zumen#391](https://github.com/zumen-jp/zumen/issues/391)
- 補足: 汎用の表計算形式は各言語・アプリの側のライブラリに任せ、コアでは実装しない

### format-xyz

- 名前: XYZ（座標を並べた点群のテキスト）
- 権利の根拠: 決まった仕様も持ち主もない。座標と属性を区切って並べたテキストを、推定で読む
- 仕様: 登録なし
- 実装の根拠: inferred
- 照合に使う候補: CloudCompare・NumPy・laspy
- サンプルの出どころ: samples/xyz/（PDAL のタイル分割の入力）・テストの中で作る
- 読みの確かめた度合い: `external`（確認日: 2026-12-25）
- 読みの確かめた範囲: PDAL の公開 XYZ の見出しに続く 9 点を NumPy で読み、同時に配られた LAS の laspy による全座標と順序を照らした。公開 API の全 9 点・範囲・見出しと座標系の診断が一致した。色・強度を持つ列の読み方は合成の入力による推定で、CloudCompare の出力とはまだ照らしていない（#504）
- 読みで使った公開サンプル: [samples/xyz/pdal-tile-1.xyz](../../samples/xyz/pdal-tile-1.xyz)
- 読みで照らした、ファイルに添えられた値: PDAL が同じコミットで配るタイル分割の入力 LAS の全座標（samples/las/pdal-tile-1.las）
- 読みで照らした外部の実装: NumPy 2.5.5・laspy 2.7.0
- 書きの確かめた度合い: `external`（確認日: 2026-11-29）
- 書きの確かめた範囲: 2 点の XYZIRGB の座標・強度・RGB・順序を PDAL と NumPy で照合。ほかの列の選択、区切り・見出し・桁数と丸めは合成の試験で確かめる
- 書きで照らした外部の実装: PDAL 2.10.2・NumPy 2.5.4
- issue: [zumen-jp/zumen#373](https://github.com/zumen-jp/zumen/issues/373)
- 形式の文書: [docs/formats/xyz.md](../../docs/formats/xyz.md)
