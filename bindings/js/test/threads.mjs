// node bindings/js/test/threads.mjs <threads 版の wasm（wasm32-wasip1-threads で組んだもの）>
// threads 版を worker_threads で読み込み、threads を 4 にしたセッションと 1 にしたセッションの応答が同じことを確かめる（#965）。
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { ThreadedZumen, ZumenError, loadThreads, threadsSupported } from "../src/node.js";

const wasm = process.argv[2];
if (!wasm) {
  throw new Error("使い方: node test/threads.mjs <threads 版の wasm>");
}
const module = await WebAssembly.compile(await readFile(wasm));
const samples = new URL("../../../samples/", import.meta.url);

function manyLines(count) {
  let text = "0\nSECTION\n2\nENTITIES\n";
  for (let i = 0; i < count; i += 1) text += `0\nLINE\n8\nL${i % 7}\n10\n${i}\n20\n0\n11\n${i}\n21\n10\n`;
  return Buffer.from(text + "0\nENDSEC\n0\nEOF\n");
}

const inputs = [
  ["many.dxf", manyLines(20000)],
  ["points.dwg", await readFile(new URL("dwg/zumen-points-a-r2000.dwg", samples))],
  ["geometry.jww", await readFile(new URL("jww/ezjww-geometry.jww", samples))],
];

/** 同じ要求を 2 つのセッションに渡し、応答が同じことを確かめて返す */
function same(a, b, request) {
  const text = (session) => {
    try {
      return new TextDecoder().decode(session.callBytes(JSON.stringify(request)));
    } catch (error) {
      if (!(error instanceof ZumenError) || error.status !== "failed") throw error;
      return new TextDecoder().decode(error.bytes);
    }
  };
  const left = text(a);
  assert.equal(left, text(b), JSON.stringify(request));
  return JSON.parse(left);
}

test("Node.js では threads 版を動かせる", () => {
  assert.equal(threadsSupported(), true);
});

test("threads の数に依らず、文書エンジンの応答が同じ", async () => {
  const zumen = await loadThreads(module, { threads: 4 });
  try {
    assert(zumen instanceof ThreadedZumen);
    assert.equal(zumen.threads, 4);
    for (const [name, bytes] of inputs) {
      const four = zumen.open();
      const one = zumen.open({ v: 1, threads: 1 });
      for (const session of [four, one]) {
        session.push(name, bytes);
        assert.equal(session.call({ v: 1, op: "open", input: name }).result.doc, name);
      }
      same(four, one, { v: 1, op: "apply", doc: name, edits: [] });
      const items = same(four, one, { v: 1, op: "entities", doc: name, fields: ["hash"], limit: 3 }).result.items;
      assert(items.length > 0, name);
      const [{ id, hash }] = items;
      // 形式によって断られる変更もある。断られたときも、診断が同じことを確かめる
      const steps = [
        { edits: [{ kind: "transform", id, hash, matrix: [1, 0, 5, 0, 1, 7] }] },
        { edits: [{ kind: "add", place: "space/0", geometry: { shape: "line", start: [0, 1], end: [10, 1] } }] },
        { edits: [{ kind: "remove", id: items[1]?.id ?? id, hash: items[1]?.hash ?? hash }] },
      ];
      let applied = 0;
      for (const step of steps) {
        if (same(four, one, { v: 1, op: "apply", doc: name, ...step }).result) applied += 1;
        same(four, one, { v: 1, op: "drawing", doc: name });
        same(four, one, { v: 1, op: "entities", doc: name, fields: ["kind", "layer", "bbox", "hash", "geometry"], limit: 20 });
      }
      assert(applied >= 2, name);
      four.close();
      one.close();
    }
    // 先に起こした枠（threads + 2）で足り、Worker を新しく起こさない
    assert.equal(zumen.extraWorkers, 0);
  } finally {
    zumen.terminate();
  }
});

test("枠がなくても、Worker を新しく起こして動く", async () => {
  const zumen = await loadThreads(module, { threads: 3, pool: 0 });
  try {
    const session = zumen.open();
    session.push("many.dxf", inputs[0][1]);
    assert.equal(session.call({ v: 1, op: "open", input: "many.dxf" }).result.doc, "many.dxf");
    assert.equal(typeof session.call({ v: 1, op: "apply", doc: "many.dxf", edits: [] }).result.hash, "string");
    assert(zumen.extraWorkers > 0);
    session.close();
  } finally {
    zumen.terminate();
  }
});

test("threads の範囲を確かめる", async () => {
  await assert.rejects(loadThreads(module, { threads: 0 }), RangeError);
  await assert.rejects(loadThreads(module, { threads: 257 }), RangeError);
  await assert.rejects(loadThreads(module, { pool: -1 }), RangeError);
});
