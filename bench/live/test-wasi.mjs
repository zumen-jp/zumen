// wasm32-wasip1 の Rust 単体テストを、公開・合成入力のあるリポジトリだけを渡して実行する。
// 使い方: node bench/live/test-wasi.mjs <テスト.wasm> <リポジトリ> [テストの引数]...
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { WASI } from "node:wasi";

const [path, repository, ...args] = process.argv.slice(2);
if (!path || !repository) {
  throw new Error("使い方: node bench/live/test-wasi.mjs <テスト.wasm> <リポジトリ> [テストの引数]...");
}
const repo = resolve(repository);
const wasi = new WASI({
  version: "preview1",
  args: ["zumen-acad-tests", ...args],
  env: { RUST_TEST_THREADS: "1" },
  preopens: { [repo]: repo },
  returnOnExit: true,
});
const module = await WebAssembly.compile(readFileSync(path));
const instance = await WebAssembly.instantiate(module, wasi.getImportObject());
process.exitCode = wasi.start(instance);
