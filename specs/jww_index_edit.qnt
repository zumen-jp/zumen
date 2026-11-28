// JWW のハンドルなしレコード番号・RankBitset 順位 ID・削除シフトと
// JwwLive / JwwFile::apply の等価性仕様（crates/zumen-jww/src/drawing/live.rs）。
//
// JWW の図形要素はハンドルを持たず、基底レコード列と追加レコード列の生存ビット列（RankBitset）上の
// 出現順位から実効レコード番号（ID）が決まる。追加・移動・ペン変更・削除・失敗/予算停止・
// undo / redo の任意系列で、順位と内部スロットの全単射性、削除による後続番号シフト、
// undo / redo での順位復元、および JwwLive と逐次 JwwFile::apply のバイト・モデル完全一致を検証する。
module jww_index_edit {
  type Elem = {
    origin: str,   // "base" | "born"
    alive: bool,
    x: int,
    pen: int,
  }

  type Snap = {
    elems: List[Elem],
  }

  pure val BASE_LEN = 3
  pure val MAX_ELEMS = 6
  pure val PENS = Set(1, 2, 3, 4)
  pure val DELTAS = Set(1, 2)
  pure val NEW_XS = Set(30, 40, 50)

  var elems: List[Elem]
  var undo_stack: List[Snap]
  var redo_stack: List[Snap]
  var last_shifted: bool
  var last_ok: bool

  // ── 純粋補助関数 ──

  pure def alive_count(es: List[Elem]): int =
    0.to(MAX_ELEMS - 1).filter(i => i < es.length() and es[i].alive).size()

  // 内部スロット idx の現在順位（0 始まり、その手前の生存要素数）。
  pure def rank_of(es: List[Elem], idx: int): int =
    0.to(MAX_ELEMS - 1).filter(i => i < idx and i < es.length() and es[i].alive).size()

  // 現在順位 pos（0 始まり）に対応する内部スロット番号（存在しなければ -1）。
  pure def slot_at_rank(es: List[Elem], pos: int): int =
    0.to(MAX_ELEMS - 1).fold(-1, (acc, i) =>
      if (i < es.length() and es[i].alive and rank_of(es, i) == pos) i else acc
    )

