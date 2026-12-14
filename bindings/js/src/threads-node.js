// Node.js の worker_threads で、threads 版の thread-spawn を受ける（#965）。
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";

import { serveThread } from "./threads.js";

export const nodePlatform = {
  start(data, onError) {
    const worker = new Worker(new URL(import.meta.url), { workerData: data });
    // 枠の Worker は待ち続けるので、それだけでプロセスを止めないようにする
    worker.unref();
    const ready = new Promise((resolve, reject) => {
      worker.once("message", () => resolve());
      worker.once("error", reject);
    });
    worker.on("error", onError);
    return { ready, terminate: () => void worker.terminate() };
  },
};

if (!isMainThread && workerData?.memory instanceof WebAssembly.Memory && "slots" in workerData) {
  serveThread(
    workerData,
    nodePlatform,
    () => parentPort.postMessage("ready"),
    () => {},
  );
}
