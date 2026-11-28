// ブラウザーの Origin Private File System（OPFS）を使う任意のキャッシュ層（#947・決定 0013）。
//
// 入力ファイルの SHA-256・コアのバージョン・スキーマのバージョン・操作設定の正規化ハッシュをキーに、
// シーン（ZMSC・ZMS3）や L2 図面バイナリ・応答メタデータを端末内 OPFS に保存し、開き直しを高速化する。
// ファイルは端末外へ送信しない。容量上限・LRU 破棄・バージョン変更と設定変更での自動失効・
// 保存データの SHA-256 照合による破損検出・OPFS 非対応環境での安全なフォールバックを備える。

import { ABI_VERSION, SCENE_MAJOR, SCENE_MINOR, SCHEMA_MAJOR, SCHEMA_MINOR, VERSION } from "./constants.js";
import { SCENE3D_MAJOR, SCENE3D_MINOR } from "./scene3d-layout.js";

const encoder = new TextEncoder();
const decoder = new TextDecoder();

/** 既定のスキーマ識別子。ABI・メッセージ・2D/3D シーンのバージョンをまとめる */
export const DEFAULT_CACHE_SCHEMA_VERSION =
  `abi=${ABI_VERSION};schema=${SCHEMA_MAJOR}.${SCHEMA_MINOR};scene=${SCENE_MAJOR}.${SCENE_MINOR};scene3d=${SCENE3D_MAJOR}.${SCENE3D_MINOR}`;

/** 既定の OPFS サブディレクトリ名 */
const DEFAULT_NAMESPACE = "zumen-cache-v1";
/** 既定のキャッシュ容量上限（256 MiB） */
const DEFAULT_MAX_BYTES = 256 * 1024 * 1024;
/** 既定のキャッシュ件数上限 */
const DEFAULT_MAX_ENTRIES = 256;
/** ヘッダー JSON の最大バイト数（4 MiB）。破損・細工ファイルの過大確保を防ぐ */
const MAX_HEADER_BYTES = 4 * 1024 * 1024;
/** エントリファイルの先頭マジック（"ZMCACHE1"） */
const ENVELOPE_MAGIC = Object.freeze([0x5a, 0x4d, 0x43, 0x41, 0x43, 0x48, 0x45, 0x31]);
/** マジック 8 + ヘッダー長 4 + ヘッダー SHA-256 32 + blob SHA-256 32 + blob 長 8 */
const ENVELOPE_PREFIX_BYTES = 84;
/** LRU 索引ファイル名 */
const INDEX_FILE = "index.json";
/** キー（小文字 64 桁の SHA-256）の形式 */
const HEX_SHA256 = /^[0-9a-f]{64}$/;
/** サブディレクトリ名の許容文字（パストラバーサルを拒む） */
const SAFE_NAMESPACE = /^[A-Za-z0-9._-]+$/;

/** 値の型の名前（別の realm で作った値でも同じになる） */
function tagOf(value) {
  return Object.prototype.toString.call(value).slice(8, -1);
}

function isBlob(value) {
  return typeof Blob === "function" && value instanceof Blob;
}

function toBytes(value, label = "入力") {
  if (value instanceof Uint8Array) {
    return value;
  }
  if (ArrayBuffer.isView(value)) {
    return new Uint8Array(value.buffer, value.byteOffset, value.byteLength);
  }
  if (tagOf(value) === "ArrayBuffer") {
    return new Uint8Array(value);
  }
  throw new TypeError(`${label}にはバイト列を渡す`);
}

/** SharedArrayBuffer ビューを避け、Web Crypto・OPFS が安全に扱える Uint8Array にする */
function toDigestableBytes(value, label) {
  const bytes = toBytes(value, label);
  return tagOf(bytes.buffer) === "SharedArrayBuffer" ? new Uint8Array(bytes) : bytes;
}

async function resolveInputBytes(value, label) {
  if (isBlob(value)) {
    return new Uint8Array(await value.arrayBuffer());
  }
  return toDigestableBytes(value, label);
}

function bytesToHex(bytes) {
  let out = "";
  for (let i = 0; i < bytes.length; i++) {
    out += bytes[i].toString(16).padStart(2, "0");
  }
  return out;
}

function sameHash(a, b) {
  if (a.length !== b.length) {
    return false;
  }
  let diff = 0;
  for (let i = 0; i < a.length; i++) {
    diff |= a[i] ^ b[i];
  }
  return diff === 0;
}

function hasSubtleCrypto() {
  return typeof globalThis.crypto?.subtle?.digest === "function";
}

