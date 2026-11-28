// 複数 Web Worker 並列処理プールの型定義（#947・決定 0013）。

import type { Bytes } from "./index.js";
import type { Request, Response, SessionOptions } from "./messages.js";

/** wasm モジュールの供給元。関数を渡すと失敗後の再試行もできる */
export type WorkerWasmSource =
  | WebAssembly.Module
  | Bytes
  | globalThis.Response
  | PromiseLike<WebAssembly.Module | Bytes | globalThis.Response>
  | (() => WebAssembly.Module | Bytes | globalThis.Response | PromiseLike<WebAssembly.Module | Bytes | globalThis.Response>);

/** Web Worker 互換インターフェース（テスト用モックやカスタム実装を受け入れる） */
export interface WorkerLike {
  onmessage: ((event: { readonly data: unknown }) => void) | null;
  onerror: ((event: { readonly message?: string; readonly error?: unknown; preventDefault?(): void }) => void) | null;
  onmessageerror: ((event: unknown) => void) | null;
  postMessage(message: unknown, transfer?: Transferable[]): void;
  terminate(): void;
}

/** createWorkerPool の設定 */
export interface WorkerPoolOptions {
  /** 最大同時実行 Worker 数。省略時は min(4, max(1, navigator.hardwareConcurrency ?? 2)) */
  readonly concurrency?: number;
  /** 待機キューの上限件数。既定は 1024 */
  readonly maxQueue?: number;
  /** アイドル Worker を自動終了するまでのミリ秒。省略時は dispose まで保持する */
  readonly idleTimeoutMs?: number;
  /**
   * Web Worker の生成関数。省略時はパッケージ同梱の module Worker を使う。
   * テスト用モックや独自バンドル構成の注入に使える。
   */
  readonly createWorker?: () => Worker | WorkerLike;
}

/** Worker 内で実行する 1 回の call 手順 */
export interface WorkerCallStep {
  /** 呼ぶ要求。v を省略した場合は SCHEMA_MAJOR を補う */
  readonly request: (Omit<Request, "v"> & { readonly v?: number }) | ({ readonly op: string; readonly v?: number } & Record<string, unknown>);
  /**
   * 取り出す blob の指定。
   * true なら応答の blobs（または result.blob）をすべて取り出す。数値または数値配列なら指定番号を取り出す。
   */
  readonly take?: boolean | number | readonly number[];
}

/** Worker プールへ渡す 1 件のジョブ */
export interface WorkerJob {
  /** セッションを開く設定。省略時は既定 */
  readonly sessionOptions?: SessionOptions | string | Bytes;
  /** セッションへ push する入力（名前 -> バイト列または文字列） */
  readonly inputs?: Readonly<Record<string, Bytes | string>>;
  /** 順番に実行する call の手順 */
  readonly calls: readonly WorkerCallStep[];
  /**
   * true にすると専有可能な入力 ArrayBuffer をコピーせず転送する（呼び出し側で再利用不可になる）。
   * 既定は false（安全な複製を転送する）。
   */
  readonly transferInputs?: boolean;
}

/** run / runAll / runAllSettled の実行オプション */
export interface WorkerRunOptions {
  /** 中断シグナル。実行中の Worker は terminate() で即座に終了する */
  readonly signal?: AbortSignal;
}

/** 取り出したバイナリ 1 件 */
export interface WorkerTakenBlob {
  readonly id: number;
  readonly bytes: Uint8Array;
}

/** 1 手順の実行結果 */
export interface WorkerStepResult {
  /** コアが返した応答 JSON の生の UTF-8 バイト列（単一実行の callBytes とビット一致） */
  readonly responseBytes: Uint8Array;
  /** responseBytes を JSON.parse した応答 */
  readonly response: Response;
  /** take で取り出したバイナリ一覧 */
  readonly blobs: readonly WorkerTakenBlob[];
  /** 最初に取り出したバイナリ（なければ undefined） */
  readonly blob: Uint8Array | undefined;
}

/** 1 ジョブの実行結果 */
export interface WorkerJobResult {
  /** calls と同じ順の各手順結果 */
  readonly steps: readonly WorkerStepResult[];
  /** 最後の手順の応答（calls が空なら undefined） */
  readonly response: Response | undefined;
  /** 最後の手順の生の応答 JSON バイト列（calls が空なら undefined） */
  readonly responseBytes: Uint8Array | undefined;
  /** 最後に取り出したバイナリ（なければ undefined） */
  readonly blob: Uint8Array | undefined;
}

/** Worker プールの状態 */
export interface WorkerPoolStats {
  readonly concurrency: number;
  readonly active: number;
  readonly idle: number;
  readonly queued: number;
  readonly totalCreated: number;
  readonly totalTerminated: number;
  readonly closed: boolean;
}

/** 複数 Web Worker の並列処理プール */
export declare class WorkerPool {
  constructor(source: WorkerWasmSource, options?: WorkerPoolOptions);
  readonly concurrency: number;
  readonly maxQueue: number;
  readonly closed: boolean;
  readonly stats: WorkerPoolStats;
  /** 1 件のジョブを実行する */
  run(job: WorkerJob, options?: WorkerRunOptions): Promise<WorkerJobResult>;
  /** 複数のジョブを並列実行し、必ず入力順に結果を集約して返す */
  runAll(jobs: Iterable<WorkerJob>, options?: WorkerRunOptions): Promise<WorkerJobResult[]>;
  /** 複数のジョブを並列実行し、成否を問わず入力順の settled 結果を返す */
  runAllSettled(jobs: Iterable<WorkerJob>, options?: WorkerRunOptions): Promise<PromiseSettledResult<WorkerJobResult>[]>;
  /** 全 Worker を terminate() し、待機・実行中ジョブを中断して閉じる */
  dispose(): void;
  /** dispose() の別名 */
  close(): void;
}

/** crossOriginIsolated に依存しない複数 Web Worker 並列処理プールを作る */
export declare function createWorkerPool(source: WorkerWasmSource, options?: WorkerPoolOptions): WorkerPool;
