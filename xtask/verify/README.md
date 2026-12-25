# 外部の実装との照合と検証キット

zumen が書き戻した（apply）・変換した（convert）図面を、zumen でない実装で読んで照らし、AutoCAD・Jw_cad・SXF ブラウザで開いて確かめる検証キットを作ります（#503）。照合した範囲は[形式台帳の手順](../../formats/README.md#確かめた度合い)に従って記録します。自前の往復のテストは、書く側と同じ読みで確かめるので、仕様の読み違いを見つけません（#345）。

IFC4・IFC2X3 の名前・説明・プロパティを書き戻し、BIM ソフトで確かめるキットは [ifc/README.md](ifc/README.md) にあります（#526）。公開モデルだけを使い、入力と編集後のファイル・既存 CLI の要求・期待値・報告様式を作ります。FreeCAD で両版を開き、同じ版で再保存した結果を [#526](https://github.com/zumen-jp/zumen/issues/526) に記録しました。Autodesk の製品を自作のスクリプトで一括に動かす範囲は、利用者が承認済みです。[対象と条件](../../CONTRIBUTING.md#autodesk-の製品を一括で動かす)に従います。

| ファイル | 中身 |
| --- | --- |
| `make.py` | zumen の CLI（`zumen serve --stdio`）で、公開サンプル（`samples/`）と適合テストの中で作った図面を開き、書き戻しと変換を当てて、キットのフォルダーに書く。zumen が読んだ値・入力の出所とライセンス・当てた変更・期待する形を `manifest.json` に、issue ごとの手順と期待する結果を `README.md` に、ライセンスの本文を `licenses/` に書く |
| `compare.py` | 照らすスクリプトが共有する比べ方。形の値の比べ方、出所のハンドルで結んだ図形の照らし方、結果の書き方 |
| `check_ezdxf.py` | キットの DXF を ezdxf で読み、zumen の読みと照らす |
| `test_dxf_layer_fields.py` | ezdxf で作った画層 0 と追加画層の説明・透過性を、公開 API で変換した DXF と照らす（#635） |
| `acadsharp/` | キットの DWG を ACadSharp で読み、値をキットの `acadsharp-dump.json` に書き出す .NET のツール |
| `check_acadsharp.py` | `acadsharp-dump.json` の値を、zumen の読みと照らす |
| `check_ezjww.py` | キットの JWW を ezjww で読み、zumen の読みと照らす |
| `check_ezsxf.py` | キットの SFC・P21 を ezsxf で読み、zumen の読みと照らす |
| `check_text_apply.py` | 文字とレイヤを編集する 5 形式の適合テストを流し、保存後の再読と ezjww・ezsxf の値を照らす |
| `check_symbol_apply.py` | 一覧から選んだ既存定義を配置した JWW・SFC・P21 の適合入力を、ezjww・ezsxf の参照・位置・倍率・回転・所属と照らす |
| `check_palette.py` | 組み込みの色表の全符号を ezdxf・ezjww・ezsxf の固定版と照らす |
| `test_ezsxf.py` | 合成 P21 の追加点のレイヤ所属と、同じ番号を持つ合成 SFC の各要素の形・種類・レイヤ・出所・欠落を個別に変え、`check_ezsxf.py` が食い違いを検出することを確かめる。SFC の作図部品では、名前・位置・X/Y 別の倍率・回転と各フィールドの欠落も変える。合成 P21 の画像枠と折れ線の取り違え、枠のない画像の作図グループの診断の欠落、引数の中にコメントを持つ文の実体のレイヤの違いも検出することを確かめる |
| `test_source_kinds.py` | キットの読みの要素の種類を変え、`check_ezdxf.py`・`check_acadsharp.py`・`check_ezjww.py` が、形を返さない要素の種類の違いを検出することを確かめる。JWW では、文字と画像の範囲の取り違え、描かない文字を要素にした読み、診断の欠落も検出することを確かめる。DWG は `acadsharp-dump.json` があるときだけ確かめる |
| `pdfjs/` | `@zumen-jp/view2d` の PDF アンダーレイのブラウザーテストが使う固定版の pdf.js。手順は [README](pdfjs/README.md) |
| `geoid/` | ジオイドの格子の補間を、国土地理院のジオイド高計算サービスか内挿計算プログラムの結果と照らす（#438）。利用者が入手したモデルで、`cargo xtask geoid` を使う。手順は [README](geoid/README.md) |
| `datum/` | TKY2JGD・PatchJGD の手元の格子から点を選び、補正後の経緯度と補正量の有無を国土地理院の測量計算サイトと照らす（#664）。手順は [README](datum/README.md) |
| `ply/` | 公開 PDAL サンプルを ply-rs と照らし、MeshLab に渡す期待値表と実測用の様式を作る（#870）。実機の操作は利用者待ち。手順は [README](ply/README.md) |
| `e57/` | libE57Formatの公開合成立方体2件の全点・座標・RGBをpye57と照らす（#504）。実測点群とGUI表示は未確認。手順は [README](e57/README.md) |
| `saf/` | 自作の SAF 付き P2Z・SFZ を ezsxf・ZIP・XML の別実装と照らし、属性の値と結び先を確認するキットを作る（#494）。SXF ブラウザの操作は利用者待ち。手順は [README](saf/README.md) |
| `points/` | JWW・SFC・P21への点追加を外部実装と照らし、部分照合と実機待ちを分けた期待値表・実測用の様式を作る（#342）。手順は [README](points/README.md) |
| `mtext/` | 自作の MTEXT の読み・追加・置き換え・変換を ezdxf の度数と照らし、自前の往復では見えない角度の不一致を検出する（#882）。手順は [README](mtext/README.md) |
| `codepage/` | R2000 の DXF の `ANSI_874`・`ANSI_936`・`ANSI_949`・`ANSI_950`・`ANSI_1361`・`ANSI_1250`〜`ANSI_1258`・`DOS437`〜`DOS869`・`ISO8859-1` などの別名の表のすべての文字の読み・書き戻しと、割り当てのないすべてのバイト列の診断と、MTEXT の `\M+` のすべての 2 バイトを、Windows の API・ezdxf・Python の codec に照らす。DWG のヘッダーのコード・ページの番号ごとの文字と、zumen が書き戻した DXF の文字を AutoCAD 2027 に照らす（#327）。手順は [README](codepage/README.md) |
| `polyline/` | 2 頂点の自作 POLYLINE の画層・線種・色を、監査前の ezdxf の値と照らし、親だけの変更による不一致を検出する（#885）。手順と期待値は [README](polyline/README.md) |
| `express/` | buildingSMART の公開 IFC EXPRESS 3版を実行時だけ取得し、実体・明示属性・型を同じ入力から読んだ IfcOpenShell と照らす（#663）。手順は [README](express/README.md) |
| `ids/` | 公開 IFC2X3 と自作 IDS の名前の要件 6 仕様を、3 文字コードで IfcTester と照らす（#522）。手順と期待値は [README](ids/README.md) |
| `bcf/` | 自作 BCF 2.1・3.0 の編集・新規出力と外部実装の再保存を、Smino.Bcf.Toolkit と固定期待値で照らす（#522）。手順と範囲は [README](bcf/README.md) |
| `stbridge/` | ST-Bridge 2.0.2 の公開サンプルの部材・階・断面・鋼材の規格の属性と参照、部材の配置を、STBDotNet と照らす（#400）。手順は [README](stbridge/README.md) |
| `acc/` | 公開 IFC と BCF 2.1 のオフライン検証キットを作り、Autodesk Build の取り込み・書き出しを利用者が確認する（#686・#787）。手順と期待値は [README](acc/README.md) |
| `check_autocad.py` | キットの DXF・DWG を、画面のない AutoCAD（`accoreconsole.exe`）で 1 つずつ開き、監査の誤りの数と `dump.lsp` の書き出しを、zumen の読みと変更で決めた値に照らす（#683）。AutoCAD のある端末の手元でだけ流す |
| `test_check_autocad.py` | `check_autocad.py` の、流すスクリプトの組み立て、コンソールの出力と書き出しの読み、形の値への直し、寸法と表の部品の比べ方を、合成の入力で確かめる。AutoCAD がなくても流せる |
| `dump.lsp` | AutoCAD で開いた図面の画層・線種・文字スタイルの表と図形を、ハンドルごとに 1 行で書き出す。`check_autocad.py` がスクリプトに埋めて流す。キットの README の手順でも使う |

