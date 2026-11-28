// crossOriginIsolated に依存しない複数 Web Worker 並列処理プール（#947・決定 0013）。
//
// SharedArrayBuffer を使わず、コンパイル済みの WebAssembly.Module（structured clone）と
// 専有 ArrayBuffer の転送だけで複数の Web Worker へジョブを分担する。
// runAll は完了順によらず必ず入力順に結果を集約し、単一実行とビット一致する応答 JSON・blob を返す。
// AbortSignal による中断や Worker の trap・異常終了時は対象 Worker を確実に terminate() して後始末する。

import { ZumenError } from "./error.js";

const decoder = new TextDecoder();

/** 既定の待機キュー上限 */
const DEFAULT_MAX_QUEUE = 1024;

function tagOf(value) {
  return Object.prototype.toString.call(value).slice(8, -1);
}

function defaultConcurrency() {
  const cores = globalThis.navigator?.hardwareConcurrency;
  if (typeof cores === "number" && Number.isFinite(cores) && cores >= 1) {
    return Math.max(1, Math.min(4, Math.floor(cores)));
  }
  return 2;
}

function defaultCreateWorker() {
  if (typeof Worker !== "function") {
    throw new Error("この環境では Web Worker が使えない");
  }
  return new Worker(new URL("./worker-entry.js", import.meta.url), { type: "module" });
}

function abortReason(signal, fallback = "処理を中断した") {
  if (signal?.reason !== undefined) {
    return signal.reason;
  }
  return new DOMException(fallback, "AbortError");
}

function toBytes(value, label) {
  if (value instanceof Uint8Array) {
    return value;
  }
  if (ArrayBuffer.isView(value)) {
    return new Uint8Array(value.buffer, value.byteOffset, value.byteLength);
  }
  if (tagOf(value) === "ArrayBuffer") {
    return new Uint8Array(value);
  }
  throw new TypeError(`${label}にはバイト列か文字列を渡す`);
}

/** 入力を転送可能な独立 Uint8Array に整える。transferInputs が false なら呼び出し側のバッファーを壊さない */
function prepareBytes(value, transferInputs, transfers, label) {
  const bytes = toBytes(value, label);
  const canTransfer =
    transferInputs &&
    tagOf(bytes.buffer) === "ArrayBuffer" &&
    bytes.byteOffset === 0 &&
    bytes.byteLength === bytes.buffer.byteLength &&
    !transfers.has(bytes.buffer);
  if (canTransfer) {
    transfers.add(bytes.buffer);
    return bytes;
  }
  const copied = new Uint8Array(bytes);
  transfers.add(copied.buffer);
  return copied;
}

function validateJob(job) {
  if (job === null || typeof job !== "object") {
    throw new TypeError("job にはオブジェクトを渡す");
  }
  if (!Array.isArray(job.calls)) {
    throw new TypeError("job.calls には配列を渡す");
  }
  for (let i = 0; i < job.calls.length; i++) {
    const step = job.calls[i];
    if (step === null || typeof step !== "object" || step.request === null || typeof step.request !== "object" || typeof step.request.op !== "string") {
      throw new TypeError(`job.calls[${i}] には op を含む request が必要`);
    }
    if (
      step.take !== undefined &&
      typeof step.take !== "boolean" &&
      typeof step.take !== "number" &&
      !(Array.isArray(step.take) && step.take.every((id) => typeof id === "number"))
    ) {
      throw new TypeError(`job.calls[${i}].take には boolean・数値・数値配列を指定する`);
    }
  }
  if (job.inputs !== undefined && (job.inputs === null || typeof job.inputs !== "object" || Array.isArray(job.inputs))) {
    throw new TypeError("job.inputs にはオブジェクトを渡す");
  }
}

