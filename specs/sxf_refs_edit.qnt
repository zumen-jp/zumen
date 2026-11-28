// SXF（SFC・P21）のレイヤ契約（visible == printable・非凍結・連番 ID・削除不可）、
// 用紙空間要素の参照整合・空間選択・番号採番、および SxfLive と従来経路 apply の等価性仕様
// （crates/zumen-sxf/src/drawing/apply/layers.rs・crates/zumen-sxf/src/drawing/live.rs）。
module sxf_refs_edit {
  type SxfLayer = {
    id_num: int,    // 1 始まり連番（LayerId(1), LayerId(2), ...）
    name: str,
    visible: bool,
    printable: bool,
  }

  type SxfElem = {
    alive: bool,
    layer_id: int,  // 1..=layers.length()
    x: int,
    color: int,     // SXF 既定義色番号 1..4
  }

  type Snap = {
    layers: List[SxfLayer],
    elems: List[SxfElem],
  }

  pure val MAX_LAYERS = 4
  pure val MAX_ELEMS = 5
  pure val LAYER_NAMES = Set("L1", "L2", "L3", "$$SXF_dummy_bad")
  pure val COLORS = Set(1, 2, 3, 4)
  pure val DELTAS = Set(1, 2)
  pure val NEW_XS = Set(30, 40)

  var layers: List[SxfLayer]
  var elems: List[SxfElem]
  var undo_stack: List[Snap]
  var redo_stack: List[Snap]
  var last_ok: bool

  // ── 純粋補助関数 ──

  pure def valid_layer_spec(nm: str, vis: bool, prt: bool, frozen: bool): bool =
    nm != "$$SXF_dummy_bad" and vis == prt and not(frozen)

  pure def elem_alive(es: List[SxfElem], idx: int): bool =
    idx >= 0 and idx < es.length() and es[idx].alive

  pure def alive_elem_count(es: List[SxfElem]): int =
    0.to(MAX_ELEMS - 1).fold(0, (acc, i) =>
      if (i < es.length() and es[i].alive) acc + 1 else acc
    )

  pure def snap_now(ls: List[SxfLayer], es: List[SxfElem]): Snap =
    { layers: ls, elems: es }

