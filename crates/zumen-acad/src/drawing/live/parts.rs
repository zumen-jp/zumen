//! 寸法・表の追加・変換・置き換え・削除と、名前付きブロック定義の追加を純差分で組み立てる。
//!
//! 幾何・部品生成と DXF の表資源準備は `drawing::apply::{parts, table_resources}` を直接再利用し、
//! 常駐の殻 DB（`shell_db`）と参照索引（`ModelRefIndex`）だけを使って 100 万要素規模でも
//! モデル空間の全走査なしに差分書き戻し・匿名ブロック差し替え・履歴巻き戻しを行う。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use zumen_base::{Cx, Diagnostic, Diagnostics, Key, Kind, Ref};
use zumen_drawing::transform as geom_transform;
use zumen_drawing::{
    Affine, Applied, Changes, Edit, Element, Hash, LayerId, LineTypeId, ModelPoint, ModelSize,
    PaperPoint, Placed, Position, Seen, Shape, SheetId, SpaceId, SymbolDefinition, id,
};
use zumen_live::RowId;
use zumen_sdk::Error;

use super::super::apply::parts::{
    BlockIndex, PartsCtx, add_parts_with_ctx, moved_table_values, plan_dimension, plan_table,
};
use super::super::apply::{
    Born, BornRecord, EntityClasses, Frame, InSpace, OnSheet, Target, carried, entity_removal,
    moving_xdata, next_handle_from, table_resources,
};
use super::super::{
    BLOCK, FIT_DATA, Home, Lifter, MODEL, Out, PaperFrame, SHEET, TABLE_CONTENT, source,
};
use super::backing::{DwgBornRecord, DwgLiveBacking, DwgRecordPatch, DxfLiveBacking, DxfRecordOp};
use super::edit::{
    FastAttempt, StagedRowAction, check_edit_budget, check_lift_values, check_target_own_notes,
    dxf_seed_from_values, record_dwg_diff, row_origin, stage_dxf_record_op,
    stage_lift_model_entity_in, stage_row_notes,
};
use super::open::LiveState;
use super::paper::{
    StagedSheetPlan, check_sheet_element_seen_for_parts, dwg_record_of_source,
    dxf_record_of_source, stage_lift_sheet_element_in,
};
use super::refs::{ModelRefDelta, ModelRefIndex, ShellOp, space_paper_owner};
use super::shape::{LiveKind, LiveRow, ROW_BORN, ROW_UNIQUE_HANDLE};
use crate::db::{AcadDb, Data, Object, Origin, Section, Value};
use crate::dwg::single::{
    DwgControlOp, DwgSingle, DwgTableNameOp, DwgTableNames, UpdatedDwgRecord,
};
use crate::dxf::live_io::OverlayRecord;

pub(super) type TableNameMap = Arc<BTreeMap<&'static [u8], BTreeMap<String, String>>>;
pub(super) type BlockNameMap = Arc<BTreeMap<String, String>>;

/// 匿名ブロック（`*D<n>`・`*T<n>`）の差し替え・追加を表す可逆操作
#[derive(Clone)]
pub(super) enum SymbolAction {
    /// 既存の匿名ブロック定義を新しい部品で差し替える
    Replace {
        sym_idx: u32,
        before: Box<SymbolDefinition>,
        after: Box<SymbolDefinition>,
        removed_ids: Vec<String>,
        added_ids: Vec<String>,
    },
    /// 新しいブロック定義を末尾に足す
    Add {
        sym: Box<SymbolDefinition>,
        lower: String,
        added_ids: Vec<String>,
    },
}

impl SymbolAction {
    fn approx_bytes(&self) -> usize {
        match self {
            Self::Replace {
                before,
                after,
                removed_ids,
                added_ids,
                ..
            } => {
                (before.space.elements.len() + after.space.elements.len()) * 256
                    + (removed_ids.len() + added_ids.len()) * 32
                    + 256
            }
            Self::Add { sym, added_ids, .. } => {
                sym.space.elements.len() * 256 + added_ids.len() * 32 + 256
            }
        }
    }
}

/// 1 段階分のブロック定義の更新（`FastEntry` に保持し `undo`/`redo` で巻き戻す）
#[derive(Clone, Default)]
pub(super) struct SymbolStep {
    pub(super) actions: Vec<SymbolAction>,
    pub(super) single_table_names: Option<(TableNameMap, TableNameMap)>,
    pub(super) single_blocks: Option<(BlockNameMap, BlockNameMap)>,
    /// 名前付き定義の再生で複製するヘッダー、新しいレコードとモデルの論理バイト数
    pub(super) replay_bytes: u64,
}

impl SymbolStep {
    pub(super) fn is_empty(&self) -> bool {
        self.actions.is_empty() && self.single_table_names.is_none() && self.single_blocks.is_none()
    }

    pub(super) fn approx_bytes(&self) -> usize {
        let actions: usize = self.actions.iter().map(SymbolAction::approx_bytes).sum();
        let names = self
            .single_table_names
            .as_ref()
            .map_or(0, |(_, after)| after.values().map(|m| m.len() * 48).sum());
        let blocks = self
            .single_blocks
            .as_ref()
            .map_or(0, |(_, after)| after.len() * 48);
        actions + names + blocks + 64
    }

    pub(super) fn dirty_indices(&self, base_symbol_len: usize) -> Vec<u32> {
        let mut out = Vec::with_capacity(self.actions.len());
        let mut cur_len = base_symbol_len;
        for action in &self.actions {
            match action {
                SymbolAction::Replace { sym_idx, .. } => out.push(*sym_idx),
                SymbolAction::Add { .. } => {
                    if let Ok(idx) = u32::try_from(cur_len) {
                        out.push(idx);
                    }
                    cur_len = cur_len.saturating_add(1);
                }
            }
        }
        out
    }
}

/// [`SymbolStep`] を `state` に適用（`forward == true`）または巻き戻す（`forward == false`）
pub(super) fn apply_symbol_step(state: &mut LiveState, step: &SymbolStep, forward: bool) {
    if forward {
        for action in &step.actions {
            match action {
                SymbolAction::Replace {
                    sym_idx,
                    after,
                    removed_ids,
                    added_ids,
                    ..
                } => {
                    if let Some(slot) = state.symbols.get_mut(*sym_idx as usize) {
                        *slot = (**after).clone();
                    }
                    for id in removed_ids {
                        state.non_model_element_ids.remove(id);
                    }
                    for id in added_ids {
                        state.non_model_element_ids.insert(id.clone());
                    }
                }
                SymbolAction::Add {
                    sym,
                    lower,
                    added_ids,
                } => {
                    let idx = state.symbols.len() as u32;
                    state.symbols.push((**sym).clone());
                    state
                        .block_defs_by_lower
                        .entry(lower.clone())
                        .or_insert(idx);
                    for (element_idx, id) in added_ids.iter().enumerate() {
                        state.non_model_element_ids.insert(id.clone());
                        if !sym.anonymous
                            && sym.external.is_none()
                            && let Ok(element_idx) = u32::try_from(element_idx)
                        {
                            state
                                .block_element_targets
                                .insert(id.clone(), (idx, element_idx));
                        }
                    }
                }
            }
        }
        if let Some((_, after)) = &step.single_table_names {
            state.single_tables.names = Arc::clone(after);
        }
        if let Some((_, after)) = &step.single_blocks {
            state.single_tables.blocks = Arc::clone(after);
        }
    } else {
        if let Some((before, _)) = &step.single_table_names {
            state.single_tables.names = Arc::clone(before);
        }
        if let Some((before, _)) = &step.single_blocks {
            state.single_tables.blocks = Arc::clone(before);
        }
        for action in step.actions.iter().rev() {
            match action {
                SymbolAction::Replace {
                    sym_idx,
                    before,
                    removed_ids,
                    added_ids,
                    ..
                } => {
                    if let Some(slot) = state.symbols.get_mut(*sym_idx as usize) {
                        *slot = (**before).clone();
                    }
                    for id in added_ids {
                        state.non_model_element_ids.remove(id);
                    }
                    for id in removed_ids {
                        state.non_model_element_ids.insert(id.clone());
                    }
                }
                SymbolAction::Add {
                    sym,
                    lower,
                    added_ids,
                } => {
                    let popped_idx = state.symbols.len().saturating_sub(1) as u32;
                    state.symbols.pop();
                    if state.block_defs_by_lower.get(lower) == Some(&popped_idx) {
                        state.block_defs_by_lower.remove(lower);
                    }
                    for id in added_ids {
                        state.non_model_element_ids.remove(id);
                        if !sym.anonymous && sym.external.is_none() {
                            state.block_element_targets.remove(id);
                        }
                    }
                }
            }
        }
    }
}

/// 変更列に `ACAD_TABLE` の追加が含まれるか
pub(super) fn changes_add_table(changes: &Changes) -> bool {
    changes.edits.iter().any(|edit| {
        matches!(edit, Edit::Add { element, .. } if match element.as_ref() {
            Placed::Model(e) => matches!(e.shape, Shape::Table(_)),
            Placed::Paper(e) => matches!(e.shape, Shape::Table(_)),
        })
    })
}

/// 追加要素が寸法または表か
pub(super) fn is_parts_placed(element: &Placed) -> bool {
    match element {
        Placed::Model(e) => matches!(e.shape, Shape::Dimension(_) | Shape::Table(_)),
        Placed::Paper(e) => matches!(e.shape, Shape::Dimension(_) | Shape::Table(_)),
    }
}

/// 匿名ブロックの再構築を伴う寸法・表の変更（ハンドル順を `apply.rs` と合わせるため `Edit::Add` の後で実行する）
pub(super) enum DeferredPartsRebuild {
    Model {
        edit_idx: usize,
        row_id: RowId,
        row: LiveRow,
        was: Element<ModelPoint>,
        new_shape: Shape<ModelPoint>,
        transformed: Option<Affine>,
    },
    Paper {
        edit_idx: usize,
        sheet_idx: u32,
        elem_idx: u32,
        sheet_id: SheetId,
        frame: PaperFrame,
        handle: u64,
        was: Element<PaperPoint>,
        new_shape: Shape<PaperPoint>,
        transformed: Option<Affine>,
    },
}

/// `apply` 1 回分の部品生成ステージで共有する作業状態
pub(super) struct PartsWork {
    pub(super) shell: Option<AcadDb>,
    /// `shell` の各位置に対応するバックエンドのレコード番号（新規追加分を含む）
    pub(super) shell_rec_ids: Vec<Option<u32>>,
    pub(super) anon_names: BTreeSet<String>,
    pub(super) rebuilt_blocks: BTreeSet<u64>,
    pub(super) symbol_step: SymbolStep,
    pub(super) single_names: BTreeMap<&'static [u8], BTreeMap<String, String>>,
    pub(super) single_blocks: BTreeMap<String, String>,
    pub(super) names_dirty: bool,
    pub(super) extra_symbols: Vec<SymbolDefinition>,
    /// DWG で追加された `BLOCK_RECORD` の名前を反映済みの表名索引
    pub(super) dwg_tables: Option<DwgTableNames>,
    /// DXF で `table_resources::prepare_with_next` によって追加・変更された資源があるか
    pub(super) dxf_resources_prepared: bool,
    /// DXF で `ACAD_TABLE` の件数が変わったか（`CLASS` 91 の更新が必要）
    pub(super) dxf_table_count_changed: bool,
    /// 開いたときに変換の診断が出ていた行を作り直したあとの、その行の診断
    pub(super) row_notes: BTreeMap<RowId, Option<Vec<Diagnostic>>>,
}

impl PartsWork {
    pub(super) fn new() -> Self {
        Self {
            shell: None,
            shell_rec_ids: Vec::new(),
            anon_names: BTreeSet::new(),
            rebuilt_blocks: BTreeSet::new(),
            symbol_step: SymbolStep::default(),
            single_names: BTreeMap::new(),
            single_blocks: BTreeMap::new(),
            names_dirty: false,
            extra_symbols: Vec::new(),
            dwg_tables: None,
            dxf_resources_prepared: false,
            dxf_table_count_changed: false,
            row_notes: BTreeMap::new(),
        }
    }

    pub(super) fn has_structural_shell_work(&self) -> bool {
        self.dxf_resources_prepared || !self.symbol_step.is_empty()
    }

    fn ensure_shell(&mut self, state: &LiveState) -> &mut AcadDb {
        if self.shell.is_none() {
            self.shell_rec_ids = state.shell_record_ids.clone();
            self.single_names = (*state.single_tables.names).clone();
            self.single_blocks = (*state.single_tables.blocks).clone();
        }
        self.shell.get_or_insert_with(|| state.shell_db.clone())
    }

    fn ensure_dwg_tables(&mut self, dwg: &DwgLiveBacking) -> &mut DwgTableNames {
        self.dwg_tables
            .get_or_insert_with(|| dwg.single.table_names_snapshot())
    }

    fn push_shell_object(
        &mut self,
        state: &LiveState,
        rec_id: Option<u32>,
        obj: Object,
        next_shell_pos: &mut usize,
        staged_shell_ops: &mut Vec<ShellOp>,
    ) -> usize {
        let shell = self.ensure_shell(state);
        let pos = shell.push_returning_pos(obj.clone());
        self.shell_rec_ids.push(rec_id);
        *next_shell_pos = (*next_shell_pos).max(pos + 1);
        staged_shell_ops.push(ShellOp::Push {
            pos,
            record: rec_id,
            object: obj,
        });
        pos
    }

    fn tombstone_shell_pos(
        &mut self,
        state: &LiveState,
        pos: usize,
        staged_removed_shell: &mut BTreeSet<usize>,
        staged_shell_ops: &mut Vec<ShellOp>,
    ) -> Option<(u32, Object)> {
        let _ = self.ensure_shell(state);
        let rec_id = self.shell_rec_ids.get(pos).copied().flatten()?;
        let obj = self.shell.as_ref()?.objects().get(pos)?.clone();
        // 開いたときに変換の診断が出た部品を除くと、保持した診断が古くなる。構造経路に任せる
        let obj_source = source(&obj);
        if state.noted_elsewhere.contains(&obj_source)
            || matches!(obj_source.key(), Some(Key::Handle(h)) if state.lift_notes.has_element(h))
        {
            return None;
        }
        self.shell.as_mut()?.tombstone_at(pos);
        if let Some(slot) = self.shell_rec_ids.get_mut(pos) {
            *slot = None;
        }
        staged_removed_shell.insert(pos);
        staged_shell_ops.push(ShellOp::Tombstone {
            pos,
            record: Some(rec_id),
            object: obj.clone(),
        });
        Some((rec_id, obj))
    }

    /// 確定した [`SymbolStep`] を取り出す
    pub(super) fn finish_symbol_step(mut self, state: &LiveState) -> Option<SymbolStep> {
        if self.names_dirty {
            self.symbol_step.single_table_names = Some((
                Arc::clone(&state.single_tables.names),
                Arc::new(self.single_names),
            ));
            self.symbol_step.single_blocks = Some((
                Arc::clone(&state.single_tables.blocks),
                Arc::new(self.single_blocks),
            ));
        }
        (!self.symbol_step.is_empty()).then_some(self.symbol_step)
    }

    fn effective_symbols<'a>(&'a self, state: &'a LiveState) -> Vec<&'a SymbolDefinition> {
        let mut syms: Vec<&SymbolDefinition> = state.symbols.iter().collect();
        for action in &self.symbol_step.actions {
            if let SymbolAction::Replace { sym_idx, after, .. } = action
                && let Some(slot) = syms.get_mut(*sym_idx as usize)
            {
                *slot = after.as_ref();
            }
        }
        syms.extend(self.extra_symbols.iter());
        syms
    }
}

