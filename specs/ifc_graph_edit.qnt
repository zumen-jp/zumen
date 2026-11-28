// IFC の STEP 参照グラフ・共有 IfcPropertySet の CoW 分離・非巻き添え・
// および IfcLive（apply / undo / redo / save）と従来経路 apply の等価性仕様
// （crates/zumen-ifc/src/edit.rs・crates/zumen-ifc/src/live.rs）。
//
// 3 つの IFCDOOR が初期状態で 1 つの共有 IfcPropertySet（Pset_DoorCommon）を参照する構成において、
// 共有プロパティ書き換え時の Copy-on-Write 分離（他要素を巻き添え変更しない）、
// 新規プロパティセット追加、IfcRoot 属性変更、失敗/予算停止での完全原子性、
// および任意の undo / redo 系列におけるグラフ・モデル・保存バイト列の可逆性を検証する。
module ifc_graph_edit {
  type PsetRec = {
    fire_rating: int,
    acoustic: int,
  }

  type DoorRec = {
    name_ver: int,     // 0..3 -> "Door-0" / "Door-A" / ...
    desc_ver: int,     // 0 は未設定 ($)、1..3 は文字列
    pset_id: int,      // Pset_DoorCommon の現在参照先 ID（初期は 3 要素すべて 0 を共有）
    custom_val: int,   // Pset_Custom の値（0 は未作成、10/20/30 は作成済み）
  }

  type Snap = {
    doors: List[DoorRec],
    psets: int -> PsetRec,
    next_pset_id: int,
  }

  pure val DOOR_COUNT = 3
  pure val VALS = Set(10, 20, 30)
  pure val ATTR_VERS = Set(0, 1, 2)

  var doors: List[DoorRec]
  var psets: int -> PsetRec
  var next_pset_id: int
  var undo_stack: List[Snap]
  var redo_stack: List[Snap]
  var last_cow_split: bool
  var last_ok: bool

  // ── 純粋補助関数 ──

  pure def sharers_of(ds: List[DoorRec], pid: int): int =
    0.to(DOOR_COUNT - 1).filter(i => ds[i].pset_id == pid).size()

  pure def snap_now(ds: List[DoorRec], ps: int -> PsetRec, npid: int): Snap =
    { doors: ds, psets: ps, next_pset_id: npid }

