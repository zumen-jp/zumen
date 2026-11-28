// OPFS キャッシュ層の型定義（#947・決定 0013）。

import type { Bytes } from "./index.js";

/** 既定のスキーマ識別子（ABI・メッセージ・2D/3D シーンのバージョン） */
export declare const DEFAULT_CACHE_SCHEMA_VERSION: string;

/** OPFS の書き込みストリーム互換インターフェース */
export interface OpfsWritableLike {
  write(data: Uint8Array | ArrayBuffer | string): Promise<void>;
  close(): Promise<void>;
  abort?(reason?: unknown): Promise<void>;
}

/** OPFS の同期アクセスハンドル互換インターフェース */
export interface OpfsSyncAccessHandleLike {
  truncate(newSize: number): void;
  write(buffer: ArrayBufferView, options?: { at?: number }): number;
  flush(): void;
  close(): void;
}

/** OPFS のファイルハンドル互換インターフェース */
export interface OpfsFileHandleLike {
  readonly kind?: "file";
  readonly name?: string;
  getFile(): Promise<{ arrayBuffer(): Promise<ArrayBuffer>; readonly size?: number }>;
  createWritable?(): Promise<OpfsWritableLike>;
  createSyncAccessHandle?(): Promise<OpfsSyncAccessHandleLike>;
}

/** OPFS のディレクトリハンドル互換インターフェース（FileSystemDirectoryHandle とモックを受け入れる） */
export interface OpfsDirectoryHandleLike {
  readonly kind?: "directory";
  readonly name?: string;
  getDirectoryHandle(name: string, options?: { create?: boolean }): Promise<OpfsDirectoryHandleLike>;
  getFileHandle(name: string, options?: { create?: boolean }): Promise<OpfsFileHandleLike>;
  removeEntry(name: string, options?: { recursive?: boolean }): Promise<void>;
  keys?(): AsyncIterable<string>;
  entries?(): AsyncIterable<[string, OpfsFileHandleLike | OpfsDirectoryHandleLike]>;
  values?(): AsyncIterable<OpfsFileHandleLike | OpfsDirectoryHandleLike>;
}

/** createOpfsCache の設定 */
export interface OpfsCacheOptions {
  /** OPFS 内のサブディレクトリ名（英数字と ._- のみ）。既定は "zumen-cache-v1" */
  readonly namespace?: string;
  /** コアのバージョン識別子。既定はパッケージの VERSION。変更すると古い版は自動失効する */
  readonly coreVersion?: string;
  /** スキーマのバージョン識別子。既定は DEFAULT_CACHE_SCHEMA_VERSION。変更すると古い版は自動失効する */
  readonly schemaVersion?: string;
  /** キャッシュ全体の容量上限（バイト）。既定は 256 MiB */
  readonly maxBytes?: number;
  /** キャッシュ件数の上限。既定は 256 件 */
  readonly maxEntries?: number;
  /** 1 エントリあたりの容量上限（バイト）。既定は maxBytes と同じ */
  readonly maxEntryBytes?: number;
  /** 書き込み・整理時に別バージョンの古いエントリを自動削除するか。既定は true */
  readonly pruneStaleVersions?: boolean;
  /**
   * OPFS ルートディレクトリまたは取得関数。省略時は `navigator.storage.getDirectory()` を使う。
   * テスト用モックの注入にも使える。
   */
  readonly root?:
    | FileSystemDirectoryHandle
    | OpfsDirectoryHandleLike
    | (() => Promise<FileSystemDirectoryHandle | OpfsDirectoryHandleLike | null | undefined>);
}

/** キャッシュキーの計算入力 */
export interface OpfsCacheKeyInput {
  /** 入力ファイルのバイト列または Blob。inputHash を直接渡す場合は省略可 */
  readonly input?: Bytes | Blob;
  /** 事前計算済みの入力 SHA-256（小文字 64 桁の 16 進文字列） */
  readonly inputHash?: string;
  /** 成果物や操作の種別（例: "scene", "scene3d", "drawing"） */
  readonly kind: string;
  /** 操作設定・パラメーター（キー順によらず正規化してハッシュする） */
  readonly options?: unknown;
  /** 補助入力（例: SXF の SAF 属性ファイル） */
  readonly extraInputs?: Readonly<Record<string, Bytes | Blob | undefined>>;
}

/** 計算したキャッシュキーと構成ハッシュ */
export interface OpfsCacheKey {
  /** キャッシュキー（小文字 64 桁の SHA-256） */
  readonly key: string;
  /** 入力ファイルの SHA-256 */
  readonly inputHash: string;
  /** 操作種別・設定・補助入力の正規化 SHA-256 */
  readonly configHash: string;
  /** コアのバージョン識別子 */
  readonly coreVersion: string;
  /** スキーマのバージョン識別子 */
  readonly schemaVersion: string;
}