function preparePayload(job, id) {
  const transfers = new Set();
  const transferInputs = job.transferInputs === true;
  let sessionOptions = job.sessionOptions;
  if (sessionOptions !== undefined && typeof sessionOptions !== "string" && (ArrayBuffer.isView(sessionOptions) || tagOf(sessionOptions) === "ArrayBuffer")) {
    sessionOptions = prepareBytes(sessionOptions, transferInputs, transfers, "sessionOptions");
  }
  let inputs;
  if (job.inputs !== undefined) {
    inputs = [];
    for (const [name, value] of Object.entries(job.inputs)) {
      if (typeof value === "string") {
        inputs.push([name, value]);
      } else {
        inputs.push([name, prepareBytes(value, transferInputs, transfers, `inputs.${name}`)]);
      }
    }
  }
  const calls = job.calls.map((step) => ({
    request: step.request,
    take: step.take,
  }));
  return {
    message: { type: "run", id, sessionOptions, inputs, calls },
    transfers: [...transfers],
  };
}

function reconstructError(serialized) {
  if (serialized?.kind === "ZumenError") {
    let cause;
    if (serialized.causeMessage !== undefined) {
      cause =
        serialized.causeName === "RuntimeError" && typeof WebAssembly?.RuntimeError === "function"
          ? new WebAssembly.RuntimeError(serialized.causeMessage)
          : new Error(serialized.causeMessage);
      if (serialized.causeName && cause.name !== serialized.causeName) {
        cause.name = serialized.causeName;
      }
    }
    const bytes = serialized.bytes === null || serialized.bytes === undefined ? null : toBytes(serialized.bytes, "error.bytes");
    return new ZumenError(serialized.operation ?? "zm_call", serialized.code ?? 4, bytes, cause);
  }
  const error = new Error(serialized?.message ?? "Worker の実行に失敗した");
  if (typeof serialized?.name === "string" && serialized.name.length > 0) {
    error.name = serialized.name;
  }
  return error;
}

function decodeResult(rawSteps) {
  let lastBlob;
  const steps = rawSteps.map((raw) => {
    const responseBytes = toBytes(raw.responseBytes, "responseBytes");
    const response = JSON.parse(decoder.decode(responseBytes));
    const blobs = (raw.blobs ?? []).map((entry) => ({
      id: entry.id,
      bytes: toBytes(entry.bytes, "blob"),
    }));
    const blob = blobs.length > 0 ? blobs[0].bytes : undefined;
    if (blobs.length > 0) {
      lastBlob = blobs[blobs.length - 1].bytes;
    }
    return { responseBytes, response, blobs, blob };
  });
  const last = steps.length > 0 ? steps[steps.length - 1] : undefined;
  return {
    steps,
    response: last?.response,
    responseBytes: last?.responseBytes,
    blob: lastBlob,
  };
}

async function compileWasmSource(source) {
  let input = typeof source === "function" ? await source() : await source;
  if (tagOf(input) === "Response") {
    if (!input.ok) {
      throw new Error(`wasm のモジュールを取得できない（${input.status}）`);
    }
    input = await input.arrayBuffer();
  }
  if (tagOf(input) === "WebAssembly.Module") {
    return input;
  }
  const bytes = toBytes(input, "wasm ソース");
  const safe = tagOf(bytes.buffer) === "SharedArrayBuffer" ? new Uint8Array(bytes) : bytes;
  return WebAssembly.compile(safe);
}

/**
 * 複数の Web Worker で wasm のジョブを並列実行し、入力順に結果を集約するプール。
 * 使い終わったら dispose() で全 Worker を終了する。
 */
export class WorkerPool {
  #source;
  #modulePromise = null;
  #createWorker;
  #idleTimeoutMs;
  #idle = new Set();
  #busy = new Set();
  #starting = 0;
  #queue = [];
  #closed = false;
  #serial = 0;
  #totalCreated = 0;
  #totalTerminated = 0;

