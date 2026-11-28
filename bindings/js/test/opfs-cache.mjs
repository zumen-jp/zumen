// OPFS キャッシュ層（src/opfs-cache.js）の Node.js 単体テスト（#947）。
//
// モック OPFS（createWritable・createSyncAccessHandle の両経路）と実 Web Crypto（crypto.subtle）で、
// キー計算・ヒット・バージョン変更失効・設定変更失効・破損検出・索引再構築・容量上限と LRU 破棄・
// OPFS 非対応フォールバックを検証する。

import assert from "node:assert/strict";
import { createHash } from "node:crypto";

import {
  DEFAULT_CACHE_SCHEMA_VERSION,
  OpfsCache,
  computeCacheKey,
  createOpfsCache,
} from "../src/index.js";
import { createOpfsCache as createBrowserOpfsCache } from "../src/browser.js";

const encoder = new TextEncoder();

function sha256(bytes) {
  return createHash("sha256").update(bytes).digest("hex");
}

function notFound(name) {
  return new DOMException(`ファイルがない: ${name}`, "NotFoundError");
}

/**
 * OPFS（FileSystemDirectoryHandle）のインメモリモック。
 * mode: "writable" | "sync" で書き込み経路を切り替えられ、failOnWrite で QuotaExceededError 等を模擬できる。
 */
function createMemoryOpfs({ mode = "writable", failOnWrite = null } = {}) {
  const dirs = new Map();

  function makeDir(name, files = new Map()) {
    const dir = {
      kind: "directory",
      name,
      _files: files,
      async getDirectoryHandle(childName, { create = false } = {}) {
        if (!dirs.has(childName)) {
          if (!create) {
            throw notFound(childName);
          }
          dirs.set(childName, makeDir(childName));
        }
        return dirs.get(childName);
      },
      async getFileHandle(fileName, { create = false } = {}) {
        if (!files.has(fileName)) {
          if (!create) {
            throw notFound(fileName);
          }
          files.set(fileName, new Uint8Array(0));
        }
        const handle = {
          kind: "file",
          name: fileName,
          async getFile() {
            const current = files.get(fileName);
            if (current === undefined) {
              throw notFound(fileName);
            }
            const copy = new Uint8Array(current);
            return {
              size: copy.byteLength,
              async arrayBuffer() {
                return copy.buffer;
              },
            };
          },
        };
        if (mode === "writable") {
          handle.createWritable = async () => {
            const chunks = [];
            let aborted = false;
            return {
              async write(chunk) {
                if (typeof failOnWrite === "function") {
                  failOnWrite(fileName, chunk);
                }
                if (typeof chunk === "string") {
                  chunks.push(encoder.encode(chunk));
                } else if (chunk instanceof ArrayBuffer) {
                  chunks.push(new Uint8Array(chunk.slice(0)));
                } else {
                  chunks.push(new Uint8Array(chunk.buffer.slice(chunk.byteOffset, chunk.byteOffset + chunk.byteLength)));
                }
              },
              async abort() {
                aborted = true;
                chunks.length = 0;
              },
              async close() {
                if (aborted) {
                  return;
                }
                const total = chunks.reduce((sum, part) => sum + part.byteLength, 0);
                const merged = new Uint8Array(total);
                let offset = 0;
                for (const part of chunks) {
                  merged.set(part, offset);
                  offset += part.byteLength;
                }
                files.set(fileName, merged);
              },
            };
          };
        } else {
          handle.createSyncAccessHandle = async () => {
            let buffer = new Uint8Array(files.get(fileName) ?? 0);
            let dirty = false;
            return {
              truncate(newSize) {
                const next = new Uint8Array(newSize);
                next.set(buffer.subarray(0, Math.min(buffer.length, newSize)));
                buffer = next;
                dirty = true;
              },
              write(view, { at = 0 } = {}) {
                if (typeof failOnWrite === "function") {
                  failOnWrite(fileName, view);
                }
                const src = new Uint8Array(view.buffer, view.byteOffset, view.byteLength);
                const end = at + src.byteLength;
                if (end > buffer.length) {
                  const grown = new Uint8Array(end);
                  grown.set(buffer);
                  buffer = grown;
                }
                buffer.set(src, at);
                dirty = true;
                return src.byteLength;
              },
              flush() {
                if (dirty) {
                  files.set(fileName, new Uint8Array(buffer));
                }
              },
              close() {
                if (dirty) {
                  files.set(fileName, new Uint8Array(buffer));
                }
              },
            };
          };
        }
        return handle;
      },
      async removeEntry(entryName) {
        if (!files.delete(entryName)) {
          throw notFound(entryName);
        }
      },
      async *keys() {
        for (const key of files.keys()) {
          yield key;
        }
      },
      async *entries() {
        for (const key of files.keys()) {
          yield [key, await dir.getFileHandle(key)];
        }
      },
    };
    return dir;
  }

  return { root: makeDir("root"), dirs };
}

