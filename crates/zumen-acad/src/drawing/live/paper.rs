//! 用紙（ペーパー空間）の追加・削除、拡張情報（`102`/`360`・厚さ・XDATA）を含む編集・削除、
//! および用紙・ブロック定義の属性つき `INSERT`+`ATTRIB` の純差分ステージング（#950）。

use std::collections::{BTreeMap, BTreeSet};

use zumen_base::{Cx, Diagnostic, Diagnostics, Key, Kind, Ref, codes};
use zumen_drawing::{
    Applied, Draft, Edit, Element, Hash, Inherit, LayerId, Length, ModelLength, ModelPoint,
    PaperLength, PaperPoint, Placed, Position, Seen, Shape, Sheet, SheetId, SheetItem, SpaceId,
};
use zumen_sdk::Error;

use super::super::apply::owned_xdictionary;
use super::super::single::{self, RestyleLineType};
use super::super::{
    BLOCK, FIT_DATA, Lifter, Out, PaperFrame, SHEET, TABLE_CONTENT, attached_with_seqend,
    extension_work, source,
};
use super::backing::{DwgBornRecord, DwgLiveBacking, DwgRecordPatch, DxfLiveBacking, DxfRecordOp};
use super::edit::{
    FastAttempt, StagedSymbolEdit, check_lift_values, collect_born_table_names,
    dwg_follower_origin, dxf_seed_from_values, record_dwg_diff, resolve_layer_name_for_edit,
    stage_dxf_record_op,
};
use super::open::{LiveState, same_entity};
use super::refs::{ModelRefDelta, ShellOp, shell_pointed, space_paper_owner};
use crate::db::{AcadDb, Object, Origin, Section, Value};

/// 用紙（ペーパー空間）に対する 1 件の可逆操作
#[derive(Clone)]
pub(super) enum SheetAction {
    /// 既存要素の差し替え（移動・スタイル変更・置き換え）
    Edit {
        sheet_idx: u32,
        elem_idx: u32,
        before: Box<Element<PaperPoint>>,
        after: Box<Element<PaperPoint>>,
    },
    /// 既存要素の削除（バッチ内の削除は `elem_idx` 降順に並べる）
    Remove {
        sheet_idx: u32,
        elem_id: String,
        elem_idx: u32,
        element: Box<Element<PaperPoint>>,
        order_pos: usize,
    },
    /// 新規要素の追加（`sheet.elements` 末尾へ追加）
    Add {
        sheet_idx: u32,
        elem_id: String,
        element: Box<Element<PaperPoint>>,
        order_pos: usize,
    },
}

impl SheetAction {
    pub(super) fn approx_bytes(&self) -> usize {
        match self {
            Self::Edit { .. } => 384,
            Self::Remove { elem_id, .. } | Self::Add { elem_id, .. } => 256 + elem_id.len(),
        }
    }
}

/// 1 段階分の用紙操作列を適用（`forward == true`）または逆順に巻き戻す（`forward == false`）
pub(super) fn apply_sheet_actions(
    sheets: &mut [Sheet],
    sheet_element_targets: &mut BTreeMap<String, (u32, u32)>,
    non_model_element_ids: &mut BTreeSet<String>,
    actions: &[SheetAction],
    forward: bool,
) {
    if forward {
        for action in actions {
            match action {
                SheetAction::Edit {
                    sheet_idx,
                    elem_idx,
                    after,
                    ..
                } => {
                    if let Some(sheet) = sheets.get_mut(*sheet_idx as usize)
                        && let Some(slot) = sheet.elements.get_mut(*elem_idx as usize)
                    {
                        *slot = (**after).clone();
                    }
                }
                SheetAction::Remove {
                    sheet_idx,
                    elem_id,
                    elem_idx,
                    order_pos,
                    ..
                } => {
                    let idx = *elem_idx as usize;
                    if let Some(sheet) = sheets.get_mut(*sheet_idx as usize) {
                        if idx < sheet.elements.len() {
                            sheet.elements.remove(idx);
                        }
                        if *order_pos < sheet.order.len() {
                            sheet.order.remove(*order_pos);
                        }
                        for item in &mut sheet.order {
                            if let SheetItem::Element(i) = item
                                && *i > idx
                            {
                                *i -= 1;
                            }
                        }
                    }
                    sheet_element_targets.remove(elem_id);
                    for (s, i) in sheet_element_targets.values_mut() {
                        if *s == *sheet_idx && *i > *elem_idx {
                            *i -= 1;
                        }
                    }
                    non_model_element_ids.remove(elem_id);
                }
                SheetAction::Add {
                    sheet_idx,
                    elem_id,
                    element,
                    order_pos,
                } => {
                    if let Some(sheet) = sheets.get_mut(*sheet_idx as usize) {
                        let new_idx = sheet.elements.len();
                        sheet.elements.push((**element).clone());
                        let pos = (*order_pos).min(sheet.order.len());
                        sheet.order.insert(pos, SheetItem::Element(new_idx));
                        if let Ok(e_u32) = u32::try_from(new_idx) {
                            sheet_element_targets.insert(elem_id.clone(), (*sheet_idx, e_u32));
                        }
                        non_model_element_ids.insert(elem_id.clone());
                    }
                }
            }
        }
    } else {
        for action in actions.iter().rev() {
            match action {
                SheetAction::Edit {
                    sheet_idx,
                    elem_idx,
                    before,
                    ..
                } => {
                    if let Some(sheet) = sheets.get_mut(*sheet_idx as usize)
                        && let Some(slot) = sheet.elements.get_mut(*elem_idx as usize)
                    {
                        *slot = (**before).clone();
                    }
                }
                SheetAction::Remove {
                    sheet_idx,
                    elem_id,
                    elem_idx,
                    element,
                    order_pos,
                } => {
                    let idx = *elem_idx as usize;
                    if let Some(sheet) = sheets.get_mut(*sheet_idx as usize) {
                        let insert_at = idx.min(sheet.elements.len());
                        sheet.elements.insert(insert_at, (**element).clone());
                        for item in &mut sheet.order {
                            if let SheetItem::Element(i) = item
                                && *i >= idx
                            {
                                *i += 1;
                            }
                        }
                        let pos = (*order_pos).min(sheet.order.len());
                        sheet.order.insert(pos, SheetItem::Element(idx));
                    }
                    for (s, i) in sheet_element_targets.values_mut() {
                        if *s == *sheet_idx && *i >= *elem_idx {
                            *i += 1;
                        }
                    }
                    sheet_element_targets.insert(elem_id.clone(), (*sheet_idx, *elem_idx));
                    non_model_element_ids.insert(elem_id.clone());
                }
                SheetAction::Add {
                    sheet_idx,
                    elem_id,
                    order_pos,
                    ..
                } => {
                    if let Some(sheet) = sheets.get_mut(*sheet_idx as usize) {
                        sheet.elements.pop();
                        if *order_pos < sheet.order.len() {
                            sheet.order.remove(*order_pos);
                        }
                    }
                    sheet_element_targets.remove(elem_id);
                    non_model_element_ids.remove(elem_id);
                }
            }
        }
    }
}

pub(super) type StagedSheetEdit = (
    u32,
    u32,
    Element<PaperPoint>,
    Element<PaperPoint>,
    Vec<Draft>,
);
pub(super) type StagedSheetAdd = (u32, String, Element<PaperPoint>, u64, Vec<Draft>);
pub(super) type FinalizedSheetPlan = (
    Vec<SheetAction>,
    Option<(Vec<Draft>, Vec<Draft>)>,
    Vec<(u32, Vec<u32>)>,
);
pub(super) type OwnedXdictEntry = (usize, u32, u64, Object);
pub(super) type LiftedElement<P> = (Element<P>, Vec<Draft>);
type EntityWithAttribs = (Vec<Value>, Vec<(usize, Vec<Value>)>);

/// ステージ中に集めた用紙の編集・削除・追加（削除は添字降順に並べて `order_pos` を確定する）
#[derive(Default)]
pub(super) struct StagedSheetPlan {
    pub(super) edits: Vec<StagedSheetEdit>,
    pub(super) removes: Vec<(u32, u32, String, Element<PaperPoint>)>,
    pub(super) adds: Vec<StagedSheetAdd>,
    pub(super) block_draft_edits: Vec<(Position, Vec<Draft>)>,
    pub(super) sheet_followers_added: Vec<(u32, Vec<u32>)>,
    /// 開いたときに変換の診断が出ていた図形（ハンドル）の、変えたあとの診断。除く図形は `None`
    pub(super) element_notes: BTreeMap<u64, Option<Vec<Diagnostic>>>,
}

impl StagedSheetPlan {
    pub(super) fn is_empty(&self) -> bool {
        self.edits.is_empty()
            && self.removes.is_empty()
            && self.adds.is_empty()
            && self.block_draft_edits.is_empty()
            && self.sheet_followers_added.is_empty()
    }

