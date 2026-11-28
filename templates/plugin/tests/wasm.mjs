// プラグインの形式だけを持つ wasm のモジュールを、JavaScript のラッパーの loadModules で呼ぶ（#399・#481・#946、決定 0017・0243・0247）。
//
// 使い方: node templates/plugin/tests/wasm.mjs <zumen_plugin_template.wasm> <drawing.wasm> [zumen-lines CLI]
//
// ラッパーは、コアのどの形式でもない入力を、plugin.json の判定の規則で試し、プラグインのモジュールを読み込む。プラグインの
// モジュールは、読んだ図面を lift で図面モデルのバイナリ（ZMDR）にし、コアの図面のモジュールはそれを open で開いて図面を
// 読む op に答える。書き戻しフックを持つプラグインでは、wasm モジュールでも apply・convert_estimate・convert を直接呼べ、
// 図面のモジュールから lift した ZMDR を開いてプラグイン形式へ変換書き出しできる。
// 第 3 引数に「コアとプラグイン」の CLI（zumen-lines）を渡すと、wasm と process CLI の応答・診断・書き出しバイト列の
// 完全一致も照合する。

import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";

import { MODULES, loadModules } from "../../../bindings/js/src/index.js";

const [pluginPath, drawingPath, cliPath] = process.argv.slice(2);
if (!pluginPath || !drawingPath) {
  console.error(
    "使い方: node templates/plugin/tests/wasm.mjs <zumen_plugin_template.wasm> <drawing.wasm> [zumen-lines]",
  );
  process.exit(2);
}

const failures = [];
const check = (ok, message) => {
  if (!ok) {
    failures.push(message);
  }
};

const encoder = new TextEncoder();
const decoder = new TextDecoder();

const description = JSON.parse(readFileSync(new URL("../plugin.json", import.meta.url), "utf8"));
const pluginOps = ["capabilities", "open", "close", "describe", "apply", "convert", "convert_estimate", "lift"];
const plugin = { ...description, ops: pluginOps, load: () => readFileSync(pluginPath) };
const modules = loadModules({ drawing: () => readFileSync(drawingPath) }, [plugin]);

const sample = encoder.encode("ZUMEN-LINES 1\n0 0 1000 0\n1000 0 1000 500\n");
const sampleWithInvalid = encoder.encode("ZUMEN-LINES 1\n0 0 1000 0\n\n1000 0 1000 x\n1000 0 1000 500\n");
const dxfSample = encoder.encode(
  [
    "0", "SECTION", "2", "HEADER", "9", "$INSUNITS", "70", "4", "0", "ENDSEC",
    "0", "SECTION", "2", "TABLES", "0", "TABLE", "2", "LAYER",
    "0", "LAYER", "5", "10", "2", "0", "70", "0", "62", "7", "6", "CONTINUOUS",
    "0", "LAYER", "5", "11", "2", "WALL", "70", "0", "62", "1", "6", "CONTINUOUS",
    "0", "ENDTAB", "0", "ENDSEC",
    "0", "SECTION", "2", "ENTITIES",
    "0", "LINE", "5", "A1", "8", "0", "10", "0", "20", "0", "11", "1000", "21", "0",
    "0", "LINE", "5", "A2", "8", "WALL", "10", "1000", "20", "0", "11", "1000", "21", "500",
    "0", "CIRCLE", "5", "A3", "8", "0", "10", "500", "20", "250", "40", "50",
    "0", "ENDSEC", "0", "EOF", "",
  ].join("\n"),
);

// 1. 形式判定・モジュール読み込み・capabilities・lift → drawing.wasm
const detection = modules.detect(sample);
check(detection?.module === "zumen_lines" && detection?.format === "zumen_lines", `判定が ${JSON.stringify(detection)}`);
const zumen = await modules.forInput(sample);
check(zumen === (await modules.get("zumen_lines")), "プラグインのモジュールを 2 度読み込んだ");
check(zumen !== (await modules.get("drawing")), "プラグインの入力を、コアのモジュールで読んだ");