// 1. 引数検証とパストラバーサル拒否
{
  assert.throws(() => createOpfsCache({ namespace: "../escape" }), TypeError);
  assert.throws(() => createOpfsCache({ namespace: "a/b" }), TypeError);
  assert.throws(() => createOpfsCache({ namespace: ".." }), TypeError);
  assert.throws(() => createOpfsCache({ namespace: "" }), TypeError);
  assert.throws(() => createOpfsCache({ maxBytes: -1 }), RangeError);
  assert.throws(() => createOpfsCache({ maxEntries: 1.5 }), RangeError);
  assert.throws(() => createOpfsCache({ coreVersion: "" }), TypeError);
  assert.throws(() => createOpfsCache({ schemaVersion: "" }), TypeError);
  await assert.rejects(() => computeCacheKey({ kind: "scene" }), TypeError);
  await assert.rejects(() => computeCacheKey({ kind: "scene", inputHash: "not-a-hash" }), TypeError);
  await assert.rejects(() => computeCacheKey({ kind: "scene", input: new Uint8Array(1), options: { bad: Number.NaN } }), TypeError);
  const cyclic = {};
  cyclic.self = cyclic;
  await assert.rejects(() => computeCacheKey({ kind: "scene", input: new Uint8Array(1), options: cyclic }), TypeError);
}

// 2. キー計算の決定性（オブジェクトキー順の正規化・Blob・事前計算 inputHash・補助入力）
{
  const input = encoder.encode("0\nSECTION\n2\nENTITIES\n0\nENDSEC\n0\nEOF\n");
  const k1 = await computeCacheKey({
    input,
    kind: "scene",
    options: { from: "space/0", nested: { b: 2, a: 1, ignored: undefined }, flags: [true, -0] },
  });
  const k2 = await computeCacheKey({
    input: new Blob([input]),
    kind: "scene",
    options: { nested: { a: 1, b: 2 }, from: "space/0", flags: [true, 0] },
  });
  const k3 = await computeCacheKey({
    inputHash: sha256(input),
    kind: "scene",
    options: { flags: [true, 0], from: "space/0", nested: { a: 1, b: 2 } },
  });
  assert.equal(k1.key, k2.key);
  assert.equal(k1.key, k3.key);
  assert.equal(k1.inputHash, sha256(input));
  assert.equal(k1.schemaVersion, DEFAULT_CACHE_SCHEMA_VERSION);

  const differentOption = await computeCacheKey({ input, kind: "scene", options: { from: "sheet/0" } });
  assert.notEqual(differentOption.key, k1.key);

  const differentKind = await computeCacheKey({ input, kind: "scene3d", options: { from: "space/0" } });
  assert.notEqual(differentKind.key, k1.key);

  const withExtraA = await computeCacheKey({ input, kind: "scene", extraInputs: { "a.saf": encoder.encode("<A/>") } });
  const withExtraB = await computeCacheKey({ input, kind: "scene", extraInputs: { "a.saf": encoder.encode("<B/>") } });
  assert.notEqual(withExtraA.key, withExtraB.key);

  const differentVersion = await computeCacheKey({ input, kind: "scene" }, { coreVersion: "0.5.0" });
  const sameVersion = await computeCacheKey({ input, kind: "scene" }, { coreVersion: "0.4.0" });
  assert.notEqual(differentVersion.key, sameVersion.key);
}

