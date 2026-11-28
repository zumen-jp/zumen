# 表データの Parquet 書き出しの採否と利用手順

2026-11-28 に、#1 および [#640 の当初設計](https://github.com/zumen-jp/zumen/issues/640#issuecomment-6801646429) で挙げた表データの Apache Parquet 出力について、コアの op として組み込む案（案 1）と、コアは #938 の Arrow（C Stream Interface・IPC）および TSV までとし Parquet 変換を利用側へ委ねる案（案 2）を比較・実測しました（#939）。

## 結論

**案 2 を採用し、コアへの Parquet 書き手の追加は見送ります。**

- コアの表出力は [表の結果（Arrow・TSV）](../schema/README.md#表の結果arrowtsv) に定めた 5 op（`entities`・`tables`・`building_elements`・`pointcloud`・`deviation`）の決定的な Arrow（`zm_take_arrow`・`zm_take`）および TSV を正とします。
- Parquet ファイルへの変換と、圧縮方式・行グループ分割・パーティションなどの保存設定は、利用側の `pyarrow`・DuckDB・`arrow-rs`・`parquet-wasm` などで行います。
- この方針は、PDF・XLSX・CSV をコアの対象外として呼び出し側のライブラリへ委ねる判断（[形式ごとの需要とコアで扱う範囲](format-scope.md)）とも一致します。

## 比較した選択肢

1. **案 1a（外部の純 Rust crate をコアへ追加）**: 寛容なライセンス（Apache-2.0）で現行保守されている `apache/arrow-rs` の `parquet`（確認バージョン `60.2.0`）を `zumen-abi` へ組み込む案です。なお、別の Apache-2.0 純 Rust 実装である `parquet2 0.17.2` は上流の保守が停止済みのため候補から外しました。
2. **案 1b（外部依存なしでコアに自前の Parquet 書き手を実装）**: Arrow IPC 書き手（[`crates/zumen-abi/src/tabular/ipc.rs`](../crates/zumen-abi/src/tabular/ipc.rs)、符号化部約 440 行）と同様に、依存ゼロの純 Rust 実装をコアへ置く案です。
3. **案 2（採用: コアは Arrow・TSV までとし、利用側で Parquet へ変換）**: ネイティブの `zm_take_arrow`（Arrow C Stream Interface）およびネイティブ・wasm 共通の `zm_take`（Arrow IPC ストリーム）から、利用側のライブラリで Parquet を書き出す案です。

## 比較実測（2026-11-28）

### 計測条件と現行基準

- **対象コミット・ツールチェーン**: `43bae810`（#938 統合済み）、Rust `1.99.1`（[`rust-toolchain.toml`](../rust-toolchain.toml)）、Windows x64（`x86_64-pc-windows-msvc`）および `wasm32-unknown-unknown`（[`.cargo/config.toml`](../.cargo/config.toml) と同じく `-C strip=symbols -C target-feature=+simd128`）。
- **現行 `zumen-abi` の基準値**: 外部依存は通常とビルドを合わせて **37 crate**（通常のみ 33 crate、ワークスペース全体の `Cargo.lock` は **104 crate**）、リリース `zumen_abi1.dll` は **25,399,808 バイト**（約 24.22 MiB）、リリース `zumen_abi1.wasm` は非圧縮 **17,159,822 バイト**（約 16.36 MiB）・gzip レベル 9 で **5,319,251 バイト**（約 5.07 MiB）です。
- **隔離計測の方法**: リポジトリ外の隔離プロジェクトで、空の基準 `cdylib`（DLL 115,200 バイト、wasm 非圧縮 15,504 バイト・gzip レベル 9 で 6,414 バイト、クリーンビルドはネイティブ 0.41 秒・wasm 0.26 秒）に対し、`zumen-abi` が扱う 6 型（`Utf8`・`Bool`・`UInt64`・`UInt16`・`UInt8`・`Float64`）を書き出す `parquet 60.2.0` の 4 構成をビルドし、依存数・ビルド時間・バイナリサイズ増分を測りました。

| 構成 | 外部依存総数 | `zumen-abi` 比の新規 crate | `Cargo.lock` 比の新規 crate | DLL 増分（基準比） | wasm 非圧縮増分（基準比） | wasm gzip 9 増分（基準比） | クリーンビルド時間（ネイティブ / wasm） | wasm ビルド・実行 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 案 1a-1: `parquet 60.2.0` 最小（`default-features = false`、非圧縮） | 56 | +49 | +40 | +1,048,576 B（+4.1%） | +788,701 B（+4.6%） | +218,349 B（+4.1%） | 21.62 s / 20.05 s | 可（import 0） |
| 案 1a-2: `parquet 60.2.0` 純 Rust 圧縮（`snap`・`flate2-zlib-rs`・`lz4`） | 60 | +53 | +44 | +1,231,872 B（+4.8%） | +952,069 B（+5.5%） | +283,531 B（+5.3%） | 24.06 s / 27.00 s | 可（import 0） |
| 案 1a-3: `parquet 60.2.0` Arrow + 純 Rust 圧縮（`arrow` 追加） | 73 | +66 | +55 | +5,131,776 B（+20.2%） | +3,567,343 B（+20.8%） | +704,819 B（+13.3%） | 94.06 s / 80.13 s | 可（import 0） |
| 案 1a-4: `parquet 60.2.0` 既定（`arrow`・`zstd`・`brotli` など） | 83 | +75 | +64 | +6,830,080 B（+26.9%） | 計測不可 | 計測不可 | 71.82 s / 失敗 | **失敗**（`zstd-sys` が `clang` を要求） |
| 案 2（採用）: コアは Arrow + TSV、利用側で Parquet 変換 | 0 追加 | +0 | +0 | +0 B | +0 B | +0 B | +0 s / +0 s | 可（既存どおり） |

### 観点別の評価

#### 1. 依存 crate 数・ライセンス・監査負荷

- `parquet 60.2.0` は最小構成（`default-features = false`）でも 56 crate を引き込み、`zumen-abi` の外部依存を 37 crate から 2 倍以上へ増やします。
- 最小構成であっても、`ahash 0.8.15` → `const-random 0.1.20` → `const-random-macro 0.1.18` → `tiny-keccak 2.0.2` が推移的に入ります。`tiny-keccak 2.0.2` のライセンスは `CC0-1.0` 単独であり、[`deny.toml`](../deny.toml) の許可リストに含まれないため、そのままではライセンス検査を通りません。また `syn` の 2.0.119 と 3.0.10 が並存して複数バージョン警告が発生し、`chrono`・`iana-time-zone`・`windows-core`・`wasm-bindgen`・`futures-util` など表書き出しに直接関係しない周辺依存も入ります。
- 実務で需要の高い ZSTD 圧縮を含む既定構成では、C ライブラリをビルドする `zstd-sys 2.2.0+zstd.1.6.0` が入り、`clang` のない環境では `wasm32-unknown-unknown` のビルドに失敗します。
- [`crates/zumen-abi/Cargo.toml`](../crates/zumen-abi/Cargo.toml) は SBOM と `cargo-auditable` の整合を保つため、全 wasm 分割モジュールで依存グラフを共有しています。コアへ `parquet` を足すと、表出力を使わない図面・BIM ビューアーの配布物にも SBOM・`THIRD_PARTY_LICENSES`・ビルド時間・監査負荷が波及します。

#### 2. バイナリと wasm のサイズ

- 現行 `zumen_abi1.wasm`（約 16.36 MiB、gzip レベル 9 で約 5.07 MiB）に対し、`parquet` は純 Rust 圧縮付きで非圧縮 +930 KiB（gzip +277 KiB）、`ArrowWriter` を有効にすると非圧縮 +3.40 MiB（+20.8%、gzip +688 KiB）増えます。
- 点群用などの分割 wasm（v0.3.0 実測で約 1.73 MiB、[形式ごとの需要とコアで扱う範囲](format-scope.md#測り方と限界)）では、サイズ比率への影響がさらに大きくなります。

#### 3. 決定性

- `parquet 60.2.0` の既定 `DEFAULT_CREATED_BY` は `parquet-rs version <CARGO_PKG_VERSION>` であり、依存バージョンの更新ごとにフッターのバイト列が変わります。決定性を保つには作成者文字列の明示固定が要ります。
- 辞書エンコーダーの `Interner` は `ahash::RandomState` を持ち、wasm ターゲットでは `const-random-macro` がコンパイルごとに乱数リテラルを埋め込むため、バイナリ自体の再現ビルドと相性が悪くなります。
- Parquet は交換形式ではなく保存形式であり、圧縮方式（ZSTD・Snappy・Gzip・非圧縮）・圧縮レベル・行グループ行数（既定 1,048,576）・データページ上限（既定 1 MiB・20,000 行）・辞書フォールバック・統計値（`NaN` の除外、`-0.0`/`+0.0` の符号扱い、文字列の既定 64 バイト切り詰め）・Parquet 1.0/2.6 互換性など、出力バイト列を左右する設定軸が多く、接続先（DuckDB・Power BI・データウェアハウス）ごとに最適値が異なります。
- 案 1b（依存ゼロの自前実装）についても、Arrow IPC が非圧縮のフラットな交換形式で約 440 行に収まったのに対し、Parquet は Thrift `TCompactProtocol`・RLE/Bit-Packing Hybrid・ページとフッターの統計値・IEEE 754 全順序・圧縮コーデックを自前保守する必要があります。非圧縮 PLAIN の最小サブセットに固定しても、保存圧縮と互換性調整という Parquet の主目的を満たせず、API スキーマと fuzz・保守の負担だけが増えます。
- 案 2 では、コアの決定性境界を既存の Arrow IPC ストリーム（MetadataVersion V5・リトルエンディアン・非圧縮・`-0.0` の `+0.0` 正規化・正規 quiet NaN・ネイティブと wasm の SHA-256 一致）に一本化できます。

#### 4. 予算と中断

- `parquet 60.2.0` の `SerializedFileWriter`・`ArrowWriter` は `zumen_base::Cx` を受け取らないため、ページバッファー・辞書ハッシュ表・Thrift 符号化・圧縮用の一時領域を `decoded_bytes`・`work`・`elements` へ計上できません。列の符号化や圧縮の途中で `zm_cancel`（`CancelToken`）を検査して即座に中断できません。
- `parquet 60.2.0` のライブラリ本体（`src/`、テストと CLI を除く）には `unsafe` が 52 箇所、`.unwrap()`・`.expect()`・`panic!()` が 705 箇所あり、ワークスペースの lint（`unsafe_code = "deny"`・`unwrap_used = "deny"`・`expect_used = "deny"`・`panic = "deny"`）の方針と異なります。
- 案 2 の Arrow 出力（#938）は行・バッファー単位で `elements`・`work`・`decoded_bytes` と中断を検査し、超過・中断時に部分結果や blob を残さない原子性をすでに満たしています。

#### 5. 実務ユースケース

- **Python（`pyarrow`・DuckDB）**: `Session.take_arrow` が返す `ArrowStream` は Arrow PyCapsule Interface を実装しており、コピーなしで 2〜3 行で ZSTD・Snappy 圧縮付きの Parquet を書き出せます。ページ送り結果の逐次書き出し（`ParquetWriter`）や SQL 集計後の書き出しも利用側で自在に組めます。
- **Power BI・Power Query**: 利用側で書き出した Parquet ファイルを `Parquet.Document` でそのまま読み込めます。接続先が要求する Parquet バージョンや圧縮方式を利用側で選べます。
- **Rust・ブラウザー（wasm）**: Rust からは `zm_take`（Arrow IPC）または `zm_take_arrow`（`ArrowArrayStream`）を受け取り、Parquet が必要なアプリ側だけが `arrow-ipc`・`parquet` crate をリンクできます。ブラウザーでは `@zumen-jp/zumen` の `take(blob)` で得た Arrow IPC バイト列を、必要に応じて `apache-arrow`・DuckDB-Wasm・`parquet-wasm` へ渡せます。

## Arrow から Parquet へ変換する手順

対象の 5 op はいずれも要求に `"format": "arrow"` を指定して Arrow blob を取得します。`pointcloud` と `deviation` は `limit` を省いた場合でも 0 行でスキーマを持つ表を返します。列の構成と型は [表の結果（Arrow・TSV）](../schema/README.md#表の結果arrowtsv) に従います。

| op | 対象データ | blob の参照先 | 含まれる基本型 |
| --- | --- | --- | --- |
| `entities` | 図面の要素一覧 | `result.blob` | `Utf8`・`UInt64`・`Float64` |
| `tables` | 図面の 5 表（`layers`・`line_types`・`dimension_styles`・`text_styles`・`symbols`） | `result.table_blobs[名]` | `Utf8`・`Bool`・`UInt64`・`Float64` |
| `building_elements` | 建物の要素一覧（IFC・ST-Bridge） | `result.blob` | `Utf8`・`UInt64`・`Float64` |
| `pointcloud` | 点群の選択点（LAS/LAZ・PLY・E57・XYZ） | `result.blob` | `Float64`・`UInt16`・`UInt8` |
| `deviation` | 出来形差の評価点 | `result.blob` | `UInt64`・`Float64`・`Utf8` |

### Python と `pyarrow` で書き出す

ネイティブ環境では `session.take_arrow(blob)`（Arrow C Stream Interface）からコピーなしで書き出せます。

```python
from pathlib import Path
import pyarrow as pa
import pyarrow.parquet as pq
from zumen import load

z = load()
with z.open() as session:
    session.push("plan.dxf", Path("plan.dxf").read_bytes())
    session.call({"v": 1, "op": "open", "input": "plan.dxf"})
    res = session.call({
        "v": 1,
        "op": "entities",
        "doc": "plan.dxf",
        "fields": ["kind", "layer", "source", "bbox", "hash"],
        "format": "arrow",
    })["result"]
    with session.take_arrow(res["blob"]) as stream:
        table = pa.RecordBatchReader.from_stream(stream).read_all()
    pq.write_table(table, "entities.parquet", compression="zstd")
```

大きな図面や点群をページ送り（`offset`・`limit`）しながら 1 つの Parquet ファイルへ逐次書き出すときは、`pq.ParquetWriter` を使います。

```python
writer = None
offset = 0
try:
    while True:
        res = session.call({
            "v": 1,
            "op": "entities",
            "doc": "plan.dxf",
            "fields": ["kind", "layer", "bbox"],
            "offset": offset,
            "limit": 10000,
            "format": "arrow",
        })["result"]
        with session.take_arrow(res["blob"]) as stream:
            reader = pa.RecordBatchReader.from_stream(stream)
            if writer is None:
                writer = pq.ParquetWriter("entities_all.parquet", reader.schema, compression="zstd")
            for batch in reader:
                writer.write_batch(batch)
        if "next_offset" not in res:
            break
        offset = res["next_offset"]
finally:
    if writer is not None:
        writer.close()
```

wasm や HTTP など `zm_take_arrow` を使えない経路で得た Arrow IPC バイト列（`session.take(blob)`）は、`pyarrow.ipc.open_stream` で同じ表として読めます。

```python
import pyarrow as pa
import pyarrow.ipc as pa_ipc
import pyarrow.parquet as pq

ipc_bytes = session.take(res["blob"])
with pa_ipc.open_stream(pa.py_buffer(ipc_bytes)) as reader:
    pq.write_table(reader.read_all(), "entities_ipc.parquet", compression="snappy")
```

### Python と DuckDB で書き出す

DuckDB は `ArrowStream` を `duckdb.from_arrow` で直接受け取り、`write_parquet` または SQL の `COPY` 文で書き出せます。集計・絞り込みを SQL で挟んでから保存する場合にも適しています。

```python
import duckdb

with session.take_arrow(res["blob"]) as stream:
    duckdb.from_arrow(stream).write_parquet("entities_duckdb.parquet", compression="zstd")

# SQL の COPY 文を使う場合
with session.take_arrow(res["blob"]) as stream:
    con = duckdb.connect()
    try:
        con.register("zumen_entities", stream)
        con.execute(
            "COPY zumen_entities TO 'entities_copy.parquet' (FORMAT PARQUET, COMPRESSION ZSTD)"
        )
    finally:
        con.close()
```

- `pyarrow.parquet.write_table` はフッターに `ARROW:schema` メタデータを記録するため、再読時に各列の `nullable` フラグまで元の Arrow スキーマと一致します。
- DuckDB の書き出しは Parquet 標準スキーマ（全列 `OPTIONAL`）で記録されますが、`Utf8`・`Bool`・`UInt64`・`UInt16`・`UInt8`・`Float64` の型、NULL 値、0 行表、全行の値は `pyarrow`・DuckDB の双方で一致することを確認しています。

### Power BI・Power Query での読み込み

書き出した Parquet ファイルは、Power BI Desktop や Excel の Power Query（M 言語）から `Parquet.Document` で読み込めます。

```powerquery
let
    Source = File.Contents("C:\path\to\entities.parquet"),
    Table = Parquet.Document(Source)
in
    Table
```

SharePoint やクラウドストレージなどストリーム形式のバイナリを返す接続先から読む場合は、`Parquet.Document(Binary.Buffer(Content))` のように `Binary.Buffer` で包んでから渡します。

### Rust とブラウザー（wasm）からの変換

- **Rust**: `zumen-abi`（または `zumen` crate）の `zm_take` で得た Arrow IPC バイト列を `arrow-ipc::reader::StreamReader` で読むか、`zm_take_arrow` の `ArrowArrayStream` を `arrow-array::ffi_stream::ArrowArrayStreamReader` で受け取り、アプリ側で `parquet::arrow::ArrowWriter` へ渡します。
- **ブラウザー（wasm）**: `@zumen-jp/zumen` の `session.take(blob)` で得た Arrow IPC バイト列（`Uint8Array`）を、必要に応じて `apache-arrow`・DuckDB-Wasm・`parquet-wasm` へ渡します。

## 検証テストと実測結果

[`bindings/python/tests/parquet_export.py`](../bindings/python/tests/parquet_export.py) で、全 5 op（`tables` の 5 表と 0 行表を含む 15 表）の Parquet 書き出しと再読照合を自動検証できます。

```bash
cargo build -p zumen-abi -p zumen-cli --locked
uv run --with pyarrow --with duckdb python bindings/python/tests/parquet_export.py target/debug/zumen_abi1.dll
```

2026-11-28 に Windows x64（`pyarrow 26.0.1`・`duckdb 2.0.1`）で実行し、以下を確認しました。

- 全 5 op・15 表（`entities`・`entities` 0 行、`tables` 5 表・空の `symbols`、`building_elements`・0 行、`pointcloud` LAS/PLY・0 行、`deviation`・0 行）について、4 経路（`zm_take_arrow` と `zm_take` の各経路から `pyarrow` の ZSTD・Snappy と DuckDB の ZSTD・Snappy で書き出し）、ページ送り逐次 `ParquetWriter`、および DuckDB `COPY` 文のすべての Parquet ファイルを `pyarrow.parquet.read_table` と `duckdb.read_parquet` の双方で再読し、`format: "json"` の基準結果と全列・列名・型・NULL・全行・行順・0 行表が一致しました。
- `native` エンジンと子プロセス実行（`engine: "process"`、`zumen.exe`）の両方で全テストを通過し、両エンジンの Arrow IPC バイト列が全 15 表で完全一致しました。

## 将来コア実装を再評価する条件

次の条件がそろった時点で、コア（または独立したオプトイン crate）への Parquet 書き手の追加を再評価します。

1. **実務需要**: Python・DuckDB・外部 CLI を配置できない閉域・単一バイナリ環境やブラウザー完結環境で、Arrow IPC ではなく Parquet バイト列をコアから直接返す明確な採用案件・要望があること。
2. **依存とライセンス**: C コンパイラー依存（`zstd-sys` など）なしでネイティブと `wasm32-unknown-unknown`（import 0 件）の双方をビルドでき、推移的依存のすべてが [`deny.toml`](../deny.toml) の許可ライセンスに収まり、コンパイル時乱数（`const-random`）を含まないこと。
3. **予算・中断・決定性・サイズ**: `Cx` による予算（`decoded_bytes`・`work`・`elements`）と `zm_cancel` の中断制御、ネイティブと wasm 間の SHA-256 一致、および配布バイナリ（特に分割 wasm）のサイズ増分が許容範囲に収まること。
