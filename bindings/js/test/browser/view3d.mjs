// 決定 0199 の固定した Playwright と、lockfile で固定した three.js で 3D の表示部品を検査する。外へ通信せず、合成入力だけを読む。
// peer dependency の範囲に入れた r 版（View3D の THREE_REVISIONS）を、どれも同じ検査に通す。
import assert from "node:assert/strict";
import { appendFileSync, readFileSync } from "node:fs";
import { dirname, extname, join, normalize, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, firefox, webkit } from "playwright";
import { chromiumLaunchOptions } from "./launch.mjs";

const browsers = { chromium, firefox, webkit };
const [name, wasmPath] = process.argv.slice(2);
if (!browsers[name] || !wasmPath) throw new Error("使い方: node bindings/js/test/browser/view3d.mjs <chromium|firefox|webkit> <zumen_abi1.wasm>");
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../../..");
const origin = `http://localhost:${process.env.ZUMEN_TEST_PORT ?? 24121}`;
/** 検査する three.js。node_modules の中の名前で、新しい版から並べる */
const threes = ["three", "three-r187"];
const ifc = JSON.parse(readFileSync(join(root, "bindings/conformance/cases/scene3d.json"), "utf8")).steps.find((s) => s.push).push;
const pushed = (name) => JSON.parse(readFileSync(join(root, `bindings/conformance/cases/${name}.json`), "utf8")).steps.find((s) => s.push).push;
const layers = { las: pushed("scene3d_pointcloud"), gml: pushed("geo_scene3d") };
const importmap = (webgpu) => JSON.stringify({
  imports: {
    "@zumen-jp/zumen": "/bindings/js/src/index.js",
    three: "/three/build/three.module.js",
    "three/webgpu": webgpu,
    "three/tsl": "/three/build/three.tsl.js",
  },
});

/** three.js の 1 つの版を読むページを開き、外への要求と例外を failures に集める */
async function open(browser, directory, failures, revision = null) {
  const page = await browser.newPage();
  // revision を渡すと、本体の REVISION だけを差し替えて、検査していない版に見せる
  const webgpu = revision === null ? "/three/build/three.webgpu.js" : "/other-three.js";
  await page.route("**/*", async (route) => {
    const url = new URL(route.request().url());
    if (url.origin !== origin) { failures.push(`外への要求: ${url.origin}`); return route.abort(); }
    const path = normalize(decodeURIComponent(url.pathname).slice(1)).split(sep).join("/");
    if (url.pathname === "/") return route.fulfill({ contentType: "text/html", body: `<!doctype html><meta charset="utf-8"><title>view3d test</title><script type="importmap">${importmap(webgpu)}</script>` });
    if (path === "other-three.js") {
      return route.fulfill({ contentType: "text/javascript", body: `export * from "/three/build/three.webgpu.js";\nexport const REVISION = ${JSON.stringify(revision)};` });
    }
    if (path === "zumen_abi1.wasm") return route.fulfill({ contentType: "application/wasm", body: readFileSync(wasmPath) });
    let file = null;
    if (path.startsWith("three/build/")) file = join(here, "node_modules", directory, path.slice("three/".length));
    else if (["bindings/js/src/", "packages/view3d/src/", "packages/view3d/test/", "packages/view2d/src/", "packages/view2d/test/fixtures.mjs"].some((prefix) => path.startsWith(prefix))) file = join(root, path);
    if (file === null) return route.fulfill({ status: 404, body: "" });
    const contentType = [".js", ".mjs"].includes(extname(path)) ? "text/javascript" : "application/octet-stream";
    return route.fulfill({ contentType, body: readFileSync(file) });
  });
  page.on("pageerror", (error) => failures.push(error.message));
  if (process.env.ZUMEN_VIEW3D_TRACE) page.on("console", (message) => console.log(message.text()));
  await page.goto(origin);
  return page;
}