// 3. 基本の保存・取得（ZMSC・ZMS3・L2 バイナリ・メタデータ単独）・getOrCompute・別インスタンス再読込
{
  const opfs = createMemoryOpfs();
  const cache = createOpfsCache({ root: opfs.root, namespace: "basic" });
  assert.ok(cache instanceof OpfsCache);
  assert.equal(await cache.isAvailable(), true);

  const input = encoder.encode("sample-dxf");
  const zmsc = new Uint8Array([0x5a, 0x4d, 0x53, 0x43, 1, 0, 2, 0, 10, 20, 30, 40]);
  const meta = { v: 1, op: "scene", result: { counts: { lines: 12 } } };

  let computes = 0;
  const first = await cache.getOrCompute({ input, kind: "scene", options: { from: "space/0" } }, async () => {
    computes += 1;
    return { blob: zmsc, meta };
  });
  assert.equal(first.hit, false);
  assert.equal(first.stored, true);
  assert.equal(computes, 1);
  assert.deepEqual(first.value.blob, zmsc);
  assert.deepEqual(first.value.meta, meta);

  const second = await cache.getOrCompute({ input, kind: "scene", options: { from: "space/0" } }, async () => {
    computes += 1;
    return { blob: new Uint8Array([9]), meta: null };
  });
  assert.equal(second.hit, true);
  assert.equal(second.stored, true);
  assert.equal(computes, 1, "キャッシュヒット時は compute を呼ばない");
  assert.deepEqual(second.value.blob, zmsc);
  assert.equal(second.value.blob.byteOffset, 0, "返却する blob は先頭整列された独立バッファー");
  assert.deepEqual(second.value.meta, meta);

  // メタデータ単独（blob なし）と ZMS3 / ZMDR バイナリも共存できる
  const zms3 = new Uint8Array([0x5a, 0x4d, 0x53, 0x33, 1, 0, 1, 0]);
  const zmdr = new Uint8Array([0x5a, 0x4d, 0x44, 0x52, 1, 0, 0, 0]);
  assert.equal(await cache.set({ input, kind: "scene3d" }, { blob: zms3, meta: { kind: "3d" } }), true);
  assert.equal(await cache.set({ input, kind: "drawing" }, { blob: zmdr }), true);
  assert.equal(await cache.set({ input, kind: "meta-only" }, { meta: { total: 42 } }), true);

  const metaOnly = await cache.get({ input, kind: "meta-only" });
  assert.equal(metaOnly?.blob, undefined);
  assert.equal(metaOnly?.blobSha256, undefined);
  assert.deepEqual(metaOnly?.meta, { total: 42 });

  // 別の OpfsCache インスタンス（ページ再読込相当）からもヒットする
  const reopened = createBrowserOpfsCache({ root: opfs.root, namespace: "basic" });
  const got3d = await reopened.get({ input, kind: "scene3d" });
  assert.deepEqual(got3d?.blob, zms3);
  assert.equal(got3d?.blobSha256, sha256(zms3));
  const gotL2 = await reopened.get({ input, kind: "drawing" });
  assert.deepEqual(gotL2?.blob, zmdr);

  const stats = await cache.stats();
  assert.equal(stats.available, true);
  assert.equal(stats.entries, 4);
  assert.ok(stats.bytes > 0);
  assert.equal(stats.hits, 2);
  assert.equal(stats.misses, 1);
}

