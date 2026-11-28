# 寸法・弧長寸法・表の連続書き戻しを AutoCAD で校正する（#924）

DXF（ASCII・バイナリ）と DWG（R2000〜R2018）に対し、公開 API（`zumen serve --stdio`）で寸法 7 種・弧長寸法（`ARC_DIMENSION`）・表（`ACAD_TABLE`）の `add` → `replace` → 剛体 `transform`（90 度回転＋平行移動）を続けて当て、出力を AutoCAD Core Console（`accoreconsole.exe`）で読み取り専用に開いて `AUDIT _N` の誤り数と図形・匿名ブロックの値を照合します。

## 構成

| ファイル | 役割 |
| --- | --- |
| [dump924.lsp](dump924.lsp) | 画面なしの `accoreconsole.exe` で寸法・弧長寸法・表・`ACAD`/`DSTYLE` XDATA・`*D*`/`*T*` ブロックを書き出す自作 AutoLISP（ASCII のみ・1 行 200 文字以内・`vla-*` 不使用） |
| [verify.py](verify.py) | 正常／異常の監査対照を校正したうえで、全 16 ケースを生成・ハッシュ記録・AutoCAD 再読照合するスクリプト（標準ライブラリのみ） |
| [test_verify.py](test_verify.py) | AutoCAD を使わずにパーサー・比較器・バイナリ DXF 生成を確かめる単体テスト |

## 実行手順

1. パーサー・比較器の単体テスト（AutoCAD 不要）:

```powershell
python -I xtask/autocad/check924/test_verify.py
```

2. AutoCAD Core Console 実機校正（Windows、事前に `zumen-cli` をビルド）:

```powershell
$env:CARGO_PROFILE_DEV_DEBUG = "0"
cargo build -p zumen-cli
python -I xtask/autocad/check924/verify.py
```

- 実行ファイルは `--exe` または環境変数 `ZUMEN_ACCORECONSOLE` で指定できます（省略時は既定の導入先を探索します）。
- 作業用の一時フォルダーはリポジトリ外（OS の一時領域）に作り、終了時に必ず削除します。AutoCAD からの保存は行わず、出力 JSON にローカルパスや利用者名は含めません。

## 実機校正の記録（2026-11-28）

- **AutoCAD**: AutoCAD 2027 Core Console（`ACADVER` / `_VERNUM`: `26.0 X.118.0.0 (UNICODE)`）
- **監査校正対照**: 異常対照（押し出し零ベクトル）`errors = 2`、正常対照 `errors = 0`
- **結果**: 全 16 ケース成功（`failed_count = 0`、全ケース `dbmod = false`、監査修復数 `0`、監査誤り数の増加 `0`）

