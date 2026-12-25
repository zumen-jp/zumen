// Node.js の worker_threads で、threads 版の thread-spawn を受ける（#965）。
import { Worker } from "node:worker_threads";

/** Node.js の Worker。bundler が見つけられるように、new Worker の中に、Worker の本体のファイルを指す URL を書く */
export const nodePlatform = {
  start(data, onError) {
    const worker = new Worker(new URL("./threads-node-worker.js", import.meta.url), { workerData: data });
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
