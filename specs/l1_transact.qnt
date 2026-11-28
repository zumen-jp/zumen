// L1 共通 API（l1_records / l1_record / l1_apply）と L2 常駐同期の 5 形式横断契約仕様（#942）。
//
// DXF（ASCII）・DWG・JWW・SXF（SFZ/SFC）・IFC（SPF）の 5 形式について、
// 文書/レコードハッシュの前提検査、同一トランザクション内の重複対象拒否、
// 不正入力・予算超過・中断での完全ロールバック、未知レコードおよび非対象レコードの原本バイト不変性、
// L2 常駐文書エンジンとの双方向同期と再読整合をモデル検査および MBT で検証する。
module l1_transact {
  type Slot = {
    alive: bool,
    val_num: int,
    rec_ver: int,
  }

  pure val MAX_SLOTS = 5
  pure val VALS = Set(10, 20, 30, 40)

  var doc_ver: int
  var slots: List[Slot]
  var live_active: bool
  var unknown_intact: bool
  var last_op: str       // "init" | "l1_replace" | "l1_insert" | "l1_remove" | "l1_batch" | "l1_fail" | "l2_sync" | "reopen"
  var last_ok: bool
  var last_code: str     // "ok" | "doc_stale" | "rec_stale" | "missing" | "dup_target" | "invalid" | "budget" | "cancelled"
  var last_shifted: bool

  // ── 純粋補助関数 ──

  pure def is_alive(ss: List[Slot], idx: int): bool =
    idx >= 0 and idx < ss.length() and ss[idx].alive

