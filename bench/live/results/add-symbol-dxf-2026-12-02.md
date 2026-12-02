# DXF に名前付きの記号定義を追加する時間

[`AddSymbol` の差分編集](https://github.com/zumen-jp/zumen/issues/963)を、線 1 本の記号定義 `BENCH_963` を足す操作で測りました。比較元は [11534396](https://github.com/zumen-jp/zumen/commit/1153439613ce99bb6564a8c8ffc98bff3dcadbd2) です。

## 計測条件

Windows x64・Rust 1.99.1 のリリースビルドで、各図面を 1 スレッド指定で開き、同じ追加を 3 回行い、毎回取り消しました。`AcadLive::apply_rereading` と `undo` を別々に計時し、追加時に全体を読み直した回数と拒否回数も記録しました。

公開の [R2018 DXF](../../../samples/dwg/zumen-layout-r2018_ascii.dxf) と [DWG](../../../samples/dwg/zumen-layout-r2018.dwg) に加え、`generate-pure-diff` の合成 R2004 DXF を使いました。合成入力の件数はモデル空間の格子に並べた線の数です。画層、既存の記号定義、ブロック参照、用紙上の図形は各規模で共通です。

差分経路では、既存のモデル空間の行を走査せず、表の名前や既存のブロックを調べて新しい定義のレコードを作ります。表やブロック内の図形を増やした場合の時間は未測定です。`Session` が応答用に図面全体を保存する時間は計測に含めていません。

## 確定・取り消しの時間

各セルの左が追加、右が取り消しの時間です。5 つの DXF はそれぞれ追加 3 回とも成功し、全体を読み直した回数は修正前の 3 回から修正後は 0 回になりました。

| DXF | 修正前の中央値（ms） | 修正後の中央値（µs） | 修正後の最大値（µs） |
| --- | ---: | ---: | ---: |
| 公開 R2018 ASCII | 9.711 / 0.581 | 89.5 / 6.7 | 336.2 / 54.0 |
| 合成 ASCII・1 万本 | 218.609 / 0.691 | 87.6 / 7.4 | 328.4 / 71.7 |
| 合成 ASCII・10 万本 | 1,842.716 / 8.035 | 99.7 / 8.1 | 409.5 / 62.0 |
| 合成 ASCII・100 万本 | 12,259.416 / 55.390 | 87.2 / 7.5 | 302.6 / 52.9 |
| 合成バイナリ・1 万本 | 251.940 / 0.801 | 122.6 / 9.6 | 512.9 / 114.4 |

測定した DXF の全試行で追加・取り消しとも 1 ms 以内でした。比較用の公開 R2018 DWG は修正前後とも 3 回の追加すべてで全体を読み直しました。追加の中央値は修正前が 7.964 ms、修正後が 7.059 ms で、取り消しはそれぞれ 0.340 ms、0.286 ms でした。

## 逐次 `apply` との照合

[等価試験](../../../crates/zumen-acad/src/drawing/live/equivalence.rs)では、公開 R2018 DXF とそのバイナリ版に名前付き定義を追加し、続けてモデル空間に挿入してから、定義内の線を公開 ID で移動します。保存バイト列・保持モデル・ID・ハッシュ・診断を逐次 `apply` と照らし、線を動かす前後で挿入先の選択範囲も確かめます。取り消し・やり直しの作業量と確保量は、上限が 1 足りないときに保存内容と履歴を保ち、必要量ちょうどで成功することを検査します。

キーなし要素の公開 ID が動く図面、定義の追加で既存の未解決参照が解決する図面、表やブロックの挿入位置が曖昧な図面は再読して逐次 `apply` と照合します。

`add_symbol` の 8 試験を Windows と WASI で実行しました。ASCII・バイナリの各 1・4 スレッド指定で記録した保存ハッシュ、予算境界、履歴の 4 行（982 バイト）が両環境で一致しました。

## 再現手順

```powershell
cargo build --release --locked --manifest-path bench/live/Cargo.toml --bin core-live --target-dir target/bench-live-core
$core = 'target/bench-live-core/release/core-live.exe'
$inputs = 'target/bench-symbol-inputs'
& $core generate-pure-diff $inputs 10000 100000 1000000
& $core measure samples/dwg/zumen-layout-r2018_ascii.dxf --scenario symbol-rereads --threads 1 --runs 3 --decoded-mib 16384
& $core measure samples/dwg/zumen-layout-r2018.dwg --scenario symbol-rereads --threads 1 --runs 3 --decoded-mib 16384
foreach ($name in 'rich-ascii-10000','rich-ascii-100000','rich-ascii-1000000','rich-binary-10000') {
    & $core measure (Join-Path $inputs "$name.dxf") --scenario symbol-rereads --threads 1 --runs 3 --decoded-mib 16384
}
```
