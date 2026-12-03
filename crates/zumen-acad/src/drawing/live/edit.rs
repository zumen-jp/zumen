//! 常駐文書エンジンの差分編集（`apply`）と履歴（`undo`・`redo`）（`docs/live.md`、#878）。
//!
//! - モデル空間の図形に対する対話編集（移動・スタイル変更・置き換え・追加・削除）と点の表し方（`SetPointStyle`）は、
//!   [`zumen_live::run_transaction`] で [`VersionedTable`](zumen_live::VersionedTable) と [`SpatialGrid`](zumen_live::SpatialGrid) を
//!   `O(1)` 差分で更新し、表示バッファー [`Display`](zumen_live::Display) と形式別バックエンド（[`LiveBacking`]）にも
//!   変更したレコードの差分だけを積む。
//! - ブロック定義の要素と用紙（ペーパー空間）の要素の移動・スタイル変更・置き換えは、ASCII DXF と DWG で
//!   変更したレコードだけを書き戻し、変更前後の要素を履歴（`symbol_edits`・`sheet_edits`）に持って戻す。
//!   用紙とブロック定義の要素は表示バッファーと空間索引に載せないので、そちらは変えない。
//! - 画層・線種・文字スタイル・寸法スタイルの表の編集や、用紙の要素の追加・削除・ブロック定義の作り直し・拡張辞書木・寸法や表のブロック再生成など
//!   構造全体の整合を伴う変更は、現在のバイト列の上に既存の [`DxfFile::apply`](crate::DxfFile) /
//!   [`DwgFile::apply`](crate::DwgFile) を通して常駐状態を更新し、同じ履歴列（[`LiveJournal`]）に積むことで、
//!   高速経路と構造経路を自由に行き来しても `undo`・`redo`・`save`・診断が 100% 一致する。

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use zumen_base::{Cx, Diagnostic, Diagnostics, Key, Kind, Ref, codes};
use zumen_drawing::{
    Applied, Changes, Draft, Edit, Element, Hash, Inherit, LayerId, LineTypeId, ModelPoint, Placed,
    PointMark, PointSize, PointStyle, Seen, Shape,
};
use zumen_live::{
    CommittedTxn, ExistingRowDiff, History, PatchPayload, Revision, RowId, SideIndexes, TableRow,
    TxnError, run_transaction,
};
use zumen_sdk::{Codec, Error};

use super::super::single::{self, RestyleLineType};
use super::super::{FIT_DATA, Lifter, Out, SHEET, TABLE_CONTENT, extension_work, work};
use super::backing::{
    DwgBornRecord, DwgRecordPatch, DwgStepPatch, DxfStepPatch, LiveBacking, LiveFormat,
};
use super::implicit::{INACTIVE, RefDelta};
use super::open::{
    LiveState, NoteOwner, collect_row_dep_sources, open_dxf, open_from_dwg_file, same_entity,
};
use super::paper::{
    SheetAction, StagedSheetPlan, apply_sheet_actions, resolve_entity_owned_xdict,
    stage_block_element_dwg, stage_block_element_dxf, stage_paper_add_dwg, stage_paper_add_dxf,
    stage_paper_remove_dwg, stage_paper_remove_dxf, stage_sheet_element_dwg,
    stage_sheet_element_dxf,
};
use super::parts::{
    DeferredPartsRebuild, PartsWork, SymbolStep, apply_symbol_step, changes_add_table,
    check_model_parts_edit, check_paper_parts_edit, is_parts_placed, prepare_dxf_table_resources,
    stage_deferred_rebuilds_dwg, stage_deferred_rebuilds_dxf, stage_dxf_table_class_counts,
    stage_named_symbol_dwg, stage_named_symbol_dxf, stage_parts_add_dwg, stage_parts_add_dxf,
    try_stage_dwg_moved_table,
};
use super::refs::{ModelRefDelta, ShellOp, space_paper_owner};
use super::shape::{
    GeneralRow, LiveKind, LiveRow, LiveShapes, PlainGeom, PlainLifted, PlainLineType, PlainStyle,
    ROW_BORN, ROW_DWG_ORIGIN, ROW_HAS_HANDLE, ROW_UNIQUE_HANDLE, SlotCatalog, display_style,
    general_from_element, try_lift_plain_attrib, try_lift_plain_entity,
};
use super::tables::{
    TableStep, apply_table_step, is_table_edit, merge_header_extra, remap_non_model_layers,
    remap_non_model_line_types, stage_table_edits_dwg, stage_table_edits_dxf,
};
use crate::db::{AcadDb, Data, Object, Origin, Section, Value};
use crate::dwg::Dwg;
use crate::dxf::live_io::apply_tag_edits;
use crate::dxf::{Dxf, diff_values};

/// 既定の履歴上限（64 MiB）
pub const DEFAULT_HISTORY_MAX_BYTES: usize = 64 * 1024 * 1024;

/// 1 段階の高速トランザクションが保持する形式別の差分
#[derive(Clone, Debug)]
pub enum FastBackendPatch {
    /// ASCII DXF のタグ差分とヘッダー変数差分
    Dxf(DxfStepPatch),
    /// DWG の単一レコード差分とステップ記録
    Dwg(DwgStepPatch),
}

impl PatchPayload for FastBackendPatch {
    const INLINE_BYTES: usize = {
        assert!(core::mem::size_of::<Self>() <= 1024);
        1024
    };

    fn heap_bytes(&self) -> usize {
        match self {
            Self::Dxf(p) => p.approx_bytes(),
            Self::Dwg(p) => p.approx_bytes(),
        }
    }
}

/// 高速編集 1 段階の履歴項目（[`zumen_live::History`] の 1 段分を内包して表・空間索引の巻き戻しを再利用する）
#[derive(Clone)]
pub struct FastEntry {
    step: History<LiveRow, FastBackendPatch>,
    symbol_edits: Vec<(u32, u32, Element<ModelPoint>, Element<ModelPoint>)>,
    /// 用紙の要素の編集・削除・追加。表示バッファーと空間索引はモデル空間だけなので、用紙の列と索引だけを更新する
    sheet_actions: Vec<SheetAction>,
    /// `ENTITIES` ペーパー空間に新しく追加した属性つき `INSERT` の `(親レコード, ATTRIB レコード列)`
    sheet_followers_added: Vec<(u32, Vec<u32>)>,
    /// 非モデル拡張情報ひな形（`non_model_drafts`）が変わったときのみ `(前, 後)`
    non_model_drafts_change: Option<(Vec<Draft>, Vec<Draft>)>,
    dirty_symbols: Vec<u32>,
    before_point_style: Option<PointStyle>,
    after_point_style: Option<PointStyle>,
    implicit: Option<Box<ImplicitStep>>,
    tables: Option<Box<TableStep>>,
    symbols: Option<Box<SymbolStep>>,
    shell_ops: Vec<ShellOp>,
    model_ref_delta: ModelRefDelta,
    /// 開いたときの変換の診断を差し替えた行・用紙とブロック定義の図形の `(図形, 前, 後)`
    /// （[`super::open::LiftNotes`]）
    notes: Vec<NoteChange>,
    approx_bytes: usize,
}

/// 変換の診断の差し替え `(図形, 前, 後)`。`None` は診断がないことを表す
type NoteChange = (NoteOwner, Option<Vec<Diagnostic>>, Option<Vec<Diagnostic>>);

/// 暗黙の画層・線種の並びを変えた高速編集の、カタログの前後と参照の増減
#[derive(Clone)]
struct ImplicitStep {
    before: SlotCatalog,
    after: SlotCatalog,
    deltas: Vec<RefDelta>,
    layer_shift: bool,
    layer_id_remap: Vec<(LayerId, LayerId)>,
    line_type_id_remap: Vec<(LineTypeId, LineTypeId)>,
}

impl ImplicitStep {
    fn bytes(&self) -> usize {
        let catalog = |c: &SlotCatalog| {
            (c.layers.len() + c.line_types.len()) * 160
                + (c.layer_remap.len() + c.line_type_remap.len()) * 8
        };
        catalog(&self.before)
            + catalog(&self.after)
            + self.deltas.len() * 24
            + (self.layer_id_remap.len() + self.line_type_id_remap.len()) * 8
            + 64
    }
}

fn apply_implicit_step(state: &mut LiveState, step: &ImplicitStep, forward: bool) {
    state.catalog = if forward {
        step.after.clone()
    } else {
        step.before.clone()
    };
    state.implicit.apply(&step.deltas, forward);
    if !step.layer_id_remap.is_empty() {
        let map: BTreeMap<LayerId, LayerId> = if forward {
            step.layer_id_remap.iter().copied().collect()
        } else {
            step.layer_id_remap.iter().map(|&(a, b)| (b, a)).collect()
        };
        remap_non_model_layers(state, &map);
    }
    if !step.line_type_id_remap.is_empty() {
        let map: BTreeMap<LineTypeId, LineTypeId> = if forward {
            step.line_type_id_remap.iter().copied().collect()
        } else {
            step.line_type_id_remap
                .iter()
                .map(|&(a, b)| (b, a))
                .collect()
        };
        remap_non_model_line_types(state, &map);
    }
}

fn non_model_remap_work(state: &LiveState) -> u64 {
    let mut work = 0u64;
    for sym in &state.symbols {
        work = work
            .saturating_add(sym.space.elements.len() as u64)
            .saturating_add(sym.attributes.len() as u64);
    }
    for sheet in &state.sheets {
        work = work.saturating_add(sheet.elements.len() as u64);
        for view in &sheet.views {
            work = work.saturating_add(view.hidden_layers.len() as u64);
        }
    }
    work
}

/// 構造編集 1 段階の履歴項目
#[derive(Clone)]
pub struct StructuralEntry {
    before_state: Box<LiveState>,
    after_state: Box<LiveState>,
    approx_bytes: usize,
}

#[derive(Clone)]
enum JournalEntry {
    Fast(Box<FastEntry>),
    Structural(Box<StructuralEntry>),
}

impl JournalEntry {
    const fn bytes(&self) -> usize {
        match self {
            Self::Fast(e) => e.approx_bytes,
            Self::Structural(e) => e.approx_bytes,
        }
    }
}

/// 高速編集と構造編集を統一して扱う履歴
#[derive(Clone)]
pub struct LiveJournal {
    undo_stack: Vec<JournalEntry>,
    redo_stack: Vec<JournalEntry>,
    max_bytes: usize,
}

impl Default for LiveJournal {
    fn default() -> Self {
        Self::new(DEFAULT_HISTORY_MAX_BYTES)
    }
}

impl LiveJournal {
    /// バイト上限を指定して空の履歴を作る
    pub const fn new(max_bytes: usize) -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_bytes,
        }
    }

    /// 取り消せる段数があるか
    #[inline]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// やり直せる段数があるか
    #[inline]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// 取り消せる段数
    #[inline]
    pub fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }

    /// やり直せる段数
    #[inline]
    pub fn redo_len(&self) -> usize {
        self.redo_stack.len()
    }

    /// 履歴が保持している概算バイト数
    pub fn bytes(&self) -> usize {
        self.undo_stack
            .iter()
            .map(JournalEntry::bytes)
            .sum::<usize>()
            + self
                .redo_stack
                .iter()
                .map(JournalEntry::bytes)
                .sum::<usize>()
    }

    /// 履歴を空にする
    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    /// 直前の履歴項目が高速経路のものか（履歴が空なら `None`）
    #[cfg(test)]
    pub fn last_is_fast(&self) -> Option<bool> {
        self.undo_stack
            .last()
            .map(|entry| matches!(entry, JournalEntry::Fast(_)))
    }

    fn push_entry(&mut self, entry: JournalEntry) {
        self.redo_stack.clear();
        self.undo_stack.push(entry);
        let mut total: usize = self.undo_stack.iter().map(JournalEntry::bytes).sum();
        while total > self.max_bytes && self.undo_stack.len() > 1 {
            let removed = self.undo_stack.remove(0);
            total = total.saturating_sub(removed.bytes());
        }
    }

    /// 直前の変更を取り消す。取り消したら `Ok(true)`、履歴が空なら `Ok(false)` を返す
    pub fn undo(&mut self, state: &mut LiveState, cx: &mut Cx<'_>) -> Result<bool, Error> {
        if matches!(self.undo_stack.last(), Some(JournalEntry::Structural(_))) {
            cx.check(Kind::Work, 1).map_err(|stop| {
                cx.report(stop.to_diagnostic());
                Error::Stopped(stop)
            })?;
        }
        check_replay_work(self.undo_stack.last(), state, cx)?;
        let Some(mut entry) = self.undo_stack.pop() else {
            return Ok(false);
        };
        match &mut entry {
            JournalEntry::Fast(fast) => {
                if let Some(step) = &fast.symbols {
                    apply_symbol_step(state, step, false);
                }
                for (def_idx, elem_idx, before_el, _) in fast.symbol_edits.iter().rev() {
                    if let Some(sym) = state.symbols.get_mut(*def_idx as usize)
                        && let Some(slot) = sym.space.elements.get_mut(*elem_idx as usize)
                    {
                        *slot = before_el.clone();
                    }
                }
                apply_sheet_actions(
                    &mut state.sheets,
                    &mut state.sheet_element_targets,
                    &mut state.non_model_element_ids,
                    &fast.sheet_actions,
                    false,
                );
                let side = SideIndexes {
                    grid: Some(&mut state.spatial),
                    dirty_rows: None,
                    dep: Some(&mut state.dep),
                };
                let committed = match fast.step.undo(&mut state.table, side, cx) {
                    Ok(Some(c)) => c,
                    Ok(None) => return Ok(false),
                    Err(stop) => {
                        if let Some(step) = &fast.symbols {
                            apply_symbol_step(state, step, true);
                        }
                        for (def_idx, elem_idx, _, after_el) in &fast.symbol_edits {
                            if let Some(sym) = state.symbols.get_mut(*def_idx as usize)
                                && let Some(slot) = sym.space.elements.get_mut(*elem_idx as usize)
                            {
                                *slot = after_el.clone();
                            }
                        }
                        apply_sheet_actions(
                            &mut state.sheets,
                            &mut state.sheet_element_targets,
                            &mut state.non_model_element_ids,
                            &fast.sheet_actions,
                            true,
                        );
                        self.undo_stack.push(entry);
                        cx.report(stop.to_diagnostic());
                        return Err(Error::Stopped(stop));
                    }
                };
                if let Some((before_drafts, _)) = &fast.non_model_drafts_change {
                    state.non_model_drafts = before_drafts.clone();
                }
                for (parent_rec, _) in fast.sheet_followers_added.iter().rev() {
                    state.sheet_insert_followers.remove(parent_rec);
                }
                if let Some(step) = &fast.tables {
                    apply_table_step(state, step, false);
                }
                if let Some(step) = &fast.implicit {
                    apply_implicit_step(state, step, false);
                }
                revert_display_for_txn(state, committed);
                if let Some(step) = &fast.implicit
                    && step.layer_shift
                {
                    refresh_layer_display(state, &step.after.layer_remap);
                }
                if let Some(step) = &fast.tables
                    && step.layer_shift
                    && let Some((_, after_cat)) = &step.catalog
                {
                    refresh_layer_display(state, &after_cat.layer_remap);
                }
                for patch in committed.patches().iter().rev() {
                    match (&mut state.backing, patch) {
                        (LiveBacking::Dxf(dxf), FastBackendPatch::Dxf(p)) => {
                            dxf.undo_patch(p);
                        }
                        (LiveBacking::Dwg(dwg), FastBackendPatch::Dwg(p)) => {
                            dwg.undo_patch(p);
                        }
                        _ => {}
                    }
                }
                state.apply_shell_ops(&fast.shell_ops, false);
                state.model_refs.apply_delta(&fast.model_ref_delta, false);
                for (owner, before, _) in fast.notes.iter().rev() {
                    state.lift_notes.set(*owner, before.clone());
                }
                state.point_style = fast.before_point_style;
                state
                    .dirty_symbols
                    .extend(fast.dirty_symbols.iter().copied());
            }
            JournalEntry::Structural(st) => {
                let next_rev = state.table.revision().next();
                let next_sid = state
                    .table
                    .next_state_id()
                    .max(st.before_state.table.next_state_id());
                let target_sid = st.before_state.table.state_id();
                let mut restored = (*st.before_state).clone();
                restored.table.set_version(next_rev, target_sid, next_sid);
                restored.display.mark_all_dirty();
                let sym_len = restored.symbols.len() as u32;
                restored.dirty_symbols.extend(0..sym_len);
                let left = std::mem::replace(state, restored);
                // 上に積んだ高速な記録は取り消し済みで、やり直すと構造の記録のあとの
                // 状態に当て直す。図形のプールは追記だけ、DWG の段階の列は位置だけを
                // 戻すので、その記録が足した項目を含む今のものを残す。
                st.after_state.shapes = left.shapes;
                if let (LiveBacking::Dwg(after), LiveBacking::Dwg(now)) =
                    (&mut st.after_state.backing, left.backing)
                {
                    after.steps = now.steps;
                }
            }
        }
        self.redo_stack.push(entry);
        Ok(true)
    }

    /// 直前に取り消した変更をやり直す。やり直したら `Ok(true)`、履歴が空なら `Ok(false)` を返す
    pub fn redo(&mut self, state: &mut LiveState, cx: &mut Cx<'_>) -> Result<bool, Error> {
        if matches!(self.redo_stack.last(), Some(JournalEntry::Structural(_))) {
            cx.check(Kind::Work, 1).map_err(|stop| {
                cx.report(stop.to_diagnostic());
                Error::Stopped(stop)
            })?;
        }
        check_replay_work(self.redo_stack.last(), state, cx)?;
        let Some(mut entry) = self.redo_stack.pop() else {
            return Ok(false);
        };
        match &mut entry {
            JournalEntry::Fast(fast) => {
                if let Some(step) = &fast.symbols {
                    apply_symbol_step(state, step, true);
                }
                for (def_idx, elem_idx, _, after_el) in &fast.symbol_edits {
                    if let Some(sym) = state.symbols.get_mut(*def_idx as usize)
                        && let Some(slot) = sym.space.elements.get_mut(*elem_idx as usize)
                    {
                        *slot = after_el.clone();
                    }
                }
                apply_sheet_actions(
                    &mut state.sheets,
                    &mut state.sheet_element_targets,
                    &mut state.non_model_element_ids,
                    &fast.sheet_actions,
                    true,
                );
                let side = SideIndexes {
                    grid: Some(&mut state.spatial),
                    dirty_rows: None,
                    dep: Some(&mut state.dep),
                };
                let committed = match fast.step.redo(&mut state.table, side, cx) {
                    Ok(Some(c)) => c,
                    Ok(None) => return Ok(false),
                    Err(stop) => {
                        if let Some(step) = &fast.symbols {
                            apply_symbol_step(state, step, false);
                        }
                        for (def_idx, elem_idx, before_el, _) in fast.symbol_edits.iter().rev() {
                            if let Some(sym) = state.symbols.get_mut(*def_idx as usize)
                                && let Some(slot) = sym.space.elements.get_mut(*elem_idx as usize)
                            {
                                *slot = before_el.clone();
                            }
                        }
                        apply_sheet_actions(
                            &mut state.sheets,
                            &mut state.sheet_element_targets,
                            &mut state.non_model_element_ids,
                            &fast.sheet_actions,
                            false,
                        );
                        self.redo_stack.push(entry);
                        cx.report(stop.to_diagnostic());
                        return Err(Error::Stopped(stop));
                    }
                };
                if let Some((_, after_drafts)) = &fast.non_model_drafts_change {
                    state.non_model_drafts = after_drafts.clone();
                }
                for (parent_rec, f_recs) in &fast.sheet_followers_added {
                    state
                        .sheet_insert_followers
                        .insert(*parent_rec, f_recs.clone());
                }
                if let Some(step) = &fast.tables {
                    apply_table_step(state, step, true);
                }
                if let Some(step) = &fast.implicit {
                    apply_implicit_step(state, step, true);
                }
                reapply_display_for_txn(state, committed);
                if let Some(step) = &fast.implicit
                    && step.layer_shift
                {
                    refresh_layer_display(state, &step.before.layer_remap);
                }
                if let Some(step) = &fast.tables
                    && step.layer_shift
                    && let Some((before_cat, _)) = &step.catalog
                {
                    refresh_layer_display(state, &before_cat.layer_remap);
                }
                for patch in committed.patches() {
                    match (&mut state.backing, patch) {
                        (LiveBacking::Dxf(dxf), FastBackendPatch::Dxf(p)) => {
                            dxf.commit_patch(p);
                        }
                        (LiveBacking::Dwg(dwg), FastBackendPatch::Dwg(p)) => {
                            dwg.commit_patch(p, true);
                        }
                        _ => {}
                    }
                }
                state.apply_shell_ops(&fast.shell_ops, true);
                state.model_refs.apply_delta(&fast.model_ref_delta, true);
                for (owner, _, after) in &fast.notes {
                    state.lift_notes.set(*owner, after.clone());
                }
                state.point_style = fast.after_point_style;
                state
                    .dirty_symbols
                    .extend(fast.dirty_symbols.iter().copied());
            }
            JournalEntry::Structural(st) => {
                let next_rev = state.table.revision().next();
                let next_sid = state
                    .table
                    .next_state_id()
                    .max(st.after_state.table.next_state_id());
                let target_sid = st.after_state.table.state_id();
                let mut restored = (*st.after_state).clone();
                restored.table.set_version(next_rev, target_sid, next_sid);
                restored.display.mark_all_dirty();
                let sym_len = restored.symbols.len() as u32;
                restored.dirty_symbols.extend(0..sym_len);
                *state = restored;
            }
        }
        self.undo_stack.push(entry);
        Ok(true)
    }
}