  // ── 初期状態（slot 0 は L2 接続済みの基準要素、slot 1 は削除可能な要素） ──
  action init = all {
    doc_ver' = 0,
    slots' = List(
      { alive: true, val_num: 10, rec_ver: 0 },
      { alive: true, val_num: 20, rec_ver: 0 }
    ),
    live_active' = false,
    unknown_intact' = true,
    last_op' = "init",
    last_ok' = true,
    last_code' = "ok",
    last_shifted' = false,
  }

  // ── アクション ──

  // 既存レコード 1 件を L1 で置換する。対象が生きていなければ範囲外参照（missing）で無変更。
  action l1_replace = {
    nondet idx = 0.to(MAX_SLOTS - 1).oneOf()
    nondet new_val = VALS.oneOf()
    if (is_alive(slots, idx)) {
      val cur = slots[idx]
      all {
        doc_ver < 24,
        doc_ver' = doc_ver + 1,
        slots' = slots.replaceAt(idx, { alive: true, val_num: new_val, rec_ver: cur.rec_ver + 1 }),
        live_active' = false,
        unknown_intact' = unknown_intact,
        last_op' = "l1_replace",
        last_ok' = true,
        last_code' = "ok",
        last_shifted' = false,
      }
    } else all {
      doc_ver' = doc_ver,
      slots' = slots,
      live_active' = live_active,
      unknown_intact' = unknown_intact,
      last_op' = "l1_fail",
      last_ok' = false,
      last_code' = "missing",
      last_shifted' = false,
    }
  }

  // 新規レコードを L1 で挿入する。records_shifted は必ず真、常駐キャッシュは再同期される。
  action l1_insert = {
    nondet new_val = VALS.oneOf()
    all {
      doc_ver < 24,
      slots.length() < MAX_SLOTS,
      doc_ver' = doc_ver + 1,
      slots' = slots.append({ alive: true, val_num: new_val, rec_ver: 0 }),
      live_active' = false,
      unknown_intact' = unknown_intact,
      last_op' = "l1_insert",
      last_ok' = true,
      last_code' = "ok",
      last_shifted' = true,
    }
  }

  // 基準要素（slot 0）以外の生存レコード 1 件を L1 で削除する。
  action l1_remove = {
    nondet idx = 1.to(MAX_SLOTS - 1).oneOf()
    all {
      doc_ver < 24,
      is_alive(slots, idx),
      doc_ver' = doc_ver + 1,
      slots' = slots.replaceAt(idx, { alive: false, val_num: slots[idx].val_num, rec_ver: slots[idx].rec_ver }),
      live_active' = false,
      unknown_intact' = unknown_intact,
      last_op' = "l1_remove",
      last_ok' = true,
      last_code' = "ok",
      last_shifted' = true,
    }
  }

  // 1 回の l1_apply で既存置換と新規挿入を同時に行う複合トランザクション。
  action l1_batch_replace_insert = {
    nondet idx = 0.to(MAX_SLOTS - 1).oneOf()
    nondet val1 = VALS.oneOf()
    nondet val2 = VALS.oneOf()
    all {
      doc_ver < 24,
      is_alive(slots, idx),
      slots.length() < MAX_SLOTS,
      doc_ver' = doc_ver + 1,
      slots' = slots
        .replaceAt(idx, { alive: true, val_num: val1, rec_ver: slots[idx].rec_ver + 1 })
        .append({ alive: true, val_num: val2, rec_ver: 0 }),
      live_active' = false,
      unknown_intact' = unknown_intact,
      last_op' = "l1_batch",
      last_ok' = true,
      last_code' = "ok",
      last_shifted' = true,
    }
  }

  // 古い文書ハッシュによる l1_apply。change.document.stale で拒否され文書は一切変わらない。
  action l1_fail_stale_doc = all {
    doc_ver' = doc_ver,
    slots' = slots,
    live_active' = live_active,
    unknown_intact' = unknown_intact,
    last_op' = "l1_fail",
    last_ok' = false,
    last_code' = "doc_stale",
    last_shifted' = false,
  }

  // 最新文書ハッシュ・古いレコードハッシュによる l1_apply。l1.record.stale で拒否され無変更。
  action l1_fail_stale_record = {
    nondet idx = 0.to(MAX_SLOTS - 1).oneOf()
    all {
      is_alive(slots, idx),
      doc_ver' = doc_ver,
      slots' = slots,
      live_active' = live_active,
      unknown_intact' = unknown_intact,
      last_op' = "l1_fail",
      last_ok' = false,
      last_code' = "rec_stale",
      last_shifted' = false,
    }
  }

  // 同一レコードを 1 トランザクション内で二重指定する。duplicate_target で拒否され無変更。
  action l1_fail_dup_target = {
    nondet idx = 0.to(MAX_SLOTS - 1).oneOf()
    all {
      is_alive(slots, idx),
      doc_ver' = doc_ver,
      slots' = slots,
      live_active' = live_active,
      unknown_intact' = unknown_intact,
      last_op' = "l1_fail",
      last_ok' = false,
      last_code' = "dup_target",
      last_shifted' = false,
    }
  }

  // 不正内容（0）・予算超過（1）・中断（2）の失敗。途中の変更を含め完全にロールバックする。
  action l1_fail_rollback = {
    nondet fail_mode = Set(0, 1, 2).oneOf()
    val code =
      if (fail_mode == 0) "invalid"
      else if (fail_mode == 1) "budget"
      else "cancelled"
    all {
      doc_ver' = doc_ver,
      slots' = slots,
      live_active' = live_active,
      unknown_intact' = unknown_intact,
      last_op' = "l1_fail",
      last_ok' = false,
      last_code' = code,
      last_shifted' = false,
    }
  }

  // L2（apply / building_apply）で基準要素（slot 0）を編集して常駐文書エンジンを起動する。
  // val_num は変えずにスタイル/説明だけを更新し、直後の l1_records ハッシュと整合する。
  action l2_edit_sync = all {
    doc_ver < 24,
    doc_ver' = doc_ver + 1,
    slots' = slots.replaceAt(0, { alive: true, val_num: slots[0].val_num, rec_ver: slots[0].rec_ver + 1 }),
    live_active' = true,
    unknown_intact' = unknown_intact,
    last_op' = "l2_sync",
    last_ok' = true,
    last_code' = "ok",
    last_shifted' = false,
  }

  // 書き戻し済みバイト列を新規セッションで開き直し、全状態と未知バイトの保存性を確かめる。
  action reopen_verify = all {
    doc_ver' = doc_ver,
    slots' = slots,
    live_active' = false,
    unknown_intact' = unknown_intact,
    last_op' = "reopen",
    last_ok' = true,
    last_code' = "ok",
    last_shifted' = false,
  }

  action step = any {
    l1_replace,
    l1_insert,
    l1_remove,
    l1_batch_replace_insert,
    l1_fail_stale_doc,
    l1_fail_stale_record,
    l1_fail_dup_target,
    l1_fail_rollback,
    l2_edit_sync,
    reopen_verify,
  }

  // ── 安全性不変条件 ──

  // 未知レコード・非対象原本バイトはいかなる操作列でも 1 バイトも変わらない。
  val inv_unknown_intact: bool = unknown_intact

  // 基準要素は常に生存し、スロット数は上限内に収まる。
  val inv_slots_valid: bool =
    slots.length() >= 2 and slots.length() <= MAX_SLOTS and slots[0].alive

  // 文書版と各レコード版は非負である。
  val inv_versions_nonneg: bool =
    doc_ver >= 0 and 0.to(MAX_SLOTS - 1).forall(i => i < slots.length() implies slots[i].rec_ver >= 0)

  // 成否とエラーコードは 1 対 1 に対応する。
  val inv_ok_code: bool =
    last_ok == (last_code == "ok")

  // records_shifted が真になるのは成功した挿入・削除・複合バッチのみ。
  val inv_shifted_exact: bool =
    last_shifted == (last_ok and (last_op == "l1_insert" or last_op == "l1_remove" or last_op == "l1_batch"))

  // 成功した L1 変更の直後は常駐キャッシュが破棄・再同期されている。
  val inv_live_synced_after_l1: bool =
    (last_ok and (last_op == "l1_replace" or last_op == "l1_insert" or last_op == "l1_remove" or last_op == "l1_batch"))
      implies not(live_active)

  val inv_all: bool = all {
    inv_unknown_intact,
    inv_slots_valid,
    inv_versions_nonneg,
    inv_ok_code,
    inv_shifted_exact,
    inv_live_synced_after_l1,
  }

  run basicL1LifecycleTest =
    init
      .then(l2_edit_sync)
      .then(l1_replace)
      .then(l1_fail_stale_doc)
      .then(l1_fail_dup_target)
      .then(l1_fail_rollback)
      .then(l1_batch_replace_insert)
      .then(reopen_verify)
      .then(l1_remove)
}