// 4. バージョン変更・設定変更での自動失効と古い版の整理
{
  const opfs = createMemoryOpfs();
  const input = encoder.encode("versioned-drawing");
  const blobV1 = encoder.encode("ZMSC-v1");
  const blobV2 = encoder.encode("ZMSC-v2");

  const v1 = createOpfsCache({ root: opfs.root, namespace: "ver", coreVersion: "0.4.0", schemaVersion: "s1" });
  const keyV1 = await v1.key({ input, kind: "scene", options: { tol: 0.1 } });
  assert.equal(await v1.set({ input, kind: "scene", options: { tol: 0.1 } }, { blob: blobV1 }), true);
  assert.equal((await v1.stats()).entries, 1);

  // 設定変更 → ミス（同バージョンの旧設定は残る）
  assert.equal(await v1.get({ input, kind: "scene", options: { tol: 0.5 } }), undefined);
  assert.ok((await v1.get({ input, kind: "scene", options: { tol: 0.1 } })) !== undefined);

  // coreVersion 変更 → 自動失効
  const v2 = createOpfsCache({ root: opfs.root, namespace: "ver", coreVersion: "0.5.0", schemaVersion: "s1" });
  assert.equal(await v2.get({ input, kind: "scene", options: { tol: 0.1 } }), undefined);
  // 旧キー文字列を直接渡してもヘッダーのバージョン不一致で拒否・削除される
  assert.equal(await v2.get(keyV1.key), undefined);
  assert.equal(opfs.dirs.get("ver")._files.has(`${keyV1.key}.zmc`), false);

  // schemaVersion 変更 → 自動失効し、書き込み時に旧版エントリを自動掃除する
  assert.equal(await v1.set({ input, kind: "scene", options: { tol: 0.1 } }, { blob: blobV1 }), true);
  const s2 = createOpfsCache({ root: opfs.root, namespace: "ver", coreVersion: "0.4.0", schemaVersion: "s2" });
  assert.equal(await s2.get({ input, kind: "scene", options: { tol: 0.1 } }), undefined);
  assert.equal(await s2.set({ input, kind: "scene", options: { tol: 0.1 } }, { blob: blobV2 }), true);
  assert.equal((await s2.stats()).entries, 1, "旧スキーマ版のエントリが破棄され新版のみ残る");
  assert.deepEqual((await s2.get({ input, kind: "scene", options: { tol: 0.1 } }))?.blob, blobV2);
}

// 5. 破損検出（blob 改ざん・ヘッダー改ざん・切り詰め・キー差し替え・index.json 破損からの再構築）
{
  const opfs = createMemoryOpfs();
  const cache = createOpfsCache({ root: opfs.root, namespace: "corrupt" });
  const input = encoder.encode("integrity-input");
  const blob = encoder.encode("ZMSC-payload-integrity-check-0123456789");
  const keyInfo = await cache.key({ input, kind: "scene" });
  const dirFiles = () => opfs.dirs.get("corrupt")._files;
  const fileName = `${keyInfo.key}.zmc`;

  // 5a. blob 末尾の 1 ビット反転を検出し自動削除する
  await cache.set({ input, kind: "scene" }, { blob, meta: { ok: true } });
  const rawBlobCorrupt = new Uint8Array(dirFiles().get(fileName));
  rawBlobCorrupt[rawBlobCorrupt.length - 1] ^= 0x01;
  dirFiles().set(fileName, rawBlobCorrupt);
  assert.equal(await cache.get({ input, kind: "scene" }), undefined);
  assert.equal(dirFiles().has(fileName), false, "破損ファイルは自動削除される");
  assert.equal((await cache.stats()).corruptions, 1);

  // 5b. ヘッダー JSON の改ざんを検出する
  await cache.set({ input, kind: "scene" }, { blob, meta: { ok: true } });
  const rawHeaderCorrupt = new Uint8Array(dirFiles().get(fileName));
  rawHeaderCorrupt[90] ^= 0x20;
  dirFiles().set(fileName, rawHeaderCorrupt);
  assert.equal(await cache.get({ input, kind: "scene" }), undefined);
  assert.equal(dirFiles().has(fileName), false);

  // 5c. ファイル切り詰めを検出する
  await cache.set({ input, kind: "scene" }, { blob });
  dirFiles().set(fileName, dirFiles().get(fileName).subarray(0, 40));
  assert.equal(await cache.get({ input, kind: "scene" }), undefined);

  // 5d. 別キーの正当なファイルをすり替えた場合も header.key 不一致で拒否する
  const otherInput = encoder.encode("other-input");
  const otherKey = await cache.key({ input: otherInput, kind: "scene" });
  await cache.set({ input: otherInput, kind: "scene" }, { blob });
  dirFiles().set(fileName, new Uint8Array(dirFiles().get(`${otherKey.key}.zmc`)));
  assert.equal(await cache.get({ input, kind: "scene" }), undefined);
  assert.equal(dirFiles().has(fileName), false);

  // 5e. index.json が破損していても正当な .zmc から索引を再構築し、壊れた .zmc は掃除する
  const badKey = "0".repeat(64);
  dirFiles().set(`${badKey}.zmc`, encoder.encode("broken-zmc"));
  dirFiles().set("index.json", encoder.encode("{broken json"));
  const rebuiltStats = await cache.stats();
  assert.equal(rebuiltStats.entries, 1);
  assert.equal(dirFiles().has(`${badKey}.zmc`), false);
  assert.deepEqual((await cache.get({ input: otherInput, kind: "scene" }))?.blob, blob);
}

