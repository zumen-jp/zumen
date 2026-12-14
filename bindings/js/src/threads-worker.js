// threads 版の thread-spawn を受ける Web Worker（#965）。主から、モジュールと共有メモリと枠を受け取る。
import { browserPlatform, serveThread } from "./threads.js";

self.addEventListener(
  "message",
  (event) =>
    serveThread(
      event.data,
      browserPlatform,
      () => self.postMessage("ready"),
      () => self.close(),
    ),
  { once: true },
);