| ケース | 形式 | 基準入力 | 出力バイト数 | 出力 SHA-256 | 監査誤り（基準→出力） | 照合内容 |
| --- | --- | --- | ---: | --- | --- | --- |
| `dxf-ascii-r2000` | DXF (ASCII R2000) | 自作最小 R2000 DXF | 12908 | `81e9717d6f7c587642b4c8f9dd9db72b1f8c27c7374be5a08b473065b3724a07` | `0 → 0` | 標準寸法 7 種 `add`→`replace`→剛体 `transform`（測定値 120.25・上書き `L=<>`・点13 `(10, 20)`・`*D` 部品） |
| `dxf-ascii-r2004` | DXF (ASCII R2004) | 自作最小 R2004 DXF | 17877 | `43c9db33f1a1e3cc0c1204ad3e3d7c4547f4ce6c75a972e435d3a97f64b19fab` | `0 → 0` | 標準 7 種＋弧長寸法（`20π`・`A=<>`）＋2×2 表（`(-80, 160)`・`(0, 1)`・`更新表`/`NEW`/`D1`） |
| `dxf-ascii-r2018` | DXF (ASCII R2018) | 自作最小 R2018 DXF | 18156 | `0270c36975e760e2aafab54c6882e040315766dd7b95c11aa5d414e358101847` | `0 → 0` | 同上（UTF-8・`CELL_VALUE`・`CLASS` 自動準備） |
| `dxf-binary-r2004` | DXF (Binary R2004) | 自作最小 R2004 Binary DXF | 15100 | `12ef97bce49d1c5e219f8143a53c380f4bfee70ed6b26fb0e1b50abbfdb8a5df` | `0 → 0` | バイナリ DXF 保持＋標準 7 種＋弧長寸法＋2×2 表の連続往復 |
| `dxf-binary-r2018` | DXF (Binary R2018) | 自作最小 R2018 Binary DXF | 15349 | `a82743f71803ede106aedb7b1e45d7e048d089145738b1cb57af853a3ca5a03b` | `0 → 0` | 同上（R2018 Binary DXF） |
| `dwg-r2000-dims` | DWG (R2000) | `samples/dwg/zumen-points-a-r2000.dwg` | 238354 | `6858b84c7e64176def4a200c81f2caf8c25687893a098d1cf4c2bebfca760395` | `0 → 0` | 標準寸法 7 種 `add`→`replace`→剛体 `transform`（140.0・`W=<>`・`ISO-25`） |
| `dwg-r2004-arcdim` | DWG (R2004) | `samples/dwg/zumen-arcdim-r2004.dwg` | 66835 | `a058616ad9b0883b19ecd906aed89647ee1c4018a47f9f470b559ac5b686e6c8` | `0 → 0` | 標準 7 種＋弧長寸法 `add`→`replace`→剛体 `transform`（`20π`・`ARC=<>`・中心 `(10, 120)`） |
| `dwg-r2018-arcdim` | DWG (R2018) | `samples/dwg/zumen-arcdim-r2018.dwg` | 43903 | `6e98496a925ea5c9b0fafb7da31d356bc5304af1b9d2d340d37a687a45b0681c` | `0 → 0` | 同上（R2018 DWG） |
| `dwg-r2004-table` | DWG (R2004) | `crates/zumen-acad/tests/fixtures/table-add-r2004.dwg` | 8933 | `7f8df965bc1f016825b757f327cc61294b81970bd0a157fc0142dea59b317edc` | `2 → 2` | 新規 2×2 表（251 文字含む）`add`→`replace`→剛体 `transform`（`(-80, 150)`・`(0, 1)`・`EDIT_R2004`/`FILLED`） |
| `dwg-r2010-table` | DWG (R2010) | `crates/zumen-acad/tests/fixtures/table-styled-r2010.dwg` | 9763 | `79ba10e506f95242c60874bdbd8ec86cc110413aabb4aff4ed3a588f85656b1b` | `14 → 14` | 新規 2×2 表（和文・251 文字含む）`add`→`replace`→剛体 `transform`（`更新セル`/`FILLED`） |
| `dwg-r2013-table` | DWG (R2013) | `crates/zumen-acad/tests/fixtures/table-styled-r2013.dwg` | 9763 | `d30a242c6c930eb7f082830891891d1d71db477bf8946ee532f58e951449afc5` | `14 → 14` | 同上（R2013 DWG） |
| `dwg-r2018-table` | DWG (R2018) | `crates/zumen-acad/tests/fixtures/table-styled-r2018.dwg` | 9858 | `000c88ca465355eb6baa6c3bb823c3b823bbd4dc38a4d5f29dc7cb6c0a42d559` | `14 → 14` | 同上（R2018 DWG） |
| `dwg-r2018-table-standard` | DWG (R2018) | `crates/zumen-acad/tests/fixtures/table-title-standard-r2018.dwg` | 10146 | `7e8a2dbb4dca862331b575748f6a80f15bea77b0021fe94d6c40b8127a932ba9` | `2 → 2` | `Standard` 余白 1.5・表題結合 3×2 表 `add`→`replace`→剛体 `transform`（`(-70, 120)`・`(0, 1)`・`改訂表`/`24`） |
| `dwg-r2010-dstyle` | DWG (R2010) | `crates/zumen-acad/tests/fixtures/dim-dstyle-r2010.dwg` | 9411 | `bdfcc9b0e5e5c472c2614405ef5c67da1102c4a49c18e3d96d463ac08d10ada1` | `18 → 18` | #905 個別 `DSTYLE` 寸法 `replace`→剛体 `transform`（100.125・`41=3.625`/`140=4.75`/`271=3`・`*D` MTEXT `100.125`・補助 `POINT` 0 個） |
| `dwg-r2013-dstyle` | DWG (R2013) | `crates/zumen-acad/tests/fixtures/dim-dstyle-r2013.dwg` | 9378 | `42ff09a61c6425777a9b3a58b5b57fbb69227c876dae208396f1590d7f8e0c11` | `18 → 18` | 同上（R2013 DWG） |
| `dwg-r2018-dstyle` | DWG (R2018) | `crates/zumen-acad/tests/fixtures/dim-dstyle-r2018.dwg` | 9474 | `7b76f364a211c74da0f4034c2e4c6184d44945053322ebe3bedf80a4febd8251` | `18 → 18` | 同上（R2018 DWG） |
