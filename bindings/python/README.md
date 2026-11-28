# Python のラッパー

ネイティブのライブラリ（`zumen_abi1.dll`・`libzumen_abi1.so`・`libzumen_abi1.dylib`）の C ABI を、標準ライブラリの ctypes で呼ぶ薄いラッパーです（[依存とツールの条件](../../AGENTS.md#範囲と権利)）。Python 3.12 以降で動きます。

- PyPI の `zumen` で配ります（[コアの設計](../../docs/architecture.md)・[配布の手順](../../xtask/release/README.md)）。wheel は、対象ごとにネイティブのライブラリを `zumen/_native` に入れ、`load()` が道筋なしでそれを読みます。wheel は `build_wheel.py`（標準ライブラリだけ）で作ります。
- 依存はなく、ネイティブの拡張も作りません。手元で作ったライブラリを使うときは、`load` に道筋を渡します。
- `zumen/messages.py`・`zumen/constants.py` は、`schema/` から `cargo xtask codegen` で生成します。手で直さないでください。
- wheel の `.dist-info/licenses/` に、`LICENSE-MIT`・`LICENSE-APACHE` と、対象の ABI の依存の本文 `THIRD_PARTY_LICENSES` を入れます。作成と検査の手順は [xtask/release](../../xtask/release/README.md) にあります。
- ネイティブのライブラリに対応する CycloneDX SBOM は `.dist-info/sboms/` にあります。

## 使い方

```python
from pathlib import Path
from zumen import ZumenError, load, read_scene

zumen = load()  # 手元で作ったものは load("target/release/libzumen_abi1.so")
with zumen.open() as session:
    session.push("a.dxf", Path("a.dxf").read_bytes())
    try:
        result = session.call({"v": 1, "op": "open", "input": "a.dxf"})["result"]
        scene = session.call({"v": 1, "op": "scene", "doc": result["doc"], "from": "space/0"})
        columns = read_scene(session.take(scene["result"]["blob"])).columns
        print(columns["chunk_origins"].tolist(), columns["line_xy"].tolist())
    except ZumenError as error:
        # failed の応答は error.response にあり、診断を持ちます
        print(error.status, error.response and error.response["diagnostics"])
```

| 名前 | 中身 |
| --- | --- |
| `load` | ライブラリを読み込み、関数と ABI のメジャーバージョンを確かめる。道筋を渡さなければ wheel に入れたものを読む |
| `Zumen.open` | セッションを作る（`zm_session_new`）。`with` の文で閉じられる |
| `Session.push`・`call`・`call_bytes`・`take`・`take_arrow`・`cancel`・`close` | API の関数（`zm_push`・`zm_call`・`zm_take`・`zm_take_arrow`・`zm_cancel`・`zm_session_close`）。状態が `ok` でなければ `ZumenError` を投げる |
| `ArrowStream` | `Session.take_arrow` が返す Arrow C Stream Interface の所有者。`__arrow_c_schema__`・`__arrow_c_stream__`（Arrow PyCapsule Interface）を実装し、`pyarrow.RecordBatchReader.from_stream(stream)` や `duckdb.from_arrow(stream)` へコピーなしで渡せる。消費しない場合は `with` または `close()` で解放する |
| `Session.open_ranged` | 初めの部分を渡して `open` を呼び、`needs` の範囲をパス・バイナリのファイル・関数から読んで渡す。読み終えた `done` の入力は `close` で捨てる（決定 0232）。JavaScript の `openRanged` と同じ規則で止める |
| `read_scene` | シーンの blob を、セクションごとの memoryview で読む（`schema/scene.toml`） |

要求と応答の形は [schema/messages.json](../../schema/messages.json) にあり、`messages.py` に `TypedDict` の型があります。応答の `result` は、`OPERATIONS` が op から引く結果の型（`OpenResult` など）で `typing.cast` して読みます。ctypes はネイティブの関数を呼ぶ間 GIL を手放すので、長い `call` を、ほかのスレッドから `cancel` で止められます。

## テスト

```bash
cargo build -p zumen-abi
python3 bindings/python/tests/conformance.py target/debug/libzumen_abi1.so
```

`tests/ranged.py` は、点を足した LAS を全体で渡したときと、関数・ファイル・パスから範囲で渡したときの `pointcloud` の応答を比べます。

`tests/arrow_table.py` は、`pyarrow` と `duckdb` を使い、全 5 op（`entities`・`tables`・`building_elements`・`pointcloud`・`deviation`）で `zm_take_arrow`（Arrow C Stream Interface）・`zm_take`（Arrow IPC・TSV）・JSON の一致と寿命・エラーを確かめます。

`tests/parquet_export.py` は、同じ全 5 op と 0 行表について、`zm_take_arrow` と `zm_take`（Arrow IPC）から `pyarrow`・DuckDB 経由で Parquet ファイルを書き出して再読し、JSON の基準結果と全行・全列・型・NULL が一致することをネイティブと `process` エンジンの両方で確かめます。Parquet 変換の採否と手順は [表データの Parquet 書き出しの採否と利用手順](../../docs/parquet.md) にまとめています。

`tests/conformance.py` は、[適合テスト](../conformance/README.md)の組をこのラッパーで流し、ハッシュの一覧が `hashes.txt` と一致することを確かめます。CI は、テストの行列（Linux x64・macOS arm64・Windows x64）で、Python 3.12 と最新を分けて流します。

## 3D のシーン

read_scene3d(session.take(response['result']['blob'])) で ZMS3 を読みます。scene.element_id(scene.instance_element(0)) から建物の要素 ID を引けます。columns と rows で型付きの列を読み、リトルエンディアンでは元の blob を共有します。

同じ blob の 2D 用の読み手との混用はできません。列の配置・座標・単位・色・選択と検査範囲は [3D のシーンの契約](../../schema/README.md#3d-のシーンの契約)に従います。元の blob を共有する読み手の利用中は、そのバイト列を変更しません。

## conda-forge と Pyodide

- **conda-forge（ArcGIS Pro・conda 環境）**: `xtask/release/conda_forge.py` でソースビルド用の `recipe.yaml`（`rattler-build` 形式）および `meta.yaml`（`conda-build` 形式）を生成・検証できます。実行時の追加依存は不要です。
- **Pyodide（ブラウザー内の Python）**: `zumen.pyodide`（`wrap_js`・`load_wasm`）は、JavaScript 側の `@zumen-jp/zumen`（wasm）または `WebAssembly.Instance` を橋渡しし、ネイティブ版と同じ `Session`・`ZumenError`・`read_scene`・`read_scene3d` で扱えます。Pyodide 向けの純 Python wheel（`zumen_pyodide-<バージョン>-py3-none-any.whl`）は `xtask/release/pyodide.py build-wheel` で生成します。

```python
from zumen import read_scene
from zumen.pyodide import wrap_js

z = wrap_js(js_zumen)  # @zumen-jp/zumen の load(...) が返した Zumen
with z.open() as session:
    session.push("a.dxf", dxf_bytes)
    opened = session.call({"v": 1, "op": "open", "input": "a.dxf"})
    scene = session.call({"v": 1, "op": "scene", "doc": opened["result"]["doc"], "from": "space/0"})
    parsed = read_scene(session.take(scene["result"]["blob"]))
```

自前チャネル運用・Pyodide 導入例・上流提出の手順は [配布レシピの手順](../../docs/release-recipes.md)にまとめています。