/// `state` と作業中の殻 DB から `Born` を組み立てる（`O(表 + ブロック)`）
fn build_born_for_live(
    state: &LiveState,
    work_shell: &AcadDb,
    single_names: &BTreeMap<&'static [u8], BTreeMap<String, String>>,
    single_blocks: &BTreeMap<String, String>,
    target: Target,
    next_h: Option<u64>,
) -> Born {
    let ends = work_shell
        .objects()
        .iter()
        .filter(|o| o.section == Section::Blocks && o.kind == b"ENDBLK")
        .filter_map(Object::owner)
        .collect();
    born_with_tables(
        state,
        Arc::new(single_names.clone()),
        Arc::new(single_blocks.clone()),
        target,
        next_h,
    )
    .with_ends(ends)
}

fn born_with_tables(
    state: &LiveState,
    names: TableNameMap,
    blocks: BlockNameMap,
    target: Target,
    next_h: Option<u64>,
) -> Born {
    let mut layers: BTreeMap<LayerId, String> = BTreeMap::new();
    for (idx, &slot) in state.catalog.active_layer_slots.iter().enumerate() {
        if let Some(entry) = state.catalog.layers.get(slot as usize) {
            layers.insert(LayerId(idx as u32), entry.name.clone());
        }
    }
    if !layers.values().any(|n| n.eq_ignore_ascii_case("0")) {
        let zero = LayerId(
            layers
                .keys()
                .next_back()
                .map_or(0, |id| id.0.saturating_add(1)),
        );
        layers.insert(zero, "0".to_owned());
    }
    let mut line_types: BTreeMap<LineTypeId, String> = BTreeMap::new();
    for (idx, &slot) in state.catalog.active_line_type_slots.iter().enumerate() {
        if let Some(entry) = state.catalog.line_types.get(slot as usize) {
            line_types.insert(LineTypeId(idx as u32), entry.name.clone());
        }
    }
    Born::single(
        state.single_tables.model_owner,
        state.single_tables.markers,
        state.single_tables.version.clone(),
        state.charset,
        target,
        names,
        layers,
        line_types,
        blocks,
        next_h,
    )
}

fn entity_classes_for(state: &LiveState, is_dxf: bool) -> EntityClasses {
    if is_dxf {
        EntityClasses {
            arc_dimension: true,
            table: true,
        }
    } else {
        EntityClasses {
            arc_dimension: state.entity_classes.0,
            table: state.entity_classes.1,
        }
    }
}

/// `BornRecord` 列から `Born::push` と同じ `[5, 330, ...]` 形式の `Object` 列を組み立てる
fn materialize_born_records(
    records: Vec<BornRecord>,
    first_handle: u64,
) -> Option<(Vec<Object>, u64)> {
    let mut next = first_handle;
    let mut out = Vec::new();
    for BornRecord {
        kind,
        values,
        home,
        followers,
        annotation,
    } in records
    {
        if annotation.is_some() {
            return None;
        }
        let parent = next;
        let items = std::iter::once((kind, home.owner, values))
            .chain(followers.into_iter().map(|(fk, fv)| (fk, Some(parent), fv)));
        for (obj_kind, owner, own) in items {
            let mut full = Vec::with_capacity(own.len() + 2);
            full.push(Value {
                code: 5,
                data: Data::Handle(next),
            });
            if let Some(o) = owner {
                full.push(Value {
                    code: 330,
                    data: Data::Handle(o),
                });
            }
            full.extend(own);
            let section = if obj_kind == b"BLOCK_RECORD" {
                Section::Tables
            } else if home.blocks {
                Section::Blocks
            } else {
                Section::Entities
            };
            out.push(Object {
                kind: obj_kind.to_vec(),
                section,
                values: full,
                origin: Origin::New,
            });
            next = next.checked_add(1)?;
        }
    }
    Some((out, next))
}

/// 1 つのブロック定義を `work_shell` から持ち上げる
fn lift_single_symbol(
    state: &LiveState,
    work_shell: &AcadDb,
    block_pos: usize,
    member_positions: &[usize],
    space: SpaceId,
    cx: &mut Cx<'_>,
) -> Result<Option<SymbolDefinition>, Error> {
    let Some(block_obj) = work_shell.objects().get(block_pos) else {
        return Ok(None);
    };
    let mut member_refs = Vec::with_capacity(member_positions.len());
    for &pos in member_positions {
        if let Some(obj) = work_shell.objects().get(pos) {
            member_refs.push(obj);
        }
    }
    let empty_layouts = BTreeMap::new();
    let ver = state.single_tables.version.as_slice();
    let lifter = Lifter {
        layouts: &empty_layouts,
        sheet: SHEET,
        charset: state.charset,
        fit_data: ver >= FIT_DATA,
        table_content: ver >= TABLE_CONTENT,
        version: (!ver.is_empty()).then(|| String::from_utf8_lossy(ver).into_owned()),
        mm: state.unit.millimeters(),
        unit: state.unit,
        origin: [0.0, 0.0],
    };
    let mut out = Out {
        layers: state.catalog.build_layers(),
        line_types: state.catalog.build_line_types(),
        ..Out::default()
    };
    for l in &out.layers {
        out.by_name
            .entry(l.name.to_ascii_lowercase())
            .or_insert(l.id);
        if let Some(Key::Handle(h)) = l.source.key() {
            out.by_handle.insert(h, l.id);
        }
    }
    for lt in &out.line_types {
        out.line_type_names
            .entry(lt.name.to_ascii_lowercase())
            .or_insert(lt.id);
        if let Some(Key::Handle(h)) = lt.source.key() {
            out.line_type_handles.insert(h, lt.id);
        }
    }
    let init_layers = out.layers.len();
    let init_lts = out.line_types.len();
    let mut diag = Diagnostics::new();
    let (lifted, stopped) = {
        let mut local_cx = Cx::new(cx.budget, &mut diag, cx.cancel);
        let keys_res = lifter.sort_keys(work_shell, &mut local_cx);
        match keys_res {
            Ok((_, block_keys)) => {
                let res = lifter.definition(
                    work_shell,
                    block_obj,
                    space,
                    &member_refs,
                    &block_keys,
                    &mut out,
                    &mut local_cx,
                );
                (res.ok().flatten(), local_cx.check(Kind::Work, 0).err())
            }
            Err(_) => (None, local_cx.check(Kind::Work, 0).err()),
        }
    };
    if let Some(stop) = stopped {
        cx.report(stop.to_diagnostic());
        return Err(Error::Stopped(stop));
    }
    if !diag.is_empty()
        || !out.extensions.is_empty()
        || out.layers.len() != init_layers
        || out.line_types.len() != init_lts
    {
        return Ok(None);
    }
    Ok(lifted)
}

/// 匿名ブロック定義の要素 ID 一覧を計算する
fn symbol_element_ids(
    existing_symbols: &[&SymbolDefinition],
    replace_idx: Option<usize>,
    target_sym: &SymbolDefinition,
) -> Vec<String> {
    let mut def_namer = id::DefinitionNamer::default();
    let place = if let Some(idx) = replace_idx {
        let mut found = String::new();
        for (i, &sym) in existing_symbols.iter().enumerate() {
            let p = if i == idx {
                def_namer.next(target_sym)
            } else {
                def_namer.next(sym)
            };
            if i == idx {
                found = p;
                break;
            }
        }
        found
    } else {
        for &sym in existing_symbols {
            let _ = def_namer.next(sym);
        }
        def_namer.next(target_sym)
    };
    let mut namer = id::Namer::new(&place);
    target_sym
        .space
        .elements
        .iter()
        .enumerate()
        .map(|(i, el)| namer.next(i, el))
        .collect()
}

/// `work_shell` 内の `BLOCK` の個数から次に追加されるブロックの `SpaceId` を求める
fn next_block_space_id(work_shell: &AcadDb) -> SpaceId {
    let count = work_shell
        .objects()
        .iter()
        .filter(|o| o.section == Section::Blocks && o.kind == b"BLOCK")
        .count();
    SpaceId(u32::try_from(count).unwrap_or(u32::MAX).saturating_add(1))
}

/// 既存の匿名ブロック（小文字名）が `state.symbols`（および作業中の追加分）のどの添字か引く
fn find_symbol_index(state: &LiveState, parts: &PartsWork, lower: &str) -> Option<u32> {
    if let Some(&idx) = state.block_defs_by_lower.get(lower) {
        return Some(idx);
    }
    for (offset, sym) in parts.extra_symbols.iter().enumerate() {
        if sym.key.namespace == BLOCK && sym.key.name.to_lowercase() == lower {
            return u32::try_from(state.symbols.len() + offset).ok();
        }
    }
    None
}

/// 現在の `state.model_refs` に `model_ref_delta` を一時適用した実効 `ModelRefIndex` を作る
fn effective_model_refs(state: &LiveState, delta: &ModelRefDelta) -> ModelRefIndex {
    let mut refs = state.model_refs.clone();
    refs.apply_delta(delta, true);
    refs
}

/// DXF で `ACAD_TABLE` を足す前に必要な辞書・表スタイル・クラス定義を `work_shell` 上で用意し、差分化する
#[allow(clippy::too_many_arguments)]
pub(super) fn prepare_dxf_table_resources(
    state: &LiveState,
    dxf: &DxfLiveBacking,
    parts: &mut PartsWork,
    cur_max_h: &mut Option<u64>,
    next_born_rec: &mut u32,
    next_shell_pos: &mut usize,
    record_ops: &mut Vec<DxfRecordOp>,
    born_added: &mut Vec<(u32, OverlayRecord, Vec<Value>)>,
    staged_shell_ops: &mut Vec<ShellOp>,
    cx: &mut Cx<'_>,
) -> Result<Result<(), FastAttempt>, Error> {
    let seed = dxf_seed_from_values(dxf.header.handseed.as_deref());
    let next_h = next_handle_from(*cur_max_h, seed);
    let old_len = state.shell_db.objects().len();
    let shell = parts.ensure_shell(state);
    if !table_resources::prepare_with_next(shell, next_h, cx)? {
        return Ok(Err(FastAttempt::Fallback));
    }
    let new_len = shell.objects().len();
    let mut modified_existing: Vec<(usize, Vec<Value>)> = Vec::new();
    for pos in 0..old_len {
        let Some(before) = state.shell_db.objects().get(pos) else {
            continue;
        };
        let Some(after) = shell.objects().get(pos) else {
            continue;
        };
        if before.values != after.values {
            modified_existing.push((pos, after.values.clone()));
        }
    }
    let added_objects: Vec<(usize, Object)> = (old_len..new_len)
        .filter_map(|pos| Some((pos, shell.objects().get(pos)?.clone())))
        .collect();
    if modified_existing.is_empty() && added_objects.is_empty() {
        return Ok(Ok(()));
    }
    parts.dxf_resources_prepared = true;

    for (pos, new_vals) in modified_existing {
        let Some(rec_id) = state.shell_record_ids.get(pos).copied().flatten() else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some((_, old_vals)) = dxf.decode_current(rec_id, b"DICTIONARY") else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some(op) = stage_dxf_record_op(dxf, rec_id, &old_vals, new_vals) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        record_ops.push(op);
    }

    for (pos, mut obj) in added_objects {
        let insert_before = match obj.section {
            Section::Classes => match dxf.classes_end_record {
                Some(r) => r,
                None => return Ok(Err(FastAttempt::Fallback)),
            },
            Section::Objects => match dxf.objects_end_record {
                Some(r) => r,
                None => return Ok(Err(FastAttempt::Fallback)),
            },
            _ => return Ok(Err(FastAttempt::Fallback)),
        };
        let Ok(ov) = dxf.build_born_overlay_checked(&obj.kind, &obj.values, Some(insert_before))
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let rec_id = *next_born_rec;
        *next_born_rec = next_born_rec.saturating_add(1);
        obj.origin = Origin::Dxf {
            record: rec_id as usize,
        };
        if let Some(shell_obj) = parts.shell.as_mut().and_then(|s| s.object_mut(pos)) {
            shell_obj.origin = obj.origin;
        }
        if let Some(h) = obj.handle() {
            *cur_max_h = Some(cur_max_h.map_or(h, |m| m.max(h)));
        }
        born_added.push((rec_id, ov, obj.values.clone()));
        parts.shell_rec_ids.push(Some(rec_id));
        *next_shell_pos = (*next_shell_pos).max(pos + 1);
        staged_shell_ops.push(ShellOp::Push {
            pos,
            record: Some(rec_id),
            object: obj,
        });
    }
    Ok(Ok(()))
}

/// DXF の `ACAD_TABLE` 件数変化に合わせて `CLASS`（`ACAD_TABLE`・`TABLESTYLE`）のコード `91` を更新する
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_dxf_table_class_counts(
    state: &LiveState,
    dxf: &DxfLiveBacking,
    parts: &mut PartsWork,
    model_ref_delta: &ModelRefDelta,
    staged_removed_shell: &BTreeSet<usize>,
    record_ops: &mut Vec<DxfRecordOp>,
    born_added: &mut [(u32, OverlayRecord, Vec<Value>)],
    staged_shell_ops: &mut [ShellOp],
) -> Result<(), FastAttempt> {
    let old_shell_len = state.shell_db.objects().len();
    let entity_tables = i64::from(state.model_refs.acad_table_entity_count)
        + i64::from(model_ref_delta.acad_table_delta);
    let shell_ref: &AcadDb = parts.shell.as_ref().unwrap_or(&state.shell_db);
    let shell_tables = shell_ref
        .objects()
        .iter()
        .enumerate()
        .filter(|(pos, o)| {
            !staged_removed_shell.contains(pos)
                && o.section != Section::Entities
                && o.kind == b"ACAD_TABLE"
        })
        .count() as i64;
    let total_tables = entity_tables.max(0) + shell_tables;
    let total_styles = shell_ref
        .objects()
        .iter()
        .enumerate()
        .filter(|(pos, o)| !staged_removed_shell.contains(pos) && o.kind == b"TABLESTYLE")
        .count() as i64;

    for (name, count) in [
        (b"ACAD_TABLE".as_slice(), total_tables),
        (b"TABLESTYLE".as_slice(), total_styles),
    ] {
        let shell_ref: &AcadDb = parts.shell.as_ref().unwrap_or(&state.shell_db);
        let class_pos = shell_ref
            .objects()
            .iter()
            .enumerate()
            .rev()
            .find(|(pos, o)| {
                !staged_removed_shell.contains(pos)
                    && o.section == Section::Classes
                    && o.kind == b"CLASS"
                    && matches!(o.first(1), Some(Data::Text(raw)) if raw.eq_ignore_ascii_case(name))
            })
            .map(|(pos, _)| pos);
        let Some(pos) = class_pos else {
            continue;
        };
        let Some(mut vals) = shell_ref.objects().get(pos).map(|o| o.values.clone()) else {
            continue;
        };
        let old_vals = vals.clone();
        if let Some(slot) = vals.iter_mut().find(|v| v.code == 91) {
            *slot = Value {
                code: 91,
                data: Data::Int(count),
            };
        } else if let Some(at) = vals.iter().position(|v| v.code == 280) {
            vals.insert(
                at,
                Value {
                    code: 91,
                    data: Data::Int(count),
                },
            );
        }
        if vals == old_vals {
            continue;
        }
        if pos < old_shell_len {
            let Some(rec_id) = state.shell_record_ids.get(pos).copied().flatten() else {
                return Err(FastAttempt::Fallback);
            };
            let Some((_, cur_vals)) = dxf.decode_current(rec_id, b"CLASS") else {
                return Err(FastAttempt::Fallback);
            };
            let Some(op) = stage_dxf_record_op(dxf, rec_id, &cur_vals, vals.clone()) else {
                return Err(FastAttempt::Fallback);
            };
            record_ops.push(op);
            if let Some(shell) = parts.shell.as_mut()
                && let Some(obj) = shell.object_mut(pos)
            {
                obj.values = vals;
            }
        } else {
            // 同じ `apply` の `prepare_dxf_table_resources` で足したばかりの `CLASS` を書き直す
            let Some(rec_id) = parts.shell_rec_ids.get(pos).copied().flatten() else {
                return Err(FastAttempt::Fallback);
            };
            let Some(entry) = born_added.iter_mut().find(|(r, _, _)| *r == rec_id) else {
                return Err(FastAttempt::Fallback);
            };
            let insert_before = entry.1.insert_before;
            let Ok(new_ov) = dxf.build_born_overlay_checked(b"CLASS", &vals, insert_before) else {
                return Err(FastAttempt::Fallback);
            };
            entry.1 = new_ov;
            entry.2 = vals.clone();
            for op in staged_shell_ops.iter_mut() {
                if let ShellOp::Push {
                    pos: op_pos,
                    object,
                    ..
                } = op
                    && *op_pos == pos
                {
                    object.values = vals.clone();
                }
            }
            if let Some(shell) = parts.shell.as_mut()
                && let Some(obj) = shell.object_mut(pos)
            {
                obj.values = vals;
            }
        }
    }
    Ok(())
}