async function sha256Bytes(data) {
  if (!hasSubtleCrypto()) {
    throw new Error("この環境では crypto.subtle.digest が使えない");
  }
  const bytes = toDigestableBytes(data, "ハッシュ対象");
  return new Uint8Array(await globalThis.crypto.subtle.digest("SHA-256", bytes));
}

async function sha256Hex(data) {
  return bytesToHex(await sha256Bytes(data));
}

/**
 * 設定オブジェクトを決定的な JSON 文字列へ正規化する。
 * オブジェクトのキーは UTF-16 コード単位順に並べ、undefined プロパティは省く。
 */
function canonicalJson(value, seen = new WeakSet()) {
  if (value === null || value === undefined) {
    return "null";
  }
  const kind = typeof value;
  if (kind === "boolean") {
    return value ? "true" : "false";
  }
  if (kind === "number") {
    if (!Number.isFinite(value)) {
      throw new TypeError("キャッシュ設定に NaN や Infinity は使えない");
    }
    return Object.is(value, -0) ? "0" : JSON.stringify(value);
  }
  if (kind === "string") {
    return JSON.stringify(value);
  }
  if (kind === "bigint") {
    return `{"$zumen_bigint":${JSON.stringify(value.toString())}}`;
  }
  if (kind !== "object") {
    throw new TypeError(`キャッシュ設定に ${kind} は使えない`);
  }
  if (ArrayBuffer.isView(value) || tagOf(value) === "ArrayBuffer") {
    const bytes = toBytes(value, "キャッシュ設定のバイト列");
    return `{"$zumen_bytes":${JSON.stringify(bytesToHex(bytes))}}`;
  }
  if (seen.has(value)) {
    throw new TypeError("キャッシュ設定に循環参照がある");
  }
  seen.add(value);
  try {
    if (Array.isArray(value)) {
      const items = value.map((item) => (item === undefined ? "null" : canonicalJson(item, seen)));
      return `[${items.join(",")}]`;
    }
    const keys = Object.keys(value).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
    const parts = [];
    for (const key of keys) {
      const entry = value[key];
      if (entry === undefined) {
        continue;
      }
      parts.push(`${JSON.stringify(key)}:${canonicalJson(entry, seen)}`);
    }
    return `{${parts.join(",")}}`;
  } finally {
    seen.delete(value);
  }
}

/**
 * 入力の SHA-256・バージョン・操作設定から、キャッシュのキーを計算する。
 * ファイルや設定は端末内でハッシュ化し、外へ送信しない。
 */
export async function computeCacheKey(input, versions = {}) {
  if (input === null || typeof input !== "object") {
    throw new TypeError("キャッシュキーの入力にはオブジェクトを渡す");
  }
  if (typeof input.kind !== "string" || input.kind.length === 0) {
    throw new TypeError("kind には空でない文字列を指定する");
  }
  const coreVersion = versions.coreVersion ?? VERSION;
  const schemaVersion = versions.schemaVersion ?? DEFAULT_CACHE_SCHEMA_VERSION;
  if (typeof coreVersion !== "string" || coreVersion.length === 0) {
    throw new TypeError("coreVersion には空でない文字列を指定する");
  }
  if (typeof schemaVersion !== "string" || schemaVersion.length === 0) {
    throw new TypeError("schemaVersion には空でない文字列を指定する");
  }

  let inputHash;
  if (input.inputHash !== undefined) {
    if (typeof input.inputHash !== "string" || !HEX_SHA256.test(input.inputHash)) {
      throw new TypeError("inputHash には小文字 64 桁の 16 進 SHA-256 を指定する");
    }
    inputHash = input.inputHash;
  } else if (input.input !== undefined) {
    inputHash = await sha256Hex(await resolveInputBytes(input.input, "input"));
  } else {
    throw new TypeError("input または inputHash のどちらかを指定する");
  }

  let extraHashes = null;
  if (input.extraInputs !== undefined) {
    if (input.extraInputs === null || typeof input.extraInputs !== "object") {
      throw new TypeError("extraInputs にはオブジェクトを指定する");
    }
    extraHashes = {};
    const names = Object.keys(input.extraInputs).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
    for (const name of names) {
      const extra = input.extraInputs[name];
      if (extra !== undefined) {
        extraHashes[name] = await sha256Hex(await resolveInputBytes(extra, `extraInputs.${name}`));
      }
    }
  }

  const configDescriptor = canonicalJson({
    kind: input.kind,
    options: input.options === undefined ? null : input.options,
    extra: extraHashes,
  });
  const configHash = await sha256Hex(encoder.encode(configDescriptor));
  const keyDescriptor = canonicalJson({
    v: 1,
    coreVersion,
    schemaVersion,
    kind: input.kind,
    inputHash,
    configHash,
  });
  const key = await sha256Hex(encoder.encode(keyDescriptor));
  return { key, inputHash, configHash, coreVersion, schemaVersion };
}

