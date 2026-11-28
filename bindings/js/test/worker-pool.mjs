// 複数 Worker 並列処理プール（src/worker-pool.js）の Node.js 単体テスト（#947）。
//
// 使い方: node bindings/js/test/worker-pool.mjs [<zumen_abi1.wasm>]
//
// モック Web Worker で、完了順が逆転しても入力順に集約すること・同時実行数上限・AbortSignal 中断時の
// terminate() と後続再構築・onerror / onmessageerror / panicked trap の復旧・キュー上限・transferInputs・
// idleTimeoutMs・dispose() のリーク不在を検証する。wasm パスを渡した場合は実コアの単一実行との SHA-256 一致も照合する。

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

import { SCHEMA_MAJOR, WorkerPool, ZumenError, createWorkerPool, loadSync } from "../src/index.js";
import { createWorkerPool as createBrowserWorkerPool } from "../src/browser.js";

const encoder = new TextEncoder();
const decoder = new TextDecoder();

function sha256(bytes) {
  return createHash("sha256").update(bytes).digest("hex");
}

function minimalDxf(lines) {
  let body = "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n";
  for (let i = 0; i < lines; i++) {
    body += `0\nLINE\n8\n0\n10\n0\n20\n${i}\n11\n${i + 1}\n21\n${i}\n`;
  }
  body += "0\nENDSEC\n0\nEOF\n";
  return encoder.encode(body);
}

/** テスト用の最小 WebAssembly.Module（モック Worker テスト向け） */
const TINY_WASM_BYTES = new Uint8Array([0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]);
const TINY_MODULE = new WebAssembly.Module(TINY_WASM_BYTES);

/** 制御可能なモック Web Worker のファクトリー */
function createMockWorkerHarness(handler) {
  const workers = [];
  let inFlight = 0;
  let maxInFlight = 0;

  function createWorker() {
    const worker = {
      id: workers.length + 1,
      module: null,
      terminated: false,
      timers: new Set(),
      onmessage: null,
      onerror: null,
      onmessageerror: null,
      postMessage(message, transfer = []) {
        if (worker.terminated) {
          return;
        }
        if (message.type === "init") {
          worker.module = message.module;
          return;
        }
        if (message.type === "run") {
          // 転送対象 ArrayBuffer の切り離しを簡易確認する
          for (const item of transfer) {
            assert.ok(item instanceof ArrayBuffer, "transfer 要素は ArrayBuffer");
          }
          inFlight += 1;
          maxInFlight = Math.max(maxInFlight, inFlight);
          const done = () => {
            inFlight -= 1;
          };
          const schedule = (ms, fn) => {
            const timer = setTimeout(() => {
              worker.timers.delete(timer);
              if (worker.terminated) {
                return;
              }
              fn();
            }, ms);
            worker.timers.add(timer);
          };
          handler({ worker, message, schedule, done });
        }
      },
      terminate() {
        if (worker.terminated) {
          return;
        }
        worker.terminated = true;
        for (const timer of worker.timers) {
          clearTimeout(timer);
          inFlight = Math.max(0, inFlight - 1);
        }
        worker.timers.clear();
      },
    };
    workers.push(worker);
    return worker;
  }

  return {
    createWorker,
    workers,
    get maxInFlight() {
      return maxInFlight;
    },
    get alive() {
      return workers.filter((w) => !w.terminated).length;
    },
  };
}

// 1. 引数検証
{
  assert.throws(() => createWorkerPool(null), TypeError);
  assert.throws(() => createWorkerPool(TINY_MODULE, { concurrency: 0 }), RangeError);
  assert.throws(() => createWorkerPool(TINY_MODULE, { maxQueue: -1 }), RangeError);
  assert.throws(() => createWorkerPool(TINY_MODULE, { idleTimeoutMs: 0 }), RangeError);
  assert.throws(() => createWorkerPool(TINY_MODULE, { createWorker: "bad" }), TypeError);
}

