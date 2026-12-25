// threads 版の thread-spawn を受ける、Node.js の Worker（#965）。主から、モジュールと共有メモリと枠を受け取る。
import { parentPort, workerData } from "node:worker_threads";

import { nodePlatform } from "./threads-node.js";
import { serveThread } from "./threads.js";

serveThread(
  workerData,
  nodePlatform,
  () => parentPort.postMessage("ready"),
  () => {},
);
