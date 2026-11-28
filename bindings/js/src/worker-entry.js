// 複数 Worker 並列処理プールの Web Worker 本体（#947・決定 0013）。
//
// 主スレッドで 1 度だけコンパイルした WebAssembly.Module を structured clone で受け取り、
// ジョブごとに新しいインスタンスとセッションを作って同期 API を実行する。
// 応答 JSON のバイト列と取り出した blob（ZMSC・ZMS3・L2 バイナリなど）は専有 ArrayBuffer として転送する。

import { SCHEMA_MAJOR } from "./constants.js";
import { loadSync } from "./core.js";
import { ZumenError } from "./error.js";

const decoder = new TextDecoder();

/** 初期化したコンパイル済み wasm モジュール */
let compiledModule = null;

function resolveBlobIds(take, response) {
  if (take === undefined || take === false) {
    return [];
  }
  if (take === true) {
    if (Array.isArray(response?.blobs) && response.blobs.length > 0) {
      return response.blobs.map((entry) => entry.id);
    }
    if (typeof response?.result?.blob === "number") {
      return [response.result.blob];
    }
    return [];
  }
  if (typeof take === "number") {
    return [take];
  }
  if (Array.isArray(take)) {
    return [...take];
  }
  throw new TypeError("take には boolean・数値・数値配列を指定する");
}

function addTransferable(bytes, transfers) {
  if (
    bytes instanceof Uint8Array &&
    bytes.byteOffset === 0 &&
    bytes.byteLength === bytes.buffer.byteLength &&
    Object.prototype.toString.call(bytes.buffer) === "[object ArrayBuffer]"
  ) {
    transfers.add(bytes.buffer);
  }
}

function serializeError(error) {
  if (error instanceof ZumenError) {
    const bytes = error.bytes === null ? null : new Uint8Array(error.bytes);
    return {
      kind: "ZumenError",
      name: error.name,
      message: error.message,
      operation: error.operation,
      code: error.code,
      status: error.status,
      bytes,
      causeName: error.cause instanceof Error ? error.cause.name : undefined,
      causeMessage: error.cause instanceof Error ? error.cause.message : error.cause === undefined ? undefined : String(error.cause),
    };
  }
  if (error instanceof Error) {
    return {
      kind: "Error",
      name: error.name,
      message: error.message,
    };
  }
  return {
    kind: "Error",
    name: "Error",
    message: String(error),
  };
}

self.onmessage = ({ data }) => {
  if (!data || typeof data !== "object") {
    return;
  }
  if (data.type === "init") {
    compiledModule = data.module;
    return;
  }
  if (data.type !== "run") {
    return;
  }
  const { id, sessionOptions, inputs, calls } = data;
  let zumen = null;
  let session = null;
  try {
    if (compiledModule === null) {
      throw new Error("wasm のモジュールが初期化されていない");
    }
    // ジョブごとに新しいインスタンスを使い、ピーク時の wasm メモリを次回以降に残さない
    zumen = loadSync(compiledModule);
    session = sessionOptions === undefined ? zumen.open() : zumen.open(sessionOptions);
    if (Array.isArray(inputs)) {
      for (const [name, value] of inputs) {
        session.push(name, value);
      }
    }
    const steps = [];
    const transfers = new Set();
    for (const step of calls) {
      const request = step.request.v === undefined ? { ...step.request, v: SCHEMA_MAJOR } : step.request;
      const responseBytes = session.callBytes(JSON.stringify(request));
      const response = JSON.parse(decoder.decode(responseBytes));
      const blobIds = resolveBlobIds(step.take, response);
      const blobs = [];
      for (const blobId of blobIds) {
        const bytes = session.take(blobId);
        addTransferable(bytes, transfers);
        blobs.push({ id: blobId, bytes });
      }
      addTransferable(responseBytes, transfers);
      steps.push({ responseBytes, blobs });
    }
    self.postMessage({ type: "result", id, steps }, [...transfers]);
  } catch (error) {
    const serialized = serializeError(error);
    const transfers = new Set();
    if (serialized.bytes) {
      addTransferable(serialized.bytes, transfers);
    }
    const fatal = zumen?.broken === true || serialized.status === "panicked";
    self.postMessage({ type: "error", id, error: serialized, fatal }, [...transfers]);
  } finally {
    session?.close();
  }
};
