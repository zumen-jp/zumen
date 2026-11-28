# zumen-sdk

zumen のコア形式および外部の形式プラグインを実装するための SDK です。

L1 ファイルモデルとコーデック（`Codec`・`FileModel`・`Transact`・`Transaction`）、L2 領域モデルとの変換（`Lift`・`Lower`・`Apply`）、形式の判定規則（`Signature`・`Registration`・`detect`）、範囲読み取り（`ranged`）、往復・決定性・予算・ID 契約のテスト補助（`testkit`）を提供します。

## 参照

- プラグインのひな形: <https://github.com/zumen-jp/zumen/tree/main/templates/plugin>
- コアの設計と層: <https://github.com/zumen-jp/zumen/blob/main/docs/architecture.md>

## ライセンス

MIT License または Apache License 2.0 のどちらかを選んで使えます。
