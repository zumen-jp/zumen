# Jw_cad 外部変形（`JWC_TEMP.TXT`）からの連携例

Jw_cad の外部変形から公開の `zumen` CLI を呼び出し、選択図形の DXF 変換や外部図面（JWW・DXF・DWG・SXF）のプロファイルチェック・幾何読み込みを行って、結果の注記や図形を `JWC_TEMP.TXT` へ返す補助スクリプトと手順です。

## 仕組みと `JWC_TEMP.TXT` の作法

- Jw_cad の外部変形は、バッチファイル（`.bat`）先頭の `REM #jww`・`REM #cd`・`REM #h0`・`#h1`・`REM #1-`・`REM #e` に従い、作業フォルダーへ `JWC_TEMP.TXT` を **Shift_JIS（CP932）・CRLF** で書き出してバッチを実行します。
- [jwcad-zumen.ps1](jwcad-zumen.ps1) は `JWC_TEMP.TXT` を CP932 で読み込み、子プロセスの `zumen serve --stdio` と UTF-8 の JSON-RPC 2.0 で通信し、処理後の結果を CP932・CRLF で `JWC_TEMP.TXT` へ書き戻します。
- 図面の生成・変換・チェックはすべて `zumen` コアの `create`・`apply`・`open`・`entities`・`check`・`convert` に任せ、スクリプト側で DXF などのバイト列を直接組み立てません。

### 対応する `JWC_TEMP.TXT` の行

| 種別 | 記法 | 扱い |
| --- | --- | --- |
| ヘッダー・返却制御 | `hq`・`hd`・`h#<メッセージ>` | 既定は `hq` で元図形を保持し、`-ReplaceSelection` 指定時のみ `hd` を出力。`h#` で Jw_cad のステータスバーへ結果を通知 |
| 座標・設定 | `hp1 <x> <y>`・`hn <x1> <y1> <x2> <y2>`・`hch ...`・`lg*`・`ly*`・`lc*`・`lt*`・`cn*` | `hp1`（未指定なら選択範囲の左上 + 5 mm、さらに未指定なら原点）を注記配置点に、`hch` と `cn` を文字高に使用 |
| 線分 | `<x1> <y1> <x2> <y2>` | `shape: "line"` として相互変換 |
| 円・円弧 | `ci <cx> <cy> <r>`・`ci <cx> <cy> <r> <開始角> <終了角> 1 <傾き>` | `shape: "circle"`・`shape: "arc"` として相互変換 |
| 点 | `pt <x> <y>` | `shape: "point"` として相互変換 |
| 横文字 | `ch <x> <y> <dx> <dy> "<文字列>` | `shape: "text"` として相互変換（`dx`・`dy` から回転角を算出） |
| コメント行 | `#...` | 読み飛ばして件数を保持 |
| 未対応の図形行 | `sl ...` など | 黙って捨てず、未対応件数（`skipped`）を数えて注記とステータスバーへ表示 |

## 構成

| ファイル | 役割 |
| --- | --- |
| [jwcad-zumen.ps1](jwcad-zumen.ps1) | `JWC_TEMP.TXT` の CP932 入出力と `zumen serve --stdio` 呼び出しを担う PowerShell スクリプト（`selection-to-dxf`・`check-file` の 2 モード） |
| [zumen_selection_to_dxf.bat](zumen_selection_to_dxf.bat) | 選択した図形を `zumen` で DXF に書き出し、注記を返す外部変形バッチ |
| [zumen_check_file.bat](zumen_check_file.bat) | 環境変数 `ZUMEN_TARGET`（または第 1 引数）の図面を `zumen` で開き、任意の `ZUMEN_PROFILE`（`profile.json`）でチェックして注記を返す外部変形バッチ |
| [test_jwcad_ext.py](test_jwcad_ext.py) | 合成 `JWC_TEMP.TXT`（[fixtures/](fixtures/)）と公開サンプルを使った自動テスト |

## 導入と Jw_cad からの実行手順

1. [GitHub Release](https://github.com/zumen-jp/zumen/releases) から Windows x64 版の `zumen.exe` を取得し、`PATH` の通った場所へ置くか、環境変数 `ZUMEN_CLI` にフルパスを設定します。
2. `examples/jwcad-ext/` の `.bat` と `jwcad-zumen.ps1` を同じフォルダーへ配置します。リポジトリ上の `.bat` は文字コード差による文字化けを避けるため ASCII で記述しています。`REM #hc` などの案内文を日本語へ書き換える場合は、`.bat` を Shift_JIS（CP932）・CRLF で保存してください。
3. Jw_cad のメニューから「その他」→「外部変形」を選び、`zumen_selection_to_dxf.bat` または `zumen_check_file.bat` を選択します。
4. 図形を選択（`zumen_selection_to_dxf.bat` の場合）し、注記を置く位置（`#1-`）を指示して実行すると、図面上に要約注記が配置され、出力 DXF が作業フォルダーに作成されます。

> [!NOTE]
> Jw_cad 実機での外部変形実行は、端末への製品導入と操作の確認が要るため、利用者の確認のもとで実施します（[docs/work.md](../../docs/work.md#利用者に頼むこと)）。

## 自動テスト（合成 `JWC_TEMP.TXT`・公開サンプル）

Jw_cad を起動せずに、手元の `zumen` CLI と合成の CP932 `JWC_TEMP.TXT` で全 3 ケースを自動検証できます。

```powershell
cargo build -p zumen-cli --locked
python examples/jwcad-ext/test_jwcad_ext.py target/debug/zumen.exe
```

テストは次を確かめます。

1. `selection-to-dxf`: 線分 2・円 1・円弧 1・点 1・日本語横文字 1・コメント行・未対応行 1 を含む CP932 入力を処理し、出力 `JWC_TEMP.TXT` が [fixtures/expected_selection_utf8.txt](fixtures/expected_selection_utf8.txt) と一致すること、および生成した DXF を `zumen` で読み直して 6 要素と `"主構造ライン"` が往復すること。
2. `check-file`: `samples/jww/ezjww-geometry.jww` と `profiles/mlit-cad/2025-12/profile.json` を開き、要素数・チェック指摘件数・診断件数が CP932 + CRLF で返ること。
3. `check-file -ImportGeometry`: `samples/dwg/zumen-layout-r2000_ascii.dxf` の図形が [fixtures/expected_import_dxf_utf8.txt](fixtures/expected_import_dxf_utf8.txt) のとおり `JWC_TEMP.TXT` へ書き出されること。
