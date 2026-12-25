// 送られた図面を threads 版の文書エンジンで開き、形式と要素の数を返す（#965）
import { ZumenError, loadBundledThreads } from "@zumen-jp/zumen/node";

export async function POST(request) {
  const bytes = new Uint8Array(await request.arrayBuffer());
  const zumen = await loadBundledThreads({ threads: 2 });
  try {
    const session = zumen.open();
    session.push("input", bytes);
    const opened = session.call({ v: 1, op: "open", input: "input", budget: { input_bytes: 10_000_000 } });
    const { doc, format } = opened.result;
    // 何も変えない変更で文書エンジンを起こし、threads を使う経路を通す
    session.call({ v: 1, op: "apply", doc, edits: [] });
    const entities = session.call({ v: 1, op: "entities", doc, limit: 1 });
    // 枠で足りず、Worker を新しく起こしていないこと
    if (zumen.extraWorkers !== 0) {
      throw new Error(`Worker を ${zumen.extraWorkers} 個、新しく起こした`);
    }
    return Response.json({ format, total: entities.result.total, threads: zumen.threads });
  } catch (error) {
    if (error instanceof ZumenError) {
      return Response.json({ status: error.status, diagnostics: error.response?.diagnostics ?? [] }, { status: 422 });
    }
    throw error;
  } finally {
    zumen.terminate();
  }
}
