// Pyodide 橋渡し（bindings/python/zumen/pyodide.py）が依存する @zumen-jp/zumen wasm 契約と、
// 任意の Pyodide ランタイム実行を検証する Node.js スクリプト。
//
// 使い方:
//   node bindings/python/pyodide/verify.mjs <zumen_abi1.wasm> [--out-json <結果.json>] [--pyodide <pyodide のパス>] [--wheel <zumen_pyodide.whl>]

import { createHash } from "node:crypto";
import { readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

import * as zumenJs from "../../js/src/index.js";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(HERE, "../../..");
const encoder = new TextEncoder();

function sha256(bytes) {
  return createHash("sha256").update(bytes).digest("hex");
}

function parseArgs(argv) {
  const args = { wasm: null, outJson: null, pyodide: null, wheel: null };
  for (let i = 0; i < argv.length; i += 1) {
    const token = argv[i];
    if (token === "--out-json") {
      args.outJson = argv[++i];
    } else if (token === "--pyodide") {
      args.pyodide = argv[++i];
    } else if (token === "--wheel") {
      args.wheel = argv[++i];
    } else if (!args.wasm && !token.startsWith("-")) {
      args.wasm = token;
    } else {
      throw new Error(`不明な引数: ${token}`);
    }
  }
  if (!args.wasm) {
    throw new Error("使い方: node bindings/python/pyodide/verify.mjs <zumen_abi1.wasm> [--out-json <path>] [--pyodide <path>]");
  }
  return args;
}

async function loadExpectedHashes() {
  const raw = await readFile(path.join(REPO_ROOT, "bindings/conformance/hashes.txt"), "utf-8");
  const map = new Map();
  for (const line of raw.split("\n")) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith("#")) continue;
    const [name, step, kind, digest] = trimmed.split(/\s+/);
    map.set(`${name} ${step} ${kind}`, digest);
  }
  return map;
}

function assertEqual(actual, expected, label) {
  if (actual !== expected) {
    throw new Error(`${label} が一致しない: actual=${actual} expected=${expected}`);
  }
}

async function verifyJsBridge(wasmBytes, expectedHashes) {
  const sceneCase = JSON.parse(await readFile(path.join(REPO_ROOT, "bindings/conformance/cases/scene.json"), "utf-8"));
  const dxfPush = sceneCase.steps[0].push;
  const palettePush = sceneCase.steps[1].push;
  const openCall = sceneCase.steps[2].call;
  const sceneCall = sceneCase.steps[3].call;

  const zumen = await zumenJs.load(wasmBytes);
  assertEqual(zumen.abiVersion(), 1, "abiVersion");
  assertEqual(zumen.broken, false, "broken");

  const session = zumen.open();
  try {
    const capsReq = JSON.stringify({ v: 1, op: "capabilities" });
    const capsBytes = session.callBytes(encoder.encode(capsReq));
    assertEqual(sha256(capsBytes), expectedHashes.get("capabilities 0 response"), "capabilities hash");

    session.push(encoder.encode(dxfPush.name), encoder.encode(dxfPush.text));
    session.push(encoder.encode(palettePush.name), encoder.encode(palettePush.text));

    const openBytes = session.callBytes(encoder.encode(JSON.stringify(openCall)));
    assertEqual(sha256(openBytes), expectedHashes.get("scene 2 response"), "scene open hash");

    const sceneRespBytes = session.callBytes(encoder.encode(JSON.stringify(sceneCall)));
    assertEqual(sha256(sceneRespBytes), expectedHashes.get("scene 3 response"), "scene response hash");

    const sceneBlob = session.take(0);
    assertEqual(sha256(sceneBlob), expectedHashes.get("scene 4 blob"), "scene blob hash");

    const parsed = zumenJs.readScene(sceneBlob);
    assertEqual(parsed.rows("chunk_origins"), 1, "chunk_origins rows");
    assertEqual(parsed.rows("text_xy"), 1, "text_xy rows");
    assertEqual(parsed.rows("point_xy"), 1, "point_xy rows");

    // 失敗時に ZumenError（code=1, status="failed", bytes=Uint8Array）を返すことを確認
    let caught = null;
    try {
      session.callBytes(encoder.encode(JSON.stringify({ v: 1, op: "open", input: "missing.dxf" })));
    } catch (err) {
      caught = err;
    }
    if (
      !caught ||
      !(caught instanceof zumenJs.ZumenError) ||
      caught.status !== "failed" ||
      caught.code !== 1 ||
      !(caught.bytes instanceof Uint8Array)
    ) {
      throw new Error("存在しない入力で ZumenError(failed) が返らなかった");
    }

    session.cancel();
    return {
      abi_version: zumen.abiVersion(),
      capabilities_sha256: sha256(capsBytes),
      open_sha256: sha256(openBytes),
      scene_response_sha256: sha256(sceneRespBytes),
      scene_blob_sha256: sha256(sceneBlob),
      capabilities_b64: Buffer.from(capsBytes).toString("base64"),
      open_b64: Buffer.from(openBytes).toString("base64"),
      scene_response_b64: Buffer.from(sceneRespBytes).toString("base64"),
      scene_blob_b64: Buffer.from(sceneBlob).toString("base64"),
      failed_error_b64: Buffer.from(caught.bytes).toString("base64"),
    };
  } finally {
    session.close();
    assertEqual(session.closed, true, "session.closed");
  }
}

