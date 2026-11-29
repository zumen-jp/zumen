# conda-forge・Pyodide・vcpkg・Conan 向けの配布レシピ

科学計算・GIS・ブラウザー内 Python・C++ のエコシステムから zumen を導入するための配布レシピ生成・検証と、自前チャネル運用・上流リポジトリ提出の手順です（[#959](https://github.com/zumen-jp/zumen/issues/959)）。

- 対象のプラットフォームは [対応する環境](support.md#プラットフォーム)と同じく 64 bit に限定します（Windows x64・ARM64、Linux x64・arm64、macOS arm64、ブラウザー wasm32）。
- すべてのレシピは [xtask/release/](../xtask/release/README.md) の Python 3.11 以降・標準ライブラリだけのスクリプトで決定的に生成し、共通適合テスト（`capabilities` と `scene.json` の代表操作）の SHA-256 ハッシュ照合を検証に含めます。
- 外部リポジトリ（`conda-forge/staged-recipes`・`microsoft/vcpkg`・`conan-io/conan-center-index`）への PR 提出、外部レジストリ・チャネルの公開、および `.github/workflows/release.yml` への公開ジョブ・権限の追加は、[利用者に頼むこと](work.md#利用者に頼むこと)に従い事前に利用者の承認を得てから行います。

## conda-forge（Python・ArcGIS Pro・conda 環境）

conda-forge の方針に従い、GitHub のタグアーカイブから `crates/zumen-abi` をソースビルドし、純 Python の `ctypes` ラッパー（`bindings/python/zumen/`）と共有ライブラリ（`zumen/_native/`）を配置するレシピを生成します。実行時の外部 Python 依存はないため、ArcGIS Pro 3.6 以降（Python 3.13）を含む conda 環境の Python 3.12 以降へそのまま導入できます。

### レシピの生成と検証

`rattler-build` 形式（`recipe.yaml`、`schema_version: 1`）を既定とし、従来の `conda-build` 形式（`meta.yaml`・`build.sh`・`bld.bat`）も生成できます。conda-forge の規約上、同じディレクトリへ `recipe.yaml` と `meta.yaml` を混在させないため、`--format all` では出力ディレクトリを分けます。

```bash
# rattler-build 形式（既定）
python xtask/release/conda_forge.py generate \
  --tag v0.4.0 \
  --source-sha256 <タグアーカイブのSHA-256> \
  --maintainer <GitHubハンドル> \
  --out target/conda-forge

# conda-build 形式もあわせて生成する場合
python xtask/release/conda_forge.py generate \
  --tag v0.4.0 \
  --source-sha256 <タグアーカイブのSHA-256> \
  --format all \
  --out target/conda-forge-all

# レシピの構文・ライセンス・ハッシュ・セレクター検証
python xtask/release/conda_forge.py verify target/conda-forge/recipes/zumen --tag v0.4.0

# 手元のビルド済みライブラリを使ったローカル配置・代表操作ハッシュ検証
cargo build --release --locked -p zumen-abi
python xtask/release/conda_forge.py verify-local \
  target/conda-forge/recipes/zumen \
  --prebuilt-library target/release/zumen_abi1.dll \
  --conformance
```

Linux では `libzumen_abi1.so`、macOS では `libzumen_abi1.dylib` を `--prebuilt-library` に渡します。`--prebuilt-library` を省略すると、`build_zumen.py` がそのまま `cargo build --release --locked -p zumen-abi` を実行します。

### 自前 conda チャネルでの運用

`rattler-build`（または `conda-build`）を導入した環境では、生成したレシピをそのままローカルビルドして社内・自前チャネルへ配置できます。

```bash
rattler-build build --recipe target/conda-forge/recipes/zumen/recipe.yaml --output-dir target/conda-channel
```

出力されたチャネルディレクトリを静的ファイルサーバーまたは社内ストレージへ置き、`conda install -c <チャネルURL> zumen` で導入できます。

### 上流 `conda-forge/staged-recipes` への提出手順（利用者承認後）

1. タグ公開済みのソースアーカイブ（`https://github.com/zumen-jp/zumen/archive/refs/tags/v<バージョン>.tar.gz`）の SHA-256 を確定します。
2. 利用者が承認したメンテナーの GitHub ハンドルを `--maintainer` に指定して `recipe.yaml`・`build_zumen.py`・`run_test.py` を生成します（`staged-recipes` は原則として個人アカウントのハンドルを求めます）。
3. `rattler-build` でローカルビルドと `run_test.py` の通過を確認したうえで、利用者の承認後に `conda-forge/staged-recipes` の `recipes/zumen/` へ PR を提出します。

## Pyodide（ブラウザー内の Python）

Pyodide はブラウザーの WebAssembly 上で動くため、`ctypes.CDLL` でネイティブ共有ライブラリを読む代わりに、JavaScript 側の `@zumen-jp/zumen`（`zumen_abi1.wasm`・分割 wasm）を純 Python アダプター（`bindings/python/zumen/pyodide.py`）で橋渡しします。返却されたシーン blob は、ネイティブ版と同じ純 Python の `read_scene`・`read_scene3d` で読めます。

PyPI 上のネイティブ用 `zumen` wheel と競合して非対応ネイティブ環境へ誤導入されないよう、Pyodide 用の純 Python wheel は配布名を `zumen-pyodide`（`zumen_pyodide-<バージョン>-py3-none-any.whl`）とします。

### wheel の生成と実 wasm 検証

```bash
# Pyodide 用純 Python wheel の生成と検査
python xtask/release/pyodide.py build-wheel --out target/pyodide-wheels
python xtask/release/pyodide.py verify-wheel target/pyodide-wheels/zumen_pyodide-0.4.0-py3-none-any.whl

# 実 zumen_abi1.wasm を使った @zumen-jp/zumen 橋渡し契約・代表ハッシュ照合
cargo build -p zumen-abi --target wasm32-unknown-unknown --release
python xtask/release/pyodide.py verify-wasm target/wasm32-unknown-unknown/release/zumen_abi1.wasm
```

手元に `pyodide` パッケージ（npm）がある場合は、`--pyodide <pyodideのモジュールまたはパス>` を付けると Pyodide ランタイム内で `zumen_pyodide` wheel と `@zumen-jp/zumen` を実際に呼び出して適合ハッシュを照合できます。

### ブラウザーでの導入例

```js
import * as zumenJs from "@zumen-jp/zumen";
import { wasmUrls } from "@zumen-jp/zumen/wasm";
import { loadPyodide } from "pyodide";

const pyodide = await loadPyodide();
// 古い Pyodide では標準ライブラリの ctypes を明示ロードする
await pyodide.loadPackage(["ctypes", "micropip"]);
const zumen = await zumenJs.load(fetch(wasmUrls.all));
pyodide.registerJsModule("zumen_js", zumenJs);
pyodide.globals.set("js_zumen", zumen);

await pyodide.runPythonAsync(`
import micropip
await micropip.install("https://example.invalid/wheels/zumen_pyodide-0.4.0-py3-none-any.whl")

from zumen import read_scene
from zumen.pyodide import wrap_js

z = wrap_js(js_zumen)
with z.open() as session:
    session.push("a.dxf", b"0\\nSECTION\\n2\\nENTITIES\\n0\\nLINE\\n8\\n0\\n10\\n0\\n20\\n0\\n11\\n10\\n21\\n5\\n0\\nENDSEC\\n0\\nEOF\\n")
    opened = session.call({"v": 1, "op": "open", "input": "a.dxf"})
    scene_resp = session.call({"v": 1, "op": "scene", "doc": opened["result"]["doc"], "from": "space/0"})
    scene = read_scene(session.take(scene_resp["result"]["blob"]))
    print(scene.rows("line_xy"))
`);
```

bundler を経由しないノートブック環境（JupyterLite など）で wasm の URL だけを渡す場合は、`await load_wasm("https://.../zumen_abi1.wasm")` で `WebAssembly.instantiate` を直接呼ぶこともできます。`zumen_pyodide-<バージョン>-py3-none-any.whl` は `release.yml` で毎回ビルド・実 wasm 検証され、タグ公開時に GitHub Release へ添付されます。PyPI 公開や Pyodide 上流登録を追加で行う場合は、利用者の確認を経て実施します。

## vcpkg（C・C++）

vcpkg のソースビルド方針に沿い、`ports/zumen/` 以下に `vcpkg.json`・`portfile.cmake`・`ZumenConfig.cmake.in`・`ZumenConfigVersion.cmake`・`zumen.pc.in`・`zumen_abi1.def`・`usage` を生成します。CMake ターゲット（`Zumen::zumen`・`Zumen::cpp`）とバージョン照合（`ZumenConfigVersion.cmake`）・`pkg-config`（`zumen.pc`）は、C・C++ 配布アーカイブ（`xtask/release/c_package.py`）と同じ契約にそろえています。vcpkg の標準配置（`share/zumen/ZumenConfig.cmake`）に合わせて相対プレフィックスを解決します。

### port の生成と実 CMake 結合テスト

vcpkg の `vcpkg_from_github` はタグアーカイブの **SHA-512**（128 桁の小文字 16 進）を要求します。

```bash
python xtask/release/vcpkg.py generate \
  --tag v0.4.0 \
  --source-sha512 <タグアーカイブのSHA-512> \
  --out target/vcpkg-registry

python xtask/release/vcpkg.py verify target/vcpkg-registry/ports/zumen --tag v0.4.0

# 手元のビルド済みライブラリと実 CMake による find_package(Zumen) リンク・実行・ハッシュ照合
cargo build --release --locked -p zumen-abi
python xtask/release/vcpkg.py verify-cmake \
  target/vcpkg-registry/ports/zumen \
  --rid win-x64 \
  --library target/release/zumen_abi1.dll \
  --implib target/release/zumen_abi1.dll.lib
```

Linux では `--rid linux-x64 --library target/release/libzumen_abi1.so`、macOS では `--rid osx-arm64 --library target/release/libzumen_abi1.dylib` を指定します（`--implib` は不要です）。

### overlay port・自前 Git レジストリでの運用

上流登録前でも、利用側プロジェクトから `--overlay-ports` または自前 Git レジストリ経由で導入できます。

```bash
# overlay port として直接インストールする例
vcpkg install zumen --overlay-ports=target/vcpkg-registry/ports
```

自前 Git レジストリを作る場合は、`ports/zumen/` をコミットした Git ツリーの SHA（`git rev-parse HEAD:ports/zumen`）を `--git-tree` に渡すと、`versions/baseline.json` と `versions/z-/zumen.json` も同時に生成できます。

### 上流 `microsoft/vcpkg` への提出手順（利用者承認後）

1. タグ公開済みのソースアーカイブの SHA-512 を確定し、`ports/zumen/` を生成します。
2. `vcpkg` CLI 環境で `vcpkg install zumen --overlay-ports=...` と `vcpkg x-add-version zumen` を通し、CI 対象トリプレット（`x64-windows`・`x64-linux`・`arm64-osx` など）でのビルドと消費テストを確認します。
3. 利用者の承認後、`microsoft/vcpkg` へ PR を提出します。

## Conan 2.x（C・C++）

Conan Center Index（Conan 2.x）の配置に準拠し、`recipes/zumen/config.yml`・`recipes/zumen/all/conandata.yml`・`recipes/zumen/all/conanfile.py`・`recipes/zumen/all/test_package/`（`conanfile.py`・`CMakeLists.txt`・`src/example.c`・`src/example.cpp`）を生成します。`package_info` は `cmake_file_name = "Zumen"`・`Zumen::zumen`・`Zumen::cpp`・`pkg_config_name = "zumen"` を公開し、スタンドアロン CMake 設定や vcpkg と同じ `CMakeLists.txt` で利用できます。`test_package/src/example.cpp` は C++17 で代表操作（`capabilities` と `scene.json` の `open`・`scene`・`take`）を実行し、4 件の SHA-256 ハッシュを照合します。

### レシピの生成と実 CMake 検証

```bash
python xtask/release/conan.py generate \
  --tag v0.4.0 \
  --source-sha256 <タグアーカイブのSHA-256> \
  --out target/conan-recipes

python xtask/release/conan.py verify target/conan-recipes/recipes/zumen --tag v0.4.0

# test_package（C11・C++17 代表操作ハッシュ照合）の実 CMake ビルドと実行
cargo build --release --locked -p zumen-abi
python xtask/release/conan.py verify-cmake \
  target/conan-recipes/recipes/zumen \
  --rid win-x64 \
  --library target/release/zumen_abi1.dll \
  --implib target/release/zumen_abi1.dll.lib
```

### 自前 Conan リモートでの運用

Conan 2.x を導入した環境では、生成したレシピをそのままローカルビルド・テストし、自前の Artifactory などのリモートへ登録できます。

```bash
conan create target/conan-recipes/recipes/zumen/all --version=0.4.0
# 自前リモートへアップロードする場合（利用者承認・認証設定後）
conan upload "zumen/0.4.0" -r <リモート名> --confirm
```

### 上流 `conan-io/conan-center-index` への提出手順（利用者承認後）

1. タグ公開済みのソースアーカイブの SHA-256 を確定し、`recipes/zumen/` を生成します。
2. Conan 2.x 環境で `conan create recipes/zumen/all --version=<バージョン>` を実行し、`test_package` の通過を確認します。
3. 利用者の承認後、`conan-io/conan-center-index` へ PR を提出します。

## 利用者の確認が必要な操作

次はいずれも外部組織リポジトリへの提出や CLA 同意・外部レジストリ公開にあたるため、[利用者に頼むこと](work.md#利用者に頼むこと)に従い利用者の判断で実施します（`zumen_pyodide` wheel の GitHub Release 添付は `release.yml` に組み込み済みです）。

- `conda-forge/staged-recipes` への PR 提出と `recipe-maintainers` ハンドルの確定
- `zumen_pyodide` wheel の PyPI 公開または Pyodide 上流登録
- `microsoft/vcpkg` への PR 提出、または自前 vcpkg Git レジストリの作成・公開
- `conan-io/conan-center-index` への PR 提出（JFrog CLA 同意が必要）、または自前 Conan リモートへのアップロード
