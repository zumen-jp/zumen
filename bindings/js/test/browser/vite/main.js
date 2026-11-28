import { load, loadModules } from "@zumen-jp/zumen";
import { createOpfsCache, createWorkerPool } from "@zumen-jp/zumen/browser";
import { wasmUrls } from "@zumen-jp/zumen/wasm";

const modules = loadModules({
  drawing: () => fetch(wasmUrls.drawing),
  bim: () => fetch(wasmUrls.bim),
  civil: () => fetch(wasmUrls.civil),
  pointcloud: () => fetch(wasmUrls.pointcloud),
});

window.bundled = {
  urls: wasmUrls,
  async openDrawing() {
    const bytes = new TextEncoder().encode("0\nSECTION\n2\nENTITIES\n0\nLINE\n10\n0\n20\n0\n11\n1\n21\n1\n0\nENDSEC\n0\nEOF\n");
    const opened = await modules.open("line.dxf", bytes);
    try {
      return opened.response.result.format;
    } finally {
      opened.session.close();
    }
  },
  async ops(name) {
    const zumen = name === "all" ? await load(fetch(wasmUrls.all)) : await modules.get(name);
    const session = zumen.open();
    try {
      return session.call({ v: 1, op: "capabilities" }).result.ops;
    } finally {
      session.close();
    }
  },
  async runBrowserFeatures() {
    const bytes = new TextEncoder().encode("0\nSECTION\n2\nENTITIES\n0\nLINE\n10\n0\n20\n0\n11\n1\n21\n1\n0\nENDSEC\n0\nEOF\n");
    const cache = createOpfsCache({ namespace: "zumen-bundle-check" });
    await cache.clear();
    const pool = createWorkerPool(() => fetch(wasmUrls.drawing), { concurrency: 2 });
    try {
      const first = await cache.getOrCompute({ input: bytes, kind: "scene", options: { from: "space/0" } }, async () => {
        const res = await pool.run({
          inputs: { "line.dxf": bytes },
          calls: [
            { request: { op: "open", input: "line.dxf", doc: "line.dxf" } },
            { request: { op: "scene", doc: "line.dxf", from: "space/0" }, take: true },
          ],
        });
        return { blob: res.blob, meta: res.response.result };
      });
      const second = await cache.getOrCompute({ input: bytes, kind: "scene", options: { from: "space/0" } }, async () => {
        throw new Error("cache miss");
      });
      await cache.clear();
      return {
        firstHit: first.hit,
        secondHit: second.hit,
        stored: first.stored,
        sameSize: first.value.blob?.byteLength === second.value.blob?.byteLength && (first.value.blob?.byteLength ?? 0) > 0,
      };
    } finally {
      pool.dispose();
    }
  },
};