function entryFileName(key) {
  return `${key}.zmc`;
}

function parseEntryKey(fileName) {
  if (!fileName.endsWith(".zmc")) {
    return null;
  }
  const stem = fileName.slice(0, -4);
  return HEX_SHA256.test(stem) ? stem : null;
}

async function listEntryNames(dir) {
  const names = [];
  if (typeof dir.keys === "function") {
    for await (const name of dir.keys()) {
      names.push(name);
    }
    return names;
  }
  if (typeof dir.entries === "function") {
    for await (const [name] of dir.entries()) {
      names.push(name);
    }
    return names;
  }
  if (typeof dir.values === "function") {
    for await (const handle of dir.values()) {
      if (typeof handle?.name === "string") {
        names.push(handle.name);
      }
    }
    return names;
  }
  return names;
}

async function readFileBytes(dir, name) {
  let handle;
  try {
    handle = await dir.getFileHandle(name);
  } catch (error) {
    if (error?.name === "NotFoundError") {
      return null;
    }
    throw error;
  }
  const file = await handle.getFile();
  return new Uint8Array(await file.arrayBuffer());
}

/** createWritable（主スレッド・Worker 共通）を優先し、ない環境では createSyncAccessHandle へ落とす */
async function writeFileParts(dir, name, parts) {
  const handle = await dir.getFileHandle(name, { create: true });
  if (typeof handle.createWritable === "function") {
    const writable = await handle.createWritable();
    try {
      for (const part of parts) {
        if (part.byteLength > 0) {
          await writable.write(part);
        }
      }
      await writable.close();
      return;
    } catch (error) {
      if (typeof writable.abort === "function") {
        try {
          await writable.abort(error);
        } catch {
          // 元の例外を優先する
        }
      }
      throw error;
    }
  }
  if (typeof handle.createSyncAccessHandle === "function") {
    const sync = await handle.createSyncAccessHandle();
    try {
      sync.truncate(0);
      let offset = 0;
      for (const part of parts) {
        if (part.byteLength > 0) {
          sync.write(part, { at: offset });
          offset += part.byteLength;
        }
      }
      sync.flush();
      return;
    } finally {
      sync.close();
    }
  }
  throw new Error("OPFS のファイルハンドルに書き込み手段がない");
}

async function removeFileQuietly(dir, name) {
  try {
    await dir.removeEntry(name);
    return true;
  } catch (error) {
    if (error?.name === "NotFoundError") {
      return false;
    }
    return false;
  }
}

function buildEnvelopePrefix(headerLen, headerHash, blobHash, blobLen) {
  const prefix = new Uint8Array(ENVELOPE_PREFIX_BYTES);
  const view = new DataView(prefix.buffer);
  prefix.set(ENVELOPE_MAGIC, 0);
  view.setUint32(8, headerLen >>> 0, true);
  prefix.set(headerHash, 12);
  prefix.set(blobHash, 44);
  view.setUint32(76, blobLen >>> 0, true);
  view.setUint32(80, Math.floor(blobLen / 0x100000000) >>> 0, true);
  return prefix;
}

/**
 * エンベロープを検証してヘッダーと blob を取り出す。
 * verifyBlob が false の場合はヘッダー整合性のみ確認する（索引再構築向け）。
 */
