# v1.0.0 安定化に向けた技術監査

v0.4.0 から v1.0.0 へ移行し、[決定 0015](https://github.com/zumen-jp/zumen/blob/86192aa34daad415a33dc07f92969aef9a3a1c5e/docs/decisions/0015-add-only-boundary-and-version-floors.md) の長期互換契約を凍結するための技術棚卸し記録です（[#962](https://github.com/zumen-jp/zumen/issues/962)、2026-11-29 時点: パッケージ `0.4.0`・ABI `1`・メッセージスキーマ `1.127`・2D シーン `1.2`・3D シーン `1.1`・図面バイナリ `1.3`・プロファイル書式 `0.1`）。

## 1. 全体サマリー

### 完了した v1.0.0 前の技術整備

- **rustdoc 警告の全面解消**: ワークスペース全体の rustdoc 警告 40 件（12 crate）と、`zumen`（ライブラリ）および `zumen-cli`（バイナリ `zumen`）の文書出力先衝突 1 件を解消し、`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` の通過を確認しました。
- **生成コードの rustdoc エスケープ**: `xtask/src/schema.rs` で `schema/messages.json` の説明文中の `[`・`]`・`<`・`>` をインラインコード外でエスケープするようにし、今後のスキーマ追加でも `crates/zumen-abi/src/messages.rs` に rustdoc 警告が生じないようにしました。
- **`zumen` crate の型漏れ解消**: `crates/zumen/src/lib.rs` の `Session::take_arrow` が未再公開の `zumen_abi1::ffi::ArrowArrayStream` を返していた問題を解消し、`ArrowArray`・`ArrowArrayStream`・`ArrowSchema` を再公開しました。
- **公開 crate メタデータの統一**: 全 47 件の公開対象 crate（`publish = true`）へ `rust-version = "1.99"` と `homepage = "https://zumen.dev"` を統一付与し、主要 crate（`zumen`・`zumen-sdk`・`zumen-base`・`zumen-cli`・`zumen-render`・`zumen-scene3d`）の `readme`・`keywords`・`categories` と `README.md` を整備しました。
- **P0-1 解消（`capabilities.formats` の `ifc` 登録と ID 文書整備）**: `crates/zumen-abi/src/formats.rs` へ `ifc`（`read: true`・`write: true`・`create: true`・`id_rules: 1`）を登録し、`jww` の `family` を台帳と一致する `"jwcad"` へ統一、`crates/zumen-abi/tests/ids/ifc.txt` と 10 形式の `docs/formats/*.md` の `id_rules` 記述および `bindings/conformance/hashes.txt` を更新しました。
- **P0-2 解消（Rust 公開 API の SemVer 保護と 2 層区分）**: `zumen_base::Kind::ALL` を `&[Kind]` へ変更し、`zumen-base`・`zumen`・`zumen-scene3d`（読み手型のみ再公開へ整理）・`zumen-sdk`・`zumen-abi::plugin`（`DrawingApplyOutput` を sealed 化）・`zumen-json`・`zumen-drawing`（内部トレイト sealed 化）・`zumen-building` および生成された `zumen::messages` 全 104 列挙型・全 400 構造体へ `#[non_exhaustive]` とコンストラクターを整備し、全 47 crate へ 2 層 SemVer 方針を明記しました。
- **P1-1 解消（スキーマ・`README`・`compat-check` 補強）**: `schema/messages.json` へ `review_adopt_ids_result` を追加し（`table_item` は後方互換のため未使用定義として明記残置）、`schema/README.md` の全 52 op・命名規則・`limit` 表を補完し、`xtask/src/compat.rs` で `response` 本体／出力専用型・`[[detection]]` 個別規則と優先順・マイナーバージョン更新漏れ・`wit/zumen.wit`・`zumen-live` ワイヤ形式（`ZLDP`/`ZLGS`）の検査を有効化しました。
- **P1-2 確定（`profiles/` は v1.0.0 では `zumen` 内に維持）**: 決定 0004 の分離トリガー（書式 1.0・実務者 PR）が未到達のため、案 A（v1.0.0 では `zumen` 内に維持）を採択しました。
- **コード署名スクリプト基盤の整備（#957 事前準備）**: `xtask/release/sign_binaries.py` と単体テスト、および `xtask/release/README.md` の Windows（Authenticode）・macOS（Developer ID・公証）署名検証手順を整備しました。
- **無料配布チャネルのリリース自動化と組織リポジトリ整備（#958・#959・#960）**: `.github/workflows/release.yml` から v0.4.0 専用の初回公開分岐（`crates_040.py`・`crates-io-after-stbridge`・`pub-dev` の `v0.4.0` 除外）を除き、GHCR マルチアーキテクチャコンテナー（`linux/amd64`・`linux/arm64`、ビルド証明付き）、Android AAR（`arm64-v8a`・`x86_64`）、Homebrew Formula・winget（1.28.0 スキーマ）アーカイブ、Pyodide 純 Python wheel の生成・検証を組み込みました。公開鏡 [`zumen-jp/homebrew-tap`](https://github.com/zumen-jp/homebrew-tap)（v0.4.0 反映済み）と組織既定 [`zumen-jp/.github`](https://github.com/zumen-jp/.github) を新設し、`examples/` は `zumen` 内に維持する方針で確定しました。

### v1.0.0 公開前に残る判断事項（利用者操作・承認待ち）

1. **Windows・macOS のコード署名・公証の有効化（#957、有償のため後回し）**: 証明書・Apple Developer Program 資格情報を準備できた段階で GitHub `release` 環境へ登録し、`.github/workflows/release.yml` へ `xtask/release/sign_binaries.py` を組み込む（有償資格情報の導入前でも技術面・無料配布経路は完了済み）。
2. **v1.0.0 バージョン更新とタグ push**: 利用者の判断でワークスペース・全バインディングを `1.0.0` へ更新し、`v1.0.0` タグ push により公開する。

## 2. スキーマ契約と後方互換検査

### 5 つのスキーマファイルの監査結果

`schema/boundary.toml`（ABI `1`・スキーマ `1.126`）・`schema/messages.json`（52 op）・`schema/scene.toml`（`1.2`）・`schema/scene3d.toml`（`1.1`）・`schema/drawing.toml`（`1.3`）および `catalog/codes.toml` を確認しました。全 52 op は `boundary.toml` の 5 モジュールと完全一致し、すべての定義・フィールドに `description` が付き、識別子はすべて `snake_case` です。

v1.0.0 前に確認すべき具体的な項目は次のとおりです。

| 項目 | 対象 | 現状と影響 | 推奨対応 |
| --- | --- | --- | --- |
| `review_adopt_ids` の結果型欠落 | `schema/messages.json` | 実装は `ReviewAdoptResult` を返すが `review_adopt_ids_result` 定義がなく、TS・.NET・Python の生成型が `unknown`・`JsonAny`・`Dict[str, Any]` になっている | 1.0 前に `review_adopt_ids_result` を追加する（非破壊） |
| 未使用定義 `table_item` | `schema/messages.json` | スキーマ内から参照 0 件、`zumen-abi` 本体の利用も 0 件のまま全言語へ未使用型を生成している | 1.0 前に削除（`schema/compat-allow.toml` 例外付き）するか、そのまま残すかを判断する |
| クロス op の命名非対称 | `schema/messages.json` | 文書ハッシュ前提条件が `hash`（書込 4 op、`l1_apply` のみ必須）と `expected_hash`（読取・幾何 8 op）に分かれる。空間・用紙指定が `entities` のみ `place`（他 12 op は `from`）、ページ送りが `drawing_diff` のみ `cursor`（他 10 op は `offset`）、範囲指定が 2D の `region`（配列）・点群の `region`（オブジェクト）・3D の `box`（Rust は `r#box`）に分かれる | v0.4.0 公開済みのため、改名せず仕様として維持し `schema/README.md` へ明記することを推奨 |
| `limit` の下限・既定値の差 | `schema/messages.json` | 一覧系 9 op は最小 1・既定 1,000・上限 10,000、`delivery_check` は最小 0・既定 10,000、`deviation` は最小 0・省略時 0 件、`pointcloud` は最小 0・上限なし・省略時要約のみ、`convert_estimate` は最小 0・既定 100・上限 1,000、`tiles3d_export` は上限 `u32::MAX`（`scene3d`・`scene3d_export` は上限なし） | 既存の適合ハッシュを維持し、各 op の既定値差を一覧表で明示する |
| 文書の不足・古い説明 | `schema/README.md`・`schema/messages.json` | `schema/README.md` 先頭表に `scene3d.toml` が未掲載で、52 op 中 15 op は個別節がない。`convert_estimate.format` の説明に `geojson`・`sima` とプラグイン対応が未記載 | v1.0.0 の文書仕上げで補完する（非破壊） |

### `cargo xtask compat-check`（`xtask/src/compat.rs`）の監査結果

`.github/workflows/ci.yml`（127 行目）で PR ごとに稼働しており、5 つのスキーマファイルと `catalog/codes.toml` の計 6 ファイルを最新安定タグ（`v*`）と比較します。1.0.0 以降および 0.x のパッチ版では `schema/compat-allow.toml` の例外を拒否する方針も実装済みです。

一方で、v1.0.0 運用前に補強を検討すべき検出ギャップが 4 点あります。

1. **`response` 本体と `blob` の扱い**: `response` は `Shape::Handwritten` のため本体フィールド（`v`・`result`・`diagnostics`・`blobs`）の変更を検査しません。また `reachable_defs` が `response` をたどらないため、`response` のみから参照される `blob` が `output_only` にならず、出力専用オブジェクトへの必須フィールド追加を誤って拒否します（`diagnostic` は `validate_result` 等からも参照されるため共有型として安全に扱われます）。
2. **`boundary.toml` の `detection.rules`**: `check_boundary` は `(format, module)` の組の有無だけを検査し、個別ルール（`bytes`・`lines`・`xml-root`・`zip-entry` など）の削除や優先順変更を検出しません。
3. **追加変更時のマイナーバージョン引き上げ漏れ**: `schema-minor`・`scene.minor`・`scene3d.minor` の引き下げは検出しますが、op・フィールド・列挙値・セクションを足した際にマイナーバージョンを上げ忘れた場合は検出しません。
4. **6 ファイル外のバイナリ・境界契約**: Wasm Component Model の `bindings/wit/zumen.wit`、文書エンジンの表示ワイヤ形式（`zumen-live` の `ZLDP`・`ZLGS`）、および `capabilities.formats[*].id_rules` の変化は `compat-check` の対象外です。

## 3. Rust 公開 crate の API・SemVer・ドキュメント・梱包監査

### 公開対象 crate（全 47 件）と安定性境界の提案

ワークスペース内で `publish = true` の crate は **47 件** あります（`crates/*` の 46 件と `bindings/cli` の `zumen-cli`。非公開は `zumen-wasm-component`・`zumen-c`・`zumen-conformance`・`zumen-plugin-template`・`xtask`・`bench/*`・`fuzz`・`specs/mbt`）。`.github/workflows/release.yml` の `CRATES` と `xtask/src/release.rs` で漏れなく一致しています。

crates.io の依存解決のため `zumen` と `zumen-cli` が依存する内部 crate もすべて `publish = true` ですが、全 47 crate の細部を 1.x で永久固定すると保守コストが過大になります。v1.0.0 公開前に、次の 2 区分を文書と crate 先頭コメントで明示することを推奨します。

| 区分 | 件数 | 対象 crate | v1.0.0 以降の互換方針案 |
| --- | --- | --- | --- |
| 公開安定 API・CLI | 8 | `zumen`・`zumen-sdk`・`zumen-base`・`zumen-json`・`zumen-abi`・`zumen-drawing`・`zumen-building`・`zumen-cli` | Rust SemVer に従い、1.x 系で後方互換を維持する |
| 内部実装 crate | 39 | `zumen-acad`・`zumen-ifc`・`zumen-jww`・`zumen-sxf`・`zumen-live`・`zumen-scene`・`zumen-scene3d`・`zumen-profile` ほか形式・領域・描画・地理・点群 crate | `zumen`・`zumen-cli` の依存として公開するが、直接依存の Rust API は非保証（内部用途）と明記する |

### 外部依存の型漏れと `zumen::scene3d` の露出

- サードパーティ依存（`libm`・`encoding_rs`・`blake3`・`e57`・`earcutr`・`i_overlay`・`manifold-rust`）の型が公開シグネチャへ漏れている箇所は、全 47 crate で **0 件** です。
- `crates/zumen/src/lib.rs` の `Session::take_arrow` が未再公開の `zumen_abi1::ffi::ArrowArrayStream` を返していた問題は、今回の修正で `ArrowArray`・`ArrowArrayStream`・`ArrowSchema` を再公開して解消しました。
- `crates/zumen/src/lib.rs` の `pub use zumen_scene3d as scene3d;` は `zumen-scene3d` 全体を再公開しており、文書上の「3D の列の読み手」に加えて `building::Options`・`export::*`・`write` などの構築・書き出し型まで露出しています。v1.0.0 前に読み手型（`Reader`・`Column`・`Error`・`layout` など）へ絞るか、全面公開を維持するかの確認が必要です。

### v1.0.0 前の SemVer 事前整理リスト（要利用者承認）

ワークスペース全体で `#[non_exhaustive]` は `zumen-geom2d` の 2 箇所のみです。以下はすべて API 破壊を伴うため今回は変更せず、ワークスペース内の実影響件数とともに棚卸ししました。

| 優先度 | 対象 crate・型 | 現状の SemVer リスク | ワークスペース内の影響（定義元 crate 外） | 推奨する 1.0 前の整理 |
| --- | --- | --- | --- | --- |
| 高 | `zumen::messages` の生成 104 列挙型・400 構造体（`xtask/src/schema.rs`） | `#[non_exhaustive]` なし。1.1.0 で op・任意フィールド・列挙値を足すと即 SemVer 破壊になる | 構造体リテラル構築は 1 ファイル 1 箇所（`bench/live/src/compare.rs`） | 列挙型へ `#[non_exhaustive]` を付与する。構造体は `#[non_exhaustive]` + `Default`・コンストラクターまたはビルダーを整備する |
| 高 | `zumen_base::Kind::ALL`・`Kind`・`Error`・`Stop`・`Severity`・`Fidelity`・`ParamType`・`Value`・`Key`・`Exceeded` | `Kind::ALL` が固定長 `[Kind; 8]` で、予算種別追加時に型が変わる。9 列挙型・`Exceeded` に `#[non_exhaustive]` がない（`Limits` は内部非公開で安全） | `Kind` 73 ファイル 89 箇所、`Error` 267 ファイル 938 箇所、`Exceeded` 6 ファイル 14 箇所 | `Kind::ALL` を `&[Kind]` へ変更する。`Kind`・`Error`・`Stop`・`Exceeded` への `#[non_exhaustive]` 付与を検討する |
| 高 | `zumen::Status`・`zumen::Error`・`zumen::Response`・`zumen::scene::{Column, SceneError}` | すべて `#[non_exhaustive]` なし。`boundary.toml` の状態コード追加や応答フィールド追加で破壊になる | `Error`・`Response` の外部リテラル 0 箇所、`Status` 6 ファイル 15 箇所 | `#[non_exhaustive]` を付与し、必要なゲッターをそろえる |
| 高 | `zumen_sdk::{Signature, Rights, ConversionFidelity, Registration, Lowered, RecordInfo}`・`zumen_abi::plugin::{Plugin, Reader, Applier, Lowerer, DrawingApplyOutput}` | 外部プラグイン向け型に `#[non_exhaustive]` がない。`DrawingApplyOutput` が sealed でない | `Registration`・`Plugin` の外部リテラル 0 箇所、`Signature` 12 ファイル 41 箇所 | `Registration`・`Plugin`・`Signature`・`Reader`・`Applier`・`Lowerer` に `#[non_exhaustive]` を付け、`DrawingApplyOutput` を sealed にする |
| 中 | `zumen_drawing`（69 列挙型・121 構造体・4 トレイト）・`zumen_building`（56 列挙型・137 構造体・1 トレイト） | `Drawing2D` はすでに 3 回フィールド追加済みだが `#[non_exhaustive]` なし。内部用途の `Encode`・`ModelSize`・`Point` が通常公開トレイト | `Drawing2D` リテラル 73 ファイル 114 箇所（`templates/plugin` 含む） | `#[non_exhaustive]` 導入または `#[doc(hidden)]`・sealed 化で 1.x の拡張余地を確保する |
| 低 | `zumen_json::{Problem, Invalid, SyntaxError}` | `#[non_exhaustive]` なし（`Value` は JSON 6 型で固定のため exhaustive のままで妥当） | 軽微 | `Problem`・`Invalid`・`SyntaxError` の `#[non_exhaustive]` 化を検討する |

### 梱包内容（`cargo package --list`）の所見

- `zumen`・`zumen-sdk`・`zumen-base`・`zumen-json` の梱包ファイルは最小構成で不要ファイルはありません。
- `zumen-abi` は適合ケース生成用の `examples/*_case.{rs,json}`（28 ファイル）と統合テスト群、`zumen-profile` は `tests/check_building.py`・`*.blake3`・`*.sha256`、`zumen-cli` は `Containerfile`・`live.md` を含んでいます（サイズ圧縮が必要なら `package.exclude` で除外可能です）。
- 各 crate の個別 tarball には `LICENSE-MIT`・`LICENSE-APACHE` ファイル本体は含まれません（SPDX の `license = "MIT OR Apache-2.0"` は全 crate に設定済み）。

## 4. 形式ごとの ID 規則バージョンと適合テスト契約

### 適合テストのカバレッジ

`bindings/conformance/` は **149 組・2,433 ハッシュ**（`hashes.txt`）を持ち、`schema/messages.json` の **全 52 op** を網羅しています。

### `capabilities.formats` と `id_rules` の監査結果

| 区分 | 形式 | `id_rules` | `write` | `create` | 状態・課題 |
| --- | --- | --- | --- | --- | --- |
| 図面（ハンドル・番号キー） | `dxf`・`dwg`・`sxf` | `2` | `true` | `dxf` のみ `true` | `crates/zumen-abi/tests/ids/{dxf,dwg,sxf}.txt` で固定検証済み |
| 図面（レコード・位置系） | `jww`・`sima`・`tiff` | `1` | `jww`・`sima` は `true` | `false` | `jww` のみ `tests/ids/jww.txt` あり。`jww` の `family` が台帳（`jwcad`）と `capabilities`（`jww`）で不一致 |
| 土木・地理・点群・構造 | `landxml`・`citygml`・`fgd`・`extdm`・`geojson`・`las`・`ply`・`xyz`・`e57`・`stbridge` | `1` | `geojson` のみ `true` | `false` | `tests/ids/` 未登録（適合テストの応答ハッシュで間接検証） |
| BIM（**P0 欠落**） | `ifc` | **未報告** | 実装上 `true` | 実装上 `true` | `crates/zumen-abi/src/formats.rs` に未登録のため `capabilities.formats` から完全に欠落。`session.rs` の `create` 判定も `dxf` 固定 |

そのほかの所見は次のとおりです。

- **台帳と判定規則**: `formats/ledger.toml` の `place = "core"` は 32 形式です。`open` 対象の 17 形式（+ 図面バイナリ `drawing`）のうち 15 形式が `schema/boundary.toml` に自動判定規則を持ち、識別子のない `extdm`・`geojson`・`xyz` の 3 形式は明示的な `open.format` 指定専用です。残り 14 形式は補助入力・照合専用または出力専用です。
- **確かめた度合いの残件**: `formats/ledger.toml` で `read = "synthetic"` のみにとどまる形式は `extdm`・`fgd`・`sima` の 3 形式です（`sima.write` は `external`）。
- **文書とコメント**: `docs/formats/` のうち `sima`・`stbridge`・`citygml`・`fgd`・`extdm`・`geojson`・`ply`・`xyz`・`e57` は `id_rules` バージョン番号の記述が未整備です。また `crates/zumen-abi/src/formats.rs` 481 行目に「読めるのは R2000 だけ」の古いコメントが残っています。

## 5. `profiles/` 分離の比較と判断材料（決定 0004）

### 現状の規模と依存関係

- **ファイル規模**: `profiles/` 配下は **22 ファイル・合計 159,783 バイト**（9 プロファイル版の `profile.toml` と生成済み `profile.json`、版別 README 2 件、`profiles/README.md`、`profiles/LICENSE.md`［CC BY 4.0］）。
- **プロファイル書式バージョン**: 現在は `"0.1"`（`crates/zumen-profile/src/profile.rs` の `FORMAT_MAJOR = "0"`）です。決定 0004 の分離トリガーである「スキーマが 1.0 になったとき」「実務者からの貢献が始まったとき」のいずれもまだ満たしていません。
- **リポジトリ内の直接参照箇所（計 17 ファイル + 文書 5 件）**:
  - 生成・検査（2 ファイル）: `xtask/src/profiles.rs`（`zumen_profile::CHECKS`・`FORMAT_MAJOR` および `formats/ledger.toml` の `specs` と突き合わせて `profile.json` を生成）・`xtask/src/main.rs`。
  - Rust テストの `include_bytes!`（11 ファイル、4 crate）: `crates/zumen-abi/src/session/deviation_tests.rs`・`crates/zumen-abi/tests/delivery_eizen.rs`・`crates/zumen-asbuilt/tests/deviation.rs`・`crates/zumen-delivery/tests/{check,eizen,read}.rs`・`crates/zumen-profile/src/tests.rs`・`crates/zumen-profile/tests/{building_submission,ifc_door}.rs`・`crates/zumen-profile/tests/support/{building,drawing}.rs`（`examples/{building,drawing}_contract.rs` 経由で CI の WASI 検証にも接続）。
  - 検証スクリプト・CI（4 ファイル）: `xtask/verify/dtd/profile.py`・`examples/hosts/test_hosts.py`・`examples/jwcad-ext/test_jwcad_ext.py`・`.github/ci/checks.py`。
  - **参照なし**: `site/`・`bindings/conformance/cases/*.json`（各ケース内に最小 JSON を埋め込み済み）・全 crate の本番ライブラリコード・`.github/workflows/release.yml` の配布成果物。

### 案 A 対 案 B の比較

| 観点 | 案 A: v1.0.0 では `zumen` 内に維持（推奨） | 案 B: v1.0.0 で `zumen-jp/profiles` へ分離 |
| --- | --- | --- |
| 決定 0004 との整合 | プロファイル書式が `0.1` で実務者 PR も未開始のため条件に合致 | メッセージスキーマ 1.0 ではなくパッケージ 1.0 に合わせて前倒し分離 |
| v1.0.0 前の追加作業 | **なし**（現行 CI・テスト・`xtask codegen` をそのまま維持） | 新リポジトリ作成・独立検査ツール整備・上記 17 ファイルと文書 5 件の改修・書式 1.0 確定が必要 |
| `zumen_profile::CHECKS`・台帳との同期 | 1 つの PR で原子的に検査・更新できる | リポジトリ間で規則追加・検証のずれ（バージョン同期コスト）が生じる |
| ライセンス境界 | `profiles/LICENSE.md`（CC BY 4.0）で分離済み、配布バイナリへ未同梱 | リポジトリ単位で MIT / Apache-2.0 と CC BY 4.0 を完全に分離できる |
| 基準改定のリリース頻度 | `zumen` のコミット履歴を共有（データ改定だけタグなし配信も可） | コアのリリースと独立してプロファイル版を配布できる |

### 将来分離するときの移行手順（案 A 採択時の備忘・案 B 採択時の作業一覧）

1. `zumen-profile` の書式バージョンを `"1.0"` に安定化し、`profile.toml` の検証・`profile.json` 生成を `formats/ledger.toml` 非依存の独立コマンド（例: `zumen-profile-cli` または `zumen` サブコマンド）へ切り出す。
2. 上記 11 件の Rust テストの `include_bytes!("../../../profiles/...")` を最小の合成プロファイル JSON へ置き換え、`zumen` 単独で全テスト・WASI 契約テストが完結するようにする。
3. `zumen-jp/profiles` を作成して `profiles/` の履歴を移し、`xtask/verify/dtd/profile.py`・`examples/hosts/test_hosts.py`・`examples/jwcad-ext/test_jwcad_ext.py` の参照先と `docs/` のリンクを更新する。

## 6. v1.0.0 公開に向けた確認チェックリスト（#962）

- [x] **P0-1**: `capabilities.formats` へ `ifc` を登録し（`read: true`・`write: true`・`create: true`・`id_rules: 1`）、`jww` 系統の整合・IFC 固定 ID・10 形式の `id_rules` 文書・`capabilities.json`・`hashes.txt` を更新する。
- [x] **P0-2**: 第 3 節の SemVer 事前整理（`zumen::messages` の `#[non_exhaustive]`、`zumen_base::Kind::ALL` の `&[Kind]` 化、公開 8 crate と内部 39 crate の境界明記、`zumen::scene3d` の読み手型への絞り込み、`DrawingApplyOutput` と内部トレイトの sealed 化）を適用する。
- [ ] **P0-3**: Windows・macOS のコード署名と公証（#957、`xtask/release/sign_binaries.py` 整備済み）の証明書・資格情報を `release` 環境へ登録し、利用者承認のもとで `.github/workflows/release.yml` へ組み込む（あわせて `v0.4.0` 専用分岐の整理と GHCR 公開ジョブ可否を確定する）。
- [x] **P1-1**: `review_adopt_ids_result` の追加、`table_item` の互換維持方針の明記、`schema/README.md` の全 52 op 補完、`xtask/src/compat.rs` の 4 件のギャップ補強を実施する。
- [x] **P1-2**: `profiles/` 分離について案 A（v1.0.0 では `zumen` 内に維持）を採択する。
- [ ] **最終公開**: 下のリリースノート案をもとにバージョンを `1.0.0` へ更新し、利用者の `v1.0.0` タグ push により公開を完了する。

## 7. v1.0.0 リリースノート案

- **安定契約の凍結**: C ABI `1`・メッセージスキーマ `1.x`（52 op、追加のみの後方互換を `cargo xtask compat-check` で継続検証）・2D シーン `1.2`・3D シーン `1.1`・図面バイナリ `1.3`・Wasm Component Model（`wit/zumen.wit`）・文書エンジン表示ワイヤ（`ZLDP`/`ZLGS`）・公開 Rust API 8 crate（`zumen`・`zumen-sdk`・`zumen-base`・`zumen-json`・`zumen-abi`・`zumen-drawing`・`zumen-building`・`zumen-cli`）および形式ごとの `id_rules` を長期互換の対象として固定する。
- **対応環境下限**: [対応する環境](support.md) に記載の 64 bit OS（Windows 10/11 x64・ARM64、macOS 14 arm64、glibc 2.34 以降の Linux x64・arm64、Android 12 API 31、iOS 17、WebAssembly）、Rust 1.99、Node.js 24、Python 3.12、.NET 8/10、Go 1.26、Java 21、Dart 3.5、Swift 6。
- **主な配布先**: crates.io、npm（`@zumen-jp/zumen`・`@zumen-jp/view2d`・`@zumen-jp/view3d`・`@zumen-jp/react`）、PyPI（`zumen`）、NuGet（`Zumen`）、Maven Central、pub.dev、Go・SwiftPM ミラー、GitHub Releases（CLI・C/C++ CMake・VBA7 ZIP・Android AAR）、および配布レシピ（[配布レシピの手順](release-recipes.md)）。
