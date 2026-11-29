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
- 測量 CAD（Blu-Trend・Wingneo・ARCHITREND ZERO）、SIMA 専用プラグイン、現場機器の原本・実測 JPGIS 版 XML・有償 JSIMA 冊子固有の拡張レコードの照合が残っています。

## 登記所備付地図に由来する公開 SIMA

法務省の「登記所備付地図データ」（G空間情報センター提供）を GEONEX が加工した 2026-09-08 版を使用しました。公開元は補正前後の SIMA を登録不要で提供し、手元の CAD で座標と並びを照合する手順を案内しています。原本の複製・再配布は利用規約の対象です。取得したファイルはリポジトリ外の `ZUMEN_SAMPLES` に置きます。[公開元・出典・添付件数](https://geonex-maps.com/sample)・[利用規約](https://geonex-maps.com/terms)

QGIS の Python 環境で次を実行します。EPSG:6677 は提供元が示す系です。原本に EPSG 識別子がなくても、原本の東・北のメートル座標を直接照合できます。

```powershell
$env:QT_QPA_PLATFORM = "offscreen"
python xtask/verify/sima/check_qgis.py --cli target/debug/zumen.exe --epsg 6677 `
  "$env:ZUMEN_SAMPLES/geonex_sample_before.sim" "$env:ZUMEN_SAMPLES/geonex_sample_after.sim"
```

2026-11-29 に QGIS 4.4.0 の区切りテキストで Shift_JIS の A01 を読み、`civil` と `geo` の点番号・名・標高・東北座標を照合しました。画地ごとの B01 は独立パーサーで測点に結び、`entities` の折線の頂点順・閉合と `geo` の画地番号・名を比較しました。両入力とも比較した全件が一致しました。

| 入力 | SHA-256 | 測点 | 画地 | 画地の頂点 |
| --- | --- | ---: | ---: | ---: |
| 点数補正なし | `00a7aecd57667b2c3c8bbce910df6512a0ce3091245ef9fc079c12891e6949fd` | 308 | 12 | 257 |
| 点数補正あり | `e4e6e4fccdd9b16c0b5a2a36327d2902b5759b898abf18a0514401ddbbf53524` | 286 | 12 | 226 |

公開元の内訳は補正前後で境界点が 192 点・170 点、基準点が各 116 点です。いずれも `sima.crs.missing` と `sima.record.unsupported`（Z01 各 1 件、C03 は 257 件・226 件）が出ます。C03 の内容は今回の比較範囲外です。
