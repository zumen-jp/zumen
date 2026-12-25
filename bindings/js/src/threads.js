// 共有メモリの threads 版の wasm（zumen_abi1_drawing_threads.wasm）を読み込む（#965）。
//
// threads 版は wasm32-wasip1-threads で組み、共有の WebAssembly.Memory と、WASI の 6 つの関数と、`wasi` の
// `thread-spawn` を取り込む。thread-spawn は、先に起こしておいた Worker の枠で受け、同じモジュールと共有メモリで
// `wasi_thread_start` を呼ぶ。枠が足りなければ Worker を新しく起こす。
// スレッドを待つのに Atomics.wait を使うので、ブラウザーの主スレッドでは動かない（Worker の中で使う）。

import { Zumen } from "./core.js";

const PAGE_LIMIT = 65536;
// 1 枠は [状態, tid, 引数]。状態は 0 が空き、2 が予約、1 が割り当て済み、-1 が結ぶ前
const SLOT = 3;
// ids の 0 番は最後に振った tid、1 番は 1 のとき閉じた（それからの thread-spawn を断る）
const CLOSED = 1;
// wasi-threads の tid は 1 から 0x1FFFFFFF まで
const TID_LIMIT = 0x1fffffff;
// 既定のスレッドの数の上限。測定では 8 を超えると速くならない（bench/live/results/wasm-threads-2026-12-14.md）
const DEFAULT_THREADS_LIMIT = 8;

const decoder = new TextDecoder();

/**
 * この場所で threads 版を動かせるか。共有メモリ（SharedArrayBuffer。ブラウザーでは cross-origin isolation が要る）と、
 * Atomics.wait（ブラウザーの主スレッドでは使えない）を確かめる。Worker を作れるかは見ない
 */
export function threadsSupported() {
  if (typeof SharedArrayBuffer !== "function" || globalThis.crossOriginIsolated === false) {
    return false;
  }
  try {
    new WebAssembly.Memory({ initial: 1, maximum: 1, shared: true });
    return Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 1, 0) === "not-equal";
  } catch {
    return false;
  }
}

function defaultThreads() {
  const cores = globalThis.navigator?.hardwareConcurrency;
  const count = typeof cores === "number" && Number.isFinite(cores) ? Math.floor(cores) : 1;
  return Math.max(1, Math.min(DEFAULT_THREADS_LIMIT, count));
}

/** WASI preview1 のうち、threads 版が取り込む 6 つの関数。ファイルも環境変数も見せない */
function wasiImports(memory) {
  const view = () => new DataView(memory.buffer);
  return {
    environ_get: () => 0,
    environ_sizes_get: (count, size) => {
      view().setUint32(count, 0, true);
      view().setUint32(size, 0, true);
      return 0;
    },
    clock_time_get: (id, _precision, time) => {
      // 0 は実時間、ほかは単調増加の時計
      const ms = id === 0 ? Date.now() : performance.now();
      view().setBigUint64(time, BigInt(Math.round(ms * 1e6)), true);
      return 0;
    },
    fd_write: (fd, iovs, count, written) => {
      const v = view();
      const parts = [];
      let total = 0;
      for (let i = 0; i < count; i += 1) {
        const ptr = v.getUint32(iovs + i * 8, true);
        const len = v.getUint32(iovs + i * 8 + 4, true);
        // 共有メモリのビューは TextDecoder に渡せないので写す
        parts.push(new Uint8Array(memory.buffer, ptr, len).slice());
        total += len;
      }
      if (fd === 1 || fd === 2) {
        const text = parts.map((part) => decoder.decode(part, { stream: true })).join("") + decoder.decode();
        if (text.trim() !== "") {
          (fd === 2 ? console.error : console.log)(text.replace(/\n$/, ""));
        }
      }
      v.setUint32(written, total, true);
      return 0;
    },
    proc_exit: (code) => {
      throw new Error(`wasm が終了した（${code}）`);
    },
    sched_yield: () => 0,
  };
}

function importsFor(memory, spawn) {
  return { env: { memory }, wasi_snapshot_preview1: wasiImports(memory), wasi: { "thread-spawn": spawn } };
}

/**
 * thread-spawn の受け手。0 番は主スレッドで、tid は使い回さない。スレッドの中からも生むので、どのスレッドでも同じ ids と
 * 枠を共有する。空いた枠があればそこで動かし、なければ Worker を新しく起こす
 */
function spawnerFor(shared, platform) {
  const ids = new Int32Array(shared.ids);
  const slots = new Int32Array(shared.slots);
  const count = slots.length / SLOT;
  return (startArg) => {
    if (Atomics.load(ids, CLOSED) === 1) {
      return -1;
    }
    const tid = Atomics.add(ids, 0, 1) + 1;
    if (tid >= TID_LIMIT) {
      return -1;
    }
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
    Atomics.add(ids, 2, 1);
    platform.start({ ...shared, slot: -1, tid, startArg }, (error) => console.error(error));
    return tid;
  };
}

/**
 * Worker の中で、枠を受け持つか、渡されたスレッドを 1 つ動かす。枠のインスタンスはスレッドを終えたあとも使い回す。
 * wasi_thread_start は、動かすたびにスタックと TLS を引数から置き直す
 */
