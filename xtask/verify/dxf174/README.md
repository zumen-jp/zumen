# DXF の推定した扱いの AutoCAD 2027 校正（#174）

[DXF の推定した扱い](../../../docs/formats/dxf.md#推定した扱い)に残っていた未確認項目を、自作の最小入力（8×8 の 4 色 PNG・1 ページの格子 PDF・最小 R2010 / R12 DXF）と AutoCAD 2027 Core Console（`accoreconsole.exe`）で校正する手順です。承認済みの[一括実行の条件](../../../CONTRIBUTING.md#autodesk-の製品を一括で動かす)に従い、製品付属ファイルは参照しません。

## 対象

1. **`IMAGE` の切り抜き境界（14・24）と反転（290）**: 25 度回転した 8×8 画素の画像を、2 点矩形（71 = 1）と 5 点多角形（71 = 2）の通常・反転（290 = 0 / 1）で `DWG To PDF.pc3` に印刷し、PDF の境界線とソフトマスクの透過穴を `zumen` の公開 `scene`（`CLIP_XY`・`POLYGON_FLAGS`）と照合します。
2. **`PDFUNDERLAY` の切り抜き境界（11・21）と反転（280 ビット 16）**: 144×72 pt（2×1 インチ）の自作 PDF を、等方・非等方尺度（41 = 35, 42 = 20）と回転付きで配置し、多角形と 2 点矩形の通常（280 = 3）・反転（280 = 19）の PDF `W n` クリップ経路を `zumen` の `scene` と照合します。
3. **`VIEWPORT` の非零注視点（17・27・37）とビュー中心（12・22）**: 5 色の十字を置いたモデル空間を 6 個のペーパー空間ビューポート（対照・注視点のみ・正の 12/22・負の 12/22・Z 注視点 25・尺度 1.0）から `DWG To PDF.pc3` に印刷し、PDF の実測位置と `zumen` の `scene`（`sheet/0`）を照合します。
4. **`LAYOUT` の印刷単位と R12（`AC1009`）のグループ・コード**: `AcDbPlotSettings` 欠落・最小設定・画素単位（72 = 2）の挙動と、R12 の未知ヘッダー変数（`$ZUMENFOO`・`$ZUMENBAR`・`$INSUNITS`）・図形グループ・コード（90・140・170・280・290・370・420・999・1000〜1071）・`DXFOUT R12` の `DIMSTYLE` コード（5・140〜147・170〜178）を `AUDIT _N` で確かめます。

## 実行方法

```powershell
# AutoCAD なしの単体テスト
python -I -m unittest discover -s xtask/verify/dxf174 -p 'test_*.py'

# AutoCAD 2027 Core Console による実機校正
cargo build -p zumen-cli --locked
python -I xtask/verify/dxf174/verify.py --zumen target/debug/zumen.exe
```
