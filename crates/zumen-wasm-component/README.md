# zumen-wasm-component

`wit/zumen.wit`（`schema/boundary.toml` から `cargo xtask codegen` で生成する WIT 定義）を実装する、WebAssembly Component Model 向けの試作 crate です（[調査と移行条件](../../docs/wasm-wit.md)・#948）。

- 既存の `zumen-abi`（`zumen_abi1::Session`）をそのまま包み、コアモジュール（`zumen_abi1.wasm`）およびネイティブと同じメッセージ・状態コード・決定性契約を `zumen:abi/boundary@1.0.0` として公開します。
- 外部の WIT パッケージ（`wit/deps`）と WASI への import を持たない自己完結のコンポーネントです。
- 試作の位置付けのため `publish = false` であり、crates.io およびリリース配布物には含めません。

## ビルドと適合テストの実行

`wasm32-unknown-unknown` 向けにコアバイナリを作り、`wasm-tools component new`（または `@bytecodealliance/jco` の `jco new`）で Component バイナリへ変換します。

```bash
# 1. ネイティブの単体テストと lint
cargo clippy -p zumen-wasm-component --all-targets -- -D warnings
cargo test -p zumen-wasm-component

# 2. wasm32 コアモジュールのビルド（.cargo/config.toml の simd128 を引き継ぐ）
cargo build -p zumen-wasm-component --target wasm32-unknown-unknown --release

# 3. Component バイナリの生成と WIT・import 0 件の確認（jco または wasm-tools）
npx @bytecodealliance/jco new \
  target/wasm32-unknown-unknown/release/zumen_wasm_component.wasm \
  -o target/zumen_wasm_component.component.wasm
npx @bytecodealliance/jco wit target/zumen_wasm_component.component.wasm

# 4. ホスト 1: jco transpile + Node.js 24 での全適合テスト
npx @bytecodealliance/jco transpile \
  target/zumen_wasm_component.component.wasm \
  -o target/zumen_component_jco
node crates/zumen-wasm-component/test/conformance-jco.mjs \
  target/zumen_component_jco/zumen_wasm_component.component.js

# 5. ホスト 2: Wasmtime（wasmtime-py 51.0.0）での全適合テスト
python crates/zumen-wasm-component/test/conformance-wasmtime.py \
  target/zumen_wasm_component.component.wasm
```

`crates/zumen-wasm-component/test/conformance-jco.mjs` と `conformance-wasmtime.py` は、`bindings/conformance/cases/*.json` の全件を流し、すべての状態・応答・SHA-256 ハッシュが `bindings/conformance/hashes.txt` と一致することを確かめます。