/// 新規 DXF レコードを保存時の挿入位置に対応させ、差分と仮のレコード番号を作る。
fn stage_dxf_born_record(
    dxf: &DxfLiveBacking,
    obj: &mut Object,
    insert_before: u32,
    next_born_rec: &mut u32,
    cur_max_h: &mut Option<u64>,
    born_added: &mut Vec<(u32, OverlayRecord, Vec<Value>)>,
) -> Option<u32> {
    let overlay = dxf
        .build_born_overlay_checked(&obj.kind, &obj.values, Some(insert_before))
        .ok()?;
    let rec_id = *next_born_rec;
    *next_born_rec = rec_id.checked_add(1)?;
    obj.origin = Origin::Dxf {
        record: rec_id as usize,
    };
    if let Some(h) = obj.handle().filter(|&h| h != 0) {
        *cur_max_h = Some(cur_max_h.map_or(h, |m| m.max(h)));
    }
    born_added.push((rec_id, overlay, obj.values.clone()));
    Some(rec_id)
}

/// 記号追加で調べる殻と名前の表、および新しいレコードの組み立てと履歴の複製を数える。
fn check_named_symbol_work(
    state: &LiveState,
    symbol: &SymbolDefinition,
    cx: &mut Cx<'_>,
) -> Result<(), Error> {
    let table_names = &state.single_tables.names;
    let map_entries =
        table_names.values().map(|map| map.len()).sum::<usize>() + state.single_tables.blocks.len();
    check_edit_budget(
        cx,
        Kind::Work,
        (state.shell_db.objects().len() as u64)
            // 表の終端照合、生成時のモデルと両終端の検索、元の値の計上、空間 ID の採番。
            .saturating_mul(6)
            .saturating_add(symbol.space.elements.len() as u64)
            .saturating_add(map_entries as u64)
            .saturating_add(state.catalog.layers.len() as u64)
            .saturating_add(state.catalog.line_types.len() as u64),
    )?;
    let mut bytes = (state.single_tables.version.len() as u64).saturating_mul(2);
    for (lower, name) in table_names
        .values()
        .flatten()
        .chain(state.single_tables.blocks.iter())
    {
        bytes = bytes
            .saturating_add(128)
            .saturating_add(lower.len() as u64)
            .saturating_add(name.len() as u64);
    }
    for entry in &state.catalog.layers {
        bytes = bytes
            .saturating_add(entry.name.len() as u64 * 4 + 128)
            .saturating_add(entry.defined.as_ref().map_or(0, ModelSize::model_bytes));
    }
    for entry in &state.catalog.line_types {
        if let Some(def) = entry.defined.as_ref().and_then(|lt| lt.definition.as_ref()) {
            check_edit_budget(cx, Kind::Work, def.marks.len() as u64)?;
        }
        bytes = bytes
            .saturating_add(entry.name.len() as u64 * 4 + 128)
            .saturating_add(entry.defined.as_ref().map_or(0, ModelSize::model_bytes));
    }
    // Born は新しい LINE ごとに画層・線種の綴りを符号化する。
    for el in &symbol.space.elements {
        let layer = state
            .catalog
            .slot_of_layer_id(el.layer)
            .map_or("0", |slot| state.catalog.layer_name(slot));
        let line_type = match el.style.line_type {
            zumen_drawing::Inherit::Own(id) => state
                .catalog
                .slot_of_line_type_id(id)
                .and_then(|slot| state.catalog.line_type_name(slot)),
            _ => None,
        };
        bytes = bytes.saturating_add(2048).saturating_add(
            (layer.len() as u64 + line_type.map_or(0, |s| s.len() as u64)).saturating_mul(8),
        );
    }
    check_edit_budget(cx, Kind::DecodedBytes, bytes)?;
    check_edit_budget(cx, Kind::Work, bytes / 32 + 1)?;
    for obj in state.shell_db.objects() {
        if matches!(obj.kind.as_slice(), b"TABLE" | b"BLOCK_RECORD") {
            check_lift_values(&obj.values, cx)?;
        }
        if obj.kind == b"BLOCK_RECORD" {
            // Born はモデルのテンプレートにあるコード 2 をすべて新しい名前に置き換える。
            let mut names = obj.values.iter().filter(|v| v.code == 2);
            if matches!(names.next().map(|v| &v.data), Some(Data::Text(n)) if n.eq_ignore_ascii_case(b"*Model_Space"))
            {
                let repeated = (names.count() as u64).saturating_mul(symbol.key.name.len() as u64);
                check_edit_budget(cx, Kind::Work, repeated)?;
                check_edit_budget(cx, Kind::DecodedBytes, repeated.saturating_mul(16))?;
            }
        }
    }
    Ok(())
}

/// モデル行を走査せず、名前付きの線の定義を表と BLOCKS のそれぞれの末尾に足す。
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_named_symbol_dxf(
    state: &LiveState,
    dxf: &DxfLiveBacking,
    parts: &mut PartsWork,
    symbol: &SymbolDefinition,
    cur_max_h: &mut Option<u64>,
    next_born_rec: &mut u32,
    next_shell_pos: &mut usize,
    born_added: &mut Vec<(u32, OverlayRecord, Vec<Value>)>,
    block_endblk_added: &mut Vec<(u64, u32)>,
    staged_shell_ops: &mut Vec<ShellOp>,
    cx: &mut Cx<'_>,
) -> Result<Result<Applied, FastAttempt>, Error> {
    let (Some(&table_end), Some(blocks_end)) = (
        dxf.table_end_records.get(b"BLOCK_RECORD".as_slice()),
        dxf.blocks_end_record,
    ) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let count = symbol.space.elements.len() as u64;
    check_edit_budget(
        cx,
        Kind::Work,
        count.saturating_add(symbol.key.name.len() as u64),
    )?;
    if count == 0
        || !symbol
            .space
            .elements
            .iter()
            .all(|el| matches!(el.shape, Shape::Line { .. }))
    {
        return Ok(Err(FastAttempt::Fallback));
    }
    check_edit_budget(
        cx,
        Kind::DecodedBytes,
        (symbol.key.name.len() as u64).saturating_mul(16),
    )?;
    let header = &dxf.header;
    check_edit_budget(cx, Kind::Work, header.extra.len() as u64)?;
    let name_bytes = header
        .extra
        .keys()
        .fold(0_u64, |sum, name| sum.saturating_add(name.len() as u64));
    check_edit_budget(cx, Kind::Work, name_bytes)?;
    let mut replay_bytes = name_bytes.saturating_mul(4);
    check_edit_budget(cx, Kind::DecodedBytes, replay_bytes)?;
    for values in [
        &header.handseed,
        &header.extmin,
        &header.extmax,
        &header.pdmode,
        &header.pdsize,
    ]
    .into_iter()
    .flatten()
    .chain(header.extra.values())
    {
        replay_bytes = replay_bytes.saturating_add(check_lift_values(values, cx)?);
    }
    let seed = dxf_seed_from_values(dxf.header.handseed.as_deref());
    let Some(first_h) = next_handle_from(*cur_max_h, seed) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if !state.can_add_named_symbol(&symbol.key.name, first_h) {
        return Ok(Err(FastAttempt::Fallback));
    }
    check_named_symbol_work(state, symbol, cx)?;
    // 閉じる前に次の TABLE が始まると、書き戻しの参照と常駐の索引が別の ENDTAB を選ぶことがある。
    let reference_end = super::super::apply::layer::table_end(&state.shell_db, b"BLOCK_RECORD")
        .and_then(|pos| state.shell_db.objects().get(pos));
    if !matches!(reference_end.map(|obj| &obj.origin), Some(Origin::Dxf { record }) if *record == table_end as usize)
    {
        return Ok(Err(FastAttempt::Fallback));
    }
    let born = born_with_tables(
        state,
        Arc::clone(&state.single_tables.names),
        Arc::clone(&state.single_tables.blocks),
        Target::Dxf,
        Some(first_h),
    );
    let Ok(records) = born.definition(&state.shell_db, symbol, 0) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some((objects, _)) = materialize_born_records(records, first_h) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let mut added = AcadDb::default();
    let mut members = Vec::with_capacity(symbol.space.elements.len());
    let mut block = None;
    for mut obj in objects {
        replay_bytes = replay_bytes.saturating_add(check_lift_values(&obj.values, cx)?);
        let before = if obj.section == Section::Tables {
            table_end
        } else {
            blocks_end
        };
        let Some(rec_id) =
            stage_dxf_born_record(dxf, &mut obj, before, next_born_rec, cur_max_h, born_added)
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let pos = added.push_returning_pos(obj.clone());
        match obj.kind.as_slice() {
            b"BLOCK" => block = Some(pos),
            b"LINE" => members.push(pos),
            b"ENDBLK" => block_endblk_added.push((first_h, rec_id)),
            b"BLOCK_RECORD" => {}
            _ => return Ok(Err(FastAttempt::Fallback)),
        }
        staged_shell_ops.push(ShellOp::Push {
            pos: *next_shell_pos,
            record: Some(rec_id),
            object: obj,
        });
        *next_shell_pos += 1;
    }
    let Some(block) = block else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let space = next_block_space_id(&state.shell_db);
    let Some(sym) = lift_single_symbol(state, &added, block, &members, space, cx)? else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if sym.key != symbol.key {
        return Ok(Err(FastAttempt::Fallback));
    }
    // HANDSEED の書き換えを検査するとき、バイナリは元の HEADER 全体をページから読み、
    // 全タグの ASCII 表現を保持する。実数の十進表現とタグの領域も数える。
    if seed.is_some()
        && dxf.binary_wide.is_some()
        && let Some(rec) = dxf.header_record
    {
        let len = dxf.record_range(rec).len() as u64;
        let tags = u64::from(dxf.header_tag_count);
        let pages = len.saturating_add((2 * zumen_live::SourceBytes::PAGE_SIZE) as u64);
        check_edit_budget(
            cx,
            Kind::Work,
            pages.saturating_add(tags.saturating_mul(512)),
        )?;
        check_edit_budget(
            cx,
            Kind::DecodedBytes,
            pages
                .saturating_add(len.saturating_mul(3))
                .saturating_add(tags.saturating_mul(512)),
        )?;
    }
    stage_named_symbol_model(state, parts, sym, replay_bytes);
    Ok(Ok(Applied {
        id: None,
        hash: None,
    }))
}

/// 新しい名前と、定義内の要素の公開 ID を履歴に積む。
fn stage_named_symbol_model(
    state: &LiveState,
    parts: &mut PartsWork,
    sym: SymbolDefinition,
    replay_bytes: u64,
) {
    let place = id::definition(&sym);
    let mut namer = id::Namer::new(&place);
    let added_ids: Vec<_> = sym
        .space
        .elements
        .iter()
        .enumerate()
        .map(|(i, el)| namer.next(i, el))
        .collect();
    parts.symbol_step.replay_bytes = added_ids.iter().fold(
        replay_bytes.saturating_add(sym.model_bytes()),
        |bytes, id| bytes.saturating_add((id.len() as u64 + 32).saturating_mul(2)),
    );
    let name = &sym.key.name;
    let lower = name.to_lowercase();
    let mut names = (*state.single_tables.names).clone();
    names
        .entry(b"BLOCK_RECORD")
        .or_default()
        .insert(lower.clone(), name.clone());
    let mut blocks = (*state.single_tables.blocks).clone();
    blocks.insert(lower.clone(), name.clone());
    parts.symbol_step.single_table_names =
        Some((Arc::clone(&state.single_tables.names), Arc::new(names)));
    parts.symbol_step.single_blocks =
        Some((Arc::clone(&state.single_tables.blocks), Arc::new(blocks)));
    parts.symbol_step.actions.push(SymbolAction::Add {
        sym: Box::new(sym),
        lower,
        added_ids,
    });
}

