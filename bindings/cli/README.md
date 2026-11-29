# CLI と MCP のサーバー

zumen のコアを同じプロセスで動かす実行ファイル `zumen` です（[API のスキーマ](../../schema/README.md)）。API と同じ要求と応答（[schema/messages.json](../../schema/messages.json)）を、書き換えずに運びます。

- crates.io の `zumen-cli`（`cargo install zumen-cli`）・Homebrew tap（`brew install zumen-jp/tap/zumen`）で配り、対象ごとの実行ファイルを GitHub の Release に置きます（[配布の手順](../../xtask/release/README.md)）。
- 依存はワークスペースの crate だけです。引数は標準ライブラリで読み、JSON-RPC と MCP も自前で書きます。
- `src/tools.json`（MCP の op のツールの一覧）は、`schema/messages.json` から `cargo xtask codegen` で生成します。手で直さないでください。

## 使い方

```bash
cargo build -p zumen-cli
target/debug/zumen capabilities
target/debug/zumen entities samples/dxf/text_alignments.dxf --limit 2 --fields '["bbox"]'
target/debug/zumen call --input a.dxf=samples/dxf/text_alignments.dxf request.json
```

| コマンド | 中身 |
| --- | --- |
| `zumen call [--input 名前=ファイル]... [--options 設定] [--blobs フォルダー] <要求のファイル \| ->` | 要求の JSON をそのまま渡す |
| `zumen <op> [ファイル] [--フィールド 値]... [--blobs フォルダー]` | ファイルを open し、その文書を `doc` に入れて op を呼ぶ。`open` と `capabilities` は、それだけを呼ぶ。値は JSON として読み、読めなければ文字列にする |
| `zumen serve --stdio` | API の関数を、標準入出力の JSON-RPC 2.0 で出す |
| `zumen serve --http [--listen アドレス:ポート]` | 同じ JSON-RPC を HTTP/1.1 で受ける。既定は `127.0.0.1:24180` |
| `zumen mcp [--stdio] [--root フォルダー]` | MCP のサーバー（標準入出力） |
| `zumen mcp --http [--listen アドレス:ポート] [--root フォルダー]` | MCP の Streamable HTTP のサーバー。既定は `127.0.0.1:24181` |
| `zumen scene-info <ファイル \| ->` | シーンの blob のセクションごとの行の数を JSON で書く |

応答の JSON を標準出力に書きます。終了コードは API の状態の値（0 `ok`・1 `failed`・2 `invalid`・3 `busy`・4 `panicked`）で、引数とファイルの誤りは 64 です。`--blobs` を書くと、応答の blobs を `<フォルダー>/<id>.<kind>` に書き出します。

## 標準入出力の JSON-RPC

1 行に 1 つのメッセージを書きます。メソッドは API の関数に 1 対 1 で当たり、セッションは 1 つです（既定の設定で作ってから始めます）。

| メソッド | 引数 | 結果 |
| --- | --- | --- |
| `session_new` | `options`（JSON の値）・`options_text`・`options_base64` のどれか。なければ既定 | `status` |
| `push` | `name` か `name_base64` と、`text`・`base64`・`path` のどれか | `status` |
| `call` | `request`（JSON の値）・`request_text`・`request_base64` のどれか | `status` と、応答の JSON を文字列のまま入れた `response` |
| `take` | `blob` | `status` と `base64` |
| `cancel` | なし | 実行中の `call` を止める |

## HTTP

`zumen serve --http` は、待ち受けたアドレスを標準出力の 1 行目に書きます。TLS と認証を持たないので、ループバックでないアドレスで待ち受けるときは、認証のある前段の後ろに置きます。