fn revert_display_for_txn(
    state: &mut LiveState,
    committed: &CommittedTxn<LiveRow, FastBackendPatch>,
) {
    for _ in 0..committed.born().len() {
        state.display.pop();
    }
    for diff in committed.existing() {
        match diff {
            ExistingRowDiff::Removed { row, .. } => {
                state.display.show(row.0);
            }
            ExistingRowDiff::Updated {
                row, before_row, ..
            } => {
                let counts = state.shapes.display_counts(before_row, &state.symbols);
                let layer_ids = &state.catalog.layer_remap;
                let style = display_style(layer_ids, before_row);
                let shapes = &state.shapes;
                let symbols = &state.symbols;
                state.display.update_with(row.0, counts, style, |w| {
                    shapes.write_display(before_row, symbols, layer_ids, w)
                });
            }
        }
    }
}

fn reapply_display_for_txn(
    state: &mut LiveState,
    committed: &CommittedTxn<LiveRow, FastBackendPatch>,
) {
    for diff in committed.existing() {
        match diff {
            ExistingRowDiff::Updated { row, after_row, .. } => {
                let counts = state.shapes.display_counts(after_row, &state.symbols);
                let layer_ids = &state.catalog.layer_remap;
                let style = display_style(layer_ids, after_row);
                let shapes = &state.shapes;
                let symbols = &state.symbols;
                state.display.update_with(row.0, counts, style, |w| {
                    shapes.write_display(after_row, symbols, layer_ids, w)
                });
            }
            ExistingRowDiff::Removed { row, .. } => {
                state.display.hide(row.0);
            }
        }
    }
    for born in committed.born() {
        let counts = state.shapes.display_counts(&born.after_row, &state.symbols);
        let layer_ids = &state.catalog.layer_remap;
        let style = display_style(layer_ids, &born.after_row);
        let shapes = &state.shapes;
        let symbols = &state.symbols;
        state.display.push_with(counts, style, |w| {
            shapes.write_display(&born.after_row, symbols, layer_ids, w);
        });
    }
}

/// 画層の正規番号が `old_remap` から変わった行の表示スタイルを書き直す
fn refresh_layer_display(state: &mut LiveState, old_remap: &[LayerId]) {
    let changed: Vec<bool> = state
        .catalog
        .layer_remap
        .iter()
        .enumerate()
        .map(|(slot, id)| id.0 != INACTIVE && old_remap.get(slot).is_none_or(|old| old != id))
        .collect();
    if !changed.contains(&true) {
        return;
    }
    let mut layers = Vec::new();
    let mut line_types = Vec::new();
    let mut rows = Vec::new();
    for (row_id, row) in state.table.iter_live() {
        state.shapes.slot_refs(row, &mut layers, &mut line_types);
        if layers
            .iter()
            .any(|&slot| changed.get(slot as usize).copied().unwrap_or(false))
        {
            rows.push((row_id, *row));
        }
    }
    for (row_id, row) in rows {
        let counts = state.shapes.display_counts(&row, &state.symbols);
        let layer_ids = &state.catalog.layer_remap;
        let style = display_style(layer_ids, &row);
        let shapes = &state.shapes;
        let symbols = &state.symbols;
        state.display.update_with(row_id.0, counts, style, |w| {
            shapes.write_display(&row, symbols, layer_ids, w)
        });
    }
}

fn record_shift_work(state: &LiveState, patch: &FastBackendPatch) -> u64 {
    if let (LiveBacking::Dxf(dxf), FastBackendPatch::Dxf(p)) = (&state.backing, patch)
        && let Some(records) = &dxf.keyless_records
    {
        return p
            .removed_records
            .iter()
            .map(|&r| records.set_work(r as usize) as u64)
            .sum();
    }
    0
}

/// 取り消し・やり直しに先立ち、画層の正規番号と生存レコードの累積個数を動かす仕事を予算に数える。
fn check_replay_work(
    entry: Option<&JournalEntry>,
    state: &LiveState,
    cx: &mut Cx<'_>,
) -> Result<(), Error> {
    if let Some(JournalEntry::Fast(fast)) = entry {
        let mut work = fast
            .step
            .last_undo()
            .or_else(|| fast.step.last_redo())
            .into_iter()
            .flat_map(|step| step.patches())
            .map(|patch| record_shift_work(state, patch))
            .sum::<u64>();
        if fast.implicit.as_ref().is_some_and(|step| step.layer_shift)
            || fast.tables.as_ref().is_some_and(|step| step.layer_shift)
        {
            work = work.saturating_add(u64::from(state.table.live_count()));
        }
        if fast.implicit.as_ref().is_some_and(|step| {
            !step.layer_id_remap.is_empty() || !step.line_type_id_remap.is_empty()
        }) || fast.tables.as_ref().is_some_and(|step| {
            !step.layer_id_remap.is_empty() || !step.line_type_id_remap.is_empty()
        }) {
            work = work.saturating_add(non_model_remap_work(state));
        }
        if let Some(step) = fast.symbols.as_ref()
            && step.replay_bytes > 0
        {
            check_edit_budget(cx, Kind::DecodedBytes, step.replay_bytes)?;
            work = work.saturating_add(step.replay_bytes / 32 + 1);
        }
        if work > 0 {
            check_edit_budget(cx, Kind::Work, work)?;
        }
    }
    Ok(())
}

pub(super) enum FastAttempt {
    Applied(Vec<Applied>),
    Fallback,
    Err(Error),
}

/// 変更 `changes` を常駐状態へ反映し、履歴に積んで各項目の結果を返す。
/// 保存したバイト列を読み直し、書き戻しの参照（`Apply`）で当てる経路に入ったら `rereads` を真にする
pub fn apply_changes(
    state: &mut LiveState,
    journal: &mut LiveJournal,
    changes: &Changes,
    copy_place: Option<&str>,
    threads: usize,
    rereads: &mut bool,
    cx: &mut Cx<'_>,
) -> Result<Vec<Applied>, Error> {
    *rereads = false;
    state.backing.check_editable(cx)?;
    // ハンドルが重複する文書は、書き戻しの参照が空の変更でも断る（`change.edit.unsupported` の
    // `duplicate_handle`）。同じ診断で断るように、参照の経路に任せる
    if changes.document.is_none() && changes.edits.is_empty() && !state.duplicate_handles_global {
        cx.check(Kind::Work, 1).map_err(|stop| {
            cx.report(stop.to_diagnostic());
            Error::Stopped(stop)
        })?;
        return Ok(Vec::new());
    }
    // 配置先を持つ複写は、用紙やブロックを含む参照と座標の対応をファイルモデルで調べる。
    let attempt = match copy_place {
        Some(_) => FastAttempt::Fallback,
        None => try_apply_fast(state, journal, changes, cx),
    };
    match attempt {
        FastAttempt::Applied(applied) => Ok(applied),
        FastAttempt::Err(err) => Err(err),
        FastAttempt::Fallback => {
            *rereads = true;
            apply_structural(state, journal, changes, copy_place, threads, cx)
        }
    }
}

#[allow(clippy::large_enum_variant)]
#[derive(Clone)]
pub(super) enum StagedLifted {
    Plain {
        item: PlainLifted,
        unique_handle: bool,
        born: bool,
    },
    General {
        record: u32,
        origin: Origin,
        handle: Option<u64>,
        unique_handle: bool,
        has_102_or_360: bool,
        born: bool,
        element: Element<ModelPoint>,
        dxf_kind: Vec<u8>,
        follower_records: Vec<u32>,
        raw_attrib_count: u32,
        drafts: Vec<zumen_drawing::Draft>,
        raw_layers: Vec<zumen_drawing::Layer>,
        raw_line_types: Vec<zumen_drawing::LineType>,
    },
}

pub(super) enum StagedRowAction {
    Update { row_id: RowId, lifted: StagedLifted },
    Remove { row_id: RowId },
    Born { lifted: StagedLifted },
}

fn parse_canonical_handle_id(id: &str) -> Option<u64> {
    let rest = id.strip_prefix("space/0/h")?;
    if rest.is_empty() || rest.contains('/') {
        return None;
    }
    let h = u64::from_str_radix(rest, 16).ok()?;
    (format!("{h:X}") == rest).then_some(h)
}

fn canonical_record_number(digits: &str) -> Option<u32> {
    // 十進数の u32 の正規形だけを受け付ける（先頭の 0 や符号は別の ID）。
    if digits.len() > 10
        || digits.starts_with(['+', '-'])
        || (digits.len() > 1 && digits.starts_with('0'))
    {
        return None;
    }
    digits.parse().ok()
}

pub(super) fn resolve_model_target(state: &LiveState, id: &str) -> Option<RowId> {
    if let Some(h) = parse_canonical_handle_id(id)
        && let Some(rid) = state.table.find_handle(h)
    {
        return Some(rid);
    }
    let original_id;
    let id = if let Some(digits) = id.strip_prefix("space/0/r")
        && let Some(records) = state.shifted_keyless_records()
    {
        let slot = records.select(canonical_record_number(digits)?)?;
        original_id = format!("space/0/r{slot}");
        &original_id
    } else {
        id
    };
    state
        .non_unique_model_ids
        .get(id)
        .copied()
        .filter(|&rid| state.table.is_alive(rid))
}

pub(super) fn row_origin(row: &LiveRow) -> Origin {
    if row.flags & ROW_BORN != 0 {
        Origin::New
    } else if row.flags & ROW_DWG_ORIGIN != 0 {
        Origin::Dwg {
            offset: row.origin_start as usize,
            end: row.origin_end as usize,
        }
    } else {
        Origin::Dxf {
            record: row.record as usize,
        }
    }
}

fn row_follower_records(state: &LiveState, row: &LiveRow) -> Option<(Vec<u32>, u32)> {
    match row.kind {
        LiveKind::Insert => {
            let g = state.shapes.inserts.get(row.shape as usize)?;
            let mut recs = Vec::with_capacity(g.attrib_count as usize);
            for i in 0..g.attrib_count {
                let attr = state
                    .shapes
                    .pools
                    .attribs
                    .get((g.attrib_start + i) as usize)?;
                recs.push(attr.record);
            }
            Some((recs, g.raw_attrib_count))
        }
        LiveKind::General => {
            let g = state.shapes.generals.get(row.shape as usize)?;
            Some((g.follower_records.to_vec(), g.raw_attrib_count))
        }
        _ => Some((Vec::new(), 0)),
    }
}

pub(super) fn row_fallback_kind<'a>(state: &'a LiveState, row: &LiveRow) -> &'a [u8] {
    match row.kind {
        LiveKind::Line => b"LINE",
        LiveKind::Circle => b"CIRCLE",
        LiveKind::Arc => b"ARC",
        LiveKind::Polyline => b"LWPOLYLINE",
        LiveKind::Text => b"TEXT",
        LiveKind::Insert => b"INSERT",
        LiveKind::General => state
            .shapes
            .generals
            .get(row.shape as usize)
            .map_or(b"LINE", |g| g.dxf_kind.as_ref()),
    }
}

pub(super) fn resolve_layer_name_for_edit(
    catalog: &super::shape::SlotCatalog,
    id: LayerId,
) -> Option<&str> {
    if let Some(slot) = catalog.slot_of_layer_id(id) {
        return Some(catalog.layer_name(slot));
    }
    if !catalog.by_layer_lower.contains_key("0")
        && id.0 as usize == catalog.active_layer_slots.len()
    {
        return Some("0");
    }
    None
}

fn has_ext_or_paper(values: &[Value]) -> bool {
    values.iter().any(|v| {
        v.code >= 1000
            || matches!(v.code, 102 | 360 | 101)
            || (v.code == 39 && !matches!(v.data, Data::Real(r) if r == 0.0))
            || (v.code == 67 && v.data == Data::Int(1))
    })
}

/// 1 つのモデル空間図形（と従属レコード）を `StagedLifted` に持ち上げる（`state` は変更しない）
pub(super) type FollowerRecordData = (u32, Origin, Option<u64>, Vec<u8>, Vec<Value>);

pub(super) fn check_edit_budget(cx: &mut Cx<'_>, kind: Kind, amount: u64) -> Result<(), Error> {
    cx.check(kind, amount).map_err(|stop| {
        cx.report(stop.to_diagnostic());
        Error::Stopped(stop)
    })
}

pub(super) fn check_lift_values(values: &[Value], cx: &mut Cx<'_>) -> Result<u64, Error> {
    check_edit_budget(cx, Kind::Work, (values.len() as u64).saturating_add(1))?;
    let payload = values.iter().fold(0_u64, |bytes, value| {
        bytes.saturating_add(match &value.data {
            Data::Text(value) | Data::Binary(value) => value.len() as u64,
            _ => 0,
        })
    });
    check_edit_budget(cx, Kind::Work, payload)?;
    // 値の一時コピーと復号した文字列を、ポインター幅によらない量で数える。
    let bytes = (values.len() as u64)
        .saturating_mul(96)
        .saturating_add(payload.saturating_mul(4));
    check_edit_budget(cx, Kind::DecodedBytes, bytes)?;
    Ok(bytes)
}

#[allow(clippy::too_many_arguments)]
fn stage_lift_model_entity(
    state: &LiveState,
    record: u32,
    origin: Origin,
    handle: Option<u64>,
    unique_handle: bool,
    born: bool,
    kind: &[u8],
    values: Vec<Value>,
    followers: &[FollowerRecordData],
    notes: Option<&mut Vec<Diagnostic>>,
    cx: &mut Cx<'_>,
) -> Result<Option<(StagedLifted, Element<ModelPoint>)>, Error> {
    stage_lift_model_entity_in(
        state,
        &state.shell_db,
        record,
        origin,
        handle,
        unique_handle,
        born,
        kind,
        values,
        followers,
        notes,
        cx,
    )
}

/// 図形を持ち上げて、行にする前の形で返す。構造経路に任せるときは `None`。
///
/// 変換の診断が出たとき、`notes` がなければ構造経路に任せる。`notes` があれば診断をそこへ返して続ける
/// （開いたときに診断の出ていた行を変えるときに使い、呼び出し元がその行の診断を差し替える）
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_lift_model_entity_in(
    state: &LiveState,
    db: &AcadDb,
    record: u32,
    origin: Origin,
    handle: Option<u64>,
    unique_handle: bool,
    born: bool,
    kind: &[u8],
    values: Vec<Value>,
    followers: &[FollowerRecordData],
    notes: Option<&mut Vec<Diagnostic>>,
    cx: &mut Cx<'_>,
) -> Result<Option<(StagedLifted, Element<ModelPoint>)>, Error> {
    check_lift_values(&values, cx)?;
    for (_, _, _, _, values) in followers {
        check_lift_values(values, cx)?;
    }
    let is_plain_kind = matches!(
        kind,
        b"LINE" | b"CIRCLE" | b"ARC" | b"LWPOLYLINE" | b"TEXT" | b"INSERT"
    );
    if is_plain_kind && !has_ext_or_paper(&values) {
        let mut plain_attribs = Vec::new();
        let mut raw_attrib_count = 0u32;
        let mut followers_ok = true;
        for (f_rec, f_origin, f_handle, f_kind, f_vals) in followers {
            if f_kind == b"SEQEND" {
                continue;
            }
            if f_kind != b"ATTRIB" || has_ext_or_paper(f_vals) {
                followers_ok = false;
                break;
            }
            raw_attrib_count = raw_attrib_count.saturating_add(1);
            let f_obj = Object {
                kind: f_kind.clone(),
                section: Section::Entities,
                values: f_vals.clone(),
                origin: *f_origin,
            };
            if let Some(pa) =
                try_lift_plain_attrib(&&f_obj, state.charset, *f_rec, *f_origin, *f_handle)
            {
                plain_attribs.push(pa);
            } else {
                followers_ok = false;
                break;
            }
        }
        if followers_ok {
            let obj = Object {
                kind: kind.to_vec(),
                section: Section::Entities,
                values: values.clone(),
                origin,
            };
            let poly_stream = (kind == b"LWPOLYLINE").then_some(obj.values.as_slice());
            if let Some(plain) = try_lift_plain_entity(
                kind,
                &&obj,
                poly_stream,
                state.charset,
                record,
                origin,
                handle,
                plain_attribs,
                raw_attrib_count,
            ) {
                let mut temp_shapes = super::shape::LiveShapes::default();
                let mut temp_cat = state.catalog.clone();
                let temp_row = temp_shapes.push_plain(
                    plain.clone(),
                    &mut temp_cat,
                    unique_handle,
                    born,
                    &state.block_defs_by_lower,
                );
                let Some(el) = temp_shapes.to_element(&temp_row, &temp_cat) else {
                    return Ok(None);
                };
                return Ok(Some((
                    StagedLifted::Plain {
                        item: plain,
                        unique_handle,
                        born,
                    },
                    el,
                )));
            }
        }
    }

    // `HATCH`/`LEADER` が参照するモデル図形が常駐殻 DB にスタブ化されていなければ構造経路へ任せる
    if matches!(kind, b"HATCH" | b"LEADER") {
        let ref_code = if kind == b"HATCH" { 330 } else { 340 };
        for v in &values {
            if v.code == ref_code
                && let Data::Handle(h) = v.data
                && h != 0
                && db.get(h).is_none()
                && state.table.find_handle(h).is_some()
            {
                return Ok(None);
            }
        }
    }
    let has_102_or_360 = values.iter().any(|v| matches!(v.code, 102 | 360));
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
    let init_layer_len = out.layers.len();
    let init_lt_len = out.line_types.len();

    let obj_origin =
        if matches!(origin, Origin::New) && matches!(state.backing, LiveBacking::Dwg(_)) {
            Origin::Dwg { offset: 0, end: 0 }
        } else {
            origin
        };
    let main_obj = Object {
        kind: kind.to_vec(),
        section: Section::Entities,
        values,
        origin: obj_origin,
    };
    let src_ref = {
        let base = match origin {
            Origin::New => Ref::default(),
            Origin::Dwg { offset, end } => Ref::at_bytes(offset as u64, end as u64),
            Origin::Dxf { record: r } => Ref::at_record(r as u64),
        };
        match handle {
            Some(h) => base.with_key(Key::Handle(h)),
            None => base,
        }
    };
    let child_objs: Vec<(u32, Object)> = followers
        .iter()
        .filter(|(_, _, _, fk, _)| fk != b"SEQEND")
        .map(|(fr, fo, _, fk, fv)| {
            (
                *fr,
                Object {
                    kind: fk.clone(),
                    section: Section::Entities,
                    values: fv.clone(),
                    origin: *fo,
                },
            )
        })
        .collect();
    let child_refs: Vec<&Object> = child_objs.iter().map(|(_, o)| o).collect();

    // 診断を返すときは、開くときと同じく場所を落とさずに集める
    let mut diag = if notes.is_some() {
        Diagnostics::with_max_places(usize::MAX)
    } else {
        Diagnostics::new()
    };
    let (lifted_ok, stopped) = {
        let mut local_cx = Cx::new(cx.budget, &mut diag, cx.cancel);
        if extension_work(db, &main_obj, &mut local_cx).is_err() {
            (false, local_cx.check(Kind::Work, 0).err())
        } else {
            let lifted =
                lifter.entity(db, &main_obj, src_ref, &child_refs, &mut out, &mut local_cx);
            (lifted.is_ok(), local_cx.check(Kind::Work, 0).err())
        }
    };
    if let Some(stop) = stopped {
        cx.report(stop.to_diagnostic());
        return Err(Error::Stopped(stop));
    }
    if !lifted_ok || (notes.is_none() && !diag.is_empty()) {
        return Ok(None);
    }
    if let Some(notes) = notes {
        notes.extend(diag.into_vec());
    }
    // 新しい暗黙画層・線種を増やす変更は構造経路に任せる
    if out.layers.len() != init_layer_len || out.line_types.len() != init_lt_len {
        return Ok(None);
    }
    let Some(el) = out.model.pop() else {
        return Ok(None);
    };
    let drafts = out.extensions;
    let follower_records: Vec<u32> = followers.iter().map(|(r, ..)| *r).collect();
    let raw_attrib_count = if kind == b"INSERT" {
        child_objs.len() as u32
    } else {
        0
    };
    Ok(Some((
        StagedLifted::General {
            record,
            origin,
            handle,
            unique_handle,
            has_102_or_360,
            born,
            element: el.clone(),
            dxf_kind: kind.to_vec(),
            follower_records,
            raw_attrib_count,
            drafts,
            raw_layers: out.layers,
            raw_line_types: out.line_types,
        },
        el,
    )))
}

