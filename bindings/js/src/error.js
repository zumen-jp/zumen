// API のエラー型（決定 0011・0194）。index.js と worker-pool.js で共有する。

import { STATUS } from "./constants.js";

const decoder = new TextDecoder();

/** API の関数が ok でない状態を返したか、wasm の中から例外が出た */
export class ZumenError extends Error {
  /**
   * @param {string} operation 呼んだ API の関数
   * @param {number} code 状態コード
   * @param {Uint8Array | null} bytes 応答の JSON。書かれなかったときは null
   * @param {unknown} [cause] wasm の中から出た例外（trap など）
   */
  constructor(operation, code, bytes, cause) {
    const status = STATUS[code] ?? `unknown(${code})`;
    super(`${operation} が ${status} を返した`, cause === undefined ? undefined : { cause });
    this.name = "ZumenError";
    this.operation = operation;
    this.code = code;
    this.status = status;
    this.bytes = bytes;
  }

  /** 応答。書かれなかったときは undefined */
  get response() {
    return this.bytes === null ? undefined : JSON.parse(decoder.decode(this.bytes));
  }
}
