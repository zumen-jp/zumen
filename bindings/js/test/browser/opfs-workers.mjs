// OPFS キャッシュと複数 Web Worker 並列処理の実ブラウザー検証（Playwright Chromium、#947）。
//
// 使い方: node bindings/js/test/browser/opfs-workers.mjs <zumen_abi1.wasm>
//
// crossOriginIsolated が false の通常オリジン（localhost、COOP/COEP なし）で以下を検証する:
// 1. 実 OPFS: 初回生成（ZMSC・ZMS3・ZMDR）→ヒット→ページ再読込後ヒット→バージョン/設定変更失効→
//    破損検出と修復→容量上限 LRU 破棄→OPFS 非対応フォールバック
// 2. 実複数 Worker: 並列結果の応答 JSON・シーン blob の SHA-256 が単一実行と入力順でビット一致、
//    ZumenError の診断伝播、AbortSignal 中断時の terminate() と再構築、Worker 異常終了復旧、
//    dispose() 後の page.workers().length === 0（リーク不在）

import assert from "node:assert/strict";
import { appendFileSync, readFileSync } from "node:fs";
import { extname, join, normalize, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

import { chromium } from "playwright";

const [wasmPath] = process.argv.slice(2);
if (!wasmPath) {
  console.error("使い方: node bindings/js/test/browser/opfs-workers.mjs <zumen_abi1.wasm>");
  process.exit(2);
}

const here = fileURLToPath(new URL(".", import.meta.url));
const repository = resolve(here, "../../../..");
// Secure Context（OPFS と crypto.subtle が使える）かつ COOP/COEP なし（crossOriginIsolated === false）
const ORIGIN = `http://localhost:${process.env.ZUMEN_TEST_PORT ?? 24133}`;
const WASM_PATH = "/zumen_abi1.wasm";
const SERVED = ["bindings/js/src/"];
const TYPES = { ".js": "text/javascript", ".mjs": "text/javascript", ".wasm": "application/wasm" };

const wasmBytes = readFileSync(wasmPath);

async function serve(route) {
  const path = decodeURIComponent(new URL(route.request().url()).pathname);
  if (path === "/") {
    return route.fulfill({
      contentType: "text/html; charset=utf-8",
      body: '<!doctype html><meta charset="utf-8"><title>zumen opfs-workers</title>',
    });
  }
  if (path === WASM_PATH) {
    return route.fulfill({ contentType: TYPES[".wasm"], body: wasmBytes });
  }
  if (path === "/crash-worker.mjs") {
    return route.fulfill({
      contentType: TYPES[".mjs"],
      body: `self.onmessage = ({ data }) => {
  if (data?.type === "run") {
    throw new Error("simulated worker crash");
  }
};`,
    });
  }
  if (path === "/trap-worker.mjs") {
    return route.fulfill({
      contentType: TYPES[".mjs"],
      body: `self.onmessage = ({ data }) => {
  if (data?.type === "run") {
    self.postMessage({
      type: "error",
      id: data.id,
      fatal: true,
      error: {
        kind: "ZumenError",
        operation: "zm_call",
        code: 4,
        status: "panicked",
        bytes: null,
        causeName: "RuntimeError",
        causeMessage: "simulated wasm trap",
      },
    });
  }
};`,
    });
  }
  const relative = normalize(path.slice(1)).split(sep).join("/");
  if (!SERVED.some((prefix) => relative.startsWith(prefix))) {
    return route.fulfill({ status: 404, body: "" });
  }
  return route.fulfill({
    contentType: TYPES[extname(relative)] ?? "application/octet-stream",
    body: readFileSync(join(repository, relative)),
  });
}

const failures = [];
const browser = await chromium.launch();
const version = browser.version();
try {
  const context = await browser.newContext();
  await context.route(`${ORIGIN}/**`, serve);
  const page = await context.newPage();
  page.on("pageerror", (error) => failures.push(`ページのエラー: ${error.message}`));
  await page.goto(`${ORIGIN}/`);

  // --- Suite A: 実 OPFS キャッシュ（初回生成・ヒット・ZMSC/ZMS3/ZMDR・再読込前保存） ---
  const opfsPhase1 = await page.evaluate(async (wasmUrl) => {
    const {
      ZumenError,
      createOpfsCache,
      load,
      readScene,
      readScene3D,
    } = await import("/bindings/js/src/index.js");
    const { createOpfsCache: createBrowserOpfsCache } = await import("/bindings/js/src/browser.js");

    const encoder = new TextEncoder();
    const sha256 = async (bytes) =>
      Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)), (b) => b.toString(16).padStart(2, "0")).join("");

    function makeDxf(lines, seed = 0) {
      let body = "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n";
      for (let i = 0; i < lines; i++) {
        body += `0\nLINE\n8\n0\n10\n${seed}\n20\n${i}\n11\n${seed + i + 1}\n21\n${i}\n`;
      }
      body += "0\nENDSEC\n0\nEOF\n";
      return encoder.encode(body);
    }

    const plyBytes = encoder.encode(
      "ply\nformat ascii 1.0\nelement vertex 3\nproperty float x\nproperty float y\nproperty float z\nend_header\n0 0 0\n1 0 0\n0 1 1\n",
    );

    const zumen = await load(fetch(wasmUrl));
    const namespace = "zumen-e2e-opfs";
    const cache = createOpfsCache({ namespace });
    await cache.clear();
    if (!(await cache.isAvailable())) {
      throw new Error("Chromium localhost で OPFS が利用不可になっている");
    }

    const dxfBytes = makeDxf(12, 1);
    let sceneComputes = 0;
    const coldScene = await cache.getOrCompute(
      { input: dxfBytes, kind: "scene", options: { from: "space/0", tolerance: 0.5 } },
      async () => {
        sceneComputes += 1;
        const session = zumen.open();
        try {
          session.push("a.dxf", dxfBytes);
          const opened = session.call({ v: 1, op: "open", input: "a.dxf", doc: "a.dxf" });
          const sceneRes = session.call({ v: 1, op: "scene", doc: "a.dxf", from: "space/0", tolerance: 0.5 });
          const blob = session.take(sceneRes.result.blob);
          return { blob, meta: { opened: opened.result, scene: sceneRes.result } };
        } finally {
          session.close();
        }
      },
    );
    if (coldScene.hit !== false || coldScene.stored !== true || sceneComputes !== 1) {
      throw new Error(`初回生成の状態が不正: ${JSON.stringify(coldScene)}`);
    }
    const coldSceneHash = await sha256(coldScene.value.blob);
    const parsed2d = readScene(coldScene.value.blob);
    if (parsed2d.rows("line_xy") !== 24) {
      throw new Error(`ZMSC の line_xy 行数が不正: ${parsed2d.rows("line_xy")}`);
    }

    // 同じ設定（オブジェクトキー順違い）でキャッシュヒット
    const warmScene = await cache.getOrCompute(
      { input: dxfBytes, kind: "scene", options: { tolerance: 0.5, from: "space/0" } },
      async () => {
        sceneComputes += 1;
        throw new Error("ヒット時に compute は呼ばれない");
      },
    );
    if (warmScene.hit !== true || sceneComputes !== 1) {
      throw new Error("2 回目でキャッシュヒットしていない");
    }
    const warmSceneHash = await sha256(warmScene.value.blob);
    if (warmSceneHash !== coldSceneHash) {
      throw new Error("キャッシュヒットの ZMSC ハッシュが初回と一致しない");
    }
    if (JSON.stringify(warmScene.value.meta) !== JSON.stringify(coldScene.value.meta)) {
      throw new Error("キャッシュヒットのメタデータが初回と一致しない");
    }

    // ZMS3（3D シーン）のキャッシュ
    const cold3d = await cache.getOrCompute({ input: plyBytes, kind: "scene3d" }, async () => {
      const session = zumen.open();
      try {
        session.push("a.ply", plyBytes);
        session.call({ v: 1, op: "open", input: "a.ply", doc: "a.ply" });
        const res = session.call({ v: 1, op: "scene3d", doc: "a.ply" });
        return { blob: session.take(res.result.blob), meta: res.result };
      } finally {
        session.close();
      }
    });
    const warm3d = await cache.get({ input: plyBytes, kind: "scene3d" });
    if (!warm3d?.blob || (await sha256(warm3d.blob)) !== (await sha256(cold3d.value.blob))) {
      throw new Error("ZMS3 の OPFS ヒットが一致しない");
    }
    const parsed3d = readScene3D(warm3d.blob);
    if (parsed3d.rows("point_xyz") !== 3) {
      throw new Error(`ZMS3 の点数が不正: ${parsed3d.rows("point_xyz")}`);
    }

    // L2 図面バイナリ（ZMDR）のキャッシュ（lift）
    const coldL2 = await cache.getOrCompute({ input: dxfBytes, kind: "drawing" }, async () => {
      const session = zumen.open();
      try {
        session.push("a.dxf", dxfBytes);
        session.call({ v: 1, op: "open", input: "a.dxf", doc: "a.dxf" });
        const res = session.call({ v: 1, op: "lift", doc: "a.dxf" });
        return { blob: session.take(res.result.blob), meta: res.result };
      } finally {
        session.close();
      }
    });
    const warmL2 = await cache.get({ input: dxfBytes, kind: "drawing" });
    if (!warmL2?.blob || (await sha256(warmL2.blob)) !== (await sha256(coldL2.value.blob))) {
      throw new Error("L2 バイナリの OPFS ヒットが一致しない");
    }
    const zmdrMagic = new TextDecoder().decode(warmL2.blob.subarray(0, 4));
    if (zmdrMagic !== "ZMDR") {
      throw new Error(`L2 バイナリのマジックが不正: ${zmdrMagic}`);
    }

    // 設定変更 → ミス
    const diffConfig = await cache.get({ input: dxfBytes, kind: "scene", options: { from: "space/0", tolerance: 2.0 } });
    if (diffConfig !== undefined) {
      throw new Error("設定変更でキャッシュが失効していない");
    }

    // 破損検出: 実 OPFS の .zmc ファイルの末尾バイトを反転する
    const root = await navigator.storage.getDirectory();
    const dir = await root.getDirectoryHandle(namespace);
    const corruptName = `${coldScene.key}.zmc`;
    {
      const handle = await dir.getFileHandle(corruptName);
      const raw = new Uint8Array(await (await handle.getFile()).arrayBuffer());
      raw[raw.length - 1] ^= 0xff;
      const w = await handle.createWritable();
      await w.write(raw);
      await w.close();
    }
    const afterBlobCorrupt = await cache.get({ input: dxfBytes, kind: "scene", options: { from: "space/0", tolerance: 0.5 } });
    if (afterBlobCorrupt !== undefined) {
      throw new Error("blob 破損を検出できていない");
    }
    let stillExists = true;
    try {
      await dir.getFileHandle(corruptName);
    } catch (error) {
      if (error?.name === "NotFoundError") stillExists = false;
    }
    if (stillExists) {
      throw new Error("破損ファイルが自動削除されていない");
    }
    const statsAfterCorrupt = await cache.stats();
    if (statsAfterCorrupt.corruptions < 1) {
      throw new Error("破損カウントが増えていない");
    }

    // 再生成で自動修復し、さらにヘッダー改ざんも検出する
    const healed = await cache.getOrCompute(
      { input: dxfBytes, kind: "scene", options: { from: "space/0", tolerance: 0.5 } },
      async () => ({ blob: coldScene.value.blob, meta: coldScene.value.meta }),
    );
    if (healed.hit !== false || healed.stored !== true) {
      throw new Error("破損後の再生成に失敗した");
    }
    {
      const handle = await dir.getFileHandle(corruptName);
      const raw = new Uint8Array(await (await handle.getFile()).arrayBuffer());
      raw[92] ^= 0x01;
      const w = await handle.createWritable();
      await w.write(raw);
      await w.close();
    }
    if ((await cache.get(coldScene.key)) !== undefined) {
      throw new Error("ヘッダー改ざんを検出できていない");
    }
    // ページ再読込テストのため正常なエントリを再保存する
    await cache.set({ input: dxfBytes, kind: "scene", options: { from: "space/0", tolerance: 0.5 } }, coldScene.value);

    // バージョン変更失効（別 namespace で確認して再読込用エントリを保ちつつ、自動掃除も確認する）
    const verNs = "zumen-e2e-ver";
    const v1 = createBrowserOpfsCache({ namespace: verNs, coreVersion: "0.4.0", schemaVersion: "schema-1" });
    await v1.clear();
    await v1.set({ input: dxfBytes, kind: "scene" }, { blob: coldScene.value.blob });
    const v2Core = createBrowserOpfsCache({ namespace: verNs, coreVersion: "0.5.0", schemaVersion: "schema-1" });
    if ((await v2Core.get({ input: dxfBytes, kind: "scene" })) !== undefined) {
      throw new Error("coreVersion 変更で失効していない");
    }
    const v2Schema = createBrowserOpfsCache({ namespace: verNs, coreVersion: "0.4.0", schemaVersion: "schema-2" });
    if ((await v2Schema.get({ input: dxfBytes, kind: "scene" })) !== undefined) {
      throw new Error("schemaVersion 変更で失効していない");
    }
    await v2Schema.set({ input: dxfBytes, kind: "scene" }, { blob: coldScene.value.blob });
    if ((await v2Schema.stats()).entries !== 1) {
      throw new Error("新版書き込み時に旧版エントリが掃除されていない");
    }
    await v2Schema.clear();

    // 容量上限と LRU 破棄（実 OPFS）
    const lruNs = "zumen-e2e-lru";
    const probe = createOpfsCache({ namespace: lruNs });
    await probe.clear();
    const fixedBlob = new Uint8Array(2048).fill(0x5a);
    await probe.set({ input: encoder.encode("A"), kind: "scene" }, { blob: fixedBlob });
    const oneEntrySize = (await probe.stats()).bytes;
    await probe.clear();

    const lru = createOpfsCache({ namespace: lruNs, maxBytes: oneEntrySize * 2 + 64, maxEntries: 10 });
    const keyA = { input: encoder.encode("A"), kind: "scene" };
    const keyB = { input: encoder.encode("B"), kind: "scene" };
    const keyC = { input: encoder.encode("C"), kind: "scene" };
    await lru.set(keyA, { blob: fixedBlob, meta: "A" });
    await lru.set(keyB, { blob: fixedBlob, meta: "B" });
    if ((await lru.get(keyA))?.meta !== "A") {
      throw new Error("LRU 前の A 取得に失敗");
    }
    await lru.set(keyC, { blob: fixedBlob, meta: "C" });
    if ((await lru.get(keyB)) !== undefined) {
      throw new Error("実 OPFS で最古参照の B が LRU 破棄されていない");
    }
    if ((await lru.get(keyA))?.meta !== "A" || (await lru.get(keyC))?.meta !== "C") {
      throw new Error("実 OPFS で A・C が残っていない");
    }
    const lruStats = await lru.stats();
    if (lruStats.bytes > lru.maxBytes || lruStats.entries !== 2) {
      throw new Error(`LRU 後の容量上限違反: ${JSON.stringify(lruStats)}`);
    }
    await lru.clear();

    // OPFS 非対応・権限拒否フォールバック（実ブラウザーで navigator.storage.getDirectory を一時差し替え）
    const origGetDir = navigator.storage.getDirectory;
    try {
      navigator.storage.getDirectory = () => Promise.reject(new DOMException("SecurityError", "SecurityError"));
      const deniedCache = createOpfsCache({ namespace: "zumen-e2e-denied" });
      if ((await deniedCache.isAvailable()) !== false) {
        throw new Error("権限拒否環境で isAvailable が false になっていない");
      }
      if ((await deniedCache.get(keyA)) !== undefined || (await deniedCache.set(keyA, { blob: fixedBlob })) !== false) {
        throw new Error("権限拒否環境でフォールバックしていない");
      }
      const fallbackComputed = await deniedCache.getOrCompute(keyA, () => ({ blob: fixedBlob, meta: "fallback" }));
      if (fallbackComputed.hit !== false || fallbackComputed.stored !== false || fallbackComputed.value.meta !== "fallback") {
        throw new Error("権限拒否環境の getOrCompute フォールバックに失敗");
      }
    } finally {
      navigator.storage.getDirectory = origGetDir;
    }

    void ZumenError;
    return { namespace, coldSceneHash, dxfBytes: [...dxfBytes] };
  }, WASM_PATH);

  // ページを再読込しても OPFS キャッシュが永続ヒットすることを確認する
  await page.reload();
  const reloadHitHash = await page.evaluate(async ({ namespace, dxfBytes }) => {
    const { createOpfsCache } = await import("/bindings/js/src/index.js");
    const sha256 = async (bytes) =>
      Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)), (b) => b.toString(16).padStart(2, "0")).join("");
    const cache = createOpfsCache({ namespace });
    const entry = await cache.get({
      input: new Uint8Array(dxfBytes),
      kind: "scene",
      options: { from: "space/0", tolerance: 0.5 },
    });
    await cache.clear();
    if (!entry?.blob) {
      throw new Error("ページ再読込後に OPFS キャッシュがヒットしなかった");
    }
    return sha256(entry.blob);
  }, opfsPhase1);
  assert.equal(reloadHitHash, opfsPhase1.coldSceneHash, "ページ再読込後も ZMSC の SHA-256 が一致する");

  // --- Suite B: 実 Web Worker 並列プール（crossOriginIsolated 不要・SHA-256 ビット一致・中断・異常復旧・リーク不在） ---
  const workerSummary = await page.evaluate(async (wasmUrl) => {
    const {
      ZumenError,
      createOpfsCache,
      createWorkerPool,
      load,
      readScene,
      readScene3D,
    } = await import("/bindings/js/src/index.js");

    if (window.crossOriginIsolated !== false) {
      throw new Error("テスト前提: COOP/COEP なしの crossOriginIsolated === false で動かす");
    }

    const encoder = new TextEncoder();
    const decoder = new TextDecoder();
    const sha256 = async (bytes) =>
      Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)), (b) => b.toString(16).padStart(2, "0")).join("");

    function makeDxf(lines, seed) {
      let body = "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n";
      for (let i = 0; i < lines; i++) {
        body += `0\nLINE\n8\n0\n10\n${seed}\n20\n${i}\n11\n${seed + i + 1}\n21\n${i}\n`;
      }
      body += "0\nENDSEC\n0\nEOF\n";
      return encoder.encode(body);
    }

    const plyBytes = encoder.encode(
      "ply\nformat ascii 1.0\nelement vertex 4\nproperty float x\nproperty float y\nproperty float z\nend_header\n0 0 0\n2 0 0\n0 2 0\n0 0 2\n",
    );

    // 先頭ほど重くして完了順の逆転を起こし、入力順の集約を実 Worker で検証する
    const sizes = [4000, 10, 1500, 5, 800, 20];
    const dxfInputs = sizes.map((lines, index) => ({ name: `d-${index}.dxf`, bytes: makeDxf(lines, index * 10) }));

    // 単一実行の参照ハッシュ
    const single = await load(fetch(wasmUrl));
    const expected = [];
    for (const item of dxfInputs) {
      const session = single.open();
      try {
        session.push(item.name, item.bytes);
        const openBytes = session.callBytes(JSON.stringify({ v: 1, op: "open", input: item.name, doc: item.name }));
        const sceneBytes = session.callBytes(JSON.stringify({ v: 1, op: "scene", doc: item.name, from: "space/0" }));
        const sceneJson = JSON.parse(decoder.decode(sceneBytes));
        const blob = session.take(sceneJson.result.blob);
        expected.push({
          openHash: await sha256(openBytes),
          sceneHash: await sha256(sceneBytes),
          blobHash: await sha256(blob),
        });
      } finally {
        session.close();
      }
    }
    let expectedPly;
    {
      const session = single.open();
      try {
        session.push("p.ply", plyBytes);
        const openBytes = session.callBytes(JSON.stringify({ v: 1, op: "open", input: "p.ply", doc: "p.ply" }));
        const scene3dBytes = session.callBytes(JSON.stringify({ v: 1, op: "scene3d", doc: "p.ply" }));
        const scene3dJson = JSON.parse(decoder.decode(scene3dBytes));
        const blob = session.take(scene3dJson.result.blob);
        expectedPly = {
          openHash: await sha256(openBytes),
          sceneHash: await sha256(scene3dBytes),
          blobHash: await sha256(blob),
        };
      } finally {
        session.close();
      }
    }

    // 複数 Worker（concurrency: 3）で並列実行し、単一実行と SHA-256 を照合する
    const pool = createWorkerPool(fetch(wasmUrl), { concurrency: 3 });
    const jobs = [
      ...dxfInputs.map((item) => ({
        inputs: { [item.name]: item.bytes },
        calls: [
          { request: { op: "open", input: item.name, doc: item.name } },
          { request: { op: "scene", doc: item.name, from: "space/0" }, take: true },
        ],
      })),
      {
        inputs: { "p.ply": plyBytes },
        calls: [
          { request: { op: "open", input: "p.ply", doc: "p.ply" } },
          { request: { op: "scene3d", doc: "p.ply" }, take: true },
        ],
      },
    ];
    const results = await pool.runAll(jobs);
    if (results.length !== jobs.length) {
      throw new Error(`結果件数が一致しない: ${results.length}`);
    }
    for (let i = 0; i < dxfInputs.length; i++) {
      const actualOpen = await sha256(results[i].steps[0].responseBytes);
      const actualScene = await sha256(results[i].steps[1].responseBytes);
      const actualBlob = await sha256(results[i].blob);
      if (actualOpen !== expected[i].openHash || actualScene !== expected[i].sceneHash || actualBlob !== expected[i].blobHash) {
        throw new Error(`d-${i}.dxf の並列実行結果が単一実行と一致しない`);
      }
      if (readScene(results[i].blob).rows("line_xy") !== sizes[i] * 2) {
        throw new Error(`d-${i}.dxf のシーン行数が一致しない`);
      }
    }
    const plyResult = results[dxfInputs.length];
    if (
      (await sha256(plyResult.steps[0].responseBytes)) !== expectedPly.openHash ||
      (await sha256(plyResult.steps[1].responseBytes)) !== expectedPly.sceneHash ||
      (await sha256(plyResult.blob)) !== expectedPly.blobHash
    ) {
      throw new Error("p.ply の並列 scene3d 結果が単一実行と一致しない");
    }
    if (readScene3D(plyResult.blob).rows("point_xyz") !== 4) {
      throw new Error("p.ply の ZMS3 点数が一致しない");
    }

    // ZumenError の伝播（診断付き failed でも Worker は健全に再利用される）
    let failedError = null;
    try {
      await pool.run({
        inputs: { "bad.dxf": encoder.encode("not-a-valid-drawing") },
        calls: [{ request: { op: "open", input: "bad.dxf" } }],
      });
    } catch (error) {
      failedError = error;
    }
    if (!(failedError instanceof ZumenError) || failedError.status !== "failed" || !failedError.response?.diagnostics?.length) {
      throw new Error(`ZumenError の診断伝播に失敗: ${failedError}`);
    }

    // OPFS キャッシュ + 複数 Worker の連携（初回並列計算→2 回目キャッシュヒットで Worker 不使用）
    const comboCache = createOpfsCache({ namespace: "zumen-e2e-combo" });
    await comboCache.clear();
    let workerCalls = 0;
    const subset = dxfInputs.slice(0, 3);
    const runCached = () =>
      Promise.all(
        subset.map((item) =>
          comboCache.getOrCompute({ input: item.bytes, kind: "scene", options: { from: "space/0" } }, async () => {
            workerCalls += 1;
            const res = await pool.run({
              inputs: { [item.name]: item.bytes },
              calls: [
                { request: { op: "open", input: item.name, doc: item.name } },
                { request: { op: "scene", doc: item.name, from: "space/0" }, take: true },
              ],
            });
            return { blob: res.blob, meta: res.response };
          }),
        ),
      );
    const coldCombo = await runCached();
    const warmCombo = await runCached();
    if (workerCalls !== 3 || !coldCombo.every((r) => !r.hit && r.stored) || !warmCombo.every((r) => r.hit)) {
      throw new Error("OPFS + WorkerPool 連携のヒット制御が不正");
    }
    for (let i = 0; i < subset.length; i++) {
      if ((await sha256(warmCombo[i].value.blob)) !== expected[i].blobHash) {
        throw new Error(`連携キャッシュ ${i} の SHA-256 が一致しない`);
      }
    }
    await comboCache.clear();

    // transferInputs: true は呼び出し側の ArrayBuffer をゼロコピー転送する（既定 false は元の配列を保つ）
    {
      const keep = makeDxf(5, 7);
      await pool.run({
        inputs: { "keep.dxf": keep },
        calls: [{ request: { op: "open", input: "keep.dxf", doc: "keep.dxf" } }],
      });
      if (keep.byteLength === 0) {
        throw new Error("transferInputs 未指定で元の入力バッファーが切り離された");
      }
      const owned = makeDxf(5, 8);
      const transferred = await pool.run({
        inputs: { "move.dxf": owned },
        calls: [{ request: { op: "open", input: "move.dxf", doc: "move.dxf" } }],
        transferInputs: true,
      });
      if (owned.byteLength !== 0 || transferred.response?.result?.format !== "dxf") {
        throw new Error("transferInputs: true で専有 ArrayBuffer が転送されていない");
      }
    }

    // AbortSignal 中断: 重い DXF 実行中に中断し、Worker が terminate() されて後続ジョブが再構築されること
    const terminatedBeforeAbort = pool.stats.totalTerminated;
    const heavy = makeDxf(180_000, 99);
    const controller = new AbortController();
    const abortBatch = pool.runAll(
      [
        { inputs: { "h0.dxf": heavy }, calls: [{ request: { op: "open", input: "h0.dxf", doc: "h0.dxf" } }, { request: { op: "scene", doc: "h0.dxf", from: "space/0" }, take: true }] },
        { inputs: { "h1.dxf": heavy }, calls: [{ request: { op: "open", input: "h1.dxf", doc: "h1.dxf" } }, { request: { op: "scene", doc: "h1.dxf", from: "space/0" }, take: true }] },
        { inputs: { "h2.dxf": heavy }, calls: [{ request: { op: "open", input: "h2.dxf", doc: "h2.dxf" } }, { request: { op: "scene", doc: "h2.dxf", from: "space/0" }, take: true }] },
      ],
      { signal: controller.signal },
    );
    await new Promise((r) => setTimeout(r, 25));
    controller.abort();
    let aborted = null;
    try {
      await abortBatch;
    } catch (error) {
      aborted = error;
    }
    if (aborted?.name !== "AbortError") {
      throw new Error(`中断で AbortError が返らなかった: ${aborted}`);
    }
    if (pool.stats.totalTerminated <= terminatedBeforeAbort) {
      throw new Error(`実行中の Worker が terminate() されていない: ${JSON.stringify(pool.stats)}`);
    }
    if (pool.stats.active !== 0 || pool.stats.queued !== 0) {
      throw new Error(`中断後に実行中/待機中タスクが残っている: ${JSON.stringify(pool.stats)}`);
    }

    // 中断後に同じプールで再構築して正常実行できる
    const recovered = await pool.run(jobs[1]);
    if ((await sha256(recovered.blob)) !== expected[1].blobHash) {
      throw new Error("中断後の再構築ジョブの結果が一致しない");
    }
    const poolStatsBeforeDispose = pool.stats;
    pool.dispose();
    const poolStatsAfterDispose = pool.stats;
    if (poolStatsAfterDispose.totalCreated !== poolStatsAfterDispose.totalTerminated) {
      throw new Error(`dispose 後に Worker 終了数が一致しない: ${JSON.stringify(poolStatsAfterDispose)}`);
    }

    // 異常終了（onerror）からの自動復旧
    let crashAttempt = 0;
    const crashPool = createWorkerPool(fetch(wasmUrl), {
      concurrency: 1,
      createWorker: () => {
        crashAttempt += 1;
        return crashAttempt === 1
          ? new Worker("/crash-worker.mjs", { type: "module" })
          : new Worker("/bindings/js/src/worker-entry.js", { type: "module" });
      },
    });
    let crashErr = null;
    try {
      await crashPool.run(jobs[1]);
    } catch (error) {
      crashErr = error;
    }
    if (!crashErr) {
      throw new Error("Worker クラッシュが失敗にならなかった");
    }
    const afterCrash = await crashPool.run(jobs[1]);
    if ((await sha256(afterCrash.blob)) !== expected[1].blobHash) {
      throw new Error("Worker クラッシュ後の再構築結果が一致しない");
    }
    crashPool.dispose();
    const crashStats = crashPool.stats;
    if (crashStats.totalCreated !== crashStats.totalTerminated) {
      throw new Error(`クラッシュプールにリークがある: ${JSON.stringify(crashStats)}`);
    }

    // wasm trap（panicked）からの自動復旧
    let trapAttempt = 0;
    const trapPool = createWorkerPool(fetch(wasmUrl), {
      concurrency: 1,
      createWorker: () => {
        trapAttempt += 1;
        return trapAttempt === 1
          ? new Worker("/trap-worker.mjs", { type: "module" })
          : new Worker("/bindings/js/src/worker-entry.js", { type: "module" });
      },
    });
    let trapErr = null;
    try {
      await trapPool.run(jobs[1]);
    } catch (error) {
      trapErr = error;
    }
    if (!(trapErr instanceof ZumenError) || trapErr.status !== "panicked") {
      throw new Error(`trap 時に panicked の ZumenError が返らなかった: ${trapErr}`);
    }
    const afterTrap = await trapPool.run(jobs[1]);
    if ((await sha256(afterTrap.blob)) !== expected[1].blobHash) {
      throw new Error("trap 後の再構築結果が一致しない");
    }
    trapPool.dispose();
    const trapStats = trapPool.stats;
    if (trapStats.totalCreated !== trapStats.totalTerminated) {
      throw new Error(`trap プールにリークがある: ${JSON.stringify(trapStats)}`);
    }

    return {
      jobsCount: jobs.length,
      created: poolStatsBeforeDispose.totalCreated,
      terminated: poolStatsAfterDispose.totalTerminated,
    };
  }, WASM_PATH);

  // Playwright 側の実 Chromium Worker 一覧でリーク 0 件を確認する（終了イベントの伝播を少し待つ）
  for (let i = 0; i < 40 && page.workers().length > 0; i++) {
    await new Promise((r) => setTimeout(r, 50));
  }
  assert.equal(page.workers().length, 0, `dispose 後に Chromium の Worker が残っている: ${page.workers().length}`);
  assert.deepEqual(failures, []);

  const summary = `Chromium ${version}: OPFS（ZMSC・ZMS3・ZMDR・再読込・失効・破損・LRU・非対応フォールバック）と複数 Worker（${workerSummary.jobsCount} 件ビット一致・中断・異常終了復旧・終了 ${workerSummary.terminated}/${workerSummary.created}・残存 Worker 0）を確認`;
  console.log(summary);
  if (process.env.GITHUB_STEP_SUMMARY) {
    appendFileSync(process.env.GITHUB_STEP_SUMMARY, `### ブラウザーの OPFS キャッシュと複数 Worker 並列処理\n\n${summary}\n`);
  }
} finally {
  await browser.close();
}
