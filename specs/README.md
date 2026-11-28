# 形式検証とモデルベーステスト

このディレクトリには、zumen の状態機械・プロトコルを記述した [Quint](https://quint-lang.org/) 仕様と、仕様から生成したトレースを実コードへリプレイするモデルベーステスト（MBT）を置きます。あわせて、リポジトリ全体で使っている Miri・Kani・Quint の 3 層の検証の役割と動かし方をまとめます。

## 3 層の検証の役割

| 層 | ツール | 対象 | 確かめる性質 |
| --- | --- | --- | --- |
| 動的 UB 検査 | Miri（Tree Borrows・Stacked Borrows・Strict Provenance・Isolation） | `zumen-abi` の FFI 境界と Arrow C Stream Interface、`zumen-base`・`zumen-json`・`zumen-geom2d`・`zumen-live` の純 Rust 部品（64 bit および 32 bit `i686`） | 生ポインターの借用規則・アライメント・ポインター出所・解放の冪等性・並列中断と閉じる操作のデータ競合なし |
| 静的境界モデル検査 | Kani（CBMC・Kissat・関数契約） | `zumen-base`・`zumen-geom2d`・`zumen-live`・`zumen-building`（`measure`）・`zumen-zip`・`zumen-las`・`zumen-acad`・`zumen-tiff`・`zumen-jww`・`zumen-crs` | 全入力域での桁あふれなし・パニックなし・境界検査・決定性・予算超過時の無変更・データ構造の参照モデル同値 |
| 形式仕様・MBT | Quint・Apalache・`quint-connect` | `specs/*.qnt` と `specs/mbt/`（実 `zumen live --stdio`・`zumen-live`・`zumen-base::Cx`・`zumen-abi1::Session`・5 形式の L1 API と文書エンジン `JwwLive` / `AcadLive` / `IfcLive` / `SxfLive`） | プロトコル不変条件・形式ごとの状態遷移契約・記号モデル検査・生成トレースと実装のステップごとの状態一致 |

Miri・Kani・Quint・Apalache は Cargo の外で動き、配布する成果物に何も残しません（[依存と照合ツール](../CONTRIBUTING.md#依存と照合ツール)）。`specs/mbt/` は `fuzz/` と同じくルートワークスペースの外に独立したパッケージとして置き、公開 crate の依存を汚しません。

## ファイルの構成

| パス | 内容 |
| --- | --- |
| `specs/live_ipc.qnt` | `zumen live --stdio` の 2 進フレーム（ZLIP / ZLIR / ZLDP）プロトコル仕様（開閉・版の単調増加・ACK と再同期・編集確定後の表示予算超過からの復旧・診断保持） |
| `specs/live_txn.qnt` | `zumen-live` のトランザクションと履歴の仕様（`VersionedTable`・`SpatialGrid`・`DirtyColumn`・`DepGraph`・`History` の原子的反映・ロールバック・循環依存拒否・undo / redo・履歴切り詰め） |
| `specs/resident_replay.qnt` | 常駐セッションの `Resident` 状態遷移と `Cx::record` / `Cx::replay` の仕様（`Held` / `Saved` / 遅延再読・文書エンジン障害時の復旧・非 plain スコープでの記録抑止） |
| `specs/l1_transact.qnt` | 5 形式（DXF・DWG・JWW・SXF・IFC）共通の L1 API（`l1_records` / `l1_record` / `l1_apply`）と L2 文書エンジン同期の仕様（原子的ロールバック・無効編集拒否・`revision` 単調増加・未知レコード保持・再読一致） |
| `specs/jww_index_edit.qnt` | JWW 文書エンジン `JwwLive` のインデックスと編集履歴の仕様（ハンドルを持たないレコード列の `RankBitset` 順位全単射・削除詰め・空空間追加拒否・undo / redo・`JwwFile::apply` とのバイト列一致） |
| `specs/acad_edit.qnt` | DXF・DWG 文書エンジン `AcadLive` の画層保護・ハンドル採番と編集履歴の仕様（`"0"` 保護・改名追従・使用中画層の削除拒否・`frozen && visible` 拒否・`$HANDSEED` 単調増加・`save` / `save_compact` と `apply` の同値） |
| `specs/ifc_graph_edit.qnt` | IFC 文書エンジン `IfcLive`（IFC-SPF・ifcZIP）の STEP 参照グラフと属性編集の仕様（共有 `IfcPropertySet` の Copy-on-Write 分離・非干渉・新規 Pset 作成・`IfcRoot` 属性更新・`zumen_ifc::apply` との同値） |
| `specs/sxf_refs_edit.qnt` | SXF 文書エンジン `SxfLive`（SFC・P21）のレイヤ制約と用紙空間編集の仕様（`visible == printable`・`$$SXF_dummy` 拒否・連番 ID・削除非対応・`select_sheet`・未知フィーチャー保持・`SxfFile::apply` とのバイト列一致） |
| `specs/mbt/` | `quint-connect` を使い、8 仕様のトレースを実コードと子プロセスへリプレイして状態を照合する Rust テストパッケージ |

## 手元での動かし方

Linux（x86_64）または Windows 11 上の WSL2（Ubuntu）で実行します。Kani は Linux と macOS に対応しているため、Windows では WSL2 内で実行してください。

### 1. Miri

nightly の Rust（バージョンは `.github/workflows/verify.yml` に固定）に `miri`・`rust-src` と 32 bit ターゲット `i686-unknown-linux-gnu` を入れます。

```sh
NIGHTLY=nightly-2026-10-30
rustup toolchain install "$NIGHTLY" --profile minimal --component rust-src,miri
rustup target add i686-unknown-linux-gnu --toolchain "$NIGHTLY"

# FFI 境界（Tree Borrows + Strict Provenance + Symbolic Alignment + Isolation）
MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-strict-provenance -Zmiri-symbolic-alignment-check" \
  cargo "+$NIGHTLY" miri test -p zumen-abi --lib ffi::tests --locked

# 並列 cancel / busy close のデータ競合検査（複数シードのプリエンプション）
MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-strict-provenance -Zmiri-many-seeds=0..8 -Zmiri-preemption-rate=0.1" \
  cargo "+$NIGHTLY" miri test -p zumen-abi --lib ffi::tests::concurrent_cancel_and_busy_close_keep_session_sound --locked

# 純 Rust コア（64 bit と 32 bit クロス検証）
MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-strict-provenance -Zmiri-symbolic-alignment-check" \
  cargo "+$NIGHTLY" miri test -p zumen-base --lib --locked
MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-strict-provenance -Zmiri-symbolic-alignment-check" \
  cargo "+$NIGHTLY" miri test --target i686-unknown-linux-gnu -p zumen-live --lib --locked -- dirty::tests handle::tests cow::tests
```

### 2. Kani

バージョンを固定した `kani-verifier` を入れます。

```sh
cargo install --locked kani-verifier --version 0.68.0
cargo kani setup

cargo kani -p zumen-base --output-format terse
cargo kani -Z function-contracts -Z stubbing -p zumen-geom2d --output-format terse
cargo kani -p zumen-live --output-format terse
cargo kani -p zumen-building --features measure --output-format terse
cargo kani -p zumen-zip --output-format terse
cargo kani -p zumen-las --output-format terse
cargo kani -p zumen-acad --output-format terse
cargo kani -p zumen-tiff --output-format terse
cargo kani -p zumen-jww --output-format terse
cargo kani -p zumen-crs --output-format terse
```

### 3. Quint・Apalache・`quint-connect` MBT

Node.js 24 以降と Quint CLI を入れます。`quint verify`（Apalache による記号モデル検査）を動かす場合は Java 17 以降も必要です。

```sh
npm install -g @informalsystems/quint@0.34.0

# 型検査・単体テスト・ランダムシミュレーション
for spec in \
  specs/live_ipc.qnt \
  specs/live_txn.qnt \
  specs/resident_replay.qnt \
  specs/l1_transact.qnt \
  specs/jww_index_edit.qnt \
  specs/acad_edit.qnt \
  specs/ifc_graph_edit.qnt \
  specs/sxf_refs_edit.qnt; do
  quint typecheck "$spec"
  quint test "$spec"
  quint run --max-samples=2000 --max-steps=40 --invariant=inv_all "$spec"
done

# Apalache による記号モデル検査（_apalache-out を一時ディレクトリへ逃がす）
tmp_apalache="${TMPDIR:-/tmp}/zumen-apalache"
mkdir -p "$tmp_apalache"
root="$PWD"
(cd "$tmp_apalache" && quint verify --max-steps=6 --invariant=inv_all "$root/specs/live_ipc.qnt")
(cd "$tmp_apalache" && quint verify --max-steps=4 --invariant=inv_all "$root/specs/live_txn.qnt")
(cd "$tmp_apalache" && quint verify --max-steps=6 --invariant=inv_all "$root/specs/resident_replay.qnt")
(cd "$tmp_apalache" && quint verify --max-steps=5 --invariant=inv_all "$root/specs/l1_transact.qnt")
(cd "$tmp_apalache" && quint verify --max-steps=4 --invariant=inv_all "$root/specs/jww_index_edit.qnt")
(cd "$tmp_apalache" && quint verify --max-steps=4 --invariant=inv_all "$root/specs/acad_edit.qnt")
(cd "$tmp_apalache" && quint verify --max-steps=4 --invariant=inv_all "$root/specs/ifc_graph_edit.qnt")
(cd "$tmp_apalache" && quint verify --max-steps=4 --invariant=inv_all "$root/specs/sxf_refs_edit.qnt")

# 実装へのリプレイ MBT（zumen live --stdio 用の CLI を先にビルドする）
cargo build --locked -p zumen-cli
ZUMEN_BIN="$PWD/target/debug/zumen" cargo test --manifest-path specs/mbt/Cargo.toml
```

失敗したトレースを再現するときは、出力に表示されたシードを `QUINT_SEED=...` に渡して再実行してください。

## CI での実行

[`.github/workflows/verify.yml`](../.github/workflows/verify.yml) で毎週定期実行し、対象の crate・CLI・`specs/`・ワークフロー本体を変えた PR でも実行します。Kani ジョブは crate ごとの matrix で並列実行し、権限は `contents: read` のみに限ります。
