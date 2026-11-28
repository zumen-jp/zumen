# プラグインのひな形

zumen の外部のリポジトリに置く形式（プラグイン）のひな形（[形式台帳の書き方](../../formats/README.md)・[API のスキーマ](../../schema/README.md)）。このリポジトリでは、テストのための形式「zumen の線分の一覧」（`zumen_lines`）で、3 つの束ね方を確かめる。

| ファイル | 中身 |
| --- | --- |
| `src/lib.rs` | コーデック（読み書き）・図面モデルへの lift・その場編集（`Apply`）・変換書き出し（`Lower`）・診断の code・レジストリに登録する `PLUGINS`・wasm の `zm_plugin_init` |
| `src/main.rs` | 「コアとプラグイン」の CLI |
| `ledger.toml` | プラグインの形式の台帳 |
| `catalog.ja.json` | プラグインの診断の文 |
| `plugin.json` | JavaScript のラッパーに渡す、判定の規則 |
| `tests/forms.rs` | SDK の契約（往復・ID・予算と中断の原子性）、Rust で束ねる形、`process` の形、図面モデルのバイナリで渡す形のテスト |
| `tests/wasm.mjs` | wasm の別のモジュールの形での読み取り・`apply`・`convert_estimate`・`convert` と、コアの図面のモジュールとの受け渡しのテスト |

## 新しいプラグインを作る手順

1. このフォルダーを、新しいリポジトリに写す。`Cargo.toml` の `version.workspace` などを値にし、zumen の crate の `path` を外して `version` だけにする。
2. 台帳を書く。`ledger.toml` に形式の項目を書き、`place` を `plugin`、`repository` をそのリポジトリにする。キーは、コアの台帳（`formats/ledger.toml`）のキーとぶつからないものにする。権利が `public` でなければ、許諾の根拠を `rights-note` に書く。
3. コーデックを書く。`zumen_sdk::Codec` と、`FileModel`・`Lift<Drawing2D>`（建物の形式なら `Lift<Building>`）を実装する。判定の規則（`SIGNATURES`）は、コアの形式とぶつからないものにする。コアの形式は、プラグインの前に試す。書き戻しにも対応する場合は、以下を任意で追加する。
   - その場編集（`apply`・`building_apply`）: `Codec::write` と `zumen_sdk::Apply<zumen_drawing::Changes>`（建物は `Apply<zumen_abi1::BuildingChanges>`）を実装し、`Plugin::of`（または `Plugin::building`）に `.with_apply::<C>()`（建物は `.with_building_apply::<C>()`）を続ける。
   - L2 モデルからの変換書き出し（`convert`・`convert_estimate`）: `zumen_sdk::Lower<Drawing2D>`（建物は `Lower<Building>`）を実装し、`.with_lower::<C>()`（建物は `.with_building_lower::<C>()`）を続ける。
   - 書き戻しフックを足さなければ、従来の読み取り専用プラグインとして動く。
4. 診断の code を書く。名前は形式のキーと `.` で始め（`<キー>.file.invalid` など）、`zumen_base::Code::plugin` で作る。文は `catalog.<言語>.json` に書く。describe の op には、コアのカタログ（`catalog/<言語>.json`）の `codes` にプラグインの `codes` を足したものを渡す。
5. テストを書く。`zumen_sdk::testkit` の `read`・`stops_at_same_place`・`survives`・`survives_lift` で読み取りの契約を確かめ、書き戻しに対応する形式では `roundtrip`・`lower_roundtrip`・`lower_model_roundtrip`・`ids_preserved_by_roundtrip`・`ids_after_edit`・`apply_atomic`・`lower_atomic`・`survives_lower` で往復・ID の規則・予算停止と中断の原子性を確かめる。テストのデータは、テストの中で作る合成のものにする。
6. 束ねる。
   - Rust: プラグインの crate を依存に足し、`zumen_abi1::install(PLUGINS)` を呼んでからセッションを作る。登録はプロセスで 1 度だけで、登録の後に開いた文書から、コアの形式でない入力をプラグインで試す。
   - wasm: `cargo build --lib --target wasm32-unknown-unknown --release` で、プラグインの形式だけを持つモジュールを作る（`zumen-abi` の `plugin` の feature）。JavaScript のラッパーの `loadModules` に、`plugin.json` の中身に `ops`（読み取り専用なら `MODULES.plugin.ops`、書き戻しを持つ場合は `apply`・`convert`・`convert_estimate` を足したもの）と `load` を足したものを渡す。ラッパーは、読み込んだときに `zm_plugin_init` を呼ぶ。プラグインのモジュールで開いた文書を `lift` の op で図面モデルのバイナリ（`ZMDR`）にし、`take` で取り出したバイト列を、コアの図面のモジュールのセッションに `push` して `open` すると、元の形式とハッシュの文書として、図面を読む op（drawing・entities・scene など）を使える。逆に、コアの図面のモジュールから `lift` した図面モデルのバイナリをプラグインのモジュールに `push` して `open` すると、`convert_estimate`・`convert` でプラグイン形式へ書き出せる。
   - ネイティブで呼ぶ言語: `cargo build --release` で作る実行ファイルが、「コアとプラグイン」の CLI になる。各言語のラッパーは、設定の `engine` を `process` にし、`process_path` にその実行ファイルを渡す。

## 今の制約

- プラグインの形式は、図面の形式（`Lift<Drawing2D>`、`Plugin::of`）か建物の形式（`Lift<Building>`、`Plugin::building`）として登録する。書き戻しのフック（`with_apply`・`with_lower`・`with_building_apply`・`with_building_lower`）を足さない場合は読むだけで、`apply`・`building_apply`・`convert`・`convert_estimate` の出力先には使えない。建物の形式の wasm のモジュールは、`zumen-abi` の `bim` の feature と一緒に作る。
- プラグインの図面に対する `apply` の `copy` では、別文書（`from_doc`）や別の配置先（`place`）を指定する拡張複写は対象外とする。入力なしの空文書作成（`create`）はコアの対応形式に限る。
- wasm のモジュールから図面のモジュールへの受け渡しは、ラッパーの `Modules.open` が行う（[API のスキーマ](../../schema/README.md)）。
- `.cargo/config.toml` は、wasm のモジュールから名前のセクション（関数の名前）を除く設定（[wasm のビルド設定](../../.cargo/config.toml)）。ひな形を写したリポジトリの根に置く。
- 建物の形式のプラグインの wasm のモジュールは、コアの建物のモジュールを中に持つ（`bim` の feature）。建物モデルのバイナリで公式のモジュールとやり取りする作りは、使う建物の形式のプラグインの予定がないので作らない（[#484](https://github.com/zumen-jp/zumen/issues/484)）。
- コアのワークスペースで試すため、このフォルダーの crate はワークスペースの一員で、zumen の crate を `path` で指す。