async function decodeEnvelope(bytes, expectedKey, expectedCoreVersion, expectedSchemaVersion, verifyBlob = true) {
  if (bytes.length < ENVELOPE_PREFIX_BYTES) {
    return { status: "corrupt" };
  }
  for (let i = 0; i < ENVELOPE_MAGIC.length; i++) {
    if (bytes[i] !== ENVELOPE_MAGIC[i]) {
      return { status: "corrupt" };
    }
  }
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const headerLen = view.getUint32(8, true);
  if (headerLen === 0 || headerLen > MAX_HEADER_BYTES) {
    return { status: "corrupt" };
  }
  const blobLen = view.getUint32(76, true) + view.getUint32(80, true) * 0x100000000;
  if (!Number.isSafeInteger(blobLen) || ENVELOPE_PREFIX_BYTES + headerLen + blobLen !== bytes.length) {
    return { status: "corrupt" };
  }
  const expectedHeaderHash = bytes.subarray(12, 44);
  const expectedBlobHash = bytes.subarray(44, 76);
  const headerBytes = bytes.subarray(ENVELOPE_PREFIX_BYTES, ENVELOPE_PREFIX_BYTES + headerLen);
  const actualHeaderHash = await sha256Bytes(headerBytes);
  if (!sameHash(actualHeaderHash, expectedHeaderHash)) {
    return { status: "corrupt" };
  }
  let header;
  try {
    header = JSON.parse(decoder.decode(headerBytes));
  } catch {
    return { status: "corrupt" };
  }
  if (
    header === null ||
    typeof header !== "object" ||
    header.formatVersion !== 1 ||
    typeof header.key !== "string" ||
    !HEX_SHA256.test(header.key) ||
    (expectedKey !== null && header.key !== expectedKey) ||
    typeof header.coreVersion !== "string" ||
    typeof header.schemaVersion !== "string" ||
    typeof header.hasBlob !== "boolean" ||
    (!header.hasBlob && blobLen !== 0)
  ) {
    return { status: "corrupt" };
  }
  if (
    (expectedCoreVersion !== null && header.coreVersion !== expectedCoreVersion) ||
    (expectedSchemaVersion !== null && header.schemaVersion !== expectedSchemaVersion)
  ) {
    return { status: "stale", header, byteLength: bytes.length };
  }
  if (!verifyBlob) {
    return { status: "ok", header, blob: undefined, blobSha256: undefined, byteLength: bytes.length };
  }
  const blobView = bytes.subarray(ENVELOPE_PREFIX_BYTES + headerLen);
  const actualBlobHash = await sha256Bytes(blobView);
  if (!sameHash(actualBlobHash, expectedBlobHash)) {
    return { status: "corrupt" };
  }
  // 呼び出し側へ渡す blob は先頭オフセット 0 の独立した ArrayBuffer に写す（readScene 等の整列・転送に対応）
  const blob = header.hasBlob ? bytes.slice(ENVELOPE_PREFIX_BYTES + headerLen) : undefined;
  return {
    status: "ok",
    header,
    blob,
    blobSha256: header.hasBlob ? bytesToHex(actualBlobHash) : undefined,
    byteLength: bytes.length,
  };
}

function emptyIndex() {
  return { v: 1, seq: 0, entries: Object.create(null) };
}

function parseIndex(bytes) {
  let parsed;
  try {
    parsed = JSON.parse(decoder.decode(bytes));
  } catch {
    return null;
  }
  if (
    parsed === null ||
    typeof parsed !== "object" ||
    parsed.v !== 1 ||
    !Number.isSafeInteger(parsed.seq) ||
    parsed.seq < 0 ||
    parsed.entries === null ||
    typeof parsed.entries !== "object" ||
    Array.isArray(parsed.entries)
  ) {
    return null;
  }
  const entries = Object.create(null);
  let maxSeq = parsed.seq;
  for (const [key, record] of Object.entries(parsed.entries)) {
    if (
      !HEX_SHA256.test(key) ||
      record === null ||
      typeof record !== "object" ||
      !Number.isSafeInteger(record.size) ||
      record.size < 0 ||
      !Number.isSafeInteger(record.accessSeq) ||
      record.accessSeq < 0 ||
      typeof record.createdAt !== "number" ||
      typeof record.accessedAt !== "number" ||
      typeof record.coreVersion !== "string" ||
      typeof record.schemaVersion !== "string"
    ) {
      return null;
    }
    if (record.accessSeq > maxSeq) {
      maxSeq = record.accessSeq;
    }
    entries[key] = {
      size: record.size,
      createdAt: record.createdAt,
      accessedAt: record.accessedAt,
      accessSeq: record.accessSeq,
      coreVersion: record.coreVersion,
      schemaVersion: record.schemaVersion,
    };
  }
  return { v: 1, seq: maxSeq, entries };
}

function serializeIndex(index) {
  const plain = {};
  for (const key of Object.keys(index.entries)) {
    plain[key] = index.entries[key];
  }
  return encoder.encode(JSON.stringify({ v: 1, seq: index.seq, entries: plain }));
}

function totalIndexBytes(index) {
  let total = 0;
  for (const key of Object.keys(index.entries)) {
    total += index.entries[key].size;
  }
  return total;
}

/**
 * OPFS へシーン（ZMSC・ZMS3）・L2 バイナリ・応答メタデータを保存・再利用するキャッシュ。
 * OPFS 非対応環境ではエラーを投げず、透過的にキャッシュなし（常にミス）として動く。
 */
export class OpfsCache {
  #rootOption;
  #dirPromise = null;
  #available = null;
  #queue = Promise.resolve();
  #pruneStaleVersions;
  #maxEntryBytes;
  #hits = 0;
  #misses = 0;
  #evictions = 0;
  #corruptions = 0;