// 6. 容量上限と LRU 破棄（maxBytes・maxEntries・収まらない巨大エントリの非追い出し）
{
  const opfs = createMemoryOpfs();
  const payload = new Uint8Array(1024).fill(0xab);
  const probe = createOpfsCache({ root: opfs.root, namespace: "lru-probe" });
  await probe.set({ input: encoder.encode("A"), kind: "scene" }, { blob: payload });
  const entrySize = (await probe.stats()).bytes;

  // 2 件は入るが 3 件目は入らない maxBytes
  const cache = createOpfsCache({
    root: opfs.root,
    namespace: "lru-bytes",
    maxBytes: entrySize * 2 + 32,
    maxEntries: 10,
  });
  const a = { input: encoder.encode("A"), kind: "scene" };
  const b = { input: encoder.encode("B"), kind: "scene" };
  const c = { input: encoder.encode("C"), kind: "scene" };

  assert.equal(await cache.set(a, { blob: payload }), true);
  assert.equal(await cache.set(b, { blob: payload }), true);
  // A を参照して LRU 順位を上げる（B が最古になる）
  assert.ok((await cache.get(a)) !== undefined);
  // C を追加すると B が破棄され、A と C が残る
  assert.equal(await cache.set(c, { blob: payload }), true);
  assert.equal(await cache.get(b), undefined, "最古参照の B が LRU 破棄される");
  assert.ok((await cache.get(a)) !== undefined, "直前に参照した A は残る");
  assert.ok((await cache.get(c)) !== undefined, "新しく入れた C は残る");
  const stats = await cache.stats();
  assert.equal(stats.entries, 2);
  assert.ok(stats.bytes <= cache.maxBytes);
  assert.equal(stats.evictions, 1);

  // maxBytes を単体で超える巨大エントリは既存を追い出さず false を返す
  const huge = new Uint8Array(cache.maxBytes + 100);
  assert.equal(await cache.set({ input: encoder.encode("HUGE"), kind: "scene" }, { blob: huge }), false);
  assert.ok((await cache.get(a)) !== undefined, "巨大エントリ失敗で既存 A は追い出されない");
  assert.ok((await cache.get(c)) !== undefined, "巨大エントリ失敗で既存 C は追い出されない");

  // maxEntries 上限の LRU 破棄
  const byCount = createOpfsCache({ root: opfs.root, namespace: "lru-count", maxBytes: 10 * 1024 * 1024, maxEntries: 2 });
  await byCount.set(a, { meta: "A" });
  await byCount.set(b, { meta: "B" });
  assert.equal((await byCount.get(a))?.meta, "A");
  await byCount.set(c, { meta: "C" });
  assert.equal(await byCount.get(b), undefined);
  assert.equal((await byCount.get(a))?.meta, "A");
  assert.equal((await byCount.get(c))?.meta, "C");
}

