# zumen

建設の図面・BIM・土木・地理・点群を、Rust から扱うための入口の crate です。

API の関数に対応する `Session`、スキーマ（`schema/messages.json`）から生成したメッセージの型（`messages`）、2D・3D シーンの blob のリーダー（`scene`・`scene3d`）、Arrow C Stream Interface の型（ネイティブ環境）を提供します。

## 使い方

```rust
use zumen::json::{FromJson, parse};
use zumen::messages::{CapabilitiesResult, Request};

let mut session = zumen::Session::open()?;
let request = Request::from_json(&parse(br#"{"v": 1, "op": "capabilities"}"#)?)?;
let response = session.call(&request)?;
let result: CapabilitiesResult = response.result_as().expect("result")?;
println!("package = {}", result.package);
```

## 文書と対応環境

- 全体と対応形式: <https://github.com/zumen-jp/zumen>
- 対応する環境と Rust の下限: `docs/support.md`
- API のスキーマ: `schema/README.md`

## ライセンス

MIT License または Apache License 2.0 のどちらかを選んで使えます。