const session = zumen.open();
session.push("a.txt", sample);
const open = session.call({ v: 1, op: "open", input: "a.txt" });
check(open.result?.format === "zumen_lines", `open の結果が ${JSON.stringify(open)}`);
const capabilities = session.call({ v: 1, op: "capabilities" });
check(
  capabilities.result?.formats?.some((format) => format.id === "zumen_lines" && format.read && format.write),
  `capabilities に書き込み可能な zumen_lines がない: ${JSON.stringify(capabilities.result?.formats)}`,
);
check(
  JSON.stringify(capabilities.result?.ops) === JSON.stringify(pluginOps),
  `プラグインのモジュールの op が ${JSON.stringify(capabilities.result?.ops)}`,
);
check(
  MODULES.plugin.ops.every((op) => capabilities.result?.ops?.includes(op)),
  "MODULES.plugin.ops の op が欠けている",
);
const lift = session.call({ v: 1, op: "lift", doc: "a.txt" });
check(lift.blobs?.[0]?.kind === "drawing", `lift の結果が ${JSON.stringify(lift)}`);
const bytes = session.take(lift.result.blob);
session.close();

// コアの図面のモジュールで、元の形式の文書として開く
const drawing = (await modules.get("drawing")).open();
drawing.push("a.txt", bytes);
const reopened = drawing.call({ v: 1, op: "open", input: "a.txt" });
check(reopened.result?.format === "zumen_lines", `図面のモジュールの open の結果が ${JSON.stringify(reopened)}`);
const entities = drawing.call({ v: 1, op: "entities", doc: "a.txt", fields: ["hash", "geometry"] });
const ids = entities.result?.items?.map((item) => item.id);
check(JSON.stringify(ids) === JSON.stringify(["space/0/r0", "space/0/r1"]), `図形の ID が ${JSON.stringify(ids)}`);
const hash0 = entities.result?.items?.[0]?.hash;
const hash1 = entities.result?.items?.[1]?.hash;
const scene = drawing.call({ v: 1, op: "scene", doc: "a.txt", from: "space/0" });
check(scene.result?.counts?.lines === 2, `シーンの結果が ${JSON.stringify(scene)}`);
check(drawing.take(scene.result.blob).length > 0, "シーンの blob が空");
drawing.close();

// 2. wasm モジュール上での apply（空行・不正行を保ちながら replace・transform・add・remove・失敗/予算原子性）
const editSession = zumen.open();
editSession.push("s.txt", sampleWithInvalid);
const editOpen = editSession.call({ v: 1, op: "open", input: "s.txt" });
check(editOpen.result?.format === "zumen_lines", `editOpen が ${JSON.stringify(editOpen)}`);
const editInitialLift = editSession.call({ v: 1, op: "lift", doc: "s.txt" });
const editInitialZmdr = editSession.take(editInitialLift.result.blob);
const hashCheckDrawing = (await modules.get("drawing")).open();
hashCheckDrawing.push("s.txt", editInitialZmdr);
hashCheckDrawing.call({ v: 1, op: "open", input: "s.txt" });
const originalDocHash = hashCheckDrawing.call({ v: 1, op: "drawing", doc: "s.txt" }).result?.hash;
hashCheckDrawing.close();
check(typeof originalDocHash === "string" && originalDocHash.startsWith("v2:"), `元の文書ハッシュが取れない: ${originalDocHash}`);

const applyEditRequest = {
  v: 1,
  op: "apply",
  doc: "s.txt",
  hash: originalDocHash,
  edits: [
    {
      kind: "replace",
      id: "space/0/r0",
      hash: hash0,
      geometry: { shape: "line", start: [0, 0], end: [2000, 0] },
    },
    {
      kind: "transform",
      id: "space/0/r1",
      hash: hash1,
      matrix: [1, 0, 100, 0, 1, 200],
    },
    {
      kind: "add",
      place: "space/0",
      geometry: { shape: "line", start: [0, 500], end: [500, 500] },
    },
  ],
};
const wasmApplyEdit = editSession.call(applyEditRequest);
check(wasmApplyEdit.result?.ids_shifted === undefined, `replace/transform/add で ids_shifted が立った: ${JSON.stringify(wasmApplyEdit)}`);
const wasmEditedBytes = editSession.take(wasmApplyEdit.blobs[0].id);
const expectedEdited = "ZUMEN-LINES 1\n0 0 2000 0\n\n1000 0 1000 x\n1100 200 1100 700\n0 500 500 500\n";
check(decoder.decode(wasmEditedBytes) === expectedEdited, `apply 出力が不一致: ${JSON.stringify(decoder.decode(wasmEditedBytes))}`);

