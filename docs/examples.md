# ホストアプリ連携例と Jw_cad 外部変形

公開済みのパッケージ（v0.4.0 以降の `@zumen-jp/*`・PyPI の `zumen`・NuGet の `Zumen`・VBA7 用 ZIP・CLI `zumen`）だけを使って、CAD・BIM・GIS・表計算・Web などのホストアプリから zumen を安全に呼び出す手順と連携例をまとめています。

- 商用のホストアプリ SDK や製品付属ファイルは写さず、同梱しません。
- どの例も、受け取った図面をそのまま信用せず、`budget`（処理量の上限）と `time_limit_ms`（時間の上限）を明示して呼びます。

## なぜ `process` 形態を基本にするか

ホストアプリ（Revit・AutoCAD・Excel・Blender・QGIS・SketchUp・Unity など）の中で受け取ったファイルを読むときは、本体とプロセスを分ける **`process` 形態**を基本にします（[決定 0013](https://github.com/zumen-jp/zumen/blob/86192aa34daad415a33dc07f92969aef9a3a1c5e/docs/decisions/0013-boundary-in-four-forms.md)）。

1. **ホスト本体の保護**: 巨大な図面や壊れた入力で子プロセスがメモリ不足や異常終了を起こしても、作業中のモデルやブックを失いません。
2. **OS レベルの上限と中断**: C ABI の `engine: "process"` では子プロセスに 8 GiB のメモリ上限（Windows・Linux）を付け、時間の上限を超えた場合は子プロセスごと止められます。
3. **古い実行環境や 32 bit ホストへの対応**: .NET Framework 4.8（Revit・AutoCAD 2024 以前）、Python 3.9（Rhino 8・Dynamo 3.x）、32 bit の Excel でも、同じ PC の 64 bit の `zumen serve --stdio`（または `zumen serve --http`）を別プロセスとして呼べます（[対応する環境](support.md#ホストアプリ)）。

実行の形態は、次の 2 つのどちらかで使います。

- **ラッパー経由の `engine: "process"`**: Python（PyPI `zumen`）・.NET（NuGet `Zumen`）・VBA7（`zumen-vba-*-win-x64.zip`）では、セッション設定に `{"v": 1, "engine": "process", "process_path": "<zumen のパス>"}` を渡すだけで、C ABI ライブラリが `zumen serve --stdio` を子プロセス起動します。Node.js では `@zumen-jp/zumen/node` の `openProcess` を使います。
- **直接 `zumen serve --stdio` を起動**: 追加パッケージを入れられない環境、古い Python・.NET Framework・Ruby（SketchUp）・Unity では、標準ライブラリだけで `zumen serve --stdio` を起動し、1 行 1 メッセージの JSON-RPC 2.0 で通信します（[CLI と MCP のサーバー](../bindings/cli/README.md#標準入出力の-json-rpc)）。

## ホスト別の連携例一覧

各フォルダーの `README.md` に、公開パッケージの導入・実行コマンド・期待値の確認手順を置いています。

| 対象ホスト | 言語・公開パッケージ | 基本の実行形態 | 例と手順 | 検証方法 |
| --- | --- | --- | --- | --- |
| Python（汎用・Dynamo 4.x・pyRevit 7・ArcGIS Pro） | Python 3.12 以降（PyPI `zumen` + `zumen` CLI）。3.9 以降は CLI のみ | `engine: "process"`・`zumen serve --stdio` | [examples/hosts/python](../examples/hosts/python/README.md) | 自動テストで両経路を実実行 |
| .NET 共通基盤（旧版 .NET Framework を含む） | .NET 8・.NET 10（`zumen` CLI のみ） | `zumen serve --stdio` | [examples/hosts/dotnet-process](../examples/hosts/dotnet-process/README.md) | `dotnet run` で DXF・IFC を実実行 |
| Revit（2025〜2027） | .NET 8・.NET 10（NuGet `Zumen` + `zumen.exe`） | `engine: "process"` | [examples/hosts/revit](../examples/hosts/revit/README.md) | サービス層のビルド・DXF・IFC 実実行（Revit 実機は利用者確認） |
| AutoCAD・Civil 3D（2025〜2027・AutoLISP） | .NET 8・.NET 10（NuGet `Zumen` + `zumen.exe`）・AutoLISP（`zumen.exe` + `jq.exe`） | `engine: "process"`・CLI サブコマンド | [examples/hosts/autocad](../examples/hosts/autocad/README.md) | .NET ビルド・プロファイルチェック・JWW→DXF 変換実実行、AutoCAD 2027 Core Console で `zumen_check.lsp` の照会・空白入りパス・JWW→DXF 変換・`AUDIT _N`（誤り 0）を実機検証済み（[verify.py](../examples/hosts/autocad/verify.py)・[docs/tier3.md](tier3.md#autolisp)） |
| Rhino・Grasshopper | Python 3（CPython 3.9 以降、`zumen` CLI）・.NET 8（NuGet `Zumen` + `zumen` CLI） | `zumen serve --stdio`・`engine: "process"` | [examples/hosts/rhino-grasshopper](../examples/hosts/rhino-grasshopper/README.md) | Python・.NET の両方を実実行（Rhino 実機は利用者確認） |
| Excel（Microsoft 365・Office LTSC 2024） | VBA7 64 bit（`zumen-vba-*-win-x64.zip` + `zumen.exe`）・.NET 64 bit（NuGet `Zumen` + `zumen.exe`） | `engine: "process"`（32 bit は `serve --http`・PowerShell） | [examples/hosts/excel](../examples/hosts/excel/README.md) | VBA ASCII・`engine: "process"` 契約検証・.NET TSV 出力実実行（64 bit Excel 実機の適合手順は [bindings/vba/README.md](../bindings/vba/README.md#実機の検証結果) で検証済み） |
| Blender（5.1 以降） | Python 3.13（`zumen` CLI・任意で PyPI `zumen`） | `zumen serve --stdio` | [examples/hosts/blender](../examples/hosts/blender/README.md) | Blender 5.1.2・5.2.3 LTS のヘッドレス実行で DXF（38 頂点・36 辺）と JWW（57 頂点・53 辺）の `bpy.data.meshes` 生成・座標・`budget`・エラー処理を実機検証済み（[verify.py](../examples/hosts/blender/verify.py)） |
| QGIS（3.44 LTR 以降） | Python 3.12（`zumen` CLI・任意で PyPI `zumen`） | `zumen serve --stdio` | [examples/hosts/qgis](../examples/hosts/qgis/README.md) | 合成 SIMA の GeoJSON 変換を実実行（QGIS 実機は利用者確認） |
| SketchUp（2024 以降） | Ruby 3.2（Tier 3、標準ライブラリ `open3` + `zumen` CLI） | `zumen serve --stdio` | [examples/hosts/sketchup](../examples/hosts/sketchup/README.md) | Ruby 3.2 単体実行で期待値照合（SketchUp 実機は利用者確認） |
| Unity（6 LTS） | .NET Standard 2.1 / .NET 64 bit（`zumen` CLI） | `zumen serve --stdio`（モバイルはネイティブ C ABI） | [examples/hosts/unity](../examples/hosts/unity/README.md) | C# ビルド・実実行で 2D シーン（`ZMSC`）取得を照合（Unity 実機は利用者確認） |
| Web（Vite・Next.js） | TypeScript・JavaScript（`@zumen-jp/zumen`・`@zumen-jp/view2d`・`@zumen-jp/react`） | ブラウザーは `wasm`、Next.js サーバーは `openProcess` または `loadBundled` | [examples/hosts/web](../examples/hosts/web/README.md) | Node.js 24 で構文検査と `openProcess` 実実行（Vite・Next.js の実バンドル検査は [bindings/js/README.md](../bindings/js/README.md#テスト)） |
| Jw_cad 外部変形 | Windows バッチ（`.bat`）・PowerShell + `zumen.exe` | `JWC_TEMP.TXT`（CP932・CRLF）経由の `zumen serve --stdio` | [examples/jwcad-ext](../examples/jwcad-ext/README.md) | 合成 CP932 入力・公開 JWW / DXF の自動テスト（Jw_cad 実機は利用者確認） |

## 共通の期待値と自動検証の実行

図面を開く最小の期待値は、公開サンプル [samples/dwg/zumen-layout-r2000_ascii.dxf](../samples/dwg/zumen-layout-r2000_ascii.dxf) に対する [examples/tier3/expected.txt](../examples/tier3/expected.txt)（`format dxf`・`entities 2`）を基準にします。

手元のソースから CLI と C ABI ライブラリをビルドし、すべての実行可能な連携例と Jw_cad 外部変形を一括で検証できます。

```powershell
cargo build -p zumen-cli -p zumen-abi --locked
python examples/hosts/test_hosts.py target/debug/zumen.exe target/debug/zumen_abi1.dll
python examples/jwcad-ext/test_jwcad_ext.py target/debug/zumen.exe
```

Linux・macOS では `target/debug/zumen` と `target/debug/libzumen_abi1.so`（macOS は `.dylib`）を指定します。各ツールの導入状況に応じて、構文チェック（Python・Node.js・PowerShell・AutoLISP・VBA・Ruby）と実実行による期待値を照合します。Windows で AutoCAD 2027 Core Console が使える環境では、`python examples/hosts/autocad/verify.py target/debug/zumen.exe "C:\Program Files\Autodesk\AutoCAD 2027\accoreconsole.exe"` で AutoLISP 連携例の実機検証（照会・JWW→DXF 変換・変換後 DXF の `AUDIT _N`）も実行できます（#960、詳細は [examples/hosts/autocad/README.md](../examples/hosts/autocad/README.md#autolisp-での導入と実機検証)）。Blender 5.1 以降がある環境では、`python examples/hosts/blender/verify.py target/debug/zumen.exe "<blender 実行ファイル>"` でヘッドレス Blender（`--background --factory-startup`）による DXF・JWW のメッシュ生成と `budget`・エラー処理を実機検証できます（Blender 5.1.2・5.2.3 LTS で検証済み、詳細は [examples/hosts/blender/README.md](../examples/hosts/blender/README.md#ヘッドレス実機検証)）。

## Jw_cad 外部変形（`JWC_TEMP.TXT`）の設計と手順

Jw_cad 外部変形は、バッチファイル先頭の `REM #jww`・`REM #cd`・`REM #h1`・`REM #1-`・`REM #e` に従い、作業フォルダーの `JWC_TEMP.TXT`（Shift_JIS・CP932・CRLF）を通じて図形と座標を受け渡します。

[examples/jwcad-ext](../examples/jwcad-ext/README.md) では、次の 2 つの運用を補助スクリプト [jwcad-zumen.ps1](../examples/jwcad-ext/jwcad-zumen.ps1) とバッチファイルで提供しています。

1. **選択図形の DXF 変換と要約注記（`selection-to-dxf`）**: `JWC_TEMP.TXT` の座標・線分・円・円弧・点・横文字（`ch`）・コメント行（`#`）を読み込み、`zumen serve --stdio` の `create` と `apply` だけで DXF を生成します。未対応の図形行（`sl` など）は黙って捨てず、未対応件数を `h#` メッセージと注記文字列で返します。
2. **外部図面のチェックと幾何取り込み（`check-file`）**: JWW・DXF・DWG・SXF を `zumen` で開き、任意のプロファイル（`profiles/mlit-cad/2025-12/profile.json` など）でチェックした指摘件数と診断件数を `hp1` の位置へ CP932 の注記として配置します。`-ImportGeometry` を付けると、開いた図面の線分・折れ線・円・円弧・点・文字も `JWC_TEMP.TXT` 記法で返せます。

Jw_cad 固有の専用サブコマンドを `zumen-cli` コアへ直ちに足す代わりに、まずは外部変形スクリプトから既存の `serve --stdio`（`create`・`apply`・`open`・`entities`・`check`・`convert`）を呼ぶ形を採っています。これにより、コアの API スキーマを肥大化させずに Jw_cad 側の作法（CP932・CRLF・`REM #` ヘッダー）へ合わせられます。

## `zumen-jp/examples` と組織既定 `.github` リポジトリ新設の要否と移行基準

[決定 0004](https://github.com/zumen-jp/zumen/blob/86192aa34daad415a33dc07f92969aef9a3a1c5e/docs/decisions/0004-repositories.md)（2026-10-24）では、中心のリポジトリを `zumen` 1 つにし、配布・権利・非公開の都合があるものだけを分ける方針と、「リポジトリは要るときに作る。最初は `zumen` だけ」という原則を定めています。この方針に基づき、2 つのリポジトリの要否と移行基準を次のとおり整理します。

### 1. `zumen-jp/examples`（公開リポジトリ）

- **現時点の判断（新設を見送り、`zumen/examples/` に置く）**:
  - 現在の連携例はすべて公開パッケージまたは CLI の標準入出力のみを使い、商用のホストアプリ SDK や大きなロックファイル・バイナリ資産を含みません。
  - `zumen/examples/` に置くことで、メッセージスキーマや CLI の変更時に同じ PR で例と自動テストを追従でき、表記チェック（`textlint`）や適合テストと同じ手順で保守できます。
- **分離・新設へ移行する基準**: 次のいずれかに該当した段階で、利用者の承認を得て `zumen-jp/examples` を新設し、該当テンプレートを移行します。
  1. 特定のホストアプリ向けテンプレート（例: Vite・Next.js・.NET プラグイン・Unity プロジェクト一式）が独立した依存ロックファイルや重いビルド環境を持ち、中心リポジトリの CI 時間や依存管理（`cargo-deny`・npm・NuGet）から切り離す必要が生じたとき。
  2. 実務者や外部貢献者からホスト別の応用サンプル・プラグイン雛形の貢献が増え、コアのリリース周期と切り離して更新したくなったとき。
  3. 公開済みパッケージの特定バージョン（v0.4.0・v1.0.0 など）に対する動作を、中心の `main` とは独立した定期 CI で継続検証したくなったとき。

### 2. 組織既定の `zumen-jp/.github`（公開リポジトリ）

- **現時点の判断（新設を見送る）**:
  - 現時点で issue・PR を受け付ける中心リポジトリは `zumen` であり、配布用ミラーリポジトリ（`zumen-swift`・`zumen-go`・`homebrew-tap` など）は issue を閉じて `zumen` へ案内する運用です。
  - 行動規範（`CODE_OF_CONDUCT.md`）・脆弱性報告（`SECURITY.md`）・貢献案内（`CONTRIBUTING.md`）は中心の `zumen` に集約できているため、組織既定リポジトリを先に設ける必然性はありません。
- **新設へ移行する基準**: 次の条件を満たした段階で、利用者の承認を得て `zumen-jp/.github` を新設します。
  1. `zumen-jp` 組織の下に、issue・PR を独立して受け付ける公開リポジトリが複数（たとえば `zumen` に加えて `zumen-jp/examples` や別製品・プラグインのリポジトリ）並立したとき。
  2. 組織のトップページ（`profile/README.md`）や共通の `CODE_OF_CONDUCT.md`・`SECURITY.md`・`CONTRIBUTING.md`・issue フォームを 1 か所で管理する必要が生じたとき。

### 利用者承認・実機確認が要る残件

[開発の進め方（利用者に頼むこと）](work.md#利用者に頼むこと)に従い、次は利用者の判断・確認を得て進めます。

- `zumen-jp/examples` および `zumen-jp/.github` のリポジトリ新設（上記の移行基準を踏まえた要否の確定と作成承認）。
- Jw_cad 実機（外部変形メニューからの `.bat` 実行）、および未確認のホストアプリ実機（Revit・Rhino・QGIS・SketchUp・Unity）での組み込み確認。
