# IDS の名前の要件を外部実装と照らす

公開の Text2BIM の IFC2X3 に、自分で定めた IDS 1.0 の名前の要件を当て、公開操作の `ids_check` と IfcTester 0.9.0 の判定を比べます（#522）。コアの実装ソースを比較の根拠にしません。

## 入力と期待する値

IFC は [サンプル台帳](../../../samples/ledger.toml)の `ifc/text2bim/sample_model.ifc` を使います。MIT の公開ファイルで、既存の台帳どおりにヘッダーの端末の道筋を除いたものです。258,353 バイト、SHA-256 は `f3e6b444dfc08bea7b1a8c74746ce4ad4752951fd2912df067f1bf65dff72797` です。入力と MIT の本文をキットへ写し、元を変更しません。

`cases.py` に要件と期待する全 GlobalId を固定します。IfcTester の公開 API で IDS を書き、UTF-8・BOM 付き UTF-16LE・BOM 付き UTF-16BE の 3 組を作ります。buildingSMART の例や XSD を写したものではありません。

| 仕様 | 直接のクラス | 名前の要件 | 対象 | 不適合 |
| --- | --- | --- | ---: | ---: |
| `wall-name-required` | IFCWALL | 必須 | 7 | 1 |
| `wall-name-exact` | IFCWALL | `Exterior Concrete Wall` と一致 | 7 | 1 |
| `wall-name-wrong` | IFCWALL | 自作の一致しない値 | 7 | 7 |
| `wall-name-prohibited` | IFCWALL | 存在を禁止 | 7 | 6 |
| `standard-name-required` | IFCWALLSTANDARDCASE | 必須 | 2 | 0 |
| `standard-name-wrong` | IFCWALLSTANDARDCASE | 自作の一致しない値 | 2 | 2 |

IFCWALL は直接のクラスの 7 要素で、IFCWALLSTANDARDCASE の 2 要素を含めません。各文字コードで 6 仕様、延べ 32 対象、17 指摘を比べます。全体では 18 仕様の結果です。同じ IFC 要素を複数の仕様で評価するので、対象や指摘の合計は固有の要素数ではありません。

## 実行

Python 3.13 の専用環境へ、`requirements.txt` の固定版を wheel だけで入れます。IfcTester が宣言する依存のうち、今回呼ばない報告書と BCF の依存は入れません。`bcf-client`・odfpy・pystache・flask はこの検査に不要です。IfcTester と IfcOpenShell は LGPL の外部プログラムとして別に動かし、Cargo の依存や配布物には入れません。公開 API の説明だけを参照し、実装ソースを読みません。

```sh
python -m pip install --only-binary :all: --no-deps -r xtask/verify/ids/requirements.txt
cargo build --locked -p zumen-cli --bin zumen
python -I xtask/verify/ids/check.py --cli target/debug/zumen --out ../zumen-ids-check
python -I xtask/verify/ids/test_check.py ../zumen-ids-check
```

Windows では CLI を `target/debug/zumen.exe` に替えます。出力先は Git の外の新しいフォルダーに限り、既存の内容を消しません。終了値は、一致が 0、不一致が 1、入力・ツール・実行の失敗が 2 です。毎晩の CI の `ids` ジョブも同じ検査を流し、`verify-ids` にキットを残します。

## 比べ方と記録

外部実装の対象・不適合の全 GlobalId を、固定した期待値と照らします。コアの成否・対象数・不適合数・未対応数・指摘総数、各指摘の仕様名・code・重大度・件数・場所・パラメーターを別に照らします。指摘の順序は問いませんが、重複を消さず、欠落・余分な指摘・次ページの取り残しも失敗にします。数値の代わりの真偽値も受け付けません。

同じプロセスで各要求を 2 回呼び、整形した JSON 応答が同一であることも確かめます。生の転送バイト列や環境間の一致を示す検査ではありません。`test_check.py` は保存した実測値を改変する反例と正常な列挙順の変更、出力先の保護を含む 25 テストです。

`results.json` は完了状態、比較結果、入力と CLI の SHA-256、チェックアウトのコミット、比較スクリプトと成果物のハッシュ、外部ツールの全固定版を記録します。コミットだけで渡された CLI のビルド元を証明できるわけではないため、上記のビルドを同じチェックアウトで実行してください。`api.json` に要求と応答、`expected.json` に期待値、各文字コードのファイルに外部観測・コア応答・差を残します。失敗時も未完了を記録し、外部実装の例外本文やソース行は写しません。

