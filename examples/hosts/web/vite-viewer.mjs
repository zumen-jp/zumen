// Vite などのブラウザーアプリで公開 npm パッケージだけを使って図面を 2D 表示する例。
// 導入: npm install @zumen-jp/zumen @zumen-jp/view2d

import { createOpfsCache, loadModules, readScene } from "@zumen-jp/zumen";
import { wasmUrls } from "@zumen-jp/zumen/wasm";
import { View2D } from "@zumen-jp/view2d";

const modules = loadModules({
  drawing: () => fetch(wasmUrls.drawing),
  bim: () => fetch(wasmUrls.bim),
  civil: () => fetch(wasmUrls.civil),
  pointcloud: () => fetch(wasmUrls.pointcloud),
});

const cache = createOpfsCache({
  namespace: "zumen-vite-example-v1",
  maxBytes: 128 * 1024 * 1024,
  maxEntries: 64,
});

/**
 * 選択された File を図面用 wasm モジュールで開き、View2D（WebGPU）へ描画する。
 *
 * @param {HTMLCanvasElement} canvas
 * @param {File} file
 */
export async function mountDrawingFile(canvas, file) {
  const bytes = new Uint8Array(await file.arrayBuffer());
  const viewer = await View2D.create(canvas, {
    width: canvas.clientWidth || 800,
    height: canvas.clientHeight || 600,
    pixelRatio: globalThis.devicePixelRatio || 1,
    background: "#ffffff",
    foreground: "#111111",
  });

  const { value } = await cache.getOrCompute(
    { input: bytes, kind: "scene", options: { from: "space/0" } },
    async () => {
      const opened = await modules.open(file.name, bytes);
      if (!opened) {
        throw new Error(`未対応の形式: ${file.name}`);
      }
      try {
        const drawing = opened.session.call({
          v: 1,
          op: "drawing",
          doc: opened.doc,
          budget: { input_bytes: 64 * 1024 * 1024, decoded_bytes: 256 * 1024 * 1024 },
        }).result;
        const from = drawing.spaces[0]?.id ?? drawing.sheets[0]?.id;
        if (!from) {
          throw new Error("表示できる空間または用紙がない");
        }
        const sceneResp = opened.session.call({
          v: 1,
          op: "scene",
          doc: opened.doc,
          from,
          budget: { decoded_bytes: 256 * 1024 * 1024 },
        });
        return {
          blob: opened.session.take(sceneResp.result.blob),
          meta: {
            doc: opened.doc,
            format: opened.format,
            hash: drawing.hash,
            result: sceneResp.result,
          },
        };
      } finally {
        opened.session.close();
      }
    },
  );

  const report = viewer.setScene({
    scene: readScene(value.blob),
    result: value.meta.result,
    document: {
      doc: value.meta.doc,
      format: value.meta.format,
      hash: value.meta.hash,
    },
  });
  const detach = viewer.attachInput(canvas, { wheelModifier: "ctrlOrMeta" });
  viewer.fit();

  return {
    viewer,
    report,
    dispose() {
      detach();
      viewer.destroy();
    },
  };
}