// 2. 逆順完了でも必ず入力順に集約し、同時実行数上限を守る
{
  const completionOrder = [];
  const harness = createMockWorkerHarness(({ worker, message, schedule, done }) => {
    const req = message.calls[0].request;
    const delay = req.delayMs;
    const tag = req.tag;
    schedule(delay, () => {
      done();
      completionOrder.push(tag);
      const responseBytes = encoder.encode(JSON.stringify({ v: 1, status: "ok", result: { tag, workerId: worker.id }, diagnostics: [] }));
      const blob = encoder.encode(`blob-${tag}`);
      worker.onmessage?.({
        data: {
          type: "result",
          id: message.id,
          steps: [{ responseBytes, blobs: [{ id: 0, bytes: blob }] }],
        },
      });
    });
  });

  // コンパイル遅延を含む非同期ソースでも concurrency を超えて起動しない
  let compiles = 0;
  const delayedSource = () =>
    new Promise((resolve) => {
      compiles += 1;
      setTimeout(() => resolve(TINY_WASM_BYTES), 15);
    });

  const pool = createWorkerPool(delayedSource, { concurrency: 2, createWorker: harness.createWorker });
  assert.ok(pool instanceof WorkerPool);
  const jobs = [
    { calls: [{ request: { op: "open", tag: "first-slow", delayMs: 60 }, take: true }] },
    { calls: [{ request: { op: "open", tag: "second-fast", delayMs: 5 }, take: true }] },
    { calls: [{ request: { op: "open", tag: "third-mid", delayMs: 35 }, take: true }] },
    { calls: [{ request: { op: "open", tag: "fourth-fastest", delayMs: 1 }, take: true }] },
  ];

  const results = await pool.runAll(jobs);
  assert.equal(compiles, 1, "wasm モジュールは 1 回だけコンパイルする");
  assert.equal(harness.maxInFlight, 2, "同時実行数は concurrency=2 を超えない");
  assert.equal(harness.workers.length, 2, "Worker は最大 concurrency=2 個だけ作る");
  assert.notDeepEqual(completionOrder, ["first-slow", "second-fast", "third-mid", "fourth-fastest"], "完了順は入力順と異なる");
  assert.deepEqual(
    results.map((r) => r.response.result.tag),
    ["first-slow", "second-fast", "third-mid", "fourth-fastest"],
    "runAll の結果は必ず入力順",
  );
  assert.deepEqual(
    results.map((r) => decoder.decode(r.blob)),
    ["blob-first-slow", "blob-second-fast", "blob-third-mid", "blob-fourth-fastest"],
  );
  assert.equal(pool.stats.active, 0);
  assert.equal(pool.stats.idle, 2);

  pool.dispose();
  assert.equal(pool.closed, true);
  assert.equal(harness.alive, 0);
  assert.equal(pool.stats.totalCreated, pool.stats.totalTerminated);
}

