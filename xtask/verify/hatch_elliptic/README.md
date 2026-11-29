# HATCH 楕円弧・円弧境界の AutoCAD 2027 校正

`crates/zumen-acad/src/drawing/hatch.rs`（L2 への読み取り）と `crates/zumen-acad/src/drawing/apply/add/hatch.rs`（DXF・DWG への書き出し）が扱う HATCH の楕円弧（`72 = 3`）および円弧（`72 = 2`）境界の角度規約を、AutoCAD 2027 Core Console（`DWG To PDF.pc3`・`AREA`・`SAVEAS`・`AUDIT _N`）と公開 `scene`（ZMSC）で照合します。

## 確かめる範囲

- 非真円（長半径 20・短軸比 0.4、長軸角 25° と 0°）の楕円弧境界 9 通り:
  - 反時計回り（`73 = 1`）: 部分弧（30°〜150°）、0° またぎ（300°〜60°・300°〜420°）、全周（0°〜360°）
  - 時計回り（`73 = 0`）: 非対称部分弧（20°〜110°）、0° またぎ（300°〜60°）、優弧（110°〜20°）、負の始角（-30°〜60°）、全周（0°〜360°）
- 時計回りの円弧境界（`72 = 2`・`73 = 0`、半径 15、20°〜110°）1 通り
- DXF および AutoCAD 2027 が保存した R2000・R2004・R2018 DWG の公開 `scene` 面多角形と、AutoCAD `AREA`・`DWG To PDF.pc3` 描画結果との一致
- `lower_to_dxf` で書き戻した DXF および `Edit::Add` で楕円弧・円弧ハッチングを追加した R2000・R2004・R2018 DWG の AutoCAD 2027 再読（`AUDIT _N` 誤り 0 件・修復 0 件、`AREA`・PDF 境界一致）

## 実行方法

```powershell
$env:CARGO_PROFILE_DEV_DEBUG = "0"
cargo build -p zumen-cli --locked
python -I xtask/verify/hatch_elliptic/verify.py
```

AutoCAD を使わない単体テストは、次のコマンドで実行します。

```powershell
python -I -m unittest discover -s xtask/verify/hatch_elliptic -p 'test_*.py'
```
