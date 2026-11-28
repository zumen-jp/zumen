# Unity からの連携例（.NET）

Unity 6 LTS（64 bit デスクトップ・Unity Editor）から、公開の `zumen` CLI を `zumen serve --stdio`（`process` 形態）で起動し、図面を開いて 2D シーンのバイナリ（`ZMSC`）または 3D シーン（`ZMS3`）を取得する例です。

## 導入

1. [GitHub Release](https://github.com/zumen-jp/zumen/releases) から対象 OS（Windows x64・macOS arm64・Linux x64）の `zumen` CLI を取得し、`StreamingAssets` などの実行可能ファイルを置ける場所へ配置します。
2. [ZumenUnityBridge.cs](ZumenUnityBridge.cs) を Unity プロジェクトへ組み込みます。Unity 6 で `System.Text.Json` を利用するか、すでに導入済みの JSON ライブラリに置き換えて同じ JSON-RPC メッセージを送れます。
3. モバイル（iOS・Android）では子プロセスを起動できないため、iOS は SwiftPM の `zumen-swift`（XCFramework）、Android は Java・Kotlin の AAR（`zumen-android-*.aar`）経由でネイティブ C ABI を利用します（[docs/support.md](../../../docs/support.md)）。

## 組み込みと単体検証

Editor スクリプトやバックグラウンドタスクから `new ZumenUnityBridge(cliPath).LoadSceneBlob(drawingPath)` を呼び出します。`ZumenUnityBridge.cs` は Unity の商用 SDK に依存しないため、Unity 本体を起動せずに [../test_hosts.py](../test_hosts.py) でビルドと実行を検証できます。

## 期待値

`samples/dwg/zumen-layout-r2000_ascii.dxf` を渡すと、次の値が得られます。

- `Format`: `"dxf"`
- `EntityTotal`: `2`
- `SpaceId`: `"space/0"`
- `SceneBlob`: 先頭 4 バイトが `ZMSC` の 2D シーンバイナリ（`HasValidSceneMagic(blob) == true`）
