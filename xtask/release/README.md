# 配布物とライセンス・SBOM の検査

`licenses.py` と `sbom.py` は crate・target・feature ごとに依存の本文と CycloneDX SBOM を生成します。`build.py` は依存を埋め込んだバイナリを作り、`package.py` は梱包後のファイルから依存を取り出して照合します。Python 3.11 以降の標準ライブラリを使います。

## リリースの条件と周期

- リリースを止めるのは、[タグの前に利用者に示す一覧](../../fuzz/README.md#初回リリース後の記録先)に載る入力の失敗、公開の試運転の失敗や権利・ライセンスの問題、ID の契約を破る変更です。
- CI と `release.yml` の試運転が通った main のコミットで区切り、そのコミットのタグの push を利用者に頼み、同じ日に push します。依頼・コミットの変更・取り下げはバージョンごとのリリースの issue に記録します。依頼後に見つけた対象の失敗は非公開で扱い、そのリリースを止めずにパッチで直します。
- 0.2.0 のあとは 2 週間ごとに main から出します。非公開で扱う入力の失敗を直したら、周期を待たずにパッチを出します。壊す変更や環境の下限を上げる変更ではマイナー、それ以外はパッチを上げます。タグを打つ対象は、バージョンを更新した main のコミット（PR を使ったときはマージしたコミット）です。
- v0.5.0（v1.0.0 前のベータ版）の配布先・タグを打つコミット・公開状況は [#977](https://github.com/zumen-jp/zumen/issues/977) に記録します。v0.4.0 の実績は [#932](https://github.com/zumen-jp/zumen/issues/932)、v0.3.0 の実績は [#795](https://github.com/zumen-jp/zumen/issues/795) にあります。

## ライセンス本文と SBOM を作る

```bash
cargo install --locked cargo-about@0.9.3 --features cli
cargo install --locked cargo-cyclonedx@0.5.10
python xtask/release/licenses.py --output target/release-licenses
python xtask/release/sbom.py --output target/release-licenses
```

`--cargo-about` で実行ファイルの場所を指定できます。生成した生の JSON は一時ディレクトリだけに置きます。出力には、次のものが入ります。

- `THIRD_PARTY_LICENSES`: 既存の npm と wasm 向けの本文
- `licenses/wasm/abi/`: wasm の ABI 用の本文と、照合用の `license-info.json`
- `licenses/wasm/{drawing,bim,civil,pointcloud,drawing_threads}/`: 分割版の feature ごとの本文と照合用の一覧。`drawing_threads` は、共有メモリとスレッドを使う図面版
- `licenses/native/{rid}/{abi,cli}/`: 5 target の ABI・CLI 用の本文と、照合用の `license-info.json`
- 各組の `cargo.cdx.json`: 梱包する前の SBOM。梱包時に起点へバイナリの SHA-256 を入れます。

cargo-about の警告、SPDX の定型の文への置換、本文に第三者の crate が載っていないときは止まります。crate の更新後に止まったら、`about.toml` の clarify と、更新先の本文を確認してください。分割版は `--no-default-features` と対象の feature を使います。SBOM の生成とビルドは、Rust の配布対象の入力をコミットした作業ディレクトリで行います。

## ネイティブのライブラリ・CLI・wheel を作る

次は Windows x64 の例です。ほかの組は [targets.json](targets.json) の `rid` と `target` を使います。

```bash
cargo install --locked cargo-auditable@0.7.8 rust-audit-info@0.5.4
python xtask/release/build.py --rid win-x64 --out target/release-built/win-x64
python xtask/release/package.py native --rid win-x64 --built target/release-built/win-x64 --licenses target/release-licenses --out target/release-packages
```

`out` の下に、ライセンス本文と SBOM を添えた `native/{rid}/`、CLI の zip か tar.gz、C・C++ 向けの `zumen-c-<バージョン>-{rid}` アーカイブ、`wheels/*.whl` ができます。依存の区分や辺、ビルド時の記録、梱包後のバイナリや本文が違えば止まります。wheel は `.dist-info/sboms/` と `RECORD`、`License-File` も確かめます。

C・C++ のアーカイブ（`c_package.py`）には、`bindings/c/include/` のヘッダー、`ZumenConfig.cmake`・`ZumenConfigVersion.cmake`・`zumen.pc`、共有ライブラリ（Windows は `bin/zumen_abi1.dll` に加えて `lib/zumen_abi1.dll.lib` と `lib/zumen_abi1.def`）、ライセンス本文と SBOM を同梱します。外部 CMake プロジェクト（`bindings/c/tests/cmake`）での C11・C++17 リンクと実行は次で確かめます。

```bash
python xtask/release/c_package.py verify-cmake target/release-packages/zumen-c-<バージョン>-<rid>.tar.gz
```

`win-x64` では [VBA 用](../../bindings/vba/README.md)の `zumen-vba-<版>-win-x64.zip` も作ります。VBE に取り込む 6 ファイルを ASCII・CRLF で収録し、同じビルドの DLL、ABI 用のライセンス本文・SBOM、導入手順を同梱します。ZIP を読み戻して中身と DLL の依存情報を照合します。タグ公開時はこの ZIP も GitHub Release の添付に含まれます。

### GNU Linux の下限を確かめる

Linux の x64 と arm64 は、[対応するプラットフォーム](../../docs/support.md#プラットフォーム)に従い glibc 2.34 で作ります。`targets.json` は、[PyPA の manylinux_2_34](https://github.com/pypa/manylinux#manylinux_2_34-almalinux-9-based) の公式イメージを digest で固定します。Linux のビルドだけをコンテナーに置き、x64 と arm64 はそれぞれのアーキテクチャの runner で動かします。`build.py` は実環境の glibc とアーキテクチャも確認するので、通常の Ubuntu 上でそのまま配布用の GNU Linux バイナリを作ることはできません。

manylinux と、Rust を入れる [dtolnay/rust-toolchain](https://github.com/dtolnay/rust-toolchain/tree/d915a31d3cb64096b97269d1c7dd6373c82e7d31) は MIT のビルドツールとして使います。Rust のバージョンは `rust-toolchain.toml` から読みます。コンテナーとその GCC などのソース・イメージは成果物に同梱せず、実行時の依存は追加しません。ELF の検査は Python の標準ライブラリだけで行います。

コンテナーでは、checkout の一時 HOME にある Git の許可に依存せず、CI の workspace の正確なパスだけを `safe.directory` に指定します。設定は `GIT_CONFIG_COUNT` の command scope でこの job に渡し、既存の項目も保ちます。個人のグローバル設定は変更せず、`*` や親フォルダー全体は指定しません。ビルドの前に、同じ Git でリポジトリの場所と状態を読めることを確かめます。

`linux_abi.py` は ELF64 のアーキテクチャ、GNU のバージョン要求、wheel のタグを確かめます。ELF のバージョン要求が壊れている場合と、glibc 2.34 を超える要求がある場合は拒みます。`build.py` のコピー前、ネイティブ・CLI・wheel・NuGet の梱包で同じ検査を使います。単独でも、バイナリを実行せずに確認できます。

```bash
python xtask/release/linux_abi.py --rid linux-x64 built/libzumen_abi1.so built/zumen
```

`package-check.yml` と `release.yml` の Linux のビルドは、梱包後に同じコンテナー内で次を実行します。

```bash
python xtask/release/check_linux_runtime.py --rid linux-x64 --built built --packages out
```

- 梱包対象の共有ライブラリを、Python 3.12・3.14 のソースのラッパーから開き、既存の適合テストのハッシュと比べる。
- wheel を通信なしで一時フォルダーへインストールし、wheel 自体の import と同梱ライブラリの読み込みを確かめる。
- `ZUMEN_CONFORMANCE_CLI` に梱包対象の CLI を指定し、既存の stdio・HTTP・process・MCP の適合テストを流す。テストで作る別の CLI に置き換えて確かめたことにはしない。
- .NET 10 のソースのラッパーから、梱包対象の共有ライブラリの適合テストを流す。.NET の実行だけに使う ICU・Kerberos のライブラリはコンテナーに入れ、配布物には加えない。

コンテナーで実際の glibc 2.34 を使いますが、カーネルは runner と共有するので、古いカーネルの下限で動かしたことにはなりません。静的な検査の通過と、x64・arm64 の実行結果は分けて記録します。公開済み v0.3.0 は引き上げ前の glibc 2.28 で公開された記録です（[#789](https://github.com/zumen-jp/zumen/issues/789)）。

ELF の参照先は [gABI のヘッダーと節](https://gabi.xinuos.com/elf/02-eheader.html)、[LSB の Symbol Versioning](https://refspecs.linuxfoundation.org/LSB_3.1.1/LSB-Core-generic/LSB-Core-generic/symversion.html)、[GNU ld のバージョンの照合](https://sourceware.org/binutils/docs/ld/VERSION.html)です。wheel の下限の意味は [Python Packaging の manylinux](https://packaging.python.org/en/latest/specifications/platform-compatibility-tags/#manylinux) に従います。

## wasm と npm のパッケージを作る

```bash
python xtask/release/build.py --rid wasm --out target/release-built/wasm
python xtask/release/package.py wasm --built target/release-built/wasm --licenses target/release-licenses --out target/release-licenses
python xtask/release/package.py npm --artifacts target/release-licenses --out target/release-packages
```

全体版と 4 つの分割版の wasm に、それぞれ同じ名前で対応する SBOM を `*-wasm-sboms.tar.gz` と `@zumen-jp/zumen` の `sboms/` に入れます。tgz の中の wasm からも埋込情報を読み取ります。あわせて表示部品と React フック（`@zumen-jp/view2d`・`@zumen-jp/view3d`・`@zumen-jp/react`）も、ライセンス本文を添えて同じ版数の `.tgz` に包み、収録ファイル・メタデータ・peer dependency のみを確かめます（[#909](https://github.com/zumen-jp/zumen/issues/909)）。

## Go の鏡に配るファイルを作る

`python xtask/release/go_module.py --artifacts artifacts --out out` に、同じコミットで作った wasm・ライセンス・SBOM を渡します。全形式の wasm、ソース、`go.mod` と `go.sum`、ライセンス本文と SBOM を `zumen-go-<版>.tar.gz` にまとめ、展開したモジュールを共通の適合テストにかけます。

初回は GitHub Release のアーカイブのビルド証明を `gh attestation verify <ファイル> --repo zumen-jp/zumen` で確かめ、配布用のリポジトリ `zumen-jp/zumen-go` のルートに展開します。展開したファイルをコミットしてコアと同じ版のタグを付けたら、空の利用側のモジュールで `go get zumen.dev/go@v<版>` が成功することを確かめます。

## npm の公開を再試行する

公開済みの Release のパッケージを検証し、npm だけに公開する経路です。ワークフローの差分、`release` 環境に `main` ブランチの許可を足す設定変更、手動公開の例外と実際の公開について、利用者の承認を受けてから使います。設定の追加では、既存のタグの許可・承認者・ほかの保護の規則を維持します。

```bash
gh workflow run release.yml --ref main -f npm_retry_tag=v0.4.0
```

このコマンドは `@zumen-jp/view2d`、`@zumen-jp/view3d`、`@zumen-jp/react` の順で 0.4.0 を公開します。各パッケージに npm の trusted publisher を設定します。GitHub の所有者は `zumen-jp`、リポジトリは `zumen`、ワークフローは `release.yml`、環境は `release` です。

検査では元のタグのコミット、Release の状態、配布物の SHA-256、パッケージの名前・バージョン・リポジトリ、元の GitHub attestation を確かめます。npm で同じ版の名前・バージョン・リポジトリと tarball の SHA-512 が一致すれば、そのパッケージの公開は済んでいます。不一致や通信エラーでは公開前に止まります。途中で公開が止まった場合も、同じコマンドで残りを公開できます。未公開のパッケージがあれば `release` 環境でもう一度照合し、元の tarball を使って公開します。

`npm_retry_tag=v0.2.0` の対象は `@zumen-jp/zumen@0.2.0` です。この版が公開済みなら再試行を断ります。

npm の provenance は、再試行した main のワークフローとコミットを参照します。元のタグの配布物と同じことは、固定した digest と元の GitHub attestation の検証で、別に確かめます。

`npm_retry_tag` を空にした手動実行は、公開せずにビルドと `cargo publish --dry-run` までを確かめます。手動でタグを指定した場合も、公開しません。通常の公開は、これまでどおり `v*` のタグの push で行います。

## SwiftPM の配布物を作る

macOS の Xcode と Rust の `aarch64-apple-darwin`・`aarch64-apple-ios`・`aarch64-apple-ios-sim` が必要です。`rustup component add llvm-tools-preview` で同じ toolchain の `llvm-ar` を用意します。独立したライセンスの工程で作った `licenses/swift/<対象>/` を使います。

```bash
python xtask/release/swift_package.py --licenses target/release-licenses --out target/release-packages
```

XCFramework の ZIP は 3 つの静的ライブラリとヘッダー、対象別の第三者のライセンス・SBOM、リポジトリのライセンスを収めます。各アーカイブのコンパイル記録と Cargo の依存の辺を SBOM に照合します。固定版の cargo-auditable が同じコンパイルで作る依存情報のオブジェクトを静的ライブラリに加え、XCFramework のアーカイブから読み戻して依存の区分と辺を照合します。SBOM の SHA-256 はそのアーカイブ全体の値です。

`zumen-swift-<版>-source.tar.gz` は鏡に置く Swift ソースと `Package.swift` を収めます。マニフェストは同じ版の GitHub Release の ZIP と、そのバイト列から SwiftPM が計算したチェックサムを参照します。試運転ではマニフェストを検査し、コピーで ZIP の展開先を指定して SwiftPM のビルドを行い、macOS・iOS シミュレーターで適合検査を行います。

## Swift・Go・Homebrew tap の鏡に出す

初回は手動でも進められます。元のリポジトリの GitHub Release から対象のアーカイブを取り、`gh attestation verify <ファイル> --repo zumen-jp/zumen --signer-workflow zumen-jp/zumen/.github/workflows/release.yml --source-ref refs/tags/v<版> --source-digest <タグのコミット>` で照合します。Go はアーカイブの中身、Swift は `zumen-swift-<版>-source/` の中身、Homebrew tap は `Formula/zumen.rb` をそれぞれの公開鏡のルートに置き、コミットと同じ版のタグを送ります。Swift と Homebrew のバイナリは元の GitHub Release が配ります。

タグ公開で自動化するときは、本人がリポジトリ変数 `PUBLISH_MIRRORS` に `go`、`swift`、`homebrew`、`both`（`go,swift`）、`all`（`go,swift,homebrew`）、またはカンマ区切りの組み合わせ（例: `go,homebrew`）を設定します。未設定の間は手動経路を使えます。GitHub の `release` 環境の secret `MIRROR_PUBLISH_TOKEN` には、配布先の公開リポジトリ `zumen-jp/zumen-go`・`zumen-jp/zumen-swift`・`zumen-jp/homebrew-tap` のうち使うものだけに Contents の読み書きを許した fine-grained personal access token を登録します。トークンを使うのは計画済みの Git push のステップだけです。

公開ジョブは同じ Actions 実行が検査したアーカイブを使います。初回は空の鏡に `main` を作り、既定のブランチがあればその履歴を引き継ぎます。前の版で配ったファイルを元の Release の証明と照らし（`v0.4.0` の Homebrew tap のように専用アーカイブ導入前の版は証明済みの CLI アーカイブ 3 本から `Formula/zumen.rb` を復元して照合します）、新版で外したものを除きます。鏡に加えた運用ファイル（`README.md` やライセンス本文など）は保ち、配布対象への手元の変更や既存タグとの食い違いは停止して報告します。ブランチとタグは一度の atomic push で送ります。同じ中身を手動でタグ付けした場合や片方の公開後に再実行した場合は、そのタグを照合して完了します。

## NuGet を作る

5 target の `native/{rid}/` と、生成した `licenses/` を同じディレクトリに集め、.NET 10 SDK で実行します。

```bash
python xtask/release/package.py nuget --artifacts artifacts --out target/release-packages
```

元の C# プロジェクトは変更せず、一時ディレクトリに写して包みます。パッケージの 5 target の本文とライブラリ、リポジトリ自身の本文、アセンブリとメタデータを確かめます。

## CLI コンテナーを作る

`bindings/cli/Containerfile` は、非 root（`USER 65532:65532`）の最小イメージ（`gcr.io/distroless/cc-debian13:nonroot` を digest で固定）の上で `zumen serve --http --listen 0.0.0.0:24180` を動かします。`manylinux_2_34` でビルド・SBOM 照合した Linux 版 CLI（`linux-x64`・`linux-arm64`）とライセンス本文・CycloneDX SBOM を、そのままコンテナーへ収めます。

```bash
python xtask/release/container.py lint
python xtask/release/container.py stage --artifacts target/release-packages --out target/container-context
docker buildx build --platform linux/amd64,linux/arm64 \
  -f target/container-context/Containerfile target/container-context
python xtask/release/container.py verify-image ghcr.io/zumen-jp/zumen:local
```

`verify-image` は非 root の数値 UID・GID であること、`--read-only`・`--cap-drop=ALL` で起動すること、HTTP JSON-RPC のセッション作成・図面読み込み・シーン取得とブラウザー由来 `Origin` の拒否を確認します。`release.yml` の `container` ジョブは試運転・タグ公開の両方で `linux/amd64` の実実行・適合テストと `linux/amd64,linux/arm64` の OCI 組み立てを検証し、タグ公開時の `ghcr` ジョブ（`release` 環境・`GITHUB_TOKEN` の `packages: write`）が `ghcr.io/zumen-jp/zumen` へマルチアーキテクチャイメージ（`:<版>`・`:v<版>`、安定版では `:<major>.<minor>` と `:latest`）を公開し、`actions/attest-build-provenance` でビルド証明を付与します。

## Homebrew Formula と winget マニフェストを作る

GitHub Release の CLI アーカイブ（または SHA-256 の JSON）から、Homebrew tap（[`zumen-jp/homebrew-tap`](https://github.com/zumen-jp/homebrew-tap) の `Formula/zumen.rb`）と winget（`manifests/z/zumen-jp/zumen/<バージョン>/`、スキーマ `1.28.0`）の定義を決定的に生成し、構文とハッシュを照合します。

```bash
python xtask/release/homebrew.py generate --tag v<バージョン> --assets target/release-packages --out target/homebrew-tap
python xtask/release/homebrew.py package --tag v<バージョン> --assets target/release-packages --out target/release-packages
python xtask/release/homebrew.py verify target/homebrew-tap/Formula/zumen.rb --tag v<バージョン>

python xtask/release/winget.py generate --tag v<バージョン> --assets target/release-packages --out target/winget-pkgs
python xtask/release/winget.py package --tag v<バージョン> --assets target/release-packages --out target/release-packages
python xtask/release/winget.py verify target/winget-pkgs/manifests/z/zumen-jp/zumen/<バージョン> --tag v<バージョン>
```

Homebrew は macOS arm64・Linux x64・Linux arm64 の 3 対象、winget は Windows x64・ARM64 の 2 対象（`InstallerType: zip`・`NestedInstallerType: portable`・下限 `10.0.20348.0`）を生成します。`release.yml` と `package-check.yml` では `zumen-homebrew-<バージョン>.tar.gz` と `zumen-winget-<バージョン>.tar.gz` を生成・検証し、タグ公開時は GitHub Release に添付します。Homebrew tap は `zumen-jp/homebrew-tap`（v0.4.0 反映済み）へ `mirrors` ジョブから反映できます。winget は `winget validate --manifest` で確認したうえで `microsoft/winget-pkgs` へ提出します。

## Android AAR を作る

Android 12（API 31）向けの 2 ABI（`arm64-v8a`・`x86_64`）の `libzumen_abi1.so` と `classes.jar`、`bindings/java/android/AndroidManifest.xml`・`consumer-rules.pro`、ライセンス本文・CycloneDX SBOM を `zumen-android-<バージョン>.aar`（および対応する `.pom`）にまとめます。`release.yml` の `android` ジョブで毎回ビルド・検証し、タグ公開時は GitHub Release に添付してビルド証明を付与します。

```bash
python xtask/release/licenses.py --output target/release-licenses --android
python xtask/release/sbom.py --output target/release-licenses --android
python xtask/release/android_aar.py package \
  --classes-jar target/zumen-classes.jar \
  --jni target/android-jni \
  --licenses target/release-licenses \
  --out target/release-packages
python xtask/release/android_aar.py verify target/release-packages/zumen-android-<バージョン>.aar
```

`verify` は ELF64 のアーキテクチャ一致と GLIBC 非混入、`AndroidManifest.xml` の `minSdkVersion="31"`、`classes.jar` のクラス集合、ライセンス本文と SBOM のハッシュ・依存グラフを照合します。エミュレーターでの実機検証は `sh bindings/java/android/run-aar.sh <AAR>` を使います。

## conda-forge・Pyodide・vcpkg・Conan の配布レシピを作る

科学計算・GIS・ブラウザー内 Python・C++ のエコシステム向けレシピは、それぞれの生成・検証スクリプトで決定的に作り、代表操作（`capabilities` と `scene.json`）の SHA-256 ハッシュ照合まで確かめます。自前チャネル・overlay port・自前レジストリの運用と上流提出の詳細は [配布レシピの手順](../../docs/release-recipes.md)にあります。

```bash
# conda-forge（既定は rattler-build 形式 recipe.yaml。--format all で meta.yaml も出力）
python xtask/release/conda_forge.py generate --tag v<バージョン> --source-sha256 <SHA-256> --out target/conda-forge
python xtask/release/conda_forge.py verify target/conda-forge/recipes/zumen --tag v<バージョン>
python xtask/release/conda_forge.py verify-local target/conda-forge/recipes/zumen --prebuilt-library <共有ライブラリ> --conformance

# Pyodide（純 Python wheel zumen_pyodide と @zumen-jp/zumen wasm 橋渡し検証）
python xtask/release/pyodide.py build-wheel --out target/pyodide-wheels
python xtask/release/pyodide.py verify-wheel target/pyodide-wheels/zumen_pyodide-<バージョン>-py3-none-any.whl
python xtask/release/pyodide.py verify-wasm target/wasm32-unknown-unknown/release/zumen_abi1.wasm

# vcpkg（ZumenConfig.cmake と整合する port。--git-tree で自前レジストリの versions/ も生成）
python xtask/release/vcpkg.py generate --tag v<バージョン> --source-sha512 <SHA-512> --out target/vcpkg-registry
python xtask/release/vcpkg.py verify target/vcpkg-registry/ports/zumen --tag v<バージョン>
python xtask/release/vcpkg.py verify-cmake target/vcpkg-registry/ports/zumen --rid <rid> --library <共有ライブラリ> [--implib <implib>]

# Conan 2.x（conanfile.py・conandata.yml・config.yml・test_package/）
python xtask/release/conan.py generate --tag v<バージョン> --source-sha256 <SHA-256> --out target/conan-recipes
python xtask/release/conan.py verify target/conan-recipes/recipes/zumen --tag v<バージョン>
python xtask/release/conan.py verify-cmake target/conan-recipes/recipes/zumen --rid <rid> --library <共有ライブラリ> [--implib <implib>]
```

`release.yml` と `package-check.yml` では `zumen_pyodide-<バージョン>-py3-none-any.whl` の生成と実 wasm 橋渡し検証を行い、タグ公開時は GitHub Release へ添付します。上流リポジトリ（`conda-forge/staged-recipes`・`microsoft/vcpkg`・`conan-io/conan-center-index`）への PR 提出と外部レジストリ・チャネル公開（PyPI への `zumen-pyodide` 公開を含む）は、[利用者に頼むこと](../../docs/work.md#利用者に頼むこと)に従い利用者の確認を経て実施します。

## Windows（Authenticode）と macOS（Developer ID・公証）のコード署名と検証

Windows の全 `.exe`・`.dll`（CLI・C ABI・Python wheel・NuGet・VBA ZIP 内を含む）への Authenticode 署名（RFC 3161 時刻印付き）と、macOS の `zumen` CLI・`.dylib` への Developer ID 署名（Hardened Runtime・時刻印付き）および Apple 公証を、`xtask/release/sign_binaries.py` で実行・検証します（[#957](https://github.com/zumen-jp/zumen/issues/957)）。

- 証明書パスワード・App Store Connect API 鍵 ID・Issuer ID・Apple ID パスワードなどの秘密値は環境変数または鍵ファイルから読み込み、標準出力・標準エラー・例外メッセージへ出力しません。
- 署名対象が 0 件の場合、アーカイブ内に未署名バイナリが残っている場合（`--repack` なし）、時刻印がない場合、ad-hoc 署名や Hardened Runtime 欠落がある場合はすべて失敗で停止します。
- `.github/workflows/release.yml` への署名・公証ジョブと `release` 環境の secrets 追加は、利用者が証明書・署名手段（Azure Artifact Signing・OV 証明書・SignPath Foundation・Apple Developer Program）を用意し、[利用者に頼むこと](../../docs/work.md#利用者に頼むこと)に従ってワークフロー変更の承認を得た後に反映します。

### 署名対象の棚卸し（直接バイナリ・アーカイブ内バイナリ）

対象ディレクトリ配下の直接バイナリおよびアーカイブ（`.whl`・`.nupkg`・`.zip`・`.tar.gz`）に収められた全バイナリを決定的な順序で列挙し、取りこぼしがないことを JSON マニフェストで確認します。

```bash
python xtask/release/sign_binaries.py inventory --root target/release-packages --platform windows
python xtask/release/sign_binaries.py inventory --root target/release-packages --platform macos
```

### Windows（Authenticode・RFC 3161 時刻印）

`sign-windows` は `signtool sign /v /fd SHA256 /tr <TSA URL> /td SHA256` を呼び出し、署名直後に `signtool verify /pa /v` で署名と時刻印の両方を確かめます。Azure Artifact Signing（Trusted Signing の `dlib` と `metadata.json`）・PFX ファイル（パスワードは環境変数 `WINDOWS_SIGN_PFX_PASSWORD`）・証明書ストアのサムプリント（`--thumbprint`）の 3 方式に対応します。

```powershell
# Azure Artifact Signing（梱包前の直接バイナリへ署名する場合）
python xtask/release/sign_binaries.py sign-windows `
  --root target/release-built/win-x64 `
  --dlib path/to/Azure.CodeSigning.Dlib.dll `
  --dmdf path/to/metadata.json `
  --timestamp-url http://timestamp.acs.microsoft.com

# 梱包後アーカイブ（wheel・CLI ZIP・C/C++ ZIP・VBA ZIP・NuGet）内のバイナリを署名して再梱包する場合
# （対応する .cdx.json の SHA-256 と wheel の RECORD を更新し、NuGet は .signature.p7s 付与前に実行する）
python xtask/release/sign_binaries.py sign-windows `
  --root target/release-packages `
  --pfx path/to/signing.pfx `
  --timestamp-url https://timestamp.digicert.com `
  --repack

# 配布物全体の検証（直接バイナリおよびアーカイブ内の全 .exe・.dll を検査）
python xtask/release/sign_binaries.py verify-windows --root target/release-packages
```

利用者が入手した Windows バイナリを単体で検証する場合は、`signtool verify /pa /v <対象ファイル>` または PowerShell の `Get-AuthenticodeSignature <対象ファイル>` で `Status: Valid` と時刻印を確認できます。

### macOS（Developer ID Application・Hardened Runtime・Apple 公証）

`sign-macos` は `codesign --force --options runtime --timestamp --sign <ID>` を実行し、直後に `codesign --verify --deep --strict --verbose=2` と `codesign --display --verbose=4` で Developer ID 署名・Hardened Runtime（`runtime` フラグ）・Apple セキュア時刻印を確認します。`notary-macos` は署名済みバイナリを一時 ZIP へまとめて `xcrun notarytool submit --wait --output-format json` へ送信し、`status == "Accepted"` を確認して公証レシート JSON を保存します（`.app`・`.dmg`・`.pkg` に限り `--staple` で `xcrun stapler staple` と `validate` を行えます。単体の Mach-O CLI と `.dylib` は公証レシートと `spctl` で照合します）。

```bash
# Developer ID 署名（署名 ID は --identity または環境変数 APPLE_DEVELOPER_ID_APPLICATION）
python xtask/release/sign_binaries.py sign-macos \
  --root target/release-packages \
  --identity "Developer ID Application: <発行先>" \
  --repack

# Apple 公証（App Store Connect API 鍵の場合: APPLE_NOTARY_KEY_ID・APPLE_NOTARY_ISSUER_ID を環境変数で渡す）
python xtask/release/sign_binaries.py notary-macos \
  --root target/release-packages \
  --key path/to/AuthKey.p8 \
  --receipt-out target/notary-receipt.json

# 署名・Hardened Runtime・時刻印・公証レシート・spctl の一括検証
python xtask/release/sign_binaries.py verify-macos \
  --root target/release-packages \
  --spctl-assess \
  --notary-receipt target/notary-receipt.json
```

利用者が入手した macOS バイナリを単体で検証する場合は、`codesign --verify --deep --strict --verbose=2 <対象ファイル>`、`codesign --display --verbose=4 <対象ファイル>`、および CLI 実行ファイルに対する `spctl --assess --type execute --verbose=4 zumen` で確認できます。

## 子プロセス用軽量 CLI の扱い

`bindings/cli/Cargo.toml` では `default = ["http", "mcp"]` を定義し、`cargo build --release -p zumen-cli --no-default-features` で HTTP と MCP を外した `serve --stdio` 中心の軽量 CLI を作れます。公式の GitHub Release では引き続き 1 本の標準 CLI（`http`・`mcp` を含む）を配布し、別バイナリ配布を増やす必要がある場合は利用者の判断で確認します。

## 公開せずに検査する

```bash
python -m unittest discover -s xtask/release -p 'test_*.py'
python xtask/release/check_cargo_scope.py
```

このテストは、一時ディレクトリで合成のバイナリを包み、対象・crate の取り違え、本文の変化や抜け、`RECORD` の抜けを拒むことを確かめます。

`check_cargo_scope.py` は、上記の固定版のツールを使い、別の member だけが optional な依存を要求する小さな workspace を実際にビルドします。SBOM と埋込情報が同じ余分な crate を返した場合と、部品の数が合って辺だけが余った場合を検出します。該当する feature を有効にしたビルドは通ります。

[package-check.yml](../../.github/workflows/package-check.yml) は、関連する PR でリリースと同じ関数を使い、5 target のネイティブのライブラリ・CLI・wheel・NuGet と、5 組の wasm・npm を実物で検査します。ドラフトはレビュー可能にしたときに検査します。cargo-about と cargo-cyclonedx はバイナリを作る job と分けます。
