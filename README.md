<p align="center">
  <a href="https://zumen.dev">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme-banner-dark.svg">
      <img src="docs/assets/readme-banner-light.svg" alt="zumen ― 日本の図面のための、オープンライブラリ。" width="100%">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://crates.io/crates/zumen"><img src="https://img.shields.io/crates/v/zumen?logo=rust&amp;label=crates.io&amp;color=0017c1" alt="crates.io の最新バージョン"></a> <a href="https://www.npmjs.com/package/@zumen-jp/zumen"><img src="https://img.shields.io/npm/v/%40zumen-jp%2Fzumen?logo=npm&amp;label=npm&amp;color=0017c1" alt="npm の最新バージョン"></a> <a href="https://pypi.org/project/zumen/"><img src="https://img.shields.io/pypi/v/zumen?logo=python&amp;logoColor=white&amp;label=PyPI&amp;color=0017c1" alt="PyPI の最新バージョン"></a> <a href="https://www.nuget.org/packages/Zumen"><img src="https://img.shields.io/nuget/v/Zumen?logo=nuget&amp;label=NuGet&amp;color=0017c1" alt="NuGet の最新バージョン"></a> <a href="#ライセンス"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-0017c1" alt="ライセンス: MIT または Apache-2.0"></a>
</p>

<p align="center">
  <b><a href="https://zumen.dev">サイト</a></b>・<a href="https://editor.zumen.dev/">Web エディター</a>・<a href="https://zumen.dev/formats/">対応形式</a>・<a href="#利用方法">利用方法</a>・<a href="#文書">文書</a>・<a href="docs/releases/0.4.0.md">更新内容</a>
</p>

zumen は、日本の建設のデータ（図面・BIM・土木・点群・納品）を読み書きする、寛容なライセンスのライブラリ群です。Rust の 1 つのコアを、ブラウザー・サーバー・各言語から同じ結果で使います。ファイルは外へ出さずに読みます。