## 管理 XML の書き戻しを照らす

要領の作成例を使わずに組み立てた管理 XML を、公開操作の `delivery_apply` で更新します。7 組の符号化・BOM と LF・CRLF・CR を対象に、Python の文字コード変換と Expat で、指定箇所以外のバイト列、宣言、属性、注記・処理命令、名前空間、文字とファイル参照を照らします。新しい依存は不要です。外部 DTD は取得せず、電子納品要領の適合性の外部検証には数えません。要領の DTD での検証は、国土交通省の作成例を使う [DTD による照合](dtd/README.md)で別に行います。

```bash
cargo run -p zumen-abi --example delivery_apply_case -- --output target/verify-delivery
python xtask/verify/check_delivery_apply.py target/verify-delivery
```

2026-11-16 に Python 3.14・Expat 2.8.5 で 7 組が一致しました。Shift_JIS は Python の `cp932` で復号してから XML を読みます。再読した値・ファイル参照・DTD の名前を `delivery_check` と自作プロファイルで照らす検査は、ABI のテストと適合入力にも含めています。

## 使い方

```bash
cargo build --release -p zumen-cli
python -m pip install --only-binary :all: ezdxf==1.4.5 ezjww==0.8.1 ezsxf==0.3.10
python -I xtask/verify/make.py target/release/zumen ../zumen-verify
python -I -m unittest discover -s xtask/autocad/check316 -p 'test_*.py'
python -I xtask/autocad/check316/make.py ../zumen-verify/316/controls
python -I xtask/verify/check_ezdxf.py ../zumen-verify
python -I xtask/verify/test_dxf_layer_fields.py target/release/zumen
python -I xtask/verify/check_ezjww.py ../zumen-verify
python -I xtask/verify/check_ezsxf.py ../zumen-verify
python -I xtask/verify/test_ezsxf.py ../zumen-verify
dotnet run --project xtask/verify/acadsharp -c Release -- ../zumen-verify
python -I xtask/verify/check_acadsharp.py ../zumen-verify
python -I xtask/verify/test_source_kinds.py ../zumen-verify
```

ACadSharp のツールは、.NET 10 の SDK で動かします。ACadSharp のバージョンは、`acadsharp/packages.lock.json` で固定します。`test_source_kinds.py` は、DWG を ACadSharp のツールが書く `acadsharp-dump.json` で確かめるので、そのツールの後に流します。このファイルがないときは、DWG だけを飛ばしてそう表示します。

キットのフォルダーは、リポジトリの外に作ります。`make.py` は、前のキット（`manifest.json` がある）か空のフォルダーだけを消して作り直し、ほかのフォルダーは消さずに止まります。

毎晩の CI（`.github/workflows/nightly.yml` の `external`）が同じことを流し、キットを成果物の `verify-bundle` に置きます。検証キットの手順と期待する結果は、キットの `README.md` にあります。

#683 の追加の組には、非連動の HATCH の塗りつぶしと、利用側が線を定義する模様も含みます（#684）。膨らみを持つ閉じた折れ線と円の穴、模様の角度・尺度・線の値・種点を、DXF は ezdxf、DWG は ACadSharp と照らします。`dump.lsp` と `check_autocad.py` も同じ値を扱います。同じ組の最後の段は、記号の定義を `add_symbol` で足し、同じ `apply` の後ろの `add` で 2 つ置きます。外部ライブラリとの照合、パーサーの単体試験、AutoCAD での実行結果は分けて記録してください。

`table-cells` は、自作の R2000・R2004 の DWG の単純な文字セルを置き換えます（#684）。251 バイトの文字列と空欄も含め、セルの値・大きさ・向き・位置を ACadSharp と比べます。表示用ブロックの参照、罫線の数、MTEXT の文字と回転も確かめます。

`partial-arc-moved` は、自作公開の R2004・R2018 の弧長寸法の 4 件目（引出線のない部分弧）を X に 25、Y に −10 移します（#684）。DXF は ezdxf、DWG は ACadSharp で元の点へ同じ移動を当てて照合し、部分フラグ・角度と補助点も比べます。ezdxf の保存された測定値は同じ値、ACadSharp が点から計算し直す測定値は許容差内であることを確かめます。

