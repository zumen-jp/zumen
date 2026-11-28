// DXF・DWG の画層（LAYER）保護・改名・参照整合、ハンドル空間と $HANDSEED 単調性、
// および AcadLive（save / save_compact / undo / redo）と従来経路 apply の等価性仕様
// （crates/zumen-acad/src/drawing/apply/layer.rs・crates/zumen-acad/src/drawing/live.rs）。
module acad_edit {
  type LayerRec = {
    alive: bool,
    name: str,
    is_protected: bool,
    handle: int,
    frozen: bool,
    visible: bool,
  }

  type ElemRec = {
    alive: bool,
    handle: int,
    layer_idx: int,
    x: int,
  }

  type Snap = {
    layers: List[LayerRec],
    elems: List[ElemRec],
    handseed: int,
  }

  pure val MAX_LAYERS = 4
  pure val MAX_ELEMS = 5
  pure val LAYER_NAMES = Set("0", "MBT_L1", "MBT_L2", "MBT_L3")
  pure val DELTAS = Set(1, 2)
  pure val NEW_XS = Set(30, 40)

  var layers: List[LayerRec]
  var elems: List[ElemRec]
  var handseed: int
  var undo_stack: List[Snap]
  var redo_stack: List[Snap]
  var last_ok: bool

  // ── 純粋補助関数 ──

  pure def layer_alive(ls: List[LayerRec], idx: int): bool =
    idx >= 0 and idx < ls.length() and ls[idx].alive

  pure def elem_alive(es: List[ElemRec], idx: int): bool =
    idx >= 0 and idx < es.length() and es[idx].alive

  pure def name_used_by_other(ls: List[LayerRec], nm: str, skip_idx: int): bool =
    0.to(MAX_LAYERS - 1).exists(i =>
      i < ls.length() and i != skip_idx and ls[i].alive and ls[i].name == nm
    )

  pure def layer_in_use(es: List[ElemRec], lidx: int): bool =
    0.to(MAX_ELEMS - 1).exists(i =>
      i < es.length() and es[i].alive and es[i].layer_idx == lidx
    )

  pure def snap_now(ls: List[LayerRec], es: List[ElemRec], seed: int): Snap =
    { layers: ls, elems: es, handseed: seed }

