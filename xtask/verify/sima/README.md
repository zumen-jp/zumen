# SIMA の外部・独立照合

SIMA（カンマ区切り `.sim` と JPGIS 版 XML）の読み書きについて、独立パーサー・SciPy 数値積分・`pyproj`、さらに寛容ライセンスの外部実装および公式公開スキーマと `zumen serve --stdio` を突き合わせます（#955）。

## 依存

- Python 3（`pyproj`・`scipy`、公式 XSD を検証する場合は `lxml` と `curl.exe`）
- 外部ツール（任意・リポジトリ外に展開して引数で渡す）:
  - `KMR-zoar/sima2geojson.js`（MIT、Node.js）: `zumen` が書き出した `.sim` の読解と座標変換照合
  - `fort-inc/shikichi-sima`（MIT、Python 標準ライブラリ）: Shift_JIS・`G99,` を含む実形式 `.sim` の生成と読み取り照合
  - 公式 XSD: `https://www.jsima.or.jp/JSIMASchema/201004/jsima102.xsd` と参照する `jpsRoot.xsd` 一式（`--xsd-cache` の一時ディレクトリへ取得し、リポジトリへ同梱しません）

## 実行

```powershell
cargo build --locked -p zumen-cli --bin zumen
python -m unittest discover -s xtask/verify/sima -p "test_*.py"
python xtask/verify/sima/check.py --cli target/debug/zumen.exe `
  --sima2geojson /path/to/sima2geojson.js `
  --shikichi-sima /path/to/shikichi-sima `
  --xsd-cache target/tmp-xsd-cache
```

外部ツール引数を省略した場合は、独立 `.sim` パーサー・`pyproj`・SciPy 路線検算・JPGIS XML を照合します。位置引数で手元の `.sim` や `.xml`（リポジトリ外の測量データ）を追加して照合できます。

## 確認の範囲と限界

- 書き出し照合: `zumen` が書き出した UTF-8 `.sim`（`G00`/`A00`/`A01`/`A99`/`D00`/`B01`/`D99`）を `sima2geojson.js` がエラーなく読み込み、点と画地ポリゴンの全頂点が `zumen` の GeoJSON 出力および `pyproj`（EPSG:6677 → WGS 84）と一致することを確認します。日本語の点名・画地名を Shift_JIS 固定の外部ツールへ渡す場合は文字コード差（`zumen` は UTF-8 書き出し）に注意が必要です。
- 読み取り照合: `shikichi-sima` が生成した Shift_JIS `.sim`（`Z00`・`G99,` を含む）を `zumen` が警告 0 件で読み、全測点・画地が独立パーサーおよび `sima2geojson.js` と一致することを確認します。
- 路線検算: `F00` 内の直線・`C01` 単曲線・`C02` クロソイドの標本点を SciPy 数値積分と照合します。
- JPGIS 版 XML: `jsima102.xsd` + `jpsRoot.xsd` に適合する XML インスタンスを `lxml.etree.XMLSchema` で検証したうえで、`Sokuten`・`Kijyunten`・`Suijyunten`・`Kakuchi`・`Chiban`・`KaihouKakuchi` の地物種別と座標を照合します。
- QGIS 4.4.0 の区切りテキストで合成 A01 の 3 測点を読み、GeoJSON に移した測点と番号・点名・経緯度・標高を照合しました。[QGIS での実行手順](../geojson/README.md#qgis-の地図と地物を照合する)
- 測量 CAD（Blu-Trend・Wingneo・ARCHITREND ZERO）、SIMA 専用プラグインでの実機入出力、第三者の実測サンプルおよび有償 JSIMA 冊子固有の拡張レコード照合が残っています。
