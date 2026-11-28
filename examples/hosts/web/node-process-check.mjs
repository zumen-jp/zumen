// Node.js 24 から `@zumen-jp/zumen/node` の `openProcess` で `zumen serve --stdio` を呼ぶ検証スクリプト。
// 公開パッケージ導入済みの環境では `@zumen-jp/zumen/node` を、リポジトリ直下の手元検証では
// `bindings/js/src/node.js` を使って同じコード経路を実行する。
//
// 使い方:
//   node examples/hosts/web/node-process-check.mjs <zumen CLI のパス> <図面ファイル>

import { readFileSync } from "node:fs";
import { basename } from "node:path";

async function loadNodeBinding() {
  try {
    return await import("@zumen-jp/zumen/node");
  } catch {
    return await import("../../../bindings/js/src/node.js");
  }
}

const [cliPath, drawingPath] = process.argv.slice(2);
if (!cliPath || !drawingPath) {
  console.error("使い方: node node-process-check.mjs <zumen CLI のパス> <図面ファイル>");
  process.exit(2);
}

const { openProcess } = await loadNodeBinding();
const bytes = readFileSync(drawingPath);
const name = basename(drawingPath);

const session = await openProcess(cliPath, { v: 1 }, { timeoutMs: 60_000 });
try {
  await session.push(name, bytes);
  const opened = await session.call({
    v: 1,
    op: "open",
    input: name,
    budget: { input_bytes: 64 * 1024 * 1024, decoded_bytes: 256 * 1024 * 1024 },
  });
  const entities = await session.call({
    v: 1,
    op: "entities",
    doc: opened.result.doc,
    limit: 1,
  });
  console.log(`format ${opened.result.format}`);
  console.log(`entities ${entities.result.total}`);
} finally {
  await session.close();
}
