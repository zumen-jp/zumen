// zumen の wasm のモジュールを呼ぶ薄いラッパー（決定 0011・0194）。
//
// ブラウザーと Node.js の両方で、標準の WebAssembly の API だけを使う。wasm-bindgen は使わない。
// API の関数（schema/boundary.toml）を、セッションのメソッドにして出す。要求と応答の型は messages.d.ts にある。
// wasm の中のパニックとメモリ不足は trap になり、そのインスタンスはもう使えない。ラッパーは、それからの呼び出しを
// panicked にする。ホストは、モジュールを読み込み直す（決定 0010・0259）。

import { Session, Zumen, load, loadSync } from "./core.js";
import { Modules } from "./modules.js";
import { browserPlatform, loadThreadsWith } from "./threads.js";

export * from "./constants.js";
export { ZumenError } from "./error.js";
export { Session, Zumen, load, loadSync };
export { Scene, readScene } from "./scene.js";
export { Scene3D, readScene3D } from "./scene3d.js";
export * from "./scene3d-layout.js";
export { detect, modulesWith } from "./modules.js";
export { openRanged } from "./ranged.js";
export { DEFAULT_CACHE_SCHEMA_VERSION, OpfsCache, computeCacheKey, createOpfsCache } from "./opfs-cache.js";
export { WorkerPool, createWorkerPool } from "./worker-pool.js";
export { ThreadedZumen, threadsSupported } from "./threads.js";

/**
 * 分けた wasm のモジュール（決定 0013・0221）を、要るときに読み込む。`loaders` は、モジュールの名前（MODULES）から、
 * `load` に渡せるもの（fetch の応答など）を返す関数を引く表。`plugins` は、プラグインを束ねたモジュール（決定 0243）の
 * 一覧で、コアのどの形式でもない入力を、その判定の規則で試す
 */
export function loadModules(loaders, plugins = []) {
  return new Modules(loaders, load, plugins);
}

/**
 * 共有メモリの threads 版の wasm（zumen_abi1_drawing_threads.wasm）を読み込む（#965）。DXF・DWG・JWW の文書エンジンを
 * 作るときと変更を当てるときに、Worker のスレッドで並列に動く。Worker の中で使い、ブラウザーでは cross-origin isolation が要る。
 * 動かせない場所では例外になるので、先に threadsSupported で確かめ、だめなら load で既定のモジュールを読む
 */
export function loadThreads(source, options) {
  return loadThreadsWith(browserPlatform, source, options);
}