  // ── 初期状態（レイヤ 2 枚: id=1 "L1", id=2 "L2"、用紙上の線分 2 本） ──
  action init = all {
    layers' = List(
      { id_num: 1, name: "L1", visible: true, printable: true },
      { id_num: 2, name: "L2", visible: true, printable: true }
    ),
    elems' = List(
      { alive: true, layer_id: 1, x: 0, color: 1 },
      { alive: true, layer_id: 2, x: 10, color: 2 }
    ),
    undo_stack' = List(),
    redo_stack' = List(),
    last_ok' = true,
  }

  // ── アクション ──

  // レイヤを追加する。$$SXF_dummy 接頭辞・visible != printable・frozen は SXF 仕様上拒否され無変更。
  action add_layer = {
    nondet nm = LAYER_NAMES.oneOf()
    nondet vis = Set(false, true).oneOf()
    nondet prt = Set(false, true).oneOf()
    nondet frozen = Set(false, true).oneOf()
    val ok = valid_layer_spec(nm, vis, prt, frozen)
    all {
      layers.length() < MAX_LAYERS,
      if (not(ok)) all {
        layers' = layers,
        elems' = elems,
        undo_stack' = undo_stack,
        redo_stack' = redo_stack,
        last_ok' = false,
      } else all {
        layers' = layers.append({
          id_num: layers.length() + 1,
          name: nm,
          visible: vis,
          printable: prt,
        }),
        elems' = elems,
        undo_stack' = undo_stack.append(snap_now(layers, elems)),
        redo_stack' = List(),
        last_ok' = true,
      },
    }
  }

  // 既存レイヤを改名・表示状態変更する。SXF 制約違反は拒否され無変更。
  action replace_layer = {
    nondet lidx = 0.to(MAX_LAYERS - 1).oneOf()
    nondet nm = LAYER_NAMES.oneOf()
    nondet vis = Set(false, true).oneOf()
    nondet prt = Set(false, true).oneOf()
    nondet frozen = Set(false, true).oneOf()
    val ok = lidx < layers.length() and valid_layer_spec(nm, vis, prt, frozen)
    all {
      lidx < layers.length(),
      if (not(ok)) all {
        layers' = layers,
        elems' = elems,
        undo_stack' = undo_stack,
        redo_stack' = redo_stack,
        last_ok' = false,
      } else {
        val cur = layers[lidx]
        all {
          layers' = layers.replaceAt(lidx, {
            id_num: cur.id_num,
            name: nm,
            visible: vis,
            printable: prt,
          }),
          elems' = elems,
          undo_stack' = undo_stack.append(snap_now(layers, elems)),
          redo_stack' = List(),
          last_ok' = true,
        }
      },
    }
  }

  // SXF ではレイヤ削除（RemoveLayer）は未対応で必ず拒否され無変更。
  action fail_remove_layer = {
    nondet lidx = 0.to(MAX_LAYERS - 1).oneOf()
    all {
      lidx < layers.length(),
      layers' = layers,
      elems' = elems,
      undo_stack' = undo_stack,
      redo_stack' = redo_stack,
      last_ok' = false,
    }
  }

  // 用紙空間へ新しい線分を追加する。
  action add_line = {
    nondet lidx = 0.to(MAX_LAYERS - 1).oneOf()
    nondet new_x = NEW_XS.oneOf()
    nondet col = COLORS.oneOf()
    all {
      elems.length() < MAX_ELEMS,
      lidx < layers.length(),
      layers' = layers,
      elems' = elems.append({
        alive: true,
        layer_id: layers[lidx].id_num,
        x: new_x,
        color: col,
      }),
      undo_stack' = undo_stack.append(snap_now(layers, elems)),
      redo_stack' = List(),
      last_ok' = true,
    }
  }

  // 生きた線分の所属レイヤと既定義色番号を変更する。
  action restyle_line = {
    nondet eidx = 0.to(MAX_ELEMS - 1).oneOf()
    nondet lidx = 0.to(MAX_LAYERS - 1).oneOf()
    nondet col = COLORS.oneOf()
    all {
      elem_alive(elems, eidx),
      lidx < layers.length(),
      layers' = layers,
      elems' = elems.replaceAt(eidx, {
        alive: true,
        layer_id: layers[lidx].id_num,
        x: elems[eidx].x,
        color: col,
      }),
      undo_stack' = undo_stack.append(snap_now(layers, elems)),
      redo_stack' = List(),
      last_ok' = true,
    }
  }

  // 生きた線分を X 方向へ平行移動する。
  action move_line = {
    nondet eidx = 0.to(MAX_ELEMS - 1).oneOf()
    nondet dx = DELTAS.oneOf()
    all {
      elem_alive(elems, eidx),
      elems[eidx].x < 80,
      layers' = layers,
      elems' = elems.replaceAt(eidx, {
        alive: true,
        layer_id: elems[eidx].layer_id,
        x: elems[eidx].x + dx,
        color: elems[eidx].color,
      }),
      undo_stack' = undo_stack.append(snap_now(layers, elems)),
      redo_stack' = List(),
      last_ok' = true,
    }
  }

  // 生きた線分を削除する（P21 の DRAWING_SHEET_REVISION.items が SET [1:?] のため、用紙に最低 1 要素を残す）。
  action remove_line = {
    nondet eidx = 0.to(MAX_ELEMS - 1).oneOf()
    all {
      elem_alive(elems, eidx),
      alive_elem_count(elems) > 1,
      layers' = layers,
      elems' = elems.replaceAt(eidx, {
        alive: false,
        layer_id: elems[eidx].layer_id,
        x: elems[eidx].x,
        color: elems[eidx].color,
      }),
      undo_stack' = undo_stack.append(snap_now(layers, elems)),
      redo_stack' = List(),
      last_ok' = true,
    }
  }

  // 予算超過（work = 0）による apply 失敗。状態・履歴一切不変。
  action fail_budget = all {
    layers' = layers,
    elems' = elems,
    undo_stack' = undo_stack,
    redo_stack' = redo_stack,
    last_ok' = false,
  }

  // 取り消し。
  action do_undo = {
    if (undo_stack.length() == 0) all {
      layers' = layers,
      elems' = elems,
      undo_stack' = undo_stack,
      redo_stack' = redo_stack,
      last_ok' = false,
    } else {
      val prev = undo_stack[undo_stack.length() - 1]
      all {
        layers' = prev.layers,
        elems' = prev.elems,
        undo_stack' = undo_stack.slice(0, undo_stack.length() - 1),
        redo_stack' = redo_stack.append(snap_now(layers, elems)),
        last_ok' = true,
      }
    }
  }

  // やり直し。
  action do_redo = {
    if (redo_stack.length() == 0) all {
      layers' = layers,
      elems' = elems,
      undo_stack' = undo_stack,
      redo_stack' = redo_stack,
      last_ok' = false,
    } else {
      val redo_snap = redo_stack[redo_stack.length() - 1]
      all {
        layers' = redo_snap.layers,
        elems' = redo_snap.elems,
        undo_stack' = undo_stack.append(snap_now(layers, elems)),
        redo_stack' = redo_stack.slice(0, redo_stack.length() - 1),
        last_ok' = true,
      }
    }
  }

  action step = any {
    add_layer,
    replace_layer,
    fail_remove_layer,
    add_line,
    restyle_line,
    move_line,
    remove_line,
    fail_budget,
    do_undo,
    do_redo,
  }

  // ── 安全性不変条件 ──

  // 全レイヤは 1 始まりの連番 ID を持ち、visible == printable かつ予約名でない。
  val inv_layers_sxf_valid: bool =
    layers.length() >= 2
      and layers.length() <= MAX_LAYERS
      and 0.to(MAX_LAYERS - 1).forall(i =>
        i < layers.length() implies (
          layers[i].id_num == i + 1
            and layers[i].visible == layers[i].printable
            and layers[i].name != "$$SXF_dummy_bad"
        )
      )

  // 生きた要素が参照するレイヤ ID は必ず存在するレイヤ範囲内（1..=layers.length()）に収まる。
  val inv_elem_layer_ref_valid: bool =
    0.to(MAX_ELEMS - 1).forall(i =>
      (i < elems.length() and elems[i].alive) implies (
        elems[i].layer_id >= 1 and elems[i].layer_id <= layers.length()
      )
    )

  // 全要素の色番号は有効な既定義色ドメイン内にある。
  val inv_color_valid: bool =
    0.to(MAX_ELEMS - 1).forall(i => i < elems.length() implies COLORS.contains(elems[i].color))

  val inv_all: bool = all {
    inv_layers_sxf_valid,
    inv_elem_layer_ref_valid,
    inv_color_valid,
  }

  run sxfLayerAndUndoTest =
    init
      .then(add_layer)
      .then(replace_layer)
      .then(fail_remove_layer)
      .then(add_line)
      .then(restyle_line)
      .then(move_line)
      .then(remove_line)
      .then(do_undo)
      .then(do_redo)
}