async function verifyRealPyodide(pyodideSpec, wasmBytes, wheelPath, expectedHashes) {
  const specifier = pyodideSpec.endsWith(".mjs") || pyodideSpec.endsWith(".js")
    ? pathToFileURL(path.resolve(pyodideSpec)).href
    : pyodideSpec;
  const { loadPyodide } = await import(specifier);
  const pyodide = await loadPyodide();
  if (typeof pyodide.loadPackage === "function") {
    try {
      await pyodide.loadPackage("ctypes");
    } catch {
      // Pyodide 0.27+ では ctypes が標準内蔵のため不要な場合がある
    }
  }
  const zumen = await zumenJs.load(wasmBytes);
  pyodide.registerJsModule("zumen_js", zumenJs);
  pyodide.globals.set("_js_zumen", zumen);
  if (wheelPath) {
    await pyodide.loadPackage("micropip");
    const micropip = pyodide.pyimport("micropip");
    await micropip.install(pathToFileURL(path.resolve(wheelPath)).href);
  } else {
    // ローカルの bindings/python を仮想 FS へ載せて検証
    const pyDir = path.join(REPO_ROOT, "bindings/python/zumen");
    pyodide.FS.mkdirTree("/zumen_pkg/zumen");
    const { readdir } = await import("node:fs/promises");
    for (const name of await readdir(pyDir)) {
      if (name.endsWith(".py")) {
        pyodide.FS.writeFile(`/zumen_pkg/zumen/${name}`, await readFile(path.join(pyDir, name)));
      }
    }
    pyodide.runPython("import sys; sys.path.insert(0, '/zumen_pkg')");
  }
  const sceneCase = JSON.parse(await readFile(path.join(REPO_ROOT, "bindings/conformance/cases/scene.json"), "utf-8"));
  pyodide.globals.set("_scene_case_json", JSON.stringify(sceneCase));
  pyodide.globals.set("_expected_caps", expectedHashes.get("capabilities 0 response"));
  pyodide.globals.set("_expected_open", expectedHashes.get("scene 2 response"));
  pyodide.globals.set("_expected_scene_resp", expectedHashes.get("scene 3 response"));
  pyodide.globals.set("_expected_scene_blob", expectedHashes.get("scene 4 blob"));

  pyodide.runPython(`
import hashlib, json
from zumen import ZumenError, read_scene
from zumen.pyodide import wrap_js

case = json.loads(_scene_case_json)
z = wrap_js(_js_zumen)
assert z.abi_version() == 1
with z.open() as s:
    caps = s.call_bytes(json.dumps({"v": 1, "op": "capabilities"}, separators=(",", ":")))
    assert hashlib.sha256(caps).hexdigest() == _expected_caps
    s.push(case["steps"][0]["push"]["name"], case["steps"][0]["push"]["text"])
    s.push(case["steps"][1]["push"]["name"], case["steps"][1]["push"]["text"])
    opened = s.call_bytes(json.dumps(case["steps"][2]["call"], separators=(",", ":")))
    assert hashlib.sha256(opened).hexdigest() == _expected_open
    scene_resp = s.call_bytes(json.dumps(case["steps"][3]["call"], separators=(",", ":")))
    assert hashlib.sha256(scene_resp).hexdigest() == _expected_scene_resp
    blob = s.take(0)
    assert hashlib.sha256(blob).hexdigest() == _expected_scene_blob
    scene = read_scene(blob)
    assert scene.rows("chunk_origins") == 1 and scene.rows("text_xy") == 1 and scene.rows("point_xy") == 1
    try:
        s.call({"v": 1, "op": "open", "input": "missing.dxf"})
    except ZumenError as err:
        assert err.status == "failed" and (err.response or {}).get("diagnostics")
    else:
        raise AssertionError("missing input did not raise ZumenError")
`);
  return true;
}

const args = parseArgs(process.argv.slice(2));
const wasmBytes = await readFile(path.resolve(args.wasm));
const expectedHashes = await loadExpectedHashes();
const summary = await verifyJsBridge(wasmBytes, expectedHashes);
summary.pyodide_runtime_verified = false;
if (args.pyodide) {
  summary.pyodide_runtime_verified = await verifyRealPyodide(args.pyodide, wasmBytes, args.wheel, expectedHashes);
}
if (args.outJson) {
  await writeFile(path.resolve(args.outJson), JSON.stringify(summary, null, 2) + "\n", "utf-8");
}
console.log(
  `Pyodide wasm bridge verified: capabilities=${summary.capabilities_sha256.slice(0, 12)} ` +
  `scene_blob=${summary.scene_blob_sha256.slice(0, 12)} pyodide_runtime=${summary.pyodide_runtime_verified}`
);
