# 適合テスト

言語に依存しない、API のテストです（[API のスキーマ](../../schema/README.md)）。同じテストの組を、API のどの形態・どの言語のバインディングでも流し、次のことを確かめます。

- 状態と、応答の値（JSON Pointer で指す）が、期待どおりであること。期待は仕様から書きます
- 応答とバイナリの結果のハッシュ（SHA-256）の一覧が、`hashes.txt` と一致すること。どこでも同じ結果になることを確かめます（[決定性の規則](../../docs/architecture.md#決定性)）

## 流し方

| 形態 | 流すもの | コマンド |
| --- | --- | --- |
| Rust から直接 | `tests/conformance.rs` | `cargo test -p zumen-conformance` |
| C ABI（プロセスの中） | `tests/conformance.rs` | 同上 |
| Rust の利用者向けの crate（`zumen`） | `tests/conformance.rs`（`src/wrapper.rs`） | 同上。シーンの blob を crate のリーダーで読み、応答の数と比べる（[Rust の API](../../crates/zumen/src/lib.rs)） |
| wasm | `wasm.mjs`（Node.js 24 以降） | `cargo build -p zumen-abi --target wasm32-unknown-unknown --release` のあと、`node bindings/conformance/wasm.mjs target/wasm32-unknown-unknown/release/zumen_abi1.wasm` |
| TypeScript・JavaScript のラッパー（wasm） | `../js/test/conformance.mjs`（Node.js 24 以降） | 同じく作ったあと、`node bindings/js/test/conformance.mjs target/wasm32-unknown-unknown/release/zumen_abi1.wasm`（[JavaScript の使い方](../js/README.md)） |
| TypeScript・JavaScript のラッパー（ブラウザー） | `../js/test/browser/run.mjs`（Playwright） | 同じく作ったあと、`node bindings/js/test/browser/run.mjs chromium target/wasm32-unknown-unknown/release/zumen_abi1.wasm`（手順は `../js/README.md`） |
| Python のラッパー（C ABI） | `../python/tests/conformance.py`（Python 3.12 以降） | `cargo build -p zumen-abi` のあと、`python3 bindings/python/tests/conformance.py target/debug/libzumen_abi1.so`（macOS は `.dylib`、Windows は `zumen_abi1.dll`。[Python の使い方](../python/README.md)） |
| .NET のラッパー（C ABI） | `../dotnet/tests/Conformance`（.NET 8・.NET 10） | `cargo build -p zumen-abi` のあと、`dotnet run --project bindings/dotnet/tests/Conformance --framework net10.0 -- target/debug/libzumen_abi1.so`（[.NET の使い方](../dotnet/README.md)） |
| Java のラッパー（C ABI、JNA） | `../java/src/test/java/dev/zumen/Conformance.java`（Java 21 以降。Android 12 以降のエミュレーターでも） | `cargo build -p zumen-abi` と `sh bindings/java/fetch-jna.sh target/jna` のあと、`../java/README.md` の手順で作って流す（[Java の使い方](../java/README.md)）。毎晩 |
| Swift のラッパー（C ABI の静的ライブラリ） | `../swift/Sources/ZumenConformance`（macOS 14・iOS 17 以降） | `sh bindings/swift/build-xcframework.sh debug aarch64-apple-darwin aarch64-apple-ios-sim` のあと、`bindings/swift` で `swift run ZumenConformance ../..`。iOS のシミュレーターは `sh bindings/swift/test-simulator.sh`（[Swift の使い方](../swift/README.md)） |
| Go のラッパー（wasm、wazero） | `../go/conformance_test.go`（Go 1.26 以降） | `cargo build -p zumen-abi --target wasm32-unknown-unknown --release` のあと、モジュールを `bindings/go` に写し、`bindings/go` で `go test ./...`（[Go の使い方](../go/README.md)）。毎晩 |
| Dart のラッパー（C ABI、dart:ffi） | `../dart/tool/conformance.dart`（Dart 3.5 以降） | `cargo build -p zumen-abi` のあと、`bindings/dart` で `dart pub get` と `dart run tool/conformance.dart ../../target/debug/libzumen_abi1.so`（[Dart の使い方](../dart/README.md)）。毎晩 |
| VBA7 のラッパー（Windows 64 bit、C ABI） | `../vba/ZumenConformance.bas` | `python bindings/vba/prepare.py target/vba-conformance.tsv` のあと、Office のマクロで全手順とハッシュを確認する。CI は Windows x64 の DLL と手順の対応を検査する。[VBA の手順と Excel 実機の結果](../vba/README.md#確かめ方) |
| C のヘッダーと C++ のラッパー（C ABI） | `../c/tests/conformance.rs` | `cargo test -p zumen-c`。組の手順は Rust のテストのツールが読み、API の関数は C と C++ の側から呼ぶ（[C・C++ の使い方](../c/README.md)） |
| CLI（`zumen serve --stdio` と `zumen mcp`） | `../cli/tests/conformance.rs` | `cargo test -p zumen-cli`。MCP はツールで表せる組だけを流す（[CLI の使い方](../cli/README.md)） |
| 言語に依らない形態（`zumen call`・`serve --stdio`・`serve --http`・WASI） | `cli.mjs`（Node.js 24 以降） | `cargo build -p zumen-cli --release` のあと、`node bindings/conformance/cli.mjs <call・stdio・http> target/release/zumen`。WASI は `cargo build -p zumen-cli --release --target wasm32-wasip1` のあと、`node bindings/conformance/cli.mjs wasi target/wasm32-wasip1/release/zumen.wasm`（ランタイムは `wasi.mjs` の node:wasi）。`call` は 1 回が 1 つのセッションなので、セッションの最初の call と直後の take だけを流す。毎晩 |

JavaScript で流すものは、手順の読み方と応答の確かめ方を `cases.mjs` で共有します。ブラウザーでも読み込むため、ファイルを読まない部分は `steps.mjs` に置き、`cases.mjs` から出し直します。各言語のバインディングを足すときは、その言語で同じ組を流すものを足し、CI に入れます（[対応する環境](../../docs/support.md) の「適合テストに通る」）。

## ハッシュの一覧を作り直す

応答を変えたときは、一覧を作り直し、変わった理由をコミットか PR に書きます。一覧は退行を見つけるためのもので、正しさの根拠にはしません。

```bash
cargo run -p zumen-conformance -- --write
```

`capabilities` の応答はパッケージのバージョンとスキーマのマイナーバージョンを含むので、バージョンを上げたときにも作り直します。

## 形式の入力

[#2](https://github.com/zumen-jp/zumen/issues/2) の出力の一致と [#8](https://github.com/zumen-jp/zumen/issues/8) の停止位置の一致は、DXF・DWG・SXF（SFC・P21）・JWW・IFC・IDS・BCF などの形式を読む組で確かめます。

- 呼び出し方: `zm_push` で入力を渡し、`open` の要求を送ります。コアは、コーデックが持つ判定の規則で形式を決めて読み、文書の名前と形式を返します。`capabilities` の `formats` に、読める形式が出ます。続けて `drawing` の要求を送ると、文書を図面モデル（L2）に変換し、空間と用紙ごとの単位・要素の数・範囲と、移さなかった図形の診断を返します。`entities` の要求を送ると、要素の一覧（ID・種類・レイヤ・出所）を、`offset` と `limit` で区切って返します（[API のスキーマ](../../schema/README.md)）。`fields` で範囲（`bbox`）を含む返すフィールドを選び、`region`・`place`・`view`（用紙上のビュー）などで絞ります（[API のスキーマ](../../schema/README.md)）。`apply` の要求を送ると、`entities` が返す ID とハッシュで要素を指す変更を DXF・DWG に当てて書き戻し、書き戻したファイルを `take` で取り出せます（[図面モデルとの対応](../../docs/formats/drawing2d-mapping.md)）。変更は、スタイルの変更（`restyle`）・変換（`transform`）・除去（`remove`）と、形の値（`geometry`）での置き換え（`replace`）と追加（`add`）です。`entities` の `fields` に `geometry` を入れると、Drawing2D の全 14 種類の要素（線分・円・円弧・楕円・スプライン・クロソイド・折れ線・文字・書式つきの文字・寸法・引出線・引出線つきの注記・表・アンダーレイ・記号・ハッチング・点）の形の値を返します。`tables` の要求を送ると、レイヤ・線種・寸法スタイルの表の項目を ID・名前・ハッシュで返します（[ID と編集の前提条件](../../schema/README.md#id-と編集の前提条件)）。`lift` の要求を送ると、図面モデルのバイナリを blob で返します。それを `zm_push` で渡して `open` すると、元の文書の形式のまま、読むだけの文書になります（[API のスキーマ](../../schema/README.md)）
- 対象の入力: `cases/open.json` の、テストの中で作る ASCII の DXF（SECTION・ENTITIES・EOF の 3 つのタグ）と、`cases/drawing.json` の、ヘッダーの単位と用紙の範囲、モデル空間とペーパー空間の図形を持つ DXF と、`cases/entities.json` の、`drawing.json` と同じ DXF と、`cases/entities_e9.json` の、対応表の E9 の輪になる定義・定義のない配置・有限でない尺度・展開しない格子の配置を持つ DXF と、`cases/open_dwg.json` の、`zumen-acad` のテストと同じ合成の DWG と、`cases/open_sxf.json` の、テストの中で作るレイヤ・線分・用紙を持つ SFC と、同じ図面の P21 と、FILE_SCHEMA が SXF の図面のスキーマでない入力と、`cases/open_jww.json` の、テストの中で作る縮尺 1/100 のレイヤグループに線分を持つ JWW と、ヘッダーが途中で切れた入力と、`cases/apply.json` の、ハンドルを持つ線と円の DXF と、`cases/convert.json` の、`open_sxf.json` と同じ SFC と `open_jww.json` と同じ JWW と、`cases/convert_playground.json` の、`open_dwg.json` と同じ DWG と `open_jww.json` と同じ JWW と `open_sxf.json` と同じ SFC・P21 と、公開サンプルの DWG（R2000・R2004・R2018）と、`cases/samples_dxf.json` の、公開サンプルの `samples/dxf/text_alignments.dxf` と、`cases/scene.json` の、シーンを作る合成の DXF と同じ公開サンプルと、`cases/scene_fonts.json` の、テストの中で組み立てた合成の TrueType で文字を字形にする DXF と、`cases/check.json` の、プロファイルで照合する合成の DXF と、`cases/validate.json` の、テストの中で書いた小さな EXPRESS と、それに照らす合成の IFC と、`cases/review.json` の、`check.json` と同じ DXF と、テストの中で書いたレビューの文書と、`cases/review_scene.json` の、線を 1 本持つ合成の DXF と、その文書のハッシュを対象に書いたレビューの文書と、`cases/building.json` の、テストの中で書いた階と扉を持つ小さな IFC4 と、扉の属性を求める IDS と、IFC4 の一部を写した EXPRESS と、`cases/building_drawing.json` の、`building.json` と同じ IFC4 に図面の op を呼ぶ組と、`cases/bcf.json` の、`building.json` と同じ IFC4 と、テストの中で書いた BCF 3.0 と 2.1 の bcfzip と、レビューの文書と、`cases/lift.json` の、テストの中で作る線と円の DXF と、それを lift で書いた図面モデルのバイナリと、それを切ったもの・メジャーバージョンを変えたもの・新しいマイナーバージョンのフィールドとセクションを足したものです
- 止まる所: 入力の大きさは読む前に、作業は読むときにタグごと、表を作るときにレコードごと、変換で ENTITIES の図形ごとに、レコードはグループ・コード 0 のタグごとに数えます。止まった診断の `requested` は、その単位でそれまでに使った量です。同じ入力と予算なら、どの形態でも同じ値になることを、`hashes.txt` で確かめます
- コード・ページ: `cases/code_page_1252.json` は、R2000 の `ANSI_1252` の自作 DXF の文字とレイヤ名を Windows-1252 の表で読み、割り当てのない 0x81 を持つ文字を `dxf.lift.invalid` で落とします。表せる文字（é・–・Ÿ）を書き戻した結果のハッシュと、表せない文字で変更全体を拒むことも照らします（#327）。
- コード・ページ: `cases/code_page_1251.json` は、R2000 の `ANSI_1251` の自作 DXF のキリル文字・№・«» とレイヤ名を Windows-1251 の表で読み、表せる文字（–・ї）を書き戻した結果のハッシュと、表せない文字（Ω）で変更全体を拒むことを照らします（#327）。
- コード・ページ: `cases/code_page_dbcs.json` は、R2000 の `ANSI_936`・`ANSI_949`・`ANSI_950` の自作 DXF の文字とレイヤ名を Windows の表で読み、書き戻した結果のハッシュと、表せない文字で変更全体を拒むことを照らします。Big5 のレイヤ名の 2 バイト目の ASCII の英字と、WHATWG の表と違う F9 FE（▓）も含みます（#327）。
- コード・ページ: `cases/code_page_mif.json` は、R2000 の MTEXT の `\M+` の番号 1・2・3・5 の 2 バイトの文字を 1 文字に戻したシーンのハッシュと、先頭のバイトでない番号 4（Johab）の 2 バイトを解釈しないことを照らします（#327）。
- コード・ページ: `cases/code_page_johab.json` は、R2000 の `ANSI_1361`（Johab）の自作 DXF のハングルの音節・結合用の字母・記号・漢字と、2 バイト目が ASCII の英字のレイヤ名を Windows の 1361 の表で読み、古い字母を書き戻した結果のハッシュと、互換の字母（U+3131）で変更全体を拒むことを照らします（#327）。
- コード・ページ: `cases/code_page_dos.json` は、R2000 の `DOS866` の自作 DXF のキリル文字・№・罫線とレイヤ名を Windows の 866 の表で読み、ASCII の `%` をそのまま読みます。表せる文字（ї・■）を書き戻した結果のハッシュと、866 にない文字（`«`）で変更全体を拒むことを照らします（#327）。

いまの制限です。それぞれ、要るものと一緒に足します。

- `entities` の範囲（`bbox`）は形の定義から求め、文字の字形と記号の中身を含みません（[API のスキーマ](../../schema/README.md)）。`geometry` は全 14 種類の要素を返し（壊れて表せない値だけは `drawing.entity-geometry.unsupported` で省く）、用紙上のビューを選ぶ `view` も指定できます（`cases/entity_view.json`・`cases/entity_geometry_all.json`、#943）
- 停止の診断は、DXF のタグ・DXF の表・DWG のヘッダー・クラス・オブジェクトの位置の表・R2004/R2007 のコンテナー・オブジェクトの表・図面モデルへの変換・`entities` で止めたとき、扱っていたレコードかバイト範囲を場所（`at`）に持ちます（[予算と中断](../../docs/architecture.md#予算と中断)、`cases/dwg_budget_at.json`、#943）。ファイルを開く前の入力サイズ超過（`budget.input-bytes.exceeded`）は入力全体の検査のため `at` を持ちません
- 合成でない入力は、`cases/samples_dxf.json` の DXF と `cases/convert_playground.json` などの DWG（`samples/dwg/`）の公開サンプルです。ほかの形式の公開サンプルも、再配布できるものを確かめてから `samples/` に足します（#66）

## テストの組の書き方

`civil_values.json` は、自作 J-LandXML の IP・基準点・地盤縦断・片勾配・横断の属性・高さ基準を `civil` の `details` で取得します。既知値・元の位置・省略された高さ・失敗後の再利用を照合します。`civil_roadways_sima.json` は、自作 J-LandXML の `Roadways`（`Roadway`・`alignmentRefs`・`Speeds`/`DesignSpeed`）を `civil` の `details` で取得し、予算停止後の再利用と SIMA（`.sim`）への変換における座標点セットの往復・IP 座標出力・未対応項目の `civil.value.dropped` 診断を照合します（#953）。`civil_drawing.json` では高さ基準を出力へ持たせられない診断も確認します。形式の外部照合とは分け、[保持値の実行環境間の比較](../../xtask/verify/landxml/README.md)でも予算を照らします。

`render.json` は、空間と用紙からの SVG、範囲と余白、未描画の元の ID、不正な設定と予算による停止・失敗後の再利用を確かめます。`render_fonts.json` は `scene_fonts.json` と同じ合成の TrueType を使い、フォントと高さの指定から字形の輪郭を描く出力・診断を照合します。どちらも図面のモジュールで、画像は `image` blob として同じハッシュになります。API の中断は zumen-abi、描画部品の中断と予算は zumen-render の契約テストでも確かめています（[シーンの描画](../../docs/render.md)）。

`render_png.json` と `render_fonts_png.json` は同じ図面・フォントを PNG で描き、画像の全バイト列と診断を照らします。大きすぎる寸法、描画と符号化の予算停止、停止後の再利用も含みます（[シーンの描画](../../docs/render.md)）。

`apply_hatch.json` は、合成 DXF と公開 DWG（R2000・R2004・R2013・R2018）に、塗りつぶしと線を定義する模様の HATCH を足します。膨らみを持つ外周・円の穴・模様・種点、既存の ID とハッシュ、無効な境界を含む変更と予算停止の原子性を確かめます。形式の正しさは、この一致検査と分けて [ezdxf・ACadSharp で照合](../../xtask/verify/README.md)します。

`apply_copy.json` は、自作 DXF の LINE（線種の倍率・透過性・XDATA）と属性を持つ INSERT、公開 DWG（R2000）の折れ線と円および別文書への貼り付け（`from_doc`・`place`）、合成 JWW・SFC・P21 の線分を `copy` で写します（#889）。写しの ID・ハッシュと値、元の要素の不変、リアクターと XDATA のハンドルを持つ要素・予算停止で何も残らないことを照らします。

`apply_dwg_table.json` は、[自作の表](../../crates/zumen-acad/tests/fixtures/README.md)を持つ R2000・R2004・R2010・R2013・R2018 の DWG で、位置だけの `replace` と `transform` を確かめます。ID・セル・表示用ブロックの参照と未変更要素のハッシュを保ち、未対応のセルの変更・回転・予算停止で変更が残らないことを比べます。形式の照合は、検証キットで ACadSharp と別に行います。

`apply_styled_dwg_table.json` は、R2010・R2013・R2018 で表スタイルと文字スタイルを参照する別の入力です。位置の変更と、幅の変更・予算停止の原子性を照らします。参照の保持は Rust の試験と ACadSharp でも確かめます。

`apply_dim_table_chain.json` は、DXF（R2018・R2000）と DWG（R2004 新規表 `table-add-r2004.dwg`・R2018 Standard 表題結合表 `table-title-standard-r2018.dwg`・R2018 弧長寸法 `zumen-arcdim-r2018.dwg`）で、寸法・弧長寸法・表の `add` → `replace` → 剛体 `transform` の連続往復、未対応版の拒否、作業量予算停止の原子性をネイティブと wasm で照らします（#924）。AutoCAD での監査と値の照合は `xtask/autocad/check924/verify.py` で別に行います。

`apply_save_compact.json` は、`apply` の `save` に `compact`（末尾に書き足す保存）を選びます。公開 DWG（R2000・R2018）で足す・除く・全体を書き直す保存を挟み、書き戻したバイト列、ID・ハッシュ、続く `entities` の出所のバイトの位置と `drawing` の診断をネイティブと wasm で照らします。DXF は `compact` を選んでも、`full` と同じバイト列になります。読み直した図面モデルとの一致は zumen-abi と zumen-acad の Rust の試験で確かめます。

### 管理 XML の変更

`delivery_apply.json` は項目の更新と木の追加、符号化・BOM の 7 通り、DTD・名前空間・未変更の項目と元の入力の保持、`delivery_check` での参照とプロファイルの再照合を検査します。古いハッシュ、元の文書にない経路、書けない値、予算境界と停止後の再利用も含みます。`cargo run -p zumen-abi --example delivery_apply_case` で作り、`-- --check` で生成元との一致を検査します。XML 自体は [Python と Expat で別に照合](../../xtask/verify/README.md#管理-xml-の書き戻しを照らす)します。

### 空の文書の作成

`create.json` は空の DXF を全 6 種類の単位と省略時の mm で作り、線・円・文字・レイヤの追加と再読を照らします。予算の最後の検査による停止と再利用、重複名・未対応形式・不正な名前も含みます。`cargo run -p zumen-abi --example create_case` で生成し、`-- --check` で生成元との一致を検査します。単位と既定の表は ABI の固定した期待値でも確認し、形式は [ezdxf で別に照合](../../xtask/verify/README.md#空の-dxf-を照らす)します。

### 同じ apply 内の表の参照

`apply_batch_tables.json` は DXF・DWG（R2000・R2004・R2018）・JWW・SFC・P21 で、先に追加したレイヤとスタイルの名前を使い、書き戻しと再読を照らします。キーを持たない要素の番号の移動、前方参照の拒否、最後の作業量の検査による停止と再利用も含みます。`cargo run -p zumen-abi --example apply_batch_tables_case` で生成し、`-- --check` で生成元との一致を検査します。ABI のテストでは同名・二重変更・古いハッシュ・展開量の停止と中断も確認します。

### 図面と記号定義の詳細

`drawing_metadata.json` は全 14 種類の件数・未配置の定義・属性の既定値・出所が重なる公開 ID・ビューの回転と反転とせん断・単位不明・予算停止を照らします。`drawing_metadata_formats.json` は自作 DXF・DWG・JWW・SFC・P21 で、一覧の名前から記号を配置し、再読した全応答を比べます。`cargo run -p zumen-abi --example drawing_metadata_case` と `cargo run -p zumen-abi --example drawing_metadata_formats` で作り、`-- --check` を付けると生成元と照らします。数値と参照の正しさは ABI の固定した期待値と別に照合します。

### 要素の絞り込み

`entity_query.json` は、同名で出所も重なるレイヤ、同じ出所の要素、出所を持たない要素、モデル・用紙・記号定義を持つ合成図面です。`ids`・`layers`・`kinds`・`source`・`region`・`place` の組み合わせ、空や重複した指定、選択後のページ位置、半開区間の重なり、不正な条件と予算停止後の再利用を確かめます。`cargo run -p zumen-abi --example entity_query_case` で生成し、`-- --check` を付けると生成元と照らせます。ABI のテストでは、手で定めた集合の積との比較、選ばない要素の属性を複製しないこと、条件の複製・並べ替え・検索の予算の境界も確認します。

`entity_view.json` は、可視・非表示・フリーズ・ビュー固有非表示・重複 ID・未定義の各レイヤと、縮小矩形・45 度回転ひし形・空の切り抜きの 3 ビューを持つ合成図面で、`entities` の `view` 指定・`region`/`offset`/`limit` 併用・`tsv`/`arrow` 形式・不正 ID・`place` との併用拒否・予算停止と再利用を確かめます（#943）。`entity_geometry_all.json` は、`Drawing2D` 全 14 種類の要素と拡張バリアント（クロソイド・アンダーレイ・辺の並びとグラデーションのハッチング・幅付き折れ線など）、表せない 1 要素の警告付き省略、`tsv`/`arrow` 出力、`apply` での読み取り専用形の拒否を確かめます。`dwg_budget_at.json` は、合成 R2000 と公開サンプル R2004 の DWG で、ヘッダー・クラス・オブジェクト位置表・R2004 コンテナー各段の予算停止診断が元バイト範囲（`at`）を持つことを確かめます。それぞれ `entity_view_case`・`entity_geometry_all_case`・`dwg_budget_at_case` の例（`-- --check` 対応）で生成します。

### 要素のスタイルと拡張

`entity_details.json` は、要素自身のスタイル、重複する出所と線種の公開 ID、拡張の全型・順序・有効性、ページ分け、記号定義の中の要素、予算停止後の再利用を確かめます。64 bit 整数・ハンドルの上限、空のバイト列も含みます。`cargo run -p zumen-abi --example entity_details_case` で合成の図面モデルから生成します。

`entity_details_formats.json` は、DXF・DWG・JWW・SXF で `restyle` した色を `style` で読み、書き戻したファイルを新しいセッションで読み直します。`cargo run -p zumen-abi --example entity_details_formats` で既存の合成入力から生成します。生成時と ABI のテストで、編集後と再読後のスタイル・拡張・ハッシュの全応答が一致することも確かめます。両方の生成コマンドに `-- --check` を付けると、生成元との一致を検査できます。

### 色表と非表示

`palette.json` は、ACI・JWW・SXF の符号と図面内 RGB を持つ合成の図面モデルで、組み込み色表を使う `scene`・`render`・`check` の応答を照らします。SVG・PNG での非表示、未知のレイヤ・色表、予算停止後の再利用、元のハッシュの保持も含みます。`cargo run -p zumen-abi --example palette_case` で生成し、末尾に `-- --check` を足すと生成元との一致を確かめられます。数値の正しさは、ABI の色と画素の期待値、および[外部実装による全符号の照合](../../xtask/verify/README.md#既定の色表を照らす)で別に確かめます。

### 計測

`measure.json` は、線分・円・円弧・膨らみのない折れ線・楕円・制御点とフィット点のスプライン・クロソイド・点を持つ合成の図面モデルで、`measure` の値と全応答のハッシュを照らします。同じ出所が重なる公開 ID、単位不明、未対応の形、閉じていない面積、予算停止と再利用も含みます。生成元は `crates/zumen-abi/examples/measurement_case.rs` と隣の JSON です。

```bash
cargo run -p zumen-abi --example measurement_case
cargo run -p zumen-abi --example measurement_case -- --check
```

`measure_points.json` は、校正のない自作 DXF で、原点と相対座標を分けた点の距離（大きな原点と小さな差・異なる原点・普通の点との組み合わせ）と、校正のない用紙の座標の距離（`sheet: true`）を照らします（#888）。要素との組み合わせ・桁あふれ・用紙の要素・古いハッシュ・予算停止で拒み、その後も文書を使えることも確かめます。

環境間の一致とは別に、円と円弧・閉じた経路の解析式、楕円の完全楕円積分による周長、2 次 Bézier の速度の積分を、ABI の計測テストの期待値に使います。幾何のテストは、離れた円・内包する円・接線・交差・角度の範囲・膨らみを持つ辺・大きな座標での面積も確かめます。スプラインの `work`・`decoded_bytes`・`segments` の停止境界と中断は、ABI のテストで確認します。

### 交わり

`intersect.json` は、線分・円・円弧・膨らみのない折れ線・楕円を持つ合成の図面モデルで、`intersect` の値と全応答のハッシュを照らします。交差・接触・接する円・円弧の重なり・線分の重なりと、その端点を交点から除くこと、入れ替えの対称性、楕円の近似、未対応の形・範囲外の座標・ない ID、予算停止と再利用を含みます。生成元は `crates/zumen-abi/examples/intersection_case.rs` と隣の JSON です。

```bash
cargo run -p zumen-abi --example intersection_case
cargo run -p zumen-abi --example intersection_case -- --check
```

期待値は、整数の座標を持つ図形の交点を手で求めた値です。楕円との交点は解析式の値から許容差以内であることを ABI のテストで確かめます。環境間の一致は、外部実装との照合とは別に扱います。

### 閉領域

`regions.json` は、重なる正方形・入れ子の正方形・枝のある線・円・一直線に縮んだ折れ線・格子点でない交差を持つ合成の図面モデルで、`regions` の値と全応答のハッシュを照らします。面の検出と枝の除外、穴と穴の内側の面、和・積・差・排他的論理和、`even_odd` と `non_zero`、退化、円の近似、交点の丸め、閉じていない要素・未対応の形・範囲外の座標・ない ID・重複した ID、予算停止と再利用を含みます。生成元は `crates/zumen-abi/examples/region_case.rs` と隣の JSON です。

```bash
cargo run -p zumen-abi --example region_case
cargo run -p zumen-abi --example region_case -- --check
```

期待値は、整数の座標を持つ多角形の面積と頂点を手で求めた値です。円の面積と丸めた交点は解析式の値から許容差以内であることを ABI のテストで確かめます。環境間の一致は、外部実装との照合とは別に扱います。

### 作図

`construct.json` は、直交する線分・境界の線分・円・両向きの円弧・楕円・引出線・範囲外の座標を持つ合成の図面モデルで、`construct` の値と全応答のハッシュを照らします。オフセット・トリム・延長・面取り・フィレットの形と切断点、元の向きと変えない値、楕円の近似、解がない・交点がない・角がない・要素の外や交点の上の指定・未対応の形・範囲外の座標・ない ID、フィールドの検査、予算停止と再利用を含みます。生成元は `crates/zumen-abi/examples/construct_case.rs` と隣の JSON です。

```bash
cargo run -p zumen-abi --example construct_case
cargo run -p zumen-abi --example construct_case -- --check
```

期待値は、整数の座標を持つ図形の作図を手で求めた値です。楕円への延長は解析式の値から許容差以内であることを ABI のテストで確かめます。環境間の一致は、外部実装との照合とは別に扱います。

### 合成フォント

`cases/scene_fonts_cff.json` は、CFF・CFF2 と、両方を含むフォントのコレクション（TTC）の合成の入力です（#564）。実在のフォントは使わず、次のコマンドで組み立てます。`--check` は、作り直した組が記録した JSON と同じかを確かめます。

```bash
node bindings/conformance/generate-font-cases.mjs
node bindings/conformance/generate-font-cases.mjs --check
```

`H` は長方形で、CFF の幅は 400、CFF2 の幅は 700 です。`g` は局所と全体の副ルーチンを呼び、3 次 Bézier 曲線を描きます。`font_outlines.rs` はシーンの頂点を調べ、長方形の幅と曲線の最大値が合うこと、単独のフォントと TTC の番号 0・1 の結果がそれぞれ一致することを確かめます。ネイティブと wasm は、応答とシーンのハッシュを比較します。

入力のバイト列は組の `push.hex` に置くので、`cargo xtask fuzz-seeds` で全 target の種になります。組を変えたときは、上の手順でハッシュの一覧も作り直してください。

### 手順と期待値

`cases/<名前>.json` に 1 件ずつ置きます。名前の順に流し、組ごとに新しい形（セッション）で始めます。入力はテストの中で作る合成のものか、`samples/` の公開サンプル（[公開サンプルの条件](../../samples/README.md)）にし、受け取った図面は使いません。

```json
{
  "description": "何を確かめる組か",
  "steps": [
    { "push": { "name": "a.dxf", "text": "0\nSECTION\n" } },
    {
      "call": { "v": 1, "op": "open", "input": "a.dxf", "budget": { "input_bytes": 9 } },
      "status": "failed",
      "expect": { "/diagnostics/0/code": "budget.input-bytes.exceeded", "/diagnostics/0/params/requested": 10 },
      "absent": ["/result"]
    }
  ]
}
```

組は `"module"` のフィールドを持てます（[API のスキーマ](../../schema/README.md)）。値はモジュール名か `all` で、`all` の組は、すべてのモジュールを入れた wasm でだけ流します。フィールドがなければ、分けたモジュールで流すとき、手順の入力の形式と op から、それを持つモジュールを選びます。

手順は、次のどれか 1 つのフィールドを持ちます。最初の手順が `session` でなければ、既定の設定でセッションを作ってから始めます。

| フィールド | 中身 |
| --- | --- |
| `session` | セッションを作り直す。`options`（JSON の値）か `options_text`（文字列）で設定を渡す。どちらもなければ既定の設定 |
| `push` | 入力を足す。名前は `name`（文字列）か `name_hex`、中身は `text`（UTF-8）か `hex` か `file`。`file` は、リポジトリの根から書いた `samples/` の中の公開サンプルの道筋（[公開サンプルの条件](../../samples/README.md)）。どれもなければ空 |
| `call` | 要求（JSON の値）を渡す |
| `call_text` | 要求を、文字列のまま渡す。読めない JSON を試すのに使う |
| `call_hex` | 要求を、16 進で書いたバイト列で渡す。UTF-8 でないものを試すのに使う |
| `take` | バイナリの結果を、番号で取り出す |

どの手順にも、次のフィールドを置けます。

| フィールド | 中身 |
| --- | --- |
| `status` | 期待する状態（`ok`・`failed`・`invalid`・`busy`・`panicked`）。書かなければ `ok` |
| `expect` | JSON Pointer と、期待する値。数は値で、オブジェクトはキーの順によらずに比べる |
| `absent` | 応答に、あってはいけない場所の JSON Pointer |

ハッシュの一覧の行は `<組の名前> <手順の番号> <response か blob> <ハッシュ>` です。応答とバイナリの結果を受け取った手順だけが、行を持ちます。

`call` の要求は、流すものがそれぞれの言語で JSON に直して渡します。キーの順や数の書き方が違っても、コアは同じ値として読むので、応答は同じバイト列になります。バイト列のまま渡したいときは、`call_text` か `call_hex` を使います。

### 3D の建物のシーン

scene3d.json は自作の IFC4 です。共有メッシュ、開口を引く壁、円柱、1e12 の座標、mm の単位、地図変換の元値、階・ID・クラス・箱の積、空の選択、不正な条件、予算停止後の再利用を照らします。全応答・blob のハッシュに加え、各言語で 8 種の件数とインスタンスから要素 ID への参照を確かめます。Rust の合成 Building の試験では元モデルの ID 検索にも照合します。VBA は同じ手順を [Excel 64 bit の実機](../vba/README.md#実機の検証結果)で確認しました。

`scene3d_pointcloud.json` は自作の形式 2 の LAS を点群のモジュールで開き、`scene3d` で八分木の節ごとの点の区画を持つ ZMS3 1.1 を返します。点の数・節の数・範囲・座標系、範囲と件数での絞り込み、点群に使えない条件・予算停止の後の再利用を照らします。各言語の読み手は塊ごとの点の数を応答と比べます（[点群の 3D のシーン](../../schema/README.md#点群の-3d-のシーン)）。

`deviation_scene3d.json` は標高 0 の計画面と、規格値の境の差を持つ点で `deviation` の `scene3d` を呼び、差の色の段の表と、段の色で塗った点の区画を返します。境の値の段、範囲と件数での絞り込み、`tolerance` の誤りを照らします（[出来形の差の色分け](../../schema/README.md#出来形の差の色分け)）。

`geo_scene3d.json` は自作の CityGML 2.0 を土木・地理のモジュールで開き、同じ `scene3d` で面を返します。平面直角座標 9 系の北・東の入力を、東・北・高さの m に戻して照らします。ID・型・LOD・系の指定、未対応の階の条件、予算停止後の再利用と空の選択も含みます。Rust の図面との頂点・出所の照合と、全バイトのネイティブ・wasm 比較は[地物の契約](../../schema/README.md#地物の図面とシーン)にあります。

`scene3d_export.json`（BIM モジュール: 自作 IFC4）・`scene3d_export_geo.json`（土木・地理モジュール: 自作 CityGML 2.0 と J-LandXML TIN）・`scene3d_export_dem.json`（点群モジュール: 平面直角座標系の GeoTIFF DEM）は、`scene3d_export` で書き出した GLB・Wavefront OBJ・バイナリ STL の応答と `file` blob の全バイト列ハッシュ、大きな座標の原点移動と解除、色と透明度（BLEND）、役割・要素・LOD・`limit` 絞り込み、空のシーン、不正な条件、予算停止と失敗後の再利用を照らします（#940）。形式の正しさは Khronos 公式の `glTF-Validator` と `pygltflib`・`trimesh` で別に確かめます（[glTF 2.0（GLB）](../../docs/formats/gltf.md)・[Wavefront OBJ](../../docs/formats/obj.md)・[STL（バイナリ）](../../docs/formats/stl.md)）。

`tiles3d_export.json`（BIM モジュール: 地図変換付きと変換なしの自作 IFC4）・`tiles3d_export_geo.json`（土木・地理モジュール: PLATEAU EPSG:6697・WGS 84 EPSG:4326・2D のみ EPSG:6677 の自作 CityGML 2.0）・`tiles3d_export_pointcloud.json`（点群モジュール: EPSG:6677 と 6695 の自作 LAS 1.2）は、`tiles3d_export` で書き出した `tileset.json` と全 GLB タイル（メッシュ・`POINTS` 点群・`EXT_mesh_features`・`EXT_structural_metadata`）の応答と `file` blob の全バイト列ハッシュ、ISG 2.0 ジオイド格子・`box`/`region`・四分木と八分木の分割・座標系や高さ基準の欠落拒否と明示 `local` モード・空タイルセット・予算停止と失敗後の再利用を照らします（#941）。形式と座標の正しさは Cesium 公式の `3d-tiles-validator`・Khronos 公式の `glTF-Validator`・`CesiumJS` で別に確かめます（[3D Tiles 1.1](../../docs/formats/tiles3d.md)）。

`convert_cad` は自作 DXF から P21/JWW への見積もり・実変換・再読を照らします。明細上限によらないハッシュと集計、対応外のスプラインの欠落、作業量・確保量の予算の境界を含みます。`cargo run -p zumen-abi --example convert_cad_case` で入力を作り直します。

### 表の結果（Arrow・TSV）

`table_formats_drawing.json`（図面モジュール: `entities`・`tables`）・`table_formats_bim.json`（BIM モジュール: `building_elements`）・`table_formats_pointcloud.json`（点群モジュール: `pointcloud`・`deviation`）は、各 op の `format: "arrow"`（Arrow IPC ストリーム）と `format: "tsv"`（UTF-8 TSV）の応答・blob ハッシュの一致、0 行表、`scene3d` との併用、不正な `take`、予算超過時の原子性と失敗後の再利用を照らします（#938）。ネイティブの `zm_take_arrow`（Arrow C Stream Interface）と JSON との値・型・行順の一致は、ABI の単体テスト・C のスモークテスト・`bindings/python/tests/arrow_table.py`（`pyarrow`・`DuckDB`）で別に確かめます。

### 低水準の L1 ファイルモデル

`l1_drawing.json`（図面モジュール: DXF の ASCII とバイナリ・公開 DWG の R2000・JWW・SXF の SFC と P21）と `l1_ifc.json`（BIM モジュール: 自作の IFC4）は、`l1_records` による一覧とページ分け・絞り込み、`l1_record` による元のバイト列と形式固有の値（DXF のタグ・DWG のタグ・SXF の属性と文・IFC の属性・JWW のレコード本体）の取得、`l1_apply` による原子的な編集と書き戻し `file` blob・再読・L2 の再同期を照らします（#942）。未知レコードと非対象レコードのバイト列の保持、古いハッシュ・存在しないレコード・予算超過・中断での全面ロールバック、および常駐文書エンジンとの整合は ABI の単体テストで確かめ、書き戻したファイルの形式の正しさは外部のリーダー（ezdxf・ACadSharp・ezjww・ezsxf・IfcOpenShell）で別に照合します。