/// DWG の名前付きの線の定義を、追加オブジェクトだけの符号化・復号で組み立てる。
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_named_symbol_dwg(
    state: &LiveState,
    dwg: &DwgLiveBacking,
    parts: &mut PartsWork,
    symbol: &SymbolDefinition,
    cur_seed: &mut Option<u64>,
    step_new_seed: &mut Option<u64>,
    cur_max_h: &mut Option<u64>,
    next_born_rec: &mut u32,
    next_shell_pos: &mut usize,
    step_added: &mut Vec<(u64, Vec<u8>, Option<u64>)>,
    step_control_ops: &mut Vec<DwgControlOp>,
    step_table_name_ops: &mut Vec<DwgTableNameOp>,
    born_diffs: &mut Vec<(u32, Option<DwgBornRecord>, DwgBornRecord)>,
    staged_shell_ops: &mut Vec<ShellOp>,
    cx: &mut Cx<'_>,
) -> Result<Result<Applied, FastAttempt>, Error> {
    let count = symbol.space.elements.len() as u64;
    check_edit_budget(
        cx,
        Kind::Work,
        count.saturating_add(symbol.key.name.len() as u64),
    )?;
    if count == 0
        || !symbol
            .space
            .elements
            .iter()
            .all(|el| matches!(el.shape, Shape::Line { .. }))
    {
        return Ok(Err(FastAttempt::Fallback));
    }
    check_edit_budget(
        cx,
        Kind::DecodedBytes,
        (symbol.key.name.len() as u64).saturating_mul(16),
    )?;
    let (Some(seed), Some(first_h)) = (*cur_seed, next_handle_from(*cur_max_h, *cur_seed)) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if !state.can_add_named_symbol(&symbol.key.name, first_h) {
        return Ok(Err(FastAttempt::Fallback));
    }
    check_named_symbol_work(state, symbol, cx)?;
    // DWG の符号化は、新しいレコードごとに殻と追加分の名前・所有者を照合する。
    let new_records = count.saturating_add(3);
    check_edit_budget(
        cx,
        Kind::Work,
        (state.shell_db.objects().len() as u64)
            .saturating_add(new_records)
            .saturating_mul(new_records)
            .saturating_mul(8),
    )?;
    // 復号用の名前索引には、図面モデルの表に出ない APPID・VIEW・MLINESTYLE などもある。
    // スナップショットを作る前に、それらの名前のコピーも共有予算へ数える。
    let mut comparison_bytes = (symbol.key.name.len() as u64).saturating_mul(2);
    for object in state.shell_db.objects() {
        if object.section == Section::Tables || object.kind == b"MLINESTYLE" {
            check_lift_values(&object.values, cx)?;
            comparison_bytes = comparison_bytes.saturating_add(object.values.len() as u64);
            for value in &object.values {
                if let (2, Data::Text(name)) = (value.code, &value.data) {
                    comparison_bytes = comparison_bytes.saturating_add(name.len() as u64);
                }
            }
        }
    }
    // 名前の照合は追加レコードごとに繰り返す。長い共通接頭辞も比較する分を先に数える。
    check_edit_budget(
        cx,
        Kind::Work,
        comparison_bytes
            .saturating_mul(new_records)
            .saturating_mul(8),
    )?;
    let born = born_with_tables(
        state,
        Arc::clone(&state.single_tables.names),
        Arc::clone(&state.single_tables.blocks),
        Target::Dwg(Some(seed)),
        Some(first_h),
    );
    let Ok(records) = born.definition(&state.shell_db, symbol, 0) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some((objects, _)) = materialize_born_records(records, first_h) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let mut replay_bytes = 0_u64;
    for object in &objects {
        replay_bytes = replay_bytes.saturating_add(check_lift_values(&object.values, cx)?);
    }
    let Some(batch) = dwg.single.encode_born_objects(
        &dwg.base_file,
        &state.shell_db,
        &BTreeMap::new(),
        &BTreeSet::new(),
        &objects,
        seed,
        |_| false,
        |handle| dwg.live_type_code(handle),
        |handle| dwg.is_alive_handle(handle),
    ) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if batch.records.len() != objects.len() {
        return Ok(Err(FastAttempt::Fallback));
    }
    let (Some(type_code), Some(Data::Text(name))) = (
        DwgSingle::table_type_code(b"BLOCK_RECORD"),
        objects.first().and_then(|object| object.first(2)),
    ) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let name_op = DwgTableNameOp {
        type_code,
        handle: first_h,
        before: None,
        after: Some(name.clone()),
    };
    parts.ensure_dwg_tables(dwg).apply_op(&name_op);
    step_table_name_ops.push(name_op);
    step_control_ops.extend(batch.control_ops.iter().copied());
    *cur_seed = Some(batch.next_seed);
    *step_new_seed = Some(batch.next_seed);

    let mut added = AcadDb::default();
    let mut block = None;
    let mut members = Vec::with_capacity(symbol.space.elements.len());
    let mut moved_block_fields = Vec::new();
    for (original, (handle, encoded, adopt_block)) in objects.into_iter().zip(batch.records) {
        let encoded_bytes = (encoded.len() as u64).saturating_mul(4);
        check_edit_budget(cx, Kind::DecodedBytes, encoded_bytes)?;
        check_edit_budget(cx, Kind::Work, encoded_bytes / 32 + 1)?;
        replay_bytes = replay_bytes.saturating_add(encoded_bytes);
        let Some((kind, _, values)) = dwg.single.decode_encoded_with_tables(
            parts.dwg_tables.as_ref(),
            handle,
            &encoded,
            cx,
        )?
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if kind != original.kind {
            return Ok(Err(FastAttempt::Fallback));
        }
        replay_bytes = replay_bytes.saturating_add(check_lift_values(&values, cx)?);
        let control_op = batch
            .control_ops
            .iter()
            .find(|op| op.entry_handle == handle)
            .map(|op| (op.control_handle, op.type_code));
        let record = *next_born_rec;
        let Some(next_record) = record.checked_add(1) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        *next_born_rec = next_record;
        *cur_max_h = Some(cur_max_h.map_or(handle, |max| max.max(handle)));
        step_added.push((handle, encoded.clone(), adopt_block));
        born_diffs.push((
            record,
            None,
            DwgBornRecord {
                handle,
                kind: kind.clone(),
                section: original.section.clone(),
                values: values.clone(),
                encoded,
                adopt_block,
                control_op,
            },
        ));
        let mut object = Object {
            kind,
            section: original.section,
            values,
            origin: Origin::New,
        };
        // 全体の復号と同じく、基点・フラグは BLOCK_RECORD から BLOCK へ移す。
        if object.kind == b"BLOCK_RECORD" {
            moved_block_fields = dwg_split_block_fields(&mut object.values);
        } else if object.kind == b"BLOCK" {
            object.values.append(&mut moved_block_fields);
        }
        let pos = added.push_returning_pos(object.clone());
        match object.kind.as_slice() {
            b"BLOCK" => block = Some(pos),
            b"LINE" => members.push(pos),
            b"BLOCK_RECORD" | b"ENDBLK" => {}
            _ => return Ok(Err(FastAttempt::Fallback)),
        }
        staged_shell_ops.push(ShellOp::Push {
            pos: *next_shell_pos,
            record: Some(record),
            object,
        });
        *next_shell_pos += 1;
    }
    let Some(block) = block else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let space = next_block_space_id(&state.shell_db);
    let Some(sym) = lift_single_symbol(state, &added, block, &members, space, cx)? else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if sym.key != symbol.key {
        return Ok(Err(FastAttempt::Fallback));
    }
    stage_named_symbol_model(state, parts, sym, replay_bytes);
    Ok(Ok(Applied {
        id: None,
        hash: None,
    }))
}

/// DXF で寸法・表（モデル空間・用紙空間共通）を新規追加する
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_parts_add_dxf(
    state: &LiveState,
    dxf: &DxfLiveBacking,
    parts: &mut PartsWork,
    edit_idx: usize,
    place: &str,
    element: &Placed,
    cur_max_h: &mut Option<u64>,
    next_born_rec: &mut u32,
    next_shell_pos: &mut usize,
    born_added: &mut Vec<(u32, OverlayRecord, Vec<Value>)>,
    block_endblk_added: &mut Vec<(u64, u32)>,
    touched_model: &mut Vec<(Vec<u8>, Vec<Value>)>,
    staged_shell_ops: &mut Vec<ShellOp>,
    row_actions: &mut Vec<StagedRowAction>,
    sheet_plan: &mut StagedSheetPlan,
    model_ref_delta: &mut ModelRefDelta,
    cx: &mut Cx<'_>,
) -> Result<Result<Applied, FastAttempt>, Error> {
    if state.catalog.has_implicit
        || dxf.blocks_end_record.is_none()
        || !dxf
            .table_end_records
            .contains_key(b"BLOCK_RECORD".as_slice())
    {
        return Ok(Err(FastAttempt::Fallback));
    }
    let is_table = match element {
        Placed::Model(e) => matches!(e.shape, Shape::Table(_)),
        Placed::Paper(e) => matches!(e.shape, Shape::Table(_)),
    };
    let (home, paper_target): (Home, Option<(u32, SheetId, PaperFrame)>) = match element {
        Placed::Model(_) => {
            if place != "space/0" {
                return Ok(Err(FastAttempt::Fallback));
            }
            (
                Home {
                    owner: state.single_tables.model_owner,
                    blocks: false,
                    paper: false,
                },
                None,
            )
        }
        Placed::Paper(_) => {
            let Some(sheet_idx) = state
                .sheet_places
                .iter()
                .position(|p| p == place)
                .and_then(|i| u32::try_from(i).ok())
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let Some(sheet) = state.sheets.get(sheet_idx as usize) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let Some(&frame) = state.sheet_frames.get(&sheet.id) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            (frame.home, Some((sheet_idx, sheet.id, frame)))
        }
    };
    let main_insert_before = if home.blocks {
        let Some(owner) = home.owner else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some(&end_rec) = dxf.block_endblk_records.get(&owner) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        end_rec
    } else {
        let Some(end_rec) = dxf.entities_end_record else {
            return Ok(Err(FastAttempt::Fallback));
        };
        end_rec
    };

    let seed = dxf_seed_from_values(dxf.header.handseed.as_deref());
    let next_h = next_handle_from(*cur_max_h, seed);
    let _ = parts.ensure_shell(state);
    let Some(work_shell) = parts.shell.as_ref() else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let blocks = BlockIndex::from_shell(work_shell, state.charset, cx)?;
    let born = build_born_for_live(
        state,
        work_shell,
        &parts.single_names,
        &parts.single_blocks,
        Target::Dxf,
        next_h,
    );
    let mut detail: Option<Diagnostic> = None;
    let built = {
        let ctx = PartsCtx {
            db: work_shell,
            dimension_styles: &state.dimension_styles,
            born: &born,
            charset: state.charset,
            encoder: born.encoder(),
            target: Target::Dxf,
            classes: entity_classes_for(state, true),
            dimension_xdata: &[],
        };
        match (element, paper_target) {
            (Placed::Model(el), None) => add_parts_with_ctx(
                &ctx,
                &blocks,
                &parts.anon_names,
                0,
                el,
                &InSpace(MODEL),
                home,
                edit_idx,
                &mut detail,
                cx,
            )?,
            (Placed::Paper(el), Some((_, sheet_id, frame))) => add_parts_with_ctx(
                &ctx,
                &blocks,
                &parts.anon_names,
                0,
                el,
                &OnSheet(sheet_id, frame),
                home,
                edit_idx,
                &mut detail,
                cx,
            )?,
            _ => None,
        }
    };
    let Some((main_rec, extra_recs, anon_lower)) = built else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(first_h) = born.next_handle() else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let mut all_recs = Vec::with_capacity(extra_recs.len() + 1);
    all_recs.push(main_rec);
    all_recs.extend(extra_recs);
    let Some((objects, _)) = materialize_born_records(all_recs, first_h) else {
        return Ok(Err(FastAttempt::Fallback));
    };

    let Some(&table_end_rec) = dxf.table_end_records.get(b"BLOCK_RECORD".as_slice()) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(blocks_end_rec) = dxf.blocks_end_record else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let space_id = next_block_space_id(work_shell);

    let mut main_info: Option<(u32, u64, Vec<u8>, Vec<Value>)> = None;
    let mut anon_record_handle: Option<u64> = None;
    let mut anon_exact_name: Option<String> = None;
    let mut block_pos: Option<usize> = None;
    let mut member_positions: Vec<usize> = Vec::new();
    let mut endblk_rec_id: Option<u32> = None;

    for (idx, mut obj) in objects.into_iter().enumerate() {
        let insert_before = if idx == 0 {
            main_insert_before
        } else if obj.kind == b"BLOCK_RECORD" {
            table_end_rec
        } else {
            blocks_end_rec
        };
        let Some(rec_id) = stage_dxf_born_record(
            dxf,
            &mut obj,
            insert_before,
            next_born_rec,
            cur_max_h,
            born_added,
        ) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let h = obj.handle().unwrap_or(0);
        if idx == 0 {
            main_info = Some((rec_id, h, obj.kind.clone(), obj.values.clone()));
            if obj.section != Section::Entities {
                parts.push_shell_object(state, Some(rec_id), obj, next_shell_pos, staged_shell_ops);
            }
        } else {
            if obj.kind == b"BLOCK_RECORD" {
                anon_record_handle = Some(h);
                if let Some(Data::Text(raw)) = obj.first(2) {
                    anon_exact_name = state.charset.decode(raw);
                }
            } else if obj.kind == b"ENDBLK" {
                endblk_rec_id = Some(rec_id);
            }
            let is_block = obj.kind == b"BLOCK";
            let is_member = obj.section == Section::Blocks
                && !matches!(obj.kind.as_slice(), b"BLOCK" | b"ENDBLK");
            let pos =
                parts.push_shell_object(state, Some(rec_id), obj, next_shell_pos, staged_shell_ops);
            if is_block {
                block_pos = Some(pos);
            } else if is_member {
                member_positions.push(pos);
            }
        }
    }

    let (
        Some((main_rec_id, main_h, main_kind, main_vals)),
        Some(anon_h),
        Some(exact_name),
        Some(b_pos),
        Some(eb_rec),
    ) = (
        main_info,
        anon_record_handle,
        anon_exact_name,
        block_pos,
        endblk_rec_id,
    )
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    block_endblk_added.push((anon_h, eb_rec));
    parts.anon_names.insert(anon_lower.clone());
    parts
        .single_names
        .entry(b"BLOCK_RECORD")
        .or_default()
        .insert(anon_lower.clone(), exact_name.clone());
    parts.single_blocks.insert(anon_lower.clone(), exact_name);
    parts.names_dirty = true;
    if is_table {
        parts.dxf_table_count_changed = true;
    }

    let Some(work_shell) = parts.shell.as_ref() else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(new_sym) =
        lift_single_symbol(state, work_shell, b_pos, &member_positions, space_id, cx)?
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let added_ids = symbol_element_ids(&parts.effective_symbols(state), None, &new_sym);
    parts.extra_symbols.push(new_sym.clone());
    parts.symbol_step.actions.push(SymbolAction::Add {
        sym: Box::new(new_sym),
        lower: anon_lower,
        added_ids,
    });
    let Some(work_shell) = parts.shell.as_ref() else {
        return Ok(Err(FastAttempt::Fallback));
    };

    if let Some((sheet_idx, sheet_id, frame)) = paper_target {
        if !home.blocks {
            model_ref_delta.push_non_plain_object(
                main_rec_id,
                &main_kind,
                &main_vals,
                state.charset,
                state.single_tables.model_owner,
                space_paper_owner(state),
                state.duplicate_handles_global,
                1,
            );
        }
        let Some(sheet) = state.sheets.get(sheet_idx as usize) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let planned_idx = sheet.elements.len()
            + sheet_plan
                .adds
                .iter()
                .filter(|(s, ..)| *s == sheet_idx)
                .count();
        let src_ref = Ref::at_record(u64::from(main_rec_id)).with_key(Key::Handle(main_h));
        let section = if home.blocks {
            Section::Blocks
        } else {
            Section::Entities
        };
        let Some((after_el, drafts)) = stage_lift_sheet_element_in(
            state,
            work_shell,
            section,
            sheet_id,
            planned_idx,
            frame,
            src_ref,
            Origin::Dxf {
                record: main_rec_id as usize,
            },
            None,
            &main_kind,
            main_vals,
            &[],
            None,
            cx,
        )?
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
            cx.report(stop.to_diagnostic());
            Error::Stopped(stop)
        })?;
        let elem_id = format!("{place}/h{main_h:X}");
        sheet_plan
            .adds
            .push((sheet_idx, elem_id.clone(), after_el, main_h, drafts));
        Ok(Ok(Applied {
            id: Some(elem_id),
            hash: Some(hash),
        }))
    } else {
        touched_model.push((main_kind.clone(), main_vals.clone()));
        model_ref_delta.push_non_plain_object(
            main_rec_id,
            &main_kind,
            &main_vals,
            state.charset,
            state.single_tables.model_owner,
            space_paper_owner(state),
            state.duplicate_handles_global,
            1,
        );
        let Some((lifted, after_el)) = stage_lift_model_entity_in(
            state,
            work_shell,
            main_rec_id,
            Origin::Dxf {
                record: main_rec_id as usize,
            },
            Some(main_h),
            true,
            true,
            &main_kind,
            main_vals,
            &[],
            None,
            cx,
        )?
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
            cx.report(stop.to_diagnostic());
            Error::Stopped(stop)
        })?;
        row_actions.push(StagedRowAction::Born { lifted });
        Ok(Ok(Applied {
            id: Some(format!("space/0/h{main_h:X}")),
            hash: Some(hash),
        }))
    }
}

/// DWG で新しく足した匿名ブロックの、再読み込み後に付く一意な名前（`*D<n>`・`*T<n>`）を求める
fn dwg_next_anon_name(
    work_shell: &AcadDb,
    model_owner: Option<u64>,
    paper_owner: Option<u64>,
    prefix: &str,
    charset: crate::charset::Charset,
) -> String {
    let mut number = 0usize;
    let mut reserved = BTreeSet::new();
    for obj in work_shell.objects() {
        if obj.section != Section::Tables || obj.kind != b"BLOCK_RECORD" {
            continue;
        }
        let h = obj.handle();
        if h.is_some() && (h == model_owner || h == paper_owner) {
            continue;
        }
        number = number.saturating_add(1);
        if let Some(Data::Text(raw)) = obj.first(2)
            && let Some(name) = charset.decode(raw)
        {
            reserved.insert(name.to_ascii_lowercase());
        }
    }
    let mut n = number;
    loop {
        let candidate = format!("{prefix}{n}");
        if !reserved.contains(&candidate.to_ascii_lowercase()) {
            return candidate;
        }
        n = n.saturating_add(1);
    }
}

/// DWG で `BLOCK_RECORD` から `BLOCK` へ移すフィールド（`dwg/objects.rs::to_blocks` と同じ）
const DWG_BLOCK_FIELDS: [i16; 5] = [1, 10, 20, 30, 70];

