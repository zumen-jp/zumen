// Next.js App Router のサーバー側 Route Handler（app/api/drawing/route.ts 相当）の例。
// 導入: npm install @zumen-jp/zumen と、zumen CLI 実行ファイル（環境変数 ZUMEN_CLI）
//
// `openProcess` で要求ごとに `zumen serve --stdio` を子プロセス起動するため、
// 大きな図面や壊れた入力でも Node.js サーバーのイベントループとプロセス本体を保護できる。

import { ProcessError, ZumenError, openProcess } from "@zumen-jp/zumen/node";

const DEFAULT_BUDGET = {
  input_bytes: 50_000_000,
  decoded_bytes: 256_000_000,
};

/**
 * 受け取った図面バイト列を子プロセスの CLI で開き、形式・要素数・診断を返す。
 *
 * @param {string} cliPath
 * @param {string} fileName
 * @param {Uint8Array} bytes
 * @param {{ timeoutMs?: number }} [options]
 */
export async function inspectDrawingViaProcess(cliPath, fileName, bytes, options = {}) {
  const session = await openProcess(cliPath, { v: 1 }, { timeoutMs: options.timeoutMs ?? 60_000 });
  try {
    await session.push(fileName, bytes);
    const opened = await session.call({
      v: 1,
      op: "open",
      input: fileName,
      budget: DEFAULT_BUDGET,
    });
    const doc = opened.result.doc;
    const entities = await session.call({
      v: 1,
      op: "entities",
      doc,
      limit: 1,
      budget: DEFAULT_BUDGET,
    });
    return {
      format: opened.result.format,
      entities: entities.result.total,
      diagnostics: [...(opened.diagnostics ?? []), ...(entities.diagnostics ?? [])],
    };
  } finally {
    await session.close();
  }
}

/**
 * Next.js App Router（Node.js ランタイム）の POST ハンドラー。
 *
 * @param {Request} request
 */
export async function POST(request) {
  const cliPath = process.env.ZUMEN_CLI;
  if (!cliPath) {
    return Response.json({ error: "環境変数 ZUMEN_CLI が設定されていない" }, { status: 500 });
  }
  const fileName = request.headers.get("x-zumen-filename") || "input.dxf";
  const bytes = new Uint8Array(await request.arrayBuffer());
  try {
    const summary = await inspectDrawingViaProcess(cliPath, fileName, bytes);
    return Response.json(summary);
  } catch (error) {
    if (error instanceof ZumenError && error.status === "failed") {
      return Response.json({ diagnostics: error.response?.diagnostics ?? [] }, { status: 422 });
    }
    if (error instanceof ProcessError) {
      return Response.json({ error: error.code, message: error.message }, { status: 502 });
    }
    throw error;
  }
}
