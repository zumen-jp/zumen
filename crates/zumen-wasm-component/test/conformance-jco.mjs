// WebAssembly Component（wit/zumen.wit）を jco transpile 経由の Node.js で検証する適合テスト（#948）。
//
// 使い方: node crates/zumen-wasm-component/test/conformance-jco.mjs <jco transpile 出力の zumen.js>
//
// bindings/conformance/cases/*.json を Component の Session リソース経由で流し、
// すべての状態・応答・ハッシュが bindings/conformance/hashes.txt と一致することを確かめる。

import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

import {
  ACTIONS,
  bytesOf,
  checkResponse,
  compareHashes,
  loadCases,
  pushOf,
  repository,
  requestOf,
} from "../../../bindings/conformance/cases.mjs";

const [entryPath] = process.argv.slice(2);
if (!entryPath) {
  console.error("使い方: node crates/zumen-wasm-component/test/conformance-jco.mjs <transpiled zumen.js>");
  process.exit(2);
}

const failures = [];

const header = readFileSync(join(repository, "bindings/c/include/zumen.h"), "utf8");
const expectedAbiVersion = Number(header.match(/#define ZM_ABI_VERSION (\d+)/)[1]);

const mod = await import(pathToFileURL(resolve(entryPath)).href);
const boundary = mod.boundary;
if (!boundary || typeof boundary.abiVersion !== "function" || typeof boundary.Session !== "function") {
  console.error("zumen:abi/boundary@1.0.0 のエクスポートが見つからない");
  process.exit(1);
}

const actualAbiVersion = boundary.abiVersion();
if (actualAbiVersion !== expectedAbiVersion) {
  failures.push(`abiVersion が ${actualAbiVersion}（期待は ${expectedAbiVersion}）`);
}

function openSession(options) {
  try {
    return ["ok", boundary.Session.new(options)];
  } catch (error) {
    if (error && typeof error.payload === "string") {
      return [error.payload, null];
    }
    throw error;
  }
}

const hashes = [];
const cases = loadCases();
for (const { name, steps } of cases) {
  let session = null;
  const disposeSession = () => {
    if (session !== null) {
      session.close();
      session[Symbol.dispose]();
      session = null;
    }
  };
  for (let index = 0; index < steps.length; index++) {
    const step = steps[index];
    const at = `${name} の手順 ${index}`;
    const action = ACTIONS.find((key) => Object.hasOwn(step, key));
    const expected = step.status ?? "ok";
    if (action !== "session" && session === null) {
      const [status, created] = openSession(new Uint8Array());
      if (status !== "ok" || created === null) {
        failures.push(`${at}: 既定セッションの生成が ${status}`);
        break;
      }
      session = created;
    }
    const input = step[action];
    let status;
    let output = null;
    if (action === "session") {
      disposeSession();
      const [createdStatus, created] = openSession(bytesOf(input, "options", "options_text"));
      status = createdStatus;
      if (createdStatus === "ok") {
        session = created;
      } else {
        // 作れなかったら閉じたセッションで続け、後続の呼び出しが invalid になることを確かめる
        const [, dummy] = openSession(new Uint8Array());
        dummy.close();
        session = dummy;
      }
    } else if (action === "push") {
      const [inputName, data] = pushOf(input);
      status = session.push(inputName, data);
    } else if (action === "take") {
      const reply = session.take(input >>> 0);
      status = reply.status;
      output = reply.data !== undefined ? ["blob", reply.data] : null;
    } else {
      const reply = session.call(requestOf(action, input));
      status = reply.status;
      output = reply.data !== undefined ? ["response", reply.data] : null;
    }
    if (status !== expected) {
      failures.push(`${at}: 状態が ${status}（期待は ${expected}）`);
    }
    if (!output) {
      continue;
    }
    const [kind, data] = output;
    hashes.push(`${name} ${index} ${kind} ${createHash("sha256").update(data).digest("hex")}`);
    if (kind === "response") {
      checkResponse(at, step, JSON.parse(new TextDecoder().decode(data)), failures);
    }
  }
  if (session !== null) {
    session.cancel();
    disposeSession();
  }
}

compareHashes(hashes, failures);

const summary = `jco 経由の適合テスト: テストの組 ${cases.length} 件、ハッシュ ${hashes.length} 件`;
console.log(summary);
if (failures.length > 0) {
  console.error(`期待と違った:\n${failures.join("\n")}`);
  process.exit(1);
}
console.log("ネイティブおよびコアモジュールと同じ一覧になった");