// 3. AbortSignal 中断（事前・待機中・実行中・runAll 一括）と Worker の terminate() 後始末・再構築
{
  const harness = createMockWorkerHarness(({ worker, message, schedule, done }) => {
    const delay = message.calls[0].request.delayMs ?? 10;
    schedule(delay, () => {
      done();
      const responseBytes = encoder.encode(JSON.stringify({ v: 1, status: "ok", result: { ok: true }, diagnostics: [] }));
      worker.onmessage?.({ data: { type: "result", id: message.id, steps: [{ responseBytes, blobs: [] }] } });
    });
  });
  const pool = createBrowserWorkerPool(TINY_MODULE, { concurrency: 1, createWorker: harness.createWorker });

  // 3a. 事前に中断済み signal → Worker を作らず即座に AbortError
  const preAborted = new AbortController();
  preAborted.abort();
  await assert.rejects(() => pool.run({ calls: [{ request: { op: "capabilities" } }] }, { signal: preAborted.signal }), {
    name: "AbortError",
  });
  assert.equal(harness.workers.length, 0);

  // 3b. 実行中ジョブの中断 + 待機中ジョブの中断
  const runningAbort = new AbortController();
  const queuedAbort = new AbortController();
  const pRunning = pool.run({ calls: [{ request: { op: "open", delayMs: 500 } }] }, { signal: runningAbort.signal });
  const pQueued = pool.run({ calls: [{ request: { op: "open", delayMs: 5 } }] }, { signal: queuedAbort.signal });
  const pAfter = pool.run({ calls: [{ request: { op: "open", delayMs: 5 } }] });

  // Worker 起動（マイクロタスク）後に中断
  await new Promise((r) => setTimeout(r, 10));
  assert.equal(harness.workers.length, 1);
  assert.equal(pool.stats.active, 1);
  assert.equal(pool.stats.queued, 2);

  queuedAbort.abort();
  await assert.rejects(() => pQueued, { name: "AbortError" });
  assert.equal(harness.workers[0].terminated, false, "待機中の中断では実行中 Worker を止めない");

  runningAbort.abort();
  await assert.rejects(() => pRunning, { name: "AbortError" });
  assert.equal(harness.workers[0].terminated, true, "実行中の中断で対象 Worker を即座に terminate() する");

  // 後続ジョブは新しい Worker で自動再構築され成功する
  const afterResult = await pAfter;
  assert.equal(afterResult.response.result.ok, true);
  assert.equal(harness.workers.length, 2);
  assert.equal(harness.alive, 1);

  // 3c. runAll の中断で全実行中 Worker を terminate() する
  pool.dispose();
  const batchHarness = createMockWorkerHarness(({ worker, message, schedule, done }) => {
    schedule(500, () => {
      done();
      worker.onmessage?.({
        data: {
          type: "result",
          id: message.id,
          steps: [{ responseBytes: encoder.encode('{"v":1,"status":"ok","result":{},"diagnostics":[]}'), blobs: [] }],
        },
      });
    });
  });
  const batchPool = createWorkerPool(TINY_MODULE, { concurrency: 2, createWorker: batchHarness.createWorker });
  const batchAbort = new AbortController();
  const batchPromise = batchPool.runAll(
    [
      { calls: [{ request: { op: "open" } }] },
      { calls: [{ request: { op: "open" } }] },
      { calls: [{ request: { op: "open" } }] },
    ],
    { signal: batchAbort.signal },
  );
  await new Promise((r) => setTimeout(r, 10));
  assert.equal(batchPool.stats.active, 2);
  batchAbort.abort();
  await assert.rejects(() => batchPromise, { name: "AbortError" });
  assert.equal(batchHarness.alive, 0, "runAll 中断で実行中の全 Worker を terminate() する");
  assert.equal(batchPool.stats.active, 0);
  assert.equal(batchPool.stats.queued, 0);
  batchPool.dispose();
}