// 編集後の文書を lift して drawing.wasm で確認
const liftedAfterEdit = editSession.call({ v: 1, op: "lift", doc: "s.txt" });
const liftedAfterEditBytes = editSession.take(liftedAfterEdit.result.blob);
const inspectDrawing = (await modules.get("drawing")).open();
inspectDrawing.push("s.txt", liftedAfterEditBytes);
inspectDrawing.call({ v: 1, op: "open", input: "s.txt" });
const editedEntities = inspectDrawing.call({ v: 1, op: "entities", doc: "s.txt", fields: ["hash", "geometry"] });
check(editedEntities.result?.total === 3, `編集後の要素数が ${editedEntities.result?.total}`);
check(editedEntities.result?.items?.[0]?.geometry?.end?.[0] === 2000, `編集後の r0 が ${JSON.stringify(editedEntities.result?.items?.[0])}`);
inspectDrawing.close();

// remove（ids_shifted = true）
const hash0After = wasmApplyEdit.result?.applied?.[0]?.hash;
const removeRequest = {
  v: 1,
  op: "apply",
  doc: "s.txt",
  edits: [{ kind: "remove", id: "space/0/r0", hash: hash0After }],
};
const wasmApplyRemove = editSession.call(removeRequest);
check(wasmApplyRemove.result?.ids_shifted === true, `remove で ids_shifted が立たない: ${JSON.stringify(wasmApplyRemove)}`);
const wasmRemovedBytes = editSession.take(wasmApplyRemove.blobs[0].id);
const expectedRemoved = "ZUMEN-LINES 1\n\n1000 0 1000 x\n1100 200 1100 700\n0 500 500 500\n";
check(decoder.decode(wasmRemovedBytes) === expectedRemoved, `remove 出力が不一致: ${JSON.stringify(decoder.decode(wasmRemovedBytes))}`);

// 予算停止（work: 1）で元の文書を汚さないこと
const beforeBudgetLift = editSession.call({ v: 1, op: "lift", doc: "s.txt" });
const beforeBudgetZmdr = editSession.take(beforeBudgetLift.result.blob);
const curHash0 = wasmApplyEdit.result?.applied?.[1]?.hash;
let budgetFailed = false;
try {
  editSession.call({
    v: 1,
    op: "apply",
    doc: "s.txt",
    budget: { work: 1 },
    edits: [{ kind: "remove", id: "space/0/r0", hash: curHash0 }],
  });
} catch (error) {
  budgetFailed = error?.response?.diagnostics?.some((d) => d.code === "budget.work.exceeded") ?? false;
}
check(budgetFailed, "apply の予算超過で budget.work.exceeded にならない");
const afterBudgetLift = editSession.call({ v: 1, op: "lift", doc: "s.txt" });
const afterBudgetZmdr = editSession.take(afterBudgetLift.result.blob);
check(
  beforeBudgetZmdr.length === afterBudgetZmdr.length &&
    beforeBudgetZmdr.every((byte, idx) => byte === afterBudgetZmdr[idx]),
  "apply の予算超過後に文書が変わった",
);
editSession.close();

// 3. DXF → drawing.wasm（lift ZMDR）→ plugin.wasm（convert_estimate・convert）
const dxfSession = (await modules.get("drawing")).open();
dxfSession.push("source.dxf", dxfSample);
dxfSession.call({ v: 1, op: "open", input: "source.dxf" });
const dxfLift = dxfSession.call({ v: 1, op: "lift", doc: "source.dxf" });
const dxfZmdr = dxfSession.take(dxfLift.result.blob);
dxfSession.close();

const convSession = zumen.open();
convSession.push("source.dxf", dxfZmdr);
const zmdrOpen = convSession.call({ v: 1, op: "open", input: "source.dxf" });
check(zmdrOpen.result?.format === "dxf", `ZMDR の open が ${JSON.stringify(zmdrOpen)}`);

const est0Request = { v: 1, op: "convert_estimate", doc: "source.dxf", format: "zumen_lines", to: "out.txt", limit: 0 };
const est100Request = { v: 1, op: "convert_estimate", doc: "source.dxf", format: "zumen_lines", to: "out.txt", limit: 100 };
const convRequest = { v: 1, op: "convert", doc: "source.dxf", format: "zumen_lines", to: "out.txt" };