2026-11-16 に Windows x64・Python 3.13.17 で 18 結果と比較器の 25 テストが通りました。Linux の結果は CI の実行記録で確認します。

## 範囲の限界

上記の名前の検査は自作 IDS の entity と attribute（Name）を対象にします。自分で定めた要件の照合なので、IDS の読みの段は `synthetic` のままにします。実機の表示、ネイティブと wasm の一致、CAD の実機確認率はこの結果に含めません。

buildingSMART/IDS の `development/LICENSE` は CC BY-ND 4.0 でした（2026-11-16、Git blob `18f0e4d4846260986bd05a14a8988e2342567385`）。個々の例の別の許諾は未確認のため、例と XSD は同梱していません。公開 API は [IfcTester の使い方](https://docs.ifcopenshell.org/ifctester.html)と [API の説明](https://docs.ifcopenshell.org/autoapi/ifctester/ids/index.html)を参照しました。

## 国内積算用の公開原本

buildingSMART Japan 土木委員会が公開する令和 7 年度用（202510_01）の「共同溝・プレキャスト躯体工」を対象にします。原本の版は `202510.01`、Git blob は `bc23b654c433a40072b1559dc7c8651c10bc6202`、長さは 15,808 バイト、SHA-256 は `26c98dccc6812bc941bacde073c457b0821bc765c44419761dc38b0c7fa2ca9c` です。[権利者の公開場所（固定版）](https://github.com/buildingSMART-Japan/bSJ_IDS/tree/808615294d4c3e2e9d7c2673182d06934c818e8c/bimcim-cost-estimation)・[原本へのリンク（#922）](https://github.com/zumen-jp/zumen/issues/922)

原本の許諾は [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/deed.ja) です。権利者の公開場所から取得したファイルをリポジトリの外に置きます。検査は IFC2X3 の EXPRESS を [buildingSMART の公開元](../express/README.md)から取得し、長さとハッシュを確認して ObjectType を引きます。原本やその書き換え、IFC のスキーマは配布物や検査の出力に残しません。

```sh
cargo build --locked -p zumen-cli --bin zumen
cargo build --locked --release -p zumen-abi --target wasm32-unknown-unknown
python -I xtask/verify/ids/cost.py --ids ../input.ids --cli target/debug/zumen --wasm target/wasm32-unknown-unknown/release/zumen_abi1.wasm
```

上記の固定版を入れた Python と Node.js を使います。Windows では CLI の末尾に `.exe` を付けます。2026-11-21 に Windows x64 で次の結果を得ました。

- **原本の読み取り**。原本の根は名前空間のない `ids` です。IfcTester 0.9.0 の公開リーダーは `IdsXmlValidationError` で止まり、同梱の XSD が根を認識できません。`ids_check` は `ids.file.invalid`（`near=ids`、バイト 40〜15,808）を返します。対象・不適合の件数は両方とも取得できません。
- **参考入力の判定**。メモリ上で IDS の要素名に IDS 1.0、restriction と enumeration に XML Schema、schemaLocation に XML Schema Instance の名前空間を割り当てます。IfcTester の XSD でこの入力を検証し、同じ入力を両実装に渡します。各仕様の ObjectType と IFCREAL のプロパティで対象を選び、3 つの必須 IFCTEXT を調べます。単純値に加え、2・3 番目の仕様には文字列の列挙があります。列挙は先頭の候補を適合例に使います。
- **対象と不適合**。各仕様で適合、最後の必須値が欠ける要素、ObjectType が異なる要素を 1 つずつ作ります。まとめた IFC で 3 仕様は順に GlobalId の末尾（22 桁の 0 埋め）が 100・200、400・500、700・800 の要素を対象にし、それぞれ 200、500、800 に不適合が 1 件ずつありました。単体の 9 モデルでも各要素の該当・不該当を確認しました。対象数・不適合数・不適合の GlobalId は IfcTester と一致し、未対応の要件は 0 件でした。
- **環境間の一致**。10 モデルそれぞれについて、IFC を開く要求、原本の照合、参考入力の照合を同じ順で流しました。30 応答の状態と UTF-8 バイト列の SHA-256 がネイティブ CLI と Node.js の wasm で一致しました。

## 全 6 facet・3 版と公開 MIT IDS の照合（#956）

`facets.py`（補助 `facets_external.py`・反例試験 `test_facets.py`）は、上記の名前専用キット（`check.py`）に加えて、IDS 1.0 の全 6 facet（`entity`・`attribute`・`classification`・`property`・`material`・`partOf`）、各種制限（`simpleValue`・`enumeration`・`pattern`・`minInclusive`/`maxInclusive`/`minExclusive`/`maxExclusive`・`length`/`minLength`/`maxLength`）、`cardinality`（`required`/`optional`/`prohibited`）、`minOccurs`/`maxOccurs` を IFC2X3・IFC4・IFC4X3_ADD2 の 3 版で IfcTester 0.9.0（IfcOpenShell 0.9.0.post1）と照合します。あわせて、MIT で公開される第三者の IDS サンプル 3 点（`samples/ids/`）を公開 IFC4・IFC4X3 サンプルと組み合わせて照合します。

```sh
python -I xtask/verify/ids/facets.py --cli target/debug/zumen --out ../zumen-ids-facets
python -I xtask/verify/ids/test_facets.py
```

EXPRESS スキーマは [EXPRESS の照合キット](../express/README.md) と同じく実行時に buildingSMART の固定コミットからハッシュ照合付きで取得します（`--express-dir` で作業外のキャッシュも指定可）。2026-11-28 に Windows x64・Python 3.13.17・IfcTester 0.9.0・IfcOpenShell 0.9.0.post1 で全 10 ケース（204 仕様: 完全一致 174 仕様、要素単位で照合済みの既知差・保守的 `unknown` 30 仕様）と `test_facets.py` の 6 テストが通りました。

- **公開 MIT IDS × 公開 IFC サンプル（全件 100% 一致・未対応 0 件）**:
  - `samples/ids/ifc-ids-mcp-wall-fire-rating.ids` × `samples/ifc/gni/model_9.ifc`（IFC4、壁 20 要素→不適合 20）
  - `samples/ids/ifc-ids-mcp-wall-fire-rating.ids` × `samples/ifc/gni/model_125.ifc`（IFC4、壁 78 要素→不適合 78）
  - `samples/ids/bsdd-fruitvegs.ids` × `samples/ifc/rinya/wood-office-architecture.ifc`（IFC4X3_ADD2、6 仕様・317 要素→不適合 317、5 仕様は該当 0）
  - `samples/ids/ids-audit-partof-voids-fills.ids` × `samples/ifc/gni/model_9.ifc`（IFC4）および天窓・屋根の該当/合格合成 IFC4（2 要素→合格 1・不適合 1）
- **IDS 1.0 仕様と IfcTester 0.9.0 の実装差（要素単位で明示照合）**:
  - `attribute` の長さ寸法: IDS 1.0 `units.md` に従い `zumen` は 2,100 mm を SI 2.1 m に換算して照合するのに対し、IfcTester 0.9.0 はプロジェクト単位の生値（2100.0）と比較します（メートル単位モデルでは双方一致）。
  - `IFCMASSMEASURE`（`Qto` 質量）: IDS 1.0 `units.md` の SI 基準 kg に従い `zumen` は `KILO GRAM` の 500 を 500 kg として照合するのに対し、IfcTester 0.9.0 は g 基準で 1,000 倍（500000）します。
  - `attribute` の `cardinality="optional"`: 未設定（`$`）について IDS 1.0 仕様どおり `zumen` は合格にしますが、IfcTester 0.9.0 は `None` を不適合にします。
  - `maxOccurs="0"`（禁止仕様）に該当要素があるとき: 双方とも `status = failed`・同一の `applicable` 集合になりますが、IfcTester 0.9.0 は `failed_entities=[]`、zumen は各要素に `ids.applicability.exists` を返します。
- **建物モデルの未保持項目による保守的 `unknown`**:
  - 分類体系一致＋コード不一致（親 `IfcClassificationReference` 階層を保持しないため）、およびファイル内に `IfcMaterial.Category` や `LayerSetName` などの未保持名がある場合の材料不一致は保守的に `unknown` とします。未変換プロパティ種別・未保持材料名を含まないファイルでは `IdsLookup` / `LiveIdsLookup` が不足プロパティ・不一致材料を確定 `failed` として返します。