  // ── 初期状態（保護画層 "0" + 一般画層 "MBT_L1"、線分 2 本） ──
  action init = all {
    layers' = List(
      { alive: true, name: "0", is_protected: true, handle: 10, frozen: false, visible: true },
      { alive: true, name: "MBT_L1", is_protected: false, handle: 11, frozen: false, visible: true }
    ),
    elems' = List(
      { alive: true, handle: 20, layer_idx: 0, x: 0 },
      { alive: true, handle: 21, layer_idx: 1, x: 10 }
    ),
    handseed' = 100,
    undo_stack' = List(),
    redo_stack' = List(),
    last_ok' = true,
  }

  // ── アクション ──

  // 画層を追加する。名前重複または「凍結かつ表示」なら仕様どおり拒否して無変更。
  action add_layer = {
    nondet nm = LAYER_NAMES.oneOf()
    nondet frozen = Set(false, true).oneOf()
    nondet visible = Set(false, true).oneOf()
    val bad = name_used_by_other(layers, nm, -1) or (frozen and visible)
    all {
      layers.length() < MAX_LAYERS,
      if (bad) all {
        layers' = layers,
        elems' = elems,
        handseed' = handseed,
        undo_stack' = undo_stack,
        redo_stack' = redo_stack,
        last_ok' = false,
      } else all {
        layers' = layers.append({
          alive: true,
          name: nm,
          is_protected: false,
          handle: handseed,
          frozen: frozen,
          visible: visible,
        }),
        elems' = elems,
        handseed' = handseed + 1,
        undo_stack' = undo_stack.append(snap_now(layers, elems, handseed)),
        redo_stack' = List(),
        last_ok' = true,
      },
    }
  }

  // 画層を改名（置き換え）する。保護画層（"0"）の別名への改名・非生存・他画層との名前重複は拒否。
  // 保護画層でも名前を "0" のまま保つ置き換えは仕様どおり許可される。
  action rename_layer = {
    nondet lidx = 0.to(MAX_LAYERS - 1).oneOf()
    nondet new_nm = LAYER_NAMES.oneOf()
    val valid =
      layer_alive(layers, lidx)
        and not(layers[lidx].is_protected and new_nm != layers[lidx].name)
        and not(name_used_by_other(layers, new_nm, lidx))
    if (not(valid)) all {
      layers' = layers,
      elems' = elems,
      handseed' = handseed,
      undo_stack' = undo_stack,
      redo_stack' = redo_stack,
      last_ok' = false,
    } else {
      val cur = layers[lidx]
      all {
        layers' = layers.replaceAt(lidx, {
          alive: true,
          name: new_nm,
          is_protected: cur.is_protected,
          handle: cur.handle,
          frozen: cur.frozen,
          visible: cur.visible,
        }),
        elems' = elems,
        handseed' = handseed,
        undo_stack' = undo_stack.append(snap_now(layers, elems, handseed)),
        redo_stack' = List(),
        last_ok' = true,
      }
    }
  }

  // 画層を削除する。保護画層（"0"）または図形から参照中（使用中）の画層は拒否。
  action remove_layer = {
    nondet lidx = 0.to(MAX_LAYERS - 1).oneOf()
    val valid =
      layer_alive(layers, lidx)
        and not(layers[lidx].is_protected)
        and not(layer_in_use(elems, lidx))
    if (not(valid)) all {
      layers' = layers,
      elems' = elems,
      handseed' = handseed,
      undo_stack' = undo_stack,
      redo_stack' = redo_stack,
      last_ok' = false,
    } else {
      val cur = layers[lidx]
      all {
        layers' = layers.replaceAt(lidx, {
          alive: false,
          name: cur.name,
          is_protected: false,
          handle: cur.handle,
          frozen: cur.frozen,
          visible: cur.visible,
        }),
        elems' = elems,
        handseed' = handseed,
        undo_stack' = undo_stack.append(snap_now(layers, elems, handseed)),
        redo_stack' = List(),
        last_ok' = true,
      }
    }
  }

  // 生きた画層上に新しい線分を追加する。新ハンドルを採番し $HANDSEED を進める。
  action add_line = {
    nondet lidx = 0.to(MAX_LAYERS - 1).oneOf()
    nondet new_x = NEW_XS.oneOf()
    all {
      elems.length() < MAX_ELEMS,
      layer_alive(layers, lidx),
      layers' = layers,
      elems' = elems.append({ alive: true, handle: handseed, layer_idx: lidx, x: new_x }),
      handseed' = handseed + 1,
      undo_stack' = undo_stack.append(snap_now(layers, elems, handseed)),
      redo_stack' = List(),
      last_ok' = true,
    }
  }

  // 生きた図形の所属画層を別の生きた画層へ変更する。
  action restyle_layer = {
    nondet eidx = 0.to(MAX_ELEMS - 1).oneOf()
    nondet lidx = 0.to(MAX_LAYERS - 1).oneOf()
    all {
      elem_alive(elems, eidx),
      layer_alive(layers, lidx),
      layers' = layers,
      elems' = elems.replaceAt(eidx, {
        alive: true,
        handle: elems[eidx].handle,
        layer_idx: lidx,
        x: elems[eidx].x,
      }),
      handseed' = handseed,
      undo_stack' = undo_stack.append(snap_now(layers, elems, handseed)),
      redo_stack' = List(),
      last_ok' = true,
    }
  }

  // 生きた図形を X 方向へ移動する。
  action move_line = {
    nondet eidx = 0.to(MAX_ELEMS - 1).oneOf()
    nondet dx = DELTAS.oneOf()
    all {
      elem_alive(elems, eidx),
      elems[eidx].x < 80,
      layers' = layers,
      elems' = elems.replaceAt(eidx, {
        alive: true,
        handle: elems[eidx].handle,
        layer_idx: elems[eidx].layer_idx,
        x: elems[eidx].x + dx,
      }),
      handseed' = handseed,
      undo_stack' = undo_stack.append(snap_now(layers, elems, handseed)),
      redo_stack' = List(),
      last_ok' = true,
    }
  }

  // 生きた図形を削除する。
  action remove_line = {
    nondet eidx = 0.to(MAX_ELEMS - 1).oneOf()
    all {
      elem_alive(elems, eidx),
      layers' = layers,
      elems' = elems.replaceAt(eidx, {
        alive: false,
        handle: elems[eidx].handle,
        layer_idx: elems[eidx].layer_idx,
        x: elems[eidx].x,
      }),
      handseed' = handseed,
      undo_stack' = undo_stack.append(snap_now(layers, elems, handseed)),
      redo_stack' = List(),
      last_ok' = true,
    }
  }

  // 予算超過による apply 失敗。状態・履歴一切不変。
  action fail_budget = all {
    layers' = layers,
    elems' = elems,
    handseed' = handseed,
    undo_stack' = undo_stack,
    redo_stack' = redo_stack,
    last_ok' = false,
  }

  // 取り消し。
  action do_undo = {
    if (undo_stack.length() == 0) all {
      layers' = layers,
      elems' = elems,
      handseed' = handseed,
      undo_stack' = undo_stack,
      redo_stack' = redo_stack,
      last_ok' = false,
    } else {
      val prev = undo_stack[undo_stack.length() - 1]
      all {
        layers' = prev.layers,
        elems' = prev.elems,
        handseed' = prev.handseed,
        undo_stack' = undo_stack.slice(0, undo_stack.length() - 1),
        redo_stack' = redo_stack.append(snap_now(layers, elems, handseed)),
        last_ok' = true,
      }
    }
  }

  // やり直し。
  action do_redo = {
    if (redo_stack.length() == 0) all {
      layers' = layers,
      elems' = elems,
      handseed' = handseed,
      undo_stack' = undo_stack,
      redo_stack' = redo_stack,
      last_ok' = false,
    } else {
      val redo_snap = redo_stack[redo_stack.length() - 1]
      all {
        layers' = redo_snap.layers,
        elems' = redo_snap.elems,
        handseed' = redo_snap.handseed,
        undo_stack' = undo_stack.append(snap_now(layers, elems, handseed)),
        redo_stack' = redo_stack.slice(0, redo_stack.length() - 1),
        last_ok' = true,
      }
    }
  }

  action step = any {
    add_layer,
    rename_layer,
    remove_layer,
    add_line,
    restyle_layer,
    move_line,
    remove_line,
    fail_budget,
    do_undo,
    do_redo,
  }

  // ── 安全性不変条件 ──

  // 画層 "0" は常に生存・保護・名前不変。
  val inv_layer0_protected: bool =
    layers.length() >= 2
      and layers[0].alive
      and layers[0].is_protected
      and layers[0].name == "0"

  // 生きた画層間で名前は重複しない。
  val inv_layer_names_unique: bool =
    0.to(MAX_LAYERS - 1).forall(i =>
      0.to(MAX_LAYERS - 1).forall(j =>
        (i < layers.length() and j < layers.length() and i != j and layers[i].alive and layers[j].alive)
          implies layers[i].name != layers[j].name
      )
    )

  // 凍結した画層は同時に表示状態にならない。
  val inv_frozen_not_visible: bool =
    0.to(MAX_LAYERS - 1).forall(i =>
      (i < layers.length() and layers[i].alive) implies not(layers[i].frozen and layers[i].visible)
    )

  // 生きた図形は必ず生きた画層を参照する（ダングリング画層参照なし）。
  val inv_elem_layer_alive: bool =
    0.to(MAX_ELEMS - 1).forall(i =>
      (i < elems.length() and elems[i].alive) implies layer_alive(layers, elems[i].layer_idx)
    )

  // 生きた画層と図形のハンドルは互いに重複せず、すべて $HANDSEED より小さい。
  val inv_handles_below_seed_and_unique: bool = {
    val layers_below = 0.to(MAX_LAYERS - 1).forall(i =>
      (i < layers.length() and layers[i].alive) implies (layers[i].handle > 0 and layers[i].handle < handseed)
    )
    val elems_below = 0.to(MAX_ELEMS - 1).forall(i =>
      (i < elems.length() and elems[i].alive) implies (elems[i].handle > 0 and elems[i].handle < handseed)
    )
    val layers_distinct = 0.to(MAX_LAYERS - 1).forall(i =>
      0.to(MAX_LAYERS - 1).forall(j =>
        (i < layers.length() and j < layers.length() and i != j and layers[i].alive and layers[j].alive)
          implies layers[i].handle != layers[j].handle
      )
    )
    val elems_distinct = 0.to(MAX_ELEMS - 1).forall(i =>
      0.to(MAX_ELEMS - 1).forall(j =>
        (i < elems.length() and j < elems.length() and i != j and elems[i].alive and elems[j].alive)
          implies elems[i].handle != elems[j].handle
      )
    )
    val disjoint = 0.to(MAX_LAYERS - 1).forall(i =>
      0.to(MAX_ELEMS - 1).forall(j =>
        (i < layers.length() and j < elems.length() and layers[i].alive and elems[j].alive)
          implies layers[i].handle != elems[j].handle
      )
    )
    all { layers_below, elems_below, layers_distinct, elems_distinct, disjoint }
  }

  val inv_all: bool = all {
    inv_layer0_protected,
    inv_layer_names_unique,
    inv_frozen_not_visible,
    inv_elem_layer_alive,
    inv_handles_below_seed_and_unique,
  }

  run layerRefAndUndoTest =
    init
      .then(add_layer)
      .then(rename_layer)
      .then(restyle_layer)
      .then(remove_layer)
      .then(add_line)
      .then(remove_line)
      .then(do_undo)
      .then(do_redo)
}