    /// 確定した [`SheetAction`] 列と、必要な場合のみ新しい `non_model_drafts` を組み立てる。
    /// ビューのない `SheetId(0)` が空になって用紙ごと消えるケースなど、構造経路が必要な場合は `None` を返す。
    pub(super) fn finalize(mut self, state: &LiveState) -> Option<FinalizedSheetPlan> {
        if self.is_empty() {
            return Some((Vec::new(), None, Vec::new()));
        }
        // `SheetId(0)` がビューなしで全要素削除され、追加もなければ用紙自体が消えるため構造経路へ任せる
        if !self.removes.is_empty() {
            let mut rem_count_by_sheet: BTreeMap<u32, usize> = BTreeMap::new();
            for &(s, ..) in &self.removes {
                *rem_count_by_sheet.entry(s).or_default() += 1;
            }
            let mut add_count_by_sheet: BTreeMap<u32, usize> = BTreeMap::new();
            for &(s, ..) in &self.adds {
                *add_count_by_sheet.entry(s).or_default() += 1;
            }
            for (s, rem_n) in &rem_count_by_sheet {
                let sheet = state.sheets.get(*s as usize)?;
                let add_n = add_count_by_sheet.get(s).copied().unwrap_or(0);
                if sheet.id == SHEET
                    && sheet.views.is_empty()
                    && sheet.elements.len().saturating_sub(*rem_n) + add_n == 0
                {
                    return None;
                }
            }
        }

        // 削除は `elem_idx` 降順で並べ、前の削除で後続の添字がずれないようにする
        self.removes
            .sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)));

        let mut actions =
            Vec::with_capacity(self.edits.len() + self.removes.len() + self.adds.len());
        let mut drafts_touched = !self.block_draft_edits.is_empty();
        let mut draft_edits: Vec<(Position, Vec<Draft>)> = Vec::new();
        for (pos, ds) in self.block_draft_edits {
            draft_edits.push((pos, ds));
        }

        for (sheet_idx, elem_idx, before, after, new_drafts) in self.edits {
            let sheet_id = state.sheets.get(sheet_idx as usize)?.id;
            let at = Position::Paper {
                sheet: sheet_id,
                index: elem_idx as usize,
            };
            if !new_drafts.is_empty() || state.non_model_drafts.iter().any(|d| d.at == at) {
                drafts_touched = true;
            }
            draft_edits.push((at, new_drafts));
            actions.push(SheetAction::Edit {
                sheet_idx,
                elem_idx,
                before: Box::new(before),
                after: Box::new(after),
            });
        }

        // 触れた用紙の `order` とハンドル一覧の作業コピーで `order_pos` を正確に求める
        type SheetWork = (Vec<SheetItem>, Vec<Option<u64>>, Vec<Option<u64>>);
        let mut work_orders: BTreeMap<u32, SheetWork> = BTreeMap::new();
        let init_sheet_work = |sheet: &Sheet| -> SheetWork {
            let elem_handles = sheet
                .elements
                .iter()
                .map(|e| match e.source.key() {
                    Some(Key::Handle(h)) => Some(h),
                    _ => None,
                })
                .collect();
            let view_handles = sheet
                .views
                .iter()
                .map(|v| match v.source.key() {
                    Some(Key::Handle(h)) => Some(h),
                    _ => None,
                })
                .collect();
            (sheet.order.clone(), elem_handles, view_handles)
        };

        let mut removed_positions: Vec<(SheetId, usize)> = Vec::new();
        for (sheet_idx, elem_idx, elem_id, element) in self.removes {
            let sheet = state.sheets.get(sheet_idx as usize)?;
            let sheet_id = sheet.id;
            let idx = elem_idx as usize;
            let (order, elem_handles, _) = work_orders
                .entry(sheet_idx)
                .or_insert_with(|| init_sheet_work(sheet));
            let order_pos = order
                .iter()
                .position(|item| *item == SheetItem::Element(idx))?;
            order.remove(order_pos);
            for item in order.iter_mut() {
                if let SheetItem::Element(i) = item
                    && *i > idx
                {
                    *i -= 1;
                }
            }
            if idx < elem_handles.len() {
                elem_handles.remove(idx);
            }
            if state
                .non_model_drafts
                .iter()
                .any(|d| matches!(d.at, Position::Paper { sheet, index } if sheet == sheet_id && index >= idx))
            {
                drafts_touched = true;
            }
            removed_positions.push((sheet_id, idx));
            actions.push(SheetAction::Remove {
                sheet_idx,
                elem_id,
                elem_idx,
                element: Box::new(element),
                order_pos,
            });
        }

        let mut added_drafts: Vec<(Position, Vec<Draft>)> = Vec::new();
        for (sheet_idx, elem_id, element, handle, new_drafts) in self.adds {
            let sheet = state.sheets.get(sheet_idx as usize)?;
            let sheet_id = sheet.id;
            let (order, elem_handles, view_handles) = work_orders
                .entry(sheet_idx)
                .or_insert_with(|| init_sheet_work(sheet));
            let new_idx = elem_handles.len();
            let order_pos = compute_sheet_add_order_pos(
                order,
                elem_handles,
                view_handles,
                state.sheet_sort_keys.get(&sheet_id),
                handle,
            );
            order.insert(order_pos, SheetItem::Element(new_idx));
            elem_handles.push(Some(handle));
            if !new_drafts.is_empty() {
                drafts_touched = true;
                added_drafts.push((
                    Position::Paper {
                        sheet: sheet_id,
                        index: new_idx,
                    },
                    new_drafts,
                ));
            }
            actions.push(SheetAction::Add {
                sheet_idx,
                elem_id,
                element: Box::new(element),
                order_pos,
            });
        }

        let drafts_change = if drafts_touched {
            let before = state.non_model_drafts.clone();
            let after = build_updated_non_model_drafts(
                state,
                &draft_edits,
                &removed_positions,
                &added_drafts,
            );
            (after != before).then_some((before, after))
        } else {
            None
        };

        Some((actions, drafts_change, self.sheet_followers_added))
    }
}

/// `drawing.rs::arrange` の安定ソート順に合わせて、新しい要素の挿入位置を返す
fn compute_sheet_add_order_pos(
    order: &[SheetItem],
    elem_handles: &[Option<u64>],
    view_handles: &[Option<u64>],
    sort_keys: Option<&(Ref, BTreeMap<u64, u64>)>,
    new_handle: u64,
) -> usize {
    let Some((_, sort)) = sort_keys else {
        return order.len();
    };
    if elem_handles.iter().any(Option::is_none) || view_handles.iter().any(Option::is_none) {
        return order.len();
    }
    let new_key = sort.get(&new_handle).copied().unwrap_or(new_handle);
    let mut insert_at = 0usize;
    for (pos, item) in order.iter().enumerate() {
        let h = match *item {
            SheetItem::Element(i) => elem_handles.get(i).copied().flatten(),
            SheetItem::View(i) => view_handles.get(i).copied().flatten(),
        };
        let Some(h) = h else {
            return order.len();
        };
        let k = sort.get(&h).copied().unwrap_or(h);
        if k <= new_key {
            insert_at = pos + 1;
        }
    }
    insert_at
}

/// `non_model_drafts` に対して編集・削除・追加を反映し、`framed` と同じ順序を保つ
fn build_updated_non_model_drafts(
    state: &LiveState,
    edits: &[(Position, Vec<Draft>)],
    removes: &[(SheetId, usize)],
    adds: &[(Position, Vec<Draft>)],
) -> Vec<Draft> {
    let mut drafts = state.non_model_drafts.clone();
    // 1. 既存位置の編集
    for (at, new_list) in edits {
        if let Some(first) = drafts.iter().position(|d| d.at == *at) {
            let end = drafts
                .get(first..)
                .unwrap_or(&[])
                .iter()
                .position(|d| d.at != *at)
                .map_or(drafts.len(), |n| first + n);
            let mut fixed = new_list.clone();
            for d in &mut fixed {
                d.at = *at;
            }
            drafts.splice(first..end, fixed);
        } else if !new_list.is_empty() {
            insert_non_model_drafts(state, &mut drafts, *at, new_list);
        }
    }
    // 2. 用紙要素の削除（添字降順で受け取る前提）
    for &(sheet_id, elem_idx) in removes {
        drafts.retain(|d| {
            d.at != Position::Paper {
                sheet: sheet_id,
                index: elem_idx,
            }
        });
        for d in &mut drafts {
            if let Position::Paper { sheet, index } = &mut d.at
                && *sheet == sheet_id
                && *index > elem_idx
            {
                *index -= 1;
            }
        }
    }
    // 3. 用紙要素の追加
    for (at, new_list) in adds {
        if !new_list.is_empty() {
            insert_non_model_drafts(state, &mut drafts, *at, new_list);
        }
    }
    drafts
}

/// 新規に拡張情報が生じた用紙・ブロック要素のひな形を、`BLOCKS` 走査順に合わせて挿入する
fn insert_non_model_drafts(
    state: &LiveState,
    drafts: &mut Vec<Draft>,
    at: Position,
    new_list: &[Draft],
) {
    let mut fixed: Vec<Draft> = new_list.to_vec();
    for d in &mut fixed {
        d.at = at;
    }
    let sheet0_in_entities = state
        .sheet_frames
        .get(&SHEET)
        .is_some_and(|f| !f.home.blocks);
    if sheet0_in_entities && matches!(at, Position::Paper { sheet, .. } if sheet == SHEET) {
        drafts.extend(fixed);
        return;
    }
    let rank_of = |pos: Position| -> (u8, usize, usize) {
        if sheet0_in_entities && matches!(pos, Position::Paper { sheet, .. } if sheet == SHEET) {
            return (0, 0, 0);
        }
        let mut block_ordinals_by_owner: BTreeMap<u64, usize> = BTreeMap::new();
        let mut block_ordinals_by_source: BTreeMap<Ref, usize> = BTreeMap::new();
        let mut ord = 0usize;
        for obj in state.shell_db.objects() {
            if obj.section == Section::Blocks && obj.kind == b"BLOCK" {
                if let Some(owner) = obj.owner() {
                    block_ordinals_by_owner.entry(owner).or_insert(ord);
                }
                block_ordinals_by_source.entry(source(obj)).or_insert(ord);
                ord += 1;
            }
        }
        match pos {
            Position::Paper { sheet, index } => {
                let b_ord = state
                    .sheet_frames
                    .get(&sheet)
                    .and_then(|f| f.home.owner)
                    .and_then(|h| block_ordinals_by_owner.get(&h).copied())
                    .unwrap_or(usize::MAX);
                (1, b_ord, index)
            }
            Position::Model { space, index } => {
                let b_ord = state
                    .symbols
                    .iter()
                    .find(|s| s.space.id == space)
                    .and_then(|s| block_ordinals_by_source.get(&s.source).copied())
                    .unwrap_or(usize::MAX);
                (1, b_ord, index)
            }
            _ => (2, usize::MAX, usize::MAX),
        }
    };
    let target_rank = rank_of(at);
    let insert_pos = drafts
        .iter()
        .position(|d| rank_of(d.at) > target_rank)
        .unwrap_or(drafts.len());
    drafts.splice(insert_pos..insert_pos, fixed);
}

/// 削除する図形が持つ拡張辞書と所有オブジェクト `(shell_pos, record_id, handle, Object)` を解決する。
/// 辿れない・外部から指されている・既に削除済みの場合は `Ok(None)` を返して構造経路へ任せる。
#[allow(clippy::too_many_arguments)]
pub(super) fn resolve_entity_owned_xdict(
    state: &LiveState,
    kind: &[u8],
    old_vals: &[Value],
    entity_rec: u32,
    entity_shell_pos: Option<usize>,
    entity_in_entities: bool,
    place: &Ref,
    staged_removed_shell: &BTreeSet<usize>,
    cx: &mut Cx<'_>,
) -> Result<Option<Vec<OwnedXdictEntry>>, Error> {
    if !old_vals.iter().any(|v| matches!(v.code, 102 | 360)) {
        return Ok(Some(Vec::new()));
    }
    let obj = Object {
        kind: kind.to_vec(),
        section: if entity_in_entities {
            Section::Entities
        } else {
            Section::Blocks
        },
        values: old_vals.to_vec(),
        origin: Origin::New,
    };
    let Some(owned) = owned_xdictionary(&state.shell_db, &obj, cx, place)? else {
        return Ok(None);
    };
    let mut skip_shell: BTreeSet<usize> = owned.keys().copied().collect();
    if let Some(pos) = entity_shell_pos {
        skip_shell.insert(pos);
    }
    let owned_handles: BTreeSet<u64> = owned.values().copied().collect();
    let mut skip_entity_records = BTreeSet::new();
    if entity_in_entities {
        skip_entity_records.insert(entity_rec);
    }
    if shell_pointed(&state.shell_db, &skip_shell, &owned_handles, cx, place)?
        || state
            .model_refs
            .any_other_entity_refs_handles(&owned_handles, &skip_entity_records)
    {
        return Ok(None);
    }
    let mut out = Vec::with_capacity(owned.len());
    for (pos, h) in owned {
        // 開いたときに変換の診断が出たオブジェクトを除くと、保持した診断が古くなる
        if staged_removed_shell.contains(&pos) || state.noted_elsewhere.contains_handle(h) {
            return Ok(None);
        }
        let Some(rec_id) = state.shell_record_ids.get(pos).copied().flatten() else {
            return Ok(None);
        };
        let Some(owned_obj) = state.shell_db.objects().get(pos).cloned() else {
            return Ok(None);
        };
        out.push((pos, rec_id, h, owned_obj));
    }
    Ok(Some(out))
}