fn commit_staged_lifted(state: &mut LiveState, staged: StagedLifted) -> LiveRow {
    materialize_staged(
        &mut state.shapes,
        &mut state.catalog,
        &state.block_defs_by_lower,
        staged,
    )
}

fn materialize_staged(
    shapes: &mut LiveShapes,
    catalog: &mut SlotCatalog,
    block_defs_by_lower: &BTreeMap<String, u32>,
    staged: StagedLifted,
) -> LiveRow {
    match staged {
        StagedLifted::Plain {
            item,
            unique_handle,
            born,
        } => shapes.push_plain(item, catalog, unique_handle, born, block_defs_by_lower),
        StagedLifted::General {
            record,
            origin,
            handle,
            unique_handle,
            has_102_or_360,
            born,
            element,
            dxf_kind,
            follower_records,
            raw_attrib_count,
            drafts,
            raw_layers,
            raw_line_types,
        } => {
            let general: GeneralRow = general_from_element(
                element,
                &raw_layers,
                &raw_line_types,
                catalog,
                &dxf_kind,
                follower_records,
                raw_attrib_count,
                drafts,
            );
            shapes.push_general(
                record,
                origin,
                handle,
                unique_handle,
                has_102_or_360,
                born,
                general,
            )
        }
    }
}

pub(super) fn dxf_seed_from_values(vals: Option<&[Value]>) -> Option<u64> {
    vals?.iter().find_map(|v| match v.data {
        Data::Handle(seed) if v.code == 5 => Some(seed),
        _ => None,
    })
}

type PointStyleDelta = (
    Option<Vec<Value>>,
    Option<Vec<Value>>,
    Option<i16>,
    Option<f64>,
);

fn check_point_style_change(
    style: &PointStyle,
    cur_pdmode: Option<&[Value]>,
    cur_pdsize: Option<&[Value]>,
) -> Option<PointStyleDelta> {
    let size = match style.size {
        PointSize::Length(length) if length > 0.0 && length.is_finite() => length,
        PointSize::Screen(percent) if percent > 0.0 && percent.is_finite() => -percent,
        _ => return None,
    };
    let mark = match style.mark {
        PointMark::Dot => 0i64,
        PointMark::None => 1,
        PointMark::Plus => 2,
        PointMark::Cross => 3,
        PointMark::Tick => 4,
        _ => return None,
    };
    let mode_int = mark | if style.circle { 32 } else { 0 } | if style.square { 64 } else { 0 };
    let mode_vals = vec![Value {
        code: 70,
        data: Data::Int(mode_int),
    }];
    let same_mode = match cur_pdmode {
        None => mark == 0 && !style.circle && !style.square,
        Some(values) => *values == mode_vals,
    };
    let meaning = |sz: f64| match sz {
        sz if sz > 0.0 => PointSize::Length(sz),
        sz if sz < 0.0 => PointSize::Screen(-sz),
        _ => PointSize::Screen(5.0),
    };
    let same_size = match cur_pdsize {
        None => meaning(0.0) == style.size,
        Some(
            [
                Value {
                    code: 40,
                    data: Data::Real(was),
                },
            ],
        ) if was.is_finite() => meaning(*was) == style.size,
        Some(_) => false,
    };
    let dxf_mode = (!same_mode).then_some(mode_vals);
    let dxf_size = (!same_size).then(|| {
        vec![Value {
            code: 40,
            data: Data::Real(size),
        }]
    });
    let dwg_mode = (!same_mode).then(|| i16::try_from(mode_int).unwrap_or(0));
    let dwg_size = (!same_size).then_some(size);
    Some((dxf_mode, dxf_size, dwg_mode, dwg_size))
}

pub(super) type SeenTargetRow = (RowId, LiveRow, Element<ModelPoint>);