  constructor(options = {}) {
    if (options === null || typeof options !== "object") {
      throw new TypeError("options にはオブジェクトを渡す");
    }
    const namespace = options.namespace ?? DEFAULT_NAMESPACE;
    if (typeof namespace !== "string" || namespace.length === 0 || namespace === "." || namespace === ".." || !SAFE_NAMESPACE.test(namespace)) {
      throw new TypeError("namespace には安全なディレクトリ名（英数字と ._-）を指定する");
    }
    const coreVersion = options.coreVersion ?? VERSION;
    if (typeof coreVersion !== "string" || coreVersion.length === 0) {
      throw new TypeError("coreVersion には空でない文字列を指定する");
    }
    const schemaVersion = options.schemaVersion ?? DEFAULT_CACHE_SCHEMA_VERSION;
    if (typeof schemaVersion !== "string" || schemaVersion.length === 0) {
      throw new TypeError("schemaVersion には空でない文字列を指定する");
    }
    const maxBytes = options.maxBytes ?? DEFAULT_MAX_BYTES;
    if (!Number.isSafeInteger(maxBytes) || maxBytes < 0) {
      throw new RangeError("maxBytes は 0 以上の安全な整数にする");
    }
    const maxEntries = options.maxEntries ?? DEFAULT_MAX_ENTRIES;
    if (!Number.isSafeInteger(maxEntries) || maxEntries < 0) {
      throw new RangeError("maxEntries は 0 以上の安全な整数にする");
    }
    const maxEntryBytes = options.maxEntryBytes ?? maxBytes;
    if (!Number.isSafeInteger(maxEntryBytes) || maxEntryBytes < 0) {
      throw new RangeError("maxEntryBytes は 0 以上の安全な整数にする");
    }
    if (options.root !== undefined && typeof options.root !== "function" && (options.root === null || typeof options.root !== "object")) {
      throw new TypeError("root には FileSystemDirectoryHandle 互換または取得関数を渡す");
    }
    this.namespace = namespace;
    this.coreVersion = coreVersion;
    this.schemaVersion = schemaVersion;
    this.maxBytes = maxBytes;
    this.maxEntries = maxEntries;
    this.#maxEntryBytes = Math.min(maxEntryBytes, maxBytes);
    this.#pruneStaleVersions = options.pruneStaleVersions ?? true;
    this.#rootOption = options.root;
  }