fn dwg_split_block_fields(values: &mut Vec<Value>) -> Vec<Value> {
    let mut flags = false;
    let mut moved = Vec::new();
    let mut kept = Vec::with_capacity(values.len());
    for v in values.drain(..) {
        let first_70 = v.code != 70 || !flags;
        flags |= v.code == 70;
        if first_70 && DWG_BLOCK_FIELDS.contains(&v.code) {
            moved.push(v);
        } else {
            kept.push(v);
        }
    }
    *values = kept;
    moved
}

/// DWG でハンドル `h` の既存または既追加レコードの型番号を引く
fn dwg_lookup_type_code(
    dwg: &DwgLiveBacking,
    born_diffs: &[(u32, Option<DwgBornRecord>, DwgBornRecord)],
    h: u64,
) -> Option<u16> {
    if let Some(tc) = dwg.single.base_type_code(&dwg.base_file, h) {
        return Some(tc);
    }
    for (_, _, b) in born_diffs.iter().rev() {
        if b.handle == h {
            return DwgSingle::table_type_code(&b.kind);
        }
    }
    for b in dwg.born.values() {
        if b.handle == h {
            return DwgSingle::table_type_code(&b.kind);
        }
    }
    None
}

fn dwg_is_alive_handle(
    dwg: &DwgLiveBacking,
    removed_records: &[u32],
    born_diffs: &[(u32, Option<DwgBornRecord>, DwgBornRecord)],
    h: u64,
) -> bool {
    if let Some(r) = dwg.single.record_of_handle(h) {
        let r_u32 = r as u32;
        if !dwg.gone.contains(&r_u32) && !removed_records.contains(&r_u32) {
            return true;
        }
    }
    for (rec_id, b) in &dwg.born {
        if b.handle == h && !dwg.gone.contains(rec_id) && !removed_records.contains(rec_id) {
            return true;
        }
    }
    born_diffs
        .iter()
        .any(|(rec_id, _, b)| b.handle == h && !removed_records.contains(rec_id))
}

fn dwg_has_mtext_in_born(
    dwg: &DwgLiveBacking,
    born_diffs: &[(u32, Option<DwgBornRecord>, DwgBornRecord)],
    removed_records: &[u32],
    h: u64,
) -> bool {
    for (rec_id, b) in &dwg.born {
        if b.handle == h
            && b.kind == b"MTEXT"
            && !dwg.gone.contains(rec_id)
            && !removed_records.contains(rec_id)
        {
            return true;
        }
    }
    born_diffs.iter().any(|(rec_id, _, b)| {
        b.handle == h && b.kind == b"MTEXT" && !removed_records.contains(rec_id)
    })
}

/// DWG で寸法・表（モデル空間・用紙空間共通）を新規追加する
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_parts_add_dwg(
    state: &LiveState,
    dwg: &DwgLiveBacking,
    parts: &mut PartsWork,
    edit_idx: usize,
    place: &str,
    element: &Placed,
    cur_seed: &mut Option<u64>,
    step_new_seed: &mut Option<u64>,
    cur_max_h: &mut Option<u64>,
    next_born_rec: &mut u32,
    next_shell_pos: &mut usize,
    step_added: &mut Vec<(u64, Vec<u8>, Option<u64>)>,
    step_control_ops: &mut Vec<DwgControlOp>,
    step_table_name_ops: &mut Vec<DwgTableNameOp>,
    born_diffs: &mut Vec<(u32, Option<DwgBornRecord>, DwgBornRecord)>,
    removed_records: &[u32],
    staged_shell_ops: &mut Vec<ShellOp>,
    row_actions: &mut Vec<StagedRowAction>,
    sheet_plan: &mut StagedSheetPlan,
    model_ref_delta: &mut ModelRefDelta,
    cx: &mut Cx<'_>,
) -> Result<Result<Applied, FastAttempt>, Error> {
    if state.catalog.has_implicit {
        return Ok(Err(FastAttempt::Fallback));
    }
    let Some(seed_val) = *cur_seed else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let (home, paper_target): (Home, Option<(u32, SheetId, PaperFrame)>) = match element {
        Placed::Model(_) => {
            if place != "space/0" {
                return Ok(Err(FastAttempt::Fallback));
            }
            (
                Home {
                    owner: state.single_tables.model_owner,
                    blocks: false,
                    paper: false,
                },
                None,
            )
        }
        Placed::Paper(_) => {
            let Some(sheet_idx) = state
                .sheet_places
                .iter()
                .position(|p| p == place)
                .and_then(|i| u32::try_from(i).ok())
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let Some(sheet) = state.sheets.get(sheet_idx as usize) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let Some(&frame) = state.sheet_frames.get(&sheet.id) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            (frame.home, Some((sheet_idx, sheet.id, frame)))
        }
    };
    let next_h = next_handle_from(*cur_max_h, Some(seed_val));
    let _ = parts.ensure_shell(state);
    let Some(work_shell) = parts.shell.as_ref() else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let blocks = BlockIndex::from_shell(work_shell, state.charset, cx)?;
    let born = build_born_for_live(
        state,
        work_shell,
        &parts.single_names,
        &parts.single_blocks,
        Target::Dwg(Some(seed_val)),
        next_h,
    );
    let mut detail: Option<Diagnostic> = None;
    let built = {
        let ctx = PartsCtx {
            db: work_shell,
            dimension_styles: &state.dimension_styles,
            born: &born,
            charset: state.charset,
            encoder: born.encoder(),
            target: Target::Dwg(Some(seed_val)),
            classes: entity_classes_for(state, false),
            dimension_xdata: &[],
        };
        match (element, paper_target) {
            (Placed::Model(el), None) => add_parts_with_ctx(
                &ctx,
                &blocks,
                &parts.anon_names,
                0,
                el,
                &InSpace(MODEL),
                home,
                edit_idx,
                &mut detail,
                cx,
            )?,
            (Placed::Paper(el), Some((_, sheet_id, frame))) => add_parts_with_ctx(
                &ctx,
                &blocks,
                &parts.anon_names,
                0,
                el,
                &OnSheet(sheet_id, frame),
                home,
                edit_idx,
                &mut detail,
                cx,
            )?,
            _ => None,
        }
    };
    let Some((main_rec, extra_recs, _)) = built else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(first_h) = born.next_handle() else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let prefix = match element {
        Placed::Model(e) => match e.shape {
            Shape::Dimension(_) => "*D",
            Shape::Table(_) => "*T",
            _ => return Ok(Err(FastAttempt::Fallback)),
        },
        Placed::Paper(e) => match e.shape {
            Shape::Dimension(_) => "*D",
            Shape::Table(_) => "*T",
            _ => return Ok(Err(FastAttempt::Fallback)),
        },
    };
    let mut all_recs = Vec::with_capacity(extra_recs.len() + 1);
    all_recs.push(main_rec);
    all_recs.extend(extra_recs);
    let Some((objects, _)) = materialize_born_records(all_recs, first_h) else {
        return Ok(Err(FastAttempt::Fallback));
    };

    let (batch, dwg_anon_name, space_id) = {
        let empty_rep = BTreeMap::new();
        let empty_rem = BTreeSet::new();
        let Some(batch) = dwg.single.encode_born_objects(
            &dwg.base_file,
            work_shell,
            &empty_rep,
            &empty_rem,
            &objects,
            seed_val,
            |h| dwg_has_mtext_in_born(dwg, born_diffs, removed_records, h),
            |h| dwg_lookup_type_code(dwg, born_diffs, h),
            |h| dwg_is_alive_handle(dwg, removed_records, born_diffs, h),
        ) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if batch.records.len() != objects.len() {
            return Ok(Err(FastAttempt::Fallback));
        }
        let anon_name = dwg_next_anon_name(
            work_shell,
            state.single_tables.model_owner,
            space_paper_owner(state),
            prefix,
            state.charset,
        );
        let sp = next_block_space_id(work_shell);
        (batch, anon_name, sp)
    };
    let Some(anon_record_handle) = objects.get(1).and_then(Object::handle) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(br_tc) = DwgSingle::table_type_code(b"BLOCK_RECORD") else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let anon_name_bytes = dwg_anon_name.as_bytes().to_vec();
    let name_op = DwgTableNameOp {
        type_code: br_tc,
        handle: anon_record_handle,
        before: None,
        after: Some(anon_name_bytes),
    };
    parts.ensure_dwg_tables(dwg).apply_op(&name_op);
    step_table_name_ops.push(name_op);
    for op in &batch.control_ops {
        step_control_ops.push(*op);
    }
    *cur_seed = Some(batch.next_seed);
    *step_new_seed = Some(batch.next_seed);

    let mut main_info: Option<(u32, u64, Vec<u8>, Vec<Value>)> = None;
    let mut moved_block_fields: Vec<Value> = Vec::new();
    let mut block_pos: Option<usize> = None;
    let mut member_positions: Vec<usize> = Vec::new();

    for (idx, (orig_obj, (bh, benc, adopt_block))) in
        objects.into_iter().zip(batch.records).enumerate()
    {
        let decoded =
            dwg.single
                .decode_encoded_with_tables(parts.dwg_tables.as_ref(), bh, &benc, cx)?;
        let Some((mut dec_kind, _, mut dec_vals)) = decoded else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if dec_kind.is_empty() {
            dec_kind = orig_obj.kind.clone();
        }
        let control_op = batch
            .control_ops
            .iter()
            .find(|op| op.entry_handle == bh)
            .map(|op| (op.control_handle, op.type_code));
        let rec_id = *next_born_rec;
        *next_born_rec = next_born_rec.saturating_add(1);
        *cur_max_h = Some(cur_max_h.map_or(bh, |m| m.max(bh)));

        step_added.push((bh, benc.clone(), adopt_block));
        let section = orig_obj.section.clone();
        born_diffs.push((
            rec_id,
            None,
            DwgBornRecord {
                handle: bh,
                kind: dec_kind.clone(),
                section: section.clone(),
                values: dec_vals.clone(),
                encoded: benc,
                adopt_block,
                control_op,
            },
        ));

        if idx == 0 {
            main_info = Some((rec_id, bh, dec_kind.clone(), dec_vals.clone()));
            if section != Section::Entities {
                let shell_obj = Object {
                    kind: dec_kind,
                    section,
                    values: dec_vals,
                    origin: Origin::New,
                };
                parts.push_shell_object(
                    state,
                    Some(rec_id),
                    shell_obj,
                    next_shell_pos,
                    staged_shell_ops,
                );
            }
        } else {
            if dec_kind == b"BLOCK_RECORD" {
                if let Some(slot) = dec_vals.iter_mut().find(|v| v.code == 2) {
                    slot.data = Data::Text(dwg_anon_name.as_bytes().to_vec());
                }
                moved_block_fields = dwg_split_block_fields(&mut dec_vals);
            } else if dec_kind == b"BLOCK" {
                dec_vals.extend(moved_block_fields.iter().cloned());
            }
            let is_block = dec_kind == b"BLOCK";
            let is_member =
                section == Section::Blocks && !matches!(dec_kind.as_slice(), b"BLOCK" | b"ENDBLK");
            let shell_obj = Object {
                kind: dec_kind,
                section,
                values: dec_vals,
                origin: Origin::New,
            };
            let pos = parts.push_shell_object(
                state,
                Some(rec_id),
                shell_obj,
                next_shell_pos,
                staged_shell_ops,
            );
            if is_block {
                block_pos = Some(pos);
            } else if is_member {
                member_positions.push(pos);
            }
        }
    }

    let (Some((main_rec_id, main_h, main_kind, main_vals)), Some(b_pos)) = (main_info, block_pos)
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let dwg_anon_lower = dwg_anon_name.to_lowercase();
    parts.anon_names.insert(dwg_anon_lower.clone());
    parts
        .single_names
        .entry(b"BLOCK_RECORD")
        .or_default()
        .insert(dwg_anon_lower.clone(), dwg_anon_name.clone());
    parts
        .single_blocks
        .insert(dwg_anon_lower.clone(), dwg_anon_name);
    parts.names_dirty = true;

    let Some(work_shell) = parts.shell.as_ref() else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(new_sym) =
        lift_single_symbol(state, work_shell, b_pos, &member_positions, space_id, cx)?
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let added_ids = symbol_element_ids(&parts.effective_symbols(state), None, &new_sym);
    parts.extra_symbols.push(new_sym.clone());
    parts.symbol_step.actions.push(SymbolAction::Add {
        sym: Box::new(new_sym),
        lower: dwg_anon_lower,
        added_ids,
    });
    let Some(work_shell) = parts.shell.as_ref() else {
        return Ok(Err(FastAttempt::Fallback));
    };

    if let Some((sheet_idx, sheet_id, frame)) = paper_target {
        if !home.blocks {
            model_ref_delta.push_non_plain_object(
                main_rec_id,
                &main_kind,
                &main_vals,
                state.charset,
                state.single_tables.model_owner,
                space_paper_owner(state),
                state.duplicate_handles_global,
                1,
            );
        }
        let Some(sheet) = state.sheets.get(sheet_idx as usize) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let planned_idx = sheet.elements.len()
            + sheet_plan
                .adds
                .iter()
                .filter(|(s, ..)| *s == sheet_idx)
                .count();
        let src_ref = Ref::default().with_key(Key::Handle(main_h));
        let section = if home.blocks {
            Section::Blocks
        } else {
            Section::Entities
        };
        let Some((after_el, drafts)) = stage_lift_sheet_element_in(
            state,
            work_shell,
            section,
            sheet_id,
            planned_idx,
            frame,
            src_ref,
            Origin::New,
            None,
            &main_kind,
            main_vals,
            &[],
            None,
            cx,
        )?
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
            cx.report(stop.to_diagnostic());
            Error::Stopped(stop)
        })?;
        let elem_id = format!("{place}/h{main_h:X}");
        sheet_plan
            .adds
            .push((sheet_idx, elem_id.clone(), after_el, main_h, drafts));
        Ok(Ok(Applied {
            id: Some(elem_id),
            hash: Some(hash),
        }))
    } else {
        model_ref_delta.push_non_plain_object(
            main_rec_id,
            &main_kind,
            &main_vals,
            state.charset,
            state.single_tables.model_owner,
            space_paper_owner(state),
            state.duplicate_handles_global,
            1,
        );
        let Some((lifted, after_el)) = stage_lift_model_entity_in(
            state,
            work_shell,
            main_rec_id,
            Origin::New,
            Some(main_h),
            true,
            true,
            &main_kind,
            main_vals,
            &[],
            None,
            cx,
        )?
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
            cx.report(stop.to_diagnostic());
            Error::Stopped(stop)
        })?;
        row_actions.push(StagedRowAction::Born { lifted });
        Ok(Ok(Applied {
            id: Some(format!("space/0/h{main_h:X}")),
            hash: Some(hash),
        }))
    }
}

/// モデル空間の寸法・表に対する `Transform` / `Replace` を検証し、遅延再構築または DWG 単独移動へ振り分ける
#[allow(clippy::too_many_arguments)]
pub(super) fn check_model_parts_edit(
    state: &LiveState,
    edit_idx: usize,
    edit: &Edit,
    target: &Seen,
    single_edit: bool,
    cx: &mut Cx<'_>,
) -> Result<Result<DeferredPartsRebuild, FastAttempt>, Error> {
    if state.catalog.has_implicit {
        return Ok(Err(FastAttempt::Fallback));
    }
    let (row_id, row, was) = match check_target_own_notes(state, target, single_edit, cx)? {
        Ok(found) => found,
        Err(fb) => return Ok(Err(fb)),
    };
    let (new_shape, transformed) = match edit {
        Edit::Transform { transform, .. } => {
            let Some(shape) = geom_transform::transform(&was.shape, transform) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            (shape, Some(*transform))
        }
        Edit::Replace { element, .. } => {
            let Placed::Model(el) = element.as_ref() else {
                return Ok(Err(FastAttempt::Fallback));
            };
            if el.layer != was.layer || el.style != was.style {
                return Ok(Err(FastAttempt::Fallback));
            }
            (el.shape.clone(), None)
        }
        _ => return Ok(Err(FastAttempt::Fallback)),
    };
    Ok(Ok(DeferredPartsRebuild::Model {
        edit_idx,
        row_id,
        row,
        was,
        new_shape,
        transformed,
    }))
}