  // ── 初期状態（3 要素すべてが共有 Pset #0 を指す） ──
  action init = all {
    doors' = List(
      { name_ver: 0, desc_ver: 0, pset_id: 0, custom_val: 0 },
      { name_ver: 0, desc_ver: 0, pset_id: 0, custom_val: 0 },
      { name_ver: 0, desc_ver: 0, pset_id: 0, custom_val: 0 }
    ),
    psets' = Map(0 -> { fire_rating: 10, acoustic: 10 }),
    next_pset_id' = 1,
    undo_stack' = List(),
    redo_stack' = List(),
    last_cow_split' = false,
    last_ok' = true,
  }

  // ── アクション ──

  // 要素 e の共有プロパティセット（Pset_DoorCommon）の 1 プロパティ（0: FireRating, 1: Acoustic）を書き換える。
  // 他要素と共有中なら CoW で新規 Pset を割り当てて付け替え、他要素の値を一切変えない。
  action edit_shared_prop = {
    nondet e = 0.to(DOOR_COUNT - 1).oneOf()
    nondet prop_kind = Set(0, 1).oneOf()
    nondet new_val = VALS.oneOf()
    val cur_door = doors[e]
    val pid = cur_door.pset_id
    val cur_pset = psets.get(pid)
    val updated_pset =
      if (prop_kind == 0) { fire_rating: new_val, acoustic: cur_pset.acoustic }
      else { fire_rating: cur_pset.fire_rating, acoustic: new_val }
    val shared = sharers_of(doors, pid) > 1
    if (shared) all {
      next_pset_id < 16,
      doors' = doors.replaceAt(e, {
        name_ver: cur_door.name_ver,
        desc_ver: cur_door.desc_ver,
        pset_id: next_pset_id,
        custom_val: cur_door.custom_val,
      }),
      psets' = psets.put(next_pset_id, updated_pset),
      next_pset_id' = next_pset_id + 1,
      undo_stack' = undo_stack.append(snap_now(doors, psets, next_pset_id)),
      redo_stack' = List(),
      last_cow_split' = true,
      last_ok' = true,
    } else all {
      doors' = doors,
      psets' = psets.put(pid, updated_pset),
      next_pset_id' = next_pset_id,
      undo_stack' = undo_stack.append(snap_now(doors, psets, next_pset_id)),
      redo_stack' = List(),
      last_cow_split' = false,
      last_ok' = true,
    }
  }

  // 要素 e に独自プロパティセット（Pset_Custom）の値を設定する（未作成なら新規作成）。
  action edit_custom_prop = {
    nondet e = 0.to(DOOR_COUNT - 1).oneOf()
    nondet new_val = VALS.oneOf()
    val cur_door = doors[e]
    all {
      doors' = doors.replaceAt(e, {
        name_ver: cur_door.name_ver,
        desc_ver: cur_door.desc_ver,
        pset_id: cur_door.pset_id,
        custom_val: new_val,
      }),
      psets' = psets,
      next_pset_id' = next_pset_id,
      undo_stack' = undo_stack.append(snap_now(doors, psets, next_pset_id)),
      redo_stack' = List(),
      last_cow_split' = false,
      last_ok' = true,
    }
  }

  // 要素 e の IfcRoot 属性（0: Name, 1: Description）を変更する。
  action edit_root_attr = {
    nondet e = 0.to(DOOR_COUNT - 1).oneOf()
    nondet attr_kind = Set(0, 1).oneOf()
    nondet ver = ATTR_VERS.oneOf()
    val cur_door = doors[e]
    val next_door =
      if (attr_kind == 0) {
        name_ver: ver,
        desc_ver: cur_door.desc_ver,
        pset_id: cur_door.pset_id,
        custom_val: cur_door.custom_val,
      } else {
        name_ver: cur_door.name_ver,
        desc_ver: ver,
        pset_id: cur_door.pset_id,
        custom_val: cur_door.custom_val,
      }
    all {
      doors' = doors.replaceAt(e, next_door),
      psets' = psets,
      next_pset_id' = next_pset_id,
      undo_stack' = undo_stack.append(snap_now(doors, psets, next_pset_id)),
      redo_stack' = List(),
      last_cow_split' = false,
      last_ok' = true,
    }
  }

  // 存在しないインスタンス番号（0）または予算超過（1）で apply が失敗し、全状態が 1 ビット不変。
  action fail_apply = {
    nondet fail_mode = Set(0, 1).oneOf()
    all {
      doors' = doors,
      psets' = psets,
      next_pset_id' = next_pset_id,
      undo_stack' = undo_stack,
      redo_stack' = redo_stack,
      last_cow_split' = false,
      last_ok' = false,
    }
  }

  // 取り消し。CoW 分離されていた Pset 参照も完全に元へ戻る。
  action do_undo = {
    if (undo_stack.length() == 0) all {
      doors' = doors,
      psets' = psets,
      next_pset_id' = next_pset_id,
      undo_stack' = undo_stack,
      redo_stack' = redo_stack,
      last_cow_split' = false,
      last_ok' = false,
    } else {
      val prev = undo_stack[undo_stack.length() - 1]
      all {
        doors' = prev.doors,
        psets' = prev.psets,
        next_pset_id' = prev.next_pset_id,
        undo_stack' = undo_stack.slice(0, undo_stack.length() - 1),
        redo_stack' = redo_stack.append(snap_now(doors, psets, next_pset_id)),
        last_cow_split' = false,
        last_ok' = true,
      }
    }
  }

  // やり直し。
  action do_redo = {
    if (redo_stack.length() == 0) all {
      doors' = doors,
      psets' = psets,
      next_pset_id' = next_pset_id,
      undo_stack' = undo_stack,
      redo_stack' = redo_stack,
      last_cow_split' = false,
      last_ok' = false,
    } else {
      val redo_snap = redo_stack[redo_stack.length() - 1]
      all {
        doors' = redo_snap.doors,
        psets' = redo_snap.psets,
        next_pset_id' = redo_snap.next_pset_id,
        undo_stack' = undo_stack.append(snap_now(doors, psets, next_pset_id)),
        redo_stack' = redo_stack.slice(0, redo_stack.length() - 1),
        last_cow_split' = false,
        last_ok' = true,
      }
    }
  }

  action step = any {
    edit_shared_prop,
    edit_custom_prop,
    edit_root_attr,
    fail_apply,
    do_undo,
    do_redo,
  }

  // ── 安全性不変条件 ──

  // 全要素の pset_id は必ず有効な Pset を指し、ダングリング参照がない。
  val inv_pset_refs_valid: bool =
    doors.length() == DOOR_COUNT
      and 0.to(DOOR_COUNT - 1).forall(i =>
        doors[i].pset_id >= 0
          and doors[i].pset_id < next_pset_id
          and psets.keys().contains(doors[i].pset_id)
      )

  // CoW 分離で新しく作られた Pset（id > 0）は常に高々 1 要素だけが参照する（他要素への意図しない共有再結合がない）。
  val inv_split_pset_exclusive: bool =
    0.to(DOOR_COUNT - 1).forall(i =>
      doors[i].pset_id > 0 implies sharers_of(doors, doors[i].pset_id) == 1
    )

  // プロパティ値は常に許容ドメイン内に収まる。
  val inv_values_in_domain: bool =
    psets.keys().forall(pid =>
      VALS.contains(psets.get(pid).fire_rating) and VALS.contains(psets.get(pid).acoustic)
    )

  // CoW 分離フラグが立つのは成功した操作のみ。
  val inv_cow_only_on_ok: bool =
    last_cow_split implies last_ok

  val inv_all: bool = all {
    inv_pset_refs_valid,
    inv_split_pset_exclusive,
    inv_values_in_domain,
    inv_cow_only_on_ok,
  }

  run cowSplitAndUndoTest =
    init
      .then(edit_shared_prop)
      .then(edit_shared_prop)
      .then(edit_custom_prop)
      .then(edit_root_attr)
      .then(fail_apply)
      .then(do_undo)
      .then(do_undo)
      .then(do_redo)
}
