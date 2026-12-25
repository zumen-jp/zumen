# WebAssembly Component Model（WIT）の調査と設計

zumen の wasm 向け API は、[決定 0011](https://github.com/zumen-jp/zumen/blob/86192aa34daad415a33dc07f92969aef9a3a1c5e/docs/decisions/0011-bindings-through-ffi.md) で「当面は import を持たないコアモジュール（`zumen_abi1.wasm`）を使い、ホストの対応がそろったら同じ形のまま WIT（WebAssembly Component Model）に移る」と定めています。この文書は、2026-11-28 時点の対象ホストの対応状況とライセンス、[`schema/boundary.toml`](../schema/boundary.toml) から生成する [`wit/zumen.wit`](../wit/zumen.wit) の設計、試作コンポーネントによる適合テストの検証結果、およびコアモジュールとの併存・移行条件をまとめた記録です（#948）。

## 対象ホストの対応状況とライセンス

2026-11-28 に各公式リポジトリのリリース・実装・issue とライセンス表記を直接確認した結果です。W3C WebAssembly Community Group において、Component Model 提案は確認時点で Phase 1 です。

| ホスト・ツール | 確認バージョン（日付） | Component Model / WASI Preview 2 対応状況 | ライセンス | `deny.toml` 適合 |
| --- | --- | --- | --- | --- |
| `wasmtime` | `v51.0.0`（2026-11-20） | **完全対応（Tier 1）**。`component-model`・`component-model-async`・WASI Preview 2（`wasi-io`・`wasi-clocks`・`wasi-filesystem`・`wasi-random`・`wasi-sockets`・`wasi-http`）と Rust・C の Embedding API がすべて Tier 1 | `Apache-2.0 WITH LLVM-exception` | 適合 |
| `wasmtime-py` | `51.0.0`（2026-11-20） | **対応済み**。`wasmtime.component` に `Component`・`Linker`（`add_wasip2`・`add_wasi_http`）・`Instance`・`Func`・全 WIT 値型・`ResourceAny` / `ResourceHost` を実装 | `Apache-2.0 WITH LLVM-exception` | 適合 |
| `wasmtime-dotnet` | `v50.0.1`（2026-11-06） | **部分対応（WIP）**。`v50.0.1` で `Component`・`ComponentLinker`（`AddWasiPreview2`）・`ComponentInstance`・`ComponentFunction`・複合値型が入ったが、`resource` 型が未実装（issue #324 が open） | `Apache-2.0 WITH LLVM-exception` | 適合 |
| `wasmtime-go` | `v51.0.0`（2026-11-20） | **部分対応（実行不可）**。読み込み・インスタンス化・`GetExportIndex` までで、export 関数の呼び出しと値表現（#290）・ホスト関数とリソース（#291）・同期 WASIp2 登録（#292）・複合値型（#283）が未実装。加えて cgo 必須 | `Apache-2.0 WITH LLVM-exception` | 適合 |
| `wazero` | `v1.12.0`（2026-05-29） | **未対応**。コアモジュールと WASI Preview 1 のみ対応。メンテナーは issue #2200・#2289 で、Component Model が W3C 勧告に、WASI が v1.0 になるまで本体では対応しない方針を明示してクローズ済み | `Apache-2.0` | 適合 |
| `Chicory` | `1.7.5`（2026-03-24） | **未対応**。純 Java・JNI なしのコアモジュール・WASI Preview 1 ランタイム。issue #673（WASI P2 対応）は Phase 1 の仕様変更リスクと `CONTRIBUTING.md` の成熟提案優先方針によりクローズ済み | `Apache-2.0` | 適合 |
| `jco` | `jco-v1.42.0`（2026-11-13） | **完全対応（トランスパイル方式）**。`jco transpile` で Component をコア wasm と ES モジュール JS へ展開し、Node.js・ブラウザーの両方で実行可能。WASI Preview 2 は `preview2-shim` で提供（import なしコンポーネントはシム不要） | `Apache-2.0 WITH LLVM-exception` | 適合 |
| ブラウザー標準 API | Chrome/Edge 113+・Firefox 141+・Safari 26+ | **未対応**。標準の `WebAssembly` API はコアモジュールのみ。ブラウザーで Component を動かすには `jco transpile` などの変換が必要 | ブラウザー標準 | 対象外 |
| `wit-bindgen`（周辺） | `v0.63.0`（2026-10-14） | Rust ゲスト側の WIT バインディング生成と Canonical ABI グルーを提供 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | 適合 |
| `wasm-tools`（周辺） | `v1.263.0`（2026-10-30） | WIT 構文検査（`component wit`）とコアモジュールからの Component 組み立て（`component new`）を提供（`jco` にも同梱） | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | 適合 |

### ライセンスの確認

- 調査した 7 ホストおよび `wit-bindgen`・`wasm-tools` はすべて `Apache-2.0` または `Apache-2.0 WITH LLVM-exception`（`MIT` との選択を含む）であり、[`deny.toml`](../deny.toml) の許可リストに適合します。GPL・AGPL・LGPL・MPL の実装は含みません。
- 試作 crate（`crates/zumen-wasm-component`）で追加した `wit-bindgen 0.64.1`（`default-features = false, features = ["macros", "realloc", "std"]`）と、ワークスペースのほかの crate が使わない推移的依存 18 crate についても、`cargo tree` で全ライセンスが `MIT`・`Apache-2.0`・`Apache-2.0 WITH LLVM-exception`・`Zlib` の範囲に収まることを確認しました（2026-12-25）。

### 各言語バインディングへの影響

- **Go（[`bindings/go/`](../bindings/go/README.md)）**: 現行は cgo なしの `wazero v1.12.0` を採用しています。`wazero` は Component Model 非対応であり、`wasmtime-go` も関数呼び出し未実装かつ cgo 必須（Go 1.27.4 と同梱 `libwasmtime.a` の問題 #299 も報告中）のため、Go ではコアモジュールが引き続き必須です。
- **TypeScript・JavaScript（[`bindings/js/`](../bindings/js/README.md)）**: 現行は依存ゼロの素の ESM で `WebAssembly.Module`・`WebAssembly.Instance` を直接呼び、5 分割モジュールの遅延取得・`zm_push_owned` による入力メモリの半減（300 MiB 入力で約 602 MiB から 301 MiB）・Web Worker 間のコンパイル済みモジュール共有を備えています。`jco transpile` 経由でも動作しますが、追加の生成グルーとバンドラー検証が必要になります。
- **Python・.NET・Java**: 現行の公式ラッパーはいずれも C ABI（`ctypes`・P/Invoke・JNA）を使用しており、ランタイムの追加依存を増やしていません。将来 wasm サンドボックス実行の選択肢を足す場合、`wasmtime-py` は実行可能ですが、`wasmtime-dotnet` は `resource` 未対応、`Chicory` は Component Model 未対応です。

## WIT 定義と `schema/boundary.toml` の対応

[`wit/zumen.wit`](../wit/zumen.wit) は [`schema/boundary.toml`](../schema/boundary.toml) を正本として [`xtask/src/wit.rs`](../xtask/src/wit.rs) が自動生成します。生成結果は `cargo xtask codegen` で更新し、`cargo xtask codegen --check` で常に正本との一致を検査します。

- **パッケージと世界**: `package zumen:abi@1.0.0;`（ABI のメジャーバージョンに固定し、`schema-minor` の増加でインターフェース名が変わらないようにします）、`interface boundary`、`world zumen { export boundary; }`。
- **自己完結・import ゼロ**: 外部の `wit/deps` と WASI への import を一切持ちません。全体版と分割モジュール（`drawing`・`bim`・`civil`・`pointcloud`・`plugin`）はすべて同じ `world zumen` を公開し、持たない op には既存と同じく `call.op.unsupported` を返します。

| `schema/boundary.toml` の要素 | `wit/zumen.wit` での表現 | 理由と契約 |
| --- | --- | --- |
| `versions.abi` | `package zumen:abi@<abi>.0.0;` | ABI メジャーバージョンと一致させ、後方互換を保つ |
| `[[status]]` | `enum status { ok, failed, invalid, busy, panicked }` | 0 始まりの連続識別値であることを生成器が検証し、`ZM_*` と 1 対 1 に対応させる |
| `(name: bytes, name_len: size)` の組 | `name: list<u8>` | 適合テストの `name_hex`・`call_hex` に含まれる不正な UTF-8 入力を壊さず通し、ネイティブと同じ SHA-256 ハッシュを保つため `string` ではなく `list<u8>` を使う |
| 戻り値 `status` と出力 `buf` の組（`zm_call`・`zm_take`） | `record reply { status: status, data: option<list<u8>> }` | `failed`・`panicked` でも診断 JSON を返し、`invalid`・`busy` では `none` を返す契約を保つ |
| `session_out`・`session` 引数 | `resource session`（静的生成 `new` とメソッド `push`・`call`・`take`・`cancel`・`close`） | 所有権付きのハンドルと自動解放（`Drop` / `Symbol.dispose`）を与えつつ、`close` で明示的クローズ後の `invalid` 応答も再現する |
| `zm_alloc`・`zm_dealloc`・`zm_free`・`zm_push_owned` | WIT 関数から除外 | Canonical ABI の `cabi_realloc` と所有権付き `list<u8>` へ置き換わるコアモジュール専用関数 |
| `zm_take_arrow`（`targets = ["native"]`） | WIT 関数から除外 | ネイティブ専用の Arrow C Stream Interface |

### 将来の関数追加への自動追従

`xtask/src/wit.rs` は関数名を固定列挙せず、`schema/boundary.toml` の `targets`・引数型・戻り値型から機械的に分類・変換します。

- `targets` に `wasm` を含まない関数と、線形メモリ操作（`bytes_mut` を使う関数や `buf` のみを解放する関数）は自動で除外します。
- 先頭引数が `session` の関数は `resource session` のメソッド、`session_out` を持つ関数は静的ファクトリ、それ以外は `interface boundary` 直下の関数として出力します。
- `(bytes, <name>_len: size)` の組は自動で `list<u8>` へまとめ、単独の `size` は `u64` に写します。WIT の予約語に重なる識別子は `%` でエスケープします。
- 対応外の型（`wasm` 対象の `arrow_stream` など）や長さ引数の欠落、不連続な状態コードは `cargo xtask codegen` で明示エラーにします。
- 生成後、内蔵の WIT 字句・構文・構造契約検査（`validate_wit`）で、外部 `import`・`use` がないことと全関数の対応を毎回確認します。

## 試作コンポーネントと適合テストの検証

[`crates/zumen-wasm-component/`](../crates/zumen-wasm-component/README.md) に、`wit/zumen.wit` を `wit-bindgen 0.64.1` で実装した試作 crate（`publish = false`）を置いています。既存の `zumen_abi1::Session` をそのまま包み、`wasm32-unknown-unknown`（`.cargo/config.toml` の `simd128` および `strip=symbols` 有効）でビルドしたコアバイナリを `jco new`（`wasm-tools component new`）で Component バイナリへ組み立てて検証しました。

### WIT 構文とコンポーネント構造の検証（2026-12-25 実測）

- `cargo test -p xtask`: `xtask/src/wit.rs` の内蔵 WIT 字句・構文・構造契約検査（`validate_wit`）で、正本 `schema/boundary.toml` からの生成・将来関数追加への自動追従・予約語エスケープ・不正定義の拒否を検証しました。
- `jco types wit/zumen.wit`（`@bytecodealliance/jco` `1.44.0`、`wasm-tools` 同梱）: 構文エラーなしで `zumen.d.ts` と `interfaces/zumen-abi-boundary.d.ts`（`Session implements Disposable` を含む）が生成されました。
- `jco wit zumen_wasm_component.component.wasm`: `export zumen:abi/boundary@1.0.0;` のみを公開し、外部 import が 0 件であることを確認しました。`.cargo/config.toml` の `-C strip=symbols` を有効にしたままでも `component-type` カスタムセクションは保たれます。

### 2 ホストでの全適合テストとサイズ比較（2026-12-25 実測）

`bindings/conformance/cases/*.json` の全 156 組・2,541 ハッシュを、既存コアモジュールと 2 つの Component ホストで実行し、ネイティブおよび `bindings/conformance/hashes.txt` と全件一致しました。

| 実行経路 | ホスト・ツール | import 数 | 適合テスト結果 |
| --- | --- | --- | --- |
| 既存コアモジュール（比較基準） | Node.js 24（`bindings/conformance/wasm.mjs`） | 0 | 156 組・2,541 ハッシュ全一致 |
| Component ホスト 1（JavaScript） | `jco` `1.44.0`（`jco transpile`）+ Node.js 24（`conformance-jco.mjs`） | 0（WASI シム不要） | 156 組・2,541 ハッシュ全一致 |
| Component ホスト 2（Wasmtime） | `wasmtime` `51.0.0`（`wasmtime-py 51.0.0`、`conformance-wasmtime.py`） | 0（空の `Linker` で起動） | 156 組・2,541 ハッシュ全一致 |

| 成果物 | 非圧縮サイズ | gzip（レベル 9） | 備考 |
| --- | --- | --- | --- |
| `zumen_abi1.wasm`（既存コアモジュール） | 20,808,154 バイト | 6,305,137 バイト | 現行の配布バイナリ |
| `zumen_wasm_component.wasm`（Component 用コアバイナリ） | 20,972,495 バイト | 6,334,524 バイト | 既存比 +164,341 バイト（gzip +29,387 バイト） |
| `zumen_wasm_component.component.wasm`（Component バイナリ） | 20,975,442 バイト | 6,335,357 バイト | 既存比 +167,288 バイト（+0.80%）、コアから Component 化は +2,947 バイト |
| `jco transpile` 出力（コア wasm + JS グルー） | 20,971,944 + 67,796 バイト | 6,334,196 + 14,580 バイト | JS グルーは現行 `bindings/js/src/core.js`（約 11 KiB）より大きい |

バイナリサイズ増分は gzip 圧縮後で約 30 KiB（+0.48%）と小さい一方、`jco transpile` が生成する JS グルーは約 66 KiB（gzip 約 14 KiB）あり、現行の `bindings/js/` における `zm_push_owned` による入力コピー削減や複数 Worker 間の `WebAssembly.Module` 共有との整合は今後の検討課題として残ります。

## コアモジュールとの併存方針と移行条件

### 当面の方針（併存、コアモジュールは廃止しない）

2026-11-28 時点の調査結果から、**コアモジュール（`zumen_abi1.wasm`）を本番配布の正として維持し、WIT / Component は併存する試作・契約定義として保守します。コアモジュールは廃止しません。**

主な理由は次の 4 点です。

1. **Go（cgo なし）の実行経路がない**: `bindings/go/` が依存する `wazero` は Component Model 非対応であり、`wasmtime-go` も関数呼び出し・リソース未実装かつ cgo 必須です。
2. **ブラウザー標準 API がコアモジュールのみ**: ブラウザーでの直接実行は標準化されておらず、`jco transpile` による変換と生成グルーの保守・大容量入力時のメモリ挙動検証が追加で必要になります。
3. **JVM・.NET ホストが未整備**: `Chicory` は Component Model 非対応、`wasmtime-dotnet` も `resource` 型が未実装です。
4. **仕様の成熟度**: Component Model は W3C WebAssembly CG Phase 1 に留まっています。

### コアモジュールからの移行を再評価する条件

次の条件をすべて満たした時点で、コアモジュールから Component Model への移行または公式配布対象への昇格を再評価します。

1. **仕様の安定化**: WebAssembly Component Model が W3C の安定段階（Phase 4 以降、または主要ランタイム間で互換性が固定された安定仕様）に達すること。
2. **Go（cgo なし）のホスト対応**: `wazero` 本体、または `deny.toml` 適合かつ cgo 不要な純 Go ランタイムが `resource` を含む Component Model を安定サポートし、`bindings/go/` の全適合テストと `context.Context` による中断を通過できること。
3. **JavaScript・ブラウザーの配布要件の充足**: ブラウザー標準 API の対応、または `jco transpile` 出力で、現行の `bindings/js/` が満たす要件（5 分割モジュールの遅延取得、Vite・Next.js でのバンドル、複数 Web Worker 間のモジュール共有、300 MiB 級の入力で `zm_push_owned` と同等以下のメモリ最大値）を後退させずに満たせること。
4. **他言語ホストの成熟（wasm 実行形態を採用する場合）**: `.NET`（`wasmtime-dotnet` の `resource` 対応）および JVM（`Chicory` など）で、`deny.toml` 適合のライセンスのまま全適合テストと中断・資源解放を確認できること。
5. **決定性と配布品質の一致**: すべての対象ホストで `bindings/conformance/hashes.txt` の全ハッシュがネイティブと一致し、圧縮後のバイナリサイズと起動時間に実務上の後退がないこと。