/// 用紙空間の寸法・表に対する `Transform` / `Replace` を検証し、遅延再構築として登録する
#[allow(clippy::too_many_arguments)]
pub(super) fn check_paper_parts_edit(
    state: &LiveState,
    edit_idx: usize,
    edit: &Edit,
    target: &Seen,
    single_edit: bool,
    cx: &mut Cx<'_>,
) -> Result<Result<DeferredPartsRebuild, FastAttempt>, Error> {
    let (sheet_idx, elem_idx, sheet_id, frame, handle, was) =
        match check_sheet_element_seen_for_parts(state, target, single_edit, cx)? {
            Ok(found) => found,
            Err(fb) => return Ok(Err(fb)),
        };
    let (new_shape, transformed) = match edit {
        Edit::Transform { transform, .. } => {
            let Some(shape) = geom_transform::transform(&was.shape, transform) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            (shape, Some(*transform))
        }
        Edit::Replace { element, .. } => {
            let Placed::Paper(el) = element.as_ref() else {
                return Ok(Err(FastAttempt::Fallback));
            };
            if el.layer != was.layer || el.style != was.style {
                return Ok(Err(FastAttempt::Fallback));
            }
            (el.shape.clone(), None)
        }
        _ => return Ok(Err(FastAttempt::Fallback)),
    };
    Ok(Ok(DeferredPartsRebuild::Paper {
        edit_idx,
        sheet_idx,
        elem_idx,
        sheet_id,
        frame,
        handle,
        was,
        new_shape,
        transformed,
    }))
}

fn remap_table_style_dxf<P: Clone>(
    dxf: &DxfLiveBacking,
    was: &zumen_drawing::Table<P>,
    new: &zumen_drawing::Table<P>,
) -> zumen_drawing::Table<P> {
    let mut out = was.clone();
    if out.style != new.style
        && let Some(style) = &mut out.style
        && let Some(mapper) = dxf.record_mapper()
    {
        mapper.remap_ref(style);
    }
    out
}

fn remap_table_style_dwg<P: Clone>(
    dwg: &DwgLiveBacking,
    was: &zumen_drawing::Table<P>,
    new: &zumen_drawing::Table<P>,
    cx: &mut Cx<'_>,
) -> Result<zumen_drawing::Table<P>, Error> {
    let mut out = was.clone();
    if out.style != new.style
        && let Some(style) = &mut out.style
        && let Some(mapper) = dwg.source_mapper(cx)?
    {
        mapper.remap_ref(style);
    }
    Ok(out)
}

/// DWG で移動だけの `ACAD_TABLE` であればブロック再構築なしで 1 レコード更新する
#[allow(clippy::too_many_arguments)]
pub(super) fn try_stage_dwg_moved_table(
    state: &LiveState,
    dwg: &DwgLiveBacking,
    parts: &PartsWork,
    rebuild: &DeferredPartsRebuild,
    step_updated: &mut Vec<UpdatedDwgRecord>,
    patched_diffs: &mut Vec<(u32, Option<DwgRecordPatch>, DwgRecordPatch)>,
    born_diffs: &mut Vec<(u32, Option<DwgBornRecord>, DwgBornRecord)>,
    row_actions: &mut Vec<StagedRowAction>,
    sheet_plan: &mut StagedSheetPlan,
    model_ref_delta: &mut ModelRefDelta,
    cx: &mut Cx<'_>,
) -> Result<Result<Option<Applied>, FastAttempt>, Error> {
    if state.single_tables.version.as_slice() < b"AC1015" {
        return Ok(Ok(None));
    }
    match rebuild {
        DeferredPartsRebuild::Model {
            row_id,
            row,
            was,
            new_shape,
            transformed,
            ..
        } => {
            let (Shape::Table(old_t), Shape::Table(new_t)) = (&was.shape, new_shape) else {
                return Ok(Ok(None));
            };
            let Some((kind_vec, _, cur_enc, old_vals)) = dwg.current_record_data(row.record, cx)?
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let obj = Object {
                kind: kind_vec.clone(),
                section: Section::Entities,
                values: old_vals.clone(),
                origin: Origin::Dwg { offset: 0, end: 0 },
            };
            let frame = InSpace(MODEL);
            let old_t_remapped = remap_table_style_dwg(dwg, old_t, new_t, cx)?;
            let Some(mut new_vals) = moved_table_values(&obj, &old_t_remapped, new_t, &frame)
            else {
                return Ok(Ok(None));
            };
            if let Some(affine) = transformed
                && moving_xdata(&obj).is_some()
                && carried(&mut new_vals, &frame.affine(affine)).is_none()
            {
                return Ok(Err(FastAttempt::Fallback));
            }
            let Some(new_enc) = dwg.single.encode_record_edit_with_tables(
                parts.dwg_tables.as_ref(),
                &cur_enc,
                Section::Entities,
                &kind_vec,
                &old_vals,
                &new_vals,
            ) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let Some((_, _, settled_vals)) = dwg.single.decode_encoded_with_tables(
                parts.dwg_tables.as_ref(),
                row.handle,
                &new_enc,
                cx,
            )?
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            record_dwg_diff(
                dwg,
                row.record,
                row.handle,
                &kind_vec,
                Section::Entities,
                settled_vals.clone(),
                new_enc,
                patched_diffs,
                born_diffs,
            );
            step_updated.push((
                row.handle,
                Section::Entities,
                kind_vec.clone(),
                old_vals.clone(),
                new_vals,
            ));
            let db_ref: &AcadDb = parts.shell.as_ref().unwrap_or(&state.shell_db);
            let Some((lifted, after_el)) = stage_lift_model_entity_in(
                state,
                db_ref,
                row.record,
                row_origin(row),
                row.raw_handle(),
                row.flags & ROW_UNIQUE_HANDLE != 0,
                row.flags & ROW_BORN != 0,
                &kind_vec,
                settled_vals.clone(),
                &[],
                None,
                cx,
            )?
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            if row.kind == LiveKind::General {
                model_ref_delta.push_non_plain_object(
                    row.record,
                    &kind_vec,
                    &old_vals,
                    state.charset,
                    state.single_tables.model_owner,
                    space_paper_owner(state),
                    state.duplicate_handles_global,
                    -1,
                );
            }
            model_ref_delta.push_non_plain_object(
                row.record,
                &kind_vec,
                &settled_vals,
                state.charset,
                state.single_tables.model_owner,
                space_paper_owner(state),
                state.duplicate_handles_global,
                1,
            );
            let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
                cx.report(stop.to_diagnostic());
                Error::Stopped(stop)
            })?;
            row_actions.push(StagedRowAction::Update {
                row_id: *row_id,
                lifted,
            });
            Ok(Ok(Some(Applied {
                id: Some(format!("space/0/h{:X}", row.handle)),
                hash: Some(hash),
            })))
        }
        DeferredPartsRebuild::Paper {
            sheet_idx,
            elem_idx,
            sheet_id,
            frame,
            handle,
            was,
            new_shape,
            transformed,
            ..
        } => {
            let (Shape::Table(old_t), Shape::Table(new_t)) = (&was.shape, new_shape) else {
                return Ok(Ok(None));
            };
            let Some(rec_u32) = dwg_record_of_source(dwg, *handle) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let section = if frame.home.blocks {
                Section::Blocks
            } else {
                Section::Entities
            };
            let Some((kind_vec, _, cur_enc, old_vals)) = dwg.current_record_data(rec_u32, cx)?
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let obj = Object {
                kind: kind_vec.clone(),
                section: section.clone(),
                values: old_vals.clone(),
                origin: Origin::Dwg { offset: 0, end: 0 },
            };
            let on_sheet = OnSheet(*sheet_id, *frame);
            let old_t_remapped = remap_table_style_dwg(dwg, old_t, new_t, cx)?;
            let Some(new_vals) = moved_table_values(&obj, &old_t_remapped, new_t, &on_sheet) else {
                return Ok(Ok(None));
            };
            if transformed.is_some() && moving_xdata(&obj).is_some() {
                return Ok(Err(FastAttempt::Fallback));
            }
            let Some(new_enc) = dwg.single.encode_record_edit_with_tables(
                parts.dwg_tables.as_ref(),
                &cur_enc,
                section.clone(),
                &kind_vec,
                &old_vals,
                &new_vals,
            ) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let Some((_, _, settled_vals)) = dwg.single.decode_encoded_with_tables(
                parts.dwg_tables.as_ref(),
                *handle,
                &new_enc,
                cx,
            )?
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            record_dwg_diff(
                dwg,
                rec_u32,
                *handle,
                &kind_vec,
                section.clone(),
                settled_vals.clone(),
                new_enc,
                patched_diffs,
                born_diffs,
            );
            step_updated.push((
                *handle,
                section.clone(),
                kind_vec.clone(),
                old_vals.clone(),
                new_vals,
            ));
            let db_ref: &AcadDb = parts.shell.as_ref().unwrap_or(&state.shell_db);
            let origin = if rec_u32 < dwg.source_records()
                && let Some((_, _, _, span)) = dwg.base_file.entry_summary(rec_u32 as usize)
            {
                Origin::Dwg {
                    offset: span.start,
                    end: span.end,
                }
            } else {
                Origin::New
            };
            let Some((after_el, drafts)) = stage_lift_sheet_element_in(
                state,
                db_ref,
                section,
                *sheet_id,
                *elem_idx as usize,
                *frame,
                was.source.clone(),
                origin,
                Some(&was.shape),
                &kind_vec,
                settled_vals.clone(),
                &[],
                None,
                cx,
            )?
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            if !frame.home.blocks {
                model_ref_delta.push_non_plain_object(
                    rec_u32,
                    &kind_vec,
                    &old_vals,
                    state.charset,
                    state.single_tables.model_owner,
                    space_paper_owner(state),
                    state.duplicate_handles_global,
                    -1,
                );
                model_ref_delta.push_non_plain_object(
                    rec_u32,
                    &kind_vec,
                    &settled_vals,
                    state.charset,
                    state.single_tables.model_owner,
                    space_paper_owner(state),
                    state.duplicate_handles_global,
                    1,
                );
            }
            let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
                cx.report(stop.to_diagnostic());
                Error::Stopped(stop)
            })?;
            let place = state
                .sheet_places
                .get(*sheet_idx as usize)
                .cloned()
                .unwrap_or_else(|| format!("sheet/{}", sheet_id.0));
            sheet_plan
                .edits
                .push((*sheet_idx, *elem_idx, was.clone(), after_el, drafts));
            Ok(Ok(Some(Applied {
                id: Some(format!("{place}/h{handle:X}")),
                hash: Some(hash),
            })))
        }
    }
}

