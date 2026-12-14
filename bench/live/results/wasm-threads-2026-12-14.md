# `AcadLive` を wasm32-wasip1-threads の共有メモリで並列に開く（2026-12-14）

`AcadLive` 本体を、安定版の Rust で組んだ `wasm32-wasip1-threads` で、スレッドを使って開けるようにしました（[#965](https://github.com/zumen-jp/zumen/issues/965)）。開く時間、メモリ、ネイティブとの出力の一致、予算で止めたときの出力を確かめた記録です。基準は `b9fd763f` にこの変更を加えたものです。

## 変えたこと

- 並列にするかどうかを、コンパイル時の `cfg!(target_arch = "wasm32")` ではなく、実行時の `zumen_base::threads::can_spawn()` で決めるようにしました。wasm32 では、最初の 1 回だけスレッドを作って待ち、作れたかどうかを覚えます。ネイティブでは常に `true` を返します。
  - 安定版では `target_feature = "atomics"` が cfg に出ないので（`rustc --print cfg` で `wasm32-wasip1` と `wasm32-wasip1-threads` に差がない）、コンパイル時には分けられません。
  - ホストがスレッドを作れないとき（`thread-spawn` が失敗を返す、共有メモリでない）は、これまでどおり 1 スレッドで開きます。出力は変わりません。
- 置き換えた所は `zumen-acad`（`drawing/live/open.rs`・`dxf/live_io.rs`）、`zumen-live`（`source.rs`）、`zumen-jww`（`drawing/live.rs`）の 12 か所です。既定の wasm（`wasm32-unknown-unknown` と `wasm32-wasip1`）の組み方は変えていません。
- 測定用のホスト `bench/live/core-wasi-threads.mjs` を足しました。Node.js の `worker_threads` で `wasi.thread-spawn` を用意し、Worker を先に作って使い回します（`--pool`）。`--refuse-spawn` で、スレッドを作れないホストのふりをします。終わりに、線形メモリの大きさ（`wasm_bytes`）と RSS を出します。

## 条件と環境

- macOS、Apple M2 Pro（性能コア 8・効率コア 4、12 スレッド）、メモリ 32 GiB、Rust 1.99.1（安定版）、Node.js 26.13.0。リリースビルド。
- wasm は `RUSTFLAGS='-C link-arg=--max-memory=4294967296'` で `--target wasm32-wasip1-threads` に組みました（組み方は [README](../README.md)）。
- 入力は `live grid`・`live grow` で作った合成の図面 8 件です（DXF・DWG × R2000・R2018 × 10 万・100 万要素）。
- 時間は `core-live measure` の `live.open_display`（開いて表示のバッファーを作るまで）の中央値です。表の値は 3 回の中央値で、`*` の付いた所は、外れた値を 5〜7 回で測り直した中央値です。wasm は `--pool 16` で Worker を先に作っています。

## 開く時間（ms）

| 入力 | 1 | 4 | 8 | 12 | 16 | 最速 ÷ 1 スレッド |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `dxf-r2000-100000.dxf` wasm | 113.0* | 64.5* | 43.7* | 57.3 | 59.8 | 2.58 倍 |
| `dxf-r2000-100000.dxf` ネイティブ | 94.1 | 51.0 | 43.5 | 47.3 | 43.0 | 2.19 倍 |
| `dxf-r2000-1000000.dxf` wasm | 1,158.2 | 497.1 | 416.4 | 405.4 | 394.7 | 2.93 倍 |
| `dxf-r2000-1000000.dxf` ネイティブ | 945.1 | 402.1 | 318.4 | 332.4 | 319.7 | 2.97 倍 |
| `dxf-r2018-100000.dxf` wasm | 107.1 | 47.8 | 42.0 | 44.7 | 42.0 | 2.55 倍 |
| `dxf-r2018-100000.dxf` ネイティブ | 89.7 | 39.6 | 32.6 | 32.3 | 32.3 | 2.78 倍 |
| `dxf-r2018-1000000.dxf` wasm | 1,316.4 | 513.5 | 418.4* | 476.9 | 395.1 | 3.33 倍 |
| `dxf-r2018-1000000.dxf` ネイティブ | 947.8 | 495.0 | 330.1 | 330.8 | 310.2 | 3.05 倍 |
| `dwg-r2000-100000.dwg` wasm | 167.0 | 95.1 | 90.8 | 86.2 | 100.8 | 1.94 倍 |
| `dwg-r2000-100000.dwg` ネイティブ | 115.0 | 69.3 | 62.2 | 63.6 | 61.8 | 1.86 倍 |
| `dwg-r2000-1000000.dwg` wasm | 1,815.3 | 981.3 | 922.8 | 965.8* | 1,084.1* | 1.97 倍 |
| `dwg-r2000-1000000.dwg` ネイティブ | 1,215.9 | 803.3 | 748.6 | 735.6* | 640.0* | 1.90 倍 |
| `dwg-r2018-100000.dwg` wasm | 405.8 | 380.8 | 343.5 | 274.9 | 276.8 | 1.48 倍 |
| `dwg-r2018-100000.dwg` ネイティブ | 286.6 | 247.1 | 223.8 | 309.3 | 215.4 | 1.33 倍 |
| `dwg-r2018-1000000.dwg` wasm | 1,562.8* | 898.2* | 796.6 | 763.4 | 883.1 | 2.05 倍 |
| `dwg-r2018-1000000.dwg` ネイティブ | 1,086.6 | 663.7 | 598.0 | 572.6 | 613.3 | 1.90 倍 |

全件の値（測り直す前の値を含まない）は [wasm-threads-2026-12-14-times.tsv](wasm-threads-2026-12-14-times.tsv) にあります。

- wasm は、どの入力でも 4 スレッド以上で 1 スレッドより速くなりました（最速で 1.48〜3.33 倍）。伸び方はネイティブとほぼ同じで、同じスレッド数でのネイティブとの比は、おおむね 1.0〜1.7 倍です。
- 伸びは 8 スレッドあたりで止まります。このマシンの性能コアは 8 つです。12・16 スレッドでは、wasm・ネイティブとも遅くなる組があります。
- DWG R2018 の 10 万要素は伸びが小さい（1.33〜1.48 倍）。展開（LZ77）の部分が 1 スレッドで流れるためと見ていますが、内訳は測っていません。
- 最初の表には、1 スレッドより遅い組や 2 倍を超えて外れた組がありました（`dxf-r2000-100000.dxf` wasm 4 スレッド 141.4 ms、`dxf-r2018-1000000.dxf` wasm 8 スレッド 1,046.7 ms、`dwg-r2000-1000000.dwg` 16 スレッド wasm 2,432.7 ms・ネイティブ 2,147.9 ms、`dwg-r2018-1000000.dwg` wasm 1 スレッド 4,088.7 ms など）。回数を増やして測り直すと、表の値に戻りました。ネイティブにも同じ外れ方が出たので、wasm だけの問題ではなく、測定中のマシンの揺れと見ています。

### threads なしの wasm との比較（1 スレッド）

共有メモリのアロケーターが 1 スレッドを遅くしていないかを見るため、threads なしの `wasm32-wasip1` で組んだものを、同じ入力の 1 スレッドで測りました（3 回の中央値）。

| 入力 | `wasm32-wasip1` | `wasm32-wasip1-threads` |
| --- | ---: | ---: |
| `dxf-r2000-1000000.dxf` | 1,094.1 | 1,158.2 |
| `dwg-r2018-1000000.dwg` | 1,572.4 | 1,562.8 |

差は 6% 以内です。

## メモリ

開いたあと、文書を持ったままのときの値です（`core-live open`）。wasm は線形メモリの大きさで、伸びた分は縮まないので、開いている途中の最大と同じです。ネイティブは `/usr/bin/time -l` の最大 RSS です。どちらも途中の最大を含むので、常駐の大きさより大きく出ます。

| 入力 | wasm 1 スレッド | wasm 8 スレッド | ネイティブ 1 スレッド | ネイティブ 8 スレッド |
| --- | ---: | ---: | ---: | ---: |
| `dxf-r2000-100000.dxf` | 48.3 MiB | 60.8 MiB | 63.3 MiB | 70.2 MiB |
| `dxf-r2000-1000000.dxf` | 435.6 MiB | 443.9 MiB | 495.1 MiB | 536.5 MiB |
| `dxf-r2018-100000.dxf` | 47.9 MiB | 58.5 MiB | 59.9 MiB | 67.1 MiB |
| `dxf-r2018-1000000.dxf` | 435.3 MiB | 443.6 MiB | 499.4 MiB | 534.1 MiB |
| `dwg-r2000-100000.dwg` | 76.6 MiB | 82.8 MiB | 87.3 MiB | 89.4 MiB |
| `dwg-r2000-1000000.dwg` | 707.2 MiB | 712.9 MiB | 795.0 MiB | 825.1 MiB |
| `dwg-r2018-100000.dwg` | 72.6 MiB | 78.8 MiB | 84.1 MiB | 87.5 MiB |
| `dwg-r2018-1000000.dwg` | 676.2 MiB | 682.0 MiB | 771.9 MiB | 802.0 MiB |

8 スレッドにすると、wasm は 6〜13 MiB 増えます（スレッドごとのスタックと作業領域）。ネイティブは 10 万要素で 2〜7 MiB、100 万要素で 30〜41 MiB 増えます。

## 出力の一致

- `lines-100000.dxf` で、`core-live compare --evidence-dir` の記録をネイティブ 1 スレッドと比べました（`compare-evidence.mjs`）。ネイティブ 4 スレッド、wasm threads の 1・4・8 スレッド、wasm 4 スレッドで `--refuse-spawn` を付けたもの、の 5 つすべてで、20 ファイル・90,164,492 バイトが一致し、不一致は 0 でした。`compare` の検査の行もすべて `pass` でした。
- 予算で止めたとき: 上の 10 万要素の 4 件を、展開・確保量の予算 1・8・32 MiB で開きました（`core-live open --decoded-mib`）。止まったときの誤り・診断・使った量の出力は、ネイティブ 1・4 スレッドと wasm 1・4・8 スレッドの 5 つで、12 組すべて一致しました。

## 確かめていないこと

- wasm で、開いている途中に中断したとき。`core-live` に途中で中断する口がないためです。中断の扱いはネイティブと同じコードで、ネイティブの複数スレッドの経路はテスト（`*_share_budget_and_cancellation`）で確かめています。
- ブラウザー（`SharedArrayBuffer` と Web Worker）で動かすこと。今回は Node.js の WASI だけです。
- `Session` から threads を指定すること、npm の別モジュールで配ること（#965 の後半）。

## 再現

```sh
cargo build --release --locked --manifest-path bench/live/Cargo.toml --bin core-live --target-dir target/bench-live-core
RUSTFLAGS='-C link-arg=--max-memory=4294967296' cargo build --release --locked --manifest-path bench/live/Cargo.toml --bin core-live --target wasm32-wasip1-threads --target-dir target/bench-live-core
node bench/live/core-wasi-threads.mjs measure target/bench-live-core/wasm32-wasip1-threads/release/core-live.wasm target/bench-live-inputs target/bench-live-wt-m dxf-r2000-1000000.dxf --threads 8 --runs 3 --pool 16
target/bench-live-core/release/core-live measure target/bench-live-inputs/dxf-r2000-1000000.dxf --threads 8 --runs 3
echo | node bench/live/core-wasi-threads.mjs open target/bench-live-core/wasm32-wasip1-threads/release/core-live.wasm target/bench-live-inputs target/bench-live-wt-m dxf-r2000-1000000.dxf --threads 8 --pool 16
```