#684 の表の移動には、[自作の表](../../crates/zumen-acad/tests/fixtures/README.md)を含めます。R2010・R2013・R2018 の入力に `transform` と位置だけの `replace` を当て、ACadSharp で挿入点・行と列の大きさ・セルの文字を照らします。セルの書式を編集できるかと、AutoCAD での監査・表示は、この照合に含みません。

`apply_styled_dwg_table` の 3 入力は、文書内の表スタイルと文字スタイルを参照します。入力と位置を変えた 6 出力に、ACadSharp の読取通知がないことも確かめます。参照を持たない既存の最小入力とは分け、AutoCAD の監査と表示は別に記録します。

受け取った図面で確かめるときは、`make.py` に `--inputs <フォルダー>` を足します。キットをリポジトリの中に作ろうとすると止まります。そのキットは、Git にも CI の成果物にも入れず、issue には件数と種類だけを書き、ファイルの名前と中身を書きません（[開発の進め方](../../docs/work.md)）。

## 文字とレイヤの変更を照らす

合成の適合テスト `apply_text_jww`・`apply_text_sfc`・`apply_text_p21`・`apply_text_sfz`・`apply_text_p2z` を使います。レイヤの追加・改名、文字の追加・置き換え・レイヤ変更・移動を順に当てます。段ごとに開き直した要素の ID・ハッシュ・形を比べ、文字の値・書体・色・所属レイヤを ezjww 0.8.1・ezsxf 0.3.10 で照らします。P21 は ezsxf が解析した実体の参照をたどります。圧縮形式は図面を取り出して照合し、添付を保つことも確認します。表示ソフトによる照合とは分けます。

```bash
cargo build -p zumen-abi
python -I xtask/verify/check_text_apply.py target/debug/libzumen_abi1.so ../zumen-text-verify
```

Windows はライブラリを `target/debug/zumen_abi1.dll`、macOS は `target/debug/libzumen_abi1.dylib` に替えます。外部実装の導入は上の「使い方」と同じです。

## 記号定義の配置を照らす

合成の適合テスト `drawing_metadata_formats` で、`tables` の名前を使って既存定義を配置します。書き戻した JWW・SFC・P21 のバイト列を ezjww 0.8.1・ezsxf 0.3.10 で読み、定義の参照・位置・倍率・回転・所属と、未変更の要素を照らします。P21 は実体の参照をたどります。SFC の入力は未配置の部品の警告だけを許し、配置後は警告がないことを確かめます。表示ソフトによる照合とは分けます。

```bash
python -I xtask/verify/check_symbol_apply.py bindings/conformance/cases/drawing_metadata_formats.json ../zumen-symbol-verify
```

## AutoCAD で開いて照らす

AutoCAD のある Windows の端末では、キットの DXF・DWG を、画面のない AutoCAD（`accoreconsole.exe`）で 1 つずつ開いて照らせます（#683）。承認済みの[一括実行の対象と条件](../../CONTRIBUTING.md#autodesk-の製品を一括で動かす)に従い、操作ごとの許可は待ちません。CI では流しません。

```bash
python -I xtask/verify/check_autocad.py ../zumen-verify
python -I xtask/verify/check_autocad.py ../zumen-verify --issue 683
python -I -m unittest discover -s xtask/verify -p 'test_check_autocad.py'
```

- `accoreconsole.exe` は、`--exe`、環境変数 `ZUMEN_ACCORECONSOLE`、既定の導入先（`Program Files` の `Autodesk\AutoCAD *`）の順に探す。`--issue` は、その issue のファイルと入力だけを流す（繰り返せる）。1 つの図面は 3 秒ほどで、キットの全体は 7 分ほど。
- 図面は一時フォルダーの写しを開き、`dump.lsp` を埋めたスクリプトで、書き出しと監査（`AUDIT`、直さない）を流して、保存せずに閉じる。AutoCAD は保存のたびに Windows のログイン名を図面に書く（[公開サンプルの条件](../../samples/README.md)）ので、AutoCAD が保存したファイルを作らない。
- AutoCAD のコンソールの出力は、道筋にログイン名を含むので、一時フォルダーに置いて終わりに消す。結果（キットの `autocad.json`）には、状態・数と、`dump.lsp` の書き出しから読んだ値との食い違いだけを書く。`--keep <フォルダー>` で作業のフォルダーを残せる（リポジトリの外に限る）。
- ファイルごとの状態は、開けて書き出しと監査が終わった `ok`、AutoCAD が図面を開けなかった `unopened`、`--timeout` の秒数（既定 300）で止めた `timeout`、開けたが書き出しか監査が終わらなかった `error` に分ける。`timeout` と `error` は、どこまで進んだかも残す。
- 監査の誤りの数は、AutoCAD の文の言語によらず、数だけを読む。読み違えて 0 にしないよう、初めに、監査の誤りが出る自作の図面と、出ない自作の図面を流し、0 より大きい数と 0 を読めなければ止まる。
- 終了コードは、0 が食い違いなし、1 が食い違いあり、2 が流せない（`accoreconsole.exe` がない、対照の図面で数を読めないなど）。

## 種類・操作・版ごとの確認率