/// `BLOCKS` セクション内の `INSERT`（`shell_pos`）に属する `ATTRIB` のレコード番号列を返す
pub(super) fn find_block_insert_followers(state: &LiveState, parent_rec: u32) -> Option<Vec<u32>> {
    let parent_shell_pos = *state.shell_pos_by_record.get(&parent_rec)?;
    let mut block_entries: Vec<(usize, &Object)> = Vec::new();
    let mut parent_local: Option<usize> = None;
    for (pos, obj) in state.shell_db.objects().iter().enumerate() {
        if obj.section != Section::Blocks {
            continue;
        }
        if pos == parent_shell_pos {
            parent_local = Some(block_entries.len());
        }
        block_entries.push((pos, obj));
    }
    let parent_local = parent_local?;
    let objs: Vec<&Object> = block_entries.iter().map(|(_, o)| *o).collect();
    let attached = attached_with_seqend(&objs);
    let Some(children) = attached.children.get(&parent_local) else {
        return Some(Vec::new());
    };
    let mut recs = Vec::with_capacity(children.len());
    for &c_local in children {
        let (c_pos, _) = *block_entries.get(c_local)?;
        let c_rec = state.shell_record_ids.get(c_pos).copied().flatten()?;
        recs.push(c_rec);
    }
    Some(recs)
}

/// 殻 DB の `Section::Blocks` から `ENDBLK` を持つブロックのレコードのハンドル集合を作る
pub(super) fn shell_block_ends(state: &LiveState) -> BTreeSet<u64> {
    state
        .shell_db
        .objects()
        .iter()
        .filter(|o| o.section == Section::Blocks && o.kind == b"ENDBLK")
        .filter_map(Object::owner)
        .collect()
}

