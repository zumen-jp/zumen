// コアの等価検査と測定を、wasm32-wasip1-threads の共有メモリで流す（#965）。
// `wasi` の `thread-spawn` を Node.js の Worker で受け、同じモジュールと共有メモリで `wasi_thread_start` を呼ぶ。
// ファイルの出力は、指定した記録先だけに置く。引数は core-wasi.mjs と同じで、先頭に操作（compare・measure・open）を置ける。
import { mkdirSync, readFileSync } from "node:fs";
import { availableParallelism } from "node:os";
import { basename, resolve } from "node:path";
import { WASI } from "node:wasi";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";

const PAGE = 65536;

function wasiFor(args, preopens) {
  return new WASI({ version: "preview1", args, env: {}, preopens, returnOnExit: true });
}

function importsFor(wasi, memory, spawn) {
  return { ...wasi.getImportObject(), env: { memory }, wasi: { "thread-spawn": spawn } };
}

// 先に起こしておく Worker の枠。1 枠は [状態, tid, 引数]。状態は 0 が空き、2 が予約、1 が割り当て済み
const SLOT = 3;

// 0 番は主スレッド。値は正の i32 で、使い回さない。並列の処理の中からも生むので、どのスレッドでも同じ数を共有する。
// 空いた枠があればそこで動かし、なければ Worker を新しく起こす（モジュールの結び直しに数十 ms かかる）
function spawnerFor(shared) {
  const nextId = new Int32Array(shared.ids);
  const slots = new Int32Array(shared.slots);
  const count = slots.length / SLOT;
  return (startArg) => {
    const tid = Atomics.add(nextId, 0, 1) + 1;
    if (tid >= 0x1fffffff) return -1;
    for (let i = 0; i < count; i += 1) {
      const at = i * SLOT;
      if (Atomics.compareExchange(slots, at, 0, 2) === 0) {
        slots[at + 1] = tid;
        slots[at + 2] = startArg;
        Atomics.store(slots, at, 1);
        Atomics.notify(slots, at);
        return tid;
      }
    }
    const worker = new Worker(new URL(import.meta.url), { workerData: { ...shared, tid, startArg, slot: -1 } });
    worker.unref();
    worker.on("error", (error) => {
      console.error(error);
      process.exit(70);
    });
    return tid;
  };
}

if (isMainThread) {
  const operations = new Set(["compare", "measure", "open"]);
  const argv = process.argv.slice(2);
  const operation = operations.has(argv[0]) ? argv.shift() : "compare";
  const [wasm, inputs, evidence, name, ...options] = argv;
  if (!wasm || !inputs || !evidence || !name || basename(name) !== name) {
    throw new Error(
      "使い方: node bench/live/core-wasi-threads.mjs [compare|measure|open] <wasm> <入力フォルダー> <記録フォルダー> <図面名> [--pool 数] [--refuse-spawn] [core-live の引数]",
    );
  }
  mkdirSync(evidence, { recursive: true });
  const poolAt = options.indexOf("--pool");
  const pool = poolAt >= 0 ? Number(options.splice(poolAt, 2)[1]) : availableParallelism();
  if (!Number.isInteger(pool) || pool < 0) throw new Error("--pool は 0 以上の整数");
  // --refuse-spawn は、thread-spawn を常に断る。スレッドを作れない場所で 1 スレッドに戻ることを確かめる
  const refuseAt = options.indexOf("--refuse-spawn");
  const refuse = refuseAt >= 0 && options.splice(refuseAt, 1).length === 1;
  const module = new WebAssembly.Module(readFileSync(wasm));
  const want = WebAssembly.Module.imports(module).find((i) => i.module === "env" && i.name === "memory");
  if (!want) throw new Error("共有メモリを取り込まないモジュールです（wasm32-wasip1-threads で組む）");
  // 上限は 4 GiB。モジュールの上限（--max-memory）と同じでないと結べないので、合わせて組む（README）
  const memory = new WebAssembly.Memory({ initial: 64, maximum: PAGE, shared: true });
  const preopens = { "/inputs": resolve(inputs), "/evidence": resolve(evidence) };
  const args = ["core-live", operation, `/inputs/${name}`, ...(operation === "compare" ? ["--evidence-dir", "/evidence"] : []), ...options];
  const shared = {
    module,
    memory,
    preopens,
    ids: new SharedArrayBuffer(4),
    slots: new SharedArrayBuffer(Math.max(pool, 1) * SLOT * 4),
  };
  const spawn = refuse ? () => -1 : spawnerFor(shared);
  const wasi = wasiFor(args, preopens);
  // 主のインスタンスを先に結ぶ。記憶域と主スレッドの TLS を初めに整えるのは主でないといけない（枠を先に結ぶと、主の TLS が壊れた）
  const instance = new WebAssembly.Instance(module, importsFor(wasi, memory, spawn));
  // 枠の Worker は、モジュールを結んでから空きになる。すべてが空きになるまで待ってから始める
  new Int32Array(shared.slots).fill(-1);
  await Promise.all(
    Array.from({ length: refuse ? 0 : pool }, (_, slot) => {
      const worker = new Worker(new URL(import.meta.url), { workerData: { ...shared, slot } });
      worker.unref();
      worker.on("error", (error) => {
        console.error(error);
        process.exit(70);
      });
      return new Promise((done) => worker.once("message", done));
    }),
  );
  const code = wasi.start(instance);
  // 共有メモリは縮まないので、終えたときの大きさが最大の使用量になる
  console.log(`memory\twasm_bytes=${memory.buffer.byteLength}\trss_bytes=${process.memoryUsage().rss}`);
  process.exit(code);
} else {
  const { module, memory, preopens, ids, slots: slotBuffer, slot } = workerData;
  const spawn = spawnerFor({ module, memory, preopens, ids, slots: slotBuffer });
  // 枠のインスタンスは、スレッドを終えたあとも使い回す。wasi_thread_start は動かすたびにスタックと TLS を
  // 引数から置き直す。使い回した結果が 1 スレッドとネイティブに一致することは compare-evidence.mjs で確かめる
  const bind = () => {
    const wasi = wasiFor(["core-live"], preopens);
    const instance = new WebAssembly.Instance(module, importsFor(wasi, memory, spawn));
    // `_start` を持つモジュールは initialize に渡せないので、記憶域だけを見せる
    wasi.initialize({ exports: { memory } });
    return instance;
  };
  if (slot < 0) {
    bind().exports.wasi_thread_start(workerData.tid, workerData.startArg);
  } else {
    const slots = new Int32Array(slotBuffer);
    const at = slot * SLOT;
    const instance = bind();
    Atomics.store(slots, at, 0);
    parentPort.postMessage("ready");
    for (;;) {
      const state = Atomics.load(slots, at);
      if (state !== 1) {
        Atomics.wait(slots, at, state);
        continue;
      }
      instance.exports.wasi_thread_start(slots[at + 1], slots[at + 2]);
      Atomics.store(slots, at, 0);
    }
  }
}
