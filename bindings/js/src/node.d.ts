// Node.js から、パッケージに入れた wasm のモジュールを読み込む入口の型（決定 0259）。

import type { ThreadedZumen, ThreadsOptions, Zumen } from "./index.js";

export * from "./index.js";
export { openProcess, ProcessError, ProcessSession, type ProcessLimits } from "./process.js";
export * from "./live.js";

/** パッケージに入れた wasm（zumen_abi1.wasm）を読み込む。コンパイルは 1 度だけにし、呼ぶたびに新しいインスタンスを返す */
export declare function loadBundled(): Promise<Zumen>;

/** パッケージに入れた threads 版の wasm（zumen_abi1_drawing_threads.wasm）を、worker_threads で読み込む（#965） */
export declare function loadBundledThreads(options?: ThreadsOptions): Promise<ThreadedZumen>;