/// 対象の行を確かめる。開いたときの変換の診断がその行自身を指すものだけなら通す。通した行を変える側は、
/// その行の診断を差し替える（[`stage_row_notes`]）。ほかの図形・表・ヘッダーの診断が指す行は構造経路に任せる
pub(super) fn check_target_own_notes(
    state: &LiveState,
    target: &Seen,
    single_edit: bool,
    cx: &mut Cx<'_>,
) -> Result<Result<SeenTargetRow, FastAttempt>, Error> {
    if !target.id.starts_with("space/0/") || state.non_model_element_ids.contains(&target.id) {
        return Ok(Err(FastAttempt::Fallback));
    }
    if target.id.starts_with("space/0/r") && state.shifted_keyless_records().is_some() {
        // select は u32 のブロック番号を二分探索し、最大 64 語と 64 ビットを調べる。
        // 元の ID への引き直しで作る文字列は接頭辞 9 バイトと十進数の 10 桁まで。
        cx.check(Kind::Work, 160)
            .and_then(|()| cx.check(Kind::DecodedBytes, 19))
            .map_err(|stop| {
                cx.report(stop.to_diagnostic());
                Error::Stopped(stop)
            })?;
    }
    let Some(row_id) = resolve_model_target(state, &target.id) else {
        if single_edit {
            cx.report(
                Diagnostic::new(codes::CHANGE_ELEMENT_MISSING).with("id", target.id.as_str()),
            );
            return Err(Error::Rejected);
        }
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(row) = state.table.row(row_id).copied() else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let source = state.query_row_source(&row, cx)?;
    state.shapes.check_element_copy(&row, cx).map_err(|stop| {
        cx.report(stop.to_diagnostic().at(source.clone()));
        Error::Stopped(stop)
    })?;
    let Some(was) = state.shapes.to_element(&row, &state.catalog) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let cur_hash = Hash::element_checked(&was, cx).map_err(|stop| {
        cx.report(stop.to_diagnostic().at(source));
        Error::Stopped(stop)
    })?;
    if cur_hash != target.hash {
        if single_edit {
            cx.report(Diagnostic::new(codes::CHANGE_ELEMENT_STALE).with("id", target.id.as_str()));
            return Err(Error::Rejected);
        }
        return Ok(Err(FastAttempt::Fallback));
    }
    if state.shared_sources.contains(&was.source) || state.noted_elsewhere.contains(&was.source) {
        return Ok(Err(FastAttempt::Fallback));
    }
    Ok(Ok((row_id, row, was)))
}

/// 診断の出ていた行を持ち上げ直した診断を、その行の新しい診断として積む。`relifted` が `None` の行
/// （診断の出ていなかった行）は何もしない。場所がその行の出所でない診断があれば偽を返し、構造経路に任せる
pub(super) fn stage_row_notes(
    staged: &mut BTreeMap<RowId, Option<Vec<Diagnostic>>>,
    row_id: RowId,
    row: &LiveRow,
    relifted: Option<Vec<Diagnostic>>,
) -> bool {
    let Some(after) = relifted else {
        return true;
    };
    let own = row.source_ref();
    if after
        .iter()
        .flat_map(Diagnostic::places)
        .any(|place| !same_entity(&own, place))
    {
        return false;
    }
    staged.insert(row_id, (!after.is_empty()).then_some(after));
    true
}

pub(super) type StagedSymbolEdit = (u32, u32, Element<ModelPoint>, Element<ModelPoint>);

fn try_apply_fast(
    state: &mut LiveState,
    journal: &mut LiveJournal,
    changes: &Changes,
    cx: &mut Cx<'_>,
) -> FastAttempt {
    if changes.document.is_some()
        || state.duplicate_handles_global
        || matches!(state.backing, LiveBacking::FallbackDxf(_))
    {
        return FastAttempt::Fallback;
    }
    for edit in &changes.edits {
        let eligible = match edit {
            Edit::Transform { target, .. }
            | Edit::Restyle { target, .. }
            | Edit::Replace { target, .. } => {
                target.id.starts_with("space/0/")
                    || state.block_element_targets.contains_key(&target.id)
                    || state.sheet_element_targets.contains_key(&target.id)
            }
            Edit::Remove { target } => {
                target.id.starts_with("space/0/")
                    || state.sheet_element_targets.contains_key(&target.id)
            }
            Edit::Add { place, element } => {
                (place == "space/0" && matches!(element.as_ref(), Placed::Model(_)))
                    || (matches!(element.as_ref(), Placed::Paper(_))
                        && state.sheet_places.iter().any(|p| p == place))
            }
            Edit::AddSymbol { .. } => changes.edits.len() == 1,
            Edit::SetPointStyle { .. } => true,
            edit if is_table_edit(edit) => true,
            _ => false,
        };
        if !eligible {
            return FastAttempt::Fallback;
        }
    }

    let single_edit = changes.edits.len() == 1;
    let has_other_edits = changes.edits.iter().any(|e| !is_table_edit(e));
    // DWG は暗黙の画層・線種の並びを差分で持たないので、参照を動かす変更を構造経路に任せる
    let dwg_gate = !matches!(state.backing, LiveBacking::Dxf(_));
    let mut seen_targets: BTreeSet<&str> = BTreeSet::new();
    let mut row_actions: Vec<StagedRowAction> = Vec::with_capacity(changes.edits.len());
    // 開いたときに変換の診断が出ていた行の、変えたあとの診断（除く行は `None`）
    let mut staged_notes: BTreeMap<RowId, Option<Vec<Diagnostic>>> = BTreeMap::new();
    let mut symbol_edits: Vec<StagedSymbolEdit> = Vec::new();
    let mut sheet_plan = StagedSheetPlan::default();
    let mut staged_shell_ops: Vec<ShellOp> = Vec::new();
    let mut staged_removed_shell: BTreeSet<usize> = BTreeSet::new();
    let mut next_shell_pos = state.shell_db.objects().len();
    let mut model_ref_delta = ModelRefDelta::default();
    let mut table_step: Option<TableStep> = None;
    let mut parts_work = PartsWork::new();
    let mut deferred_rebuilds: Vec<DeferredPartsRebuild> = Vec::new();
    let space_model_owner = state.single_tables.model_owner;
    let space_paper_owner_h = match changes.edits.as_slice() {
        [Edit::AddSymbol { .. }] => None,
        _ => space_paper_owner(state),
    };
    let mut applied_out: Vec<Applied> = Vec::with_capacity(changes.edits.len());
    let mut new_point_style = state.point_style;

    let backend_patch = match &state.backing {
        LiveBacking::FallbackDxf(_) => return FastAttempt::Fallback,
        LiveBacking::Dxf(dxf) => {
            if dxf.entities_end_record.is_none()
                && changes
                    .edits
                    .iter()
                    .any(|e| matches!(e, Edit::Add { place, .. } if place == "space/0"))
            {
                return FastAttempt::Fallback;
            }
            let mut record_ops = Vec::new();
            let mut born_added = Vec::new();
            let mut removed_records = Vec::new();
            let mut keyless_removal = None;
            let mut block_endblk_added: Vec<(u64, u32)> = Vec::new();
            let mut touched_model: Vec<(Vec<u8>, Vec<Value>)> = Vec::new();
            let mut pdmode_override: Option<Vec<Value>> = None;
            let mut pdsize_override: Option<Vec<Value>> = None;
            let before_max_h = dxf
                .current_max_handle
                .or_else(|| state.current_max_handle());
            let mut cur_max_h = before_max_h;
            let mut next_born_rec = dxf.next_born_record;
            let mut table_edits: Vec<(usize, &Edit)> = Vec::new();

            if changes_add_table(changes) {
                match prepare_dxf_table_resources(
                    state,
                    dxf,
                    &mut parts_work,
                    &mut cur_max_h,
                    &mut next_born_rec,
                    &mut next_shell_pos,
                    &mut record_ops,
                    &mut born_added,
                    &mut staged_shell_ops,
                    cx,
                ) {
                    Ok(Ok(())) => {}
                    Ok(Err(fb)) => return fb,
                    Err(e) => return FastAttempt::Err(e),
                }
            }

            for (edit_idx, edit) in changes.edits.iter().enumerate() {
                if let Edit::AddSymbol { symbol } = edit {
                    match stage_named_symbol_dxf(
                        state,
                        dxf,
                        &mut parts_work,
                        symbol,
                        &mut cur_max_h,
                        &mut next_born_rec,
                        &mut next_shell_pos,
                        &mut born_added,
                        &mut block_endblk_added,
                        &mut staged_shell_ops,
                        cx,
                    ) {
                        Ok(Ok(applied)) => {
                            applied_out.push(applied);
                            continue;
                        }
                        Ok(Err(fb)) => return fb,
                        Err(error) => return FastAttempt::Err(error),
                    }
                }
                if is_table_edit(edit) {
                    table_edits.push((edit_idx, edit));
                    applied_out.push(Applied {
                        id: None,
                        hash: None,
                    });
                    continue;
                }
                if let Edit::Transform { target, .. }
                | Edit::Restyle { target, .. }
                | Edit::Replace { target, .. } = edit
                    && state.block_element_targets.contains_key(&target.id)
                {
                    if !seen_targets.insert(target.id.as_str()) {
                        return FastAttempt::Fallback;
                    }
                    match stage_block_element_dxf(
                        state,
                        dxf,
                        edit,
                        target,
                        single_edit,
                        &mut record_ops,
                        &mut symbol_edits,
                        &mut sheet_plan,
                        cx,
                    ) {
                        Ok(Ok(ap)) => {
                            applied_out.push(ap);
                            continue;
                        }
                        Ok(Err(fb)) => return fb,
                        Err(e) => return FastAttempt::Err(e),
                    }
                }
                if let Edit::Transform { target, .. }
                | Edit::Restyle { target, .. }
                | Edit::Replace { target, .. } = edit
                    && let Some(&(s_idx, e_idx)) = state.sheet_element_targets.get(&target.id)
                {
                    if !seen_targets.insert(target.id.as_str()) {
                        return FastAttempt::Fallback;
                    }
                    let is_parts_target =
                        matches!(edit, Edit::Transform { .. } | Edit::Replace { .. })
                            && state
                                .sheets
                                .get(s_idx as usize)
                                .and_then(|s| s.elements.get(e_idx as usize))
                                .is_some_and(|el| {
                                    matches!(el.shape, Shape::Dimension(_) | Shape::Table(_))
                                });
                    if is_parts_target {
                        match check_paper_parts_edit(state, edit_idx, edit, target, single_edit, cx)
                        {
                            Ok(Ok(rebuild)) => {
                                deferred_rebuilds.push(rebuild);
                                applied_out.push(Applied {
                                    id: None,
                                    hash: None,
                                });
                                continue;
                            }
                            Ok(Err(fb)) => return fb,
                            Err(e) => return FastAttempt::Err(e),
                        }
                    }
                    match stage_sheet_element_dxf(
                        state,
                        dxf,
                        edit,
                        target,
                        single_edit,
                        &mut record_ops,
                        &mut sheet_plan,
                        &mut model_ref_delta,
                        cx,
                    ) {
                        Ok(Ok(ap)) => {
                            applied_out.push(ap);
                            continue;
                        }
                        Ok(Err(fb)) => return fb,
                        Err(e) => return FastAttempt::Err(e),
                    }
                }
                if let Edit::Remove { target } = edit
                    && state.sheet_element_targets.contains_key(&target.id)
                {
                    if !seen_targets.insert(target.id.as_str()) {
                        return FastAttempt::Fallback;
                    }
                    match stage_paper_remove_dxf(
                        state,
                        dxf,
                        target,
                        single_edit,
                        &mut removed_records,
                        &mut staged_shell_ops,
                        &mut staged_removed_shell,
                        &mut sheet_plan,
                        &mut model_ref_delta,
                        &mut parts_work.dxf_table_count_changed,
                        cx,
                    ) {
                        Ok(Ok(ap)) => {
                            applied_out.push(ap);
                            continue;
                        }
                        Ok(Err(fb)) => return fb,
                        Err(e) => return FastAttempt::Err(e),
                    }
                }
                if let Edit::Add { place, element } = edit
                    && is_parts_placed(element.as_ref())
                {
                    match stage_parts_add_dxf(
                        state,
                        dxf,
                        &mut parts_work,
                        edit_idx,
                        place,
                        element.as_ref(),
                        &mut cur_max_h,
                        &mut next_born_rec,
                        &mut next_shell_pos,
                        &mut born_added,
                        &mut block_endblk_added,
                        &mut touched_model,
                        &mut staged_shell_ops,
                        &mut row_actions,
                        &mut sheet_plan,
                        &mut model_ref_delta,
                        cx,
                    ) {
                        Ok(Ok(ap)) => {
                            applied_out.push(ap);
                            continue;
                        }
                        Ok(Err(fb)) => return fb,
                        Err(e) => return FastAttempt::Err(e),
                    }
                }
                if let Edit::Add { place, element } = edit
                    && let Placed::Paper(new_el) = element.as_ref()
                {
                    match stage_paper_add_dxf(
                        state,
                        dxf,
                        place,
                        new_el,
                        &mut cur_max_h,
                        &mut next_born_rec,
                        &mut next_shell_pos,
                        &mut born_added,
                        &mut staged_shell_ops,
                        &mut sheet_plan,
                        &mut model_ref_delta,
                        cx,
                    ) {
                        Ok(Ok(ap)) => {
                            applied_out.push(ap);
                            continue;
                        }
                        Ok(Err(fb)) => return fb,
                        Err(e) => return FastAttempt::Err(e),
                    }
                }
                match edit {
                    Edit::SetPointStyle { style } => {
                        if !seen_targets.insert("point_style") {
                            return FastAttempt::Fallback;
                        }
                        let Some((dm, ds, _, _)) = check_point_style_change(
                            style,
                            dxf.header.pdmode.as_deref(),
                            dxf.header.pdsize.as_deref(),
                        ) else {
                            return FastAttempt::Fallback;
                        };
                        if let Some(m) = dm {
                            pdmode_override = Some(m);
                        }
                        if let Some(s) = ds {
                            pdsize_override = Some(s);
                        }
                        new_point_style = Some(*style);
                        applied_out.push(Applied {
                            id: None,
                            hash: None,
                        });
                    }
                    Edit::Remove { target } => {
                        if !seen_targets.insert(target.id.as_str()) {
                            return FastAttempt::Fallback;
                        }
                        let (row_id, row, _) =
                            match check_target_own_notes(state, target, single_edit, cx) {
                                Ok(Ok(found)) => found,
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            };
                        if single_edit
                            && row.kind == LiveKind::Line
                            && row.raw_handle().is_none()
                            && dxf
                                .keyless_records
                                .as_ref()
                                .is_some_and(|bits| bits.get(row.record as usize))
                        {
                            keyless_removal = Some(row.record);
                        } else if !state.non_unique_model_ids.is_empty()
                            || row.row_handle().is_none()
                        {
                            return FastAttempt::Fallback;
                        }
                        if row
                            .raw_handle()
                            .is_some_and(|h| state.forget_referenced_handles.contains(&h))
                            || !state.dep.dependents_of(row_id).is_empty()
                        {
                            return FastAttempt::Fallback;
                        }
                        removed_records.push(row.record);
                        // 素の LINE は従属レコード・拡張辞書を持たない。開いた行でも編集済みの行でも、
                        // 削除のために元のタグを復号したり、編集済みの値を複製したりする必要はない。
                        if keyless_removal.is_none() {
                            let Some((f_recs, raw_att)) = row_follower_records(state, &row) else {
                                return FastAttempt::Fallback;
                            };
                            if !f_recs.is_empty() || raw_att > 0 {
                                return FastAttempt::Fallback;
                            }
                            let Some((kind_vec, old_vals)) =
                                dxf.decode_current(row.record, row_fallback_kind(state, &row))
                            else {
                                return FastAttempt::Fallback;
                            };
                            if single::is_followed(&kind_vec, &old_vals) {
                                return FastAttempt::Fallback;
                            }
                            if kind_vec == b"ACAD_TABLE" {
                                parts_work.dxf_table_count_changed = true;
                            }
                            let owned = match resolve_entity_owned_xdict(
                                state,
                                &kind_vec,
                                &old_vals,
                                row.record,
                                None,
                                true,
                                &row.source_ref(),
                                &staged_removed_shell,
                                cx,
                            ) {
                                Ok(Some(list)) => list,
                                Ok(None) => return FastAttempt::Fallback,
                                Err(e) => return FastAttempt::Err(e),
                            };
                            for (pos, obj_rec, _, obj) in owned {
                                removed_records.push(obj_rec);
                                staged_removed_shell.insert(pos);
                                staged_shell_ops.push(ShellOp::Tombstone {
                                    pos,
                                    record: Some(obj_rec),
                                    object: obj,
                                });
                            }
                            if row.kind == LiveKind::General {
                                model_ref_delta.push_non_plain_object(
                                    row.record,
                                    &kind_vec,
                                    &old_vals,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    -1,
                                );
                            }
                        }
                        // 除いた図形は図面の範囲を変えない（範囲は狭めない）
                        if state.lift_notes.of_row(row_id).is_some() {
                            staged_notes.insert(row_id, None);
                        }
                        row_actions.push(StagedRowAction::Remove { row_id });
                        applied_out.push(Applied {
                            id: None,
                            hash: None,
                        });
                    }
                    Edit::Transform { target, transform } => {
                        if !seen_targets.insert(target.id.as_str()) {
                            return FastAttempt::Fallback;
                        }
                        let (row_id, row, was) =
                            match check_target_own_notes(state, target, single_edit, cx) {
                                Ok(Ok(found)) => found,
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            };
                        if matches!(was.shape, Shape::Dimension(_) | Shape::Table(_)) {
                            match check_model_parts_edit(
                                state,
                                edit_idx,
                                edit,
                                target,
                                single_edit,
                                cx,
                            ) {
                                Ok(Ok(rebuild)) => {
                                    deferred_rebuilds.push(rebuild);
                                    applied_out.push(Applied {
                                        id: None,
                                        hash: None,
                                    });
                                    continue;
                                }
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            }
                        }
                        let Some((f_recs, raw_att)) = row_follower_records(state, &row) else {
                            return FastAttempt::Fallback;
                        };
                        if let Shape::Symbol(sym) = &was.shape
                            && raw_att as usize != sym.attributes.len()
                        {
                            return FastAttempt::Fallback;
                        }
                        let Some((kind_vec, old_vals)) =
                            dxf.decode_current(row.record, row_fallback_kind(state, &row))
                        else {
                            return FastAttempt::Fallback;
                        };
                        let mut att_decoded: Vec<(u32, Vec<Value>)> =
                            Vec::with_capacity(f_recs.len());
                        for &f_rec in &f_recs {
                            let Some((fk, fv)) = dxf.decode_current(f_rec, b"ATTRIB") else {
                                return FastAttempt::Fallback;
                            };
                            if fk != b"ATTRIB" {
                                return FastAttempt::Fallback;
                            }
                            att_decoded.push((f_rec, fv));
                        }
                        let att_slices: Vec<&[Value]> =
                            att_decoded.iter().map(|(_, v)| v.as_slice()).collect();
                        let Some((new_vals, moved_atts)) = single::move_model(
                            &was,
                            &kind_vec,
                            &old_vals,
                            &att_slices,
                            transform,
                            state.charset,
                        ) else {
                            return FastAttempt::Fallback;
                        };
                        if moved_atts.len() != att_decoded.len() {
                            return FastAttempt::Fallback;
                        }
                        let Some(main_op) =
                            stage_dxf_record_op(dxf, row.record, &old_vals, new_vals.clone())
                        else {
                            return FastAttempt::Fallback;
                        };
                        record_ops.push(main_op);
                        // 書き戻しの参照（`dxf::write_back`）と同じく、図面の範囲は値を変えた図形と足した図形だけで広げる
                        if new_vals != old_vals {
                            touched_model.push((kind_vec.clone(), new_vals.clone()));
                        }

                        let mut old_att_refs: Vec<(u32, Vec<Value>)> =
                            if row.kind == LiveKind::General {
                                att_decoded.clone()
                            } else {
                                Vec::new()
                            };
                        let mut follower_tuples = Vec::with_capacity(moved_atts.len());
                        for ((f_rec, old_fv), new_fv) in att_decoded.into_iter().zip(moved_atts) {
                            let Some(f_op) =
                                stage_dxf_record_op(dxf, f_rec, &old_fv, new_fv.clone())
                            else {
                                return FastAttempt::Fallback;
                            };
                            let fh = crate::db::handle_of_values(b"ATTRIB", &new_fv);
                            let fo = if f_rec < dxf.source_records() {
                                Origin::Dxf {
                                    record: f_rec as usize,
                                }
                            } else {
                                Origin::New
                            };
                            record_ops.push(f_op);
                            if new_fv != old_fv {
                                touched_model.push((b"ATTRIB".to_vec(), new_fv.clone()));
                            }
                            follower_tuples.push((f_rec, fo, fh, b"ATTRIB".to_vec(), new_fv));
                        }

                        let mut relifted = state.lift_notes.of_row(row_id).map(|_| Vec::new());
                        let (lifted, after_el) = match stage_lift_model_entity(
                            state,
                            row.record,
                            row_origin(&row),
                            row.raw_handle(),
                            row.flags & ROW_UNIQUE_HANDLE != 0,
                            row.flags & ROW_BORN != 0,
                            &kind_vec,
                            new_vals.clone(),
                            &follower_tuples,
                            relifted.as_mut(),
                            cx,
                        ) {
                            Ok(Some(lifted)) => lifted,
                            Ok(None) => return FastAttempt::Fallback,
                            Err(error) => return FastAttempt::Err(error),
                        };
                        if row.kind == LiveKind::General {
                            model_ref_delta.push_non_plain_object(
                                row.record,
                                &kind_vec,
                                &old_vals,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                -1,
                            );
                            for (f_rec, old_fv) in old_att_refs.drain(..) {
                                model_ref_delta.push_non_plain_object(
                                    f_rec,
                                    b"ATTRIB",
                                    &old_fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    -1,
                                );
                            }
                        }
                        if matches!(lifted, StagedLifted::General { .. }) {
                            model_ref_delta.push_non_plain_object(
                                row.record,
                                &kind_vec,
                                &new_vals,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                1,
                            );
                            for (f_rec, _, _, fk, fv) in &follower_tuples {
                                model_ref_delta.push_non_plain_object(
                                    *f_rec,
                                    fk,
                                    fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    1,
                                );
                            }
                        }
                        let ap = match build_applied(&row, &after_el, cx) {
                            Ok(ap) => ap,
                            Err(e) => return FastAttempt::Err(e),
                        };
                        if !stage_row_notes(&mut staged_notes, row_id, &row, relifted) {
                            return FastAttempt::Fallback;
                        }
                        row_actions.push(StagedRowAction::Update { row_id, lifted });
                        applied_out.push(ap);
                    }
                    Edit::Restyle { target, style } => {
                        if !seen_targets.insert(target.id.as_str())
                            || (dwg_gate && state.catalog.has_implicit)
                        {
                            return FastAttempt::Fallback;
                        }
                        let (row_id, row, was) =
                            match check_target_own_notes(state, target, single_edit, cx) {
                                Ok(Ok(found)) => found,
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            };
                        let Some((f_recs, _)) = row_follower_records(state, &row) else {
                            return FastAttempt::Fallback;
                        };
                        let cur_layer = state.catalog.layer_name(row.layer_slot);
                        let cur_lt = match was.style.line_type {
                            Inherit::Own(lt_id) => state
                                .catalog
                                .slot_of_line_type_id(lt_id)
                                .and_then(|s| state.catalog.line_type_name(s)),
                            _ => None,
                        };
                        let new_layer = match style.layer {
                            None => None,
                            Some(lid) => {
                                Some(match resolve_layer_name_for_edit(&state.catalog, lid) {
                                    Some(n) => n,
                                    None => return FastAttempt::Fallback,
                                })
                            }
                        };
                        let new_lt = match style.line_type {
                            None => None,
                            Some(Inherit::Layer) => Some(RestyleLineType::Layer),
                            Some(Inherit::Block) => Some(RestyleLineType::Block),
                            Some(Inherit::Own(lt_id)) => {
                                let Some(slot) = state.catalog.slot_of_line_type_id(lt_id) else {
                                    return FastAttempt::Fallback;
                                };
                                let Some(name) = state.catalog.line_type_name(slot) else {
                                    return FastAttempt::Fallback;
                                };
                                Some(RestyleLineType::Named(name))
                            }
                        };
                        let Some((kind_vec, old_vals)) =
                            dxf.decode_current(row.record, row_fallback_kind(state, &row))
                        else {
                            return FastAttempt::Fallback;
                        };
                        // POLYLINE の VERTEX と SEQEND も変える構造の経路に任せる（#885）
                        if kind_vec == b"POLYLINE" {
                            return FastAttempt::Fallback;
                        }
                        let Some(new_vals) = single::restyle_model(
                            &state.single_tables,
                            &kind_vec,
                            &old_vals,
                            cur_layer,
                            cur_lt,
                            new_layer,
                            new_lt,
                            style.color,
                            style.line_type_scale,
                            style.line_weight,
                        ) else {
                            return FastAttempt::Fallback;
                        };
                        let Some(main_op) =
                            stage_dxf_record_op(dxf, row.record, &old_vals, new_vals.clone())
                        else {
                            return FastAttempt::Fallback;
                        };
                        record_ops.push(main_op);
                        if new_vals != old_vals {
                            touched_model.push((kind_vec.clone(), new_vals.clone()));
                        }

                        let mut follower_tuples = Vec::with_capacity(f_recs.len());
                        for &f_rec in &f_recs {
                            let Some((fk, fv)) = dxf.decode_current(f_rec, b"ATTRIB") else {
                                return FastAttempt::Fallback;
                            };
                            let fh = crate::db::handle_of_values(&fk, &fv);
                            let fo = if f_rec < dxf.source_records() {
                                Origin::Dxf {
                                    record: f_rec as usize,
                                }
                            } else {
                                Origin::New
                            };
                            follower_tuples.push((f_rec, fo, fh, fk, fv));
                        }
                        let mut relifted = state.lift_notes.of_row(row_id).map(|_| Vec::new());
                        let (lifted, after_el) = match stage_lift_model_entity(
                            state,
                            row.record,
                            row_origin(&row),
                            row.raw_handle(),
                            row.flags & ROW_UNIQUE_HANDLE != 0,
                            row.flags & ROW_BORN != 0,
                            &kind_vec,
                            new_vals.clone(),
                            &follower_tuples,
                            relifted.as_mut(),
                            cx,
                        ) {
                            Ok(Some(lifted)) => lifted,
                            Ok(None) => return FastAttempt::Fallback,
                            Err(error) => return FastAttempt::Err(error),
                        };
                        if row.kind == LiveKind::General {
                            model_ref_delta.push_non_plain_object(
                                row.record,
                                &kind_vec,
                                &old_vals,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                -1,
                            );
                            for (f_rec, _, _, fk, fv) in &follower_tuples {
                                model_ref_delta.push_non_plain_object(
                                    *f_rec,
                                    fk,
                                    fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    -1,
                                );
                            }
                        }
                        if matches!(lifted, StagedLifted::General { .. }) {
                            model_ref_delta.push_non_plain_object(
                                row.record,
                                &kind_vec,
                                &new_vals,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                1,
                            );
                            for (f_rec, _, _, fk, fv) in &follower_tuples {
                                model_ref_delta.push_non_plain_object(
                                    *f_rec,
                                    fk,
                                    fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    1,
                                );
                            }
                        }
                        let ap = match build_applied(&row, &after_el, cx) {
                            Ok(ap) => ap,
                            Err(e) => return FastAttempt::Err(e),
                        };
                        if !stage_row_notes(&mut staged_notes, row_id, &row, relifted) {
                            return FastAttempt::Fallback;
                        }
                        row_actions.push(StagedRowAction::Update { row_id, lifted });
                        applied_out.push(ap);
                    }
                    Edit::Replace { target, element } => {
                        if !seen_targets.insert(target.id.as_str())
                            || (dwg_gate && state.catalog.has_implicit)
                        {
                            return FastAttempt::Fallback;
                        }
                        let Placed::Model(now_el) = element.as_ref() else {
                            return FastAttempt::Fallback;
                        };
                        let (row_id, row, was) =
                            match check_target_own_notes(state, target, single_edit, cx) {
                                Ok(Ok(found)) => found,
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            };
                        if matches!(was.shape, Shape::Dimension(_) | Shape::Table(_)) {
                            match check_model_parts_edit(
                                state,
                                edit_idx,
                                edit,
                                target,
                                single_edit,
                                cx,
                            ) {
                                Ok(Ok(rebuild)) => {
                                    deferred_rebuilds.push(rebuild);
                                    applied_out.push(Applied {
                                        id: None,
                                        hash: None,
                                    });
                                    continue;
                                }
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            }
                        }
                        let Some((f_recs, raw_att)) = row_follower_records(state, &row) else {
                            return FastAttempt::Fallback;
                        };
                        let Some((kind_vec, old_vals)) =
                            dxf.decode_current(row.record, row_fallback_kind(state, &row))
                        else {
                            return FastAttempt::Fallback;
                        };
                        if now_el.shape != was.shape && single::moving_xdata(&old_vals).is_some() {
                            return FastAttempt::Fallback;
                        }
                        let mut att_decoded: Vec<(u32, Vec<Value>)> =
                            Vec::with_capacity(f_recs.len());
                        for &f_rec in &f_recs {
                            let Some((fk, fv)) = dxf.decode_current(f_rec, b"ATTRIB") else {
                                return FastAttempt::Fallback;
                            };
                            if fk != b"ATTRIB" {
                                return FastAttempt::Fallback;
                            }
                            att_decoded.push((f_rec, fv));
                        }
                        let att_slices: Vec<&[Value]> =
                            att_decoded.iter().map(|(_, v)| v.as_slice()).collect();
                        let Some((new_vals, changed_atts)) = single::replace_model_with_attribs(
                            &was,
                            now_el,
                            &kind_vec,
                            &old_vals,
                            &att_slices,
                            raw_att as usize,
                            state.charset,
                        ) else {
                            return FastAttempt::Fallback;
                        };
                        let Some(main_op) =
                            stage_dxf_record_op(dxf, row.record, &old_vals, new_vals.clone())
                        else {
                            return FastAttempt::Fallback;
                        };
                        record_ops.push(main_op);
                        if new_vals != old_vals {
                            touched_model.push((kind_vec.clone(), new_vals.clone()));
                        }

                        let mut old_att_refs: Vec<(u32, Vec<Value>)> =
                            if row.kind == LiveKind::General {
                                att_decoded.clone()
                            } else {
                                Vec::new()
                            };
                        let mut changed_map: BTreeMap<usize, Vec<Value>> =
                            changed_atts.into_iter().collect();
                        let mut follower_tuples = Vec::with_capacity(att_decoded.len());
                        for (idx, (f_rec, old_fv)) in att_decoded.into_iter().enumerate() {
                            let final_fv = if let Some(new_fv) = changed_map.remove(&idx) {
                                let Some(f_op) =
                                    stage_dxf_record_op(dxf, f_rec, &old_fv, new_fv.clone())
                                else {
                                    return FastAttempt::Fallback;
                                };
                                record_ops.push(f_op);
                                if new_fv != old_fv {
                                    touched_model.push((b"ATTRIB".to_vec(), new_fv.clone()));
                                }
                                new_fv
                            } else {
                                old_fv
                            };
                            let fh = crate::db::handle_of_values(b"ATTRIB", &final_fv);
                            let fo = if f_rec < dxf.source_records() {
                                Origin::Dxf {
                                    record: f_rec as usize,
                                }
                            } else {
                                Origin::New
                            };
                            follower_tuples.push((f_rec, fo, fh, b"ATTRIB".to_vec(), final_fv));
                        }

                        let mut relifted = state.lift_notes.of_row(row_id).map(|_| Vec::new());
                        let (lifted, after_el) = match stage_lift_model_entity(
                            state,
                            row.record,
                            row_origin(&row),
                            row.raw_handle(),
                            row.flags & ROW_UNIQUE_HANDLE != 0,
                            row.flags & ROW_BORN != 0,
                            &kind_vec,
                            new_vals.clone(),
                            &follower_tuples,
                            relifted.as_mut(),
                            cx,
                        ) {
                            Ok(Some(lifted)) => lifted,
                            Ok(None) => return FastAttempt::Fallback,
                            Err(error) => return FastAttempt::Err(error),
                        };
                        if row.kind == LiveKind::General {
                            model_ref_delta.push_non_plain_object(
                                row.record,
                                &kind_vec,
                                &old_vals,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                -1,
                            );
                            for (f_rec, old_fv) in old_att_refs.drain(..) {
                                model_ref_delta.push_non_plain_object(
                                    f_rec,
                                    b"ATTRIB",
                                    &old_fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    -1,
                                );
                            }
                        }
                        if matches!(lifted, StagedLifted::General { .. }) {
                            model_ref_delta.push_non_plain_object(
                                row.record,
                                &kind_vec,
                                &new_vals,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                1,
                            );
                            for (f_rec, _, _, fk, fv) in &follower_tuples {
                                model_ref_delta.push_non_plain_object(
                                    *f_rec,
                                    fk,
                                    fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    1,
                                );
                            }
                        }
                        let ap = match build_applied(&row, &after_el, cx) {
                            Ok(ap) => ap,
                            Err(e) => return FastAttempt::Err(e),
                        };
                        if !stage_row_notes(&mut staged_notes, row_id, &row, relifted) {
                            return FastAttempt::Fallback;
                        }
                        row_actions.push(StagedRowAction::Update { row_id, lifted });
                        applied_out.push(ap);
                    }
                    Edit::Add { element, .. } => {
                        let Placed::Model(new_el) = element.as_ref() else {
                            return FastAttempt::Fallback;
                        };
                        let seed = dxf_seed_from_values(dxf.header.handseed.as_deref());
                        let Some(first_h) = single::next_handle(cur_max_h, seed) else {
                            return FastAttempt::Fallback;
                        };
                        let Some((layer_name, lt_name, att_layers, att_lts)) =
                            collect_born_table_names(&state.catalog, new_el)
                        else {
                            return FastAttempt::Fallback;
                        };
                        let Some(born_recs) = single::born_model(
                            &state.single_tables,
                            new_el,
                            layer_name,
                            lt_name,
                            &att_layers,
                            &att_lts,
                            first_h,
                        ) else {
                            return FastAttempt::Fallback;
                        };
                        let Some((main_kind, main_vals)) = born_recs.first().cloned() else {
                            return FastAttempt::Fallback;
                        };
                        let main_rec_id = next_born_rec;
                        next_born_rec = next_born_rec.saturating_add(1);
                        let Ok(main_ov) =
                            dxf.build_born_overlay_checked(main_kind, &main_vals, None)
                        else {
                            return FastAttempt::Fallback;
                        };
                        born_added.push((main_rec_id, main_ov, main_vals.clone()));
                        touched_model.push((main_kind.to_vec(), main_vals.clone()));

                        let mut last_h = first_h;
                        let mut follower_tuples = Vec::new();
                        for (fk, fv) in born_recs.into_iter().skip(1) {
                            let f_rec_id = next_born_rec;
                            next_born_rec = next_born_rec.saturating_add(1);
                            let Ok(f_ov) = dxf.build_born_overlay_checked(fk, &fv, None) else {
                                return FastAttempt::Fallback;
                            };
                            if let Some(fh) = crate::db::handle_of_values(fk, &fv) {
                                last_h = last_h.max(fh);
                                follower_tuples.push((
                                    f_rec_id,
                                    Origin::New,
                                    Some(fh),
                                    fk.to_vec(),
                                    fv.clone(),
                                ));
                            }
                            born_added.push((f_rec_id, f_ov, fv.clone()));
                            touched_model.push((fk.to_vec(), fv));
                        }
                        cur_max_h = Some(cur_max_h.map_or(last_h, |m| m.max(last_h)));

                        let (lifted, after_el) = match stage_lift_model_entity(
                            state,
                            main_rec_id,
                            Origin::New,
                            Some(first_h),
                            true,
                            true,
                            main_kind,
                            main_vals.clone(),
                            &follower_tuples,
                            None,
                            cx,
                        ) {
                            Ok(Some(lifted)) => lifted,
                            Ok(None) => return FastAttempt::Fallback,
                            Err(error) => return FastAttempt::Err(error),
                        };
                        if matches!(lifted, StagedLifted::General { .. }) {
                            model_ref_delta.push_non_plain_object(
                                main_rec_id,
                                main_kind,
                                &main_vals,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                1,
                            );
                            for (f_rec, _, _, fk, fv) in &follower_tuples {
                                model_ref_delta.push_non_plain_object(
                                    *f_rec,
                                    fk,
                                    fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    1,
                                );
                            }
                        } else {
                            for (f_rec, _, _, fk, fv) in &follower_tuples {
                                if fk == b"SEQEND" {
                                    model_ref_delta.push_non_plain_object(
                                        *f_rec,
                                        fk,
                                        fv,
                                        state.charset,
                                        space_model_owner,
                                        space_paper_owner_h,
                                        state.duplicate_handles_global,
                                        1,
                                    );
                                }
                            }
                        }
                        let hash = match Hash::element_checked(&after_el, cx) {
                            Ok(h) => h,
                            Err(stop) => {
                                cx.report(stop.to_diagnostic());
                                return FastAttempt::Err(Error::Stopped(stop));
                            }
                        };
                        row_actions.push(StagedRowAction::Born { lifted });
                        applied_out.push(Applied {
                            id: Some(format!("space/0/h{first_h:X}")),
                            hash: Some(hash),
                        });
                    }
                    _ => return FastAttempt::Fallback,
                }
            }

            if !deferred_rebuilds.is_empty() {
                let rebuilds = std::mem::take(&mut deferred_rebuilds);
                match stage_deferred_rebuilds_dxf(
                    state,
                    dxf,
                    &mut parts_work,
                    rebuilds,
                    &mut cur_max_h,
                    &mut next_born_rec,
                    &mut next_shell_pos,
                    &mut record_ops,
                    &mut born_added,
                    &mut removed_records,
                    &block_endblk_added,
                    &mut touched_model,
                    &mut staged_shell_ops,
                    &mut staged_removed_shell,
                    &mut row_actions,
                    &mut sheet_plan,
                    &mut model_ref_delta,
                    &mut applied_out,
                    cx,
                ) {
                    Ok(Ok(())) => {}
                    Ok(Err(fb)) => return fb,
                    Err(e) => return FastAttempt::Err(e),
                }
            }
            if parts_work.dxf_table_count_changed
                && let Err(fb) = stage_dxf_table_class_counts(
                    state,
                    dxf,
                    &mut parts_work,
                    &model_ref_delta,
                    &staged_removed_shell,
                    &mut record_ops,
                    &mut born_added,
                    &mut staged_shell_ops,
                )
            {
                return fb;
            }
            if !table_edits.is_empty() && parts_work.has_structural_shell_work() {
                return FastAttempt::Fallback;
            }

            let mut header_extra_edits: BTreeMap<Vec<u8>, Vec<Value>> = BTreeMap::new();
            if !table_edits.is_empty() {
                match stage_table_edits_dxf(
                    state,
                    dxf,
                    changes,
                    &table_edits,
                    has_other_edits,
                    single_edit,
                    &mut seen_targets,
                    &mut cur_max_h,
                    &mut next_born_rec,
                    &mut next_shell_pos,
                    &mut record_ops,
                    &mut born_added,
                    &mut removed_records,
                    &mut header_extra_edits,
                    &mut staged_shell_ops,
                    &mut staged_removed_shell,
                    &mut symbol_edits,
                    &mut sheet_plan,
                    &mut model_ref_delta,
                    cx,
                ) {
                    Ok(Ok((step, table_applied))) => {
                        for (idx, ap) in table_applied {
                            if let Some(slot) = applied_out.get_mut(idx) {
                                *slot = ap;
                            }
                        }
                        table_step = Some(step);
                    }
                    Ok(Err(attempt)) => return attempt,
                    Err(err) => return FastAttempt::Err(err),
                }
            }

            let touched_refs: Vec<(&[u8], &[Value])> = touched_model
                .iter()
                .map(|(k, v)| (k.as_slice(), v.as_slice()))
                .collect();
            let Ok((mut after_header, _)) = dxf.compute_updated_header(
                &touched_refs,
                pdmode_override,
                pdsize_override,
                cur_max_h,
            ) else {
                return FastAttempt::Fallback;
            };
            merge_header_extra(&mut after_header, header_extra_edits);
            if after_header != dxf.base_header && dxf.header_record.is_none() {
                return FastAttempt::Fallback;
            }
            if dxf.binary_wide.is_some()
                && after_header != dxf.header
                && dxf.build_header_overlay_for(&after_header).is_err()
            {
                return FastAttempt::Fallback;
            }
            if !state.non_unique_model_ids.is_empty()
                && ((!removed_records.is_empty()
                    && removed_records.as_slice() != keyless_removal.as_slice())
                    || born_added.iter().any(|(_, ov, _)| {
                        ov.insert_before
                            .is_some_and(|at| dxf.entities_end_record.is_none_or(|end| at < end))
                    }))
            {
                return FastAttempt::Fallback;
            }
            FastBackendPatch::Dxf(DxfStepPatch {
                record_ops,
                born_added,
                removed_records,
                block_endblk_added,
                before_header: dxf.header.clone(),
                after_header,
                before_max_handle: before_max_h,
                after_max_handle: cur_max_h,
                before_max_handle_reference: dxf.max_handle_reference,
            })
        }
        LiveBacking::Dwg(dwg) => {
            let mut step_updated = Vec::new();
            let mut step_removed_handles = BTreeSet::new();
            let mut step_removed_by_block: BTreeMap<u64, BTreeSet<u64>> = BTreeMap::new();
            let mut step_added: Vec<(u64, Vec<u8>, Option<u64>)> = Vec::new();
            let mut step_control_ops = Vec::new();
            let mut step_table_name_ops = Vec::new();
            let mut owner_count_deltas = Vec::new();
            let mut step_new_seed: Option<u64> = None;
            let mut step_point_mode: Option<i16> = None;
            let mut step_point_size: Option<f64> = None;

            let mut patched_diffs = Vec::new();
            let mut born_diffs = Vec::new();
            let mut removed_records = Vec::new();

            let before_max_h = dwg
                .current_max_handle
                .or_else(|| state.current_max_handle());
            let before_meta = (
                dwg.handseed,
                dwg.point_mode_override,
                dwg.point_size_override,
                before_max_h,
            );
            let mut cur_seed = dwg.handseed;
            let mut cur_pmode = dwg.point_mode_override;
            let mut cur_psize = dwg.point_size_override;
            let mut cur_max_h = before_max_h;
            let mut next_born_rec = dwg.next_born_record;

            let cur_pdmode_val = cur_pmode.or_else(|| dwg.single.point_mode()).map(|m| {
                vec![Value {
                    code: 70,
                    data: Data::Int(i64::from(m)),
                }]
            });
            let cur_pdsize_val = cur_psize.or_else(|| dwg.single.point_size()).map(|s| {
                vec![Value {
                    code: 40,
                    data: Data::Real(s),
                }]
            });

            let mut table_edits: Vec<(usize, &Edit)> = Vec::new();
            for (edit_idx, edit) in changes.edits.iter().enumerate() {
                if let Edit::AddSymbol { symbol } = edit {
                    match stage_named_symbol_dwg(
                        state,
                        dwg,
                        &mut parts_work,
                        symbol,
                        &mut cur_seed,
                        &mut step_new_seed,
                        &mut cur_max_h,
                        &mut next_born_rec,
                        &mut next_shell_pos,
                        &mut step_added,
                        &mut step_control_ops,
                        &mut step_table_name_ops,
                        &mut born_diffs,
                        &mut staged_shell_ops,
                        cx,
                    ) {
                        Ok(Ok(applied)) => {
                            applied_out.push(applied);
                            continue;
                        }
                        Ok(Err(fb)) => return fb,
                        Err(error) => return FastAttempt::Err(error),
                    }
                }
                if is_table_edit(edit) {
                    table_edits.push((edit_idx, edit));
                    applied_out.push(Applied {
                        id: None,
                        hash: None,
                    });
                    continue;
                }
                if let Edit::Transform { target, .. }
                | Edit::Restyle { target, .. }
                | Edit::Replace { target, .. } = edit
                    && state.block_element_targets.contains_key(&target.id)
                {
                    if !seen_targets.insert(target.id.as_str()) {
                        return FastAttempt::Fallback;
                    }
                    match stage_block_element_dwg(
                        state,
                        dwg,
                        edit,
                        target,
                        single_edit,
                        &mut step_updated,
                        &mut patched_diffs,
                        &mut born_diffs,
                        &mut symbol_edits,
                        &mut sheet_plan,
                        cx,
                    ) {
                        Ok(Ok(ap)) => {
                            applied_out.push(ap);
                            continue;
                        }
                        Ok(Err(fb)) => return fb,
                        Err(e) => return FastAttempt::Err(e),
                    }
                }
                if let Edit::Transform { target, .. }
                | Edit::Restyle { target, .. }
                | Edit::Replace { target, .. } = edit
                    && let Some(&(s_idx, e_idx)) = state.sheet_element_targets.get(&target.id)
                {
                    if !seen_targets.insert(target.id.as_str()) {
                        return FastAttempt::Fallback;
                    }
                    let is_parts_target =
                        matches!(edit, Edit::Transform { .. } | Edit::Replace { .. })
                            && state
                                .sheets
                                .get(s_idx as usize)
                                .and_then(|s| s.elements.get(e_idx as usize))
                                .is_some_and(|el| {
                                    matches!(el.shape, Shape::Dimension(_) | Shape::Table(_))
                                });
                    if is_parts_target {
                        let rebuild = match check_paper_parts_edit(
                            state,
                            edit_idx,
                            edit,
                            target,
                            single_edit,
                            cx,
                        ) {
                            Ok(Ok(r)) => r,
                            Ok(Err(fb)) => return fb,
                            Err(e) => return FastAttempt::Err(e),
                        };
                        match try_stage_dwg_moved_table(
                            state,
                            dwg,
                            &parts_work,
                            &rebuild,
                            &mut step_updated,
                            &mut patched_diffs,
                            &mut born_diffs,
                            &mut row_actions,
                            &mut sheet_plan,
                            &mut model_ref_delta,
                            cx,
                        ) {
                            Ok(Ok(Some(ap))) => {
                                applied_out.push(ap);
                                continue;
                            }
                            Ok(Ok(None)) => {
                                deferred_rebuilds.push(rebuild);
                                applied_out.push(Applied {
                                    id: None,
                                    hash: None,
                                });
                                continue;
                            }
                            Ok(Err(fb)) => return fb,
                            Err(e) => return FastAttempt::Err(e),
                        }
                    }
                    match stage_sheet_element_dwg(
                        state,
                        dwg,
                        edit,
                        target,
                        single_edit,
                        &mut step_updated,
                        &mut patched_diffs,
                        &mut born_diffs,
                        &mut sheet_plan,
                        &mut model_ref_delta,
                        cx,
                    ) {
                        Ok(Ok(ap)) => {
                            applied_out.push(ap);
                            continue;
                        }
                        Ok(Err(fb)) => return fb,
                        Err(e) => return FastAttempt::Err(e),
                    }
                }
                if let Edit::Remove { target } = edit
                    && state.sheet_element_targets.contains_key(&target.id)
                {
                    if !seen_targets.insert(target.id.as_str()) {
                        return FastAttempt::Fallback;
                    }
                    match stage_paper_remove_dwg(
                        state,
                        dwg,
                        target,
                        single_edit,
                        &mut step_removed_handles,
                        &mut step_removed_by_block,
                        &mut removed_records,
                        &mut staged_shell_ops,
                        &mut staged_removed_shell,
                        &mut sheet_plan,
                        &mut model_ref_delta,
                        cx,
                    ) {
                        Ok(Ok(ap)) => {
                            applied_out.push(ap);
                            continue;
                        }
                        Ok(Err(fb)) => return fb,
                        Err(e) => return FastAttempt::Err(e),
                    }
                }
                if let Edit::Add { place, element } = edit
                    && is_parts_placed(element.as_ref())
                {
                    match stage_parts_add_dwg(
                        state,
                        dwg,
                        &mut parts_work,
                        edit_idx,
                        place,
                        element.as_ref(),
                        &mut cur_seed,
                        &mut step_new_seed,
                        &mut cur_max_h,
                        &mut next_born_rec,
                        &mut next_shell_pos,
                        &mut step_added,
                        &mut step_control_ops,
                        &mut step_table_name_ops,
                        &mut born_diffs,
                        &removed_records,
                        &mut staged_shell_ops,
                        &mut row_actions,
                        &mut sheet_plan,
                        &mut model_ref_delta,
                        cx,
                    ) {
                        Ok(Ok(ap)) => {
                            applied_out.push(ap);
                            continue;
                        }
                        Ok(Err(fb)) => return fb,
                        Err(e) => return FastAttempt::Err(e),
                    }
                }
                if let Edit::Add { place, element } = edit
                    && let Placed::Paper(new_el) = element.as_ref()
                {
                    match stage_paper_add_dwg(
                        state,
                        dwg,
                        place,
                        new_el,
                        &mut cur_seed,
                        &mut step_new_seed,
                        &mut cur_max_h,
                        &mut next_born_rec,
                        &mut next_shell_pos,
                        &mut step_added,
                        &step_removed_handles,
                        &mut born_diffs,
                        &mut staged_shell_ops,
                        &staged_removed_shell,
                        &mut sheet_plan,
                        &mut model_ref_delta,
                        cx,
                    ) {
                        Ok(Ok(ap)) => {
                            applied_out.push(ap);
                            continue;
                        }
                        Ok(Err(fb)) => return fb,
                        Err(e) => return FastAttempt::Err(e),
                    }
                }
                match edit {
                    Edit::SetPointStyle { style } => {
                        if !seen_targets.insert("point_style") {
                            return FastAttempt::Fallback;
                        }
                        if dwg.single.point_mode().is_none() || dwg.single.point_size().is_none() {
                            return FastAttempt::Fallback;
                        }
                        let Some((_, _, dm, ds)) = check_point_style_change(
                            style,
                            cur_pdmode_val.as_deref(),
                            cur_pdsize_val.as_deref(),
                        ) else {
                            return FastAttempt::Fallback;
                        };
                        if let Some(m) = dm {
                            step_point_mode = Some(m);
                            cur_pmode = Some(m);
                        }
                        if let Some(s) = ds {
                            step_point_size = Some(s);
                            cur_psize = Some(s);
                        }
                        new_point_style = Some(*style);
                        applied_out.push(Applied {
                            id: None,
                            hash: None,
                        });
                    }
                    Edit::Remove { target } => {
                        if !seen_targets.insert(target.id.as_str()) {
                            return FastAttempt::Fallback;
                        }
                        let (row_id, row, _) =
                            match check_target_own_notes(state, target, single_edit, cx) {
                                Ok(Ok(found)) => found,
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            };
                        if (dwg_gate && state.catalog.has_implicit)
                            || !state.non_unique_model_ids.is_empty()
                            || (row.flags & (ROW_HAS_HANDLE | ROW_UNIQUE_HANDLE)
                                != (ROW_HAS_HANDLE | ROW_UNIQUE_HANDLE))
                            || state.forget_referenced_handles.contains(&row.handle)
                            || step_removed_handles.contains(&row.handle)
                            || !state.dep.dependents_of(row_id).is_empty()
                        {
                            return FastAttempt::Fallback;
                        }
                        let Some((f_recs, raw_att)) = row_follower_records(state, &row) else {
                            return FastAttempt::Fallback;
                        };
                        if !f_recs.is_empty() || raw_att > 0 {
                            return FastAttempt::Fallback;
                        }
                        let (kind_vec, _, cur_enc, old_vals) =
                            match dwg.current_record_data(row.record, cx) {
                                Ok(Some(record)) => record,
                                Ok(None) => return FastAttempt::Fallback,
                                Err(error) => return FastAttempt::Err(error),
                            };
                        if single::is_followed(&kind_vec, &old_vals) {
                            return FastAttempt::Fallback;
                        }
                        let owned = match resolve_entity_owned_xdict(
                            state,
                            &kind_vec,
                            &old_vals,
                            row.record,
                            None,
                            true,
                            &row.source_ref(),
                            &staged_removed_shell,
                            cx,
                        ) {
                            Ok(Some(list)) => list,
                            Ok(None) => return FastAttempt::Fallback,
                            Err(e) => return FastAttempt::Err(e),
                        };
                        let ent_owner = if row.record < dwg.source_records() {
                            let mut group = Vec::with_capacity(1 + owned.len());
                            group.push((row.record as usize, row.handle, dwg.single.model_owner()));
                            for &(_, obj_rec, obj_h, ref obj) in &owned {
                                if step_removed_handles.contains(&obj_h) {
                                    return FastAttempt::Fallback;
                                }
                                group.push((obj_rec as usize, obj_h, obj.owner()));
                            }
                            let Some(owner) = dwg.single.can_unlink_entity_in_block(
                                &dwg.base_file,
                                row.record as usize,
                                &cur_enc,
                                &kind_vec,
                                &old_vals,
                                &group,
                                &dwg.owner_count_deltas,
                            ) else {
                                return FastAttempt::Fallback;
                            };
                            owner
                        } else {
                            if !owned.is_empty()
                                || !dwg.single.can_unlink_added_model_entity(
                                    row.handle, &cur_enc, &kind_vec, &old_vals,
                                )
                            {
                                return FastAttempt::Fallback;
                            }
                            let Some(model_owner) = dwg.single.model_owner() else {
                                return FastAttempt::Fallback;
                            };
                            model_owner
                        };
                        step_removed_handles.insert(row.handle);
                        step_removed_by_block
                            .entry(ent_owner)
                            .or_default()
                            .insert(row.handle);
                        removed_records.push(row.record);
                        for (pos, obj_rec, obj_h, obj) in owned {
                            step_removed_handles.insert(obj_h);
                            removed_records.push(obj_rec);
                            staged_removed_shell.insert(pos);
                            staged_shell_ops.push(ShellOp::Tombstone {
                                pos,
                                record: Some(obj_rec),
                                object: obj,
                            });
                        }
                        if row.kind == LiveKind::General {
                            model_ref_delta.push_non_plain_object(
                                row.record,
                                &kind_vec,
                                &old_vals,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                -1,
                            );
                        }
                        if state.lift_notes.of_row(row_id).is_some() {
                            staged_notes.insert(row_id, None);
                        }
                        row_actions.push(StagedRowAction::Remove { row_id });
                        applied_out.push(Applied {
                            id: None,
                            hash: None,
                        });
                    }
                    Edit::Transform { target, transform } => {
                        if !seen_targets.insert(target.id.as_str()) {
                            return FastAttempt::Fallback;
                        }
                        let (row_id, row, was) =
                            match check_target_own_notes(state, target, single_edit, cx) {
                                Ok(Ok(found)) => found,
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            };
                        if row.flags & ROW_HAS_HANDLE == 0 {
                            return FastAttempt::Fallback;
                        }
                        if matches!(was.shape, Shape::Dimension(_) | Shape::Table(_)) {
                            let rebuild = match check_model_parts_edit(
                                state,
                                edit_idx,
                                edit,
                                target,
                                single_edit,
                                cx,
                            ) {
                                Ok(Ok(r)) => r,
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            };
                            match try_stage_dwg_moved_table(
                                state,
                                dwg,
                                &parts_work,
                                &rebuild,
                                &mut step_updated,
                                &mut patched_diffs,
                                &mut born_diffs,
                                &mut row_actions,
                                &mut sheet_plan,
                                &mut model_ref_delta,
                                cx,
                            ) {
                                Ok(Ok(Some(ap))) => {
                                    applied_out.push(ap);
                                    continue;
                                }
                                Ok(Ok(None)) => {
                                    deferred_rebuilds.push(rebuild);
                                    applied_out.push(Applied {
                                        id: None,
                                        hash: None,
                                    });
                                    continue;
                                }
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            }
                        }
                        let Some((f_recs, raw_att)) = row_follower_records(state, &row) else {
                            return FastAttempt::Fallback;
                        };
                        if let Shape::Symbol(sym) = &was.shape
                            && raw_att as usize != sym.attributes.len()
                        {
                            return FastAttempt::Fallback;
                        }
                        let (kind_vec, sec, cur_enc, old_vals) =
                            match dwg.current_record_data(row.record, cx) {
                                Ok(Some(record)) => record,
                                Ok(None) => return FastAttempt::Fallback,
                                Err(error) => return FastAttempt::Err(error),
                            };
                        let mut att_decoded = Vec::with_capacity(f_recs.len());
                        for &f_rec in &f_recs {
                            let (fk, fs, fe, fv) = match dwg.current_record_data(f_rec, cx) {
                                Ok(Some(record)) => record,
                                Ok(None) => return FastAttempt::Fallback,
                                Err(error) => return FastAttempt::Err(error),
                            };
                            if fk != b"ATTRIB" {
                                return FastAttempt::Fallback;
                            }
                            let Some(fh) = crate::db::handle_of_values(b"ATTRIB", &fv) else {
                                return FastAttempt::Fallback;
                            };
                            att_decoded.push((f_rec, fh, fs, fe, fv));
                        }
                        let att_slices: Vec<&[Value]> = att_decoded
                            .iter()
                            .map(|(_, _, _, _, v)| v.as_slice())
                            .collect();
                        let Some((new_vals_raw, moved_atts_raw)) = single::move_model(
                            &was,
                            &kind_vec,
                            &old_vals,
                            &att_slices,
                            transform,
                            state.charset,
                        ) else {
                            return FastAttempt::Fallback;
                        };
                        if moved_atts_raw.len() != att_decoded.len() {
                            return FastAttempt::Fallback;
                        }
                        let Some(new_enc) = dwg.single.encode_entity_edit(
                            &cur_enc,
                            &kind_vec,
                            &old_vals,
                            &new_vals_raw,
                        ) else {
                            return FastAttempt::Fallback;
                        };
                        let (_, _, settled_vals) =
                            match dwg.single.decode_encoded_with_cx(row.handle, &new_enc, cx) {
                                Ok(Some(record)) => record,
                                Ok(None) => return FastAttempt::Fallback,
                                Err(error) => return FastAttempt::Err(error),
                            };
                        let old_main_for_ref =
                            (row.kind == LiveKind::General).then(|| old_vals.clone());
                        let old_atts_for_ref: Vec<(u32, Vec<Value>)> =
                            if row.kind == LiveKind::General {
                                att_decoded
                                    .iter()
                                    .map(|(f_rec, _, _, _, fv)| (*f_rec, fv.clone()))
                                    .collect()
                            } else {
                                Vec::new()
                            };
                        step_updated.push((
                            row.handle,
                            sec.clone(),
                            kind_vec.clone(),
                            old_vals,
                            new_vals_raw,
                        ));
                        record_dwg_diff(
                            dwg,
                            row.record,
                            row.handle,
                            &kind_vec,
                            sec,
                            settled_vals.clone(),
                            new_enc,
                            &mut patched_diffs,
                            &mut born_diffs,
                        );

                        let mut follower_tuples = Vec::with_capacity(moved_atts_raw.len());
                        for ((f_rec, fh, fs, fe, old_fv), new_fv_raw) in
                            att_decoded.into_iter().zip(moved_atts_raw)
                        {
                            let Some(f_new_enc) =
                                dwg.single
                                    .encode_entity_edit(&fe, b"ATTRIB", &old_fv, &new_fv_raw)
                            else {
                                return FastAttempt::Fallback;
                            };
                            let (_, _, f_settled) =
                                match dwg.single.decode_encoded_with_cx(fh, &f_new_enc, cx) {
                                    Ok(Some(record)) => record,
                                    Ok(None) => return FastAttempt::Fallback,
                                    Err(error) => return FastAttempt::Err(error),
                                };
                            step_updated.push((
                                fh,
                                fs.clone(),
                                b"ATTRIB".to_vec(),
                                old_fv,
                                new_fv_raw,
                            ));
                            record_dwg_diff(
                                dwg,
                                f_rec,
                                fh,
                                b"ATTRIB",
                                fs,
                                f_settled.clone(),
                                f_new_enc,
                                &mut patched_diffs,
                                &mut born_diffs,
                            );
                            let fo = dwg_follower_origin(dwg, f_rec);
                            follower_tuples.push((
                                f_rec,
                                fo,
                                Some(fh),
                                b"ATTRIB".to_vec(),
                                f_settled,
                            ));
                        }

                        let mut relifted = state.lift_notes.of_row(row_id).map(|_| Vec::new());
                        let (lifted, after_el) = match stage_lift_model_entity(
                            state,
                            row.record,
                            row_origin(&row),
                            row.raw_handle(),
                            row.flags & ROW_UNIQUE_HANDLE != 0,
                            row.flags & ROW_BORN != 0,
                            &kind_vec,
                            settled_vals.clone(),
                            &follower_tuples,
                            relifted.as_mut(),
                            cx,
                        ) {
                            Ok(Some(lifted)) => lifted,
                            Ok(None) => return FastAttempt::Fallback,
                            Err(error) => return FastAttempt::Err(error),
                        };
                        if let Some(old_m) = old_main_for_ref {
                            model_ref_delta.push_non_plain_object(
                                row.record,
                                &kind_vec,
                                &old_m,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                -1,
                            );
                            for (f_rec, old_fv) in old_atts_for_ref {
                                model_ref_delta.push_non_plain_object(
                                    f_rec,
                                    b"ATTRIB",
                                    &old_fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    -1,
                                );
                            }
                        }
                        if matches!(lifted, StagedLifted::General { .. }) {
                            model_ref_delta.push_non_plain_object(
                                row.record,
                                &kind_vec,
                                &settled_vals,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                1,
                            );
                            for (f_rec, _, _, fk, fv) in &follower_tuples {
                                model_ref_delta.push_non_plain_object(
                                    *f_rec,
                                    fk,
                                    fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    1,
                                );
                            }
                        }
                        let ap = match build_applied(&row, &after_el, cx) {
                            Ok(ap) => ap,
                            Err(e) => return FastAttempt::Err(e),
                        };
                        if !stage_row_notes(&mut staged_notes, row_id, &row, relifted) {
                            return FastAttempt::Fallback;
                        }
                        row_actions.push(StagedRowAction::Update { row_id, lifted });
                        applied_out.push(ap);
                    }
                    Edit::Restyle { target, style } => {
                        if !seen_targets.insert(target.id.as_str())
                            || (dwg_gate && state.catalog.has_implicit)
                        {
                            return FastAttempt::Fallback;
                        }
                        let (row_id, row, was) =
                            match check_target_own_notes(state, target, single_edit, cx) {
                                Ok(Ok(found)) => found,
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            };
                        if row.flags & ROW_HAS_HANDLE == 0 {
                            return FastAttempt::Fallback;
                        }
                        let Some((f_recs, _)) = row_follower_records(state, &row) else {
                            return FastAttempt::Fallback;
                        };
                        let cur_layer = state.catalog.layer_name(row.layer_slot);
                        let cur_lt = match was.style.line_type {
                            Inherit::Own(lt_id) => state
                                .catalog
                                .slot_of_line_type_id(lt_id)
                                .and_then(|s| state.catalog.line_type_name(s)),
                            _ => None,
                        };
                        let new_layer = match style.layer {
                            None => None,
                            Some(lid) => {
                                Some(match resolve_layer_name_for_edit(&state.catalog, lid) {
                                    Some(n) => n,
                                    None => return FastAttempt::Fallback,
                                })
                            }
                        };
                        let new_lt = match style.line_type {
                            None => None,
                            Some(Inherit::Layer) => Some(RestyleLineType::Layer),
                            Some(Inherit::Block) => Some(RestyleLineType::Block),
                            Some(Inherit::Own(lt_id)) => {
                                let Some(slot) = state.catalog.slot_of_line_type_id(lt_id) else {
                                    return FastAttempt::Fallback;
                                };
                                let Some(name) = state.catalog.line_type_name(slot) else {
                                    return FastAttempt::Fallback;
                                };
                                Some(RestyleLineType::Named(name))
                            }
                        };
                        let (kind_vec, sec, cur_enc, old_vals) =
                            match dwg.current_record_data(row.record, cx) {
                                Ok(Some(record)) => record,
                                Ok(None) => return FastAttempt::Fallback,
                                Err(error) => return FastAttempt::Err(error),
                            };
                        // POLYLINE の VERTEX と SEQEND も変える構造の経路に任せる（#885）
                        if kind_vec == b"POLYLINE" {
                            return FastAttempt::Fallback;
                        }
                        let Some(new_vals_raw) = single::restyle_model(
                            &state.single_tables,
                            &kind_vec,
                            &old_vals,
                            cur_layer,
                            cur_lt,
                            new_layer,
                            new_lt,
                            style.color,
                            style.line_type_scale,
                            style.line_weight,
                        ) else {
                            return FastAttempt::Fallback;
                        };
                        let Some(new_enc) = dwg.single.encode_entity_edit(
                            &cur_enc,
                            &kind_vec,
                            &old_vals,
                            &new_vals_raw,
                        ) else {
                            return FastAttempt::Fallback;
                        };
                        let (_, _, settled_vals) =
                            match dwg.single.decode_encoded_with_cx(row.handle, &new_enc, cx) {
                                Ok(Some(record)) => record,
                                Ok(None) => return FastAttempt::Fallback,
                                Err(error) => return FastAttempt::Err(error),
                            };
                        let old_main_for_ref =
                            (row.kind == LiveKind::General).then(|| old_vals.clone());
                        step_updated.push((
                            row.handle,
                            sec.clone(),
                            kind_vec.clone(),
                            old_vals,
                            new_vals_raw,
                        ));
                        record_dwg_diff(
                            dwg,
                            row.record,
                            row.handle,
                            &kind_vec,
                            sec,
                            settled_vals.clone(),
                            new_enc,
                            &mut patched_diffs,
                            &mut born_diffs,
                        );

                        let mut follower_tuples = Vec::with_capacity(f_recs.len());
                        for &f_rec in &f_recs {
                            let (fk, _, _, fv) = match dwg.current_record_data(f_rec, cx) {
                                Ok(Some(record)) => record,
                                Ok(None) => return FastAttempt::Fallback,
                                Err(error) => return FastAttempt::Err(error),
                            };
                            let fh = crate::db::handle_of_values(&fk, &fv);
                            let fo = dwg_follower_origin(dwg, f_rec);
                            follower_tuples.push((f_rec, fo, fh, fk, fv));
                        }
                        let mut relifted = state.lift_notes.of_row(row_id).map(|_| Vec::new());
                        let (lifted, after_el) = match stage_lift_model_entity(
                            state,
                            row.record,
                            row_origin(&row),
                            row.raw_handle(),
                            row.flags & ROW_UNIQUE_HANDLE != 0,
                            row.flags & ROW_BORN != 0,
                            &kind_vec,
                            settled_vals.clone(),
                            &follower_tuples,
                            relifted.as_mut(),
                            cx,
                        ) {
                            Ok(Some(lifted)) => lifted,
                            Ok(None) => return FastAttempt::Fallback,
                            Err(error) => return FastAttempt::Err(error),
                        };
                        if let Some(old_m) = old_main_for_ref {
                            model_ref_delta.push_non_plain_object(
                                row.record,
                                &kind_vec,
                                &old_m,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                -1,
                            );
                            for (f_rec, _, _, fk, fv) in &follower_tuples {
                                model_ref_delta.push_non_plain_object(
                                    *f_rec,
                                    fk,
                                    fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    -1,
                                );
                            }
                        }
                        if matches!(lifted, StagedLifted::General { .. }) {
                            model_ref_delta.push_non_plain_object(
                                row.record,
                                &kind_vec,
                                &settled_vals,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                1,
                            );
                            for (f_rec, _, _, fk, fv) in &follower_tuples {
                                model_ref_delta.push_non_plain_object(
                                    *f_rec,
                                    fk,
                                    fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    1,
                                );
                            }
                        }
                        let ap = match build_applied(&row, &after_el, cx) {
                            Ok(ap) => ap,
                            Err(e) => return FastAttempt::Err(e),
                        };
                        if !stage_row_notes(&mut staged_notes, row_id, &row, relifted) {
                            return FastAttempt::Fallback;
                        }
                        row_actions.push(StagedRowAction::Update { row_id, lifted });
                        applied_out.push(ap);
                    }
                    Edit::Replace { target, element } => {
                        if !seen_targets.insert(target.id.as_str())
                            || (dwg_gate && state.catalog.has_implicit)
                        {
                            return FastAttempt::Fallback;
                        }
                        let Placed::Model(now_el) = element.as_ref() else {
                            return FastAttempt::Fallback;
                        };
                        let (row_id, row, was) =
                            match check_target_own_notes(state, target, single_edit, cx) {
                                Ok(Ok(found)) => found,
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            };
                        if row.flags & ROW_HAS_HANDLE == 0 {
                            return FastAttempt::Fallback;
                        }
                        if matches!(was.shape, Shape::Dimension(_) | Shape::Table(_)) {
                            let rebuild = match check_model_parts_edit(
                                state,
                                edit_idx,
                                edit,
                                target,
                                single_edit,
                                cx,
                            ) {
                                Ok(Ok(r)) => r,
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            };
                            match try_stage_dwg_moved_table(
                                state,
                                dwg,
                                &parts_work,
                                &rebuild,
                                &mut step_updated,
                                &mut patched_diffs,
                                &mut born_diffs,
                                &mut row_actions,
                                &mut sheet_plan,
                                &mut model_ref_delta,
                                cx,
                            ) {
                                Ok(Ok(Some(ap))) => {
                                    applied_out.push(ap);
                                    continue;
                                }
                                Ok(Ok(None)) => {
                                    deferred_rebuilds.push(rebuild);
                                    applied_out.push(Applied {
                                        id: None,
                                        hash: None,
                                    });
                                    continue;
                                }
                                Ok(Err(fb)) => return fb,
                                Err(e) => return FastAttempt::Err(e),
                            }
                        }
                        let Some((f_recs, raw_att)) = row_follower_records(state, &row) else {
                            return FastAttempt::Fallback;
                        };
                        let (kind_vec, sec, cur_enc, old_vals) =
                            match dwg.current_record_data(row.record, cx) {
                                Ok(Some(record)) => record,
                                Ok(None) => return FastAttempt::Fallback,
                                Err(error) => return FastAttempt::Err(error),
                            };
                        if now_el.shape != was.shape && single::moving_xdata(&old_vals).is_some() {
                            return FastAttempt::Fallback;
                        }
                        let mut att_decoded = Vec::with_capacity(f_recs.len());
                        for &f_rec in &f_recs {
                            let (fk, fs, fe, fv) = match dwg.current_record_data(f_rec, cx) {
                                Ok(Some(record)) => record,
                                Ok(None) => return FastAttempt::Fallback,
                                Err(error) => return FastAttempt::Err(error),
                            };
                            if fk != b"ATTRIB" {
                                return FastAttempt::Fallback;
                            }
                            let Some(fh) = crate::db::handle_of_values(b"ATTRIB", &fv) else {
                                return FastAttempt::Fallback;
                            };
                            att_decoded.push((f_rec, fh, fs, fe, fv));
                        }
                        let att_slices: Vec<&[Value]> = att_decoded
                            .iter()
                            .map(|(_, _, _, _, v)| v.as_slice())
                            .collect();
                        let Some((new_vals_raw, changed_atts_raw)) =
                            single::replace_model_with_attribs(
                                &was,
                                now_el,
                                &kind_vec,
                                &old_vals,
                                &att_slices,
                                raw_att as usize,
                                state.charset,
                            )
                        else {
                            return FastAttempt::Fallback;
                        };
                        let Some(new_enc) = dwg.single.encode_entity_edit(
                            &cur_enc,
                            &kind_vec,
                            &old_vals,
                            &new_vals_raw,
                        ) else {
                            return FastAttempt::Fallback;
                        };
                        let (_, _, settled_vals) =
                            match dwg.single.decode_encoded_with_cx(row.handle, &new_enc, cx) {
                                Ok(Some(record)) => record,
                                Ok(None) => return FastAttempt::Fallback,
                                Err(error) => return FastAttempt::Err(error),
                            };
                        let old_main_for_ref =
                            (row.kind == LiveKind::General).then(|| old_vals.clone());
                        let old_atts_for_ref: Vec<(u32, Vec<Value>)> =
                            if row.kind == LiveKind::General {
                                att_decoded
                                    .iter()
                                    .map(|(f_rec, _, _, _, fv)| (*f_rec, fv.clone()))
                                    .collect()
                            } else {
                                Vec::new()
                            };
                        step_updated.push((
                            row.handle,
                            sec.clone(),
                            kind_vec.clone(),
                            old_vals,
                            new_vals_raw,
                        ));
                        record_dwg_diff(
                            dwg,
                            row.record,
                            row.handle,
                            &kind_vec,
                            sec,
                            settled_vals.clone(),
                            new_enc,
                            &mut patched_diffs,
                            &mut born_diffs,
                        );

                        let mut changed_map: BTreeMap<usize, Vec<Value>> =
                            changed_atts_raw.into_iter().collect();
                        let mut follower_tuples = Vec::with_capacity(att_decoded.len());
                        for (idx, (f_rec, fh, fs, fe, old_fv)) in
                            att_decoded.into_iter().enumerate()
                        {
                            let final_fv = if let Some(new_fv_raw) = changed_map.remove(&idx) {
                                let Some(f_new_enc) = dwg.single.encode_entity_edit(
                                    &fe,
                                    b"ATTRIB",
                                    &old_fv,
                                    &new_fv_raw,
                                ) else {
                                    return FastAttempt::Fallback;
                                };
                                let (_, _, f_settled) =
                                    match dwg.single.decode_encoded_with_cx(fh, &f_new_enc, cx) {
                                        Ok(Some(record)) => record,
                                        Ok(None) => return FastAttempt::Fallback,
                                        Err(error) => return FastAttempt::Err(error),
                                    };
                                step_updated.push((
                                    fh,
                                    fs.clone(),
                                    b"ATTRIB".to_vec(),
                                    old_fv,
                                    new_fv_raw,
                                ));
                                record_dwg_diff(
                                    dwg,
                                    f_rec,
                                    fh,
                                    b"ATTRIB",
                                    fs,
                                    f_settled.clone(),
                                    f_new_enc,
                                    &mut patched_diffs,
                                    &mut born_diffs,
                                );
                                f_settled
                            } else {
                                old_fv
                            };
                            let fo = dwg_follower_origin(dwg, f_rec);
                            follower_tuples.push((
                                f_rec,
                                fo,
                                Some(fh),
                                b"ATTRIB".to_vec(),
                                final_fv,
                            ));
                        }

                        let mut relifted = state.lift_notes.of_row(row_id).map(|_| Vec::new());
                        let (lifted, after_el) = match stage_lift_model_entity(
                            state,
                            row.record,
                            row_origin(&row),
                            row.raw_handle(),
                            row.flags & ROW_UNIQUE_HANDLE != 0,
                            row.flags & ROW_BORN != 0,
                            &kind_vec,
                            settled_vals.clone(),
                            &follower_tuples,
                            relifted.as_mut(),
                            cx,
                        ) {
                            Ok(Some(lifted)) => lifted,
                            Ok(None) => return FastAttempt::Fallback,
                            Err(error) => return FastAttempt::Err(error),
                        };
                        if let Some(old_m) = old_main_for_ref {
                            model_ref_delta.push_non_plain_object(
                                row.record,
                                &kind_vec,
                                &old_m,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                -1,
                            );
                            for (f_rec, old_fv) in old_atts_for_ref {
                                model_ref_delta.push_non_plain_object(
                                    f_rec,
                                    b"ATTRIB",
                                    &old_fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    -1,
                                );
                            }
                        }
                        if matches!(lifted, StagedLifted::General { .. }) {
                            model_ref_delta.push_non_plain_object(
                                row.record,
                                &kind_vec,
                                &settled_vals,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                1,
                            );
                            for (f_rec, _, _, fk, fv) in &follower_tuples {
                                model_ref_delta.push_non_plain_object(
                                    *f_rec,
                                    fk,
                                    fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    1,
                                );
                            }
                        }
                        let ap = match build_applied(&row, &after_el, cx) {
                            Ok(ap) => ap,
                            Err(e) => return FastAttempt::Err(e),
                        };
                        if !stage_row_notes(&mut staged_notes, row_id, &row, relifted) {
                            return FastAttempt::Fallback;
                        }
                        row_actions.push(StagedRowAction::Update { row_id, lifted });
                        applied_out.push(ap);
                    }
                    Edit::Add { element, .. } => {
                        let Placed::Model(new_el) = element.as_ref() else {
                            return FastAttempt::Fallback;
                        };
                        let Some(seed_val) = cur_seed else {
                            return FastAttempt::Fallback;
                        };
                        let Some(first_h) = single::next_handle(cur_max_h, Some(seed_val)) else {
                            return FastAttempt::Fallback;
                        };
                        let Some((layer_name, lt_name, att_layers, att_lts)) =
                            collect_born_table_names(&state.catalog, new_el)
                        else {
                            return FastAttempt::Fallback;
                        };
                        let mut tables_with_seed = state.single_tables.clone();
                        tables_with_seed.dwg_seed = Some(Some(seed_val));
                        let Some(born_recs) = single::born_model(
                            &tables_with_seed,
                            new_el,
                            layer_name,
                            lt_name,
                            &att_layers,
                            &att_lts,
                            first_h,
                        ) else {
                            return FastAttempt::Fallback;
                        };
                        let Some((encoded_list, next_seed)) =
                            dwg.single.encode_born_model(&born_recs, seed_val, |r| {
                                dwg.gone.contains(&(r as u32))
                                    || removed_records.contains(&(r as u32))
                            })
                        else {
                            return FastAttempt::Fallback;
                        };
                        if encoded_list.len() != born_recs.len() {
                            return FastAttempt::Fallback;
                        }
                        cur_seed = Some(next_seed);
                        step_new_seed = Some(next_seed);

                        let mut main_settled: Option<(u32, u64, &'static [u8], Vec<Value>)> = None;
                        let mut follower_tuples = Vec::new();
                        for (idx, ((b_kind, _), (bh, benc))) in
                            born_recs.into_iter().zip(encoded_list).enumerate()
                        {
                            let (_, _, b_vals) =
                                match dwg.single.decode_encoded_with_cx(bh, &benc, cx) {
                                    Ok(Some(record)) => record,
                                    Ok(None) => return FastAttempt::Fallback,
                                    Err(error) => return FastAttempt::Err(error),
                                };
                            let adopt_block = if idx == 0 {
                                dwg.single.model_owner()
                            } else {
                                None
                            };
                            let rec_id = next_born_rec;
                            next_born_rec = next_born_rec.saturating_add(1);
                            cur_max_h = Some(cur_max_h.map_or(bh, |m| m.max(bh)));

                            step_added.push((bh, benc.clone(), adopt_block));
                            born_diffs.push((
                                rec_id,
                                None,
                                DwgBornRecord {
                                    handle: bh,
                                    kind: b_kind.to_vec(),
                                    section: Section::Entities,
                                    values: b_vals.clone(),
                                    encoded: benc,
                                    adopt_block,
                                    control_op: None,
                                },
                            ));
                            if idx == 0 {
                                main_settled = Some((rec_id, bh, b_kind, b_vals));
                            } else {
                                follower_tuples.push((
                                    rec_id,
                                    Origin::New,
                                    Some(bh),
                                    b_kind.to_vec(),
                                    b_vals,
                                ));
                            }
                        }
                        let Some((main_rec_id, main_h, main_kind, main_vals)) = main_settled else {
                            return FastAttempt::Fallback;
                        };
                        let (lifted, after_el) = match stage_lift_model_entity(
                            state,
                            main_rec_id,
                            Origin::New,
                            Some(main_h),
                            true,
                            true,
                            main_kind,
                            main_vals.clone(),
                            &follower_tuples,
                            None,
                            cx,
                        ) {
                            Ok(Some(lifted)) => lifted,
                            Ok(None) => return FastAttempt::Fallback,
                            Err(error) => return FastAttempt::Err(error),
                        };
                        if matches!(lifted, StagedLifted::General { .. }) {
                            model_ref_delta.push_non_plain_object(
                                main_rec_id,
                                main_kind,
                                &main_vals,
                                state.charset,
                                space_model_owner,
                                space_paper_owner_h,
                                state.duplicate_handles_global,
                                1,
                            );
                            for (f_rec, _, _, fk, fv) in &follower_tuples {
                                model_ref_delta.push_non_plain_object(
                                    *f_rec,
                                    fk,
                                    fv,
                                    state.charset,
                                    space_model_owner,
                                    space_paper_owner_h,
                                    state.duplicate_handles_global,
                                    1,
                                );
                            }
                        } else {
                            for (f_rec, _, _, fk, fv) in &follower_tuples {
                                if fk == b"SEQEND" {
                                    model_ref_delta.push_non_plain_object(
                                        *f_rec,
                                        fk,
                                        fv,
                                        state.charset,
                                        space_model_owner,
                                        space_paper_owner_h,
                                        state.duplicate_handles_global,
                                        1,
                                    );
                                }
                            }
                        }
                        let hash = match Hash::element_checked(&after_el, cx) {
                            Ok(h) => h,
                            Err(stop) => {
                                cx.report(stop.to_diagnostic());
                                return FastAttempt::Err(Error::Stopped(stop));
                            }
                        };
                        row_actions.push(StagedRowAction::Born { lifted });
                        applied_out.push(Applied {
                            id: Some(format!("space/0/h{main_h:X}")),
                            hash: Some(hash),
                        });
                    }
                    _ => return FastAttempt::Fallback,
                }
            }

            if !deferred_rebuilds.is_empty() {
                let rebuilds = std::mem::take(&mut deferred_rebuilds);
                match stage_deferred_rebuilds_dwg(
                    state,
                    dwg,
                    &mut parts_work,
                    rebuilds,
                    &mut cur_seed,
                    &mut step_new_seed,
                    &mut cur_max_h,
                    &mut next_born_rec,
                    &mut next_shell_pos,
                    &mut step_updated,
                    &mut step_removed_handles,
                    &mut step_removed_by_block,
                    &mut step_added,
                    &mut owner_count_deltas,
                    &mut patched_diffs,
                    &mut born_diffs,
                    &mut removed_records,
                    &mut staged_shell_ops,
                    &mut staged_removed_shell,
                    &mut row_actions,
                    &mut sheet_plan,
                    &mut model_ref_delta,
                    &mut applied_out,
                    cx,
                ) {
                    Ok(Ok(())) => {}
                    Ok(Err(fb)) => return fb,
                    Err(e) => return FastAttempt::Err(e),
                }
            }
            if !table_edits.is_empty() && parts_work.has_structural_shell_work() {
                return FastAttempt::Fallback;
            }

            if !table_edits.is_empty() {
                match stage_table_edits_dwg(
                    state,
                    dwg,
                    changes,
                    &table_edits,
                    has_other_edits,
                    single_edit,
                    &mut seen_targets,
                    &mut cur_seed,
                    &mut step_new_seed,
                    &mut cur_max_h,
                    &mut next_born_rec,
                    &mut next_shell_pos,
                    &mut step_updated,
                    &mut step_removed_handles,
                    &mut step_added,
                    &mut step_control_ops,
                    &mut step_table_name_ops,
                    &mut owner_count_deltas,
                    &mut patched_diffs,
                    &mut born_diffs,
                    &mut removed_records,
                    &mut staged_shell_ops,
                    &mut staged_removed_shell,
                    &mut symbol_edits,
                    &mut sheet_plan,
                    &mut model_ref_delta,
                    cx,
                ) {
                    Ok(Ok((step, table_applied))) => {
                        for (idx, ap) in table_applied {
                            if let Some(slot) = applied_out.get_mut(idx) {
                                *slot = ap;
                            }
                        }
                        table_step = Some(step);
                    }
                    Ok(Err(attempt)) => return attempt,
                    Err(err) => return FastAttempt::Err(err),
                }
            }

            let after_meta = (cur_seed, cur_pmode, cur_psize, cur_max_h);
            FastBackendPatch::Dwg(DwgStepPatch {
                step_updated,
                step_removed_handles,
                step_removed_by_block,
                step_added,
                step_control_ops,
                step_table_name_ops,
                owner_count_deltas,
                step_new_seed,
                step_point_mode,
                step_point_size,
                patched_diffs,
                born_diffs,
                removed_records,
                before_max_handle_reference: dwg.max_handle_reference,
                before_meta,
                after_meta,
            })
        }
    };

    staged_notes.append(&mut parts_work.row_notes);
    // 診断の出ていた行を、診断を差し替えずに変える・除く段取りは、保持した診断が古くなるので構造経路に任せる
    if row_actions.iter().any(|action| match action {
        StagedRowAction::Update { row_id, .. } | StagedRowAction::Remove { row_id } => {
            state.lift_notes.of_row(*row_id).is_some() && !staged_notes.contains_key(row_id)
        }
        StagedRowAction::Born { .. } => false,
    }) {
        return FastAttempt::Fallback;
    }

    // 開いたときに変換の診断が出ていた用紙・ブロック定義の図形の、変えたあとの診断（除く図形は `None`）
    let element_notes = core::mem::take(&mut sheet_plan.element_notes);
    // 診断の出ていた図形を、診断を差し替えずに変える・除く段取りも、構造経路に任せる
    let stale = |was: &Ref| {
        matches!(was.key(), Some(Key::Handle(h))
            if state.lift_notes.of_element(h, was).is_some() && !element_notes.contains_key(&h))
    };
    if symbol_edits.iter().any(|(_, _, was, _)| stale(&was.source))
        || sheet_plan
            .edits
            .iter()
            .any(|(_, _, was, _, _)| stale(&was.source))
        || sheet_plan
            .removes
            .iter()
            .any(|(_, _, _, was)| stale(&was.source))
    {
        return FastAttempt::Fallback;
    }
    let Some((sheet_actions, non_model_drafts_change, sheet_followers_added)) =
        sheet_plan.finalize(state)
    else {
        return FastAttempt::Fallback;
    };

    // ブロック定義要素の編集から影響を受けるモデル空間の行を先に辿る（ここで止まれば `state` は不変）
    let mut changed_vnodes: Vec<RowId> = symbol_edits
        .iter()
        .filter_map(|&(def_idx, ..)| RowId::virtual_node(def_idx))
        .collect();
    changed_vnodes.sort_unstable();
    changed_vnodes.dedup();
    let affected_from_symbols = if changed_vnodes.is_empty() {
        Vec::new()
    } else {
        match state.dep.affected_rows_with_cx(&changed_vnodes, cx) {
            Ok(list) => list,
            Err(stop) => {
                cx.report(stop.to_diagnostic());
                return FastAttempt::Err(Error::Stopped(stop));
            }
        }
    };

    // 暗黙の画層・線種の並びを、変更後の参照から作り直す（ハッシュも変更後の番号で計算し直す）
    // 暗黙の名前がなく、新しい名前も足さない文書では何もしない（手間・予算・診断は従来のまま）
    let has_non_model_edits = !symbol_edits.is_empty() || !sheet_actions.is_empty();
    let implicit_step = if dwg_gate
        || !(state.catalog.has_implicit || stages_new_names(&state.catalog, &row_actions))
    {
        None
    } else {
        match plan_implicit(
            state,
            &row_actions,
            has_non_model_edits,
            &mut applied_out,
            cx,
        ) {
            Ok(Some(step)) => step,
            Ok(None) => return FastAttempt::Fallback,
            Err(error) => return FastAttempt::Err(error),
        }
    };
    if implicit_step.is_some() && table_step.as_ref().is_some_and(|t| t.catalog.is_some()) {
        return FastAttempt::Fallback;
    }
    let mut shift_work = record_shift_work(state, &backend_patch);
    if implicit_step.as_ref().is_some_and(|s| s.layer_shift)
        || table_step.as_ref().is_some_and(|s| s.layer_shift)
    {
        shift_work = shift_work.saturating_add(u64::from(state.table.live_count()));
    }
    if implicit_step
        .as_ref()
        .is_some_and(|s| !s.layer_id_remap.is_empty() || !s.line_type_id_remap.is_empty())
        || table_step
            .as_ref()
            .is_some_and(|s| !s.layer_id_remap.is_empty() || !s.line_type_id_remap.is_empty())
    {
        shift_work = shift_work.saturating_add(non_model_remap_work(state));
    }
    if shift_work > 0
        && let Err(stop) = cx.check(Kind::Work, shift_work)
    {
        cx.report(stop.to_diagnostic());
        return FastAttempt::Err(Error::Stopped(stop));
    }

    // 反映前の予算検査（ここで止まれば `state` も `journal` も 1 ビットも変わらない）
    let affected_count = row_actions
        .len()
        .saturating_add(affected_from_symbols.len())
        .saturating_add(symbol_edits.len())
        .saturating_add(sheet_actions.len());
    let external_source_count = row_actions.iter().fold(0u64, |total, action| {
        let StagedRowAction::Update { row_id, .. } = action else {
            return total;
        };
        total.saturating_add(
            state
                .external_dep_sources
                .get(row_id)
                .map_or(0, |sources| sources.len() as u64),
        )
    });
    let est_work = (affected_count.max(1) as u64)
        .saturating_add(external_source_count)
        .saturating_mul(4);
    if let Err(stop) = cx.check(Kind::Work, est_work) {
        cx.report(stop.to_diagnostic());
        return FastAttempt::Err(Error::Stopped(stop));
    }
    let est_display_bytes = (row_actions
        .len()
        .saturating_add(affected_from_symbols.len()) as u64)
        .saturating_mul(128)
        .saturating_add(external_source_count.saturating_mul(size_of::<RowId>() as u64));
    if let Err(stop) = cx.check(Kind::DecodedBytes, est_display_bytes) {
        cx.report(stop.to_diagnostic());
        return FastAttempt::Err(Error::Stopped(stop));
    }

    let symbol_step = parts_work.finish_symbol_step(state);
    let base_symbol_len = state.symbols.len();

    // ブロック定義要素・匿名ブロック定義の更新を先に反映して、以降の囲む箱の計算が更新後の定義を見るようにする
    if let Some(step) = &symbol_step {
        apply_symbol_step(state, step, true);
    }
    for (def_idx, elem_idx, _, after_el) in &symbol_edits {
        if let Some(sym) = state.symbols.get_mut(*def_idx as usize)
            && let Some(slot) = sym.space.elements.get_mut(*elem_idx as usize)
        {
            *slot = after_el.clone();
        }
    }
    apply_sheet_actions(
        &mut state.sheets,
        &mut state.sheet_element_targets,
        &mut state.non_model_element_ids,
        &sheet_actions,
        true,
    );

    let mut removed_set = BTreeSet::new();
    let mut explicit_rows = BTreeSet::new();
    for action in &row_actions {
        match action {
            StagedRowAction::Update { row_id, .. } => {
                explicit_rows.insert(*row_id);
            }
            StagedRowAction::Remove { row_id } => {
                removed_set.insert(*row_id);
                explicit_rows.insert(*row_id);
            }
            StagedRowAction::Born { .. } => {}
        }
    }

    // `LiveShapes` に新しい図形データを確定登録し、`Transaction` 用の操作列へ変換する
    enum PreparedRowOp {
        Update(RowId, LiveRow, [f64; 4], Option<Vec<RowId>>),
        Remove(RowId),
        Born(LiveRow, [f64; 4], Vec<RowId>),
    }
    let mut prepared_ops = Vec::with_capacity(
        row_actions
            .len()
            .saturating_add(affected_from_symbols.len()),
    );
    // 名前を足す途中で止まったら、カタログを元に戻す
    let catalog_before = state.catalog.clone();
    for action in row_actions {
        match action {
            StagedRowAction::Update { row_id, lifted } => {
                let row = commit_staged_lifted(state, lifted);
                let bbox = state.shapes.row_bounds(&row, &state.symbols);
                let mut dep_srcs = collect_row_dep_sources(
                    &state.shapes,
                    &state.block_defs_by_lower,
                    |h| {
                        state
                            .table
                            .find_handle(h)
                            .filter(|r| !removed_set.contains(r))
                    },
                    &row,
                );
                if let Some(external) = state.external_dep_sources.get(&row_id) {
                    dep_srcs.extend(external.iter().copied().filter(|source| {
                        state.table.is_alive(*source) && !removed_set.contains(source)
                    }));
                    dep_srcs.sort_unstable();
                    dep_srcs.dedup();
                }
                prepared_ops.push(PreparedRowOp::Update(row_id, row, bbox, Some(dep_srcs)));
            }
            StagedRowAction::Remove { row_id } => {
                prepared_ops.push(PreparedRowOp::Remove(row_id));
            }
            StagedRowAction::Born { lifted } => {
                let row = commit_staged_lifted(state, lifted);
                let bbox = state.shapes.row_bounds(&row, &state.symbols);
                let dep_srcs = collect_row_dep_sources(
                    &state.shapes,
                    &state.block_defs_by_lower,
                    |h| {
                        state
                            .table
                            .find_handle(h)
                            .filter(|r| !removed_set.contains(r))
                    },
                    &row,
                );
                prepared_ops.push(PreparedRowOp::Born(row, bbox, dep_srcs));
            }
        }
    }
    for &dep_rid in &affected_from_symbols {
        if dep_rid.is_virtual() || explicit_rows.contains(&dep_rid) {
            continue;
        }
        if let Some(&dep_row) = state.table.row(dep_rid) {
            let new_bbox = state.shapes.row_bounds(&dep_row, &state.symbols);
            prepared_ops.push(PreparedRowOp::Update(dep_rid, dep_row, new_bbox, None));
        }
    }

    let before_point_style = state.point_style;
    let mut step_history: History<LiveRow, FastBackendPatch> = History::new();
    let side = SideIndexes {
        grid: Some(&mut state.spatial),
        dirty_rows: None,
        dep: Some(&mut state.dep),
    };
    let txn_res = run_transaction::<LiveRow, FastBackendPatch, (), ()>(
        &mut state.table,
        side,
        &mut step_history,
        cx,
        |txn, _cx| {
            for op in prepared_ops {
                match op {
                    PreparedRowOp::Update(rid, row, bbox, dep_srcs) => {
                        txn.update_row(rid, row, bbox)?;
                        if let Some(srcs) = dep_srcs {
                            txn.set_dep_sources(rid, srcs)?;
                        }
                    }
                    PreparedRowOp::Remove(rid) => {
                        let _ = txn.remove_row(rid)?;
                    }
                    PreparedRowOp::Born(row, bbox, dep_srcs) => {
                        let rid = txn.insert_row(row, bbox)?;
                        if !dep_srcs.is_empty() {
                            txn.set_dep_sources(rid, dep_srcs)?;
                        }
                    }
                }
            }
            txn.push_patch(backend_patch.clone());
            Ok(())
        },
    );
    match txn_res {
        Ok(_) => {}
        Err(TxnError::Stop(stop)) => {
            if let Some(step) = &symbol_step {
                apply_symbol_step(state, step, false);
            }
            for (def_idx, elem_idx, before_el, _) in symbol_edits.iter().rev() {
                if let Some(sym) = state.symbols.get_mut(*def_idx as usize)
                    && let Some(slot) = sym.space.elements.get_mut(*elem_idx as usize)
                {
                    *slot = before_el.clone();
                }
            }
            apply_sheet_actions(
                &mut state.sheets,
                &mut state.sheet_element_targets,
                &mut state.non_model_element_ids,
                &sheet_actions,
                false,
            );
            state.catalog = catalog_before;
            cx.report(stop.to_diagnostic());
            return FastAttempt::Err(Error::Stopped(stop));
        }
        Err(TxnError::Stage(_) | TxnError::Rejected(())) => {
            if let Some(step) = &symbol_step {
                apply_symbol_step(state, step, false);
            }
            for (def_idx, elem_idx, before_el, _) in symbol_edits.iter().rev() {
                if let Some(sym) = state.symbols.get_mut(*def_idx as usize)
                    && let Some(slot) = sym.space.elements.get_mut(*elem_idx as usize)
                {
                    *slot = before_el.clone();
                }
            }
            apply_sheet_actions(
                &mut state.sheets,
                &mut state.sheet_element_targets,
                &mut state.non_model_element_ids,
                &sheet_actions,
                false,
            );
            state.catalog = catalog_before;
            return FastAttempt::Fallback;
        }
    }
    drop(catalog_before);
    if let Some((_, after_drafts)) = &non_model_drafts_change {
        state.non_model_drafts = after_drafts.clone();
    }
    for (parent_rec, f_recs) in &sheet_followers_added {
        state
            .sheet_insert_followers
            .insert(*parent_rec, f_recs.clone());
    }
    if let Some(step) = &table_step {
        apply_table_step(state, step, true);
    }
    if let Some(step) = &implicit_step {
        apply_implicit_step(state, step, true);
    }

    // 表示バッファー・形式別バックエンド・点スタイルを同期し、履歴へ積む
    match &mut state.backing {
        LiveBacking::Dxf(dxf) => {
            if let FastBackendPatch::Dxf(p) = &backend_patch {
                dxf.commit_patch(p);
            }
        }
        LiveBacking::Dwg(dwg) => {
            if let FastBackendPatch::Dwg(p) = &backend_patch {
                dwg.commit_patch(p, false);
            }
        }
        LiveBacking::FallbackDxf(_) => {}
    }
    state.point_style = new_point_style;

    let mut dirty_symbols: Vec<u32> = changed_vnodes
        .iter()
        .chain(&affected_from_symbols)
        .filter_map(|r| r.as_virtual())
        .collect();
    if let Some(step) = &symbol_step {
        dirty_symbols.extend(step.dirty_indices(base_symbol_len));
    }
    if implicit_step
        .as_ref()
        .is_some_and(|s| !s.layer_id_remap.is_empty())
        || table_step
            .as_ref()
            .is_some_and(|s| !s.layer_id_remap.is_empty())
    {
        dirty_symbols.extend(0..state.symbols.len() as u32);
    }
    dirty_symbols.sort_unstable();
    dirty_symbols.dedup();
    state.dirty_symbols.extend(dirty_symbols.iter().copied());

    sync_display_from_step_history(state, &step_history);
    if let Some(step) = &implicit_step
        && step.layer_shift
    {
        refresh_layer_display(state, &step.before.layer_remap);
    }
    if let Some(step) = &table_step
        && step.layer_shift
        && let Some((before_cat, _)) = &step.catalog
    {
        refresh_layer_display(state, &before_cat.layer_remap);
    }

    let mut shell_ops: Vec<ShellOp> = Vec::new();
    // バックエンドのレコード更新から `shell_db` の `BLOCKS` / `TABLES` / `OBJECTS` への同期差分を拾う
    match &backend_patch {
        FastBackendPatch::Dxf(p) => {
            for (rec, _, _, after_vals, _) in &p.record_ops {
                if let Some(&pos) = state.shell_pos_by_record.get(rec)
                    && !staged_removed_shell.contains(&pos)
                    && let Some(before) = state.shell_db.objects().get(pos)
                {
                    let mut after = before.clone();
                    after.values = after_vals.clone();
                    shell_ops.push(ShellOp::Replace {
                        pos,
                        before: before.clone(),
                        after,
                    });
                }
            }
            for (name, before_v, after_v) in [
                (
                    b"$HANDSEED".as_slice(),
                    &p.before_header.handseed,
                    &p.after_header.handseed,
                ),
                (
                    b"$EXTMIN".as_slice(),
                    &p.before_header.extmin,
                    &p.after_header.extmin,
                ),
                (
                    b"$EXTMAX".as_slice(),
                    &p.before_header.extmax,
                    &p.after_header.extmax,
                ),
                (
                    b"$PDMODE".as_slice(),
                    &p.before_header.pdmode,
                    &p.after_header.pdmode,
                ),
                (
                    b"$PDSIZE".as_slice(),
                    &p.before_header.pdsize,
                    &p.after_header.pdsize,
                ),
            ] {
                if before_v != after_v {
                    shell_ops.push(ShellOp::SetVar {
                        name: name.to_vec(),
                        before: before_v.clone(),
                        after: after_v.clone(),
                    });
                }
            }
        }
        FastBackendPatch::Dwg(p) => {
            for (rec, _, after_patch) in &p.patched_diffs {
                if let Some(&pos) = state.shell_pos_by_record.get(rec)
                    && !staged_removed_shell.contains(&pos)
                    && let Some(before) = state.shell_db.objects().get(pos)
                {
                    let mut after = before.clone();
                    after.values = after_patch.values.clone();
                    shell_ops.push(ShellOp::Replace {
                        pos,
                        before: before.clone(),
                        after,
                    });
                }
            }
            for (rec, before_born, after_born) in &p.born_diffs {
                if before_born.is_some()
                    && let Some(&pos) = state.shell_pos_by_record.get(rec)
                    && !staged_removed_shell.contains(&pos)
                    && let Some(before) = state.shell_db.objects().get(pos)
                {
                    let mut after = before.clone();
                    after.values = after_born.values.clone();
                    shell_ops.push(ShellOp::Replace {
                        pos,
                        before: before.clone(),
                        after,
                    });
                }
            }
            if p.before_meta.0 != p.after_meta.0
                && let Some(new_seed) = p.after_meta.0
            {
                let before_var = state.shell_db.variable(b"$HANDSEED").map(<[Value]>::to_vec);
                if before_var.is_some() {
                    shell_ops.push(ShellOp::SetVar {
                        name: b"$HANDSEED".to_vec(),
                        before: before_var,
                        after: Some(vec![Value {
                            code: 5,
                            data: Data::Handle(new_seed),
                        }]),
                    });
                }
            }
        }
    }
    shell_ops.extend(staged_shell_ops);
    // 確定したモデル行の平面 6 種・一般図形の参照増分を `model_ref_delta` に反映する
    if let Some(committed) = step_history.last_undo() {
        for diff in committed.existing() {
            match diff {
                ExistingRowDiff::Removed { before_row, .. } => {
                    model_ref_delta.push_plain_row(before_row, &state.shapes, state.charset, -1);
                }
                ExistingRowDiff::Updated {
                    before_row,
                    after_row,
                    ..
                } => {
                    model_ref_delta.push_plain_row(before_row, &state.shapes, state.charset, -1);
                    model_ref_delta.push_plain_row(after_row, &state.shapes, state.charset, 1);
                }
            }
        }
        for born in committed.born() {
            model_ref_delta.push_plain_row(&born.after_row, &state.shapes, state.charset, 1);
        }
    }
    state.apply_shell_ops(&shell_ops, true);
    state.model_refs.apply_delta(&model_ref_delta, true);
    let record_notes = table_step
        .as_mut()
        .map(|step| core::mem::take(&mut step.record_notes))
        .unwrap_or_default();
    let notes: Vec<NoteChange> = staged_notes
        .into_iter()
        .map(|(row, after)| (NoteOwner::Row(row), after))
        .chain(
            element_notes
                .into_iter()
                .map(|(handle, after)| (NoteOwner::Element(handle), after)),
        )
        .chain(
            record_notes
                .into_iter()
                .map(|(key, after)| (NoteOwner::Record(key), after)),
        )
        .map(|(owner, after)| (owner, state.lift_notes.set(owner, after.clone()), after))
        .collect();

    let drafts_bytes = non_model_drafts_change
        .as_ref()
        .map_or(0, |(b, a)| (b.len() + a.len()) * 160);
    let approx_bytes = step_history.bytes()
        + symbol_edits.len() * 256
        + sheet_actions
            .iter()
            .map(SheetAction::approx_bytes)
            .sum::<usize>()
        + sheet_followers_added.len() * 32
        + drafts_bytes
        + dirty_symbols.len() * 4
        + implicit_step.as_ref().map_or(0, ImplicitStep::bytes)
        + table_step.as_ref().map_or(0, TableStep::approx_bytes)
        + symbol_step.as_ref().map_or(0, SymbolStep::approx_bytes)
        + shell_ops.iter().map(ShellOp::approx_bytes).sum::<usize>()
        + model_ref_delta.approx_bytes()
        + notes
            .iter()
            .map(|(_, before, after)| {
                let count = |side: &Option<Vec<Diagnostic>>| side.as_ref().map_or(0, Vec::len);
                32 + (count(before) + count(after)) * 256
            })
            .sum::<usize>()
        + 64;
    journal.push_entry(JournalEntry::Fast(Box::new(FastEntry {
        step: step_history,
        symbol_edits,
        sheet_actions,
        sheet_followers_added,
        non_model_drafts_change,
        dirty_symbols,
        before_point_style,
        after_point_style: new_point_style,
        implicit: implicit_step.map(Box::new),
        tables: table_step.map(Box::new),
        symbols: symbol_step.map(Box::new),
        shell_ops,
        model_ref_delta,
        notes,
        approx_bytes,
    })));

    FastAttempt::Applied(applied_out)
}

/// 行の参照を暗黙スロットの増減として積む（表のスロットは並びが動かないので積まない）
fn push_slot_deltas(
    shapes: &LiveShapes,
    row: &LiveRow,
    count: i32,
    [layer_table, line_type_table]: [u32; 2],
    scratch: &mut [Vec<u32>; 2],
    deltas: &mut Vec<RefDelta>,
) {
    let [layers, line_types] = scratch;
    shapes.slot_refs(row, layers, line_types);
    for (line_type, slots, table) in [
        (false, &*layers, layer_table),
        (true, &*line_types, line_type_table),
    ] {
        for (order, &slot) in slots.iter().enumerate() {
            if slot >= table {
                deltas.push(RefDelta {
                    line_type,
                    slot,
                    key: (row.record, order as u32),
                    count,
                });
            }
        }
    }
}

/// 段階の行が、カタログにない画層・線種の名前を足しうるか（足すなら真。真でも足さないことはある）
fn stages_new_names(catalog: &SlotCatalog, row_actions: &[StagedRowAction]) -> bool {
    let layer = |name: &str| {
        !catalog
            .by_layer_lower
            .contains_key(&name.to_ascii_lowercase())
    };
    let line_type = |name: &str| {
        !catalog
            .by_line_type_lower
            .contains_key(&name.to_ascii_lowercase())
    };
    let plain = |style: &PlainStyle| {
        layer(&style.layer)
            || matches!(&style.line_type, PlainLineType::Own(name) if line_type(name))
    };
    row_actions.iter().any(|action| {
        let lifted = match action {
            StagedRowAction::Update { lifted, .. } | StagedRowAction::Born { lifted } => lifted,
            StagedRowAction::Remove { .. } => return false,
        };
        match lifted {
            StagedLifted::Plain { item, .. } => {
                plain(&item.style)
                    || matches!(&item.geom, PlainGeom::Insert { attribs, .. }
                        if attribs.iter().any(|attrib| plain(&attrib.style)))
            }
            // 画層の番号が名前の一覧の外なら「0」とする（`general_from_element`）
            StagedLifted::General {
                raw_layers,
                raw_line_types,
                ..
            } => {
                layer("0")
                    || raw_layers.iter().any(|l| layer(&l.name))
                    || raw_line_types.iter().any(|l| line_type(&l.name))
            }
        }
    })
}

#[cfg(test)]
thread_local! {
    /// `plan_implicit` を呼んだ回数（試験用）
    pub static PLAN_IMPLICIT_CALLS: core::cell::Cell<u32> = const { core::cell::Cell::new(0) };
}

/// 高速経路の変更で暗黙の画層・線種の並びがどう変わるかを、`state` を変えずに求める
///
/// 戻り値は、並びが変わらなければ `Ok(Some(None))`、構造経路に任せるなら `Ok(None)`。並びや番号が
/// 動くときは、`applied` のハッシュを変更後の番号で計算し直す。
fn plan_implicit(
    state: &LiveState,
    row_actions: &[StagedRowAction],
    has_non_model_edits: bool,
    applied: &mut [Applied],
    cx: &mut Cx<'_>,
) -> Result<Option<Option<ImplicitStep>>, Error> {
    #[cfg(test)]
    PLAN_IMPLICIT_CALLS.with(|calls| calls.set(calls.get() + 1));
    let checked = |cx: &mut Cx<'_>, amount: usize| {
        cx.check(Kind::Work, amount as u64).map_err(|stop| {
            cx.report(stop.to_diagnostic());
            Error::Stopped(stop)
        })
    };
    let tables = [state.implicit.layers.table, state.implicit.line_types.table];
    let mut shapes = LiveShapes::default();
    let mut catalog = state.catalog.clone();
    let mut deltas = Vec::new();
    let mut scratch = [Vec::new(), Vec::new()];
    let mut rows = Vec::new();
    checked(
        cx,
        row_actions.len() + state.catalog.layers.len() + state.catalog.line_types.len(),
    )?;
    for action in row_actions {
        match action {
            StagedRowAction::Update { row_id, lifted } => {
                let Some(old) = state.table.row(*row_id) else {
                    return Ok(None);
                };
                push_slot_deltas(&state.shapes, old, -1, tables, &mut scratch, &mut deltas);
                let row = materialize_staged(
                    &mut shapes,
                    &mut catalog,
                    &state.block_defs_by_lower,
                    lifted.clone(),
                );
                push_slot_deltas(&shapes, &row, 1, tables, &mut scratch, &mut deltas);
                rows.push(row);
            }
            StagedRowAction::Remove { row_id } => {
                let Some(old) = state.table.row(*row_id) else {
                    return Ok(None);
                };
                push_slot_deltas(&state.shapes, old, -1, tables, &mut scratch, &mut deltas);
            }
            StagedRowAction::Born { lifted } => {
                let row = materialize_staged(
                    &mut shapes,
                    &mut catalog,
                    &state.block_defs_by_lower,
                    lifted.clone(),
                );
                push_slot_deltas(&shapes, &row, 1, tables, &mut scratch, &mut deltas);
                rows.push(row);
            }
        }
    }
    checked(cx, deltas.len())?;
    let grew = catalog.layers.len() > state.catalog.layers.len()
        || catalog.line_types.len() > state.catalog.line_types.len();
    if !grew
        && super::implicit::net_deltas(&deltas, false).is_empty()
        && super::implicit::net_deltas(&deltas, true).is_empty()
    {
        return Ok(Some(None));
    }
    let LiveBacking::Dxf(dxf) = &state.backing else {
        return Ok(None);
    };
    let Some(projection) =
        state
            .implicit
            .project(&state.catalog, &catalog, &deltas, dxf.next_born_record)
    else {
        return Ok(None);
    };
    // 用紙・ブロック定義が参照するスロットが生きたまま番号が動く場合は、非モデル要素の番号を差し替える
    for (slot, entry) in state.catalog.layers.iter().enumerate() {
        if entry.pinned_outside_model
            && projection
                .layer_remap
                .get(slot)
                .is_none_or(|id| id.0 == INACTIVE)
        {
            return Ok(None);
        }
    }
    for (slot, entry) in state.catalog.line_types.iter().enumerate() {
        if entry.pinned_outside_model
            && projection
                .line_type_remap
                .get(slot)
                .is_none_or(|id| id.0 == INACTIVE)
        {
            return Ok(None);
        }
    }
    if let Some(slot) = state.default_line_type_slot
        && projection
            .line_type_remap
            .get(slot as usize)
            .is_none_or(|id| id.0 == INACTIVE)
    {
        return Ok(None);
    }
    let layer_id_remap: Vec<(LayerId, LayerId)> = state
        .catalog
        .layer_remap
        .iter()
        .zip(&projection.layer_remap)
        .filter_map(|(&old, &new)| {
            (old.0 != INACTIVE && new.0 != INACTIVE && old != new).then_some((old, new))
        })
        .collect();
    let line_type_id_remap: Vec<(LineTypeId, LineTypeId)> = state
        .catalog
        .line_type_remap
        .iter()
        .zip(&projection.line_type_remap)
        .filter_map(|(&old, &new)| {
            (old.0 != INACTIVE && new.0 != INACTIVE && old != new).then_some((old, new))
        })
        .collect();
    if has_non_model_edits && (!layer_id_remap.is_empty() || !line_type_id_remap.is_empty()) {
        return Ok(None);
    }
    catalog.active_layer_slots = projection.active_layer_slots;
    catalog.layer_remap = projection.layer_remap;
    catalog.active_line_type_slots = projection.active_line_type_slots;
    catalog.line_type_remap = projection.line_type_remap;

    let layer_shift = !layer_id_remap.is_empty();
    let moved = grew
        || catalog.layer_remap.get(..state.catalog.layer_remap.len())
            != Some(state.catalog.layer_remap.as_slice())
        || catalog
            .line_type_remap
            .get(..state.catalog.line_type_remap.len())
            != Some(state.catalog.line_type_remap.as_slice());
    if moved {
        checked(cx, rows.len())?;
        for row in &rows {
            if row.flags & (ROW_HAS_HANDLE | ROW_UNIQUE_HANDLE)
                != (ROW_HAS_HANDLE | ROW_UNIQUE_HANDLE)
            {
                continue;
            }
            let Some(element) = shapes.to_element(row, &catalog) else {
                return Ok(None);
            };
            let id = format!("space/0/h{:X}", row.handle);
            let Some(entry) = applied
                .iter_mut()
                .find(|entry| entry.id.as_deref() == Some(id.as_str()))
            else {
                continue;
            };
            let hash = Hash::element_checked(&element, cx).map_err(|stop| {
                cx.report(stop.to_diagnostic().at(element.source.clone()));
                Error::Stopped(stop)
            })?;
            entry.hash = Some(hash);
        }
    }
    Ok(Some(Some(ImplicitStep {
        before: state.catalog.clone(),
        after: catalog,
        deltas,
        layer_shift,
        layer_id_remap,
        line_type_id_remap,
    })))
}

fn sync_display_from_step_history(
    state: &mut LiveState,
    step_history: &History<LiveRow, FastBackendPatch>,
) {
    if let Some(committed) = step_history.last_undo() {
        reapply_display_for_txn(state, committed);
    }
}

pub(super) fn stage_dxf_record_op(
    dxf: &super::backing::DxfLiveBacking,
    record: u32,
    old_vals: &[Value],
    new_vals: Vec<Value>,
) -> Option<super::backing::DxfRecordOp> {
    let edits = diff_values(1, old_vals, &new_vals).ok()?;
    let created_overlay = !dxf.overlay.contains_key(&record);
    let mut temp_ov = match dxf.overlay.get(&record) {
        Some(existing) => existing.clone(),
        None => dxf.overlay_from_source(record)?,
    };
    let ops = apply_tag_edits(&mut temp_ov.tags, edits)?;
    for op in &ops {
        match op {
            crate::dxf::live_io::AppliedTagOp::Set { at, after, .. } => {
                let code = temp_ov.tags.get(*at)?.code;
                if code == 0 || !dxf.tag_value_encodable(code, after) {
                    return None;
                }
            }
            crate::dxf::live_io::AppliedTagOp::Insert { inserted, .. } => {
                let bytes = inserted.edited.as_deref()?;
                if inserted.code == 0 || !dxf.tag_value_encodable(inserted.code, bytes) {
                    return None;
                }
            }
            crate::dxf::live_io::AppliedTagOp::Remove { at, .. } => {
                if *at == 0 {
                    return None;
                }
            }
        }
    }
    let before_edited = dxf.edited_values.get(&record).cloned();
    Some((record, ops, before_edited, new_vals, created_overlay))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn record_dwg_diff(
    dwg: &super::backing::DwgLiveBacking,
    record: u32,
    handle: u64,
    kind: &[u8],
    section: Section,
    settled_vals: Vec<Value>,
    new_enc: Vec<u8>,
    patched_diffs: &mut Vec<(u32, Option<DwgRecordPatch>, DwgRecordPatch)>,
    born_diffs: &mut Vec<(u32, Option<DwgBornRecord>, DwgBornRecord)>,
) {
    if record < dwg.source_records() {
        let before = dwg.patched.get(&record).cloned();
        patched_diffs.push((
            record,
            before,
            DwgRecordPatch {
                kind: kind.to_vec(),
                section,
                values: settled_vals,
                encoded: new_enc,
            },
        ));
    } else if let Some(prev_born) = dwg.born.get(&record).cloned() {
        let section = prev_born.section.clone();
        let adopt_block = prev_born.adopt_block;
        let control_op = prev_born.control_op;
        born_diffs.push((
            record,
            Some(prev_born),
            DwgBornRecord {
                handle,
                kind: kind.to_vec(),
                section,
                values: settled_vals,
                encoded: new_enc,
                adopt_block,
                control_op,
            },
        ));
    }
}

pub(super) fn dwg_follower_origin(dwg: &super::backing::DwgLiveBacking, record: u32) -> Origin {
    if record < dwg.source_records()
        && let Some((_, _, _, span)) = dwg.base_file.entry_summary(record as usize)
    {
        Origin::Dwg {
            offset: span.start,
            end: span.end,
        }
    } else {
        Origin::New
    }
}

fn build_applied(
    row: &LiveRow,
    after_el: &Element<ModelPoint>,
    cx: &mut Cx<'_>,
) -> Result<Applied, Error> {
    if row.flags & (ROW_HAS_HANDLE | ROW_UNIQUE_HANDLE) != (ROW_HAS_HANDLE | ROW_UNIQUE_HANDLE) {
        let _ = work(cx, 1, &after_el.source);
        return Ok(Applied {
            id: None,
            hash: None,
        });
    }
    let hash = Hash::element_checked(after_el, cx).map_err(|stop| {
        cx.report(stop.to_diagnostic().at(after_el.source.clone()));
        Error::Stopped(stop)
    })?;
    Ok(Applied {
        id: Some(format!("space/0/h{:X}", row.handle)),
        hash: Some(hash),
    })
}

type BornTableNames<'a> = (
    &'a str,
    Option<&'a str>,
    Vec<(LayerId, String)>,
    Vec<(LineTypeId, String)>,
);

pub(super) fn collect_born_table_names<'a, P>(
    catalog: &'a super::shape::SlotCatalog,
    el: &Element<P>,
) -> Option<BornTableNames<'a>> {
    let layer_name = resolve_layer_name_for_edit(catalog, el.layer)?;
    let lt_name = match el.style.line_type {
        Inherit::Layer | Inherit::Block => None,
        Inherit::Own(lt_id) => {
            let slot = catalog.slot_of_line_type_id(lt_id)?;
            Some(catalog.line_type_name(slot)?)
        }
    };
    let mut att_layers = Vec::new();
    let mut att_lts = Vec::new();
    if let Shape::Symbol(sym) = &el.shape {
        for attr in &sym.attributes {
            let a_lname = resolve_layer_name_for_edit(catalog, attr.layer)?;
            att_layers.push((attr.layer, a_lname.to_owned()));
            if let Inherit::Own(lt_id) = attr.style.line_type {
                let slot = catalog.slot_of_line_type_id(lt_id)?;
                let name = catalog.line_type_name(slot)?;
                att_lts.push((lt_id, name.to_owned()));
            }
        }
    }
    Some((layer_name, lt_name, att_layers, att_lts))
}