// 7. createSyncAccessHandle 経路（Worker 内の同期ハンドル互換）と delete・clear・prune
{
  const opfs = createMemoryOpfs({ mode: "sync" });
  const cache = createOpfsCache({ root: opfs.root, namespace: "sync-mode" });
  const input = encoder.encode("sync-drawing");
  const blob = encoder.encode("ZMSC-sync");
  assert.equal(await cache.set({ input, kind: "scene" }, { blob, meta: { mode: "sync" } }), true);
  const got = await cache.get({ input, kind: "scene" });
  assert.deepEqual(got?.blob, blob);
  assert.deepEqual(got?.meta, { mode: "sync" });

  // 孤立ファイルの prune
  opfs.dirs.get("sync-mode")._files.set(`${"a".repeat(64)}.zmc`, encoder.encode("orphan"));
  const pruned = await cache.prune();
  assert.equal(pruned.removed, 1);
  assert.equal(await cache.delete({ input, kind: "scene" }), true);
  assert.equal(await cache.delete({ input, kind: "scene" }), false);
  await cache.set({ input, kind: "scene" }, { blob });
  await cache.clear();
  assert.equal((await cache.stats()).entries, 0);
}

// 8. OPFS 非対応環境・権限拒否・容量クォータ超過での安全なフォールバック
{
  // Node.js 既定（navigator.storage.getDirectory なし）
  const fallback = createOpfsCache();
  assert.equal(await fallback.isAvailable(), false);
  const input = encoder.encode("fallback-input");
  assert.equal(await fallback.get({ input, kind: "scene" }), undefined);
  assert.equal(await fallback.set({ input, kind: "scene" }, { blob: encoder.encode("x") }), false);
  assert.equal(await fallback.delete({ input, kind: "scene" }), false);
  assert.deepEqual(await fallback.prune(), { removed: 0, freedBytes: 0 });
  await fallback.clear();
  const computed = await fallback.getOrCompute({ input, kind: "scene" }, () => ({
    blob: encoder.encode("computed"),
    meta: { ok: true },
  }));
  assert.equal(computed.hit, false);
  assert.equal(computed.stored, false);
  assert.equal(computed.key.length, 64);
  assert.deepEqual(computed.value.blob, encoder.encode("computed"));
  assert.equal((await fallback.stats()).available, false);

  // getDirectory が SecurityError を投げる環境（プライベートブラウジング等）
  const denied = createOpfsCache({
    root: () => Promise.reject(new DOMException("SecurityError", "SecurityError")),
  });
  assert.equal(await denied.isAvailable(), false);
  const deniedResult = await denied.getOrCompute({ input, kind: "scene" }, () => ({ meta: { fallback: true } }));
  assert.equal(deniedResult.hit, false);
  assert.equal(deniedResult.stored, false);
  assert.deepEqual(deniedResult.value.meta, { fallback: true });

  // 書き込み時の QuotaExceededError で例外を漏らさず部分ファイルを掃除する
  const quotaOpfs = createMemoryOpfs({
    failOnWrite: (fileName) => {
      if (fileName.endsWith(".zmc")) {
        throw new DOMException("QuotaExceededError", "QuotaExceededError");
      }
    },
  });
  const quotaCache = createOpfsCache({ root: quotaOpfs.root, namespace: "quota" });
  const quotaResult = await quotaCache.getOrCompute({ input, kind: "scene" }, () => ({
    blob: encoder.encode("large"),
    meta: { ok: true },
  }));
  assert.equal(quotaResult.hit, false);
  assert.equal(quotaResult.stored, false);
  assert.deepEqual(quotaResult.value.blob, encoder.encode("large"));
  assert.equal(quotaOpfs.dirs.get("quota")._files.size, 1, "失敗した .zmc が残らず index.json のみ");
}

console.log("OPFS キャッシュの単体テスト（キー・ヒット・失効・破損・LRU・フォールバック）をすべて通過した");
