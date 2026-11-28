# サンプル

公開パッケージと CLI で zumen を動かすサンプルです。ホストアプリごとの導入・実行手順と、`zumen-jp/examples`・`.github` リポジトリ新設の判断基準は [docs/examples.md](../docs/examples.md) にまとめています。

| ファイル・フォルダー | 中身 |
| --- | --- |
| [render-svg.mjs](render-svg.mjs) | 図面・範囲・色と、必要ならフォントを指定して SVG を作る Node.js の例。手順は [docs/render.md](../docs/render.md) |
| [render-png.mjs](render-png.mjs) | 図面・範囲・余白・色と、必要ならフォントを指定して PNG を作る Node.js の例。手順は [docs/render.md](../docs/render.md) |
| [tier3](tier3) | Ruby・PHP・PowerShell で図面を開くサンプルと、AutoCAD（AutoLISP）・MATLAB で確認した利用例。[実行手順](../docs/tier3.md) |
| [hosts](hosts) | 公開パッケージだけで `process` 形態（`engine: "process"`・`zumen serve --stdio`）を基本に動かすホストアプリ別の連携例（Python・.NET 共通・Revit・AutoCAD・Rhino・Grasshopper・Excel・Blender・QGIS・SketchUp・Unity・Web） |
| [jwcad-ext](jwcad-ext) | Jw_cad 外部変形（`JWC_TEMP.TXT`・CP932・CRLF）から `zumen` CLI を呼んで DXF 変換・プロファイルチェック・幾何取り込みを行う補助スクリプトと自動テスト。[手順](jwcad-ext/README.md) |

## 自動検証の流し方

- 毎晩の CI は `tier3` の Ruby・PHP・PowerShell で同じ公開図面を開き、形式と図形の数を[共通の期待値](tier3/expected.txt)と照らします。
- ホストアプリ連携例（`hosts/`）と Jw_cad 外部変形（`jwcad-ext/`）は、手元でビルドした CLI と C ABI ライブラリを使って次で一括検証できます。

```powershell
cargo build -p zumen-cli -p zumen-abi --locked
python examples/hosts/test_hosts.py target/debug/zumen.exe target/debug/zumen_abi1.dll
python examples/jwcad-ext/test_jwcad_ext.py target/debug/zumen.exe
```

Linux・macOS では `target/debug/zumen` と `target/debug/libzumen_abi1.so`（macOS は `.dylib`）を指定します。