export function serveThread(data, platform, ready, done) {
  const { module, memory, slot } = data;
  const instance = new WebAssembly.Instance(module, importsFor(memory, spawnerFor(data, platform)));
  if (slot < 0) {
    instance.exports.wasi_thread_start(data.tid, data.startArg);
    done();
    return;
  }
  const slots = new Int32Array(data.slots);
  const at = slot * SLOT;
  Atomics.store(slots, at, 0);
  ready();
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

/** ブラウザー（と Web Worker を持つ場所）の Worker。bundler が見つけられるように、new Worker の中に URL を書く */
export const browserPlatform = {
  start(data, onError) {
    if (typeof Worker !== "function") {
      throw new Error("この場所では Worker を作れない（Node.js では @zumen-jp/zumen/node の loadThreads を使う）");
    }
    const worker = new Worker(new URL("./threads-worker.js", import.meta.url), { type: "module" });
    const ready = new Promise((resolve, reject) => {
      worker.addEventListener("message", () => resolve(), { once: true });
      worker.addEventListener("error", (event) => reject(event.error ?? new Error(event.message)), { once: true });
    });
    worker.addEventListener("error", (event) => onError(event.error ?? new Error(event.message)));
    worker.postMessage(data);
    return { ready, terminate: () => worker.terminate() };
  },
};

/** threads 版を読み込んだモジュール。セッションを作るとき、設定に threads がなければ、読み込んだときの数を入れる */
export class ThreadedZumen extends Zumen {
  #threads;
  #close;

  constructor(instance, threads, close) {
    super(instance);
    this.#threads = threads;
    this.#close = close;
  }

  /** セッションに既定で渡すスレッドの数の上限 */
  get threads() {
    return this.#threads;
  }

  /** 枠が足りずに新しく起こした Worker の数。0 より大きければ、pool を増やすと速くなる */
  get extraWorkers() {
    return this.#close.extra();
  }

  open(options) {
    if (options === undefined) {
      return super.open({ v: 1, threads: this.#threads });
    }
    if (typeof options === "object" && options !== null && !ArrayBuffer.isView(options) && !(options instanceof ArrayBuffer)) {
      return super.open(options.threads === undefined ? { ...options, threads: this.#threads } : options);
    }
    return super.open(options);
  }

  /** 枠の Worker を止める。それからはスレッドを作れず、作ろうとした呼び出しは失敗する。モジュールはもう使わない */
  terminate() {
    this.#close.terminate();
  }
}

async function compiled(source) {
  let input = await source;
  if (Object.prototype.toString.call(input) === "[object Response]") {
    if (!input.ok) {
      throw new Error(`wasm のモジュールを取得できない（${input.status}）`);
    }
    input = await input.arrayBuffer();
  }
  if (input instanceof WebAssembly.Module) {
    return input;
  }
  return WebAssembly.compile(ArrayBuffer.isView(input) ? new Uint8Array(input.buffer, input.byteOffset, input.byteLength) : input);
}

/** 場所ごとの Worker（platform）で threads 版を読み込む。index.js と node.js から呼ぶ */
export async function loadThreadsWith(platform, source, options = {}) {
  if (!threadsSupported()) {
    throw new Error("この場所では threads 版を動かせない（共有メモリか Atomics.wait がない。既定のモジュールを使う）");
  }
  const threads = options.threads ?? defaultThreads();
  if (!Number.isInteger(threads) || threads < 1 || threads > 256) {
    throw new RangeError("threads は 1 から 256 の整数");
  }
  // 1 回の並列の処理は、threads の数の働き手と、まとめ役などの 2 つまでのスレッドを同時に使う
  const pool = options.pool ?? (threads > 1 ? threads + 2 : 0);
  if (!Number.isInteger(pool) || pool < 0) {
    throw new RangeError("pool は 0 以上の整数");
  }
  const module = await compiled(source);
  if (!WebAssembly.Module.imports(module).some((item) => item.module === "env" && item.name === "memory")) {
    throw new Error("共有メモリを取り込まないモジュール（threads 版でない）");
  }
  // 上限は 4 GiB。モジュールの上限（--max-memory）と同じでないと結べない
  const memory = new WebAssembly.Memory({ initial: 64, maximum: PAGE_LIMIT, shared: true });
  const shared = {
    module,
    memory,
    ids: new SharedArrayBuffer(12),
    slots: new SharedArrayBuffer(Math.max(pool, 1) * SLOT * 4),
  };
  const ids = new Int32Array(shared.ids);
  new Int32Array(shared.slots).fill(-1);
  // 主のインスタンスを先に結ぶ。記憶域と主スレッドの TLS を初めに整えるのは主でないといけない
  const instance = new WebAssembly.Instance(module, importsFor(memory, spawnerFor(shared, platform)));
  // Rust 1.100 からの cdylib は、コンストラクターを `_initialize` で動かす。共有メモリに 1 度だけなので、枠の
  // インスタンスでは呼ばない（2 度めは trap する）。それより前に組んだモジュールには `_initialize` がない
  instance.exports._initialize?.();
  const onError = options.onError ?? ((error) => console.error(error));
  const workers = [];
  try {
    for (let slot = 0; slot < pool; slot += 1) {
      workers.push(platform.start({ ...shared, slot }, onError));
    }
    // 枠の Worker は、モジュールを結んでから空きになる。すべてが空きになるまで待つ
    await Promise.all(workers.map((worker) => worker.ready));
  } catch (error) {
    Atomics.store(ids, CLOSED, 1);
    for (const worker of workers) {
      worker.terminate();
    }
    throw error;
  }
  const close = {
    extra: () => Atomics.load(ids, 2),
    terminate() {
      Atomics.store(ids, CLOSED, 1);
      for (const worker of workers) {
        worker.terminate();
      }
    },
  };
  return new ThreadedZumen(instance, threads, close);
}