| 要求 | 中身 |
| --- | --- |
| `POST /`（`application/json`） | JSON-RPC 2.0 の 1 つのメッセージ。メソッドは標準入出力と同じで、`session_new` が返す `session` でセッションを指す。`session_close` で閉じる |
| `POST /sessions/<id>/inputs/<名前>`（`application/octet-stream`） | 本文のバイト列を入力に足す |
| `GET /sessions/<id>/blobs/<番号>` | バイナリの結果を本文で返す |

- サーバーのファイルは読みません（`push` の `path` は使えません）。
- ループバックで待ち受けるときは、`Host` がループバックの名前の要求だけを受けます。`Origin` のある要求（ブラウザー）は受けません。
- 上限: セッションは 16、入力の合計は 1 GiB、本文は 256 MiB、同時のつながりは 32。使われない時間が 10 分続いたセッションは捨てます。

## 子プロセスの形態

文書エンジンを常駐させる `zumen live --stdio` は、DXF・DWG・JWW・SXF の移動と表示の差分を固定幅のバイナリで運びます。Node.js と Electron main の `openLiveProcess`、版の確認、予算・中断と残件は[文書の IPC](live.md)にあります。

ネイティブのライブラリは、セッションの設定を `{"v":1,"engine":"process"}` にすると、この CLI を `serve --stdio` で子プロセスとして起こし、同じメッセージを送ります。実行ファイルは `process_path` で渡すか、ライブラリと同じフォルダーに置きます。子プロセスのメモリには 8 GiB の上限を付けます（Linux と Windows。macOS では付けられません）。

### Cargo feature と子プロセス用の軽量 CLI

`zumen-cli` の既定の feature は `default = ["http", "mcp"]` です。HTTP サーバー（`serve --http`・`mcp --http`）は `http`、MCP サーバー（`mcp`）は `mcp` で切り替えます。`engine: "process"` の子プロセス用途で HTTP と MCP を外したいときは、`--no-default-features` でビルドします。内蔵の MCP ツール定義やカタログの埋め込みを除き、`serve --stdio`・`live --stdio`・`call`・短縮形の op・`scene-info` のみを含む実行ファイルを作れます。

```bash
cargo build --release -p zumen-cli --no-default-features
cargo test -p zumen-cli --no-default-features
```

無効にしたサブコマンド（`serve --http` や `mcp`）を呼ぶと、不足している feature を標準エラーに示して終了コード 64 で終了します。配布物では、既定の全部入り CLI（GitHub Release・crates.io）を標準とし、子プロセス専用の軽量バイナリが必要な利用者は上の feature 指定でソースから組み立てられます。

## コンテナーイメージ

`zumen serve --http` を非 root の最小イメージで動かすための定義を `bindings/cli/Containerfile` に置いています。ベースイメージは `gcr.io/distroless/cc-debian12:nonroot` を digest で固定し、数値の UID・GID（`65532:65532`）で実行します。`serve --http` はファイルシステムへ書き込まないため、`--read-only` と `--cap-drop=ALL` を付けて動かせます。

コンテナーのビルドコンテキストには、`manylinux_2_34`（glibc 2.34）でビルドして SBOM と照合した Linux 版 CLI・ライセンス本文・CycloneDX SBOM を `xtask/release/container.py stage` で配置します。外部からつなぐときは、認証のある HTTPS の前段の後ろに置いてください。

```bash
docker run --rm --read-only --cap-drop=ALL --security-opt=no-new-privileges \
  -p 127.0.0.1:24180:24180 ghcr.io/zumen-jp/zumen:<バージョン>
```

GHCR への公開は `release.yml` のタグ公開ジョブで行います。生成・検証手順と Homebrew tap（`zumen-jp/tap/zumen`）・winget（`zumen-jp.zumen`）の詳細は[配布の手順](../../xtask/release/README.md)にあります。

## MCP

Claude Code・Codex などへの導入手順と図面の編集例は[プラグインの使い方](../../plugins/zumen/README.md)を参照してください。