  constructor(source, options = {}) {
    if (source === undefined || source === null) {
      throw new TypeError("source には WebAssembly.Module・バイト列・Response またはその取得関数を渡す");
    }
    if (options === null || typeof options !== "object") {
      throw new TypeError("options にはオブジェクトを渡す");
    }
    const concurrency = options.concurrency ?? defaultConcurrency();
    if (!Number.isSafeInteger(concurrency) || concurrency < 1) {
      throw new RangeError("concurrency は 1 以上の安全な整数にする");
    }
    const maxQueue = options.maxQueue ?? DEFAULT_MAX_QUEUE;
    if (!Number.isSafeInteger(maxQueue) || maxQueue < 0) {
      throw new RangeError("maxQueue は 0 以上の安全な整数にする");
    }
    const idleTimeoutMs = options.idleTimeoutMs;
    if (idleTimeoutMs !== undefined && (typeof idleTimeoutMs !== "number" || !Number.isFinite(idleTimeoutMs) || idleTimeoutMs <= 0)) {
      throw new RangeError("idleTimeoutMs は正の有限数にする");
    }
    const createWorker = options.createWorker ?? defaultCreateWorker;
    if (typeof createWorker !== "function") {
      throw new TypeError("createWorker には関数を渡す");
    }
    this.concurrency = concurrency;
    this.maxQueue = maxQueue;
    this.#source = source;
    this.#createWorker = createWorker;
    this.#idleTimeoutMs = idleTimeoutMs;
  }

  /** プールを閉じたか */
  get closed() {
    return this.#closed;
  }

  /** 現在の Worker とキューの状態 */
  get stats() {
    return {
      concurrency: this.concurrency,
      active: this.#busy.size,
      idle: this.#idle.size,
      queued: this.#queue.length,
      totalCreated: this.#totalCreated,
      totalTerminated: this.#totalTerminated,
      closed: this.#closed,
    };
  }