> [!NOTE]
> [v0.4.0](https://github.com/zumen-jp/zumen/releases/tag/v0.4.0) を公開しています。配布先と使い方は下の[「利用方法」](#利用方法)にあります。引き続き開発中で、1.0 までは、壊す変更をリリースノートに書いたうえで、マイナーバージョンで API を変えることがあります。

## 特長

- **どこでも同じ結果。** ブラウザー・サーバー・Python・.NET などで、同じファイルから同じ結果を返します。
- **黙って捨てない。** 読めなかったもの、形を変えて書いたものは、種類と件数と場所を報告します。
- **ID は契約。** 同じバイト列からは、どのバージョンでも同じ ID を返します。
- **受け取ったファイルを信用しない。** 大きさ・数・作業量に上限を付けて読みます。
- **日本の実務を優先する。** 電子納品の SXF、Jw_cad、日本語の文字、国土交通省の基準を先に扱います。

## できること

`main` で動くものです。公開済み v0.4.0 の範囲は、サイトの[対応形式](https://zumen.dev/formats/)をご覧ください。確かめた度合いは形式ごとに違います。実物のファイルとほかの実装で照らしたものも、テストの中で作ったファイルだけで確かめたものもあります。

| 領域 | 形式 | できること |
| --- | --- | --- |
| 図面 | SXF（SFC・P21・SFZ・P2Z）、JWW、DXF、DWG、SIMA、TIFF・GeoTIFF | 要素・レイヤ・線種・用紙を読む。変更を当てて、同じ形式に書き戻す（SXF・JWW・DXF・DWG・SIMA）。DXF に変換する。表示のための 2D のシーンや SVG・PNG を作る。CAD製図基準などのプロファイルの規則でチェックする |
| BIM | IFC（IFC-SPF・ifcZIP）、ST-Bridge、IDS、BCF | IFC を建物モデルとして読み、変更を当てて書き戻す。ST-Bridge（構造）を建物モデルとして読む。IDS で照合する。BCF を読み書きする |
| 土木・地理 | J-LandXML、SIMA、GeoJSON、CityGML（PLATEAU）、基盤地図情報、拡張 DM、GeoTIFF | 線形の上の座標・高さ・勾配を求める。平面図・縦断図・横断図を作る。地物を返し、GeoJSON に書き出す |
| 点群 | LAS・LAZ、PLY、XYZ、E57、GeoTIFF | 読む。設計の面との標高の差を、規格値と比べて集計する |
| 納品 | 電子納品の成果品、工事写真（JPEG）、ボーリング交換用データ | 管理ファイルを読み、プロファイルの規則でチェックする。Exif と XMP、地層と標準貫入試験の値を返す |

- PDF・JWC・JWS・表（xlsx・CSV）は、コアでは扱いません。LAZ は、v0.2.0 では展開を止めていましたが、v0.3.0 で展開を戻しました（[#510](https://github.com/zumen-jp/zumen/issues/510)）。
- 読めなかったもの・形を変えて書いたものは、診断（code・件数・場所）で返します。
- 各形式の権利と、扱わない形式は[形式と権利の一覧](docs/formats/README.md#一覧)で確認できます。

## 利用方法

AI エージェントから図面を調べたり編集したりするときは、[zumen プラグインの導入手順](plugins/zumen/README.md)を参照してください。

v0.4.0 は各言語のパッケージマネージャーまたは GitHub Release から入手できます。

```bash
cargo add zumen                 # Rust
npm install @zumen-jp/zumen     # TypeScript・JavaScript（ブラウザー・Node.js）
pip install zumen               # Python
dotnet add package Zumen        # .NET
brew install zumen-jp/tap/zumen # CLI・MCP（macOS・Linux）
```

<details>
<summary><b>例: Python で DXF を開き、表示のためのシーンを取り出す</b></summary>

```python
from pathlib import Path
from zumen import ZumenError, load, read_scene

zumen = load()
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

</details>

<details>
<summary><b>例: Node.js で同じことをする</b></summary>

```js
import { readFileSync } from "node:fs";
import { ZumenError, loadBundled, readScene } from "@zumen-jp/zumen/node";

const zumen = await loadBundled();
const session = zumen.open();
try {
  session.push("a.dxf", readFileSync("a.dxf"));
  const { result } = session.call({ v: 1, op: "open", input: "a.dxf" });
  const scene = session.call({ v: 1, op: "scene", doc: result.doc, from: "space/0" });
  const columns = readScene(session.take(scene.result.blob)).columns;
  console.log(columns.chunk_origins, columns.line_xy);
} catch (error) {
  if (error instanceof ZumenError) {
    // failed の応答は error.response にあり、診断を持ちます
    console.log(error.status, error.response?.diagnostics);
  }
} finally {
  session.close();
}
```

</details>

配布先と使い方は次のとおりです。使い方のリンクは、公開したバージョンの文書です。

| 言語・入口 | 配布先 | 使い方 |
| --- | --- | --- |
| Rust | [crates.io の zumen](https://crates.io/crates/zumen/0.4.0) | [API と例](https://docs.rs/zumen/0.4.0/zumen/) |
| TypeScript・JavaScript | [npm の @zumen-jp/zumen](https://www.npmjs.com/package/@zumen-jp/zumen/v/0.4.0) | [ブラウザー・Node.js](https://github.com/zumen-jp/zumen/blob/v0.4.0/bindings/js/README.md#使い方) |
| 2D・3D 表示、React | [view2d](https://www.npmjs.com/package/@zumen-jp/view2d/v/0.4.0)・[view3d](https://www.npmjs.com/package/@zumen-jp/view3d/v/0.4.0)・[react](https://www.npmjs.com/package/@zumen-jp/react/v/0.4.0) | [2D](https://github.com/zumen-jp/zumen/blob/v0.4.0/packages/view2d/README.md)・[3D](https://github.com/zumen-jp/zumen/blob/v0.4.0/packages/view3d/README.md)・[React](https://github.com/zumen-jp/zumen/blob/v0.4.0/packages/react/README.md) |
| Python | [PyPI の zumen](https://pypi.org/project/zumen/0.4.0/) | [Python](https://github.com/zumen-jp/zumen/blob/v0.4.0/bindings/python/README.md#使い方) |
| .NET | [NuGet の Zumen](https://www.nuget.org/packages/Zumen/0.4.0) | [.NET](https://github.com/zumen-jp/zumen/blob/v0.4.0/bindings/dotnet/README.md#使い方) |
| CLI・MCP | [GitHub Release](https://github.com/zumen-jp/zumen/releases/tag/v0.4.0)・[Homebrew tap](https://github.com/zumen-jp/homebrew-tap)・[crates.io の zumen-cli](https://crates.io/crates/zumen-cli/0.4.0) | [CLI・MCP](https://github.com/zumen-jp/zumen/blob/v0.4.0/bindings/cli/README.md#使い方) |
| C・C++ | [GitHub Release の C ABI](https://github.com/zumen-jp/zumen/releases/tag/v0.4.0) | [C・C++](https://github.com/zumen-jp/zumen/blob/v0.4.0/bindings/c/README.md#使い方) |
| Java・Kotlin | [Maven Central の dev.zumen:zumen](https://central.sonatype.com/artifact/dev.zumen/zumen/0.4.0) | [Java・Android](https://github.com/zumen-jp/zumen/blob/v0.4.0/bindings/java/README.md) |
| Swift | [SwiftPM の zumen-swift](https://github.com/zumen-jp/zumen-swift/tree/v0.4.0) | [iOS・macOS](https://github.com/zumen-jp/zumen/blob/v0.4.0/bindings/swift/README.md) |
| Go | [zumen.dev/go](https://pkg.go.dev/zumen.dev/go@v0.4.0) | [Go と wasm](https://github.com/zumen-jp/zumen/blob/v0.4.0/bindings/go/README.md) |
| Dart・Flutter | [pub.dev の zumen](https://pub.dev/packages/zumen/versions/0.4.0) | [Dart の FFI](https://github.com/zumen-jp/zumen/blob/v0.4.0/bindings/dart/README.md) |
| VBA7 | [Windows x64 用 ZIP](https://github.com/zumen-jp/zumen/releases/download/v0.4.0/zumen-vba-0.4.0-win-x64.zip) | [Office への導入](https://github.com/zumen-jp/zumen/blob/v0.4.0/bindings/vba/README.md#導入) |

2D 表示を使う場合は `npm install @zumen-jp/zumen @zumen-jp/view2d` で導入できます。3D 表示には `@zumen-jp/view3d`、React フックを使う場合は `@zumen-jp/react` を追加します。

Dart は `dart pub add zumen` で導入できます。Java と Dart のラッパーには、対象環境に合う同じ版の C ABI ライブラリが必要です。SwiftPM は XCFramework を取得し、Go モジュールは wasm、VBA 用 ZIP は DLL を同梱します。

`main` のリリース経路（`release.yml`）では、これらに加えて C・C++ の CMake・`pkg-config` 同梱アーカイブ（[C・C++](bindings/c/README.md#cmake-と-pkg-config-でリンクする)）、GHCR（`ghcr.io/zumen-jp/zumen`）向けの非 root CLI コンテナーと `--no-default-features` の子プロセス用軽量 CLI（[CLI・MCP](bindings/cli/README.md#cargo-feature-と子プロセス用の軽量-cli)）、Android AAR（[Java・Android](bindings/java/README.md#android-向けの-aar-梱包)）、Homebrew tap（[`zumen-jp/homebrew-tap`](https://github.com/zumen-jp/homebrew-tap)）・winget マニフェストの自動生成（[配布物の検査](xtask/release/README.md)）、Pyodide 用純 Python wheel と conda-forge・vcpkg・Conan 向けの配布レシピ（[配布レシピ](docs/release-recipes.md)）、ホストアプリ連携例と Jw_cad 外部変形（[ホストアプリ連携例](docs/examples.md)）を整備しています。組織全体の案内と共通方針は [`zumen-jp/.github`](https://github.com/zumen-jp/.github) に置いています。

v0.4.0 のデスクトップ向け配布物は Windows 11・Windows Server 2022 以降（x64・ARM64）、macOS 14 以降（Apple Silicon）、GNU Linux（x64・arm64、カーネル 5.14・glibc 2.34 以降）に対応します。Python の GNU Linux wheel は `manylinux_2_34` です。[対応する環境](docs/support.md)・[v0.3.0 からの移行](docs/releases/0.4.0.md)

`main` をソースから試すには、Rust を [rustup](https://rustup.rs/) で入れ（バージョンは `rust-toolchain.toml` で決めてあります）、CLI をビルドして、公開サンプルを開きます。

```bash
cargo build -p zumen-cli
target/debug/zumen capabilities
target/debug/zumen entities samples/dwg/zumen-layout-r2000.dwg --limit 2
```

応答は JSON です。読めなかったものは `diagnostics` に入ります。要求と応答の形は [schema/messages.json](schema/messages.json) に、CLI の使い方は [bindings/cli](bindings/cli/README.md) にあります。

## 使える言語

以下は `main` のバインディングと呼び出し方です。どの言語も、同じ API（数個の関数と、[スキーマ](schema/README.md)で定めた JSON のメッセージ）を通ります。同じ入力から、ビット単位で同じ出力を返すことを、[適合テスト](bindings/conformance/README.md)で確かめます。

| Tier | 言語 | 使い方 |
| --- | --- | --- |
| 1 | Rust | [crates/zumen](crates/zumen/README.md) |
| 1 | TypeScript・JavaScript（ブラウザー・Node.js） | [bindings/js](bindings/js/README.md) |
| 1 | Python | [bindings/python](bindings/python/README.md) |
| 1 | .NET | [bindings/dotnet](bindings/dotnet/README.md) |
| 1 | C・C++ | [bindings/c](bindings/c/README.md) |
| 2 | Java・Kotlin | [bindings/java](bindings/java/README.md) |
| 2 | Swift | [bindings/swift](bindings/swift/README.md) |
| 2 | Go | [bindings/go](bindings/go/README.md) |
| 2 | Dart | [bindings/dart](bindings/dart/README.md) |
| 2 | VBA7（Windows、64 bit） | [Microsoft 365 の Excel での使い方と実機の検証結果](bindings/vba/README.md) |
| 3 | Ruby・PHP・PowerShell | C ABI、ネイティブと WASI の CLI、HTTP の[サンプルを毎晩検証](docs/tier3.md) |

- Tier は、言語ごとの対応の約束です（[対応する環境](docs/support.md)）。下限と、確かめる頻度は [docs/support.md](docs/support.md) にあります。
- CLI の `zumen` は、同じ要求を標準入出力と HTTP で受け、MCP のサーバーにもなります。AI のアプリからも使えます。

## 文書

| 文書 | 中身 |
| --- | --- |
| [docs/formats](docs/formats/README.md) | 形式と権利の一覧（台帳から生成）と、形式ごとの知見 |
| [docs/support.md](docs/support.md) | 対応する環境と、言語の下限 |
| [docs/examples.md](docs/examples.md) | ホストアプリ連携例（Revit・AutoCAD・Excel・Blender・QGIS など）と Jw_cad 外部変形 |
| [docs/release-recipes.md](docs/release-recipes.md) | conda-forge・Pyodide・vcpkg・Conan 向けの配布レシピと検証手順 |
| [docs/v1-readiness.md](docs/v1-readiness.md) | v1.0.0 安定化に向けた技術監査と確認事項 |
| [docs/tier3.md](docs/tier3.md) | 公式のラッパーのない言語から使う手順 |
| [docs/view2d.md](docs/view2d.md) | 2D の表示部品の機能の一覧 |
| [docs/render.md](docs/render.md) | 図面から SVG・PNG を作る API と、Node.js の例 |
| [docs/live.md](docs/live.md) | 対話の編集に向けた文書エンジンの設計と、試作の測定 |
| [schema](schema/README.md) | API の関数とメッセージのスキーマ |
| [catalog](catalog/README.md) | 診断の code と、日本語・英語の文 |
| [コアの設計](docs/architecture.md) | モデルの層、書き出しの経路、決定性、予算 |
| [#1](https://github.com/zumen-jp/zumen/issues/1) | 設計と計画（子 issue に分けている） |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 開発への参加。エージェント向けの規則は [AGENTS.md](AGENTS.md) |
| [docs/style.md](docs/style.md) | 表記と用語の基準 |
| [SECURITY.md](SECURITY.md) | 脆弱性の知らせ方 |

サイトは <https://zumen.dev> で公開しています（元は [site](site/README.md)）。

## ライセンス

次のどちらかを選んで使えます。

- MIT License（[LICENSE-MIT](LICENSE-MIT)）
- Apache License 2.0（[LICENSE-APACHE](LICENSE-APACHE)）

`samples/` の公開サンプルは、[samples/ledger.toml](samples/ledger.toml) に書いたそれぞれのライセンスに従います。

明示しない限り、このリポジトリへの貢献は、Apache License 2.0 の定める「貢献」（Contribution）として、追加の条件なしに上の 2 つのライセンスで提供されたものとします。