MCP 2026-07-28（状態を持たない形）と、初期化から始める前のバージョン（2025-11-25・2025-06-18・2025-03-26）に、標準入出力（`zumen mcp`）と Streamable HTTP（`zumen mcp --http`）で応えます。

- よく使う手順をまとめたツールとして、`inspect`（セッションの作成・`push`・`open`・形式に応じた要約・診断の整形を 1 回で行う）、`render_view`（範囲を自動で求めて PNG または SVG に描画する）、`describe_diagnostics`（診断やチェックの指摘を日本語または英語の文に整形する）を備えます。
- `session_new` でセッションを作り、返った名前をほかのツールの `session` に渡します。`push` で入力を足し、`open` で文書にしてから、`drawing`・`entities`・`scene` などの op のツールを呼びます。`take` は、`render` で作った PNG を MCP の画像のブロック（`type: "image"`・`image/png`）で、SVG を `image/svg+xml` のリソースで、ほかを `application/octet-stream` のリソースで返します（`path` を書けば `--root` の中の新しいファイルに書きます）。
- op のツールは、1 つ目の文字の内容にコアの応答の JSON を書き換えずに返し、診断やチェックの指摘があれば 2 つ目の文字の内容に内蔵の日本語カタログで組み立てた文を添えます。API の状態は結果の `_meta` の `io.github.zumen-jp/status` に入れます。
- ファイルは `--root` の中だけを読み書きします。`--root` がなければ、ファイルを使いません。
- リソースとして、メッセージのスキーマ（`zumen://schema/messages.json`）とカタログ（`zumen://catalog/ja.json`・`en.json`）を出します。blob は `zumen://<セッション>/blobs/<番号>` で読め、PNG と SVG の MIME 型も保ったまま次の op までは何回でも読めます。
- プロンプト（`prompts/list`・`prompts/get`）で、図面の確認（`inspect-drawing`）・編集（`edit-drawing`）・DXF への変換（`convert-dxf`）・プロファイルのチェック（`check-drawing`）・IFC のチェック（`check-bim`）の定石を案内します。
- 要求の `_meta` に `progressToken` があれば、ツールが終わるまで 5 秒ごとに進み具合を通知します。

`zumen mcp --http` は待ち受けたアドレスを標準出力の 1 行目に書き、`POST /` と `POST /mcp`（`application/json`）で JSON-RPC 2.0 の 1 つのメッセージを受けます。通知には `202 Accepted`、`GET` と `DELETE` には `405 Method Not Allowed`（`Allow: POST`）を返します。`2026-07-28` の要求では `MCP-Protocol-Version`・`Mcp-Method`・`Mcp-Name` を確かめ、`Accept` に `text/event-stream` があり `progressToken` が付いた要求は進み具合と結果を SSE（`text/event-stream`）で流します。`Host`・`Origin` の検査と上限は `serve --http` と同じで、外部からつなぐときは認証のある HTTPS の前段の後ろに置きます。

クライアントの設定の例です。

```json
{ "mcpServers": { "zumen": { "command": "/path/to/zumen", "args": ["mcp", "--root", "/path/to/drawings"] } } }
```

## テスト

```bash
cargo test -p zumen-cli
```

`tests/conformance.rs` は、[適合テスト](../conformance/README.md)の組を `zumen serve --stdio`・`zumen serve --http`・`zumen mcp`・`zumen mcp --http`・子プロセスの形態を通して流し、ハッシュの一覧が `hashes.txt` と一致することを確かめます。MCP は、ツールで表せる組だけを流します。

`wasm32-wasip1` に向けても作れます（`cargo build -p zumen-cli --release --target wasm32-wasip1`）。WASI にはスレッドがないので、`serve --stdio` は要求を 1 行ずつ順に処理し、処理の途中の `cancel` は受けません。毎晩の CI は、WASI の上の `serve --stdio` と、ネイティブの `zumen call`・`serve --stdio`・`serve --http` で適合テストを流します（`../conformance/cli.mjs`）。
