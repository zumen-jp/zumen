# 拡張 DM（数値地形図データ）の外部・独立照合

公共測量の数値地形図データ（拡張 DM、作業規程の準則の付録 7）について、独立した 84 バイト固定長 FORTRAN 書式パーサー・`pyproj`・Apache-2.0 の外部実装 `shiwaku/dm-converter` と `zumen serve --stdio` を突き合わせます（#955）。実 DM は公開元ごとに利用条件を確認し、リポジトリ外で照合します。

## 依存

- Python 3（`pyproj`・`shapely`）
- 任意: `shiwaku/dm-converter`（Apache-2.0、Node.js。リポジトリ外に展開して `npm ci` 後、`--dm-converter` で指定）

## 実行

```powershell
cargo build --locked -p zumen-cli --bin zumen
python -m unittest discover -s xtask/verify/extdm -p "test_*.py"
python xtask/verify/extdm/check.py --cli target/debug/zumen.exe `
  --dm-converter /path/to/dm-converter
```

利用者自身が測量法上の手続きを経て取得した実 DM ファイル（リポジトリ外の `.dm`）がある場合は、位置引数と `--epsg`（平面直角座標系の EPSG 番号）で追加すると同じ手順で照合できます。

```powershell
python xtask/verify/extdm/check.py --cli target/debug/zumen.exe `
  --dm-converter /path/to/dm-converter `
  --epsg 6676 C:\path\outside\repo\sample.dm
```

## 確認の範囲と限界

- 独立 84 バイト固定長パーサー + `pyproj`: `I`・`M`（図郭端数 `M(e)` 含む）・`H`・`E1`〜`E8`（面・線・3 点円・3 点円弧・点・方向・注記・属性）・`G`（グリッド）・`T`（TIN）を Shift_JIS と UTF-8 の両方で検証し、WGS 84 変換誤差が `pyproj` に対し `1e-9` 度以内であることを確認します。
- `shiwaku/dm-converter`: Shift_JIS DM の `E1`・`E2`・`E5`・`E6`・`E7` について分類コード・注記文字列・幾何種別・座標を突き合わせます。`dm-converter` 側は `proj4` の中央子午線定義が小数 5 桁丸めのため経度に約 `3.3e-6` 度の既知の定数差があり、緯度および `pyproj` との照合で `zumen-crs` 側の正確性を確認します。
- 基盤地図情報ビューアーが出力した DM との照合が残っています。

## 牧之原市の地形図

牧之原市「地形図データ」の縮尺 2,500 分の 1 の ZIP は CC BY 表示で公開され、市は非測量用途での利用に手続きが要らないと案内しています。2026-11-29 にファイルの読解を照合しました。出典は牧之原市、公開窓口は静岡県オープンデータです。[原本と利用条件](https://opendata.pref.shizuoka.jp/dataset/12570.html)

ZIP の SHA-256 は `eaf7f033bff5bbe5a761048d2bdecde2704b304da1337224d66509b278b492d7` です。リポジトリ外に展開し、64 図郭のうち原本のバイト数が小さい 4 件（12,728、36,550、48,676、50,052 バイト）と、同梱の索引 1 件を選びます。索引を各図郭の先頭につなぐと第 8 系が得られます。測地成果識別コードから JGD2011 と仮定する規則は[形式の文書](../../../docs/formats/extdm.md#座標系)にあります。

```powershell
$mapDirectory = Join-Path $env:ZUMEN_SAMPLES "makinohara" # この ZIP を展開したフォルダー
$mapIndex = (Get-ChildItem -LiteralPath $mapDirectory -File -Recurse -Filter *.dmi).FullName
$mapSheets = (Get-ChildItem -LiteralPath $mapDirectory -File -Recurse -Filter *.dm | Sort-Object Length, Name | Select-Object -First 4).FullName
python xtask/verify/extdm/check.py --cli target/debug/zumen.exe --dm-converter /path/to/dm-converter --index $mapIndex --epsg 6676 @mapSheets
```

E1（面）6、E2（線）251、E5（点）838、E6（方向）1、E7（注記）27 の計 1,123 要素を照合しました。独立した固定長パーサーと pyproj 3.8.0 に対する座標差は最大 `4.27e-14` 度、dm-converter 1.0.0 に対する各座標成分の差は最大 `5.0e-8` 度でした。外部実装は閉じた E2 の 1 件を面、E6 の 1 件を点・角度として出力しました。前者は輪の形と頂点数を、後者は始点を比較しました。E6 の 2 頂点は別に固定長パーサー・pyproj と照合しました。