[形式台帳の `level`](../../formats/README.md#確かめた度合い) は、形式と読み書きの向きごとに得たもっとも強い根拠です。一部の変更を AutoCAD で確かめても、書ける変更のすべてを確かめた割合にはなりません。実機での確認率は、次の項目を持つ一覧で別に集計します。

| 項目 | 記録すること |
| --- | --- |
| 対象 | 形式・版・要素か表の種類・公開操作。続けて当てる変更は順序も示す |
| 比べる値 | 位置・形・属性・参照・診断など、確認済みとする条件。見え方の確認は値の照合と分ける |
| 入力・実行 | 公開サンプルか合成入力の出所、作るコマンド、対象コミット、ソフトと版、実行日 |
| 結果 | 未実行・一部確認・確認済み・不一致のいずれかと、実測の件数。照らしていない値も示す |
| 根拠・残件 | 実行結果か issue の記録へのリンク。不一致と未確認の条件を引き継ぐ issue |

集計する前に、実装が書ける対象の組み合わせを一覧にして分母を決めます。分子は、その一覧で定めた値がすべて一致した「確認済み」の組み合わせだけです。既知の不一致、未実行、一部確認、候補がなく `skipped` にしたもの、入力を開けず比較できなかったものは、分子に入れません。同じ組み合わせのファイルが増えても、組み合わせの数は増やしません。対象を追加・除外したら理由を残し、前回と同じ分母での比較も示します。

このリポジトリには集計の一覧ファイルをまだ置いていません。[DWG](../../docs/formats/dwg.md#確かめた度合い)・[DXF](../../docs/formats/dxf.md#確かめた度合い)にあるファイル数は、その実行で照らした範囲を示します。形式全体や、種類・操作・版のすべてを確認済みとする数ではありません。集計するときは、固定したコミットの実装が受け付ける組み合わせを列挙して分母とし、`manifest.json` の変更・期待値と実機の記録で必須の変種まで一致した組み合わせだけを分子に入れ、記録がない組み合わせは未実行として残します。

## 照らすこと

`make.py` は、書いたファイルを zumen で読み直し、診断の件数が code と kind ごとに入力の読みより増えたら、そのファイルを `manifest.json` の `reread` に残して失敗にします。

照らすスクリプトは、どれもファイルごとに次を確かめます。

- 外部の実装が読める。書き戻したファイルで、外部の実装の監査・警告・通知が、入力より増えない。
- zumen の要素の出所（ハンドル・レコード・インスタンス）の図形が外部の実装にあり、種類と画層が同じ。DXF・DWG・JWW は、要素の種類（`kind`）と、あれば要素の形を、出所の図形の種類と比べる（`compare.py`・`check_ezjww.py` の `KINDS` と `TYPES`）。外部の実装の読みから形の値を比べない要素（ハッチング・画像の範囲・表など）も、要素の種類と形の名前を出所の図形の種類と比べる（#558。スキーマ 1.125 から、これらの要素も形を返す）。外部の実装の読みに画層があれば、zumen の要素も画層を持つ。形の値（端点・中心・半径・角度・位置・文字・尺度など）も同じ。形のフィールドは両向きに比べ、どちらかの読みにだけあるフィールドも食い違いにする。形を比べる種類の図形は、zumen の要素も形を持つ。数は、相対と絶対の誤差 1e-9 まで同じとみなす。既定の値のときに書かないフィールド（文字の幅の倍率の 1 と、傾きの 0。`compare.py` の `DEFAULTS`）は、片方の読みにだけあっても、その値が同じ誤差で既定の値と同じなら同じとみなす（計算で終わりの桁が揺れた幅の倍率 1.0000000000000002 を、小数 12 桁で書き出す `dump.lsp` は 1 として返す。#879）。zumen の読みの null（zumen の JSON は NaN と無限大を null にする）は、外部の実装の読みも null のときだけ同じとみなす。角度は、360° の違いを同じとみなす。要素の種類か形と、図形の種類の対応がなければ、表に足すよう失敗にする。
- 図形（DXF・DWG はモデル空間の図形、JWW は図形の一覧の図形、SFC は置く所のフィーチャ、P21 は用紙の並びの要素）は、どれも zumen の要素になるか、図形を移さなかったことを言う zumen の診断（`compare.py` の `LIFTED_AWAY`。`*.lift.*`・`dxf.non-planar.dropped` など）がある（黙って捨てない）。図形の一部だけを落としたことを言う診断（`PARTLY`）と、ほかの診断は数えない。`catalog/codes.toml` で落としたことを言う code（fidelity が dropped）のうち、どちらにも分けていないものが出たら、分けるよう失敗にする。診断の場所は、数を限らずに求める。
- 書き戻したファイルで、変更で決めた形と画層（`manifest.json` の `expect`）と、作り直した寸法・表の部品（`parts`、#314）が、外部の実装で読んだ値と同じ。期待する値は、zumen の読みでなく、変更そのものと変換の行列から決める。期待する形は、変更に書いたフィールドだけを比べる。寸法は測定値（42）・上書きの文字（1）と匿名ブロック（`*D<n>`）の線・円弧と `MTEXT`、表は挿入点・横の向きと匿名ブロック（`*T<n>`）の枠の線とセルの `MTEXT` を比べる。当てる候補のない段は、`skipped` としてキットに残す。
- 変更を 1 つずつ続けて当てたファイル（`make.py` の `CHAINS`、#878）は、段ごとに、書き戻したファイルを開き直して次の段を当てる。期待は段ごとに持たず、列を通して決まる終わりの値（`manifest.json` の `final`）で照らす。触って残る要素の形・画層・色（`expect`）は外部の実装で読んだ値と同じで、除いた要素（`removed`）は、zumen の読みにも外部の実装の読みにもない。動かした要素の形は、前の段で決めた形があればそれを、なければ読んだ形を、行列で写して決める。開いたままの 1 つの文書に同じ列を続けて当てたバイト列と同じか（`session`）と、入力と書いたファイルの大きさ（`sizes`）も残す。除く変更を断る図形（属性を持つ記号、DWG の切り抜きを持つ記号と弧長寸法）は、列に入れない（DXF の切り抜きを持つ記号は、拡張辞書と `SPATIAL_FILTER` も一緒に除く、#881）。
- 1 つのファイルでスクリプトが止まっても、そのファイルの食い違いにして、ほかのファイルを照らす。

形式ごとに、次を足します。

- DXF（`check_ezdxf.py`）: 読む中で流れる ezdxf の監査（`recover.readfile`）で、書き戻したファイルの誤りと直した誤りが、code ごとの件数で入力より増えない。変換したファイルには、誤りも直した誤りもなく、各 TABLE の宣言件数（70）が実件数と同じ。画層の名前は、R2007 以降を UTF-8、それより前をファイルのコード・ページで読み、ファイルの画層の表と同じ（ezdxf が読むときに足す Defpoints は除く）。比べられる種類（LINE・CIRCLE・ARC・ELLIPSE・LWPOLYLINE・POINT・TEXT・MTEXT・INSERT）のモデル空間の要素は、形を持つ。要素にならない図形は、移さなかったことを言う診断が、その図形の種類とレコードを指す（kind のない code は、レコードだけで結ぶ）。足した画層の色、色を変えた図形の色、点の表し方（$PDMODE・$PDSIZE）も比べる。
- R2004 DWG の弧長寸法: 公開 DWG に画層を足す場合（`Walls`・`外壁`、ACI 3）と元のままの場合を DXF に変換する。ezdxf で追加した画層の名前・色を読み、AutoCAD が同じ図面から保存した公開 DXF と、モデル空間の寸法 6 件の定義点・寸法値・所有者、寸法スタイルと描画ブロックの参照、ブロック内の図形 67 件の順序・値・文字、クラスの宣言、リアクター、プロキシ画像の全バイトを照合する。省いたリアクターの診断は、元の DWG にある図形のバイト範囲と照らす（#634・#641）。
- DWG（`check_acadsharp.py`）: 画層の名前、比べる形と色は DXF と同じ。弧長寸法は中心・両端・寸法線の点も比べる。ACadSharp は図形のバイトの位置を返さないので、要素にならない図形の数が、種類ごとに、移さなかったことを言う診断（kind は図形の種類。kind のない code は、その code が言いうる種類（`compare.py` の `KINDLESS`）に足す）の件数を超えないことを確かめる。そのため、ブロックの定義の中など、ほかの所の同じ種類の図形を言う診断と区別しない。キットの DWG には zumen が移さない図形がないので、この照合は受け取った図面（`--inputs`）でだけ働く（zumen は要素にしない図形を DWG に足せず、照らすための DWG を作れない）。通知は文で比べる。
- DXF・DWG を AutoCAD で開く（`check_autocad.py`）: 外部の実装の読みの代わりに、AutoCAD で開いた図面から `dump.lsp` が書き出した値を使う。監査の誤りの数が、書き戻したファイルでは入力より増えず、変換したファイルでは 0。書き戻したファイルと変換したファイルは、AutoCAD が開けなければ食い違いにし、入力は記録だけにする（AutoCAD が読み込まない公開サンプルと合成の入力がある）。AutoCAD は、図形が指すだけで表にない画層も作るので、画層の名前は、zumen が読んだ画層のすべて（定義のないものも）と比べる。形の値は、DXF・DWG のほかの照合と同じ種類を比べ、INSERT は格子と属性の値も比べる。書き戻したファイルでは、記号の定義の中に足した図形の形・画層・色・線種と、足した画層の色・線種・状態、足した線種の説明と列、足した文字スタイルのフォント・高さ・幅の倍率・傾き・向きも比べる。
  - AutoCAD が読み込むときに決め直す値は比べず、比べなかった数を結果に残す。DXF の、2 点の間に置く文字（TEXT の 72 が 3・5）の、両端揃えの高さと、フィットの幅の倍率は、AutoCAD が文字の幅から決め直す（ezdxf が書いた公開サンプルの `text_alignments.dxf` でも変わる。DWG では、ファイルの値のまま読む）。見出しの `$ACADVER` が AC1012（R13）より前か、見出しのない DXF は、AutoCAD がハンドルを振り直すので、開けるかと監査の誤りの数だけを見る。
  - 要素にならない図形を黙って捨てていないかは、ezdxf と ACadSharp の照合で確かめ、ここでは確かめない。属性の文字の位置と、画面での見え方も確かめない（accoreconsole は画面を持たない）。
  - #314 の実験のファイルは、食い違いにせず、監査を「直す」でも流して、寸法の部品（匿名のブロック）を AutoCAD が作り直したかを記録する。
  - `KNOWN` に置く既知の食い違いは、拡張データでつないだ R2007 までの段組みの MTEXT を AutoCAD が 1 つにまとめて読むこと（#174）。
- JWW（`check_ezjww.py`）: zumen のレコードの番号は、ヘッダーを 0 とし、図形の一覧の i 番目（0 から）を i + 1 とする（[JWW の読み書き](../../docs/formats/jww.md)）。要素にならない図形は、移さなかったことを言う診断が、その図形のレコードを指す（kind はクラスの名前なので比べない）。zumen が描かずに拡張に持つ文字（(0, -1000) の `名前 = 値` の設定と、`^@BM` でない `^@` で始まる文字。`docs/formats/jww.md`）は数えず、要素の出所にあれば食い違いにする。ezjww の座標は用紙の mm なので、レイヤグループの縮尺の分母を掛けて比べる。形は、線と点を比べ、線と点の要素は形を持つ。足した図形のペンの番号も比べる。キットには適合テストの線の終点 Y を NaN にした JWW も入れ、`jww.lift.invalid` の場所が 1 件あることを `PLACES` で確かめる。これで、診断とレコードを結ぶ枝を毎回通す（#548）。同じ JWW の図形の一覧を置き換えて、設定と制御の文字・描く文字・ソリッド・寸法・`^@BM` の画像を持つ JWW（`input/made-classes.jww`）も入れ、元の線の `jww.lift.invalid` の場所が 1 件あることを `PLACES` で確かめる。zumen はソリッドをハッチングの要素、`^@BM` の文字を画像の範囲の要素にし、ezjww はそれぞれ `SOLID`・`TEXT` で読む。文字と画像の範囲は、どちらも出所が `TEXT` で、ezjww の読みからは形の値を比べないので、ezjww が読んだ文字が `^@BM` で始まるときだけ画像の範囲（`underlay`）、ほかは文字（`text`）であることも比べる。`test_source_kinds.py` は、このファイルの要素の並びが変わったら失敗にし、描かない文字を要素にした読み、診断を消した読み、文字と画像の範囲の種類を入れ替えた読みを食い違いにすることを確かめる（#558）。
- SFC・P21（`check_ezsxf.py`）: zumen のレコードの番号は、`docs/formats/sxf.md` の「判定」と「レコードの区切り」で数え（AP202 と書いた P21 ではフィーチャのマーカーを読まず、zumen が読めないと言った範囲は数えない）、要素の出所の番号と同じことも確かめる。要素の種類と形が、出所のフィーチャ（SFC）か実体（P21）に合う。P21 の曲線の要素は、出所の曲線の実体（トリムした曲線は基の曲線）で決まる種類と形を持つ。
  - 黙って捨てない照合は、[SXF の読み書き](../../docs/formats/sxf.md) と `docs/formats/sxf.md` の「P21 の組み直し」の置き方で、置く所（用紙と部分図）の図形をたどる。作図グループは置いた所に広げ、表示しない複合曲線の曲線と、作図部品の定義の中身は数えない（zumen の要素の一覧にないため）。表示しない複合曲線がまとめた、曲線でないフィーチャ（文字・点マーカーなど）は、zumen が元のレコードを診断で報告するので数える（#549）。SFC は診断の kind がフィーチャの名前と同じことも確かめ、P21 はレコードだけで結ぶ（kind は組み直したフィーチャの実体の名前）。
  - SFC は、レイヤ・用紙の中にあることと、線・円・点マーカーの形、作図部品の名前・位置・X/Y 別の倍率・回転、足した図形の色（既定義色の番号）を比べる。作図部品は ezsxf の型付きの `sfig_locate` と比べ、形がない場合も失敗にする。公開サンプルとその点追加の出力、自作の構造サンプルの 3 配置を検査する。既定義シンボルの形や、作図部品の定義の中身を照合した意味には広げない。ezsxf は複合曲線を用紙に置かず、ハッチングの境界の定義として持つので、複合曲線の曲線の要素は、ezsxf の読みで表示する複合曲線（表示のフラグが 1）の曲線であることを比べる。ezsxf がフィーチャを型で読まない SFC（印が `/*SXF3` など）は、要素の種類だけを比べる。ezsxf が複合曲線を読めないか飛ばした SFC と、ハッチングの指す複合曲線がないと言った SFC は、用紙の中にあることを比べない。
  - SFC の同じ番号のフィーチャは、要素の `source.record` でそれぞれの生のフィーチャと型で読めた値に結ぶ。番号が重なる場合や、宣言以外にもマーカーがある場合は、メモリ上のコピーで DATA 節の宣言番号を一意にして ezsxf で読む。zumen が読み飛ばした範囲がある場合や、ezsxf が警告を返した場合も同じ。元の番号に戻した値を元ファイルの読みと照らして、同じ位置のフィーチャに結ぶ。ヘッダーから回復した同番号のフィーチャしか読めないときは、対応する出所がないことを報告する。型で読めなかったレコードに後続の値を当てず、要素の欠落と診断の種類・場所もレコードで比べる。用紙と作図グループについて ezsxf が返す所属はフィーチャ番号で、同じ番号では番号の単位までの照合になる（#553）。
  - P21 は、複合のインスタンスも読み、レイヤ（PRESENTATION_LAYER_ASSIGNMENT。2 つのレイヤに入れた要素は先のもの。複合曲線の曲線の要素は、複合曲線を指す曲線の表記の実体のもの）と、用紙（番号がもっとも小さい DRAWING_SHEET_REVISION の並びと、そこに置いた作図グループと表示する複合曲線）の中にあることと、参照をたどって、点の位置・回転・倍率と、線分の端点（点か媒介変数のトリム）を比べる（点マーカーの種類と色、寸法と引出線のレイヤは比べない）。同じ番号の 2 つ目のインスタンスは使わない（zumen と同じ）。画像の範囲の要素は、画像の作図グループ（属性の `$$ATRU$$番号$$名称$$画像$$` か、名前の `$$RASTER$$` の後に、ファイルの名前があるもの）の中で、最初の 4 点以上の折れ線（[SXF の読み書き](../../docs/formats/sxf.md)）から作ったことを比べる。座標を読めない点を持つ折れ線を飛ばすのは zumen の `raster` と同じ選び方で、[SXF の読み書き](../../docs/formats/sxf.md) にはない。照合側も同じ選び方をするので、この所は仕様の解釈を独立に確かめるものではない。逆の向きも比べる。画像の作図グループを用紙に置いたら、その折れ線が配置の数だけ画像の範囲の要素になる。同じ実体を別の配置では通常の折れ線にできるので、配置の数と、退化した枠を落とす `sxf.lift.invalid` の数で比べる。その折れ線がない作図グループは、定義と名前を指す `sxf.raster-frame.missing` があることを確かめる（#558）。
  - ezsxf は P21 の文字列のエスケープを戻さず、8 ビットのバイトを UTF-8 として読むので、レイヤと作図グループの名前は、ファイルのバイトから zumen と同じく戻す（エスケープを戻し、8 ビットのバイトは Shift_JIS として読む。`docs/formats/sxf.md`）。
  - Shift_JIS のレイヤ名を持つ合成 P21（`apply_p21_raw.json`）にも点を 2 つ足す。書き戻したファイルで、各点の形と、変更で決めたレイヤ「図枠」に属すことを照らす。一時コピーでレイヤの所属一覧だけから 2 点を外すと、用紙の並びと形を保っていても、各点の所属を食い違いにする（#552）。
  - ezsxf 0.3.10 は、引数の中にコメントを持つ P21 の文を読み飛ばす（警告 `salvage-record`）。zumen はその文も読むので、この警告があれば、コメントを空白にしたメモリ上のコピーを ezsxf で読み直す。元の読みの実体が値も順序も変わらずに残るときだけ、増えた文を照合に使い、その番号を結果の注記に書く。これで、その文を指す要素と、その文から置いた図形も、食い違いにせずに照らす（#558）。
  - ezsxf の警告は、code の種類で比べる。

`make.py` は、照らすための入力を作ります。どれも、役目を果たさなくなったら失敗にします（ezsxf が SFC を型で読まない、移さなかったことを言う診断の場所の数が変わる）。

- ezsxf がフィーチャを型で読む SFC（`input/made-features.sfc`）。
- zumen が要素にしない図形を 20 持つ DXF（`input/made-dropped.dxf`）。診断の場所が既定の数（16）を超えても、黙って捨てない照合が働くことを確かめる。平面の図面モデルに移さない図形（`dxf.non-planar.dropped`）も持つ。
- 外部の実装の読みから形の値を比べない要素になる図形と表を持つ R2010 の DXF（`input/made-shapeless.dxf`。名前は、これらの要素が形を返さなかったスキーマ 1.124 までのもの）。HATCH・SOLID・TRACE はハッチング、IMAGE・PDFUNDERLAY は画像の範囲の要素になる。ACAD_TABLE は表の要素になり、外部の読みが表の形を返さないので種類で比べる。要素の種類を出所の図形の種類と比べる照合を、毎晩のキットで通し、`test_source_kinds.py` は、その種類を入れ替えた読みを食い違いにすることを確かめる（#558）。キットの DWG（公開サンプル）はこれらの図形を持たないので、DWG は `test_source_kinds.py` が寸法の要素から形を外した読みで確かめる。
- 7 種の寸法（長さ・平行・半径・直径・2 線の角度・座標・弧長）と結合セルのある表（ACAD_TABLE）を持つ R2004（ANSI_932）と R2018（UTF-8）の DXF（`input/made-parts-r2004.dxf`・`input/made-parts-r2018.dxf`）。置き換えと変換で、測定値・上書きの文字・表の位置と向きと、作り直した匿名ブロック（`*D<n>`・`*T<n>`）の部品を照らす（#314）。
- 日本語の画層とその上の線を持つ R2004（ANSI_932）と R2007（UTF-8）の DXF（`input/made-japanese-r2004.dxf`・`input/made-japanese-r2007.dxf`）。変換で足す線種・画層・文字スタイルも持ち、TABLE の件数と、文字コードごとの画層の照合を確かめる。
- `$HANDSEED` のない R2000 の DXF（`input/made-seedless.dxf`）。表・ブロック・辞書は、AutoCAD が読み込むのに要る最小限（`check_autocad.py` の対照の図面と同じ）。いちばん大きいハンドルの図形を除いてから足す列（`reuse`）で、足した図形が、除いた図形のハンドルをもう一度使うことを確かめる（#878）。AutoCAD 2027 は、`$HANDSEED` のない（か、図面のハンドル以下の）R2000 の DXF を開かないので、この入力と、書き戻したファイルは、ezdxf とだけ照らす。`check_autocad.py` は、入力も開けない図面を書き戻したファイルを、開けなくても食い違いにしない。
- 置き方と黙って捨てない照合の枝を通す SFC と P21（`input/made-structure.sfc`・`input/made-structure.p21`）。作図部品・作図グループ・表示する複合曲線と表示しない複合曲線・ハッチング・文字・バルーン（P21）と、zumen が移さない半径 0 の円を持つ。P21 は、枠の折れ線がある画像の作図グループと、ない画像の作図グループ、引数の中にコメントを持つ文も持つ（#558）。SFC は、非表示の複合曲線の前にも文字・点マーカー・ハッチング・作図部品と作図グループの配置を持つ（#549）。書き戻しと変換は当てない。
  - P21 は、番号が大きい用紙とレイヤを先に書き、同じ番号の点も後に書く。採用する形・レイヤ・用紙内の所属が変わらず、採用しない実体・用紙・レイヤへの所属を診断することを確かめる（#550）。照合側も zumen と同じ選び方をするので、仕様の解釈を独立に確かめるものではない。

既知の食い違いは、スクリプトごとの `KNOWN` に、issue と当たるファイルの数と一緒に置き、失敗にしません。当たるファイルの数が変わったら（直ったか、同じ形の食い違いが増えた）失敗にして、`KNOWN` を直すことを知らせます。

## Rust と API の DXF の lower を照らす

#643 の共用部分は、合成の土木図面を Rust の `lower_to_dxf` と、`convert`・`civil_drawing` が呼ぶ API の経路で書き、ezdxf 1.4.5 で照合します。`ZUMEN_DXF_LOWER_OUT` に出力先のフォルダーを指定して、`cargo test -p zumen-abi --lib the_api_writes_what_the_rust_lower_writes` を流します。そのフォルダーを `python -I xtask/verify/test_dxf_lower.py <出力先>` に渡します。検査後は環境変数を外します。

毎晩の CI でも、同じ合成ファイルを作り、このスクリプトで照合します。

出力はこのテストが作る小さい合成図面だけです。画層・線種・用紙とモデル空間の図形・LAYOUT の値と参照、監査の誤りと修復がないことを照らします。API の形の値が持たない TEXT の位置合わせだけを比較から除き、その差が実際にあることも確かめます（#763）。API の応答と診断、ネイティブと wasm の一致は、適合テストと Rust のテストで別に確かめます。

## 外部の実装

外部の実装は、テストで別のプログラムとして動かし、成果物にも依存にも入れません。バージョンを決めて入れます。

| 形式 | 実装 | ライセンス | 扱い |
| --- | --- | --- | --- |
| DXF | [ezdxf](https://github.com/mozman/ezdxf) 1.4.5 | MIT | 照らす（`check_ezdxf.py`） |
| DWG | [ACadSharp](https://github.com/DomCR/ACadSharp) 3.8.67 | MIT | 照らす（`acadsharp/`・`check_acadsharp.py`）。.NET のツールで読み、値を JSON に書き出す |
| JWW | [ezjww](https://github.com/monozukuri-ai/ezjww) 0.8.1 | MIT | 照らす（`check_ezjww.py`） |
| SFC・P21 | [ezsxf](https://github.com/monozukuri-ai/ezsxf) 0.3.10 | MIT | 照らす（`check_ezsxf.py`） |
| BCF | [Smino.Bcf.Toolkit](https://www.nuget.org/packages/Smino.Bcf.Toolkit/3.2.0) 3.2.0 | Apache-2.0 | 自作の 2.1・3.0 の値と参照を照らす（[`bcf/`](bcf/README.md)）。外部 DLL と生成された型は同梱しない |
| PDF アンダーレイ | [pdf.js](https://github.com/mozilla/pdf.js) 6.5.438 | Apache-2.0 | `@zumen-jp/view2d` のブラウザーテストで使う（`pdfjs/`） |
| LAS | [laspy](https://github.com/laspy/laspy) 2.7.0 | BSD-2-Clause | 非圧縮 LAS のヘッダーと全点を照らす（[`laspy/`](laspy/README.md)）。NumPy 2.5.5 を別に導入 |
| JPEG（Exif・XMP） | [Pillow](https://github.com/python-pillow/Pillow) 13.0.0 | MIT-CMU | 公開サンプルと合成の写真の画素数・Exif・GPS と、Pillow が取り出した XMP を Expat で読んだ値を照らす（[`photo/`](photo/README.md)） |
| 電子納品の管理ファイル・ボーリング交換用データ | [lxml](https://lxml.de/) 6.1.3 | BSD-3-Clause | 国土交通省の作成例を要領の DTD で検証させ、要素の木・ボーリングの値と、値を置き換えた書き戻しの妥当性を照らす（[`dtd/`](dtd/README.md)）。作成例と DTD は転載が禁じられているので取得も同梱もせず、手元で流す |
| GeoJSON | [Shapely](https://github.com/shapely/shapely) 2.2.0 | BSD-3-Clause | GeoJSON の書き出しの妥当性（GEOS）・回転方向・座標・属性と、7 種の図形の読みを照らす（[`shapely/`](shapely/README.md)）。NumPy 2.5.5 を別に導入 |
| TIFF・GeoTIFF | [Pillow](https://github.com/python-pillow/Pillow) 13.0.0・[tifffile](https://github.com/cgohlke/tifffile) 2026.12.12 | MIT-CMU・BSD-3-Clause | 各種圧縮・タイル・面分離・マルチページの PNG 画素と、GeoTIFF の外周座標・DEM 点群を照らす（[`tiff/`](tiff/README.md)）。NumPy 2.5.5 を別に導入 |

次のものは使いません。

- LibreDWG などの GPL の実装。ソースも読みません（`AGENTS.md`）。
- ODA File Converter・DWG TrueView など、使うのに規約への同意が要るツール。入れること自体が、利用者を待つもの（[開発の進め方](../../docs/work.md)）。

## 既定の色表を照らす

`builtin:cad-v1` の ACI 255 色・SXF 16 色・JWW 26 色を、MIT の ezdxf 1.4.5・ezsxf 0.3.10・ezjww 0.8.1 と照らします。バージョンと全符号の一致を確認し、符号の不足や余分な解決も失敗にします。JWW は新しい文書の画面色だけを取り出し、テンプレートのファイルを保存しません。Autodesk の付属ファイルは使いません。出所と同梱する許諾は [`zumen-drawing/NOTICE`](../../crates/zumen-drawing/NOTICE) にあります。

```powershell
cargo run -p zumen-drawing --example palette > "$env:TEMP/zumen-palette.txt"
$env:UV_PYTHON_DOWNLOADS = 'never'
uv run --no-project --python 3.14 --with ezdxf==1.4.5 --with ezjww==0.8.1 --with ezsxf==0.3.10 python -X utf8 xtask/verify/check_palette.py "$env:TEMP/zumen-palette.txt"
```

ネイティブと wasm の応答の一致は、別に適合テストの `palette.json` で確かめます。ここでの比較は、固定した色表の数値の一致であり、利用者が変えた画面色やアプリの描画結果の一致を意味しません。

### 同じ apply 内の表の参照

`apply_batch_tables_case` に `-- --output <出力先>` でリポジトリ外のフォルダーを指定すると、DXF・DWG・JWW・SFC・P21 の合成出力も保存します。DWG 3 件を `manifest.json` の `files` に `format: "dwg"` と `path` で列挙し、上の ACadSharp のツールを流してから、`python -I xtask/verify/check_batch_tables.py <出力先>` で照らします。ezdxf は 1.4.5 を使います。

DXF では線種のパターン・新しいレイヤと線種への参照・TEXT の文字スタイルの置き換え・LEADER の寸法スタイルを検査します。DWG の R2000・R2004・R2018 では、新しいレイヤ・線種・文字スタイルへの参照を ACadSharp の読みと照らします。Jw_cad・SXF ブラウザ・AutoCAD での表示確認はこの検査に含めません。

## 空の DXF を照らす

`create` の既定値と全単位、そこへ `apply` で線・円・文字・レイヤを追加した出力を、ezdxf 1.4.5 で照らします（#857）。出力先はリポジトリ外に置きます。

```sh
cargo run -p zumen-abi --example create_case -- --output <出力先>
uv run --no-project --python 3.13 --with ezdxf==1.4.5 python -I xtask/verify/check_create.py <出力先>
```

書いたバージョン・単位・既定の表、レイアウトの参照、図形の種類と座標・文字・レイヤを比べ、監査の誤りと修復がないことを確かめます。この照合は、適合テストによるネイティブと wasm のバイト列の一致とは別です。AutoCAD での表示はこの手順に含めません。

## 新しい P21・JWW を照らす

`cargo run -p zumen-abi --example convert_cad_case -- --output <リポジトリ外の出力先>` で、合成 DXF からの変換と再読を検査し、出力を保存します。`check_convert_cad.py <出力先>` は ezjww 0.8.1・ezsxf 0.3.10（どちらも MIT）で、図形の値と文字・表の参照を照らします。入力はすべて自作で、外部のひな形や付属ファイルは使いません。

P21 の文字列のエスケープは既存の検証用の関数で戻します。JWW の線種の列は外部 API が返さず、外部照合は番号まで、自前の再読は長さの列までです。実機表示と規格全体の適合はこの検査に含めません。

```powershell
uv run --no-project --python 3.13 --with ezjww==0.8.1 --with ezsxf==0.3.10 python -X utf8 xtask/verify/check_convert_cad.py <出力先>
```

### DXF の水平な直線寸法を P21 で確かめる

ezdxf 1.4.5 で、ミリメートルの DXF R2018 に 1,000 mm の直線寸法を作ります。2 件のうち一方は測定値を表示し、もう一方は表示を「995」に上書きします。A3 の用紙には 1:10 のビューを置きます。次のコマンドはネイティブ CLI と図面用 wasm をビルドし、同じ DXF を両方に渡します。Windows では CLI の末尾に `.exe` を付けます。

```sh
cargo build --locked -p zumen-cli --bin zumen
cargo build --locked --release -p zumen-abi --target wasm32-unknown-unknown --no-default-features --features drawing
uv run --no-project --python 3.13 --with ezdxf==1.4.5 --with ezsxf==0.3.10 python xtask/verify/dimensions/check.py --cli target/debug/zumen --wasm target/wasm32-unknown-unknown/release/zumen_abi1.wasm --out ../dimension-check
```

検査は `convert_estimate` と `convert` の出力数・ハッシュ・診断、寸法の出所と変更理由を比べます。モデルのメモリ予算が 0 のときは失敗し、同じ宛先で再試行できます。ネイティブと wasm では応答と P21 のバイト列を照合します。`--out` に新しいフォルダーを渡すと、実機で開く DXF・P21 と変換記録が残ります。省略すると一時ファイルで検査します。

独立した再読では ezsxf 0.3.10 の厳格な読み取りを使い、用紙から部分図をたどって `LINEAR_DIMENSION` が 1 件あることを確認します。モデル上の定義点は (0, 0)・(1,000, 0) mm、寸法線は Y = 100 mm です。用紙上の定義点は (70, 90)・(170, 90) mm です。表示「1000」または「995」を指す寸法文字の関係も比べます。両端の矢印については、元の寸法を出所とする見積もりの明細に始端と終端の省略が 1 件ずつあり、P21 に端末記号が 0 件であることを確認します。