// 4. Worker 異常終了（onerror / onmessageerror）・wasm trap（panicked）・通常 ZumenError（failed）の扱い
{
  const harness = createMockWorkerHarness(({ worker, message, schedule, done }) => {
    const mode = message.calls[0].request.mode;
    schedule(5, () => {
      done();
      if (mode === "onerror") {
        worker.onerror?.({ message: "uncaught worker crash" });
        return;
      }
      if (mode === "onmessageerror") {
        worker.onmessageerror?.({});
        return;
      }
      if (mode === "trap") {
        worker.onmessage?.({
          data: {
            type: "error",
            id: message.id,
            fatal: true,
            error: {
              kind: "ZumenError",
              operation: "zm_call",
              code: 4,
              status: "panicked",
              bytes: null,
              causeName: "RuntimeError",
              causeMessage: "unreachable",
            },
          },
        });
        return;
      }
      if (mode === "failed") {
        const bytes = encoder.encode(JSON.stringify({ v: 1, status: "failed", diagnostics: [{ code: "input.missing" }] }));
        worker.onmessage?.({
          data: {
            type: "error",
            id: message.id,
            fatal: false,
            error: { kind: "ZumenError", operation: "zm_call", code: 1, status: "failed", bytes },
          },
        });
        return;
      }
      const responseBytes = encoder.encode(JSON.stringify({ v: 1, status: "ok", result: { workerId: worker.id }, diagnostics: [] }));
      worker.onmessage?.({ data: { type: "result", id: message.id, steps: [{ responseBytes, blobs: [] }] } });
    });
  });

  const pool = createWorkerPool(TINY_MODULE, { concurrency: 1, createWorker: harness.createWorker });

  // 通常 failed（ZumenError）は診断を保って返り、Worker は健全のまま再利用される
  await assert.rejects(
    () => pool.run({ calls: [{ request: { op: "open", mode: "failed" } }] }),
    (error) => error instanceof ZumenError && error.status === "failed" && error.response.diagnostics[0].code === "input.missing",
  );
  assert.equal(harness.workers.length, 1);
  assert.equal(harness.workers[0].terminated, false);
  const reused = await pool.run({ calls: [{ request: { op: "open", mode: "ok" } }] });
  assert.equal(reused.response.result.workerId, 1, "通常 failed 後は同じ Worker を再利用する");

  // panicked trap は Worker を terminate() し、次のジョブで再構築する
  await assert.rejects(
    () => pool.run({ calls: [{ request: { op: "open", mode: "trap" } }] }),
    (error) => error instanceof ZumenError && error.status === "panicked" && error.cause instanceof WebAssembly.RuntimeError,
  );
  assert.equal(harness.workers[0].terminated, true);
  const afterTrap = await pool.run({ calls: [{ request: { op: "open", mode: "ok" } }] });
  assert.equal(afterTrap.response.result.workerId, 2);

  // onerror 異常終了 → terminate() して再構築
  await assert.rejects(() => pool.run({ calls: [{ request: { op: "open", mode: "onerror" } }] }), /uncaught worker crash/);
  assert.equal(harness.workers[1].terminated, true);
  const afterError = await pool.run({ calls: [{ request: { op: "open", mode: "ok" } }] });
  assert.equal(afterError.response.result.workerId, 3);

  // onmessageerror → terminate() して再構築
  await assert.rejects(() => pool.run({ calls: [{ request: { op: "open", mode: "onmessageerror" } }] }), /読み取れない/);
  assert.equal(harness.workers[2].terminated, true);

  // runAllSettled は混在結果を必ず入力順で返す
  const settled = await pool.runAllSettled([
    { calls: [{ request: { op: "open", mode: "ok" } }] },
    { calls: [{ request: { op: "open", mode: "failed" } }] },
    { calls: [{ request: { op: "open", mode: "ok" } }] },
  ]);
  assert.equal(settled[0].status, "fulfilled");
  assert.equal(settled[1].status, "rejected");
  assert.ok(settled[1].reason instanceof ZumenError);
  assert.equal(settled[2].status, "fulfilled");

  pool.dispose();
  assert.equal(harness.alive, 0);
  assert.equal(pool.stats.totalCreated, pool.stats.totalTerminated);
}

// 5. キュー上限・idleTimeoutMs・入力保護（transferInputs: false）
{
  const seenTransfers = [];
  const harness = createMockWorkerHarness(({ worker, message, schedule, done }) => {
    seenTransfers.push(message.inputs?.[0]?.[1]);
    schedule(20, () => {
      done();
      worker.onmessage?.({
        data: {
          type: "result",
          id: message.id,
          steps: [{ responseBytes: encoder.encode('{"v":1,"status":"ok","result":{},"diagnostics":[]}'), blobs: [] }],
        },
      });
    });
  });

  const pool = createWorkerPool(TINY_MODULE, {
    concurrency: 1,
    maxQueue: 1,
    idleTimeoutMs: 25,
    createWorker: harness.createWorker,
  });

  const original = new Uint8Array([1, 2, 3, 4]);
  const p1 = pool.run({ inputs: { "a.dxf": original }, calls: [{ request: { op: "open" } }] });
  await new Promise((r) => setTimeout(r, 5));
  const p2 = pool.run({ calls: [{ request: { op: "open" } }] });
  await assert.rejects(() => pool.run({ calls: [{ request: { op: "open" } }] }), RangeError);
  await Promise.all([p1, p2]);
  assert.deepEqual(original, new Uint8Array([1, 2, 3, 4]), "既定では呼び出し側の入力配列を壊さない");
  assert.notEqual(seenTransfers[0].buffer, original.buffer, "既定では複製した専有バッファーを転送する");

  // idleTimeoutMs 経過でアイドル Worker が自動終了する
  await new Promise((r) => setTimeout(r, 60));
  assert.equal(harness.alive, 0, "idleTimeoutMs 後にアイドル Worker が終了する");
  assert.equal(pool.stats.idle, 0);
  pool.dispose();
}