fn apply_structural(
    state: &mut LiveState,
    journal: &mut LiveJournal,
    changes: &Changes,
    copy_place: Option<&str>,
    threads: usize,
    cx: &mut Cx<'_>,
) -> Result<Vec<Applied>, Error> {
    let format = state.backing.format();
    if copy_place.is_some() {
        work(cx, changes.edits.len() as u64, &Ref::default())?;
    }
    fn copies<'a, F>(changes: &Changes, place: Option<&'a str>) -> Vec<crate::CopyFrom<'a, F>> {
        if place.is_none() {
            return Vec::new();
        }
        changes
            .edits
            .iter()
            .map(|_| crate::CopyFrom { place, from: None })
            .collect()
    }
    // 読み直すバイト列は、出所の位置を合わせている保存で作る。診断の場所が、直前に返した保存の位置になる
    let before_bytes = state.backing.save_for_sources(cx)?;
    let (applied, mut after_state, approx_bytes) = match format {
        LiveFormat::AsciiDxf | LiveFormat::BinaryDxf => {
            let mut quiet = Diagnostics::new();
            let mut file = crate::drawing::report_quiet_stop(
                Dxf::read(
                    &before_bytes,
                    &mut Cx::new(cx.budget, &mut quiet, cx.cancel),
                ),
                cx,
            )?;
            let applied = file.apply_with_copies(changes, &copies(changes, copy_place), cx)?;
            let mut out = Vec::with_capacity(before_bytes.len() + 256);
            crate::drawing::report_quiet_stop(
                Dxf::write(
                    &file,
                    &mut out,
                    &mut Cx::new(cx.budget, &mut quiet, cx.cancel),
                ),
                cx,
            )?;
            let reopened = crate::drawing::report_quiet_stop(
                open_dxf(
                    &out,
                    threads,
                    &mut Cx::new(cx.budget, &mut quiet, cx.cancel),
                ),
                cx,
            )?;
            let approx = before_bytes.len().saturating_add(out.len()).max(4096);
            (applied, reopened, approx)
        }
        LiveFormat::Dwg => {
            let mut quiet = Diagnostics::new();
            let mut file = crate::drawing::report_quiet_stop(
                Dwg::read(
                    &before_bytes,
                    &mut Cx::new(cx.budget, &mut quiet, cx.cancel),
                ),
                cx,
            )?;
            let applied = file.apply_with_copies(changes, &copies(changes, copy_place), cx)?;
            let reopened = crate::drawing::report_quiet_stop(
                open_from_dwg_file(
                    file,
                    threads,
                    &mut Cx::new(cx.budget, &mut quiet, cx.cancel),
                ),
                cx,
            )?;
            let approx = before_bytes.len().saturating_mul(2).max(4096);
            (applied, reopened, approx)
        }
    };

    let next_rev: Revision = state.table.revision().next();
    let new_state_id = state.table.next_state_id();
    let next_state_id = new_state_id.saturating_add(1);
    after_state
        .table
        .set_version(next_rev, new_state_id, next_state_id);
    after_state.display.mark_all_dirty();
    let sym_len = after_state.symbols.len() as u32;
    after_state.dirty_symbols.extend(0..sym_len);

    let before_box = Box::new(state.clone());
    let after_box = Box::new(after_state.clone());
    *state = after_state;
    journal.push_entry(JournalEntry::Structural(Box::new(StructuralEntry {
        before_state: before_box,
        after_state: after_box,
        approx_bytes,
    })));
    Ok(applied)
}