const wasmEst0 = convSession.call(est0Request);
const wasmEst100 = convSession.call(est100Request);
check(wasmEst0.result?.estimate?.hash === wasmEst100.result?.estimate?.hash, "limit 違いで estimate.hash が変わった");
check(
  JSON.stringify(wasmEst0.result?.estimate?.counts) === JSON.stringify(wasmEst100.result?.estimate?.counts),
  "limit 違いで estimate.counts が変わった",
);
check(
  JSON.stringify(wasmEst0.diagnostics) === JSON.stringify(wasmEst100.diagnostics),
  "limit 違いで estimate.diagnostics が変わった",
);
check(wasmEst100.result?.estimate?.elements === 2, `estimate.elements が ${wasmEst100.result?.estimate?.elements}`);
check(wasmEst100.result?.estimate?.total === 3, `estimate.total が ${wasmEst100.result?.estimate?.total}`);
check(
  wasmEst100.diagnostics?.some((d) => d.code === "convert.item.drawn") &&
    wasmEst100.diagnostics?.some((d) => d.code === "convert.element.unsupported"),
  `convert_estimate の診断が不足: ${JSON.stringify(wasmEst100.diagnostics)}`,
);

const wasmConv = convSession.call(convRequest);
check(wasmConv.result?.hash === wasmEst100.result?.estimate?.hash, "convert と convert_estimate の hash が不一致");
check(wasmConv.result?.elements === wasmEst100.result?.estimate?.elements, "convert と convert_estimate の elements が不一致");
check(
  JSON.stringify(wasmConv.diagnostics) === JSON.stringify(wasmEst100.diagnostics),
  "convert と convert_estimate の diagnostics が不一致",
);
const wasmConvBytes = convSession.take(wasmConv.blobs[0].id);
check(
  decoder.decode(wasmConvBytes) === "ZUMEN-LINES 1\n0 0 1000 0\n1000 0 1000 500\n",
  `convert の出力バイト列が不一致: ${JSON.stringify(decoder.decode(wasmConvBytes))}`,
);

// convert の予算超過では文書と blob を残さない
let convBudgetFailed = false;
try {
  convSession.call({
    v: 1,
    op: "convert",
    doc: "source.dxf",
    format: "zumen_lines",
    to: "failed.txt",
    budget: { work: 1 },
  });
} catch (error) {
  convBudgetFailed = error?.response?.diagnostics?.some((d) => d.code === "budget.work.exceeded") ?? false;
}
check(convBudgetFailed, "convert の予算超過で budget.work.exceeded にならない");
let failedDocMissing = false;
try {
  convSession.call({ v: 1, op: "lift", doc: "failed.txt" });
} catch (error) {
  failedDocMissing = error?.response?.diagnostics?.some((d) => d.code === "call.document.missing") ?? false;
}
check(failedDocMissing, "convert の予算超過後に文書が残った");
convSession.close();

// 4. ラッパーの Modules.open は、プラグインのモジュールで lift し、図面のモジュールのセッションで開く（決定 0250）
const opened = await modules.open("b.txt", sample, { doc: "b" });
check(opened?.zumen === (await modules.get("drawing")), "Modules.open が、図面のモジュールで開かない");
check(opened?.response.result?.format === "zumen_lines", `Modules.open の結果が ${JSON.stringify(opened?.response)}`);
const items = opened?.session.call({ v: 1, op: "entities", doc: "b" }).result?.items;
check(items?.length === 2, `Modules.open で開いた図形が ${JSON.stringify(items)}`);
opened?.session.close();
// 図面のモジュールがなければ、プラグインのモジュールで開く
const alone = await loadModules({}, [plugin]).open("c.txt", sample);
check(alone?.zumen !== undefined && alone?.response.result?.format === "zumen_lines", "図面のモジュールなしで開けない");
alone?.session.close();

// 5. コアの図面のモジュールは、プラグインの形式を読まない
const core = (await modules.get("drawing")).open();
core.push("a.txt", sample);
try {
  core.call({ v: 1, op: "open", input: "a.txt" });
  failures.push("コアのモジュールが、プラグインの形式を読んだ");
} catch {
  // 形式が分からないので失敗する
}
core.close();

