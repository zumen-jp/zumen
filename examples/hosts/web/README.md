# Web（Vite・Next.js）からの連携例

ブラウザー（Vite などのバンドラー）とサーバー（Next.js App Router・Node.js 24 以降）のそれぞれで、公開 npm パッケージだけを使って図面を開く例です。

## 導入

ブラウザーの 2D 表示まで含める場合は次を導入します（3D 表示には `@zumen-jp/view3d`、React フックには `@zumen-jp/react` を追加します）。

```bash
npm install @zumen-jp/zumen @zumen-jp/view2d
```

Next.js のサーバー側で子プロセス分離（`openProcess`）を使う場合は、サーバー環境に `zumen` CLI を配置して環境変数 `ZUMEN_CLI` にパスを指定します。

## 構成

| ファイル | 対象 | 実行の形態 |
| --- | --- | --- |
| [vite-viewer.mjs](vite-viewer.mjs) | Vite などのブラウザーアプリ | `wasm`（`@zumen-jp/zumen/wasm` の `wasmUrls` で分割版 wasm を遅延取得、`createOpfsCache` と `@zumen-jp/view2d` の WebGPU 表示を併用） |
| [nextjs-route.mjs](nextjs-route.mjs) | Next.js App Router（Node.js ランタイム） | `process`（`@zumen-jp/zumen/node` の `openProcess` で `zumen serve --stdio` を起動。wasm を使う場合は `loadBundled` を要求ごとに呼び、webpack ビルドでは `serverExternalPackages: ["@zumen-jp/zumen"]` を設定） |
| [node-process-check.mjs](node-process-check.mjs) | Node.js 24 の単体検証 | `process`（`openProcess` の動作確認用スクリプト） |

## 実行と期待値

Node.js 24 以降で `openProcess` の経路を手元で確かめられます。

```bash
node examples/hosts/web/node-process-check.mjs target/debug/zumen samples/dwg/zumen-layout-r2000_ascii.dxf
```

Windows では `target/debug/zumen.exe` を渡します。公開サンプル `samples/dwg/zumen-layout-r2000_ascii.dxf` に対して、`examples/tier3/expected.txt` と同じ次の 2 行が出力されます。

```text
format dxf
entities 2
```

Vite と Next.js（Turbopack・webpack）の実バンドル確認手順は [bindings/js/README.md](../../../bindings/js/README.md#テスト) にあります。