async function check(browser, directory) {
  const three = JSON.parse(readFileSync(join(here, "node_modules", directory, "package.json"), "utf8")).version;
  const failures = [];
  const page = await open(browser, directory, failures);
  const result = await page.evaluate(async ({ ifc, layers, requireWebGPU }) => {
    const adapter = (await globalThis.navigator.gpu?.requestAdapter())
      ?? (await globalThis.navigator.gpu?.requestAdapter({ fallbackAdapter: true }));
    if (!adapter && !requireWebGPU) {
      const { View3D, View3DError } = await import("/packages/view3d/src/index.js");
      let caught = null;
      try { await View3D.create(globalThis.document.createElement("canvas"), { width: 50, height: 50 }); } catch (error) { caught = error; }
      if (!(caught instanceof View3DError && caught.reason === "webgpu-unavailable")) {
        throw new Error(`WebGPU がない環境での例外: ${caught?.reason ?? caught}`);
      }
      return { skippedNoWebGPU: true, assertions: 1 };
    }
    const { testView3D } = await import("/packages/view3d/test/browser.mjs");
    return await testView3D("/zumen_abi1.wasm", ifc, layers);
  }, { ifc, layers, requireWebGPU: name === "chromium" });
  if (failures.length) throw new Error(failures.join("\n"));
  if (result.skippedNoWebGPU) {
    const line = `${name} ${browser.version()}・three.js ${three}: WebGPU 非対応環境のため webgpu-unavailable の拒否（1 件）を確認`;
    console.log(line);
    if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `\n${line}\n`);
  } else {
    const lines = [
      `${name} ${browser.version()}・three.js ${three}: view3d の検査 ${result.assertions} 件、デバイス喪失は ${result.contextLoss === "checked" ? "確認" : "未確認"}`,
      `${name}: 合成シーンの CPU の時間（ms）: ${JSON.stringify(result.timings)}。描画の完了は snapshot までの時間で、GPU の時間の計測ではない`,
      `${name}: 確定したバイト数: ${JSON.stringify(result.bytes)}。メモリの観測（JS ヒープ、取れる環境だけ）: ${result.memory ?? "なし"}`,
      `${name}: コアの ZMS3 との列の一致と描画: ${JSON.stringify(result.core)}`,
      `${name}: 合成の点群（100 万点・64 塊）の CPU の時間（ms）: ${JSON.stringify(result.pointcloud)}。実データの大きな点群は未確認`,
    ];
    for (const line of lines) console.log(line);
    if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `\n${lines.join("\n\n")}\n`);
  }
  await page.close();
}

/** 検査した r 版が peer dependency の範囲と合い、ほかの版を three-version で拒むことを確かめる */
async function checkRevisions(browser) {
  const failures = [];
  const page = await open(browser, threes[0], failures, "186");
  const { revisions, latest, reason } = await page.evaluate(async () => {
    const { THREE_REVISION, THREE_REVISIONS, View3D } = await import("/packages/view3d/src/index.js");
    const reason = await View3D.create(globalThis.document.createElement("canvas"), { width: 50, height: 50 }).then(() => null, (error) => error.reason);
    return { revisions: [...THREE_REVISIONS], latest: THREE_REVISION, reason };
  });
  await page.close();
  if (failures.length) throw new Error(failures.join("\n"));
  const minors = threes.map((directory) => JSON.parse(readFileSync(join(here, "node_modules", directory, "package.json"), "utf8")).version.split(".")[1]);
  assert.deepEqual([...minors].reverse(), revisions, "検査した three.js と THREE_REVISIONS");
  assert.equal(latest, minors[0], "THREE_REVISION はいちばん新しい版");
  const range = `>=0.${revisions[0]}.0 <0.${Number(latest) + 1}.0`;
  for (const pkg of ["view3d", "react"]) {
    assert.equal(JSON.parse(readFileSync(join(root, `packages/${pkg}/package.json`), "utf8")).peerDependencies.three, range, `${pkg} の three の範囲`);
  }
  assert.equal(reason, "three-version", "検査していない r 版の拒否");
}

const launchOptions = name === "chromium" ? chromiumLaunchOptions(chromium) : {};
const browser = await browsers[name].launch(launchOptions);
try {
  await checkRevisions(browser);
  for (const directory of threes) await check(browser, directory);
} finally { await browser.close(); }