/// DXF で遅延していた寸法・表の匿名ブロック再構築を一括でステージする
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_deferred_rebuilds_dxf(
    state: &LiveState,
    dxf: &DxfLiveBacking,
    parts: &mut PartsWork,
    rebuilds: Vec<DeferredPartsRebuild>,
    cur_max_h: &mut Option<u64>,
    next_born_rec: &mut u32,
    next_shell_pos: &mut usize,
    record_ops: &mut Vec<DxfRecordOp>,
    born_added: &mut Vec<(u32, OverlayRecord, Vec<Value>)>,
    removed_records: &mut Vec<u32>,
    block_endblk_added: &[(u64, u32)],
    touched_model: &mut Vec<(Vec<u8>, Vec<Value>)>,
    staged_shell_ops: &mut Vec<ShellOp>,
    staged_removed_shell: &mut BTreeSet<usize>,
    row_actions: &mut Vec<StagedRowAction>,
    sheet_plan: &mut StagedSheetPlan,
    model_ref_delta: &mut ModelRefDelta,
    applied_out: &mut [Applied],
    cx: &mut Cx<'_>,
) -> Result<Result<(), FastAttempt>, Error> {
    if rebuilds.is_empty() {
        return Ok(Ok(()));
    }
    let _ = parts.ensure_shell(state);
    let seed = dxf_seed_from_values(dxf.header.handseed.as_deref());

    for rebuild in rebuilds {
        let eff_refs = effective_model_refs(state, model_ref_delta);
        let Some(work_shell) = parts.shell.as_ref() else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let blocks = BlockIndex::from_shell(work_shell, state.charset, cx)?;
        let next_h = next_handle_from(*cur_max_h, seed);
        let born = build_born_for_live(
            state,
            work_shell,
            &parts.single_names,
            &parts.single_blocks,
            Target::Dxf,
            next_h,
        );

        let (
            edit_idx,
            main_rec,
            main_handle,
            entity_rec_opt,
            entity_shell_pos_opt,
            is_model,
            main_section,
            src_ref,
            block_name,
            prefix,
            same_shape,
        ) = match &rebuild {
            DeferredPartsRebuild::Model {
                edit_idx,
                row,
                was,
                new_shape,
                ..
            } => {
                let (bn, pref) = match (&was.shape, new_shape) {
                    (Shape::Dimension(d), Shape::Dimension(_)) => match d.block.as_deref() {
                        Some(n) => (n.to_owned(), "*d"),
                        None => return Ok(Err(FastAttempt::Fallback)),
                    },
                    (Shape::Table(t), Shape::Table(_)) => match t.drawn.as_ref() {
                        Some(k) if k.namespace == BLOCK => (k.name.clone(), "*t"),
                        _ => return Ok(Err(FastAttempt::Fallback)),
                    },
                    _ => return Ok(Err(FastAttempt::Fallback)),
                };
                (
                    *edit_idx,
                    row.record,
                    row.handle,
                    Some(row.record),
                    None,
                    true,
                    Section::Entities,
                    was.source.clone(),
                    bn,
                    pref,
                    was.shape == *new_shape,
                )
            }
            DeferredPartsRebuild::Paper {
                edit_idx,
                frame,
                handle,
                was,
                new_shape,
                ..
            } => {
                let Some(rec_u32) = dxf_record_of_source(dxf, &was.source) else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                let (ent_rec, ent_pos, sec) = if frame.home.blocks {
                    let Some(&pos) = state.shell_pos_by_record.get(&rec_u32) else {
                        return Ok(Err(FastAttempt::Fallback));
                    };
                    (None, Some(pos), Section::Blocks)
                } else {
                    (Some(rec_u32), None, Section::Entities)
                };
                let (bn, pref) = match (&was.shape, new_shape) {
                    (Shape::Dimension(d), Shape::Dimension(_)) => match d.block.as_deref() {
                        Some(n) => (n.to_owned(), "*d"),
                        None => return Ok(Err(FastAttempt::Fallback)),
                    },
                    (Shape::Table(t), Shape::Table(_)) => match t.drawn.as_ref() {
                        Some(k) if k.namespace == BLOCK => (k.name.clone(), "*t"),
                        _ => return Ok(Err(FastAttempt::Fallback)),
                    },
                    _ => return Ok(Err(FastAttempt::Fallback)),
                };
                (
                    *edit_idx,
                    rec_u32,
                    *handle,
                    ent_rec,
                    ent_pos,
                    false,
                    sec,
                    was.source.clone(),
                    bn,
                    pref,
                    was.shape == *new_shape,
                )
            }
        };

        let Some((kind_vec, old_vals)) = dxf.decode_current(main_rec, b"DIMENSION") else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if same_shape {
            // 無変化の置き換え: ブロックは作り直さず今のハッシュを返す
            let hash = match &rebuild {
                DeferredPartsRebuild::Model { was, .. } => Hash::element_checked(was, cx),
                DeferredPartsRebuild::Paper { was, .. } => Hash::element_checked(was, cx),
            }
            .map_err(|stop| {
                cx.report(stop.to_diagnostic());
                Error::Stopped(stop)
            })?;
            let id = match &rebuild {
                DeferredPartsRebuild::Model { .. } => format!("space/0/h{main_handle:X}"),
                DeferredPartsRebuild::Paper {
                    sheet_idx,
                    sheet_id,
                    ..
                } => {
                    let place = state
                        .sheet_places
                        .get(*sheet_idx as usize)
                        .cloned()
                        .unwrap_or_else(|| format!("sheet/{}", sheet_id.0));
                    format!("{place}/h{main_handle:X}")
                }
            };
            if let Some(slot) = applied_out.get_mut(edit_idx) {
                *slot = Applied {
                    id: Some(id),
                    hash: Some(hash),
                };
            }
            continue;
        }

        let Some((record_handle, block_pos, members_slice)) = blocks.locate_live(
            &eff_refs,
            entity_rec_opt,
            entity_shell_pos_opt,
            &block_name,
            prefix,
        ) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if !parts.rebuilt_blocks.insert(record_handle) {
            return Ok(Err(FastAttempt::Fallback));
        }
        let lower_block = block_name.to_lowercase();
        let Some(sym_idx) = find_symbol_index(state, parts, &lower_block) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some(old_sym) = parts
            .effective_symbols(state)
            .get(sym_idx as usize)
            .copied()
            .cloned()
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if state
            .non_model_drafts
            .iter()
            .any(|d| matches!(d.at, Position::Model { space, .. } if space == old_sym.space.id))
        {
            return Ok(Err(FastAttempt::Fallback));
        }

        let members: Vec<usize> = members_slice.to_vec();
        let mut removals = BTreeSet::new();
        {
            let Some(work_shell) = parts.shell.as_ref() else {
                return Ok(Err(FastAttempt::Fallback));
            };
            for &member_pos in &members {
                let Some(member_obj) = work_shell.objects().get(member_pos) else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                let Some(skip) = entity_removal(work_shell, member_pos, member_obj, cx, &src_ref)?
                else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                removals.extend(skip);
            }
        }
        let main_obj = Object {
            kind: kind_vec.clone(),
            section: main_section.clone(),
            values: old_vals.clone(),
            origin: Origin::Dxf {
                record: main_rec as usize,
            },
        };
        let built = {
            let Some(work_shell) = parts.shell.as_ref() else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let ctx = PartsCtx {
                db: work_shell,
                dimension_styles: &state.dimension_styles,
                born: &born,
                charset: state.charset,
                encoder: born.encoder(),
                target: Target::Dxf,
                classes: entity_classes_for(state, true),
                dimension_xdata: &[],
            };
            match &rebuild {
                DeferredPartsRebuild::Model {
                    was,
                    new_shape,
                    transformed,
                    ..
                } => match (&was.shape, new_shape) {
                    (Shape::Dimension(od), Shape::Dimension(nd)) => plan_dimension(
                        &ctx,
                        &blocks,
                        &main_obj,
                        od,
                        nd,
                        record_handle,
                        &InSpace(MODEL),
                        false,
                        transformed.as_ref(),
                        0,
                        false,
                        cx,
                        &was.source,
                    )?,
                    (Shape::Table(ot), Shape::Table(nt)) => {
                        let ot_remapped = remap_table_style_dxf(dxf, ot, nt);
                        plan_table(
                            &ctx,
                            &blocks,
                            &main_obj,
                            &ot_remapped,
                            nt,
                            record_handle,
                            &InSpace(MODEL),
                            0,
                            false,
                            cx,
                            &was.source,
                        )?
                    }
                    _ => None,
                },
                DeferredPartsRebuild::Paper {
                    sheet_id,
                    frame,
                    was,
                    new_shape,
                    transformed,
                    ..
                } => {
                    let on_sheet = OnSheet(*sheet_id, *frame);
                    match (&was.shape, new_shape) {
                        (Shape::Dimension(od), Shape::Dimension(nd)) => plan_dimension(
                            &ctx,
                            &blocks,
                            &main_obj,
                            od,
                            nd,
                            record_handle,
                            &on_sheet,
                            true,
                            transformed.as_ref(),
                            0,
                            false,
                            cx,
                            &was.source,
                        )?,
                        (Shape::Table(ot), Shape::Table(nt)) => {
                            let ot_remapped = remap_table_style_dxf(dxf, ot, nt);
                            plan_table(
                                &ctx,
                                &blocks,
                                &main_obj,
                                &ot_remapped,
                                nt,
                                record_handle,
                                &on_sheet,
                                0,
                                false,
                                cx,
                                &was.source,
                            )?
                        }
                        _ => None,
                    }
                }
            }
        };
        let Some((mut new_vals, part_records, _)) = built else {
            return Ok(Err(FastAttempt::Fallback));
        };
        match &rebuild {
            DeferredPartsRebuild::Model {
                transformed: Some(affine),
                ..
            } if moving_xdata(&main_obj).is_some() => {
                if carried(&mut new_vals, &InSpace(MODEL).affine(affine)).is_none() {
                    return Ok(Err(FastAttempt::Fallback));
                }
            }
            DeferredPartsRebuild::Paper {
                transformed: Some(_),
                ..
            } if moving_xdata(&main_obj).is_some() => {
                return Ok(Err(FastAttempt::Fallback));
            }
            _ => {}
        }

        let Some(endblk_rec) = dxf
            .block_endblk_records
            .get(&record_handle)
            .copied()
            .or_else(|| {
                block_endblk_added
                    .iter()
                    .find_map(|&(h, r)| (h == record_handle).then_some(r))
            })
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some(first_h) = born.next_handle() else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some((part_objects, _)) = materialize_born_records(part_records, first_h) else {
            return Ok(Err(FastAttempt::Fallback));
        };

        // 1. 旧部品を墓石化する
        for pos in removals {
            let Some((rem_rec, _)) =
                parts.tombstone_shell_pos(state, pos, staged_removed_shell, staged_shell_ops)
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            removed_records.push(rem_rec);
        }
        // 2. 新部品を ENDBLK の前に足す
        let mut new_member_positions = Vec::with_capacity(part_objects.len());
        for mut obj in part_objects {
            let Ok(ov) = dxf.build_born_overlay_checked(&obj.kind, &obj.values, Some(endblk_rec))
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let rec_id = *next_born_rec;
            *next_born_rec = next_born_rec.saturating_add(1);
            obj.origin = Origin::Dxf {
                record: rec_id as usize,
            };
            if let Some(h) = obj.handle() {
                *cur_max_h = Some(cur_max_h.map_or(h, |m| m.max(h)));
            }
            born_added.push((rec_id, ov, obj.values.clone()));
            let pos =
                parts.push_shell_object(state, Some(rec_id), obj, next_shell_pos, staged_shell_ops);
            new_member_positions.push(pos);
        }
        // 3. 主レコード（DIMENSION / ACAD_TABLE）を更新する
        let Some(main_op) = stage_dxf_record_op(dxf, main_rec, &old_vals, new_vals.clone()) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        record_ops.push(main_op);
        if is_model && new_vals != old_vals {
            touched_model.push((kind_vec.clone(), new_vals.clone()));
        }
        if let Some(ent_pos) = entity_shell_pos_opt
            && let Some(shell) = parts.shell.as_mut()
            && let Some(obj) = shell.object_mut(ent_pos)
        {
            obj.values = new_vals.clone();
        }
        if entity_rec_opt.is_some() {
            model_ref_delta.push_non_plain_object(
                main_rec,
                &kind_vec,
                &old_vals,
                state.charset,
                state.single_tables.model_owner,
                space_paper_owner(state),
                state.duplicate_handles_global,
                -1,
            );
            model_ref_delta.push_non_plain_object(
                main_rec,
                &kind_vec,
                &new_vals,
                state.charset,
                state.single_tables.model_owner,
                space_paper_owner(state),
                state.duplicate_handles_global,
                1,
            );
        }

        // 4. 新しい匿名ブロック定義と主要素を持ち上げる
        let Some(work_shell) = parts.shell.as_ref() else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some(new_sym) = lift_single_symbol(
            state,
            work_shell,
            block_pos,
            &new_member_positions,
            old_sym.space.id,
            cx,
        )?
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let eff_syms = parts.effective_symbols(state);
        let removed_ids = symbol_element_ids(&eff_syms, Some(sym_idx as usize), &old_sym);
        let added_ids = symbol_element_ids(&eff_syms, Some(sym_idx as usize), &new_sym);
        parts.symbol_step.actions.push(SymbolAction::Replace {
            sym_idx,
            before: Box::new(old_sym),
            after: Box::new(new_sym),
            removed_ids,
            added_ids,
        });
        let Some(work_shell) = parts.shell.as_ref() else {
            return Ok(Err(FastAttempt::Fallback));
        };

        let applied = match rebuild {
            DeferredPartsRebuild::Model { row_id, row, .. } => {
                let mut relifted = state.lift_notes.of_row(row_id).map(|_| Vec::new());
                let Some((lifted, after_el)) = stage_lift_model_entity_in(
                    state,
                    work_shell,
                    row.record,
                    row_origin(&row),
                    row.raw_handle(),
                    row.flags & ROW_UNIQUE_HANDLE != 0,
                    row.flags & ROW_BORN != 0,
                    &kind_vec,
                    new_vals,
                    &[],
                    relifted.as_mut(),
                    cx,
                )?
                else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                if !stage_row_notes(&mut parts.row_notes, row_id, &row, relifted) {
                    return Ok(Err(FastAttempt::Fallback));
                }
                let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic());
                    Error::Stopped(stop)
                })?;
                row_actions.push(StagedRowAction::Update { row_id, lifted });
                Applied {
                    id: Some(format!("space/0/h{:X}", row.handle)),
                    hash: Some(hash),
                }
            }
            DeferredPartsRebuild::Paper {
                sheet_idx,
                elem_idx,
                sheet_id,
                frame,
                handle,
                was,
                ..
            } => {
                let origin = Origin::Dxf {
                    record: main_rec as usize,
                };
                let Some((after_el, drafts)) = stage_lift_sheet_element_in(
                    state,
                    work_shell,
                    main_section,
                    sheet_id,
                    elem_idx as usize,
                    frame,
                    was.source.clone(),
                    origin,
                    Some(&was.shape),
                    &kind_vec,
                    new_vals,
                    &[],
                    None,
                    cx,
                )?
                else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic());
                    Error::Stopped(stop)
                })?;
                let place = state
                    .sheet_places
                    .get(sheet_idx as usize)
                    .cloned()
                    .unwrap_or_else(|| format!("sheet/{}", sheet_id.0));
                sheet_plan
                    .edits
                    .push((sheet_idx, elem_idx, was, after_el, drafts));
                Applied {
                    id: Some(format!("{place}/h{handle:X}")),
                    hash: Some(hash),
                }
            }
        };
        if let Some(slot) = applied_out.get_mut(edit_idx) {
            *slot = applied;
        }
    }
    Ok(Ok(()))
}