/** キャッシュへ保存する値 */
export interface OpfsCacheValue<M = unknown> {
  /** 生成したバイナリ（ZMSC・ZMS3・L2 図面バイナリなど） */
  readonly blob?: Bytes;
  /** 応答 JSON などのメタデータ（JSON 化できる値） */
  readonly meta?: M;
}

/** キャッシュから取得した検証済みエントリ */
export interface OpfsCacheEntry<M = unknown> {
  /** キャッシュキー */
  readonly key: string;
  /** 保存していたバイナリ（blob を持たないエントリは undefined） */
  readonly blob: Uint8Array | undefined;
  /** 保存していたメタデータ */
  readonly meta: M | undefined;
  /** blob の SHA-256（blob がなければ undefined） */
  readonly blobSha256: string | undefined;
  /** OPFS 上の保存サイズ（バイト） */
  readonly byteLength: number;
  /** 作成時刻（Unix ミリ秒） */
  readonly createdAt: number;
  /** 最終参照時刻（Unix ミリ秒） */
  readonly accessedAt: number;
}

/** getOrCompute の結果 */
export interface OpfsCacheComputeResult<M = unknown> {
  /** キャッシュキー（crypto.subtle 非対応環境では空文字列） */
  readonly key: string;
  /** キャッシュから再利用できたか */
  readonly hit: boolean;
  /** OPFS へ保存済みか（OPFS 非対応や上限超過では false） */
  readonly stored: boolean;
  /** 取得または生成した値 */
  readonly value: {
    readonly blob: Uint8Array | undefined;
    readonly meta: M | undefined;
  };
}

/** prune の結果 */
export interface OpfsCachePruneResult {
  /** 削除した件数 */
  readonly removed: number;
  /** 解放したバイト数 */
  readonly freedBytes: number;
}

/** キャッシュの統計 */
export interface OpfsCacheStats {
  /** OPFS が利用可能か */
  readonly available: boolean;
  /** 保存中のエントリ数 */
  readonly entries: number;
  /** 使用中のバイト数 */
  readonly bytes: number;
  /** 容量上限（バイト） */
  readonly maxBytes: number;
  /** 件数上限 */
  readonly maxEntries: number;
  /** このインスタンスでのヒット回数 */
  readonly hits: number;
  /** このインスタンスでのミス回数 */
  readonly misses: number;
  /** このインスタンスでの破棄回数（LRU・バージョン失効） */
  readonly evictions: number;
  /** このインスタンスで検出した破損回数 */
  readonly corruptions: number;
}

/** 入力・バージョン・設定からキャッシュキーを計算する */
export declare function computeCacheKey(
  input: OpfsCacheKeyInput,
  versions?: { readonly coreVersion?: string; readonly schemaVersion?: string },
): Promise<OpfsCacheKey>;

/** OPFS キャッシュ */
export declare class OpfsCache {
  constructor(options?: OpfsCacheOptions);
  readonly namespace: string;
  readonly coreVersion: string;
  readonly schemaVersion: string;
  readonly maxBytes: number;
  readonly maxEntries: number;
  /** OPFS キャッシュがこの環境で使えるか */
  isAvailable(): Promise<boolean>;
  /** 入力・バージョン・設定からキャッシュキーを計算する */
  key(input: OpfsCacheKeyInput): Promise<OpfsCacheKey>;
  /** キャッシュから検証済みエントリを取得する。未登録・破損・バージョン不一致・OPFS 非対応は undefined */
  get<M = unknown>(keyOrInput: OpfsCacheKeyInput | string): Promise<OpfsCacheEntry<M> | undefined>;
  /** キャッシュへ保存する。OPFS 非対応・上限超過・書き込み失敗時は false */
  set<M = unknown>(input: OpfsCacheKeyInput, value: OpfsCacheValue<M>): Promise<boolean>;
  /** キャッシュから取得し、なければ compute を実行して保存を試みる */
  getOrCompute<M = unknown>(
    input: OpfsCacheKeyInput,
    compute: () => OpfsCacheValue<M> | PromiseLike<OpfsCacheValue<M>>,
  ): Promise<OpfsCacheComputeResult<M>>;
  /** 指定エントリを削除する */
  delete(keyOrInput: OpfsCacheKeyInput | string): Promise<boolean>;
  /** すべてのキャッシュエントリを削除する */
  clear(): Promise<void>;
  /** 失効バージョン・孤立ファイル・上限超過エントリを整理する */
  prune(): Promise<OpfsCachePruneResult>;
  /** 統計情報を取得する */
  stats(): Promise<OpfsCacheStats>;
}

/** OPFS キャッシュを作る。OPFS 非対応環境でも例外を投げず、透過的にキャッシュなしで動く */
export declare function createOpfsCache(options?: OpfsCacheOptions): OpfsCache;
