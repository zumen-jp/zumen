// Node.js から、パッケージに入れた wasm のモジュール（zumen_abi1.wasm）を読み込む入口（決定 0259）。
//
// wasm は new URL(…, import.meta.url) の形で指す。Node.js はこのまま読み、Next.js の Turbopack はこの形を辿って、
// 組んだ出力に wasm を入れる。webpack で組むときは、パッケージを serverExternalPackages に入れ、組まずに Node.js に読ませる。

import { readFile } from "node:fs/promises";

import { load } from "./index.js";
import { nodePlatform } from "./threads-node.js";
import { loadThreadsWith } from "./threads.js";

export * from "./index.js";
export { openProcess, ProcessError, ProcessSession } from "./process.js";
export { openLiveProcess, LiveProcess } from "./live.js";

/** コンパイルしたモジュール。失敗したら捨て、次に呼んだときにやり直す */
let compiled;

/** パッケージに入れた wasm を読み込む。コンパイルは 1 度だけにし、呼ぶたびに新しいインスタンスを返す */
export function loadBundled() {
  compiled ??= readFile(new URL("../zumen_abi1.wasm", import.meta.url))
    .then((bytes) => WebAssembly.compile(bytes))
    .catch((error) => {
      compiled = undefined;
      throw error;
    });
  return load(compiled);
}

/** threads 版を、Node.js の worker_threads で読み込む。引数は index の loadThreads と同じ（#965） */
export function loadThreads(source, options) {
  return loadThreadsWith(nodePlatform, source, options);
}

/** threads 版のコンパイルしたモジュール。失敗したら捨て、次に呼んだときにやり直す */
let compiledThreads;

/** パッケージに入れた threads 版の wasm（zumen_abi1_drawing_threads.wasm）を読み込む。呼ぶたびに新しい枠の Worker を起こす */
export function loadBundledThreads(options) {
  compiledThreads ??= readFile(new URL("../zumen_abi1_drawing_threads.wasm", import.meta.url))
    .then((bytes) => WebAssembly.compile(bytes))
    .catch((error) => {
      compiledThreads = undefined;
      throw error;
    });
  return loadThreads(compiledThreads, options);
}