/// DWG で遅延していた寸法・表の匿名ブロック再構築を一括でステージする
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_deferred_rebuilds_dwg(
    state: &LiveState,
    dwg: &DwgLiveBacking,
    parts: &mut PartsWork,
    rebuilds: Vec<DeferredPartsRebuild>,
    cur_seed: &mut Option<u64>,
    step_new_seed: &mut Option<u64>,
    cur_max_h: &mut Option<u64>,
    next_born_rec: &mut u32,
    next_shell_pos: &mut usize,
    step_updated: &mut Vec<UpdatedDwgRecord>,
    step_removed_handles: &mut BTreeSet<u64>,
    step_removed_by_block: &mut BTreeMap<u64, BTreeSet<u64>>,
    step_added: &mut Vec<(u64, Vec<u8>, Option<u64>)>,
    owner_count_deltas: &mut Vec<(u64, i32)>,
    patched_diffs: &mut Vec<(u32, Option<DwgRecordPatch>, DwgRecordPatch)>,
    born_diffs: &mut Vec<(u32, Option<DwgBornRecord>, DwgBornRecord)>,
    removed_records: &mut Vec<u32>,
    staged_shell_ops: &mut Vec<ShellOp>,
    staged_removed_shell: &mut BTreeSet<usize>,
    row_actions: &mut Vec<StagedRowAction>,
    sheet_plan: &mut StagedSheetPlan,
    model_ref_delta: &mut ModelRefDelta,
    applied_out: &mut [Applied],
    cx: &mut Cx<'_>,
) -> Result<Result<(), FastAttempt>, Error> {
    if rebuilds.is_empty() {
        return Ok(Ok(()));
    }
    let _ = parts.ensure_shell(state);

    for rebuild in rebuilds {
        let Some(seed_val) = *cur_seed else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let eff_refs = effective_model_refs(state, model_ref_delta);
        let Some(work_shell) = parts.shell.as_ref() else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let blocks = BlockIndex::from_shell(work_shell, state.charset, cx)?;
        let next_h = next_handle_from(*cur_max_h, Some(seed_val));
        let born = build_born_for_live(
            state,
            work_shell,
            &parts.single_names,
            &parts.single_blocks,
            Target::Dwg(Some(seed_val)),
            next_h,
        );

        let (
            edit_idx,
            main_rec,
            main_handle,
            entity_rec_opt,
            entity_shell_pos_opt,
            main_section,
            src_ref,
            block_name,
            prefix,
            same_shape,
            is_table,
        ) = match &rebuild {
            DeferredPartsRebuild::Model {
                edit_idx,
                row,
                was,
                new_shape,
                ..
            } => {
                let (bn, pref, tbl) = match (&was.shape, new_shape) {
                    (Shape::Dimension(d), Shape::Dimension(_)) => match d.block.as_deref() {
                        Some(n) => (n.to_owned(), "*d", false),
                        None => return Ok(Err(FastAttempt::Fallback)),
                    },
                    (Shape::Table(t), Shape::Table(_)) => match t.drawn.as_ref() {
                        Some(k) if k.namespace == BLOCK => (k.name.clone(), "*t", true),
                        _ => return Ok(Err(FastAttempt::Fallback)),
                    },
                    _ => return Ok(Err(FastAttempt::Fallback)),
                };
                (
                    *edit_idx,
                    row.record,
                    row.handle,
                    Some(row.record),
                    None,
                    Section::Entities,
                    was.source.clone(),
                    bn,
                    pref,
                    was.shape == *new_shape,
                    tbl,
                )
            }
            DeferredPartsRebuild::Paper {
                edit_idx,
                frame,
                handle,
                was,
                new_shape,
                ..
            } => {
                let Some(rec_u32) = dwg_record_of_source(dwg, *handle) else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                let (ent_rec, ent_pos, sec) = if frame.home.blocks {
                    let Some(&pos) = state.shell_pos_by_record.get(&rec_u32) else {
                        return Ok(Err(FastAttempt::Fallback));
                    };
                    (None, Some(pos), Section::Blocks)
                } else {
                    (Some(rec_u32), None, Section::Entities)
                };
                let (bn, pref, tbl) = match (&was.shape, new_shape) {
                    (Shape::Dimension(d), Shape::Dimension(_)) => match d.block.as_deref() {
                        Some(n) => (n.to_owned(), "*d", false),
                        None => return Ok(Err(FastAttempt::Fallback)),
                    },
                    (Shape::Table(t), Shape::Table(_)) => match t.drawn.as_ref() {
                        Some(k) if k.namespace == BLOCK => (k.name.clone(), "*t", true),
                        _ => return Ok(Err(FastAttempt::Fallback)),
                    },
                    _ => return Ok(Err(FastAttempt::Fallback)),
                };
                (
                    *edit_idx,
                    rec_u32,
                    *handle,
                    ent_rec,
                    ent_pos,
                    sec,
                    was.source.clone(),
                    bn,
                    pref,
                    was.shape == *new_shape,
                    tbl,
                )
            }
        };

        let Some((kind_vec, _, cur_enc, old_vals)) = dwg.current_record_data(main_rec, cx)? else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if same_shape {
            let hash = match &rebuild {
                DeferredPartsRebuild::Model { was, .. } => Hash::element_checked(was, cx),
                DeferredPartsRebuild::Paper { was, .. } => Hash::element_checked(was, cx),
            }
            .map_err(|stop| {
                cx.report(stop.to_diagnostic());
                Error::Stopped(stop)
            })?;
            let id = match &rebuild {
                DeferredPartsRebuild::Model { .. } => format!("space/0/h{main_handle:X}"),
                DeferredPartsRebuild::Paper {
                    sheet_idx,
                    sheet_id,
                    ..
                } => {
                    let place = state
                        .sheet_places
                        .get(*sheet_idx as usize)
                        .cloned()
                        .unwrap_or_else(|| format!("sheet/{}", sheet_id.0));
                    format!("{place}/h{main_handle:X}")
                }
            };
            if let Some(slot) = applied_out.get_mut(edit_idx) {
                *slot = Applied {
                    id: Some(id),
                    hash: Some(hash),
                };
            }
            continue;
        }
        let main_obj = Object {
            kind: kind_vec.clone(),
            section: main_section.clone(),
            values: old_vals.clone(),
            origin: Origin::Dwg { offset: 0, end: 0 },
        };
        if is_table {
            let Some(work_shell) = parts.shell.as_ref() else {
                return Ok(Err(FastAttempt::Fallback));
            };
            if crate::drawing::acad_table::has_unsupported_dwg_table_format(work_shell, &main_obj) {
                return Ok(Err(FastAttempt::Fallback));
            }
        }

        let Some((record_handle, block_pos, members_slice)) = blocks.locate_live(
            &eff_refs,
            entity_rec_opt,
            entity_shell_pos_opt,
            &block_name,
            prefix,
        ) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if !parts.rebuilt_blocks.insert(record_handle) {
            return Ok(Err(FastAttempt::Fallback));
        }
        let lower_block = block_name.to_lowercase();
        let Some(sym_idx) = find_symbol_index(state, parts, &lower_block) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some(old_sym) = parts
            .effective_symbols(state)
            .get(sym_idx as usize)
            .copied()
            .cloned()
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if state
            .non_model_drafts
            .iter()
            .any(|d| matches!(d.at, Position::Model { space, .. } if space == old_sym.space.id))
        {
            return Ok(Err(FastAttempt::Fallback));
        }

        // 1. 旧部品の削除可能性を DWG 側で検査する
        type UnlinkMember = (usize, u32, u64, Option<u64>);
        let members: Vec<usize> = members_slice.to_vec();
        let mut unlink_groups: Vec<(usize, u64, Vec<UnlinkMember>)> = Vec::new();
        {
            let Some(work_shell) = parts.shell.as_ref() else {
                return Ok(Err(FastAttempt::Fallback));
            };
            for &member_pos in &members {
                let Some(member_obj) = work_shell.objects().get(member_pos) else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                let Some(skip) = entity_removal(work_shell, member_pos, member_obj, cx, &src_ref)?
                else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                let Some(m_rec) = parts.shell_rec_ids.get(member_pos).copied().flatten() else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                let Some(m_h) = member_obj.handle() else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                let Some((m_kind, _, m_enc, m_vals)) = dwg.current_record_data(m_rec, cx)? else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                let mut group_info = Vec::with_capacity(skip.len());
                let mut group_tuples = Vec::with_capacity(skip.len());
                for &pos in &skip {
                    let Some(rec_u32) = parts.shell_rec_ids.get(pos).copied().flatten() else {
                        return Ok(Err(FastAttempt::Fallback));
                    };
                    let Some(obj) = work_shell.objects().get(pos) else {
                        return Ok(Err(FastAttempt::Fallback));
                    };
                    let Some(h) = obj.handle() else {
                        return Ok(Err(FastAttempt::Fallback));
                    };
                    group_info.push((pos, rec_u32, h, obj.owner()));
                    group_tuples.push((rec_u32 as usize, h, obj.owner()));
                }
                let ok = if m_rec < dwg.source_records() {
                    dwg.single.can_unlink_entity_in_block(
                        &dwg.base_file,
                        m_rec as usize,
                        &m_enc,
                        &m_kind,
                        &m_vals,
                        &group_tuples,
                        &dwg.owner_count_deltas,
                    ) == Some(record_handle)
                } else {
                    skip.len() == 1
                        && dwg.single.can_unlink_added_entity_in_block(
                            m_h,
                            &m_enc,
                            &m_kind,
                            &m_vals,
                            record_handle,
                        )
                };
                if !ok {
                    return Ok(Err(FastAttempt::Fallback));
                }
                unlink_groups.push((member_pos, m_h, group_info));
            }
        }

        // 2. 新しい主値と部品を計画する
        let built = {
            let Some(work_shell) = parts.shell.as_ref() else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let ctx = PartsCtx {
                db: work_shell,
                dimension_styles: &state.dimension_styles,
                born: &born,
                charset: state.charset,
                encoder: born.encoder(),
                target: Target::Dwg(Some(seed_val)),
                classes: entity_classes_for(state, false),
                dimension_xdata: &[],
            };
            match &rebuild {
                DeferredPartsRebuild::Model {
                    was,
                    new_shape,
                    transformed,
                    ..
                } => match (&was.shape, new_shape) {
                    (Shape::Dimension(od), Shape::Dimension(nd)) => plan_dimension(
                        &ctx,
                        &blocks,
                        &main_obj,
                        od,
                        nd,
                        record_handle,
                        &InSpace(MODEL),
                        false,
                        transformed.as_ref(),
                        0,
                        false,
                        cx,
                        &was.source,
                    )?,
                    (Shape::Table(ot), Shape::Table(nt)) => {
                        let ot_remapped = remap_table_style_dwg(dwg, ot, nt, cx)?;
                        plan_table(
                            &ctx,
                            &blocks,
                            &main_obj,
                            &ot_remapped,
                            nt,
                            record_handle,
                            &InSpace(MODEL),
                            0,
                            false,
                            cx,
                            &was.source,
                        )?
                    }
                    _ => None,
                },
                DeferredPartsRebuild::Paper {
                    sheet_id,
                    frame,
                    was,
                    new_shape,
                    transformed,
                    ..
                } => {
                    let on_sheet = OnSheet(*sheet_id, *frame);
                    match (&was.shape, new_shape) {
                        (Shape::Dimension(od), Shape::Dimension(nd)) => plan_dimension(
                            &ctx,
                            &blocks,
                            &main_obj,
                            od,
                            nd,
                            record_handle,
                            &on_sheet,
                            true,
                            transformed.as_ref(),
                            0,
                            false,
                            cx,
                            &was.source,
                        )?,
                        (Shape::Table(ot), Shape::Table(nt)) => {
                            let ot_remapped = remap_table_style_dwg(dwg, ot, nt, cx)?;
                            plan_table(
                                &ctx,
                                &blocks,
                                &main_obj,
                                &ot_remapped,
                                nt,
                                record_handle,
                                &on_sheet,
                                0,
                                false,
                                cx,
                                &was.source,
                            )?
                        }
                        _ => None,
                    }
                }
            }
        };
        let Some((mut new_vals, part_records, _)) = built else {
            return Ok(Err(FastAttempt::Fallback));
        };
        match &rebuild {
            DeferredPartsRebuild::Model {
                transformed: Some(affine),
                ..
            } if moving_xdata(&main_obj).is_some() => {
                if carried(&mut new_vals, &InSpace(MODEL).affine(affine)).is_none() {
                    return Ok(Err(FastAttempt::Fallback));
                }
            }
            DeferredPartsRebuild::Paper {
                transformed: Some(_),
                ..
            } if moving_xdata(&main_obj).is_some() => {
                return Ok(Err(FastAttempt::Fallback));
            }
            _ => {}
        }

        // 3. 主レコードを DWG 符号化し直す
        let Some(new_enc) = dwg.single.encode_record_edit_with_tables(
            parts.dwg_tables.as_ref(),
            &cur_enc,
            main_section.clone(),
            &kind_vec,
            &old_vals,
            &new_vals,
        ) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some((_, _, settled_main_vals)) = dwg.single.decode_encoded_with_tables(
            parts.dwg_tables.as_ref(),
            main_handle,
            &new_enc,
            cx,
        )?
        else {
            return Ok(Err(FastAttempt::Fallback));
        };

        // 4. 新部品を DWG 符号化する
        let Some(first_h) = born.next_handle() else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some((part_objects, _)) = materialize_born_records(part_records, first_h) else {
            return Ok(Err(FastAttempt::Fallback));
        };

        // 先に旧部品を `work_shell` から墓石化して除去レコードを確定する
        for (_, m_h, group_info) in unlink_groups {
            step_removed_by_block
                .entry(record_handle)
                .or_default()
                .insert(m_h);
            for (pos, rec_u32, h, owner) in group_info {
                // 開いたときに変換の診断が出た部品を除くと、保持した診断が古くなる。構造経路に任せる
                if state.noted_elsewhere.contains_handle(h) || state.lift_notes.has_element(h) {
                    return Ok(Err(FastAttempt::Fallback));
                }
                let _ =
                    parts.tombstone_shell_pos(state, pos, staged_removed_shell, staged_shell_ops);
                removed_records.push(rec_u32);
                step_removed_handles.insert(h);
                if let Some(o) = owner {
                    owner_count_deltas.push((o, -1));
                }
            }
        }

        let mut new_member_positions = Vec::with_capacity(part_objects.len());
        if !part_objects.is_empty() {
            let batch = {
                let Some(work_shell) = parts.shell.as_ref() else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                let empty_rep = BTreeMap::new();
                let empty_rem = BTreeSet::new();
                let Some(batch) = dwg.single.encode_born_objects(
                    &dwg.base_file,
                    work_shell,
                    &empty_rep,
                    &empty_rem,
                    &part_objects,
                    seed_val,
                    |h| dwg_has_mtext_in_born(dwg, born_diffs, removed_records, h),
                    |h| dwg_lookup_type_code(dwg, born_diffs, h),
                    |h| dwg_is_alive_handle(dwg, removed_records, born_diffs, h),
                ) else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                if batch.records.len() != part_objects.len() || !batch.control_ops.is_empty() {
                    return Ok(Err(FastAttempt::Fallback));
                }
                batch
            };
            *cur_seed = Some(batch.next_seed);
            *step_new_seed = Some(batch.next_seed);
            for (orig_obj, (bh, benc, adopt_block)) in part_objects.into_iter().zip(batch.records) {
                let Some((mut dec_kind, _, dec_vals)) = dwg.single.decode_encoded_with_tables(
                    parts.dwg_tables.as_ref(),
                    bh,
                    &benc,
                    cx,
                )?
                else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                if dec_kind.is_empty() {
                    dec_kind = orig_obj.kind;
                }
                let rec_id = *next_born_rec;
                *next_born_rec = next_born_rec.saturating_add(1);
                *cur_max_h = Some(cur_max_h.map_or(bh, |m| m.max(bh)));
                step_added.push((bh, benc.clone(), adopt_block));
                born_diffs.push((
                    rec_id,
                    None,
                    DwgBornRecord {
                        handle: bh,
                        kind: dec_kind.clone(),
                        section: Section::Blocks,
                        values: dec_vals.clone(),
                        encoded: benc,
                        adopt_block,
                        control_op: None,
                    },
                ));
                owner_count_deltas.push((record_handle, 1));
                let shell_obj = Object {
                    kind: dec_kind,
                    section: Section::Blocks,
                    values: dec_vals,
                    origin: Origin::New,
                };
                let pos = parts.push_shell_object(
                    state,
                    Some(rec_id),
                    shell_obj,
                    next_shell_pos,
                    staged_shell_ops,
                );
                new_member_positions.push(pos);
            }
        }

        // 5. 主レコードの差分を積む
        record_dwg_diff(
            dwg,
            main_rec,
            main_handle,
            &kind_vec,
            main_section.clone(),
            settled_main_vals.clone(),
            new_enc,
            patched_diffs,
            born_diffs,
        );
        step_updated.push((
            main_handle,
            main_section.clone(),
            kind_vec.clone(),
            old_vals.clone(),
            new_vals,
        ));
        if let Some(ent_pos) = entity_shell_pos_opt
            && let Some(shell) = parts.shell.as_mut()
            && let Some(obj) = shell.object_mut(ent_pos)
        {
            obj.values = settled_main_vals.clone();
        }
        if entity_rec_opt.is_some() {
            model_ref_delta.push_non_plain_object(
                main_rec,
                &kind_vec,
                &old_vals,
                state.charset,
                state.single_tables.model_owner,
                space_paper_owner(state),
                state.duplicate_handles_global,
                -1,
            );
            model_ref_delta.push_non_plain_object(
                main_rec,
                &kind_vec,
                &settled_main_vals,
                state.charset,
                state.single_tables.model_owner,
                space_paper_owner(state),
                state.duplicate_handles_global,
                1,
            );
        }

        // 6. 新しい匿名ブロック定義と主要素を持ち上げる
        let Some(work_shell) = parts.shell.as_ref() else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some(new_sym) = lift_single_symbol(
            state,
            work_shell,
            block_pos,
            &new_member_positions,
            old_sym.space.id,
            cx,
        )?
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let eff_syms = parts.effective_symbols(state);
        let removed_ids = symbol_element_ids(&eff_syms, Some(sym_idx as usize), &old_sym);
        let added_ids = symbol_element_ids(&eff_syms, Some(sym_idx as usize), &new_sym);
        parts.symbol_step.actions.push(SymbolAction::Replace {
            sym_idx,
            before: Box::new(old_sym),
            after: Box::new(new_sym),
            removed_ids,
            added_ids,
        });
        let Some(work_shell) = parts.shell.as_ref() else {
            return Ok(Err(FastAttempt::Fallback));
        };

        let applied = match rebuild {
            DeferredPartsRebuild::Model { row_id, row, .. } => {
                let mut relifted = state.lift_notes.of_row(row_id).map(|_| Vec::new());
                let Some((lifted, after_el)) = stage_lift_model_entity_in(
                    state,
                    work_shell,
                    row.record,
                    row_origin(&row),
                    row.raw_handle(),
                    row.flags & ROW_UNIQUE_HANDLE != 0,
                    row.flags & ROW_BORN != 0,
                    &kind_vec,
                    settled_main_vals,
                    &[],
                    relifted.as_mut(),
                    cx,
                )?
                else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                if !stage_row_notes(&mut parts.row_notes, row_id, &row, relifted) {
                    return Ok(Err(FastAttempt::Fallback));
                }
                let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic());
                    Error::Stopped(stop)
                })?;
                row_actions.push(StagedRowAction::Update { row_id, lifted });
                Applied {
                    id: Some(format!("space/0/h{:X}", row.handle)),
                    hash: Some(hash),
                }
            }
            DeferredPartsRebuild::Paper {
                sheet_idx,
                elem_idx,
                sheet_id,
                frame,
                handle,
                was,
                ..
            } => {
                let origin = if main_rec < dwg.source_records()
                    && let Some((_, _, _, span)) = dwg.base_file.entry_summary(main_rec as usize)
                {
                    Origin::Dwg {
                        offset: span.start,
                        end: span.end,
                    }
                } else {
                    Origin::New
                };
                let Some((after_el, drafts)) = stage_lift_sheet_element_in(
                    state,
                    work_shell,
                    main_section,
                    sheet_id,
                    elem_idx as usize,
                    frame,
                    was.source.clone(),
                    origin,
                    Some(&was.shape),
                    &kind_vec,
                    settled_main_vals,
                    &[],
                    None,
                    cx,
                )?
                else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic());
                    Error::Stopped(stop)
                })?;
                let place = state
                    .sheet_places
                    .get(sheet_idx as usize)
                    .cloned()
                    .unwrap_or_else(|| format!("sheet/{}", sheet_id.0));
                sheet_plan
                    .edits
                    .push((sheet_idx, elem_idx, was, after_el, drafts));
                Applied {
                    id: Some(format!("{place}/h{handle:X}")),
                    hash: Some(hash),
                }
            }
        };
        if let Some(slot) = applied_out.get_mut(edit_idx) {
            *slot = applied;
        }
    }
    Ok(Ok(()))
}
