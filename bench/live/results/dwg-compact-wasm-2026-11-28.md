# DWG の追記・ページ流用保存（`save_compact`）と共有メモリ並列 wasm の作業領域再利用（2026-11-28）

`AcadLive` の DWG 向け高速追記・ページ流用保存（`save_compact`）と、`crates/zumen-acad` の DWG 1 レコード復号における再利用作業領域（`DwgDecodeScratch`）を実装し、保存時間・等価性・環境間バイト一致・AutoCAD 2027 実機監査・共有メモリ並列 wasm（`SharedArrayBuffer`＋`atomics`）の並列読み込みスケーリングを検証・測定した結果です（[#951](https://github.com/zumen-jp/zumen/issues/951)）。基準は `7a55cabe` に本変更を加えた実装です。

## 条件と環境

- Windows 11 x64、AMD Ryzen 5 3600XT（6 コア・12 論理プロセッサ）、Rust 1.99.1（共有メモリ並列 wasm ビルドのみ `rustc 1.102.0-nightly` + `-Z build-std=std,panic_abort`）、Node.js 24.22.2。リリースビルド（`core-live`・`live`・`wasm32-wasip1`・`wasm32-unknown-unknown` 共有メモリ並列ビルド）を使用しました。
- `core-live` の共有 `Cx` 予算は展開・確保量 16 GiB、ほかはコアの既定値です。
- 入力は公開サンプル 4 件（R2000・R2004・R2013・R2018）と、`live grid`・`live grow` で作成した 10 万・100 万要素の合成 DWG（各版 4 種×2 規模＝8 件）です。
- AutoCAD 2027 Core Console（`accoreconsole.exe`）による検証は、2026-11-13 の一括実行決定と [Autodesk の製品を動かす条件](../../../CONTRIBUTING.md#autodesk-の製品を一括で動かす) に従い、自作スクリプトと公開・合成サンプルのみを用いました。

## 1. DWG の追記・ページ流用保存（`save_compact`）

### 版ごとの仕組みと仕様上の整理

従来の全体保存（`AcadLive::save`）は、逐次 `apply` と 1 バイト単位で一致する契約を保ったまま変更していません。別経路の `save_compact` は、2026-11-15 の保存契約（再読した図面モデル・ID・ハッシュ・診断の一致と、同じ入力・操作列での環境間バイト一致）に従い、版ごとに次の方式を採ります。

| 版 | コンテナー構造 | `save_compact` の処理 |
| --- | --- | --- |
| R2000（`AC1015`） | 非圧縮オブジェクト列＋`AcDb:Handles`＋セクションロケーター | 変更なしのときは元バイト列を複写。変更時は `DwgFile` を複製せず元バイト列の末尾へ変更・追加レコードを追記し、`AcDb:Handles` をソート済みマージ（`push_object_map_sorted`）してヘッダーとロケーターを更新。 |
| R2004・R2010・R2013・R2018（`r2004::Container`） | LZ77 圧縮データページ＋ページマップ・セクションマップ（Reed-Solomon 保護） | `r2004::read` 時に CRC 正常かつ連続配置された先頭完全ページ数（`full_prefix_pages`）を記録。未変更セクションの全ページと `AcDb:AcDbObjects` の先頭完全ページは **無再圧縮で圧縮済み生ページをそのまま複写** し、`AcDb:AcDbObjects` の末尾未満ページ＋変更・追加レコードのみを高速 LZ77（`FastCompressor`）で新規ページへ圧縮追記。未変更の `AcDb:Header`・`AcDb:AuxHeader` は元ページを流用し、`AcDb:Handles`・ページマップ・セクションマップ・ヘッダーのみ再構築。 |
| R2007（`AC1021`） | 3 重 Reed-Solomon インターリーブ＋独自 LZ77-R2007 | 既存コアと同じく読み取り専用。未変更時は元バイト列を返し、変更時は `dwg.write_back.unsupported` で拒否。 |

### 保存時間の比較（`save` と `save_compact`）

`core-live measure <入力> --threads 4 --scenario save-compact` で、同じ 1 件移動の直後に `save`（全体保存）と `save_compact`（追記・ページ流用保存）を測った中央値です（公開サンプルは 7 回、10 万要素は 5 回、100 万要素は 3 回）。

| 入力 | 版 | 要素行数 | 元サイズ (B) | `save` (ms) | `save_compact` (ms) | 高速化倍率 | `save` 出力 (B) | `save_compact` 出力 (B) |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `zumen-layout-r2000.dwg` | R2000 | 2 | 333,633 | 0.385 | 0.062 | 6.18× | 334,605 | 334,605 |
| `zumen-arcdim-r2004.dwg` | R2004 | 12 | 65,837 | 2.319 | 0.101 | 22.96× | 61,710 | 65,592 |
| `zumen-xclip-r2013.dwg` | R2013 | 3 | 35,320 | 0.955 | 0.109 | 8.73× | 32,187 | 35,077 |
| `zumen-arcdim-r2018.dwg` | R2018 | 12 | 41,272 | 1.149 | 0.152 | 7.58× | 38,491 | 40,483 |
| `dwg-r2000-100k.dwg` | R2000 | 100,002 | 6,307,093 | 18.33 | 3.51 | 5.22× | 6,516,040 | 6,516,040 |
| `dwg-r2004-100k.dwg` | R2004 | 100,012 | 2,614,302 | 101.25 | 2.81 | 36.03× | 2,614,334 | 2,628,416 |
| `dwg-r2013-100k.dwg` | R2013 | 100,003 | 1,812,673 | 89.63 | 2.49 | 35.94× | 1,812,673 | 1,822,460 |
| `dwg-r2018-100k.dwg` | R2018 | 100,012 | 2,617,193 | 97.63 | 2.78 | 35.10× | 2,617,225 | 2,631,320 |
| `dwg-r2000-1m.dwg` | R2000 | 1,000,020 | 62,107,812 | 202.36 | 36.24 | 5.58× | 64,287,345 | 64,287,345 |
| `dwg-r2004-1m.dwg` | R2004 | 1,000,066 | 25,513,066 | 1,098.84 | 29.74 | 36.95× | 25,513,131 | 25,563,252 |
| `dwg-r2013-1m.dwg` | R2013 | 1,000,030 | 18,429,817 | 918.21 | 24.29 | 37.80× | 18,429,817 | 18,462,166 |
| `dwg-r2018-1m.dwg` | R2018 | 1,000,066 | 26,376,484 | 957.12 | 26.98 | 35.48× | 26,376,516 | 26,426,415 |

- R2004〜R2018 の 10 万・100 万要素では、先頭完全ページの無再圧縮コピーにより **35.1〜37.8 倍** 高速化し、100 万要素でも 24〜30 ms で保存できました。出力サイズの増加は 100 万要素で約 +0.18〜+0.20%（末尾追記ページと高速 LZ77 の差）にとどまります。
- R2000 でも `DwgFile` の複製排除とソート済みマージにより **5.2〜6.2 倍** 高速化し、100 万要素（62 MB）で 36.24 ms、出力バイト数は全体保存と一致しました。

### 再読等価とネイティブ 1・4 スレッド／WASI の 1 バイト一致

公開サンプル 4 件（R2000・R2004・R2013・R2018）と `dwg-r2018-100k.dwg` の計 5 入力で、`core-live compare --scenario save-compact --evidence-dir`（ネイティブ 1 スレッド・4 スレッド）および `node bench/live/core-wasi.mjs ... --scenario save-compact`（`wasm32-wasip1`）を実行しました。

- すべての入力・全ステップ（初期・移動 2 段・全段取り消し・全段やり直し）で、`save_compact` 出力の再読図面モデル（バイト位置差を除く）・全要素 ID・ハッシュ・診断が全体保存（`save`）および保持モデルと完全に一致しました。
- `node bench/live/compare-evidence.mjs` でネイティブ 1 スレッド基準の保存バイト列（`.bin`）・ID とハッシュ（`.ids`）・診断（`.diagnostics`）・予算使用量（`.budget`）を比較した結果、ネイティブ 4 スレッドおよび WASI（`wasm32-wasip1`）のいずれも **100 ファイル・62,869,038 バイト一致、不一致 0** でした。

### AutoCAD 2027 Core Console による `AUDIT` 検証

`core-live write-compact` で 1 件移動後に `save_compact` 保存した 8 ファイル（R2000・R2004・R2013・R2018 の公開サンプル 4 件と、複数ページ再利用が働く 10 万要素合成 DWG 4 件）を AutoCAD 2027 Core Console で開き、自作スクリプトで `_AUDIT _Y`・移動対象ハンドルの座標取得・`DBMOD` を確認しました。

| 出力ファイル | 版 | 規模 | 終了コード | `AUDIT` 誤り／修復 | `DBMOD` | 確認した対象要素（ハンドル・種別・座標・半径） |
| --- | --- | --- | ---: | --- | ---: | --- |
| `compact-r2000.dwg` | R2000 | 公開 | 0 | 0 / 0 | 0 | `2DA` `CIRCLE` `(103.75, 50.75)` `r=30` |
| `compact-r2004.dwg` | R2004 | 公開 | 0 | 0 / 0 | 0 | `36E` `ARC` `(303.75, -149.25)` `r=40` |
| `compact-r2013.dwg` | R2013 | 公開 | 0 | 0 / 0 | 0 | `2F0` `INSERT` `(303.75, 0.75)` |
| `compact-r2018.dwg` | R2018 | 公開 | 0 | 0 / 0 | 0 | `36E` `ARC` `(303.75, -149.25)` `r=40` |
| `compact-r2000-100k.dwg` | R2000 | 10 万 | 0 | 0 / 0 | 0 | `18A34` `CIRCLE` `(202.25, 125.25)` `r=0.1` |
| `compact-r2004-100k.dwg` | R2004 | 10 万 | 0 | 0 / 0 | 0 | `18A7D` `CIRCLE` `(348.4741617291, 92.0505447621)` `r=0.1938156986` |
| `compact-r2013-100k.dwg` | R2013 | 10 万 | 0 | 0 / 0 | 0 | `189A6` `CIRCLE` `(301.5, 187.5)` `r=0.15` |
| `compact-r2018-100k.dwg` | R2018 | 10 万 | 0 | 0 / 0 | 0 | `18AD5` `CIRCLE` `(348.4741617291, 92.0505447621)` `r=0.1938156986` |

8 件すべてで `AUDIT` の誤り 0 件・修復 0 件・`DBMOD = 0`・移動後座標の完全一致を確認しました。

## 2. 共有メモリ並列 wasm 向けの DWG 復号作業領域再利用（`DwgDecodeScratch`）

### 改善内容

`crates/zumen-acad/src/dwg/objects.rs`（および `bits.rs`・`objects/{geometry,annotations}.rs`・`single.rs`）にスレッド単位の再利用作業領域 `DwgDecodeScratch` を導入し、ホットパス（`LINE`・`CIRCLE`・`ARC`・`POINT`・`SOLID`・`3DFACE`・`ELLIPSE`・`RAY`・`LWPOLYLINE`・`TEXT`・`ATTRIB`・`ATTDEF`・`INSERT` など）の復号でレコードごとの一時 `Vec`・テキスト領域確保を排除しました。

- `DwgDecodeScratch` は `Object`・`values`・`reactors`・`records`・`xdata`・頂点／膨らみ／幅配列・UTF-16 変換バッファーおよび上限制御つきテキストプール（最大 32 本・各最大 4,096 B）をスレッド内で再利用します。
- `crates/zumen-acad/src/drawing/live/open.rs`（`AcadLive` の逐次・パイプライン・順送り窓読み込み）と `bench/live/src/dwg.rs`（共有メモリ並列 wasm `bench/live/src/wasm.rs` の並列走査）の両方へ接続しました。
- 予算検査は `Vec` の確保容量に依らない論理バイト数で行い、既存の `decode_record`／`DwgFile::objects` との完全一致および有限予算・中断の境界一致を単体テストで検証しています。

### 改善前後の実測比較（R2018 10 万・100 万要素）

同じ入力（`dwg-r2018-100k.dwg`・`dwg-r2018-1m.dwg`）とコマンド（`live place`、10 万要素は 5 回・100 万要素は 3 回の中央値）で、改善前後を比較しました。

#### 共有メモリ並列 wasm（`SharedArrayBuffer` ＋ `atomics`、Worker 内開く時間 ms）

| 入力 | スレッド数 | 改善前 (ms) | 改善後 (ms) | 改善倍率 | 改善後 1T 比 |
| --- | ---: | ---: | ---: | ---: | ---: |
| `dwg-r2018-100k.dwg` | 1T | 227.72 | 220.88（12T 測定時 214.62） | 1.03× | 1.00× |
| `dwg-r2018-100k.dwg` | 4T | 372.69 | 134.24 | **2.78×** | **1.65× 高速** |
| `dwg-r2018-100k.dwg` | 12T | 865.68 | 115.91 | **7.47×** | **1.85× 高速** |
| `dwg-r2018-1m.dwg` | 1T | 2,373.85 | 1,999.45（8T 測定時 1,918.36） | 1.19× | 1.00× |
| `dwg-r2018-1m.dwg` | 4T | 4,432.81 | 1,132.66 | **3.91×** | **1.77× 高速** |
| `dwg-r2018-1m.dwg` | 8T | — | 1,031.68 | — | **1.86× 高速** |
| `dwg-r2018-1m.dwg` | 12T | 9,146.02 | 1,687.74 | **5.42×** | **1.52× 高速**（同測定 1T: 2,573.12 ms） |

- 改善前は `wasm32` 標準アロケーターの大域ロック競合により 4 スレッドで 1.6〜1.9 倍遅く、12 スレッドで 3.6〜3.8 倍遅くなっていました。作業領域再利用により、10 万要素では 12 スレッド **7.47 倍高速化**（115.91 ms）、100 万要素では 4 スレッド **3.91 倍高速化**（1,132.66 ms）・8 スレッド **1,031.68 ms**・12 スレッド **5.42 倍高速化**（1,687.74 ms）を達成し、すべてのスレッド構成で 1 スレッドより高速にスケールするようになりました。
- なお、6 物理コア・12 論理プロセッサ環境で 100 万要素（共有メモリ上限 2 GiB）を開くときは、12 Worker 同時稼働より 4〜8 スレッド構成の方が V8 Worker オーバーヘッドと SMT 競合が少なく最速（8T 1,031.68 ms）でした。

#### ネイティブ（`live place` の `open_slice` およびコア `core-live` の `open_display`）

| 構成 | 入力 | スレッド数 | 改善前 (ms) | 改善後 (ms) | 備考 |
| --- | --- | ---: | ---: | ---: | --- |
| `live place` (`open_slice`) | `dwg-r2018-100k.dwg` | 1T / 4T / 12T | 233.84 / 119.98 / 96.22 | 187.74 / 127.42 / 102.86 | 1T で 1.25× 高速化 |
| `live place` (`open_slice`) | `dwg-r2018-1m.dwg` | 1T / 4T / 8T / 12T | 2,323.59 / 1,168.17 / — / 971.38 | 1,625.15 / 977.86 / 852.31 / 870.63 | 1T 1.43×・4T 1.19×・12T 1.12× 高速化 |
| `core-live` (`AcadLive::open_display`) | `dwg-r2018-100k.dwg` | 1T / 4T | — | 189.99 / 106.80 | 従来比 0.171×（確定 22.8 µs・選択 0.5 µs・取消 0.7 µs） |
| `core-live` (`AcadLive::open_display`) | `dwg-r2018-1m.dwg` | 1T / 4T | — | 1,910.91 / 1,054.52 | 従来比 0.166×（確定 56.7 µs・選択 1.2 µs・取消 1.5 µs） |

## 再現コマンド

```powershell
$env:CARGO_PROFILE_DEV_DEBUG = "0"
# 1. リリースビルド（ネイティブ・WASI・共有メモリ並列 wasm）
cargo build --release --locked --offline --manifest-path bench/live/Cargo.toml --bins --target-dir target/bench-live-core
cargo build --release --locked --offline --manifest-path bench/live/Cargo.toml --bin core-live --target wasm32-wasip1 --target-dir target/bench-live-core
$env:RUSTFLAGS = "-C target-feature=+atomics,+bulk-memory,+mutable-globals -C link-arg=--shared-memory -C link-arg=--import-memory -C link-arg=--max-memory=2147483648 -C link-arg=--export=__wasm_init_tls -C link-arg=--export=__tls_size -C link-arg=--export=__tls_align -C link-arg=--export=__stack_pointer"
cargo +nightly build --release --locked --offline --manifest-path bench/live/Cargo.toml --lib --target wasm32-unknown-unknown -Z build-std=std,panic_abort --target-dir target/wasm-mt

# 2. save vs save_compact の測定と環境間 1 バイト一致比較
target/bench-live-core/release/core-live.exe measure samples/dwg/zumen-arcdim-r2018.dwg --threads 4 --runs 7 --scenario save-compact
target/bench-live-core/release/core-live.exe compare samples/dwg/zumen-arcdim-r2018.dwg --threads 1 --scenario save-compact --evidence-dir target/bench-live-951/ev/native-1
target/bench-live-core/release/core-live.exe compare samples/dwg/zumen-arcdim-r2018.dwg --threads 4 --scenario save-compact --evidence-dir target/bench-live-951/ev/native-4
node bench/live/core-wasi.mjs target/bench-live-core/wasm32-wasip1/release/core-live.wasm samples/dwg target/bench-live-951/ev/wasi-1 zumen-arcdim-r2018.dwg --threads 1 --scenario save-compact
node bench/live/compare-evidence.mjs target/bench-live-951/ev/native-1 target/bench-live-951/ev/native-4 target/bench-live-951/ev/wasi-1

# 3. 共有メモリ並列 wasm とネイティブのスケーリング測定
target/bench-live-core/release/live.exe place target/bench-live-951/dwg-r2018-100k.dwg --runs 5 --threads 4
target/bench-live-core/release/live.exe place target/bench-live-951/dwg-r2018-100k.dwg --runs 5 --threads 12
target/bench-live-core/release/live.exe place target/bench-live-951/dwg-r2018-1m.dwg --runs 3 --threads 4
target/bench-live-core/release/live.exe place target/bench-live-951/dwg-r2018-1m.dwg --runs 3 --threads 8
```