/// 単独の要素（ブロック定義または用紙）を持ち上げる。一括変換と同じ `Lifter` と `state.shell_db` を使い、
/// 拡張情報ひな形（`dxf.entity`・`dxf.xdata`・`dxf.xrecord`）も合わせて返す。`notes` があれば、変換の診断を
/// 場所を落とさずにそこへ足す。なければ、診断の出る要素は構造経路に任せる
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_lift_non_model_element<P: zumen_drawing::transform::Point>(
    state: &LiveState,
    db: &AcadDb,
    section: Section,
    sheet: SheetId,
    mm: Option<f64>,
    origin_pt: [f64; 2],
    source_ref: Ref,
    origin: Origin,
    at: Position,
    was_shape: Option<&Shape<P>>,
    check_block_cycle: bool,
    kind: &[u8],
    values: Vec<Value>,
    followers: &[Object],
    point: impl Fn(f64, f64) -> P,
    length: impl Fn(f64) -> Length,
    notes: Option<&mut Vec<Diagnostic>>,
    cx: &mut Cx<'_>,
) -> Result<Option<LiftedElement<P>>, Error> {
    check_lift_values(&values, cx)?;
    for f in followers {
        check_lift_values(&f.values, cx)?;
    }
    if state.catalog.has_implicit || matches!(kind, b"POLYLINE" | b"VIEWPORT") {
        return Ok(None);
    }
    let empty_layouts = BTreeMap::new();
    let ver = state.single_tables.version.as_slice();
    let lifter = Lifter {
        layouts: &empty_layouts,
        sheet,
        charset: state.charset,
        fit_data: ver >= FIT_DATA,
        table_content: ver >= TABLE_CONTENT,
        version: (!ver.is_empty()).then(|| String::from_utf8_lossy(ver).into_owned()),
        mm,
        unit: state.unit,
        origin: origin_pt,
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

    let obj_origin = if matches!(origin, Origin::New)
        && matches!(state.backing, super::backing::LiveBacking::Dwg(_))
    {
        Origin::Dwg { offset: 0, end: 0 }
    } else {
        origin
    };
    let obj = Object {
        kind: kind.to_vec(),
        section,
        values,
        origin: obj_origin,
    };
    let follower_refs: Vec<&Object> = followers.iter().collect();
    // 診断を返すときは、開くときと同じく場所を落とさずに集める
    let mut diag = if notes.is_some() {
        Diagnostics::with_max_places(usize::MAX)
    } else {
        Diagnostics::new()
    };
    let (lifted_res, stopped) = {
        let mut local_cx = Cx::new(cx.budget, &mut diag, cx.cancel);
        let ext_work = extension_work(db, &obj, &mut local_cx);
        if ext_work.is_err() {
            (None, local_cx.check(Kind::Work, 0).err())
        } else {
            let lifted = lifter.element(
                db,
                &obj,
                source_ref,
                &follower_refs,
                point,
                length,
                &mut out,
                &mut local_cx,
            );
            if let Err(stop) = local_cx.check(Kind::Work, 0) {
                (None, Some(stop))
            } else if let Ok(el) = lifted {
                lifter.extend(db, &obj, at, &mut out, &mut local_cx);
                (Some(el), local_cx.check(Kind::Work, 0).err())
            } else {
                (None, None)
            }
        }
    };
    if let Some(stop) = stopped {
        cx.report(stop.to_diagnostic());
        return Err(Error::Stopped(stop));
    }
    let Some(el) = lifted_res else {
        return Ok(None);
    };
    if (notes.is_none() && !diag.is_empty())
        || out.layers.len() != init_layer_len
        || out.line_types.len() != init_lt_len
    {
        return Ok(None);
    }
    if check_block_cycle && let Shape::Symbol(now_sym) = &el.shape {
        let same_key = matches!(was_shape, Some(Shape::Symbol(prev)) if prev.key == now_sym.key);
        if !same_key && now_sym.key.namespace == BLOCK {
            return Ok(None);
        }
    }
    if let Some(notes) = notes {
        notes.extend(diag.into_vec());
    }
    Ok(Some((el, out.extensions)))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn stage_lift_block_element(
    state: &LiveState,
    space: SpaceId,
    elem_idx: usize,
    source_ref: Ref,
    origin: Origin,
    was_shape: &Shape<ModelPoint>,
    kind: &[u8],
    values: Vec<Value>,
    followers: &[Object],
    notes: Option<&mut Vec<Diagnostic>>,
    cx: &mut Cx<'_>,
) -> Result<Option<LiftedElement<ModelPoint>>, Error> {
    stage_lift_non_model_element(
        state,
        &state.shell_db,
        Section::Blocks,
        SHEET,
        state.unit.millimeters(),
        [0.0, 0.0],
        source_ref,
        origin,
        Position::Model {
            space,
            index: elem_idx,
        },
        Some(was_shape),
        true,
        kind,
        values,
        followers,
        |x, y| ModelPoint { space, x, y },
        |value| Length::Model(ModelLength { space, value }),
        notes,
        cx,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn stage_lift_sheet_element(
    state: &LiveState,
    section: Section,
    sheet: SheetId,
    elem_idx: usize,
    frame: PaperFrame,
    source_ref: Ref,
    origin: Origin,
    was_shape: Option<&Shape<PaperPoint>>,
    kind: &[u8],
    values: Vec<Value>,
    followers: &[Object],
    notes: Option<&mut Vec<Diagnostic>>,
    cx: &mut Cx<'_>,
) -> Result<Option<LiftedElement<PaperPoint>>, Error> {
    stage_lift_sheet_element_in(
        state,
        &state.shell_db,
        section,
        sheet,
        elem_idx,
        frame,
        source_ref,
        origin,
        was_shape,
        kind,
        values,
        followers,
        notes,
        cx,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn stage_lift_sheet_element_in(
    state: &LiveState,
    db: &AcadDb,
    section: Section,
    sheet: SheetId,
    elem_idx: usize,
    frame: PaperFrame,
    source_ref: Ref,
    origin: Origin,
    was_shape: Option<&Shape<PaperPoint>>,
    kind: &[u8],
    values: Vec<Value>,
    followers: &[Object],
    notes: Option<&mut Vec<Diagnostic>>,
    cx: &mut Cx<'_>,
) -> Result<Option<LiftedElement<PaperPoint>>, Error> {
    let PaperFrame {
        origin: [ox, oy],
        mm,
        ..
    } = frame;
    stage_lift_non_model_element(
        state,
        db,
        section,
        sheet,
        Some(mm),
        [ox, oy],
        source_ref,
        origin,
        Position::Paper {
            sheet,
            index: elem_idx,
        },
        was_shape,
        false,
        kind,
        values,
        followers,
        |x, y| PaperPoint {
            sheet,
            x: (x - ox) * mm,
            y: (y - oy) * mm,
        },
        |value| Length::Paper(PaperLength(value * mm)),
        notes,
        cx,
    )
}

/// 図形の出所のハンドル（なければ 0）と、開いたときにその図形の診断が出ていれば、持ち上げ直した診断を受ける
/// 空の列
pub(super) fn element_notes_of(state: &LiveState, source: &Ref) -> (u64, Option<Vec<Diagnostic>>) {
    let handle = match source.key() {
        Some(Key::Handle(handle)) => handle,
        _ => 0,
    };
    let relifted = state
        .lift_notes
        .of_element(handle, source)
        .map(|_| Vec::new());
    (handle, relifted)
}

/// 診断の出ていた図形を持ち上げ直した診断を、その図形の新しい診断として積む。`relifted` が `None` の図形
/// （診断の出ていなかった図形）は何もしない。場所がその図形の出所でない診断があれば偽を返し、構造経路に任せる
pub(super) fn stage_element_notes(
    staged: &mut BTreeMap<u64, Option<Vec<Diagnostic>>>,
    handle: u64,
    own: &Ref,
    relifted: Option<Vec<Diagnostic>>,
) -> bool {
    let Some(after) = relifted else {
        return true;
    };
    if after
        .iter()
        .flat_map(Diagnostic::places)
        .any(|place| !same_entity(own, place))
    {
        return false;
    }
    staged.insert(handle, (!after.is_empty()).then_some(after));
    true
}

/// 用紙・ブロック要素の共通スタイル変更の新しい値
pub(super) fn restyle_values(
    state: &LiveState,
    style: &zumen_drawing::Restyle,
    layer: LayerId,
    was_style: &zumen_drawing::Style,
    kind_vec: &[u8],
    old_vals: &[Value],
) -> Option<Vec<Value>> {
    let cur_layer = resolve_layer_name_for_edit(&state.catalog, layer)?;
    let cur_lt = match was_style.line_type {
        Inherit::Own(lt_id) => state
            .catalog
            .slot_of_line_type_id(lt_id)
            .and_then(|s| state.catalog.line_type_name(s)),
        _ => None,
    };
    let new_layer = match style.layer {
        None => None,
        Some(lid) => Some(resolve_layer_name_for_edit(&state.catalog, lid)?),
    };
    let new_lt = match style.line_type {
        None => None,
        Some(Inherit::Layer) => Some(RestyleLineType::Layer),
        Some(Inherit::Block) => Some(RestyleLineType::Block),
        Some(Inherit::Own(lt_id)) => {
            let slot = state.catalog.slot_of_line_type_id(lt_id)?;
            let name = state.catalog.line_type_name(slot)?;
            Some(RestyleLineType::Named(name))
        }
    };
    single::restyle_model(
        &state.single_tables,
        kind_vec,
        old_vals,
        cur_layer,
        cur_lt,
        new_layer,
        new_lt,
        style.color,
        style.line_type_scale,
        style.line_weight,
    )
}

pub(super) type SeenBlockElement = (u32, u32, SpaceId, u64, Element<ModelPoint>);
pub(super) type SeenSheetElement = (u32, u32, SheetId, PaperFrame, u64, Element<PaperPoint>);

/// ブロック定義の要素を指す変更の対象を確かめる
pub(super) fn check_block_element_seen(
    state: &LiveState,
    target: &Seen,
    edit: &Edit,
    single_edit: bool,
    cx: &mut Cx<'_>,
) -> Result<Result<SeenBlockElement, FastAttempt>, Error> {
    if state.catalog.has_implicit {
        return Ok(Err(FastAttempt::Fallback));
    }
    let Some(&(def_idx, elem_idx)) = state.block_element_targets.get(&target.id) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(sym) = state.symbols.get(def_idx as usize) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(was) = sym.space.elements.get(elem_idx as usize) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let work_before_hash = cx.budget.used(Kind::Work);
    let cur_hash = Hash::element_checked(was, cx).map_err(|stop| {
        cx.report(stop.to_diagnostic().at(was.source.clone()));
        Error::Stopped(stop)
    })?;
    if cur_hash != target.hash {
        if single_edit {
            cx.report(Diagnostic::new(codes::CHANGE_ELEMENT_STALE).with("id", target.id.as_str()));
            return Err(Error::Rejected);
        }
        return Ok(Err(FastAttempt::Fallback));
    }
    // 開いたときの診断がこの図形自身だけを指すなら、持ち上げ直した診断と差し替える（[`stage_element_notes`]）
    if state.shared_sources.contains(&was.source) || state.noted_elsewhere.contains(&was.source) {
        return Ok(Err(FastAttempt::Fallback));
    }
    if matches!(edit, Edit::Transform { .. } | Edit::Replace { .. })
        && matches!(was.shape, Shape::Dimension(_) | Shape::Table(_))
    {
        return Ok(Err(FastAttempt::Fallback));
    }
    let Some(Key::Handle(handle)) = was.source.key() else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if handle == 0 {
        return Ok(Err(FastAttempt::Fallback));
    }
    let copied_bytes = cx
        .budget
        .used(Kind::Work)
        .saturating_sub(work_before_hash)
        .saturating_mul(1024)
        .saturating_add(512);
    cx.check(Kind::DecodedBytes, copied_bytes).map_err(|stop| {
        cx.report(stop.to_diagnostic().at(was.source.clone()));
        Error::Stopped(stop)
    })?;
    Ok(Ok((def_idx, elem_idx, sym.space.id, handle, was.clone())))
}

/// 用紙の寸法・表を指す変更の対象を確かめる
pub(super) fn check_sheet_element_seen_for_parts(
    state: &LiveState,
    target: &Seen,
    single_edit: bool,
    cx: &mut Cx<'_>,
) -> Result<Result<SeenSheetElement, FastAttempt>, Error> {
    check_sheet_element_seen_inner(state, target, None, single_edit, cx)
}

/// 用紙の要素を指す変更の対象を確かめる
pub(super) fn check_sheet_element_seen(
    state: &LiveState,
    target: &Seen,
    edit: &Edit,
    single_edit: bool,
    cx: &mut Cx<'_>,
) -> Result<Result<SeenSheetElement, FastAttempt>, Error> {
    check_sheet_element_seen_inner(state, target, Some(edit), single_edit, cx)
}

fn check_sheet_element_seen_inner(
    state: &LiveState,
    target: &Seen,
    edit: Option<&Edit>,
    single_edit: bool,
    cx: &mut Cx<'_>,
) -> Result<Result<SeenSheetElement, FastAttempt>, Error> {
    if state.catalog.has_implicit {
        return Ok(Err(FastAttempt::Fallback));
    }
    let Some(&(sheet_idx, elem_idx)) = state.sheet_element_targets.get(&target.id) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(sheet) = state.sheets.get(sheet_idx as usize) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(was) = sheet.elements.get(elem_idx as usize) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let work_before_hash = cx.budget.used(Kind::Work);
    let cur_hash = Hash::element_checked(was, cx).map_err(|stop| {
        cx.report(stop.to_diagnostic().at(was.source.clone()));
        Error::Stopped(stop)
    })?;
    if cur_hash != target.hash {
        if single_edit {
            cx.report(Diagnostic::new(codes::CHANGE_ELEMENT_STALE).with("id", target.id.as_str()));
            return Err(Error::Rejected);
        }
        return Ok(Err(FastAttempt::Fallback));
    }
    // 寸法・表の部品を作り直す経路（`edit` が `None`）は、診断を差し替えないので、診断の出た図形を任せる
    let noted = if edit.is_some() {
        state.noted_elsewhere.contains(&was.source)
    } else {
        state.noted(&was.source)
    };
    if state.shared_sources.contains(&was.source) || noted {
        return Ok(Err(FastAttempt::Fallback));
    }
    if let Some(edit) = edit
        && matches!(edit, Edit::Transform { .. } | Edit::Replace { .. })
        && matches!(was.shape, Shape::Dimension(_) | Shape::Table(_))
    {
        return Ok(Err(FastAttempt::Fallback));
    }
    let Some(Key::Handle(handle)) = was.source.key() else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if handle == 0 {
        return Ok(Err(FastAttempt::Fallback));
    }
    let Some(&frame) = state.sheet_frames.get(&sheet.id) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let copied_bytes = cx
        .budget
        .used(Kind::Work)
        .saturating_sub(work_before_hash)
        .saturating_mul(1024)
        .saturating_add(512);
    cx.check(Kind::DecodedBytes, copied_bytes).map_err(|stop| {
        cx.report(stop.to_diagnostic().at(was.source.clone()));
        Error::Stopped(stop)
    })?;
    Ok(Ok((
        sheet_idx,
        elem_idx,
        sheet.id,
        frame,
        handle,
        was.clone(),
    )))
}

/// ブロック定義の 1 要素（と続く `ATTRIB` 列）の変更後の値 `(主, 変更された ATTRIB の (添字, 値))`
fn compute_block_element_values(
    state: &LiveState,
    edit: &Edit,
    was: &Element<ModelPoint>,
    kind_vec: &[u8],
    old_vals: &[Value],
    attribs: &[&[Value]],
) -> Option<EntityWithAttribs> {
    if kind_vec != b"INSERT" && single::is_followed(kind_vec, old_vals) {
        return None;
    }
    match edit {
        Edit::Transform { transform, .. } => {
            if let Shape::Symbol(sym) = &was.shape
                && attribs.len() != sym.attributes.len()
            {
                return None;
            }
            let (new_vals, moved_atts) =
                single::move_model(was, kind_vec, old_vals, attribs, transform, state.charset)?;
            if moved_atts.len() != attribs.len() {
                return None;
            }
            Some((new_vals, moved_atts.into_iter().enumerate().collect()))
        }
        Edit::Restyle { style, .. } => {
            let new_vals = restyle_values(state, style, was.layer, &was.style, kind_vec, old_vals)?;
            Some((new_vals, Vec::new()))
        }
        Edit::Replace { element, .. } => {
            let Placed::Model(now_el) = element.as_ref() else {
                return None;
            };
            if now_el.shape != was.shape && single::moving_xdata(old_vals).is_some() {
                return None;
            }
            if let Shape::Symbol(sym) = &was.shape
                && attribs.len() != sym.attributes.len()
            {
                return None;
            }
            single::replace_model_with_attribs(
                was,
                now_el,
                kind_vec,
                old_vals,
                attribs,
                attribs.len(),
                state.charset,
            )
        }
        _ => None,
    }
}

/// 用紙の 1 要素（と続く `ATTRIB` 列）の変更後の値 `(主, 変更された ATTRIB の (添字, 値))`
fn compute_sheet_element_values(
    state: &LiveState,
    edit: &Edit,
    was: &Element<PaperPoint>,
    frame: PaperFrame,
    kind_vec: &[u8],
    old_vals: &[Value],
    attribs: &[&[Value]],
) -> Option<EntityWithAttribs> {
    if kind_vec != b"INSERT" && single::is_followed(kind_vec, old_vals) {
        return None;
    }
    match edit {
        Edit::Transform { transform, .. } => {
            if let Shape::Symbol(sym) = &was.shape
                && attribs.len() != sym.attributes.len()
            {
                return None;
            }
            let (new_vals, moved_atts) = single::move_paper_with_attribs(
                was,
                kind_vec,
                old_vals,
                attribs,
                transform,
                frame,
                state.charset,
            )?;
            if moved_atts.len() != attribs.len() {
                return None;
            }
            Some((new_vals, moved_atts.into_iter().enumerate().collect()))
        }
        Edit::Restyle { style, .. } => {
            let new_vals = restyle_values(state, style, was.layer, &was.style, kind_vec, old_vals)?;
            Some((new_vals, Vec::new()))
        }
        Edit::Replace { element, .. } => {
            let Placed::Paper(now_el) = element.as_ref() else {
                return None;
            };
            if now_el.shape != was.shape && single::moving_xdata(old_vals).is_some() {
                return None;
            }
            if let Shape::Symbol(sym) = &was.shape
                && attribs.len() != sym.attributes.len()
            {
                return None;
            }
            single::replace_paper_with_attribs(
                was,
                now_el,
                kind_vec,
                old_vals,
                attribs,
                attribs.len(),
                frame,
                state.charset,
            )
        }
        _ => None,
    }
}

pub(super) fn dxf_record_of_source(dxf: &DxfLiveBacking, src: &Ref) -> Option<u32> {
    if let Some(rec) = src.record() {
        return u32::try_from(rec).ok();
    }
    if let Some(Key::Handle(h)) = src.key() {
        return dxf.born_by_handle.get(&h).copied();
    }
    None
}

pub(super) fn dwg_record_of_source(dwg: &DwgLiveBacking, handle: u64) -> Option<u32> {
    if let Some(rec) = dwg.single.record_of_handle(handle) {
        let rec_u32 = u32::try_from(rec).ok()?;
        if !dwg.gone.contains(&rec_u32) {
            return Some(rec_u32);
        }
    }
    dwg.born
        .iter()
        .find_map(|(&rec, b)| (b.handle == handle && !dwg.gone.contains(&rec)).then_some(rec))
}

fn check_attrib_sources_clean(state: &LiveState, attribs: &[Object]) -> bool {
    attribs.iter().all(|o| !state.noted(&source(o)))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn stage_block_element_dxf(
    state: &LiveState,
    dxf: &DxfLiveBacking,
    edit: &Edit,
    target: &Seen,
    single_edit: bool,
    record_ops: &mut Vec<DxfRecordOp>,
    symbol_edits: &mut Vec<StagedSymbolEdit>,
    sheet_plan: &mut StagedSheetPlan,
    cx: &mut Cx<'_>,
) -> Result<Result<Applied, FastAttempt>, Error> {
    let (def_idx, elem_idx, space, _, was) =
        match check_block_element_seen(state, target, edit, single_edit, cx)? {
            Ok(found) => found,
            Err(fb) => return Ok(Err(fb)),
        };
    let Some(rec_u32) = dxf_record_of_source(dxf, &was.source) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some((kind_vec, old_vals)) = dxf.decode_current(rec_u32, b"LINE") else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let f_recs = if kind_vec == b"INSERT" {
        let Some(list) = find_block_insert_followers(state, rec_u32) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        list
    } else {
        Vec::new()
    };
    let mut att_decoded: Vec<(u32, Vec<Value>)> = Vec::with_capacity(f_recs.len());
    for &f_rec in &f_recs {
        let Some((fk, fv)) = dxf.decode_current(f_rec, b"ATTRIB") else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if fk != b"ATTRIB" {
            return Ok(Err(FastAttempt::Fallback));
        }
        att_decoded.push((f_rec, fv));
    }
    let att_slices: Vec<&[Value]> = att_decoded.iter().map(|(_, v)| v.as_slice()).collect();
    let Some((new_vals, changed_atts)) =
        compute_block_element_values(state, edit, &was, &kind_vec, &old_vals, &att_slices)
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(main_op) = stage_dxf_record_op(dxf, rec_u32, &old_vals, new_vals.clone()) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let mut changed_map: BTreeMap<usize, Vec<Value>> = changed_atts.into_iter().collect();
    let mut staged_att_ops = Vec::with_capacity(changed_map.len());
    let mut follower_objs = Vec::with_capacity(att_decoded.len());
    for (idx, (f_rec, old_fv)) in att_decoded.into_iter().enumerate() {
        let final_fv = if let Some(new_fv) = changed_map.remove(&idx) {
            let Some(f_op) = stage_dxf_record_op(dxf, f_rec, &old_fv, new_fv.clone()) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            staged_att_ops.push(f_op);
            new_fv
        } else {
            old_fv
        };
        follower_objs.push(Object {
            kind: b"ATTRIB".to_vec(),
            section: Section::Blocks,
            values: final_fv,
            origin: Origin::Dxf {
                record: f_rec as usize,
            },
        });
    }
    if !check_attrib_sources_clean(state, &follower_objs) {
        return Ok(Err(FastAttempt::Fallback));
    }
    let origin = Origin::Dxf {
        record: rec_u32 as usize,
    };
    let (handle, mut relifted) = element_notes_of(state, &was.source);
    let Some((after_el, new_drafts)) = stage_lift_block_element(
        state,
        space,
        elem_idx as usize,
        was.source.clone(),
        origin,
        &was.shape,
        &kind_vec,
        new_vals,
        &follower_objs,
        relifted.as_mut(),
        cx,
    )?
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if !stage_element_notes(&mut sheet_plan.element_notes, handle, &was.source, relifted) {
        return Ok(Err(FastAttempt::Fallback));
    }
    let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
        cx.report(stop.to_diagnostic().at(after_el.source.clone()));
        Error::Stopped(stop)
    })?;
    record_ops.push(main_op);
    record_ops.extend(staged_att_ops);
    let at = Position::Model {
        space,
        index: elem_idx as usize,
    };
    if !new_drafts.is_empty() || state.non_model_drafts.iter().any(|d| d.at == at) {
        sheet_plan.block_draft_edits.push((at, new_drafts));
    }
    symbol_edits.push((def_idx, elem_idx, was, after_el));
    Ok(Ok(Applied {
        id: Some(target.id.clone()),
        hash: Some(hash),
    }))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn stage_block_element_dwg(
    state: &LiveState,
    dwg: &DwgLiveBacking,
    edit: &Edit,
    target: &Seen,
    single_edit: bool,
    step_updated: &mut Vec<crate::dwg::single::UpdatedDwgRecord>,
    patched_diffs: &mut Vec<(u32, Option<DwgRecordPatch>, DwgRecordPatch)>,
    born_diffs: &mut Vec<(u32, Option<DwgBornRecord>, DwgBornRecord)>,
    symbol_edits: &mut Vec<StagedSymbolEdit>,
    sheet_plan: &mut StagedSheetPlan,
    cx: &mut Cx<'_>,
) -> Result<Result<Applied, FastAttempt>, Error> {
    let (def_idx, elem_idx, space, handle, was) =
        match check_block_element_seen(state, target, edit, single_edit, cx)? {
            Ok(found) => found,
            Err(fb) => return Ok(Err(fb)),
        };
    let Some(rec_u32) = dwg.live_record_of_handle(handle) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some((kind_vec, sec, cur_enc, old_vals)) = dwg.current_record_data(rec_u32, cx)? else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if sec != Section::Blocks {
        return Ok(Err(FastAttempt::Fallback));
    }
    let f_recs = if kind_vec == b"INSERT" {
        let Some(list) = find_block_insert_followers(state, rec_u32) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        list
    } else {
        Vec::new()
    };
    let mut att_decoded = Vec::with_capacity(f_recs.len());
    for &f_rec in &f_recs {
        let Some((fk, fs, fe, fv)) = dwg.current_record_data(f_rec, cx)? else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if fk != b"ATTRIB" {
            return Ok(Err(FastAttempt::Fallback));
        }
        let Some(fh) = crate::db::handle_of_values(b"ATTRIB", &fv) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        att_decoded.push((f_rec, fh, fs, fe, fv));
    }
    let att_slices: Vec<&[Value]> = att_decoded
        .iter()
        .map(|(_, _, _, _, v)| v.as_slice())
        .collect();
    let Some((new_vals_raw, changed_atts_raw)) =
        compute_block_element_values(state, edit, &was, &kind_vec, &old_vals, &att_slices)
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(new_enc) = dwg.single.encode_record_edit(
        &cur_enc,
        Section::Blocks,
        &kind_vec,
        &old_vals,
        &new_vals_raw,
    ) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some((_, _, settled_vals)) = dwg.single.decode_encoded_with_cx(handle, &new_enc, cx)?
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let mut changed_map: BTreeMap<usize, Vec<Value>> = changed_atts_raw.into_iter().collect();
    let mut staged_att_updates = Vec::new();
    let mut follower_objs = Vec::with_capacity(att_decoded.len());
    for (idx, (f_rec, fh, fs, fe, old_fv)) in att_decoded.into_iter().enumerate() {
        let final_fv = if let Some(new_fv_raw) = changed_map.remove(&idx) {
            let Some(f_new_enc) =
                dwg.single
                    .encode_record_edit(&fe, fs.clone(), b"ATTRIB", &old_fv, &new_fv_raw)
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let Some((_, _, f_settled)) = dwg.single.decode_encoded_with_cx(fh, &f_new_enc, cx)?
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            staged_att_updates.push((
                f_rec,
                fh,
                fs,
                old_fv,
                new_fv_raw,
                f_settled.clone(),
                f_new_enc,
            ));
            f_settled
        } else {
            old_fv
        };
        follower_objs.push(Object {
            kind: b"ATTRIB".to_vec(),
            section: Section::Blocks,
            values: final_fv,
            origin: dwg_follower_origin(dwg, f_rec),
        });
    }
    if !check_attrib_sources_clean(state, &follower_objs) {
        return Ok(Err(FastAttempt::Fallback));
    }
    let origin = match was.source.bytes() {
        Some(r) => Origin::Dwg {
            offset: r.start as usize,
            end: r.end as usize,
        },
        None => Origin::New,
    };
    let (_, mut relifted) = element_notes_of(state, &was.source);
    let Some((after_el, new_drafts)) = stage_lift_block_element(
        state,
        space,
        elem_idx as usize,
        was.source.clone(),
        origin,
        &was.shape,
        &kind_vec,
        settled_vals.clone(),
        &follower_objs,
        relifted.as_mut(),
        cx,
    )?
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if !stage_element_notes(&mut sheet_plan.element_notes, handle, &was.source, relifted) {
        return Ok(Err(FastAttempt::Fallback));
    }
    let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
        cx.report(stop.to_diagnostic().at(after_el.source.clone()));
        Error::Stopped(stop)
    })?;
    step_updated.push((
        handle,
        Section::Blocks,
        kind_vec.clone(),
        old_vals,
        new_vals_raw,
    ));
    record_dwg_diff(
        dwg,
        rec_u32,
        handle,
        &kind_vec,
        Section::Blocks,
        settled_vals,
        new_enc,
        patched_diffs,
        born_diffs,
    );
    for (f_rec, fh, fs, old_fv, new_fv_raw, f_settled, f_new_enc) in staged_att_updates {
        step_updated.push((fh, fs.clone(), b"ATTRIB".to_vec(), old_fv, new_fv_raw));
        record_dwg_diff(
            dwg,
            f_rec,
            fh,
            b"ATTRIB",
            fs,
            f_settled,
            f_new_enc,
            patched_diffs,
            born_diffs,
        );
    }
    let at = Position::Model {
        space,
        index: elem_idx as usize,
    };
    if !new_drafts.is_empty() || state.non_model_drafts.iter().any(|d| d.at == at) {
        sheet_plan.block_draft_edits.push((at, new_drafts));
    }
    symbol_edits.push((def_idx, elem_idx, was, after_el));
    Ok(Ok(Applied {
        id: Some(target.id.clone()),
        hash: Some(hash),
    }))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn stage_sheet_element_dxf(
    state: &LiveState,
    dxf: &DxfLiveBacking,
    edit: &Edit,
    target: &Seen,
    single_edit: bool,
    record_ops: &mut Vec<DxfRecordOp>,
    sheet_plan: &mut StagedSheetPlan,
    model_ref_delta: &mut ModelRefDelta,
    cx: &mut Cx<'_>,
) -> Result<Result<Applied, FastAttempt>, Error> {
    let (sheet_idx, elem_idx, sheet, frame, _, was) =
        match check_sheet_element_seen(state, target, edit, single_edit, cx)? {
            Ok(found) => found,
            Err(fb) => return Ok(Err(fb)),
        };
    let Some(rec_u32) = dxf_record_of_source(dxf, &was.source) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some((kind_vec, old_vals)) = dxf.decode_current(rec_u32, b"LINE") else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let section = if frame.home.blocks {
        Section::Blocks
    } else {
        Section::Entities
    };
    let f_recs = if kind_vec == b"INSERT" {
        if frame.home.blocks {
            let Some(list) = find_block_insert_followers(state, rec_u32) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            list
        } else {
            state
                .sheet_insert_followers
                .get(&rec_u32)
                .cloned()
                .unwrap_or_default()
        }
    } else {
        Vec::new()
    };
    let mut att_decoded: Vec<(u32, Vec<Value>)> = Vec::with_capacity(f_recs.len());
    for &f_rec in &f_recs {
        let Some((fk, fv)) = dxf.decode_current(f_rec, b"ATTRIB") else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if fk != b"ATTRIB" {
            return Ok(Err(FastAttempt::Fallback));
        }
        att_decoded.push((f_rec, fv));
    }
    let att_slices: Vec<&[Value]> = att_decoded.iter().map(|(_, v)| v.as_slice()).collect();
    let Some((new_vals, changed_atts)) =
        compute_sheet_element_values(state, edit, &was, frame, &kind_vec, &old_vals, &att_slices)
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(main_op) = stage_dxf_record_op(dxf, rec_u32, &old_vals, new_vals.clone()) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let mut changed_map: BTreeMap<usize, Vec<Value>> = changed_atts.into_iter().collect();
    let mut staged_att_ops = Vec::with_capacity(changed_map.len());
    let mut staged_att_refs: Vec<(u32, Vec<Value>, Vec<Value>)> = Vec::new();
    let mut follower_objs = Vec::with_capacity(att_decoded.len());
    for (idx, (f_rec, old_fv)) in att_decoded.into_iter().enumerate() {
        let final_fv = if let Some(new_fv) = changed_map.remove(&idx) {
            let Some(f_op) = stage_dxf_record_op(dxf, f_rec, &old_fv, new_fv.clone()) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            staged_att_ops.push(f_op);
            if !frame.home.blocks {
                staged_att_refs.push((f_rec, old_fv, new_fv.clone()));
            }
            new_fv
        } else {
            old_fv
        };
        follower_objs.push(Object {
            kind: b"ATTRIB".to_vec(),
            section: section.clone(),
            values: final_fv,
            origin: Origin::Dxf {
                record: f_rec as usize,
            },
        });
    }
    if !check_attrib_sources_clean(state, &follower_objs) {
        return Ok(Err(FastAttempt::Fallback));
    }
    let origin = Origin::Dxf {
        record: rec_u32 as usize,
    };
    let (handle, mut relifted) = element_notes_of(state, &was.source);
    let Some((after_el, new_drafts)) = stage_lift_sheet_element(
        state,
        section,
        sheet,
        elem_idx as usize,
        frame,
        was.source.clone(),
        origin,
        Some(&was.shape),
        &kind_vec,
        new_vals.clone(),
        &follower_objs,
        relifted.as_mut(),
        cx,
    )?
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if !stage_element_notes(&mut sheet_plan.element_notes, handle, &was.source, relifted) {
        return Ok(Err(FastAttempt::Fallback));
    }
    let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
        cx.report(stop.to_diagnostic().at(after_el.source.clone()));
        Error::Stopped(stop)
    })?;
    record_ops.push(main_op);
    record_ops.extend(staged_att_ops);
    if !frame.home.blocks {
        let model_owner = state.single_tables.model_owner;
        let paper_owner = space_paper_owner(state);
        model_ref_delta.push_non_plain_object(
            rec_u32,
            &kind_vec,
            &old_vals,
            state.charset,
            model_owner,
            paper_owner,
            state.duplicate_handles_global,
            -1,
        );
        model_ref_delta.push_non_plain_object(
            rec_u32,
            &kind_vec,
            &new_vals,
            state.charset,
            model_owner,
            paper_owner,
            state.duplicate_handles_global,
            1,
        );
        for (f_rec, old_fv, new_fv) in staged_att_refs {
            model_ref_delta.push_non_plain_object(
                f_rec,
                b"ATTRIB",
                &old_fv,
                state.charset,
                model_owner,
                paper_owner,
                state.duplicate_handles_global,
                -1,
            );
            model_ref_delta.push_non_plain_object(
                f_rec,
                b"ATTRIB",
                &new_fv,
                state.charset,
                model_owner,
                paper_owner,
                state.duplicate_handles_global,
                1,
            );
        }
    }
    sheet_plan
        .edits
        .push((sheet_idx, elem_idx, was, after_el, new_drafts));
    Ok(Ok(Applied {
        id: Some(target.id.clone()),
        hash: Some(hash),
    }))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn stage_sheet_element_dwg(
    state: &LiveState,
    dwg: &DwgLiveBacking,
    edit: &Edit,
    target: &Seen,
    single_edit: bool,
    step_updated: &mut Vec<crate::dwg::single::UpdatedDwgRecord>,
    patched_diffs: &mut Vec<(u32, Option<DwgRecordPatch>, DwgRecordPatch)>,
    born_diffs: &mut Vec<(u32, Option<DwgBornRecord>, DwgBornRecord)>,
    sheet_plan: &mut StagedSheetPlan,
    model_ref_delta: &mut ModelRefDelta,
    cx: &mut Cx<'_>,
) -> Result<Result<Applied, FastAttempt>, Error> {
    let (sheet_idx, elem_idx, sheet, frame, handle, was) =
        match check_sheet_element_seen(state, target, edit, single_edit, cx)? {
            Ok(found) => found,
            Err(fb) => return Ok(Err(fb)),
        };
    let Some(rec_u32) = dwg.live_record_of_handle(handle) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some((kind_vec, sec, cur_enc, old_vals)) = dwg.current_record_data(rec_u32, cx)? else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if !matches!(sec, Section::Entities | Section::Blocks) {
        return Ok(Err(FastAttempt::Fallback));
    }
    let f_recs = if kind_vec == b"INSERT" {
        if sec == Section::Blocks {
            let Some(list) = find_block_insert_followers(state, rec_u32) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            list
        } else {
            state
                .sheet_insert_followers
                .get(&rec_u32)
                .cloned()
                .unwrap_or_default()
        }
    } else {
        Vec::new()
    };
    let mut att_decoded = Vec::with_capacity(f_recs.len());
    for &f_rec in &f_recs {
        let Some((fk, fs, fe, fv)) = dwg.current_record_data(f_rec, cx)? else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if fk != b"ATTRIB" {
            return Ok(Err(FastAttempt::Fallback));
        }
        let Some(fh) = crate::db::handle_of_values(b"ATTRIB", &fv) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        att_decoded.push((f_rec, fh, fs, fe, fv));
    }
    let att_slices: Vec<&[Value]> = att_decoded
        .iter()
        .map(|(_, _, _, _, v)| v.as_slice())
        .collect();
    let Some((new_vals_raw, changed_atts_raw)) =
        compute_sheet_element_values(state, edit, &was, frame, &kind_vec, &old_vals, &att_slices)
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(new_enc) =
        dwg.single
            .encode_record_edit(&cur_enc, sec.clone(), &kind_vec, &old_vals, &new_vals_raw)
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some((_, _, settled_vals)) = dwg.single.decode_encoded_with_cx(handle, &new_enc, cx)?
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let mut changed_map: BTreeMap<usize, Vec<Value>> = changed_atts_raw.into_iter().collect();
    let mut staged_att_updates = Vec::new();
    let mut follower_objs = Vec::with_capacity(att_decoded.len());
    for (idx, (f_rec, fh, fs, fe, old_fv)) in att_decoded.into_iter().enumerate() {
        let final_fv = if let Some(new_fv_raw) = changed_map.remove(&idx) {
            let Some(f_new_enc) =
                dwg.single
                    .encode_record_edit(&fe, fs.clone(), b"ATTRIB", &old_fv, &new_fv_raw)
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let Some((_, _, f_settled)) = dwg.single.decode_encoded_with_cx(fh, &f_new_enc, cx)?
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            staged_att_updates.push((
                f_rec,
                fh,
                fs.clone(),
                old_fv,
                new_fv_raw,
                f_settled.clone(),
                f_new_enc,
            ));
            f_settled
        } else {
            old_fv
        };
        follower_objs.push(Object {
            kind: b"ATTRIB".to_vec(),
            section: sec.clone(),
            values: final_fv,
            origin: dwg_follower_origin(dwg, f_rec),
        });
    }
    if !check_attrib_sources_clean(state, &follower_objs) {
        return Ok(Err(FastAttempt::Fallback));
    }
    let origin = match was.source.bytes() {
        Some(r) => Origin::Dwg {
            offset: r.start as usize,
            end: r.end as usize,
        },
        None => Origin::New,
    };
    let (_, mut relifted) = element_notes_of(state, &was.source);
    let Some((after_el, new_drafts)) = stage_lift_sheet_element(
        state,
        sec.clone(),
        sheet,
        elem_idx as usize,
        frame,
        was.source.clone(),
        origin,
        Some(&was.shape),
        &kind_vec,
        settled_vals.clone(),
        &follower_objs,
        relifted.as_mut(),
        cx,
    )?
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if !stage_element_notes(&mut sheet_plan.element_notes, handle, &was.source, relifted) {
        return Ok(Err(FastAttempt::Fallback));
    }
    let hash = Hash::element_checked(&after_el, cx).map_err(|stop| {
        cx.report(stop.to_diagnostic().at(after_el.source.clone()));
        Error::Stopped(stop)
    })?;
    if sec == Section::Entities {
        let model_owner = state.single_tables.model_owner;
        let paper_owner = space_paper_owner(state);
        model_ref_delta.push_non_plain_object(
            rec_u32,
            &kind_vec,
            &old_vals,
            state.charset,
            model_owner,
            paper_owner,
            state.duplicate_handles_global,
            -1,
        );
        model_ref_delta.push_non_plain_object(
            rec_u32,
            &kind_vec,
            &settled_vals,
            state.charset,
            model_owner,
            paper_owner,
            state.duplicate_handles_global,
            1,
        );
    }
    step_updated.push((
        handle,
        sec.clone(),
        kind_vec.clone(),
        old_vals,
        new_vals_raw,
    ));
    record_dwg_diff(
        dwg,
        rec_u32,
        handle,
        &kind_vec,
        sec,
        settled_vals,
        new_enc,
        patched_diffs,
        born_diffs,
    );
    for (f_rec, fh, fs, old_fv, new_fv_raw, f_settled, f_new_enc) in staged_att_updates {
        if fs == Section::Entities {
            let model_owner = state.single_tables.model_owner;
            let paper_owner = space_paper_owner(state);
            model_ref_delta.push_non_plain_object(
                f_rec,
                b"ATTRIB",
                &old_fv,
                state.charset,
                model_owner,
                paper_owner,
                state.duplicate_handles_global,
                -1,
            );
            model_ref_delta.push_non_plain_object(
                f_rec,
                b"ATTRIB",
                &f_settled,
                state.charset,
                model_owner,
                paper_owner,
                state.duplicate_handles_global,
                1,
            );
        }
        step_updated.push((fh, fs.clone(), b"ATTRIB".to_vec(), old_fv, new_fv_raw));
        record_dwg_diff(
            dwg,
            f_rec,
            fh,
            b"ATTRIB",
            fs,
            f_settled,
            f_new_enc,
            patched_diffs,
            born_diffs,
        );
    }
    sheet_plan
        .edits
        .push((sheet_idx, elem_idx, was, after_el, new_drafts));
    Ok(Ok(Applied {
        id: Some(target.id.clone()),
        hash: Some(hash),
    }))
}

/// DXF の用紙要素削除をステージする
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_paper_remove_dxf(
    state: &LiveState,
    dxf: &DxfLiveBacking,
    target: &Seen,
    single_edit: bool,
    removed_records: &mut Vec<u32>,
    staged_shell_ops: &mut Vec<ShellOp>,
    staged_removed_shell: &mut BTreeSet<usize>,
    sheet_plan: &mut StagedSheetPlan,
    model_ref_delta: &mut ModelRefDelta,
    dxf_table_count_changed: &mut bool,
    cx: &mut Cx<'_>,
) -> Result<Result<Applied, FastAttempt>, Error> {
    let edit = Edit::Remove {
        target: target.clone(),
    };
    let (sheet_idx, elem_idx, _sheet_id, frame, handle, was) =
        match check_sheet_element_seen(state, target, &edit, single_edit, cx)? {
            Ok(found) => found,
            Err(fb) => return Ok(Err(fb)),
        };
    let Some(sheet) = state.sheets.get(sheet_idx as usize) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    // 後続にハンドルなしの要素がある場合は ID がずれるため構造経路に任せる
    if sheet
        .elements
        .get(elem_idx as usize + 1..)
        .unwrap_or_default()
        .iter()
        .any(|e| !matches!(e.source.key(), Some(Key::Handle(h)) if h != 0))
    {
        return Ok(Err(FastAttempt::Fallback));
    }
    if state.forget_referenced_handles.contains(&handle) {
        return Ok(Err(FastAttempt::Fallback));
    }
    let Some(rec_u32) = dxf_record_of_source(dxf, &was.source) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some((kind_vec, old_vals)) = dxf.decode_current(rec_u32, b"LINE") else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if single::is_followed(&kind_vec, &old_vals) {
        return Ok(Err(FastAttempt::Fallback));
    }
    if kind_vec == b"ACAD_TABLE" {
        *dxf_table_count_changed = true;
    }
    let entity_shell_pos = if frame.home.blocks {
        let Some(&pos) = state.shell_pos_by_record.get(&rec_u32) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if staged_removed_shell.contains(&pos) {
            return Ok(Err(FastAttempt::Fallback));
        }
        Some(pos)
    } else {
        None
    };
    let Some(owned) = resolve_entity_owned_xdict(
        state,
        &kind_vec,
        &old_vals,
        rec_u32,
        entity_shell_pos,
        !frame.home.blocks,
        &was.source,
        staged_removed_shell,
        cx,
    )?
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    removed_records.push(rec_u32);
    if let Some(pos) = entity_shell_pos
        && let Some(obj) = state.shell_db.objects().get(pos).cloned()
    {
        staged_removed_shell.insert(pos);
        staged_shell_ops.push(ShellOp::Tombstone {
            pos,
            record: Some(rec_u32),
            object: obj,
        });
    } else {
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
    }
    for (pos, obj_rec, _, obj) in owned {
        removed_records.push(obj_rec);
        staged_removed_shell.insert(pos);
        staged_shell_ops.push(ShellOp::Tombstone {
            pos,
            record: Some(obj_rec),
            object: obj,
        });
    }
    // 診断の出ていた図形を除くと、その図形の診断も除く
    if state.lift_notes.of_element(handle, &was.source).is_some() {
        sheet_plan.element_notes.insert(handle, None);
    }
    sheet_plan
        .removes
        .push((sheet_idx, elem_idx, target.id.clone(), was));
    Ok(Ok(Applied {
        id: None,
        hash: None,
    }))
}

/// DWG の用紙要素削除をステージする
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_paper_remove_dwg(
    state: &LiveState,
    dwg: &DwgLiveBacking,
    target: &Seen,
    single_edit: bool,
    step_removed_handles: &mut BTreeSet<u64>,
    step_removed_by_block: &mut BTreeMap<u64, BTreeSet<u64>>,
    removed_records: &mut Vec<u32>,
    staged_shell_ops: &mut Vec<ShellOp>,
    staged_removed_shell: &mut BTreeSet<usize>,
    sheet_plan: &mut StagedSheetPlan,
    model_ref_delta: &mut ModelRefDelta,
    cx: &mut Cx<'_>,
) -> Result<Result<Applied, FastAttempt>, Error> {
    let edit = Edit::Remove {
        target: target.clone(),
    };
    let (sheet_idx, elem_idx, _sheet_id, frame, handle, was) =
        match check_sheet_element_seen(state, target, &edit, single_edit, cx)? {
            Ok(found) => found,
            Err(fb) => return Ok(Err(fb)),
        };
    let Some(sheet) = state.sheets.get(sheet_idx as usize) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if sheet
        .elements
        .get(elem_idx as usize + 1..)
        .unwrap_or_default()
        .iter()
        .any(|e| !matches!(e.source.key(), Some(Key::Handle(h)) if h != 0))
    {
        return Ok(Err(FastAttempt::Fallback));
    }
    if state.forget_referenced_handles.contains(&handle) || step_removed_handles.contains(&handle) {
        return Ok(Err(FastAttempt::Fallback));
    }
    let Some(rec_u32) = dwg.live_record_of_handle(handle) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some((kind_vec, sec, cur_enc, old_vals)) = dwg.current_record_data(rec_u32, cx)? else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if !matches!(sec, Section::Entities | Section::Blocks)
        || single::is_followed(&kind_vec, &old_vals)
    {
        return Ok(Err(FastAttempt::Fallback));
    }
    let entity_shell_pos = if sec == Section::Blocks {
        let Some(&pos) = state.shell_pos_by_record.get(&rec_u32) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if staged_removed_shell.contains(&pos) {
            return Ok(Err(FastAttempt::Fallback));
        }
        Some(pos)
    } else {
        None
    };
    let Some(owned) = resolve_entity_owned_xdict(
        state,
        &kind_vec,
        &old_vals,
        rec_u32,
        entity_shell_pos,
        sec == Section::Entities,
        &was.source,
        staged_removed_shell,
        cx,
    )?
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let ent_owner = if rec_u32 < dwg.source_records() {
        let mut group = Vec::with_capacity(1 + owned.len());
        group.push((
            rec_u32 as usize,
            handle,
            crate::db::owner_of_values(&old_vals),
        ));
        for &(_, obj_rec, obj_h, ref obj) in &owned {
            if step_removed_handles.contains(&obj_h) {
                return Ok(Err(FastAttempt::Fallback));
            }
            group.push((obj_rec as usize, obj_h, obj.owner()));
        }
        let Some(owner) = dwg.single.can_unlink_entity_in_block(
            &dwg.base_file,
            rec_u32 as usize,
            &cur_enc,
            &kind_vec,
            &old_vals,
            &group,
            &dwg.owner_count_deltas,
        ) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        owner
    } else {
        if !owned.is_empty() {
            return Ok(Err(FastAttempt::Fallback));
        }
        let Some(owner) = frame.home.owner else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if !dwg
            .single
            .can_unlink_added_entity_in_block(handle, &cur_enc, &kind_vec, &old_vals, owner)
        {
            return Ok(Err(FastAttempt::Fallback));
        }
        owner
    };
    step_removed_handles.insert(handle);
    step_removed_by_block
        .entry(ent_owner)
        .or_default()
        .insert(handle);
    removed_records.push(rec_u32);
    if let Some(pos) = entity_shell_pos
        && let Some(obj) = state.shell_db.objects().get(pos).cloned()
    {
        staged_removed_shell.insert(pos);
        staged_shell_ops.push(ShellOp::Tombstone {
            pos,
            record: Some(rec_u32),
            object: obj,
        });
    } else {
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
    }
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
    // 診断の出ていた図形を除くと、その図形の診断も除く
    if state.lift_notes.of_element(handle, &was.source).is_some() {
        sheet_plan.element_notes.insert(handle, None);
    }
    sheet_plan
        .removes
        .push((sheet_idx, elem_idx, target.id.clone(), was));
    Ok(Ok(Applied {
        id: None,
        hash: None,
    }))
}

/// DXF の用紙要素追加をステージする
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_paper_add_dxf(
    state: &LiveState,
    dxf: &DxfLiveBacking,
    place: &str,
    new_el: &Element<PaperPoint>,
    cur_max_h: &mut Option<u64>,
    next_born_rec: &mut u32,
    next_shell_pos: &mut usize,
    born_added: &mut Vec<(u32, crate::dxf::live_io::OverlayRecord, Vec<Value>)>,
    staged_shell_ops: &mut Vec<ShellOp>,
    sheet_plan: &mut StagedSheetPlan,
    model_ref_delta: &mut ModelRefDelta,
    cx: &mut Cx<'_>,
) -> Result<Result<Applied, FastAttempt>, Error> {
    if state.catalog.has_implicit || matches!(new_el.shape, Shape::Dimension(_) | Shape::Table(_)) {
        return Ok(Err(FastAttempt::Fallback));
    }
    let Some(sheet_idx_usize) = state.sheet_places.iter().position(|p| p == place) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Ok(sheet_idx) = u32::try_from(sheet_idx_usize) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(sheet) = state.sheets.get(sheet_idx_usize) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(&frame) = state.sheet_frames.get(&sheet.id) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let insert_before = if frame.home.blocks {
        let Some(owner) = frame.home.owner else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some(&endblk) = dxf.block_endblk_records.get(&owner) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        Some(endblk)
    } else {
        if dxf.entities_end_record.is_none() {
            return Ok(Err(FastAttempt::Fallback));
        }
        None
    };
    let seed = dxf_seed_from_values(dxf.header.handseed.as_deref());
    let Some(first_h) = single::next_handle(*cur_max_h, seed) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some((layer_name, lt_name, att_layers, att_lts)) =
        collect_born_table_names(&state.catalog, new_el)
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let ends = shell_block_ends(state);
    let Some(born_recs) = single::born_paper(
        &state.single_tables,
        new_el,
        sheet.id,
        frame,
        ends,
        layer_name,
        lt_name,
        &att_layers,
        &att_lts,
        first_h,
    ) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some((main_kind, main_vals)) = born_recs.first().cloned() else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let section = if frame.home.blocks {
        Section::Blocks
    } else {
        Section::Entities
    };
    let mut rec_cursor = *next_born_rec;
    let main_rec_id = rec_cursor;
    rec_cursor = rec_cursor.saturating_add(1);
    let Ok(main_ov) = dxf.build_born_overlay_checked(main_kind, &main_vals, insert_before) else {
        return Ok(Err(FastAttempt::Fallback));
    };

    let mut last_h = first_h;
    let mut staged_born = vec![(main_rec_id, main_ov, main_kind, main_vals.clone())];
    let mut follower_objs = Vec::new();
    let mut attrib_rec_ids = Vec::new();
    for (fk, fv) in born_recs.into_iter().skip(1) {
        let f_rec_id = rec_cursor;
        rec_cursor = rec_cursor.saturating_add(1);
        let Ok(f_ov) = dxf.build_born_overlay_checked(fk, &fv, insert_before) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if let Some(fh) = crate::db::handle_of_values(fk, &fv) {
            last_h = last_h.max(fh);
        }
        if fk != b"SEQEND" {
            if fk == b"ATTRIB" {
                attrib_rec_ids.push(f_rec_id);
            }
            follower_objs.push(Object {
                kind: fk.to_vec(),
                section: section.clone(),
                values: fv.clone(),
                origin: Origin::Dxf {
                    record: f_rec_id as usize,
                },
            });
        }
        staged_born.push((f_rec_id, f_ov, fk, fv));
    }

    let source_ref = Ref::at_record(u64::from(main_rec_id)).with_key(Key::Handle(first_h));
    let origin = Origin::Dxf {
        record: main_rec_id as usize,
    };
    let Some((after_el, new_drafts)) = stage_lift_sheet_element(
        state,
        section.clone(),
        sheet.id,
        sheet.elements.len(),
        frame,
        source_ref,
        origin,
        None,
        main_kind,
        main_vals,
        &follower_objs,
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

    *next_born_rec = rec_cursor;
    *cur_max_h = Some((*cur_max_h).map_or(last_h, |m| m.max(last_h)));
    let model_owner = state.single_tables.model_owner;
    let paper_owner = space_paper_owner(state);
    for (rec_id, ov, k, vals) in staged_born {
        if frame.home.blocks {
            let pos = *next_shell_pos;
            *next_shell_pos += 1;
            staged_shell_ops.push(ShellOp::Push {
                pos,
                record: Some(rec_id),
                object: Object {
                    kind: k.to_vec(),
                    section: Section::Blocks,
                    values: vals.clone(),
                    origin: Origin::Dxf {
                        record: rec_id as usize,
                    },
                },
            });
        } else {
            model_ref_delta.push_non_plain_object(
                rec_id,
                k,
                &vals,
                state.charset,
                model_owner,
                paper_owner,
                state.duplicate_handles_global,
                1,
            );
        }
        born_added.push((rec_id, ov, vals));
    }
    if !frame.home.blocks && main_kind == b"INSERT" && !attrib_rec_ids.is_empty() {
        sheet_plan
            .sheet_followers_added
            .push((main_rec_id, attrib_rec_ids));
    }
    let elem_id = format!("{place}/h{first_h:X}");
    sheet_plan
        .adds
        .push((sheet_idx, elem_id.clone(), after_el, first_h, new_drafts));
    Ok(Ok(Applied {
        id: Some(elem_id),
        hash: Some(hash),
    }))
}

/// DWG の用紙要素追加をステージする
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_paper_add_dwg(
    state: &LiveState,
    dwg: &DwgLiveBacking,
    place: &str,
    new_el: &Element<PaperPoint>,
    cur_seed: &mut Option<u64>,
    step_new_seed: &mut Option<u64>,
    cur_max_h: &mut Option<u64>,
    next_born_rec: &mut u32,
    next_shell_pos: &mut usize,
    step_added: &mut Vec<(u64, Vec<u8>, Option<u64>)>,
    step_removed_handles: &BTreeSet<u64>,
    born_diffs: &mut Vec<(u32, Option<DwgBornRecord>, DwgBornRecord)>,
    staged_shell_ops: &mut Vec<ShellOp>,
    staged_removed_shell: &BTreeSet<usize>,
    sheet_plan: &mut StagedSheetPlan,
    model_ref_delta: &mut ModelRefDelta,
    cx: &mut Cx<'_>,
) -> Result<Result<Applied, FastAttempt>, Error> {
    if state.catalog.has_implicit || matches!(new_el.shape, Shape::Dimension(_) | Shape::Table(_)) {
        return Ok(Err(FastAttempt::Fallback));
    }
    let Some(sheet_idx_usize) = state.sheet_places.iter().position(|p| p == place) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Ok(sheet_idx) = u32::try_from(sheet_idx_usize) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(sheet) = state.sheets.get(sheet_idx_usize) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(&frame) = state.sheet_frames.get(&sheet.id) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(seed_val) = *cur_seed else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some(first_h) = single::next_handle(*cur_max_h, Some(seed_val)) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let Some((layer_name, lt_name, att_layers, att_lts)) =
        collect_born_table_names(&state.catalog, new_el)
    else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let ends = shell_block_ends(state);
    let mut tables_with_seed = state.single_tables.clone();
    tables_with_seed.dwg_seed = Some(Some(seed_val));
    let Some(born_recs) = single::born_paper(
        &tables_with_seed,
        new_el,
        sheet.id,
        frame,
        ends,
        layer_name,
        lt_name,
        &att_layers,
        &att_lts,
        first_h,
    ) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let section = if frame.home.blocks {
        Section::Blocks
    } else {
        Section::Entities
    };
    let born_objects: Vec<Object> = born_recs
        .iter()
        .map(|(k, vals)| Object {
            kind: k.to_vec(),
            section: section.clone(),
            values: vals.clone(),
            origin: Origin::New,
        })
        .collect();
    let empty_replaced = BTreeMap::new();
    let Some(batch) = dwg.single.encode_born_objects(
        &dwg.base_file,
        &state.shell_db,
        &empty_replaced,
        staged_removed_shell,
        &born_objects,
        seed_val,
        |_h| false,
        |h| dwg.live_type_code(h),
        |h| {
            (dwg.is_alive_handle(h) && !step_removed_handles.contains(&h))
                || step_added.iter().any(|&(ah, _, _)| ah == h)
        },
    ) else {
        return Ok(Err(FastAttempt::Fallback));
    };
    if batch.records.len() != born_recs.len() || !batch.control_ops.is_empty() {
        return Ok(Err(FastAttempt::Fallback));
    }

    let mut rec_cursor = *next_born_rec;
    let mut decoded_born = Vec::with_capacity(batch.records.len());
    let mut main_settled: Option<(u32, u64, &'static [u8], Vec<Value>)> = None;
    let mut follower_objs = Vec::new();
    let mut attrib_rec_ids = Vec::new();
    for (idx, ((b_kind, _), (bh, benc, adopt_block))) in
        born_recs.into_iter().zip(batch.records).enumerate()
    {
        let Some((_, _, b_vals)) = dwg.single.decode_encoded_with_cx(bh, &benc, cx)? else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let rec_id = rec_cursor;
        rec_cursor = rec_cursor.saturating_add(1);
        if idx == 0 {
            main_settled = Some((rec_id, bh, b_kind, b_vals.clone()));
        } else if b_kind != b"SEQEND" {
            if b_kind == b"ATTRIB" {
                attrib_rec_ids.push(rec_id);
            }
            follower_objs.push(Object {
                kind: b_kind.to_vec(),
                section: section.clone(),
                values: b_vals.clone(),
                origin: Origin::New,
            });
        }
        decoded_born.push((rec_id, bh, b_kind, b_vals, benc, adopt_block));
    }
    let Some((main_rec_id, main_h, main_kind, main_vals)) = main_settled else {
        return Ok(Err(FastAttempt::Fallback));
    };
    let source_ref = Ref::default().with_key(Key::Handle(main_h));
    let Some((after_el, new_drafts)) = stage_lift_sheet_element(
        state,
        section.clone(),
        sheet.id,
        sheet.elements.len(),
        frame,
        source_ref,
        Origin::New,
        None,
        main_kind,
        main_vals,
        &follower_objs,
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

    *cur_seed = Some(batch.next_seed);
    *step_new_seed = Some(batch.next_seed);
    *next_born_rec = rec_cursor;
    let model_owner = state.single_tables.model_owner;
    let paper_owner = space_paper_owner(state);
    for (rec_id, bh, b_kind, b_vals, benc, adopt_block) in decoded_born {
        *cur_max_h = Some((*cur_max_h).map_or(bh, |m| m.max(bh)));
        step_added.push((bh, benc.clone(), adopt_block));
        born_diffs.push((
            rec_id,
            None,
            DwgBornRecord {
                handle: bh,
                kind: b_kind.to_vec(),
                section: section.clone(),
                values: b_vals.clone(),
                encoded: benc,
                adopt_block,
                control_op: None,
            },
        ));
        if frame.home.blocks {
            let pos = *next_shell_pos;
            *next_shell_pos += 1;
            staged_shell_ops.push(ShellOp::Push {
                pos,
                record: Some(rec_id),
                object: Object {
                    kind: b_kind.to_vec(),
                    section: Section::Blocks,
                    values: b_vals,
                    origin: Origin::New,
                },
            });
        } else {
            model_ref_delta.push_non_plain_object(
                rec_id,
                b_kind,
                &b_vals,
                state.charset,
                model_owner,
                paper_owner,
                state.duplicate_handles_global,
                1,
            );
        }
    }
    if !frame.home.blocks && main_kind == b"INSERT" && !attrib_rec_ids.is_empty() {
        sheet_plan
            .sheet_followers_added
            .push((main_rec_id, attrib_rec_ids));
    }
    let elem_id = format!("{place}/h{main_h:X}");
    sheet_plan
        .adds
        .push((sheet_idx, elem_id.clone(), after_el, main_h, new_drafts));
    Ok(Ok(Applied {
        id: Some(elem_id),
        hash: Some(hash),
    }))
}