// 6. 実 wasm が渡された場合: 単一実行と並列実行の応答 JSON・ZMSC blob の SHA-256 ビット一致を検証
const [wasmPath] = process.argv.slice(2);
if (wasmPath) {
  const wasmBytes = readFileSync(wasmPath);
  const compiled = await WebAssembly.compile(wasmBytes);
  const inputs = [minimalDxf(40), minimalDxf(5), minimalDxf(20), minimalDxf(10)];

  // 単一実行の参照値
  const expected = inputs.map((bytes, index) => {
    const name = `doc-${index}.dxf`;
    const session = loadSync(compiled).open();
    try {
      session.push(name, bytes);
      const openBytes = session.callBytes(JSON.stringify({ v: SCHEMA_MAJOR, op: "open", input: name, doc: name }));
      const sceneBytes = session.callBytes(JSON.stringify({ v: SCHEMA_MAJOR, op: "scene", doc: name, from: "space/0" }));
      const sceneJson = JSON.parse(decoder.decode(sceneBytes));
      const blob = session.take(sceneJson.result.blob);
      return {
        openHash: sha256(openBytes),
        sceneHash: sha256(sceneBytes),
        blobHash: sha256(blob),
      };
    } finally {
      session.close();
    }
  });

  // 実コアを worker-entry.js と同じ手順で動かすモック Worker（逆順遅延つき）
  const realHarness = createMockWorkerHarness(({ worker, message, schedule, done }) => {
    const delay = (4 - Number(message.inputs[0][0].match(/\d+/)[0])) * 10;
    schedule(delay, () => {
      done();
      let session;
      try {
        session = loadSync(worker.module).open();
        for (const [name, data] of message.inputs) {
          session.push(name, data);
        }
        const steps = [];
        for (const step of message.calls) {
          const req = step.request.v === undefined ? { ...step.request, v: SCHEMA_MAJOR } : step.request;
          const responseBytes = session.callBytes(JSON.stringify(req));
          const parsed = JSON.parse(decoder.decode(responseBytes));
          const blobs = step.take ? [{ id: parsed.result.blob, bytes: session.take(parsed.result.blob) }] : [];
          steps.push({ responseBytes, blobs });
        }
        worker.onmessage?.({ data: { type: "result", id: message.id, steps } });
      } finally {
        session?.close();
      }
    });
  });

  const pool = createWorkerPool(compiled, { concurrency: 3, createWorker: realHarness.createWorker });
  try {
    const actual = await pool.runAll(
      inputs.map((bytes, index) => {
        const name = `doc-${index}.dxf`;
        return {
          inputs: { [name]: bytes },
          calls: [
            { request: { op: "open", input: name, doc: name } },
            { request: { op: "scene", doc: name, from: "space/0" }, take: true },
          ],
        };
      }),
    );
    for (let i = 0; i < inputs.length; i++) {
      assert.equal(sha256(actual[i].steps[0].responseBytes), expected[i].openHash, `doc-${i} open 応答 SHA-256`);
      assert.equal(sha256(actual[i].steps[1].responseBytes), expected[i].sceneHash, `doc-${i} scene 応答 SHA-256`);
      assert.equal(sha256(actual[i].blob), expected[i].blobHash, `doc-${i} ZMSC blob SHA-256`);
    }
  } finally {
    pool.dispose();
  }
  assert.equal(realHarness.alive, 0);
}

console.log("WorkerPool の単体テスト（順序集約・中断・異常復旧・リーク不在）をすべて通過した");
