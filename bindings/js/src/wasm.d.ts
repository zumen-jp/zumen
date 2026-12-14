/** パッケージに入れた wasm の URL。ブラウザー向けの bundler で使い、fetch の引数に渡す */
export declare const wasmUrls: Readonly<{
  all: string;
  drawing: string;
  bim: string;
  civil: string;
  pointcloud: string;
  /** 共有メモリの threads 版（#965）。loadThreads に渡す */
  drawingThreads: string;
}>;
