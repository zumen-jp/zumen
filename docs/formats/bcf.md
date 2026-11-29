# BCF

BCF（BIM Collaboration Format）の bcfzip を [レビューの文書](review.md) と相互に変換します。XSD は同梱しません。

## 読み書き

- `bcf_read` は `bcf.version` の `VersionId` で 2.1 と 3.0 を判別する。topic を指摘、comment をコメント、viewpoint を 3D の場所に写す。Guid は小文字にそろえる。対応表にない状態は `open` とし、元の文字列を `status_label` に残す。
- `bcf_write` の版は、引数、元の bcfzip の版、3.0 の順に選ぶ。元と違う版への書き戻しは `bcf.conversion.unsupported` で断る。別の版を新しく作るときは元の bcfzip を渡さない。
- `bcf_read`・`bcf_write` は `unit`（`millimeter`・`centimeter`・`meter`・`inch`・`foot`）で BCF の m 座標・平行投影の尺度・切断面（`ClippingPlanes`）を文書単位と換算する。`unit` 省略時は後方互換のため m として扱い、`unknown` やカメラ単位との食い違いは `bcf.unit.unsupported`、非正・非有限の視野角や幅・縦横比・ゼロまたは平行なベクトル・ゼロ法線の切断面は `bcf.camera.invalid` で拒否する。
- 同じ Guid の変えていない topic は元のフォルダーをそのまま書く。変えた topic でも未知の要素・属性、文書の参照、変えていないコメントと viewpoint を残す。カメラを変えた viewpoint は新しいファイルにし、合わなくなったスナップショットを引き継がない。
- [XML の規則](xml.md)で UTF-16 の部品も読む。元の markup が UTF-8 でない topic を変更すると、未知の要素と属性を保って書き戻せないため、`bcf.encoding.unsupported` で止める。変更しない topic は、Shift_JIS・UTF-16 とも原本のまま書く。
- 書けない場所・図形・要素・照合の由来は診断にする。作者や日時などの必須値は呼び出し側から受け取り、補った値を報告する。値が足りなければ失敗する。
- 3.0 は `AspectRatio` を読み書きして任意の縦横比を往復保持し、平行投影では `ViewToWorldScale = width_m / aspect_ratio` を換算する。3.0 で `AspectRatio` が欠落または非正のときは `bcf.aspect-ratio.dropped` を出して推測しない。2.1 は仕様上 `AspectRatio` を持たないため、コメントの本文が空でも書き、縦横比の付いたカメラを書き出すときは縦横比を省いて `bcf.aspect-ratio.dropped`（`reason: "bcf-2.1"`）を報告する。元がないとき、2.1 は拡張を省き、3.0 は書き出した値から `extensions.xml` を作る。往復と欠落の診断は[適合テスト](../../bindings/conformance/cases/bcf.json)および[縦横比と単位の適合テスト](../../bindings/conformance/cases/bcf_aspect_units.json)で確かめる。

## 確かめた度合い

自作の UTF-16LE・UTF-16BE と Shift_JIS の markup で、未変更の topic のバイト保持と、題を変えたときの保存拒否を検査します。UTF-8 の未知の要素・属性の保持も既存の回帰テストで確かめます。外部ツール生成の BCF を基にした文字コード変種と未知 XML の読み取り・保持照合は下の `#956` の記録にあります。

| 形式 | 向き | 段 |
| --- | --- | --- |
| `bcf` | 読み | `external` |
| `bcf` | 書き | `external` |