  #getModule() {
    if (this.#modulePromise === null) {
      this.#modulePromise = compileWasmSource(this.#source).catch((error) => {
        this.#modulePromise = null;
        throw error;
      });
    }
    return this.#modulePromise;
  }

  #clearIdleTimer(slot) {
    if (slot.idleTimer !== null) {
      clearTimeout(slot.idleTimer);
      slot.idleTimer = null;
    }
  }

  #killSlot(slot) {
    if (slot.state === "dead") {
      return;
    }
    slot.state = "dead";
    this.#clearIdleTimer(slot);
    this.#idle.delete(slot);
    this.#busy.delete(slot);
    slot.current = null;
    slot.worker.onmessage = null;
    slot.worker.onerror = null;
    slot.worker.onmessageerror = null;
    try {
      slot.worker.terminate();
    } finally {
      this.#totalTerminated += 1;
    }
  }

  #parkIdle(slot) {
    if (slot.state === "dead") {
      return;
    }
    if (this.#closed) {
      this.#killSlot(slot);
      return;
    }
    this.#busy.delete(slot);
    slot.state = "idle";
    slot.current = null;
    this.#idle.add(slot);
    if (this.#idleTimeoutMs !== undefined) {
      slot.idleTimer = setTimeout(() => {
        if (slot.state === "idle") {
          this.#killSlot(slot);
        }
      }, this.#idleTimeoutMs);
      slot.idleTimer?.unref?.();
    }
  }

  #spawn(module) {
    const worker = this.#createWorker();
    this.#totalCreated += 1;
    const slot = { worker, state: "idle", current: null, idleTimer: null };
    worker.onmessage = (event) => this.#onMessage(slot, event?.data);
    worker.onerror = (event) => {
      event?.preventDefault?.();
      const message = event?.message || "Worker で予期しないエラーが起きた";
      const cause = event?.error;
      const error = cause === undefined ? new Error(message) : new Error(message, { cause });
      this.#handleSlotFailure(slot, error);
    };
    worker.onmessageerror = () => {
      this.#handleSlotFailure(slot, new Error("Worker からの応答を読み取れない"));
    };
    try {
      // WebAssembly.Module は structured clone で渡す（転送リストに入れない）
      worker.postMessage({ type: "init", module });
    } catch (error) {
      this.#killSlot(slot);
      throw error;
    }
    return slot;
  }

  #finishTask(task, value, error) {
    if (task.settled) {
      return;
    }
    task.settled = true;
    task.slot = null;
    if (task.signal && task.onAbort) {
      task.signal.removeEventListener("abort", task.onAbort);
    }
    if (error !== undefined) {
      task.reject(error);
    } else {
      task.resolve(value);
    }
  }

  #onMessage(slot, data) {
    if (slot.state !== "busy" || slot.current === null || !data || typeof data !== "object") {
      return;
    }
    if (data.id !== slot.current.id) {
      return;
    }
    const task = slot.current;
    slot.current = null;

    if (data.type === "result") {
      let decoded;
      try {
        decoded = decodeResult(data.steps);
      } catch (error) {
        this.#killSlot(slot);
        this.#finishTask(task, undefined, error);
        this.#pump();
        return;
      }
      this.#parkIdle(slot);
      this.#finishTask(task, decoded, undefined);
      this.#pump();
      return;
    }

    if (data.type === "error") {
      const error = reconstructError(data.error);
      if (data.fatal || this.#closed) {
        this.#killSlot(slot);
      } else {
        this.#parkIdle(slot);
      }
      this.#finishTask(task, undefined, error);
      this.#pump();
    }
  }

  #handleSlotFailure(slot, error) {
    const task = slot.current;
    this.#killSlot(slot);
    if (task !== null) {
      this.#finishTask(task, undefined, error);
    }
    this.#pump();
  }

  #dispatch(slot, task) {
    if (task.settled) {
      this.#parkIdle(slot);
      return;
    }
    this.#clearIdleTimer(slot);
    this.#idle.delete(slot);
    slot.state = "busy";
    slot.current = task;
    task.slot = slot;
    this.#busy.add(slot);

    let payload;
    try {
      payload = preparePayload(task.job, task.id);
    } catch (error) {
      this.#parkIdle(slot);
      this.#finishTask(task, undefined, error);
      this.#pump();
      return;
    }
    try {
      slot.worker.postMessage(payload.message, payload.transfers);
    } catch (error) {
      // postMessage が投げるのは送信前なので Worker は健全のまま戻せる
      this.#parkIdle(slot);
      this.#finishTask(task, undefined, error);
      this.#pump();
    }
  }

  #rejectQueued(error) {
    const waiting = this.#queue.splice(0);
    for (const task of waiting) {
      this.#finishTask(task, undefined, error);
    }
  }

  #pump() {
    while (!this.#closed && this.#queue.length > 0 && this.#idle.size > 0) {
      const slot = this.#idle.values().next().value;
      const task = this.#queue.shift();
      this.#dispatch(slot, task);
    }
    while (
      !this.#closed &&
      this.#queue.length > 0 &&
      this.#busy.size + this.#idle.size + this.#starting < this.concurrency
    ) {
      this.#starting += 1;
      void this.#startWorker();
    }
  }

  async #startWorker() {
    let module;
    try {
      module = await this.#getModule();
    } catch (error) {
      this.#starting -= 1;
      if (this.#starting === 0 && this.#busy.size === 0 && this.#idle.size === 0) {
        this.#rejectQueued(error);
      }
      return;
    }
    this.#starting -= 1;
    if (this.#closed || this.#queue.length === 0) {
      return;
    }
    let slot;
    try {
      slot = this.#spawn(module);
    } catch (error) {
      const task = this.#queue.shift();
      if (task) {
        this.#finishTask(task, undefined, error);
      }
      if (this.#starting === 0 && this.#busy.size === 0 && this.#idle.size === 0) {
        this.#rejectQueued(error);
      }
      return;
    }
    const task = this.#queue.shift();
    if (task) {
      this.#dispatch(slot, task);
    } else {
      this.#parkIdle(slot);
    }
  }

  /**
   * 1 件のジョブを空いている Worker で実行する。
   * signal が中断された場合、実行中の Worker を terminate() して即座に後始末する。
   */
  run(job, options = {}) {
    if (this.#closed) {
      return Promise.reject(new DOMException("Worker プールは閉じている", "AbortError"));
    }
    const signal = options?.signal;
    if (signal?.aborted) {
      return Promise.reject(abortReason(signal));
    }
    try {
      validateJob(job);
    } catch (error) {
      return Promise.reject(error);
    }
    if (this.#idle.size === 0 && this.#busy.size + this.#starting >= this.concurrency && this.#queue.length >= this.maxQueue) {
      return Promise.reject(new RangeError(`待機キューの上限（${this.maxQueue} 件）を超えた`));
    }

    return new Promise((resolve, reject) => {
      const task = {
        id: ++this.#serial,
        job,
        signal,
        onAbort: null,
        slot: null,
        settled: false,
        resolve,
        reject,
      };
      if (signal) {
        task.onAbort = () => {
          if (task.settled) {
            return;
          }
          const reason = abortReason(signal);
          if (task.slot !== null) {
            // 同期 wasm 実行中はメッセージで止められないため Worker を直接 terminate する
            this.#killSlot(task.slot);
            this.#finishTask(task, undefined, reason);
            this.#pump();
          } else {
            const index = this.#queue.indexOf(task);
            if (index !== -1) {
              this.#queue.splice(index, 1);
            }
            this.#finishTask(task, undefined, reason);
          }
        };
        signal.addEventListener("abort", task.onAbort, { once: true });
      }
      this.#queue.push(task);
      this.#pump();
    });
  }

  /**
   * 複数のジョブを最大 concurrency 個の Worker で並列実行し、必ず入力順に結果を集約して返す。
   * いずれかが失敗または中断された場合、同じバッチの残りの実行中 Worker も停止して後始末する。
   */
  async runAll(jobs, options = {}) {
    if (this.#closed) {
      throw new DOMException("Worker プールは閉じている", "AbortError");
    }
    const signal = options?.signal;
    if (signal?.aborted) {
      throw abortReason(signal);
    }
    const list = Array.from(jobs);
    if (list.length === 0) {
      return [];
    }

    const batch = new AbortController();
    let externalAbort = false;
    const onExternalAbort = () => {
      externalAbort = true;
      batch.abort(abortReason(signal));
    };
    if (signal) {
      signal.addEventListener("abort", onExternalAbort, { once: true });
    }

    const results = new Array(list.length);
    let firstError;
    let hasError = false;
    try {
      await Promise.allSettled(
        list.map((job, index) =>
          this.run(job, { signal: batch.signal }).then(
            (value) => {
              results[index] = value;
            },
            (error) => {
              if (!hasError) {
                hasError = true;
                firstError = error;
                if (!batch.signal.aborted) {
                  batch.abort(error);
                }
              }
            },
          ),
        ),
      );
    } finally {
      if (signal) {
        signal.removeEventListener("abort", onExternalAbort);
      }
    }

    if (externalAbort || signal?.aborted) {
      throw abortReason(signal);
    }
    if (hasError) {
      throw firstError;
    }
    return results;
  }

  /**
   * 複数のジョブを並列実行し、成否を問わず入力順の PromiseSettledResult 配列を返す。
   * signal が中断された場合は実行中 Worker を terminate() し、未完了分を rejected として返す。
   */
  async runAllSettled(jobs, options = {}) {
    if (this.#closed) {
      throw new DOMException("Worker プールは閉じている", "AbortError");
    }
    const signal = options?.signal;
    if (signal?.aborted) {
      throw abortReason(signal);
    }
    const list = Array.from(jobs);
    if (list.length === 0) {
      return [];
    }
    return Promise.allSettled(list.map((job) => this.run(job, { signal })));
  }

  /** 全 Worker を terminate() し、待機中・実行中のジョブをすべて中断して閉じる */
  dispose() {
    if (this.#closed) {
      return;
    }
    this.#closed = true;
    const reason = new DOMException("Worker プールを閉じた", "AbortError");
    const busySlots = [...this.#busy];
    const idleSlots = [...this.#idle];
    for (const slot of busySlots) {
      const task = slot.current;
      this.#killSlot(slot);
      if (task !== null) {
        this.#finishTask(task, undefined, reason);
      }
    }
    for (const slot of idleSlots) {
      this.#killSlot(slot);
    }
    this.#rejectQueued(reason);
  }

  /** dispose() の別名 */
  close() {
    this.dispose();
  }
}

if (typeof Symbol.dispose === "symbol") {
  WorkerPool.prototype[Symbol.dispose] = WorkerPool.prototype.dispose;
}

/** 複数 Web Worker の並列処理プールを作る */
export function createWorkerPool(source, options = {}) {
  return new WorkerPool(source, options);
}