  /** 同一インスタンス内の OPFS 読み書きを直列化し、索引の競合を防ぐ */
  #serialize(fn) {
    const run = this.#queue.then(fn, fn);
    this.#queue = run.then(
      () => undefined,
      () => undefined,
    );
    return run;
  }

  /** OPFS ディレクトリを開く。非対応・権限拒否・非セキュア環境では null を返す */
  async #openDirectory() {
    if (this.#available === false) {
      return null;
    }
    if (!hasSubtleCrypto()) {
      this.#available = false;
      return null;
    }
    if (this.#dirPromise === null) {
      this.#dirPromise = (async () => {
        try {
          let root;
          if (typeof this.#rootOption === "function") {
            root = await this.#rootOption();
          } else if (this.#rootOption !== undefined) {
            root = this.#rootOption;
          } else if (typeof globalThis.navigator?.storage?.getDirectory === "function") {
            root = await globalThis.navigator.storage.getDirectory();
          } else {
            return null;
          }
          if (root === null || typeof root?.getDirectoryHandle !== "function") {
            return null;
          }
          return await root.getDirectoryHandle(this.namespace, { create: true });
        } catch {
          return null;
        }
      })();
    }
    const dir = await this.#dirPromise;
    this.#available = dir !== null;
    return dir;
  }

  /** OPFS キャッシュがこの環境で使えるか */
  async isAvailable() {
    return (await this.#openDirectory()) !== null;
  }

  /** 入力・バージョン・設定からキャッシュキーを計算する */
  async key(input) {
    return computeCacheKey(input, {
      coreVersion: this.coreVersion,
      schemaVersion: this.schemaVersion,
    });
  }

  async #resolveKeyString(keyOrInput) {
    if (typeof keyOrInput === "string") {
      if (!HEX_SHA256.test(keyOrInput)) {
        throw new TypeError("キー文字列は小文字 64 桁の 16 進 SHA-256 にする");
      }
      return keyOrInput;
    }
    return (await this.key(keyOrInput)).key;
  }

  /** index.json を読む。欠落・破損していれば既存の .zmc ファイルから再構築する */
  async #loadIndex(dir) {
    const raw = await readFileBytes(dir, INDEX_FILE);
    if (raw !== null) {
      const parsed = parseIndex(raw);
      if (parsed !== null) {
        return parsed;
      }
    }
    const rebuilt = emptyIndex();
    const names = (await listEntryNames(dir)).sort();
    const now = Date.now();
    for (const name of names) {
      if (name === INDEX_FILE) {
        continue;
      }
      const key = parseEntryKey(name);
      if (key === null) {
        continue;
      }
      const bytes = await readFileBytes(dir, name);
      if (bytes === null) {
        continue;
      }
      const decoded = await decodeEnvelope(bytes, key, null, null, false);
      if (decoded.status === "corrupt") {
        this.#corruptions += 1;
        await removeFileQuietly(dir, name);
        continue;
      }
      rebuilt.seq += 1;
      rebuilt.entries[key] = {
        size: decoded.byteLength,
        createdAt: typeof decoded.header.createdAt === "number" ? decoded.header.createdAt : now,
        accessedAt: now,
        accessSeq: rebuilt.seq,
        coreVersion: decoded.header.coreVersion,
        schemaVersion: decoded.header.schemaVersion,
      };
    }
    await writeFileParts(dir, INDEX_FILE, [serializeIndex(rebuilt)]);
    return rebuilt;
  }

  async #saveIndex(dir, index) {
    await writeFileParts(dir, INDEX_FILE, [serializeIndex(index)]);
  }

  /**
   * 失効バージョン・容量上限・件数上限に従ってエントリを破棄する。
   * 削除した件数と解放バイト数を返す。
   */
  async #evictFor(dir, index, reserveBytes, reserveCount, keepKey = null) {
    let removed = 0;
    let freedBytes = 0;

    if (this.#pruneStaleVersions) {
      for (const key of Object.keys(index.entries)) {
        if (key === keepKey) {
          continue;
        }
        const entry = index.entries[key];
        if (entry.coreVersion !== this.coreVersion || entry.schemaVersion !== this.schemaVersion) {
          await removeFileQuietly(dir, entryFileName(key));
          freedBytes += entry.size;
          delete index.entries[key];
          removed += 1;
          this.#evictions += 1;
        }
      }
    }

    let bytes = totalIndexBytes(index);
    let count = Object.keys(index.entries).length;
    if (bytes + reserveBytes <= this.maxBytes && count + reserveCount <= this.maxEntries) {
      return { removed, freedBytes };
    }

    const candidates = Object.keys(index.entries)
      .filter((key) => key !== keepKey)
      .sort((a, b) => {
        const diff = index.entries[a].accessSeq - index.entries[b].accessSeq;
        return diff !== 0 ? diff : a < b ? -1 : a > b ? 1 : 0;
      });

    for (const key of candidates) {
      if (bytes + reserveBytes <= this.maxBytes && count + reserveCount <= this.maxEntries) {
        break;
      }
      const entry = index.entries[key];
      await removeFileQuietly(dir, entryFileName(key));
      bytes -= entry.size;
      count -= 1;
      freedBytes += entry.size;
      delete index.entries[key];
      removed += 1;
      this.#evictions += 1;
    }

    return { removed, freedBytes };
  }

  /** キャッシュからエントリを取得し、SHA-256 整合性とバージョンを照合する */
  async get(keyOrInput) {
    if (typeof keyOrInput !== "string" && (keyOrInput === null || typeof keyOrInput !== "object")) {
      throw new TypeError("キー文字列かキャッシュキー入力を渡す");
    }
    const dir = await this.#openDirectory();
    if (dir === null) {
      this.#misses += 1;
      return undefined;
    }
    const key = await this.#resolveKeyString(keyOrInput);
    return this.#serialize(async () => {
      try {
        const bytes = await readFileBytes(dir, entryFileName(key));
        if (bytes === null) {
          const index = await this.#loadIndex(dir);
          if (Object.hasOwn(index.entries, key)) {
            delete index.entries[key];
            await this.#saveIndex(dir, index);
          }
          this.#misses += 1;
          return undefined;
        }
        const decoded = await decodeEnvelope(bytes, key, this.coreVersion, this.schemaVersion, true);
        if (decoded.status !== "ok") {
          if (decoded.status === "corrupt") {
            this.#corruptions += 1;
          }
          await removeFileQuietly(dir, entryFileName(key));
          const index = await this.#loadIndex(dir);
          if (Object.hasOwn(index.entries, key)) {
            delete index.entries[key];
            await this.#saveIndex(dir, index);
          }
          this.#misses += 1;
          return undefined;
        }
        const now = Date.now();
        const index = await this.#loadIndex(dir);
        index.seq += 1;
        const existing = index.entries[key];
        const createdAt = existing?.createdAt ?? (typeof decoded.header.createdAt === "number" ? decoded.header.createdAt : now);
        index.entries[key] = {
          size: decoded.byteLength,
          createdAt,
          accessedAt: now,
          accessSeq: index.seq,
          coreVersion: this.coreVersion,
          schemaVersion: this.schemaVersion,
        };
        await this.#saveIndex(dir, index);
        this.#hits += 1;
        return {
          key,
          blob: decoded.blob,
          meta: decoded.header.meta,
          blobSha256: decoded.blobSha256,
          byteLength: decoded.byteLength,
          createdAt,
          accessedAt: now,
        };
      } catch {
        this.#misses += 1;
        return undefined;
      }
    });
  }

  /** キャッシュへ保存する。OPFS 非対応・上限超過・書き込み失敗時は false を返す */
  async set(input, value) {
    if (value === null || typeof value !== "object") {
      throw new TypeError("保存する値には { blob?, meta? } のオブジェクトを渡す");
    }
    const dir = await this.#openDirectory();
    if (dir === null) {
      return false;
    }
    const keyInfo = await this.key(input);
    return this.#setResolved(dir, keyInfo, value);
  }

  async #setResolved(dir, keyInfo, value) {
    const hasBlob = value.blob !== undefined;
    const blobBytes = hasBlob ? toDigestableBytes(value.blob, "blob") : new Uint8Array(0);
    const now = Date.now();
    const headerObject = {
      formatVersion: 1,
      key: keyInfo.key,
      coreVersion: keyInfo.coreVersion,
      schemaVersion: keyInfo.schemaVersion,
      inputHash: keyInfo.inputHash,
      configHash: keyInfo.configHash,
      hasBlob,
      createdAt: now,
      ...(value.meta !== undefined ? { meta: value.meta } : {}),
    };
    const headerBytes = encoder.encode(JSON.stringify(headerObject));
    if (headerBytes.length > MAX_HEADER_BYTES) {
      return false;
    }
    const totalSize = ENVELOPE_PREFIX_BYTES + headerBytes.length + blobBytes.length;
    const [headerHash, blobHash] = await Promise.all([sha256Bytes(headerBytes), sha256Bytes(blobBytes)]);
    const prefix = buildEnvelopePrefix(headerBytes.length, headerHash, blobHash, blobBytes.length);

    return this.#serialize(async () => {
      try {
        const index = await this.#loadIndex(dir);
        if (this.maxEntries === 0 || totalSize > this.#maxEntryBytes || totalSize > this.maxBytes) {
          // 収まらない新規データで既存キャッシュ全体を追い出さない。同一キーの古い値だけ消す
          if (Object.hasOwn(index.entries, keyInfo.key)) {
            await removeFileQuietly(dir, entryFileName(keyInfo.key));
            delete index.entries[keyInfo.key];
            await this.#saveIndex(dir, index);
          }
          return false;
        }

        const existing = index.entries[keyInfo.key];
        const deltaBytes = totalSize - (existing?.size ?? 0);
        const deltaCount = existing ? 0 : 1;
        await this.#evictFor(dir, index, deltaBytes, deltaCount, keyInfo.key);
        const currentBytes = totalIndexBytes(index) - (existing?.size ?? 0);
        const currentCount = Object.keys(index.entries).length - (existing ? 1 : 0);
        if (currentBytes + totalSize > this.maxBytes || currentCount + 1 > this.maxEntries) {
          return false;
        }

        await writeFileParts(dir, entryFileName(keyInfo.key), [prefix, headerBytes, blobBytes]);
        index.seq += 1;
        index.entries[keyInfo.key] = {
          size: totalSize,
          createdAt: now,
          accessedAt: now,
          accessSeq: index.seq,
          coreVersion: keyInfo.coreVersion,
          schemaVersion: keyInfo.schemaVersion,
        };
        await this.#saveIndex(dir, index);
        return true;
      } catch {
        await removeFileQuietly(dir, entryFileName(keyInfo.key));
        return false;
      }
    });
  }

  /**
   * キャッシュにあれば検証済み結果を返し、なければ compute を実行して保存を試みる。
   * OPFS 非対応や容量超過でも compute の結果は必ず返す。
   */
  async getOrCompute(input, compute) {
    if (typeof compute !== "function") {
      throw new TypeError("compute には関数を渡す");
    }
    const dir = await this.#openDirectory();
    if (dir === null) {
      this.#misses += 1;
      let key = "";
      if (hasSubtleCrypto()) {
        key = (await this.key(input)).key;
      }
      const computed = await compute();
      if (computed === null || typeof computed !== "object") {
        throw new TypeError("compute は { blob?, meta? } のオブジェクトを返す");
      }
      const blob = computed.blob === undefined ? undefined : toBytes(computed.blob, "blob");
      return { key, hit: false, stored: false, value: { blob, meta: computed.meta } };
    }

    const keyInfo = await this.key(input);
    const cached = await this.get(keyInfo.key);
    if (cached !== undefined) {
      return {
        key: keyInfo.key,
        hit: true,
        stored: true,
        value: { blob: cached.blob, meta: cached.meta },
      };
    }

    const computed = await compute();
    if (computed === null || typeof computed !== "object") {
      throw new TypeError("compute は { blob?, meta? } のオブジェクトを返す");
    }
    const blob = computed.blob === undefined ? undefined : toBytes(computed.blob, "blob");
    const stored = await this.#setResolved(dir, keyInfo, { blob, meta: computed.meta });
    return {
      key: keyInfo.key,
      hit: false,
      stored,
      value: { blob, meta: computed.meta },
    };
  }

  /** 指定キーのエントリを削除する */
  async delete(keyOrInput) {
    const dir = await this.#openDirectory();
    if (dir === null) {
      return false;
    }
    const key = await this.#resolveKeyString(keyOrInput);
    return this.#serialize(async () => {
      try {
        const index = await this.#loadIndex(dir);
        const existedInIndex = Object.hasOwn(index.entries, key);
        const removedFile = await removeFileQuietly(dir, entryFileName(key));
        if (existedInIndex) {
          delete index.entries[key];
          await this.#saveIndex(dir, index);
        }
        return existedInIndex || removedFile;
      } catch {
        return false;
      }
    });
  }

  /** キャッシュ内のすべてのエントリと索引を消す */
  async clear() {
    const dir = await this.#openDirectory();
    if (dir === null) {
      return;
    }
    await this.#serialize(async () => {
      try {
        const names = await listEntryNames(dir);
        for (const name of names) {
          if (name === INDEX_FILE || parseEntryKey(name) !== null) {
            await removeFileQuietly(dir, name);
          }
        }
      } catch {
        // フォールバック時は黙って終了する
      }
    });
  }

  /** 失効バージョン・孤立/破損ファイル・上限超過エントリを整理する */
  async prune() {
    const dir = await this.#openDirectory();
    if (dir === null) {
      return { removed: 0, freedBytes: 0 };
    }
    return this.#serialize(async () => {
      try {
        const index = await this.#loadIndex(dir);
        let removed = 0;
        let freedBytes = 0;
        const names = await listEntryNames(dir);
        const present = new Set();
        for (const name of names) {
          const key = parseEntryKey(name);
          if (key === null) {
            continue;
          }
          present.add(key);
          if (!Object.hasOwn(index.entries, key)) {
            const bytes = await readFileBytes(dir, name);
            await removeFileQuietly(dir, name);
            removed += 1;
            freedBytes += bytes?.length ?? 0;
          }
        }
        for (const key of Object.keys(index.entries)) {
          if (!present.has(key)) {
            delete index.entries[key];
          }
        }
        const evicted = await this.#evictFor(dir, index, 0, 0);
        removed += evicted.removed;
        freedBytes += evicted.freedBytes;
        await this.#saveIndex(dir, index);
        return { removed, freedBytes };
      } catch {
        return { removed: 0, freedBytes: 0 };
      }
    });
  }

  /** キャッシュの利用可否・使用量・ヒット数などの統計を返す */
  async stats() {
    const dir = await this.#openDirectory();
    if (dir === null) {
      return {
        available: false,
        entries: 0,
        bytes: 0,
        maxBytes: this.maxBytes,
        maxEntries: this.maxEntries,
        hits: this.#hits,
        misses: this.#misses,
        evictions: this.#evictions,
        corruptions: this.#corruptions,
      };
    }
    return this.#serialize(async () => {
      try {
        const index = await this.#loadIndex(dir);
        return {
          available: true,
          entries: Object.keys(index.entries).length,
          bytes: totalIndexBytes(index),
          maxBytes: this.maxBytes,
          maxEntries: this.maxEntries,
          hits: this.#hits,
          misses: this.#misses,
          evictions: this.#evictions,
          corruptions: this.#corruptions,
        };
      } catch {
        return {
          available: false,
          entries: 0,
          bytes: 0,
          maxBytes: this.maxBytes,
          maxEntries: this.maxEntries,
          hits: this.#hits,
          misses: this.#misses,
          evictions: this.#evictions,
          corruptions: this.#corruptions,
        };
      }
    });
  }
}

/** OPFS キャッシュを作る。OPFS 非対応環境でも例外を投げず、キャッシュなしで動く */
export function createOpfsCache(options = {}) {
  return new OpfsCache(options);
}