段の意味は[形式台帳の書き方](../../formats/README.md#確かめた度合い)に、根拠は[形式と権利の一覧](README.md#format-bcf)にあります。自作 BCF 2.1 の編集出力と 2.1・3.0 の新規出力（`m`・1:1 および `mm`・16:9・4:3・切断面付き）を Smino.Bcf.Toolkit 3.2.0 で読み、指摘・コメント・視点の GUID と参照・値、透視と平行のカメラ（縦横比・尺度を含む）、切断面、選択要素、可視性、画像を固定期待値と照らしました。5 ファイル・20 指摘（外部再保存を含め延べ 40 指摘）の範囲と、比較器の反例は[検証キット](../../xtask/verify/bcf/README.md)に記録しています（#522・#949）。

- 2026-11-28（#949）に、mm 単位・16:9・4:3 の透視・平行投影カメラと切断面（`ClippingPlanes`）・選択・可視性を含む BCF 2.1・3.0 の新規出力および外部再保存（`mm-aspect-2.1`・`mm-aspect-3.0`）を Smino.Bcf.Toolkit 3.2.0 と `bcf_read`（`unit: "millimeter"`）で照合し、カメラ位置・方向・視野角・`ViewToWorldScale`・`AspectRatio`・切断面の一致と 2.1 の `bcf.aspect-ratio.dropped` 報告を確認した（`xtask/verify/bcf/check.py` 全 5 ケース・`test_check.py` 29 テスト PASS）。また、ネイティブと `wasm32-unknown-unknown` の適合テスト（`bindings/conformance/cases/bcf_aspect_units.json`）で全 5 単位（`mm`・`cm`・`m`・`inch`・`foot`）と任意縦横比・異常系のハッシュ一致を確認した。
- 2026-11-28（#956）に、Smino.Bcf.Toolkit 3.2.0 で新規生成した BCF 2.1・3.0 および Apache-2.0 の公開第三者 BCF サンプル 2 点（`samples/bcf/bcf-toolkit-super21.bcfzip`・`samples/bcf/bcf-toolkit-super30.bcfzip`）の読み取りを `xtask/verify/bcf/read_external.py` で照合した（全 14 ケース・比較器 6 テスト PASS）。切断面（`ClippingPlanes`）、6 桁・8 桁 ARGB 色（`Coloring`）、可視性例外（`DefaultVisibility` + `Exceptions`）、文書参照（2.1 `DocumentReference`・3.0 `DocumentReferences`）、独自 `TopicStatus`（`status_label`）、未知 XML 要素・属性の読み取りと編集後の保持、文字コード変種（UTF-8 BOM・UTF-16LE BOM・UTF-16BE BOM・Shift_JIS）の読み取り一致と非 UTF-8 編集拒否（`bcf.encoding.unsupported`）を確認した。BIM 製品の表示と製品から書き出した BCF の再読は未確認。
- 2026-11-16 に buildingSMART/BCF-XML の `release_3_0` を調べた。根の LICENSE は CC BY-ND 4.0 で、個々の例の別の許諾は未確認のため、buildingSMART の公開 BCF の例は収録していない。代わりに Apache-2.0 の `bimspot/bcf-toolkit` 試験アーカイブ 2 点を `samples/bcf/` に収録した（本文は `licenses/bcf-toolkit-Apache-2.0.txt`）。
- Autodesk Build の取り込み・書き出しには、[オフラインの検証キット](../../xtask/verify/acc/README.md)を使う（#686・#787）。公開 IFC の要素に合う BCF 2.1 を作り、題・状態・コメントを書き戻して、選択要素・カメラ・画像の保持を zumen で読み直す。Autodesk Build は合成した 4 件すべてを取り込んだ。題・説明は一致し、コメントには作者の表記が加わった。状態は Open・Resolved が未完了、Closed が完了になった。4 件とも元の画像が添付とサムネイルになった。検証 01 と 04 は壁のピンを確認した。[4 件の取り込み結果](https://github.com/zumen-jp/zumen/issues/686#issuecomment-6943687042)。

### Autodesk Build の書き出し

2026-11-29 に検証 01〜04 を Autodesk Build の指摘一覧で選び、通知から BCF 2.1 を取得しました。`bcf_read` は 4 件を読み、診断は 0 件でした。検証キットによる元の値との比較は 32 項目のうち 11 項目が一致し、21 項目に差がありました。

| 項目 | 4 件の書き出しを再読した結果 |
| --- | --- |
| 件名・説明 | 4 件とも一致 |
| 状態 | 元の `Open / Resolved / Closed / Open` が `open / open / closed / open` になった。既定の対応表は大文字・小文字を区別するため、再読時の状態は 4 件とも `open`、元の小文字の文字列は `status_label` に残った |
| コメント | 各 1 件が 3 件になった。元のコメント本文を含むコメントが各指摘に残った |
| 視点・画像 | 各 1 視点が 3 視点になった。12 視点すべてで元と透視カメラの位置・方向・上方向・視野角が一致した。各指摘の PNG は 2 ファイルになり、8 枚とも対応する元画像とバイトが一致した |
| 選択要素 | 検証 01〜03 の選択は書き出した 3 視点ともに含まれなかった。選択がなかった検証 04 も空だった |

製品内のピンを画面で確認した範囲は検証 01・04 です。画面のピンと、書き出した BCF の視点・選択は別々に確認しています。[照合方法](../../xtask/verify/acc/README.md)