// 6. process CLI（zumen-lines）が渡された場合、apply・convert_estimate・convert の出力バイト列と診断の完全一致を照合する
async function compareWithProcessCli(executable) {
  const child = spawn(executable, ["serve", "--stdio"], { stdio: ["pipe", "pipe", "inherit"] });
  let nextId = 1;
  let buffer = "";
  const pending = new Map();
  child.stdout.setEncoding("utf8");
  child.stdout.on("data", (chunk) => {
    buffer += chunk;
    for (;;) {
      const nl = buffer.indexOf("\n");
      if (nl === -1) break;
      const line = buffer.slice(0, nl).trim();
      buffer = buffer.slice(nl + 1);
      if (!line) continue;
      const msg = JSON.parse(line);
      const resolve = pending.get(msg.id);
      if (resolve) {
        pending.delete(msg.id);
        resolve(msg);
      }
    }
  });
  const rpc = (method, params) =>
    new Promise((resolve, reject) => {
      const id = nextId++;
      pending.set(id, (msg) => {
        if (msg.error) reject(new Error(JSON.stringify(msg.error)));
        else resolve(msg.result);
      });
      child.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
    });

  try {
    await rpc("push", { name: "s.txt", base64: Buffer.from(sampleWithInvalid).toString("base64") });
    await rpc("call", { request: { v: 1, op: "open", input: "s.txt" } });

    const cliApplyEdit = await rpc("call", { request: applyEditRequest });
    const cliApplyEditResp = JSON.parse(cliApplyEdit.response);
    const cliEditedBlob = Buffer.from(
      (await rpc("take", { blob: cliApplyEditResp.blobs[0].id })).base64,
      "base64",
    );
    check(
      JSON.stringify(cliApplyEditResp) === JSON.stringify(wasmApplyEdit),
      `apply（edit）の応答が wasm と process CLI で不一致:\nwasm=${JSON.stringify(wasmApplyEdit)}\ncli =${JSON.stringify(cliApplyEditResp)}`,
    );
    check(
      Buffer.compare(Buffer.from(wasmEditedBytes), cliEditedBlob) === 0,
      "apply（edit）の出力バイト列が wasm と process CLI で不一致",
    );

    const cliApplyRemove = await rpc("call", { request: removeRequest });
    const cliApplyRemoveResp = JSON.parse(cliApplyRemove.response);
    const cliRemovedBlob = Buffer.from(
      (await rpc("take", { blob: cliApplyRemoveResp.blobs[0].id })).base64,
      "base64",
    );
    check(
      JSON.stringify(cliApplyRemoveResp.result) === JSON.stringify(wasmApplyRemove.result) &&
        JSON.stringify(cliApplyRemoveResp.diagnostics) === JSON.stringify(wasmApplyRemove.diagnostics),
      `apply（remove）の結果・診断が wasm と process CLI で不一致:\nwasm=${JSON.stringify(wasmApplyRemove)}\ncli =${JSON.stringify(cliApplyRemoveResp)}`,
    );
    check(
      Buffer.compare(Buffer.from(wasmRemovedBytes), cliRemovedBlob) === 0,
      "apply（remove）の出力バイト列が wasm と process CLI で不一致",
    );

    await rpc("push", { name: "source.dxf", base64: Buffer.from(dxfSample).toString("base64") });
    await rpc("call", { request: { v: 1, op: "open", input: "source.dxf" } });

    const cliEst100 = await rpc("call", { request: est100Request });
    const cliEst100Resp = JSON.parse(cliEst100.response);
    check(
      JSON.stringify(cliEst100Resp) === JSON.stringify(wasmEst100),
      `convert_estimate の応答・診断が wasm と process CLI で不一致:\nwasm=${JSON.stringify(wasmEst100)}\ncli =${JSON.stringify(cliEst100Resp)}`,
    );

    const cliConv = await rpc("call", { request: convRequest });
    const cliConvResp = JSON.parse(cliConv.response);
    const cliConvBlob = Buffer.from(
      (await rpc("take", { blob: cliConvResp.blobs[0].id })).base64,
      "base64",
    );
    check(
      JSON.stringify(cliConvResp.result) === JSON.stringify(wasmConv.result) &&
        JSON.stringify(cliConvResp.diagnostics) === JSON.stringify(wasmConv.diagnostics),
      `convert の結果・診断が wasm と process CLI で不一致:\nwasm=${JSON.stringify(wasmConv)}\ncli =${JSON.stringify(cliConvResp)}`,
    );
    check(
      Buffer.compare(Buffer.from(wasmConvBytes), cliConvBlob) === 0,
      "convert の出力バイト列が wasm と process CLI で不一致",
    );
  } finally {
    child.stdin.end();
    await new Promise((resolve) => child.once("close", resolve));
  }
}

if (cliPath) {
  await compareWithProcessCli(cliPath);
}

if (failures.length > 0) {
  console.error(failures.join("\n"));
  process.exit(1);
}
console.log(
  cliPath
    ? "プラグインの wasm モジュールで読み取り・apply・convert_estimate・convert を確かめ、process CLI とのバイト・診断一致を確認できた"
    : "プラグインの wasm モジュールで読み取り・apply・convert_estimate・convert と図面モジュール連携を確かめた",
);