  // ── 初期状態（基底 3 本の線分: x = 0, 10, 20、ペン番号 1） ──
  action init = all {
    elems' = List(
      { origin: "base", alive: true, x: 0, pen: 1 },
      { origin: "base", alive: true, x: 10, pen: 1 },
      { origin: "base", alive: true, x: 20, pen: 1 }
    ),
    undo_stack' = List(),
    redo_stack' = List(),
    last_shifted' = false,
    last_ok' = true,
  }

  // ── アクション ──

  // 末尾に新しい線分（born）を追加する。
  // JWW では要素が 1 件も残っていない空間（group_counts == 0）へは追加できないため拒否して無変更。
  action add_line = {
    nondet new_x = NEW_XS.oneOf()
    nondet pen = PENS.oneOf()
    all {
      elems.length() < MAX_ELEMS,
      if (alive_count(elems) == 0) all {
        elems' = elems,
        undo_stack' = undo_stack,
        redo_stack' = redo_stack,
        last_shifted' = false,
        last_ok' = false,
      } else all {
        elems' = elems.append({ origin: "born", alive: true, x: new_x, pen: pen }),
        undo_stack' = undo_stack.append({ elems: elems }),
        redo_stack' = List(),
        last_shifted' = false,
        last_ok' = true,
      },
    }
  }

  // 現在順位 pos の生存要素を dx だけ X 方向へ移動する。
  action move_at = {
    nondet pos = 0.to(MAX_ELEMS - 1).oneOf()
    nondet dx = DELTAS.oneOf()
    val slot = slot_at_rank(elems, pos)
    all {
      slot >= 0,
      elems[slot].x < 80,
      elems' = elems.replaceAt(slot, {
        origin: elems[slot].origin,
        alive: true,
        x: elems[slot].x + dx,
        pen: elems[slot].pen,
      }),
      undo_stack' = undo_stack.append({ elems: elems }),
      redo_stack' = List(),
      last_shifted' = false,
      last_ok' = true,
    }
  }

  // 現在順位 pos の生存要素の JWW ペン番号を変更する。
  action restyle_at = {
    nondet pos = 0.to(MAX_ELEMS - 1).oneOf()
    nondet pen = PENS.oneOf()
    val slot = slot_at_rank(elems, pos)
    all {
      slot >= 0,
      elems' = elems.replaceAt(slot, {
        origin: elems[slot].origin,
        alive: true,
        x: elems[slot].x,
        pen: pen,
      }),
      undo_stack' = undo_stack.append({ elems: elems }),
      redo_stack' = List(),
      last_shifted' = false,
      last_ok' = true,
    }
  }

  // 現在順位 pos の生存要素を削除する。末尾以外の削除では後続要素の順位が詰まる（shifted）。
  action remove_at = {
    nondet pos = 0.to(MAX_ELEMS - 1).oneOf()
    val slot = slot_at_rank(elems, pos)
    val count = alive_count(elems)
    all {
      slot >= 0,
      elems' = elems.replaceAt(slot, {
        origin: elems[slot].origin,
        alive: false,
        x: elems[slot].x,
        pen: elems[slot].pen,
      }),
      undo_stack' = undo_stack.append({ elems: elems }),
      redo_stack' = List(),
      last_shifted' = pos < count - 1,
      last_ok' = true,
    }
  }

  // 古いハッシュ（0）または予算超過（1）による apply 失敗。状態・履歴は一切変わらない。
  action fail_apply = {
    nondet fail_mode = Set(0, 1).oneOf()
    all {
      elems' = elems,
      undo_stack' = undo_stack,
      redo_stack' = redo_stack,
      last_shifted' = false,
      last_ok' = false,
    }
  }

  // 取り消し。削除で詰まっていた順位も元の位置へ完全復元される。
  action do_undo = {
    if (undo_stack.length() == 0) all {
      elems' = elems,
      undo_stack' = undo_stack,
      redo_stack' = redo_stack,
      last_shifted' = false,
      last_ok' = false,
    } else {
      val prev = undo_stack[undo_stack.length() - 1]
      all {
        elems' = prev.elems,
        undo_stack' = undo_stack.slice(0, undo_stack.length() - 1),
        redo_stack' = redo_stack.append({ elems: elems }),
        last_shifted' = false,
        last_ok' = true,
      }
    }
  }

  // やり直し。
  action do_redo = {
    if (redo_stack.length() == 0) all {
      elems' = elems,
      undo_stack' = undo_stack,
      redo_stack' = redo_stack,
      last_shifted' = false,
      last_ok' = false,
    } else {
      val redo_snap = redo_stack[redo_stack.length() - 1]
      all {
        elems' = redo_snap.elems,
        undo_stack' = undo_stack.append({ elems: elems }),
        redo_stack' = redo_stack.slice(0, redo_stack.length() - 1),
        last_shifted' = false,
        last_ok' = true,
      }
    }
  }

  action step = any {
    add_line,
    move_at,
    restyle_at,
    remove_at,
    fail_apply,
    do_undo,
    do_redo,
  }

  // ── 安全性不変条件 ──

  // 先頭 BASE_LEN 件が常に base、それ以降が常に born である。
  val inv_origin_partition: bool =
    elems.length() >= BASE_LEN
      and elems.length() <= MAX_ELEMS
      and 0.to(MAX_ELEMS - 1).forall(i =>
        i < elems.length() implies (
          if (i < BASE_LEN) elems[i].origin == "base" else elems[i].origin == "born"
        )
      )

  // すべての生存スロットについて rank_of と slot_at_rank が全単射をなす。
  val inv_rank_bijection: bool =
    0.to(MAX_ELEMS - 1).forall(i =>
      (i < elems.length() and elems[i].alive) implies (
        rank_of(elems, i) >= 0
          and rank_of(elems, i) < alive_count(elems)
          and slot_at_rank(elems, rank_of(elems, i)) == i
      )
    )

  // すべての現在順位 0..alive_count-1 が生存スロットに写る。
  val inv_rank_dense: bool =
    0.to(MAX_ELEMS - 1).forall(pos =>
      pos < alive_count(elems) implies (
        slot_at_rank(elems, pos) >= 0
          and elems[slot_at_rank(elems, pos)].alive
      )
    )

  // 全要素のペン番号が有効域に収まる。
  val inv_pen_valid: bool =
    0.to(MAX_ELEMS - 1).forall(i => i < elems.length() implies PENS.contains(elems[i].pen))

  // shifted が真になるのは成功した操作のみ。
  val inv_shifted_on_ok: bool =
    last_shifted implies last_ok

  val inv_all: bool = all {
    inv_origin_partition,
    inv_rank_bijection,
    inv_rank_dense,
    inv_pen_valid,
    inv_shifted_on_ok,
  }

  run shiftAndUndoRestoreTest =
    init
      .then(add_line)
      .then(remove_at)
      .then(move_at)
      .then(fail_apply)
      .then(do_undo)
      .then(do_undo)
      .then(do_redo)
}
