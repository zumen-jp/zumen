//! P21（STEP AP202 インスタンス形式）の差分状態・ガベージ回収・単一要素往復検証・書き出し。

use core::ops::Range;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use zumen_base::{Cx, Diagnostic, Key, Ref, codes};
use zumen_live::{PatchPayload, RecordSlice, SourceBytes};
use zumen_sdk::{Error, quietly};

use crate::drawing::apply::p21::annotation::{
    Build, slice_in, text_color, text_literal, text_shape, text_style, write_value_slice,
};
use crate::drawing::apply::p21::{
    CONTAINERS, GARBAGE, RefCounts, collect, count_and_note_refs, count_arguments, count_number,
    count_values, for_each_ref, marker_occurrence, real, scan,
};
use crate::drawing::apply::text;
use crate::drawing::apply::{
    Arguments, MARKER, line_end, line_end_in_source, newline, patched_source,
};
use crate::drawing::{FeatureRecord, LINE_TYPES, WIDTHS, work};
use crate::p21::{COLORS, Codes, MARKERS, single_occurrence_feature};
use crate::{DIALECT, Form, Mode, Record, SxfFile, Value};

use super::source::SourceMap;

/// 引数の場所（文の通し番号・部分の番号・引数の番号）
pub(super) type Slot = (usize, usize, usize);

const MINI_P21_HEADER: &[u8] = b"ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('AP202'),'2;1');\nFILE_SCHEMA(('ASSOCIATIVE_DRAUGHTING'));\nENDSEC;\nDATA;\n";
const MINI_P21_FOOTER: &[u8] = b"\nENDSEC;\nEND-ISO-10303-21;\n";

/// 開いた時点の基底文の範囲とインスタンス番号（`Record` 木を常駐させない省メモリ索引）
#[derive(Clone, Copy, Debug)]
pub(super) struct BaseSpan {
    start: u64,
    len_and_flags: u64,
    id: u64,
}

impl BaseSpan {
    #[inline]
    pub(super) fn new(span: Range<usize>, id: Option<u64>, simple_one_part: bool) -> Self {
        let len = (span.end - span.start) as u64;
        let flags = u64::from(id.is_some()) | (u64::from(simple_one_part) << 1);
        Self {
            start: span.start as u64,
            len_and_flags: (len << 2) | flags,
            id: id.unwrap_or(0),
        }
    }

    #[inline]
    pub(super) fn span(self) -> Range<usize> {
        let s = self.start as usize;
        s..(s + (self.len_and_flags >> 2) as usize)
    }

    #[inline]
    pub(super) fn id(self) -> Option<u64> {
        ((self.len_and_flags & 1) != 0).then_some(self.id)
    }

    #[inline]
    pub(super) fn is_simple_one_part(self) -> bool {
        (self.len_and_flags & 2) != 0
    }
}

fn parse_single_data_record(buf: &[u8]) -> Option<Record> {
    let mut budget = zumen_base::Budget::default();
    let mut diagnostics = zumen_base::Diagnostics::new();
    let cancel = zumen_base::CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diagnostics, &cancel);
    let exchange = zumen_step::read(buf, &DIALECT, &mut cx).ok()?;
    let data_start = MINI_P21_HEADER.len();
    let data_end = buf.len().checked_sub(MINI_P21_FOOTER.len())?;
    exchange
        .records
        .into_iter()
        .find(|r| r.span().start >= data_start && r.span().end <= data_end)
}

#[derive(Clone)]
pub(super) struct InstanceIndex {
    dense: Vec<u32>,
    sparse: BTreeMap<u64, usize>,
}

impl InstanceIndex {
    pub(super) fn with_capacity(dense_cap: usize) -> Self {
        Self {
            dense: vec![u32::MAX; dense_cap],
            sparse: BTreeMap::new(),
        }
    }

    pub(super) fn insert_first(&mut self, id: u64, stmt: usize) -> bool {
        if let Ok(idx) = usize::try_from(id)
            && let Some(slot) = self.dense.get_mut(idx)
        {
            if *slot == u32::MAX {
                if let Ok(stmt_u32) = u32::try_from(stmt) {
                    *slot = stmt_u32;
                    return true;
                }
            } else {
                return false;
            }
        }
        if self.sparse.contains_key(&id) {
            return false;
        }
        self.sparse.insert(id, stmt);
        true
    }

    fn set(&mut self, id: u64, stmt: Option<usize>) {
        if let Ok(idx) = usize::try_from(id)
            && let Some(slot) = self.dense.get_mut(idx)
        {
            match stmt {
                Some(s) => {
                    if let Ok(stmt_u32) = u32::try_from(s) {
                        *slot = stmt_u32;
                        self.sparse.remove(&id);
                        return;
                    }
                    *slot = u32::MAX;
                    self.sparse.insert(id, s);
                    return;
                }
                None => {
                    *slot = u32::MAX;
                    self.sparse.remove(&id);
                    return;
                }
            }
        }
        match stmt {
            Some(s) => {
                self.sparse.insert(id, s);
            }
            None => {
                self.sparse.remove(&id);
            }
        }
    }

    fn get(&self, id: u64) -> Option<usize> {
        if let Ok(idx) = usize::try_from(id)
            && let Some(&raw) = self.dense.get(idx)
        {
            if raw != u32::MAX {
                return Some(raw as usize);
            }
            if !self.sparse.contains_key(&id) {
                return None;
            }
        }
        self.sparse.get(&id).copied()
    }
}

/// 要素の並びを持つコンテナー実体（用紙・レイヤ・非表示・複合図形定義）の `O(log K)` 差分リスト
#[derive(Clone, Debug)]
pub(super) struct ContainerList {
    base_items: Box<[u64]>,
    /// 同じ `#id` が元の並びの中に 2 回以上現れるときだけその回数を覚える
    base_dups: BTreeMap<u64, u32>,
    removed_base: BTreeSet<u64>,
    removed_base_total: usize,
    tail_by_seq: BTreeMap<u64, u64>,
    tail_seq_of: BTreeMap<u64, u64>,
    next_seq: u64,
    dirty: bool,
}

#[derive(Clone, Debug)]
struct ContainerListSnapshot {
    removed_base_had: bool,
    prev_tail_seq: Option<u64>,
    prev_dirty: bool,
    after_in_tail: Option<u64>,
}

impl ContainerList {
    pub(super) fn from_base_ids(base_items: Box<[u64]>) -> (Self, Vec<u64>) {
        let mut ids = base_items.to_vec();
        let (unique, base_dups) = if ids.is_sorted_by(|a, b| a < b) {
            (ids, BTreeMap::new())
        } else {
            ids.sort_unstable();
            let mut unique = Vec::with_capacity(ids.len());
            let mut base_dups = BTreeMap::new();
            for run in ids.chunk_by(|a, b| a == b) {
                let Some(&id) = run.first() else {
                    continue;
                };
                unique.push(id);
                let count = run.len() as u32;
                if count >= 2 {
                    base_dups.insert(id, count);
                }
            }
            (unique, base_dups)
        };
        (
            Self {
                base_items,
                base_dups,
                removed_base: BTreeSet::new(),
                removed_base_total: 0,
                tail_by_seq: BTreeMap::new(),
                tail_seq_of: BTreeMap::new(),
                next_seq: 0,
                dirty: false,
            },
            unique,
        )
    }

    fn from_base(items: &[Value]) -> Option<(Self, Vec<u64>)> {
        let mut ids = Vec::with_capacity(items.len());
        for item in items {
            let Value::Ref(id) = item else {
                return None;
            };
            ids.push(*id);
        }
        Some(Self::from_base_ids(ids.into_boxed_slice()))
    }

    #[inline]
    fn len(&self) -> usize {
        self.base_items
            .len()
            .saturating_sub(self.removed_base_total)
            .saturating_add(self.tail_by_seq.len())
    }

    #[inline]
    fn contains(&self, id: u64, in_base: bool) -> bool {
        if self.tail_seq_of.contains_key(&id) {
            return true;
        }
        in_base && !self.removed_base.contains(&id)
    }

    fn apply_op(
        &mut self,
        id: u64,
        in_base: bool,
        push_after_remove: bool,
    ) -> ContainerListSnapshot {
        let removed_base_had = self.removed_base.contains(&id);
        let prev_tail_seq = self.tail_seq_of.remove(&id);
        let prev_dirty = self.dirty;
        if let Some(seq) = prev_tail_seq {
            self.tail_by_seq.remove(&seq);
        }
        if in_base && !removed_base_had {
            let mult = self.base_dups.get(&id).copied().unwrap_or(1) as usize;
            self.removed_base.insert(id);
            self.removed_base_total = self.removed_base_total.saturating_add(mult);
        }
        let after_in_tail = if push_after_remove {
            let seq = self.next_seq;
            self.next_seq = self.next_seq.saturating_add(1);
            self.tail_seq_of.insert(id, seq);
            self.tail_by_seq.insert(seq, id);
            Some(seq)
        } else {
            None
        };
        self.dirty = true;
        ContainerListSnapshot {
            removed_base_had,
            prev_tail_seq,
            prev_dirty,
            after_in_tail,
        }
    }

    fn revert_op(&mut self, id: u64, in_base: bool, snap: &ContainerListSnapshot) {
        if let Some(seq) = snap.after_in_tail {
            self.tail_by_seq.remove(&seq);
            self.tail_seq_of.remove(&id);
        }
        if in_base && !snap.removed_base_had && self.removed_base.remove(&id) {
            let mult = self.base_dups.get(&id).copied().unwrap_or(1) as usize;
            self.removed_base_total = self.removed_base_total.saturating_sub(mult);
        }
        if let Some(seq) = snap.prev_tail_seq {
            self.tail_seq_of.insert(id, seq);
            self.tail_by_seq.insert(seq, id);
        }
        self.dirty = snap.prev_dirty;
    }

    fn reapply_op(&mut self, id: u64, in_base: bool, snap: &ContainerListSnapshot) {
        if let Some(seq) = snap.prev_tail_seq {
            self.tail_seq_of.remove(&id);
            self.tail_by_seq.remove(&seq);
        }
        if in_base && !snap.removed_base_had && self.removed_base.insert(id) {
            let mult = self.base_dups.get(&id).copied().unwrap_or(1) as usize;
            self.removed_base_total = self.removed_base_total.saturating_add(mult);
        }
        if let Some(seq) = snap.after_in_tail {
            self.tail_seq_of.insert(id, seq);
            self.tail_by_seq.insert(seq, id);
            self.next_seq = self.next_seq.max(seq.saturating_add(1));
        }
        self.dirty = true;
    }

    fn write_rendered(&self, out: &mut Vec<u8>) {
        out.push(b'(');
        let mut first = true;
        for &id in &self.base_items {
            if !self.removed_base.contains(&id) {
                if !first {
                    out.push(b',');
                }
                first = false;
                out.extend_from_slice(format!("#{id}").as_bytes());
            }
        }
        for id in self.tail_by_seq.values() {
            if !first {
                out.push(b',');
            }
            first = false;
            out.extend_from_slice(format!("#{id}").as_bytes());
        }
        out.push(b')');
    }
}

#[derive(Clone, Debug)]
struct BornStmt {
    id: u64,
    body: Vec<u8>,
    parsed_buf: Arc<[u8]>,
    record: Record,
    extra_leading_nl: bool,
    /// `self.instances` をこの文で書き換えたときの直前の値（`undo` で戻すため）
    prev_instance: Option<Option<usize>>,
}

#[derive(Clone, Copy, Debug)]
enum StagedContainerOp {
    Remove,
    MoveToEnd,
}

/// 1 回のトランザクションで P21 状態に当てた変更（`undo` / `redo` 用）
#[derive(Clone, Debug, Default)]
pub(super) struct P21Patch {
    added_stmts: Vec<BornStmt>,
    removed_stmts: Vec<usize>,
    arg_diffs: Vec<(Slot, Option<String>, String)>,
    small_list_diffs: Vec<(Slot, Option<Vec<u64>>, Vec<u64>)>,
    container_ops: Vec<(Slot, u64, bool, ContainerListSnapshot)>,
    ref_deltas: Vec<(u64, i64)>,
    added_colors: Vec<(u64, i64)>,
    added_line_types: Vec<(u64, i64)>,
    /// 足した字体とレイヤの実体（コードの表の終わりに足す）
    added_fonts: Vec<u64>,
    added_layers: Vec<u64>,
}

impl PatchPayload for P21Patch {
    const INLINE_BYTES: usize = {
        assert!(core::mem::size_of::<Self>() <= 256);
        256
    };

    fn heap_bytes(&self) -> usize {
        let born_bytes: usize = self
            .added_stmts
            .iter()
            .map(|b| b.body.capacity() + 64)
            .sum();
        born_bytes
            + self.removed_stmts.capacity() * 8
            + self.arg_diffs.capacity() * 64
            + self.small_list_diffs.capacity() * 64
            + self.container_ops.capacity() * 64
            + self.ref_deltas.capacity() * 16
            + (self.added_fonts.capacity() + self.added_layers.capacity()) * 8
    }
}

/// 1 回の `apply` 中に仮置きする P21 変更
pub(super) struct P21StepTx {
    args: BTreeMap<Slot, String>,
    small_lists: BTreeMap<Slot, Vec<u64>>,
    container_ops: BTreeMap<(Slot, u64), StagedContainerOp>,
    removed: BTreeSet<usize>,
    added: Vec<(u64, Vec<u8>)>,
    next: u64,
    loose: Vec<u64>,
    predefined: BTreeMap<(&'static str, &'static str), u64>,
    added_colors: Vec<(u64, i64)>,
    added_line_types: Vec<(u64, i64)>,
    ref_deltas: BTreeMap<u64, i64>,
    removed_last_alive: bool,
    added_fonts: Vec<u64>,
    added_layers: Vec<u64>,
}

/// `#id` がどのコンテナー `Slot` に属するかを省メモリで保持する索引（初期状態は CSR、編集分だけ上書き表）
#[derive(Clone, Default)]
pub(super) struct ContainerMembership {
    slots: Vec<Slot>,
    base_ids: Vec<u64>,
    base_offsets: Vec<u32>,
    base_slot_indices: Vec<u32>,
    overrides: BTreeMap<u64, Vec<Slot>>,
}

impl ContainerMembership {
    pub(super) fn from_raw(slots: Vec<Slot>, mut pairs: Vec<(u64, u32)>) -> Self {
        if !pairs.is_sorted_by(|a, b| a <= b) {
            pairs.sort_unstable();
        }
        pairs.dedup();
        let mut base_ids = Vec::new();
        let mut base_offsets = Vec::new();
        let mut base_slot_indices = Vec::with_capacity(pairs.len());
        for run in pairs.chunk_by(|a, b| a.0 == b.0) {
            let Some(&(id, _)) = run.first() else {
                continue;
            };
            base_ids.push(id);
            base_offsets.push(base_slot_indices.len() as u32);
            base_slot_indices.extend(run.iter().map(|&(_, si)| si));
        }
        base_offsets.push(base_slot_indices.len() as u32);
        Self {
            slots,
            base_ids,
            base_offsets,
            base_slot_indices,
            overrides: BTreeMap::new(),
        }
    }

    fn base_range(&self, id: u64) -> Option<Range<usize>> {
        let pos = self.base_ids.binary_search(&id).ok()?;
        let s = *self.base_offsets.get(pos)? as usize;
        let e = *self.base_offsets.get(pos + 1)? as usize;
        Some(s..e)
    }

    fn in_base(&self, id: u64, slot: Slot) -> bool {
        let Some(range) = self.base_range(id) else {
            return false;
        };
        self.base_slot_indices
            .get(range)
            .into_iter()
            .flatten()
            .any(|&si| self.slots.get(si as usize).copied() == Some(slot))
    }

    fn base_slots_vec(&self, id: u64) -> Vec<Slot> {
        let Some(range) = self.base_range(id) else {
            return Vec::new();
        };
        let mut out: Vec<Slot> = self
            .base_slot_indices
            .get(range)
            .into_iter()
            .flatten()
            .filter_map(|&si| self.slots.get(si as usize).copied())
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    fn current_slots(&self, id: u64) -> Vec<Slot> {
        if let Some(ov) = self.overrides.get(&id) {
            return ov.clone();
        }
        self.base_slots_vec(id)
    }

    fn set_current(&mut self, id: u64, slot: Slot, present: bool) {
        if !self.overrides.contains_key(&id) {
            let initial = self.base_slots_vec(id);
            self.overrides.insert(id, initial);
        }
        if let Some(vec) = self.overrides.get_mut(&id) {
            match vec.binary_search(&slot) {
                Ok(pos) => {
                    if !present {
                        vec.remove(pos);
                    }
                }
                Err(pos) => {
                    if present {
                        vec.insert(pos, slot);
                    }
                }
            }
        }
    }
}

pub(super) struct FastP21StateInit {
    pub(super) src: SourceBytes,
    pub(super) newline: &'static str,
    pub(super) base_spans: Vec<BaseSpan>,
    pub(super) last_base_instance: Option<(usize, Range<usize>, usize)>,
    pub(super) instances: InstanceIndex,
    pub(super) sorted_base_ids: Vec<(u64, u32)>,
    pub(super) alive_id_counts: RefCounts,
    pub(super) ref_counts: RefCounts,
    pub(super) container_lists: BTreeMap<Slot, ContainerList>,
    pub(super) membership: ContainerMembership,
    pub(super) non_container_refs: RefCounts,
    pub(super) first_sheet: Option<(u64, Slot)>,
    pub(super) length_measures: Vec<(u64, usize, usize)>,
    pub(super) codes: Codes,
}

#[derive(Clone)]
pub(super) struct P21State {
    src: SourceBytes,
    newline: &'static str,
    base_spans: Vec<BaseSpan>,
    last_base_instance: Option<(usize, Range<usize>, usize)>,
    born_stmts: Vec<BornStmt>,
    instances: InstanceIndex,
    sorted_base_ids: Vec<(u64, u32)>,
    alive_id_counts: RefCounts,
    ref_counts: RefCounts,
    container_lists: BTreeMap<Slot, ContainerList>,
    membership: ContainerMembership,
    /// コンテナーの要素列以外の引数から `#id` を指している生存文の数
    non_container_refs: RefCounts,
    first_sheet: Option<(u64, Slot)>,
    length_measures: Vec<(u64, usize, usize)>,
    codes: Codes,
    base_widths: Vec<Option<f64>>,
    /// `base_widths` の各利用者定義線幅を持つ生存 `CURVE_STYLE` の数
    user_width_counts: Vec<u32>,
    args: BTreeMap<Slot, String>,
    small_lists: BTreeMap<Slot, Vec<u64>>,
    removed: BTreeSet<usize>,
    /// 消した足した文ごとの、消した手の後の足した文の数。消した文の前の空行を、そのとき後ろに
    /// 残っていた文へ移すのに使う（消した後に足した文は最後の実体の直後に入り、空行はその後ろに残る）
    removed_born_at: BTreeMap<usize, usize>,
}

impl P21State {
    pub(super) fn from_fast(init: FastP21StateInit) -> Self {
        Self {
            src: init.src,
            newline: init.newline,
            base_spans: init.base_spans,
            last_base_instance: init.last_base_instance,
            born_stmts: Vec::new(),
            instances: init.instances,
            sorted_base_ids: init.sorted_base_ids,
            alive_id_counts: init.alive_id_counts,
            ref_counts: init.ref_counts,
            container_lists: init.container_lists,
            membership: init.membership,
            non_container_refs: init.non_container_refs,
            first_sheet: init.first_sheet,
            length_measures: init.length_measures,
            codes: init.codes,
            base_widths: Vec::new(),
            user_width_counts: Vec::new(),
            args: BTreeMap::new(),
            small_lists: BTreeMap::new(),
            removed: BTreeSet::new(),
            removed_born_at: BTreeMap::new(),
        }
    }

    pub(super) fn new(
        src: SourceBytes,
        file: &SxfFile,
        codes: Codes,
        base_widths: Vec<Option<f64>>,
        cx: &mut Cx,
    ) -> Result<Self, Error> {
        let records_slice = file.records();
        let dense_cap = records_slice.len().saturating_mul(4).saturating_add(64);
        let mut instances = InstanceIndex::with_capacity(dense_cap);
        let mut ref_counts = RefCounts::with_capacity(dense_cap);
        let mut alive_id_counts = RefCounts::with_capacity(dense_cap);
        let mut sorted_base_ids: Vec<(u64, u32)> = Vec::with_capacity(records_slice.len());
        let mut base_spans: Vec<BaseSpan> = Vec::with_capacity(records_slice.len());
        let mut first_sheet: Option<(u64, Slot)> = None;
        let mut length_measures = Vec::new();
        let mut last_base_instance: Option<(usize, Range<usize>, usize)> = None;
        let mut container_lists: BTreeMap<Slot, ContainerList> = BTreeMap::new();
        let mut member_slots: Vec<Slot> = Vec::new();
        let mut member_pairs: Vec<(u64, u32)> = Vec::new();
        let mut non_container_refs = RefCounts::with_capacity(dense_cap);
        let mut user_width_counts = vec![0_u32; base_widths.len()];

        let raw = file.as_bytes();
        for (record_idx, entry) in records_slice.iter().enumerate() {
            work(cx, 1, &Ref::default())?;
            let span = entry.span();
            let simple_one_part = entry.id().is_some()
                && entry.form() == Form::Entity
                && entry.parts().len() == 1
                && entry.parts().first().is_some_and(|p| {
                    !file
                        .bytes(span.start..p.name().end)
                        .windows(2)
                        .any(|w| w == b"/*")
                });
            base_spans.push(BaseSpan::new(span.clone(), entry.id(), simple_one_part));
            if let Some(id) = entry.id() {
                alive_id_counts.add(id);
                if let Ok(r_u32) = u32::try_from(record_idx) {
                    sorted_base_ids.push((id, r_u32));
                }
                let le = line_end(raw, span.end);
                if last_base_instance
                    .as_ref()
                    .is_none_or(|(_, prev_span, _)| span.end >= prev_span.end)
                {
                    last_base_instance = Some((record_idx, span, le));
                }
                if instances.insert_first(id, record_idx) {
                    for (part_idx, part) in entry.parts().iter().enumerate() {
                        let name = file.bytes(part.name());
                        if name.eq_ignore_ascii_case(b"DRAWING_SHEET_REVISION") {
                            if first_sheet.is_none_or(|(best_id, _)| id < best_id) {
                                first_sheet = Some((id, (record_idx, part_idx, 1)));
                            }
                        } else if name.eq_ignore_ascii_case(b"LENGTH_MEASURE_WITH_UNIT") {
                            length_measures.push((id, record_idx, part_idx));
                        }
                    }
                }
            }

            let container_slot = CONTAINERS.iter().find_map(|(cname, cat)| {
                let p_idx = entry
                    .parts()
                    .iter()
                    .position(|p| file.bytes(p.name()).eq_ignore_ascii_case(cname.as_bytes()))?;
                Some((record_idx, p_idx, *cat))
            });

            let mut ref_count = 0_u64;
            for (part_idx, part) in entry.parts().iter().enumerate() {
                work(cx, 1, &Ref::default())?;
                count_and_note_refs(part.args(), &mut ref_counts, &mut ref_count, cx)?;
                for (at, val) in part.args().iter().enumerate() {
                    let slot = (record_idx, part_idx, at);
                    if Some(slot) == container_slot
                        && let Value::List(items) = val
                        && let Some((clist, unique_ids)) = ContainerList::from_base(items)
                    {
                        let slot_idx = member_slots.len() as u32;
                        member_slots.push(slot);
                        member_pairs.reserve(unique_ids.len());
                        for uid in unique_ids {
                            member_pairs.push((uid, slot_idx));
                        }
                        container_lists.insert(slot, clist);
                    } else {
                        for_each_ref(core::slice::from_ref(val), &mut |rid| {
                            non_container_refs.add(rid);
                        });
                    }
                }
            }
            if ref_count > 0 {
                work(cx, ref_count, &Ref::default())?;
            }
        }
        if !sorted_base_ids.is_sorted_by(|a, b| a <= b) {
            sorted_base_ids.sort_unstable();
        }
        let membership = ContainerMembership::from_raw(member_slots, member_pairs);
        length_measures.sort_unstable_by_key(|(id, _, _)| *id);

        if !base_widths.is_empty() {
            for (record_idx, entry) in records_slice.iter().enumerate() {
                if let Some(id) = entry.id()
                    && instances.get(id) == Some(record_idx)
                    && let Some(part) = entry
                        .parts()
                        .iter()
                        .find(|p| file.bytes(p.name()).eq_ignore_ascii_case(b"CURVE_STYLE"))
                    && let Some(mm) = curve_style_mm(file, &instances, part.args().get(2))
                    && !WIDTHS.iter().any(|w| (w - mm).abs() < 1e-6)
                    && let Some(pos) = base_widths.iter().position(|w| *w == Some(mm))
                    && let Some(slot) = user_width_counts.get_mut(pos)
                {
                    *slot = slot.saturating_add(1);
                }
            }
        }

        let nl = newline(raw);

        Ok(Self {
            src,
            newline: nl,
            base_spans,
            last_base_instance,
            born_stmts: Vec::new(),
            instances,
            sorted_base_ids,
            alive_id_counts,
            ref_counts,
            container_lists,
            membership,
            non_container_refs,
            first_sheet,
            length_measures,
            codes,
            base_widths,
            user_width_counts,
            args: BTreeMap::new(),
            small_lists: BTreeMap::new(),
            removed: BTreeSet::new(),
            removed_born_at: BTreeMap::new(),
        })
    }

    pub(super) fn resident_bytes(&self) -> usize {
        let container_bytes: usize = self
            .container_lists
            .values()
            .map(|c| c.base_items.len() * core::mem::size_of::<u64>())
            .sum();
        self.src.stored_bytes()
            + self.base_spans.len() * core::mem::size_of::<BaseSpan>()
            + container_bytes
            + self.born_stmts.capacity() * core::mem::size_of::<BornStmt>()
            + self.args.len() * 64
            + self.small_lists.len() * 64
            + self.removed_born_at.len() * 64
    }

    pub(super) fn is_clean(&self) -> bool {
        self.born_stmts.is_empty()
            && self.removed.is_empty()
            && self.args.is_empty()
            && self.small_lists.is_empty()
            && self.container_lists.values().all(|c| !c.dirty)
    }

    /// いま生存している利用者定義線幅の表（削除された `CURVE_STYLE` しか持たなかった線幅は除く）
    pub(super) fn active_widths(&self) -> Vec<Option<f64>> {
        if self.base_widths.is_empty() {
            return Vec::new();
        }
        self.base_widths
            .iter()
            .zip(&self.user_width_counts)
            .filter_map(|(&w, &cnt)| (w.is_none() || cnt > 0).then_some(w))
            .collect()
    }

    pub(super) fn stmt_for_instance(&self, id: u64) -> Option<usize> {
        let stmt = self.instances.get(id)?;
        (!self.removed.contains(&stmt)).then_some(stmt)
    }

    #[inline]
    fn stmt_id(&self, stmt: usize) -> Option<u64> {
        let base_len = self.base_spans.len();
        if stmt < base_len {
            self.base_spans.get(stmt)?.id()
        } else {
            self.born_stmts.get(stmt - base_len).map(|b| b.id)
        }
    }

    fn with_record<R>(&self, stmt: usize, f: impl FnOnce(&Record) -> R) -> Option<R> {
        let base_len = self.base_spans.len();
        if stmt < base_len {
            self.with_stmt_bytes(stmt, |_, rec| f(rec))
        } else {
            self.born_stmts.get(stmt - base_len).map(|b| f(&b.record))
        }
    }

    fn with_value<R>(&self, (stmt, part, at): Slot, f: impl FnOnce(&Value) -> R) -> Option<R> {
        self.with_record(stmt, |rec| {
            Some(f(rec.parts().get(part)?.args().get(at)?))
        })
        .flatten()
    }

    fn with_stmt_bytes<R>(
        &self,
        stmt: usize,
        f: impl FnOnce(RecordSlice<'_>, &Record) -> R,
    ) -> Option<R> {
        let base_len = self.base_spans.len();
        if stmt < base_len {
            let bs = *self.base_spans.get(stmt)?;
            let span = bs.span();
            let stmt_len = span.end.saturating_sub(span.start);
            let mut buf =
                Vec::with_capacity(MINI_P21_HEADER.len() + stmt_len + MINI_P21_FOOTER.len());
            buf.extend_from_slice(MINI_P21_HEADER);
            self.src.append_range(&mut buf, span);
            buf.extend_from_slice(MINI_P21_FOOTER);
            let rec = parse_single_data_record(&buf)?;
            Some(f(
                RecordSlice {
                    base: 0,
                    bytes: &buf,
                },
                &rec,
            ))
        } else {
            let born = self.born_stmts.get(stmt - base_len)?;
            Some(f(
                RecordSlice {
                    base: 0,
                    bytes: &born.parsed_buf,
                },
                &born.record,
            ))
        }
    }

    fn last_alive_stmt(&self) -> Option<usize> {
        let base_len = self.base_spans.len();
        for idx in (0..self.born_stmts.len()).rev() {
            let stmt = base_len + idx;
            if !self.removed.contains(&stmt) {
                return Some(stmt);
            }
        }
        for (idx, entry) in self.base_spans.iter().enumerate().rev() {
            if entry.id().is_some() && !self.removed.contains(&idx) {
                return Some(idx);
            }
        }
        None
    }

    pub(super) fn begin_step(&self) -> P21StepTx {
        let base_len = self.base_spans.len();
        let max_base = self
            .sorted_base_ids
            .iter()
            .rev()
            .find(|&&(_, stmt)| !self.removed.contains(&(stmt as usize)))
            .map_or(0, |&(id, _)| id);
        let max_born = self
            .born_stmts
            .iter()
            .enumerate()
            .filter(|&(idx, _)| !self.removed.contains(&(base_len + idx)))
            .map(|(_, b)| b.id)
            .max()
            .unwrap_or(0);
        let max_id = max_base.max(max_born);
        let next = if max_id == 0 {
            1
        } else {
            max_id.saturating_add(1)
        };
        P21StepTx {
            args: BTreeMap::new(),
            small_lists: BTreeMap::new(),
            container_ops: BTreeMap::new(),
            removed: BTreeSet::new(),
            added: Vec::new(),
            next,
            loose: Vec::new(),
            predefined: BTreeMap::new(),
            added_colors: Vec::new(),
            added_line_types: Vec::new(),
            ref_deltas: BTreeMap::new(),
            removed_last_alive: false,
            added_fonts: Vec::new(),
            added_layers: Vec::new(),
        }
    }

    fn is_removed(&self, tx: &P21StepTx, stmt: usize) -> bool {
        self.removed.contains(&stmt) || tx.removed.contains(&stmt)
    }

    /// 部分の名前の範囲だけを読む。所属の一覧のような長い文でも、
    /// 文全体のページを展開しない。
    fn part(&self, stmt: usize, name: &str) -> Option<usize> {
        let base_len = self.base_spans.len();
        if stmt < base_len {
            let bs = *self.base_spans.get(stmt)?;
            if bs.is_simple_one_part() {
                let span = bs.span();
                let probe_end = span
                    .end
                    .min(span.start.saturating_add(96).saturating_add(name.len()));
                let fast = self.src.with_range(span.start..probe_end, |rs| {
                    let bytes = rs.bytes;
                    let mut i = 0;
                    if *bytes.get(i)? != b'#' {
                        return None;
                    }
                    i += 1;
                    while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                        i += 1;
                    }
                    while bytes.get(i).is_some_and(u8::is_ascii_whitespace) {
                        i += 1;
                    }
                    if *bytes.get(i)? != b'=' {
                        return None;
                    }
                    i += 1;
                    while bytes.get(i).is_some_and(u8::is_ascii_whitespace) {
                        i += 1;
                    }
                    let name_start = i;
                    while bytes
                        .get(i)
                        .is_some_and(|&b| b.is_ascii_alphanumeric() || b == b'_')
                    {
                        i += 1;
                    }
                    if i >= bytes.len() || i == name_start {
                        return None;
                    }
                    Some(
                        bytes
                            .get(name_start..i)?
                            .eq_ignore_ascii_case(name.as_bytes()),
                    )
                });
                if let Some(matched) = fast {
                    return matched.then_some(0);
                }
            }
        }
        self.with_stmt_bytes(stmt, |rs, rec| {
            rec.parts().iter().position(|p| {
                slice_in(rs, p.name()).is_some_and(|n| n.eq_ignore_ascii_case(name.as_bytes()))
            })
        })
        .flatten()
    }

    fn number_at(&self, (stmt, part, at): Slot) -> Option<f64> {
        self.with_stmt_bytes(stmt, |rs, rec| {
            let val = rec.parts().get(part)?.args().get(at)?;
            number_in_slice(rs, val)
        })
        .flatten()
    }

    fn slot(&self, tx: &P21StepTx, id: u64, name: &str, at: usize) -> Option<Slot> {
        let stmt = self.instances.get(id)?;
        if self.is_removed(tx, stmt) {
            return None;
        }
        Some((stmt, self.part(stmt, name)?, at))
    }

    fn small_list(&self, tx: &P21StepTx, slot: Slot) -> Option<Vec<u64>> {
        if let Some(list) = tx.small_lists.get(&slot) {
            return Some(list.clone());
        }
        if let Some(list) = self.small_lists.get(&slot) {
            return Some(list.clone());
        }
        self.with_value(slot, |val| match val {
            Value::List(items) => items
                .iter()
                .map(|item| match item {
                    Value::Ref(id) => Some(*id),
                    _ => None,
                })
                .collect(),
            _ => None,
        })
        .flatten()
    }

    fn reference(&self, tx: &P21StepTx, slot: Slot) -> Option<u64> {
        if let Some(text) = tx.args.get(&slot).or_else(|| self.args.get(&slot)) {
            return text.trim().strip_prefix('#')?.parse::<u64>().ok();
        }
        self.with_value(slot, |val| match val {
            Value::Ref(id) => Some(*id),
            _ => None,
        })
        .flatten()
    }

    fn occurrence(&self, stmt: usize) -> Option<(Slot, Slot)> {
        self.part(stmt, "ANNOTATION_CURVE_OCCURRENCE")
            .or_else(|| self.part(stmt, "ANNOTATION_SYMBOL_OCCURRENCE"))
            .or_else(|| self.part(stmt, "ANNOTATION_TEXT_OCCURRENCE"))?;
        self.with_record(stmt, |rec| {
            let part = self
                .part(stmt, "STYLED_ITEM")
                .or_else(|| (rec.parts().len() == 1).then_some(0))?;
            let count = rec.parts().get(part)?.args().len();
            let at = usize::from(count >= 3);
            Some(((stmt, part, at), (stmt, part, at + 1)))
        })
        .flatten()
    }

    fn alloc_instance(&self, tx: &mut P21StepTx, body: impl Into<Vec<u8>>) -> Option<u64> {
        let id = tx.next;
        tx.next = tx.next.checked_add(1)?;
        tx.added.push((id, body.into()));
        Some(id)
    }

    fn alloc_point(&self, tx: &mut P21StepTx, x: f64, y: f64) -> Option<u64> {
        let body = format!("CARTESIAN_POINT(' ',({},{}))", real(x)?, real(y)?);
        self.alloc_instance(tx, body)
    }

    fn alloc_predefined(
        &self,
        tx: &mut P21StepTx,
        entity: &'static str,
        name: &'static str,
    ) -> Option<(u64, bool)> {
        if let Some(&id) = tx.predefined.get(&(entity, name)) {
            return Some((id, false));
        }
        let id = self.alloc_instance(tx, format!("{entity}('{name}')"))?;
        tx.predefined.insert((entity, name), id);
        Some((id, true))
    }

    fn resolve_color(&self, tx: &mut P21StepTx, code: i64) -> Option<u64> {
        if let Some((&id, _)) = self.codes.colors.iter().find(|(_, known)| **known == code) {
            return Some(id);
        }
        let name = COLORS.get(usize::try_from(code.checked_sub(1)?).ok()?)?;
        let (id, newly_created) =
            self.alloc_predefined(tx, "DRAUGHTING_PRE_DEFINED_COLOUR", name)?;
        if newly_created {
            tx.added_colors.push((id, code));
        }
        Some(id)
    }

    fn resolve_line_type(&self, tx: &mut P21StepTx, code: i64) -> Option<u64> {
        if let Some((&id, _)) = self
            .codes
            .line_types
            .iter()
            .find(|(_, known)| **known == code)
        {
            return Some(id);
        }
        let name = LINE_TYPES.get(usize::try_from(code.checked_sub(1)?).ok()?)?;
        let (id, newly_created) =
            self.alloc_predefined(tx, "DRAUGHTING_PRE_DEFINED_CURVE_FONT", name)?;
        if newly_created {
            tx.added_line_types.push((id, code));
        }
        Some(id)
    }

    fn resolve_width(&self, active_widths: &[Option<f64>], code: i64) -> Option<String> {
        let mm = match usize::try_from(code.checked_sub(1)?).ok()? {
            at if at < WIDTHS.len() => *WIDTHS.get(at)?,
            _ => (*active_widths.get(usize::try_from(code.checked_sub(11)?).ok()?)?)?,
        };
        for &(id, stmt, part) in &self.length_measures {
            if self.removed.contains(&stmt) {
                continue;
            }
            if self.number_at((stmt, part, 0)) == Some(mm) {
                return Some(format!("#{id}"));
            }
        }
        Some(format!("POSITIVE_LENGTH_MEASURE({})", real(mm)?))
    }

    fn build_curve_style(
        &self,
        tx: &mut P21StepTx,
        active_widths: &[Option<f64>],
        was: Option<u64>,
        codes: &[(usize, i64)],
    ) -> Option<u64> {
        let original: Option<[Vec<u8>; 4]> = match was {
            Some(was_id) => {
                let stmt = self.instances.get(was_id)?;
                if self.is_removed(tx, stmt) {
                    return None;
                }
                let part = self.part(stmt, "CURVE_STYLE")?;
                self.with_stmt_bytes(stmt, |rs, rec| {
                    let [v0, v1, v2, v3] = rec.parts().get(part)?.args().first_chunk::<4>()?;
                    let render_one = |val: &Value| {
                        let mut tmp = Vec::new();
                        write_value_slice(rs, val, &mut tmp);
                        tmp
                    };
                    Some([
                        render_one(v0),
                        render_one(v1),
                        render_one(v2),
                        render_one(v3),
                    ])
                })
                .flatten()
                .map(Some)?
            }
            None => None,
        };
        let mut changed: [Option<String>; 4] = Default::default();
        for (at, code) in codes {
            let value = match at {
                1 => format!("#{}", self.resolve_color(tx, *code)?),
                2 => format!("#{}", self.resolve_line_type(tx, *code)?),
                3 => self.resolve_width(active_widths, *code)?,
                _ => continue,
            };
            let dst = match at {
                1 => 3,
                other => *other - 1,
            };
            *changed.get_mut(dst)? = Some(value);
        }
        let mut body = b"CURVE_STYLE(".to_vec();
        for (at, change) in changed.iter().enumerate() {
            if at > 0 {
                body.push(b',');
            }
            if let Some(value) = change {
                body.extend_from_slice(value.as_bytes());
            } else if let Some(values) = &original {
                body.extend_from_slice(values.get(at)?);
            } else if at == 0 {
                body.extend_from_slice(b"' '");
            } else {
                return None;
            }
        }
        body.push(b')');
        let style = self.alloc_instance(tx, body)?;
        self.alloc_instance(tx, format!("PRESENTATION_STYLE_ASSIGNMENT((#{style}))"))
    }

    fn build_circle(&self, tx: &mut P21StepTx, x: f64, y: f64, radius: f64) -> Option<u64> {
        let center = self.alloc_point(tx, x, y)?;
        let placement = self.alloc_instance(tx, format!("AXIS2_PLACEMENT_2D(' ',#{center},$)"))?;
        self.alloc_instance(tx, format!("CIRCLE(' ',#{placement},{})", real(radius)?))
    }

    fn build_geometry(&self, tx: &mut P21StepTx, args: &Arguments) -> Option<u64> {
        let value = |at: usize| args.values.get(at)?.parse::<f64>().ok();
        match args.name {
            "line" => {
                let (x1, y1, x2, y2) = (value(4)?, value(5)?, value(6)?, value(7)?);
                let length = libm::hypot(x2 - x1, y2 - y1);
                if !(length > 0.0 && length.is_finite()) {
                    return None;
                }
                let start = self.alloc_point(tx, x1, y1)?;
                let end = self.alloc_point(tx, x2, y2)?;
                let (dx, dy) = ((x2 - x1) / length, (y2 - y1) / length);
                let direction = self
                    .alloc_instance(tx, format!("DIRECTION(' ',({},{}))", real(dx)?, real(dy)?))?;
                let vector =
                    self.alloc_instance(tx, format!("VECTOR(' ',#{direction},{})", real(length)?))?;
                let line = self.alloc_instance(tx, format!("LINE(' ',#{start},#{vector})"))?;
                self.alloc_instance(
                    tx,
                    format!("TRIMMED_CURVE(' ',#{line},(#{start}),(#{end}),.T.,.CARTESIAN.)"),
                )
            }
            "polyline" => {
                let coordinates = |at: usize| -> Option<Vec<f64>> {
                    let list = args.values.get(at)?;
                    let inner = list.strip_prefix('(')?.strip_suffix(')')?;
                    inner.split(',').map(|item| item.parse().ok()).collect()
                };
                let (xs, ys) = (coordinates(5)?, coordinates(6)?);
                if xs.len() != ys.len() || xs.len() < 2 {
                    return None;
                }
                let mut points = Vec::new();
                for (x, y) in xs.into_iter().zip(ys) {
                    points.push(format!("#{}", self.alloc_point(tx, x, y)?));
                }
                self.alloc_instance(tx, format!("POLYLINE(' ',({}))", points.join(",")))
            }
            "circle" => self.build_circle(tx, value(4)?, value(5)?, value(6)?),
            "arc" => {
                let circle = self.build_circle(tx, value(4)?, value(5)?, value(6)?)?;
                let sense = if args.values.get(7)? == "0" { "T" } else { "F" };
                let start = real(value(8)?.to_radians())?;
                let end = real(value(9)?.to_radians())?;
                self.alloc_instance(
                    tx,
                    format!(
                        "TRIMMED_CURVE(' ',#{circle},(PARAMETER_VALUE({start})),(PARAMETER_VALUE({end})),.{sense}.,.PARAMETER.)"
                    ),
                )
            }
            _ => None,
        }
    }

    fn build_marker(&self, tx: &mut P21StepTx, args: &Arguments) -> Option<u64> {
        let value = |at: usize| args.values.get(at)?.parse::<f64>().ok();
        let (x, y, angle, scale) = (value(2)?, value(3)?, value(5)?, value(6)?);
        let code: usize = args.values.get(4)?.parse().ok()?;
        let name = MARKERS.get(code.checked_sub(1)?)?;
        if scale == 0.0 {
            return None;
        }
        let origin = self.alloc_point(tx, x, y)?;
        let radians = angle.to_radians();
        let direction = self.alloc_instance(
            tx,
            format!(
                "DIRECTION(' ',({},{}))",
                real(libm::cos(radians))?,
                real(libm::sin(radians))?
            ),
        )?;
        let placement = self.alloc_instance(
            tx,
            format!("AXIS2_PLACEMENT_2D(' ',#{origin},#{direction})"),
        )?;
        let scale_s = real(scale)?;
        let target = self.alloc_instance(
            tx,
            format!("SYMBOL_TARGET(' ',#{placement},{scale_s},{scale_s})"),
        )?;
        let marker =
            self.alloc_instance(tx, format!("PRE_DEFINED_POINT_MARKER_SYMBOL('{name}')"))?;
        self.alloc_instance(tx, format!("DEFINED_SYMBOL(' ',#{marker},#{target})"))
    }

    fn build_symbol_colour_style(&self, tx: &mut P21StepTx, code: i64) -> Option<u64> {
        let colour = self.resolve_color(tx, code)?;
        let symbol = self.alloc_instance(tx, format!("SYMBOL_COLOUR(#{colour})"))?;
        self.alloc_instance(tx, format!("SYMBOL_STYLE(' ',#{symbol})"))
    }

    fn build_symbol_style(&self, tx: &mut P21StepTx, code: i64) -> Option<u64> {
        let style = self.build_symbol_colour_style(tx, code)?;
        self.alloc_instance(tx, format!("PRESENTATION_STYLE_ASSIGNMENT((#{style}))"))
    }

    fn container_contains(&self, tx: &P21StepTx, slot: Slot, id: u64) -> Option<bool> {
        let clist = self.container_lists.get(&slot)?;
        if let Some(&op) = tx.container_ops.get(&(slot, id)) {
            return Some(match op {
                StagedContainerOp::Remove => false,
                StagedContainerOp::MoveToEnd => true,
            });
        }
        let in_base = self.membership.in_base(id, slot);
        Some(clist.contains(id, in_base))
    }

    fn container_len_after(&self, tx: &P21StepTx, slot: Slot) -> Option<usize> {
        let clist = self.container_lists.get(&slot)?;
        let mut len = clist.len() as isize;
        let range = (slot, 0)..=(slot, u64::MAX);
        for (&(_, id), &op) in tx.container_ops.range(range) {
            let in_base = self.membership.in_base(id, slot);
            let was_in = clist.contains(id, in_base);
            let mult = if was_in && in_base && !clist.removed_base.contains(&id) {
                clist.base_dups.get(&id).copied().unwrap_or(1) as isize
            } else {
                isize::from(was_in)
            };
            match op {
                StagedContainerOp::Remove => {
                    len -= mult;
                }
                StagedContainerOp::MoveToEnd => {
                    len = len - mult + 1;
                }
            }
        }
        usize::try_from(len).ok()
    }

    fn assign_layer(&self, tx: &mut P21StepTx, id: u64, code: i64) -> Option<()> {
        let target = *self
            .codes
            .layers
            .get(usize::try_from(code.checked_sub(1)?).ok()?)?;
        for &layer_ent in &self.codes.layers {
            let slot = self.slot(tx, layer_ent, "PRESENTATION_LAYER_ASSIGNMENT", 2)?;
            if !self.container_lists.contains_key(&slot) {
                // 文書エンジンで足したレイヤの並びは、バッチと同じく並び全体を書き直す。空にはできないので、用紙に
                // 属さない点を残す
                let mut list = self.small_list(tx, slot)?;
                let had = list.contains(&id);
                list.retain(|item| *item != id);
                if layer_ent == target {
                    list.push(id);
                } else if !had {
                    continue;
                }
                if list.is_empty() {
                    list.push(self.alloc_point(tx, 0.0, 0.0)?);
                }
                tx.small_lists.insert(slot, list);
                continue;
            }
            let had = self.container_contains(tx, slot, id)?;
            let op = if layer_ent == target {
                StagedContainerOp::MoveToEnd
            } else if had {
                StagedContainerOp::Remove
            } else {
                continue;
            };
            tx.container_ops.insert((slot, id), op);
            if self.container_len_after(tx, slot)? == 0 {
                // assigned_items は空にできない。バッチと同じく用紙に属さない点を残す
                let point = self.alloc_point(tx, 0.0, 0.0)?;
                tx.container_ops
                    .insert((slot, point), StagedContainerOp::MoveToEnd);
            }
        }
        Some(())
    }

    /// レイヤの一覧に要素があるか。文書エンジンで足したレイヤの一覧も見る
    fn layer_contains(&self, tx: &P21StepTx, slot: Slot, id: u64) -> Option<bool> {
        if self.container_lists.contains_key(&slot) {
            self.container_contains(tx, slot, id)
        } else {
            Some(self.small_list(tx, slot)?.contains(&id))
        }
    }

    /// レイヤの名前と表示の可否を仮置きし、その実体の番号を返す。`source` がなければレイヤを足す（バッチと同じ書き方）
    pub(super) fn stage_layer(
        &self,
        tx: &mut P21StepTx,
        source: Option<&Ref>,
        layer: &zumen_drawing::Layer,
        cx: &mut Cx,
    ) -> Result<Option<u64>, Error> {
        work(cx, 1 + self.born_stmts.len() as u64, &Ref::default())?;
        Ok((|| {
            let state = layer.state?;
            let name = text::p21_string(&layer.name)?;
            let id = if let Some(source) = source {
                let id = match (source.record(), source.key()) {
                    (Some(record), _) => {
                        self.base_spans.get(usize::try_from(record).ok()?)?.id()?
                    }
                    (None, Some(Key::Instance(id))) => id,
                    _ => return None,
                };
                let stmt = self.instances.get(id)?;
                if self.is_removed(tx, stmt) {
                    return None;
                }
                let part = self.part(stmt, "PRESENTATION_LAYER_ASSIGNMENT")?;
                tx.args.insert((stmt, part, 0), name);
                id
            } else {
                // 用紙に表示しない補助の点で、空でない assigned_items を持つ空レイヤを表す。
                let point = self.alloc_point(tx, 0.0, 0.0)?;
                let id = self.alloc_instance(
                    tx,
                    format!("PRESENTATION_LAYER_ASSIGNMENT({name},'',(#{point}))"),
                )?;
                if let Some((sheet, _)) = self.first_sheet {
                    self.alloc_instance(tx, format!("PRESENTATION_LAYER_USAGE(#{id},#{sheet})"))?;
                }
                tx.added_layers.push(id);
                id
            };
            let mut hidden = false;
            let invisible: Vec<Slot> = self
                .container_lists
                .keys()
                .copied()
                .chain((0..self.born_stmts.len()).map(|at| (self.base_spans.len() + at, 0, 0)))
                .filter_map(|(stmt, _, _)| {
                    if self.is_removed(tx, stmt) {
                        return None;
                    }
                    Some((stmt, self.part(stmt, "INVISIBILITY")?, 0))
                })
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            for slot in invisible {
                if self.container_lists.contains_key(&slot) {
                    if !self.container_contains(tx, slot, id)? {
                        continue;
                    }
                    hidden = true;
                    if state.visible {
                        tx.container_ops
                            .insert((slot, id), StagedContainerOp::Remove);
                        if self.container_len_after(tx, slot)? == 0 {
                            tx.removed.insert(slot.0);
                        }
                    }
                } else {
                    let mut list = self.small_list(tx, slot)?;
                    if !list.contains(&id) {
                        continue;
                    }
                    hidden = true;
                    if state.visible {
                        list.retain(|item| *item != id);
                        if list.is_empty() {
                            tx.removed.insert(slot.0);
                        }
                        tx.small_lists.insert(slot, list);
                    }
                }
            }
            if !state.visible && !hidden {
                self.alloc_instance(tx, format!("INVISIBILITY((#{id}))"))?;
            }
            Some(id)
        })())
    }

    pub(super) fn stage_codes(
        &self,
        tx: &mut P21StepTx,
        active_widths: &[Option<f64>],
        stmt: usize,
        codes: &[(usize, i64)],
        cx: &mut Cx,
    ) -> Result<Option<()>, Error> {
        self.count_codes_work(stmt, codes, active_widths, cx)?;
        Ok((|| {
            let (styles, _) = self.occurrence(stmt)?;
            let id = self.stmt_id(stmt)?;
            for (at, code) in codes {
                if *at == 0 {
                    self.assign_layer(tx, id, *code)?;
                }
            }
            let style: Vec<(usize, i64)> =
                codes.iter().copied().filter(|(at, _)| *at > 0).collect();
            if style.is_empty() {
                return Some(());
            }
            if self.part(stmt, "ANNOTATION_TEXT_OCCURRENCE").is_some() {
                let [(1, code)] = style.as_slice() else {
                    return None;
                };
                return text_color(
                    &mut Staging {
                        state: self,
                        tx: &mut *tx,
                    },
                    styles,
                    *code,
                );
            }
            if self.part(stmt, "ANNOTATION_SYMBOL_OCCURRENCE").is_some() {
                let [(1, code)] = style.as_slice() else {
                    return None;
                };
                let mut list = self.small_list(tx, styles)?;
                let found = list.iter().position(|assignment| {
                    self.slot(tx, *assignment, "PRESENTATION_STYLE_ASSIGNMENT", 0)
                        .and_then(|s| self.small_list(tx, s))
                        .is_some_and(|items| {
                            items
                                .iter()
                                .any(|st| self.slot(tx, *st, "SYMBOL_STYLE", 0).is_some())
                        })
                });
                match found {
                    Some(index) => {
                        let was = *list.get(index)?;
                        let new_sym_style = self.build_symbol_colour_style(tx, *code)?;
                        let was_slot = self.slot(tx, was, "PRESENTATION_STYLE_ASSIGNMENT", 0)?;
                        let mut merged = Vec::new();
                        for item in self.small_list(tx, was_slot)? {
                            let item = if self.slot(tx, item, "SYMBOL_STYLE", 0).is_some() {
                                new_sym_style
                            } else {
                                item
                            };
                            if !merged.contains(&item) {
                                merged.push(item);
                            }
                        }
                        let formatted: Vec<String> =
                            merged.iter().map(|it| format!("#{it}")).collect();
                        let assignment = self.alloc_instance(
                            tx,
                            format!("PRESENTATION_STYLE_ASSIGNMENT(({}))", formatted.join(",")),
                        )?;
                        *list.get_mut(index)? = assignment;
                        tx.loose.push(was);
                    }
                    None => list.push(self.build_symbol_style(tx, *code)?),
                }
                tx.small_lists.insert(styles, list);
                return Some(());
            }

            let mut list = self.small_list(tx, styles)?;
            let (index, was, curve) = list.iter().enumerate().find_map(|(index, assignment)| {
                let s = self.slot(tx, *assignment, "PRESENTATION_STYLE_ASSIGNMENT", 0)?;
                let curve = self
                    .small_list(tx, s)?
                    .into_iter()
                    .find(|st| self.slot(tx, *st, "CURVE_STYLE", 0).is_some())?;
                Some((index, *assignment, curve))
            })?;
            let was_slot = self.slot(tx, was, "PRESENTATION_STYLE_ASSIGNMENT", 0)?;
            if self.small_list(tx, was_slot)?.len() != 1 {
                return None;
            }
            let assignment = self.build_curve_style(tx, active_widths, Some(curve), &style)?;
            *list.get_mut(index)? = assignment;
            tx.small_lists.insert(styles, list);
            tx.loose.push(was);
            Some(())
        })())
    }

    pub(super) fn stage_shape(
        &self,
        tx: &mut P21StepTx,
        stmt: usize,
        args: &Arguments,
        cx: &mut Cx,
    ) -> Result<Option<()>, Error> {
        if let Some(parts_len) = self.with_record(stmt, |rec| rec.parts().len() as u64) {
            work(cx, parts_len, &Ref::default())?;
        }
        count_arguments(args, cx)?;
        if args.name == text::NAME {
            let color = args.values.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
            self.count_codes_work(stmt, &[(1, color)], &[], cx)?;
            return Ok(text_shape(
                &mut Staging {
                    state: self,
                    tx: &mut *tx,
                },
                stmt,
                args,
            ));
        }
        Ok((|| {
            let (_, item) = self.occurrence(stmt)?;
            let was = self.reference(tx, item)?;
            let geometry = if args.name == MARKER {
                self.build_marker(tx, args)?
            } else {
                self.build_geometry(tx, args)?
            };
            tx.args.insert(item, format!("#{geometry}"));
            tx.loose.push(was);
            Some(())
        })())
    }

    pub(super) fn stage_remove(
        &self,
        tx: &mut P21StepTx,
        stmt: usize,
        cx: &mut Cx,
    ) -> Result<Option<()>, Error> {
        if let Some(res) = self.with_record(stmt, |rec| -> Result<(), Error> {
            for part in rec.parts() {
                work(cx, 1, &Ref::default())?;
                count_values(part.args(), cx)?;
            }
            Ok(())
        }) {
            res?;
        }
        Ok((|| {
            let id = self.stmt_id(stmt)?;
            if self.instances.get(id) != Some(stmt) || self.is_removed(tx, stmt) {
                return None;
            }
            if self.non_container_refs.get(id) > 0 {
                return None;
            }
            // 文書エンジンで足したレイヤの並びからも除く（空になる場合は非表示のみ許可＝バッチと同じ）
            for &layer_ent in &self.codes.layers {
                if let Some(slot) = self.slot(tx, layer_ent, "PRESENTATION_LAYER_ASSIGNMENT", 2)
                    && !self.container_lists.contains_key(&slot)
                {
                    let mut list = self.small_list(tx, slot)?;
                    if list.contains(&id) {
                        list.retain(|item| *item != id);
                        if list.is_empty() {
                            return None;
                        }
                        tx.small_lists.insert(slot, list);
                    }
                }
            }
            let slots: Vec<Slot> = self
                .membership
                .current_slots(id)
                .into_iter()
                .filter(|s| !self.is_removed(tx, s.0))
                .collect();
            for &slot in &slots {
                tx.container_ops
                    .insert((slot, id), StagedContainerOp::Remove);
                if self.container_len_after(tx, slot)? == 0 {
                    self.part(slot.0, "INVISIBILITY")?;
                    tx.removed.insert(slot.0);
                }
            }
            tx.removed.insert(stmt);
            let mut outgoing = Vec::new();
            self.collect_stmt_effective_refs(stmt, &mut outgoing);
            tx.loose.extend(outgoing);
            Some(())
        })())
    }

    pub(super) fn stage_symbol(
        &self,
        tx: &mut P21StepTx,
        args: &Arguments,
        definition: &Ref,
        cx: &mut Cx,
    ) -> Result<Option<u64>, Error> {
        count_arguments(args, cx)?;
        work(cx, 32 + self.codes.layers.len() as u64, definition)?;
        Ok((|| {
            let Key::Instance(id) = definition.key()? else {
                return None;
            };
            let stmt = self.stmt_for_instance(id)?;
            self.part(stmt, "DRAUGHTING_SUBFIGURE_REPRESENTATION")?;
            let (_, sheet) = self.first_sheet?;
            self.container_lists.get(&sheet)?;
            let layer = args.values.first()?.parse().ok()?;
            let occurrence = crate::drawing::apply::p21::symbol_occurrence(
                &mut Staging { state: self, tx },
                args,
                id,
            )?;
            tx.container_ops
                .insert((sheet, occurrence), StagedContainerOp::MoveToEnd);
            self.assign_layer(tx, occurrence, layer)?;
            Some(occurrence)
        })())
    }

    pub(super) fn stage_add(
        &self,
        tx: &mut P21StepTx,
        active_widths: &[Option<f64>],
        args: &Arguments,
        cx: &mut Cx,
    ) -> Result<Option<u64>, Error> {
        count_arguments(args, cx)?;
        work(cx, 1 + self.codes.layers.len() as u64, &Ref::default())?;
        Ok((|| {
            let code = |at: usize| args.values.get(at)?.parse::<i64>().ok();
            if args.name == "text_font" {
                let name = text::p21_string(args.values.first()?)?;
                let source = self.alloc_instance(tx, "EXTERNAL_SOURCE(IDENTIFIER('SCADEC'))")?;
                let id = self.alloc_instance(
                    tx,
                    format!("EXTERNALLY_DEFINED_TEXT_FONT(IDENTIFIER({name}),#{source})"),
                )?;
                tx.added_fonts.push(id);
                return Some(id);
            }
            let (_, sheet_slot) = self.first_sheet?;
            self.container_lists.get(&sheet_slot)?;
            if args.name == text::NAME {
                let mut staging = Staging {
                    state: self,
                    tx: &mut *tx,
                };
                let literal = text_literal(&mut staging, args)?;
                let style = text_style(&mut staging, args, code(1)?, None)?;
                let assignment =
                    self.alloc_instance(tx, format!("PRESENTATION_STYLE_ASSIGNMENT((#{style}))"))?;
                let id = self.alloc_instance(tx, format!("(ANNOTATION_OCCURRENCE()ANNOTATION_TEXT_OCCURRENCE()DRAUGHTING_ANNOTATION_OCCURRENCE()GEOMETRIC_REPRESENTATION_ITEM()REPRESENTATION_ITEM('')STYLED_ITEM((#{assignment}),#{literal}))"))?;
                tx.container_ops
                    .insert((sheet_slot, id), StagedContainerOp::MoveToEnd);
                self.assign_layer(tx, id, code(0)?)?;
                return Some(id);
            }
            if args.name == MARKER {
                let (layer, color) = (code(0)?, code(1)?);
                let symbol = self.build_marker(tx, args)?;
                let assignment = self.build_symbol_style(tx, color)?;
                let id = self.alloc_instance(tx, marker_occurrence(assignment, symbol))?;
                tx.container_ops
                    .insert((sheet_slot, id), StagedContainerOp::MoveToEnd);
                self.assign_layer(tx, id, layer)?;
                return Some(id);
            }
            let (layer, color, line_type, width) = (code(0)?, code(1)?, code(2)?, code(3)?);
            let geometry = self.build_geometry(tx, args)?;
            let font = self.resolve_line_type(tx, line_type)?;
            let colour = self.resolve_color(tx, color)?;
            let width_s = self.resolve_width(active_widths, width)?;
            let style =
                self.alloc_instance(tx, format!("CURVE_STYLE(' ',#{font},{width_s},#{colour})"))?;
            let assignment =
                self.alloc_instance(tx, format!("PRESENTATION_STYLE_ASSIGNMENT((#{style}))"))?;
            let id = self.alloc_instance(
                tx,
                format!("ANNOTATION_CURVE_OCCURRENCE(' ',(#{assignment}),#{geometry})"),
            )?;
            tx.container_ops
                .insert((sheet_slot, id), StagedContainerOp::MoveToEnd);
            self.assign_layer(tx, id, layer)?;
            Some(id)
        })())
    }

    fn count_codes_work(
        &self,
        stmt: usize,
        codes: &[(usize, i64)],
        active_widths: &[Option<f64>],
        cx: &mut Cx,
    ) -> Result<(), Error> {
        if let Some(parts_len) = self.with_record(stmt, |rec| rec.parts().len() as u64) {
            work(cx, parts_len, &Ref::default())?;
        }
        if codes.iter().any(|(at, _)| *at == 0) {
            work(cx, 1 + self.codes.layers.len() as u64 * 2, &Ref::default())?;
        }
        if codes.iter().any(|(at, _)| *at > 0) {
            work(cx, 4, &Ref::default())?;
            if let Some((_, code)) = codes.iter().find(|(at, _)| *at == 3) {
                let valid = code
                    .checked_sub(1)
                    .and_then(|at| usize::try_from(at).ok())
                    .and_then(|at| {
                        if at < WIDTHS.len() {
                            WIDTHS.get(at).copied()
                        } else {
                            code.checked_sub(11)
                                .and_then(|at| usize::try_from(at).ok())
                                .and_then(|at| active_widths.get(at).copied().flatten())
                        }
                    });
                if valid.is_some() {
                    for &(_, l_stmt, l_part) in &self.length_measures {
                        work(cx, 1, &Ref::default())?;
                        if let Some(res) =
                            self.with_value((l_stmt, l_part, 0), |val| -> Result<(), Error> {
                                count_values(core::slice::from_ref(val), cx)?;
                                count_number(val, cx)?;
                                Ok(())
                            })
                        {
                            res?;
                            if self.number_at((l_stmt, l_part, 0)) == valid {
                                break;
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn collect_slot_effective_refs(&self, slot: Slot, out: &mut Vec<u64>) {
        if let Some(text) = self.args.get(&slot) {
            out.extend(scan(text.as_bytes()));
            return;
        }
        if let Some(list) = self.small_lists.get(&slot) {
            out.extend_from_slice(list);
            return;
        }
        if let Some(clist) = self.container_lists.get(&slot) {
            for &id in &clist.base_items {
                if !clist.removed_base.contains(&id) {
                    out.push(id);
                }
            }
            out.extend(clist.tail_by_seq.values().copied());
            return;
        }
        self.with_value(slot, |val| {
            collect(core::slice::from_ref(val), out);
        });
    }

    fn collect_stmt_effective_refs(&self, stmt: usize, out: &mut Vec<u64>) {
        let Some(arg_counts): Option<Vec<usize>> = self.with_record(stmt, |rec| {
            rec.parts().iter().map(|part| part.args().len()).collect()
        }) else {
            return;
        };
        for (p_idx, len) in arg_counts.into_iter().enumerate() {
            for at in 0..len {
                self.collect_slot_effective_refs((stmt, p_idx, at), out);
            }
        }
    }

    /// どこからも指されなくなった幾何と見え方の実体を回収し、`tx.ref_deltas` を確定する
    pub(super) fn collect_garbage(&self, tx: &mut P21StepTx, cx: &mut Cx) -> Result<(), Error> {
        work(cx, 2, &Ref::default())?;
        let last_alive_before = self.last_alive_stmt();
        let mut deltas: BTreeMap<u64, i64> = BTreeMap::new();

        for &stmt in &tx.removed {
            if self.removed.contains(&stmt) {
                continue;
            }
            work(cx, 1, &Ref::default())?;
            let mut refs = Vec::new();
            self.collect_stmt_effective_refs(stmt, &mut refs);
            work(cx, refs.len() as u64, &Ref::default())?;
            for id in refs {
                *deltas.entry(id).or_default() -= 1;
            }
        }

        let modified_non_container: BTreeSet<Slot> = tx
            .args
            .keys()
            .chain(tx.small_lists.keys())
            .copied()
            .filter(|(stmt, _, _)| !self.is_removed(tx, *stmt))
            .collect();

        for slot in modified_non_container {
            work(cx, 1, &Ref::default())?;
            let mut old_refs = Vec::new();
            self.collect_slot_effective_refs(slot, &mut old_refs);
            for id in old_refs {
                *deltas.entry(id).or_default() -= 1;
            }
            if let Some(text) = tx.args.get(&slot) {
                let new_refs = scan(text.as_bytes());
                work(cx, 1 + new_refs.len() as u64, &Ref::default())?;
                for id in new_refs {
                    *deltas.entry(id).or_default() += 1;
                }
            } else if let Some(list) = tx.small_lists.get(&slot) {
                work(cx, 1 + list.len() as u64, &Ref::default())?;
                for &id in list {
                    *deltas.entry(id).or_default() += 1;
                }
            }
        }

        for (&(slot, id), &op) in &tx.container_ops {
            if self.is_removed(tx, slot.0) {
                continue;
            }
            let Some(clist) = self.container_lists.get(&slot) else {
                continue;
            };
            let in_base = self.membership.in_base(id, slot);
            let was_count = if clist.tail_seq_of.contains_key(&id) {
                1_i64
            } else if in_base && !clist.removed_base.contains(&id) {
                i64::from(clist.base_dups.get(&id).copied().unwrap_or(1))
            } else {
                0
            };
            let now_count = match op {
                StagedContainerOp::Remove => 0,
                StagedContainerOp::MoveToEnd => 1,
            };
            if now_count != was_count {
                *deltas.entry(id).or_default() += now_count - was_count;
            }
        }

        for (_, body) in &tx.added {
            work(cx, 1 + body.len() as u64, &Ref::default())?;
            let refs = scan(body);
            work(cx, refs.len() as u64, &Ref::default())?;
            for id in refs {
                *deltas.entry(id).or_default() += 1;
            }
        }

        while let Some(id) = tx.loose.pop() {
            work(cx, 1, &Ref::default())?;
            let Some(stmt) = self.instances.get(id) else {
                continue;
            };
            if self.is_removed(tx, stmt) {
                continue;
            }
            let (is_garbage, children_res) = self
                .with_stmt_bytes(stmt, |rs, rec| -> Result<(bool, Vec<u64>), Error> {
                    let g = rec.parts().len() == 1
                        && rec
                            .parts()
                            .first()
                            .and_then(|p| slice_in(rs, p.name()))
                            .is_some_and(|n| {
                                GARBAGE.iter().any(|g| n.eq_ignore_ascii_case(g.as_bytes()))
                            });
                    let effective = (self.ref_counts.get(id) as i64)
                        .saturating_add(deltas.get(&id).copied().unwrap_or(0));
                    if !g || effective > 0 {
                        return Ok((false, Vec::new()));
                    }
                    let mut children = Vec::new();
                    for part in rec.parts() {
                        work(cx, 1, &Ref::default())?;
                        count_values(part.args(), cx)?;
                        collect(part.args(), &mut children);
                    }
                    Ok((true, children))
                })
                .transpose()?
                .unwrap_or((false, Vec::new()));
            if !is_garbage {
                continue;
            }
            tx.removed.insert(stmt);
            for child in children_res {
                work(cx, 1, &Ref::default())?;
                *deltas.entry(child).or_default() -= 1;
                tx.loose.push(child);
            }
        }

        tx.removed_last_alive =
            !tx.added.is_empty() && last_alive_before.is_some_and(|s| tx.removed.contains(&s));
        tx.ref_deltas = deltas.into_iter().filter(|(_, d)| *d != 0).collect();
        Ok(())
    }

    fn render_stmt_with_tx(&self, tx: Option<&P21StepTx>, stmt: usize) -> Option<Vec<u8>> {
        self.with_stmt_bytes(stmt, |rs, rec| {
            let nl = self.newline.as_bytes();
            let mut out = format!("#{}=", rec.id()?).into_bytes();
            let complex = rec.form() == Form::Complex;
            if complex {
                out.push(b'(');
                out.extend_from_slice(nl);
            }
            for (p_idx, part) in rec.parts().iter().enumerate() {
                out.extend_from_slice(slice_in(rs, part.name())?);
                out.push(b'(');
                for (at, val) in part.args().iter().enumerate() {
                    if at > 0 {
                        out.push(b',');
                    }
                    let slot = (stmt, p_idx, at);
                    if let Some(text) = tx
                        .and_then(|t| t.args.get(&slot))
                        .or_else(|| self.args.get(&slot))
                    {
                        out.extend_from_slice(text.as_bytes());
                    } else if let Some(list) = tx
                        .and_then(|t| t.small_lists.get(&slot))
                        .or_else(|| self.small_lists.get(&slot))
                    {
                        let items: Vec<String> = list.iter().map(|id| format!("#{id}")).collect();
                        out.extend_from_slice(format!("({})", items.join(",")).as_bytes());
                    } else if let Some(clist) = self.container_lists.get(&slot)
                        && clist.dirty
                    {
                        clist.write_rendered(&mut out);
                    } else {
                        write_value_slice(rs, val, &mut out);
                    }
                }
                out.push(b')');
                if complex {
                    out.extend_from_slice(nl);
                }
            }
            if complex {
                out.push(b')');
            }
            out.push(b';');
            Some(out)
        })
        .flatten()
    }

    /// 仮置き中の表記実体（`occ_id`）とその下流参照だけを小さな P21 構造に組んで [`FeatureRecord`] に変換する
    pub(super) fn parse_staged_occurrence(
        &self,
        tx: &P21StepTx,
        occ_id: u64,
        active_widths: &[Option<f64>],
        record_index: usize,
        cx: &mut Cx,
    ) -> Result<Option<FeatureRecord>, Error> {
        let mut layer_code = 0_i64;
        for (idx, &layer_ent) in self.codes.layers.iter().enumerate() {
            if let Some(slot) = self.slot(tx, layer_ent, "PRESENTATION_LAYER_ASSIGNMENT", 2)
                && self.layer_contains(tx, slot, occ_id) == Some(true)
            {
                layer_code = (idx + 1) as i64;
                break;
            }
        }

        let mut effective_codes = self.codes.clone();
        for &(cid, ccode) in &tx.added_colors {
            effective_codes.colors.insert(cid, ccode);
        }
        for &(lid, lcode) in &tx.added_line_types {
            effective_codes.line_types.insert(lid, lcode);
        }
        effective_codes.fonts.extend_from_slice(&tx.added_fonts);

        // 足した文は `alloc_instance` が番号の小さい順に積むので、二分探索で引く。呼ぶたびに索引を作ると、
        // 1 回の apply で足す要素の数の 2 乗の仕事になる
        let added = |id: u64| {
            tx.added
                .binary_search_by_key(&id, |(added, _)| *added)
                .ok()
                .and_then(|at| tx.added.get(at))
                .map(|(_, body)| body.as_slice())
        };

        let mut visited = BTreeSet::new();
        let mut queue = vec![occ_id];
        let mut stmts_bytes: Vec<(u64, Vec<u8>)> = Vec::new();

        while let Some(cur_id) = queue.pop() {
            if !visited.insert(cur_id) {
                continue;
            }
            work(cx, 1, &Ref::default())?;
            if let Some(body) = added(cur_id) {
                let mut line = format!("#{cur_id}=").into_bytes();
                line.extend_from_slice(body);
                line.push(b';');
                let child_refs = scan(body);
                for child in child_refs {
                    if !visited.contains(&child) {
                        queue.push(child);
                    }
                }
                stmts_bytes.push((cur_id, line));
            } else if let Some(stmt) = self.instances.get(cur_id)
                && !self.is_removed(tx, stmt)
                && let Some(rendered) = self.render_stmt_with_tx(Some(tx), stmt)
            {
                let child_refs = scan(&rendered);
                for child in child_refs {
                    if child != cur_id && !visited.contains(&child) {
                        queue.push(child);
                    }
                }
                stmts_bytes.push((cur_id, rendered));
            }
        }

        stmts_bytes.sort_by_key(|(id, _)| *id);
        let body_len: usize = stmts_bytes.iter().map(|(_, b)| b.len() + 1).sum();
        let mut mini = Vec::with_capacity(MINI_P21_HEADER.len() + body_len + MINI_P21_FOOTER.len());
        mini.extend_from_slice(MINI_P21_HEADER);
        for (i, (_, line)) in stmts_bytes.into_iter().enumerate() {
            if i > 0 {
                mini.push(b'\n');
            }
            mini.extend_from_slice(&line);
        }
        mini.extend_from_slice(MINI_P21_FOOTER);

        let user_widths: Vec<f64> = active_widths.iter().copied().flatten().collect();
        quietly(cx, |cx| {
            let exchange = zumen_step::read(&mini, &DIALECT, cx)?;
            let mini_file = SxfFile::from_parts(mini, Mode::P21, exchange.records);
            single_occurrence_feature(
                &mini_file,
                occ_id,
                layer_code,
                &effective_codes,
                &user_widths,
                record_index,
                cx,
            )
        })
    }

    pub(super) fn has_surviving_id(&self, tx: &P21StepTx, id: u64) -> bool {
        if tx.added.iter().any(|(aid, _)| *aid == id) {
            return true;
        }
        let mut count = self.alive_id_counts.get(id);
        for &stmt in &tx.removed {
            if !self.removed.contains(&stmt) && self.stmt_id(stmt) == Some(id) {
                count = count.saturating_sub(1);
            }
        }
        count > 0
    }

    pub(super) fn commit_step(&mut self, tx: P21StepTx, cx: &mut Cx) -> Result<P21Patch, Error> {
        let mut patch = P21Patch::default();

        // 1. 新規追加文を一括パースして `BornStmt` にする
        if !tx.added.is_empty() {
            let total_body: usize = tx.added.iter().map(|(_, b)| b.len() + 24).sum();
            let mut buf =
                Vec::with_capacity(MINI_P21_HEADER.len() + total_body + MINI_P21_FOOTER.len());
            buf.extend_from_slice(MINI_P21_HEADER);
            for (i, (id, body)) in tx.added.iter().enumerate() {
                if i > 0 {
                    buf.push(b'\n');
                }
                buf.extend_from_slice(format!("#{id}=").as_bytes());
                buf.extend_from_slice(body);
                buf.push(b';');
            }
            buf.extend_from_slice(MINI_P21_FOOTER);
            let exchange = quietly(cx, |cx| zumen_step::read(&buf, &DIALECT, cx))?;
            let parsed_buf: Arc<[u8]> = Arc::from(buf);
            let inst_records: Vec<Record> = exchange
                .records
                .into_iter()
                .filter(|r| r.id().is_some())
                .collect();
            if inst_records.len() != tx.added.len() {
                return Err(Error::Rejected);
            }
            for (idx, ((id, body), record)) in tx.added.into_iter().zip(inst_records).enumerate() {
                let stmt_idx = self.base_spans.len() + self.born_stmts.len();
                let prev = self.instances.get(id);
                let prev_instance =
                    if prev.is_none() || prev.is_some_and(|old| self.removed.contains(&old)) {
                        self.instances.set(id, Some(stmt_idx));
                        Some(prev)
                    } else {
                        None
                    };
                let born = BornStmt {
                    id,
                    body,
                    parsed_buf: Arc::clone(&parsed_buf),
                    record,
                    extra_leading_nl: idx == 0 && tx.removed_last_alive,
                    prev_instance,
                };
                self.alive_id_counts.add(id);
                self.note_stmt_aux_added(stmt_idx, &born.parsed_buf, &born.record);
                self.born_stmts.push(born.clone());
                patch.added_stmts.push(born);
            }
        }

        // 2. 削除された文（ガベージ回収分を含む）
        for stmt in tx.removed {
            if self.removed.insert(stmt) {
                self.note_removed_born_at(stmt);
                self.note_stmt_removed_delta(stmt, true);
                patch.removed_stmts.push(stmt);
            }
        }

        // 3. スカラー引数と小リストの書き換え
        for (slot, after) in tx.args {
            let before = self.args.insert(slot, after.clone());
            patch.arg_diffs.push((slot, before, after));
        }
        for (slot, after) in tx.small_lists {
            let before = self.small_lists.insert(slot, after.clone());
            patch.small_list_diffs.push((slot, before, after));
        }

        // 4. コンテナーの要素列の差分適用
        for ((slot, id), op) in tx.container_ops {
            let in_base = self.membership.in_base(id, slot);
            let push_after_remove = matches!(op, StagedContainerOp::MoveToEnd);
            if let Some(clist) = self.container_lists.get_mut(&slot) {
                let snap = clist.apply_op(id, in_base, push_after_remove);
                self.membership.set_current(id, slot, push_after_remove);
                patch.container_ops.push((slot, id, in_base, snap));
            }
        }

        // 5. 参照カウント・既定義色・既定義線種の更新
        for (id, delta) in tx.ref_deltas {
            apply_ref_delta(&mut self.ref_counts, id, delta);
            patch.ref_deltas.push((id, delta));
        }
        for (cid, ccode) in tx.added_colors {
            self.codes.colors.insert(cid, ccode);
            patch.added_colors.push((cid, ccode));
        }
        for (lid, lcode) in tx.added_line_types {
            self.codes.line_types.insert(lid, lcode);
            patch.added_line_types.push((lid, lcode));
        }
        self.codes.fonts.extend_from_slice(&tx.added_fonts);
        self.codes.layers.extend_from_slice(&tx.added_layers);
        patch.added_fonts = tx.added_fonts;
        patch.added_layers = tx.added_layers;

        Ok(patch)
    }

    /// 足した文を消したときの、足した文の数（同じ手で足した文を含む）を覚える
    fn note_removed_born_at(&mut self, stmt: usize) {
        if stmt >= self.base_spans.len() {
            self.removed_born_at.insert(stmt, self.born_stmts.len());
        }
    }

    pub(super) fn revert_patch(&mut self, patch: &P21Patch) {
        let fonts = self
            .codes
            .fonts
            .len()
            .saturating_sub(patch.added_fonts.len());
        self.codes.fonts.truncate(fonts);
        let layers = self
            .codes
            .layers
            .len()
            .saturating_sub(patch.added_layers.len());
        self.codes.layers.truncate(layers);
        for (lid, _) in patch.added_line_types.iter().rev() {
            self.codes.line_types.remove(lid);
        }
        for (cid, _) in patch.added_colors.iter().rev() {
            self.codes.colors.remove(cid);
        }
        for &(id, delta) in patch.ref_deltas.iter().rev() {
            apply_ref_delta(&mut self.ref_counts, id, -delta);
        }
        for (slot, id, in_base, snap) in patch.container_ops.iter().rev() {
            if let Some(clist) = self.container_lists.get_mut(slot) {
                clist.revert_op(*id, *in_base, snap);
                let now_present = clist.contains(*id, *in_base);
                self.membership.set_current(*id, *slot, now_present);
            }
        }
        for (slot, before, _) in patch.small_list_diffs.iter().rev() {
            match before {
                Some(prev) => {
                    self.small_lists.insert(*slot, prev.clone());
                }
                None => {
                    self.small_lists.remove(slot);
                }
            }
        }
        for (slot, before, _) in patch.arg_diffs.iter().rev() {
            match before {
                Some(prev) => {
                    self.args.insert(*slot, prev.clone());
                }
                None => {
                    self.args.remove(slot);
                }
            }
        }
        for &stmt in patch.removed_stmts.iter().rev() {
            if self.removed.remove(&stmt) {
                self.removed_born_at.remove(&stmt);
                self.note_stmt_removed_delta(stmt, false);
            }
        }
        for _ in 0..patch.added_stmts.len() {
            if let Some(born) = self.born_stmts.pop() {
                let stmt_idx = self.base_spans.len() + self.born_stmts.len();
                self.note_stmt_aux_unadded(stmt_idx, &born.parsed_buf, &born.record);
                if let Some(prev) = born.prev_instance {
                    self.instances.set(born.id, prev);
                }
                self.alive_id_counts.sub(born.id);
            }
        }
    }

    pub(super) fn reapply_patch(&mut self, patch: &P21Patch) {
        for born in &patch.added_stmts {
            let stmt_idx = self.base_spans.len() + self.born_stmts.len();
            if born.prev_instance.is_some() {
                self.instances.set(born.id, Some(stmt_idx));
            }
            self.alive_id_counts.add(born.id);
            self.note_stmt_aux_added(stmt_idx, &born.parsed_buf, &born.record);
            self.born_stmts.push(born.clone());
        }
        for &stmt in &patch.removed_stmts {
            if self.removed.insert(stmt) {
                self.note_removed_born_at(stmt);
                self.note_stmt_removed_delta(stmt, true);
            }
        }
        for (slot, _, after) in &patch.arg_diffs {
            self.args.insert(*slot, after.clone());
        }
        for (slot, _, after) in &patch.small_list_diffs {
            self.small_lists.insert(*slot, after.clone());
        }
        for (slot, id, in_base, snap) in &patch.container_ops {
            if let Some(clist) = self.container_lists.get_mut(slot) {
                clist.reapply_op(*id, *in_base, snap);
                let now_present = clist.contains(*id, *in_base);
                self.membership.set_current(*id, *slot, now_present);
            }
        }
        for &(id, delta) in &patch.ref_deltas {
            apply_ref_delta(&mut self.ref_counts, id, delta);
        }
        for &(cid, ccode) in &patch.added_colors {
            self.codes.colors.insert(cid, ccode);
        }
        for &(lid, lcode) in &patch.added_line_types {
            self.codes.line_types.insert(lid, lcode);
        }
        self.codes.fonts.extend_from_slice(&patch.added_fonts);
        self.codes.layers.extend_from_slice(&patch.added_layers);
    }

    fn note_stmt_aux_added(&mut self, stmt_idx: usize, bytes: &[u8], rec: &Record) {
        for part in rec.parts() {
            for val in part.args() {
                for_each_ref(core::slice::from_ref(val), &mut |rid| {
                    self.non_container_refs.add(rid);
                });
            }
        }
        let rs = RecordSlice { base: 0, bytes };
        if !self.base_widths.is_empty()
            && let Some(id) = rec.id()
            && self.instances.get(id) == Some(stmt_idx)
            && let Some(mm) = self.stmt_curve_style_mm(rs, rec)
            && !WIDTHS.iter().any(|w| (w - mm).abs() < 1e-6)
            && let Some(pos) = self.base_widths.iter().position(|w| *w == Some(mm))
            && let Some(slot) = self.user_width_counts.get_mut(pos)
        {
            *slot = slot.saturating_add(1);
        }
    }

    fn note_stmt_aux_unadded(&mut self, stmt_idx: usize, bytes: &[u8], rec: &Record) {
        for part in rec.parts() {
            for val in part.args() {
                for_each_ref(core::slice::from_ref(val), &mut |rid| {
                    self.non_container_refs.sub(rid);
                });
            }
        }
        let rs = RecordSlice { base: 0, bytes };
        if !self.base_widths.is_empty()
            && let Some(id) = rec.id()
            && self.instances.get(id) == Some(stmt_idx)
            && let Some(mm) = self.stmt_curve_style_mm(rs, rec)
            && !WIDTHS.iter().any(|w| (w - mm).abs() < 1e-6)
            && let Some(pos) = self.base_widths.iter().position(|w| *w == Some(mm))
            && let Some(slot) = self.user_width_counts.get_mut(pos)
        {
            *slot = slot.saturating_sub(1);
        }
    }

    fn note_stmt_removed_delta(&mut self, stmt: usize, removing: bool) {
        let Some((id_opt, container_slot, mm_opt, rec_clone)) =
            self.with_stmt_bytes(stmt, |rs, rec| {
                let c_slot = CONTAINERS.iter().find_map(|(cname, cat)| {
                    let p_idx = rec.parts().iter().position(|p| {
                        slice_in(rs, p.name())
                            .is_some_and(|n| n.eq_ignore_ascii_case(cname.as_bytes()))
                    })?;
                    Some((stmt, p_idx, *cat))
                });
                let mm = if !self.base_widths.is_empty()
                    && let Some(id) = rec.id()
                    && self.instances.get(id) == Some(stmt)
                {
                    self.stmt_curve_style_mm(rs, rec)
                } else {
                    None
                };
                (rec.id(), c_slot, mm, rec.clone())
            })
        else {
            return;
        };
        if let Some(id) = id_opt {
            if removing {
                self.alive_id_counts.sub(id);
            } else {
                self.alive_id_counts.add(id);
            }
        }

        for (p_idx, part) in rec_clone.parts().iter().enumerate() {
            for (at, val) in part.args().iter().enumerate() {
                let slot = (stmt, p_idx, at);
                if Some(slot) == container_slot && self.container_lists.contains_key(&slot) {
                    continue;
                }
                for_each_ref(core::slice::from_ref(val), &mut |rid| {
                    if removing {
                        self.non_container_refs.sub(rid);
                    } else {
                        self.non_container_refs.add(rid);
                    }
                });
            }
        }

        if let Some(mm) = mm_opt
            && !WIDTHS.iter().any(|w| (w - mm).abs() < 1e-6)
            && let Some(pos) = self.base_widths.iter().position(|w| *w == Some(mm))
            && let Some(slot) = self.user_width_counts.get_mut(pos)
        {
            if removing {
                *slot = slot.saturating_sub(1);
            } else {
                *slot = slot.saturating_add(1);
            }
        }
    }

    fn stmt_curve_style_mm(&self, rs: RecordSlice<'_>, rec: &Record) -> Option<f64> {
        let part = rec.parts().iter().find(|p| {
            slice_in(rs, p.name()).is_some_and(|n| n.eq_ignore_ascii_case(b"CURVE_STYLE"))
        })?;
        let arg = part.args().get(2)?;
        match arg {
            Value::Ref(mid) => {
                let m_stmt = self.instances.get(*mid)?;
                let m_part = self.part(m_stmt, "LENGTH_MEASURE_WITH_UNIT")?;
                self.number_at((m_stmt, m_part, 0))
            }
            _ => number_in_slice(rs, arg),
        }
    }

    pub(super) fn diagnostic_current(
        &self,
        event: &Diagnostic,
        cx: &mut Cx<'_>,
    ) -> Result<bool, Error> {
        let Some(record) = event
            .places()
            .first()
            .and_then(Ref::record)
            .and_then(|record| usize::try_from(record).ok())
        else {
            return Ok(true);
        };
        let Some(zumen_base::Value::UInt(id)) = event.param("id") else {
            return Ok(true);
        };
        if event.code() == codes::SXF_P21_REFERENCE_MISSING {
            if self
                .instances
                .get(*id)
                .is_some_and(|record| !self.removed.contains(&record))
            {
                return Ok(false);
            }
            let Some(res) = self.with_record(record, |statement| -> Result<bool, Error> {
                for (part_index, part) in statement.parts().iter().enumerate() {
                    work(cx, 1, &Ref::at_record(record as u64))?;
                    for (argument, value) in part.args().iter().enumerate() {
                        let slot = (record, part_index, argument);
                        work(cx, 1, &Ref::at_record(record as u64))?;
                        let present = if let Some(text) = self.args.get(&slot) {
                            work(cx, text.len() as u64, &Ref::default())?;
                            cx.check(
                                zumen_base::Kind::DecodedBytes,
                                (text.len() as u64).saturating_mul(16),
                            )
                            .map_err(|stop| {
                                cx.report(stop.to_diagnostic());
                                Error::Stopped(stop)
                            })?;
                            scan(text.as_bytes()).contains(id)
                        } else if let Some(list) = self.small_lists.get(&slot) {
                            work(cx, list.len() as u64, &Ref::default())?;
                            list.contains(id)
                        } else {
                            count_values(core::slice::from_ref(value), cx)?;
                            let mut in_base = false;
                            for_each_ref(core::slice::from_ref(value), &mut |reference| {
                                in_base |= reference == *id
                            });
                            self.container_lists
                                .get(&slot)
                                .map_or(in_base, |list| list.contains(*id, in_base))
                        };
                        if present {
                            return Ok(true);
                        }
                    }
                }
                Ok(false)
            }) else {
                return Ok(false);
            };
            return res;
        }
        if event.code() == codes::SXF_P21_LAYER_MEMBER_DROPPED {
            let containers = self.membership.current_slots(*id);
            if containers.is_empty() {
                return Ok(false);
            }
            let mut assigned = false;
            for layer in &self.codes.layers {
                work(cx, 1, &Ref::at_record(record as u64))?;
                let Some(statement) = self.instances.get(*layer) else {
                    continue;
                };
                work(cx, containers.len() as u64, &Ref::default())?;
                if containers.iter().any(|slot| slot.0 == statement) {
                    if statement == record {
                        return Ok(assigned);
                    }
                    assigned = true;
                }
            }
            return Ok(false);
        }
        Ok(true)
    }

    pub(super) fn source_map(&self, cx: &mut Cx<'_>) -> Result<SourceMap, Error> {
        work(
            cx,
            self.removed.len().saturating_add(self.born_stmts.len()) as u64,
            &Ref::default(),
        )?;
        let base_len = self.base_spans.len();
        SourceMap::build(
            self.removed.range(..base_len).map(|record| *record as u64),
            self.last_base_instance
                .as_ref()
                .map(|(record, _, _)| (*record as u64).saturating_add(1)),
            self.born_stmts
                .iter()
                .enumerate()
                .filter(|(index, _)| !self.removed.contains(&base_len.saturating_add(*index)))
                .map(|(_, statement)| statement.id),
            cx,
        )
    }

    pub(super) fn save(&self, cx: &mut Cx) -> Result<Vec<u8>, Error> {
        if self.is_clean() {
            work(cx, 1 + self.src.len() as u64 / 1024, &Ref::default())?;
            let mut out = Vec::with_capacity(self.src.len());
            self.src.append_range(&mut out, 0..self.src.len());
            return Ok(out);
        }

        let base_len = self.base_spans.len();
        let mut patches: Vec<(Range<usize>, Vec<u8>)> = Vec::new();

        for &stmt in &self.removed {
            if stmt < base_len
                && let Some(entry) = self.base_spans.get(stmt)
            {
                work(cx, 1, &Ref::default())?;
                let span = entry.span();
                patches.push((
                    span.start..line_end_in_source(&self.src, span.end),
                    Vec::new(),
                ));
            }
        }

        let mut rewritten_base: BTreeSet<usize> = self
            .args
            .keys()
            .chain(self.small_lists.keys())
            .map(|(s, _, _)| *s)
            .filter(|&s| s < base_len && !self.removed.contains(&s))
            .collect();
        for (&(s, _, _), clist) in &self.container_lists {
            if clist.dirty && s < base_len && !self.removed.contains(&s) {
                rewritten_base.insert(s);
            }
        }

        for stmt in rewritten_base {
            let Some(entry) = self.base_spans.get(stmt) else {
                return Err(Error::Rejected);
            };
            let span = entry.span();
            work(
                cx,
                1 + span.end.saturating_sub(span.start) as u64 / 64,
                &Ref::default(),
            )?;
            let Some(rendered) = self.render_stmt_with_tx(None, stmt) else {
                return Err(Error::Rejected);
            };
            patches.push((span, rendered));
        }

        // 消した文の前の空行は今までの経路と同じく残す。消したときに後ろに残っていた文があれば、その文の前に
        // 移す。なければブロックの終わりに残り、その後に足した文は最後の実体の直後（空行の前）に入る。
        // 空行は「消した手の後の足した文の数」ごとにまとめて運ぶ
        let mut surviving_born: Vec<(usize, &BornStmt, usize)> = Vec::new();
        let mut carried: BTreeMap<usize, usize> = BTreeMap::new();
        let mut blank_lines = 0_usize;
        for (index, born) in self.born_stmts.iter().enumerate() {
            work(cx, 1 + carried.len() as u64 / 64, &Ref::default())?;
            let stmt = base_len + index;
            // この文より前に消えた空行は、この文がまだないときに消えたので、ブロックの終わりに残る
            let later = carried.split_off(&index.saturating_add(1));
            blank_lines = carried
                .values()
                .fold(blank_lines, |sum, n| sum.saturating_add(*n));
            carried = later;
            let own = usize::from(born.extra_leading_nl);
            if self.removed.contains(&stmt) {
                let at = self
                    .removed_born_at
                    .get(&stmt)
                    .copied()
                    .unwrap_or(self.born_stmts.len());
                // この文が消えるまでに消えた空行は、この文の前にあって、この文と一緒に次へ運ぶ
                let later = carried.split_off(&at.saturating_add(1));
                let blanks = carried.values().fold(own, |sum, n| sum.saturating_add(*n));
                carried = later;
                if blanks > 0 {
                    let slot = carried.entry(at).or_default();
                    *slot = slot.saturating_add(blanks);
                }
            } else {
                let blanks = carried.values().fold(own, |sum, n| sum.saturating_add(*n));
                carried.clear();
                surviving_born.push((stmt, born, blanks));
            }
        }
        blank_lines = carried
            .values()
            .fold(blank_lines, |sum, n| sum.saturating_add(*n));

        if !surviving_born.is_empty() {
            let Some((last_idx, last_span, last_le)) = self.last_base_instance.clone() else {
                return Err(Error::Rejected);
            };
            let last_removed = self.removed.contains(&last_idx);
            let mut last_nl = Vec::with_capacity(last_le.saturating_sub(last_span.end));
            self.src.append_range(&mut last_nl, last_span.end..last_le);
            let nl = self.newline.as_bytes();
            let mut block = Vec::new();

            for (pos, (stmt, born, blanks)) in surviving_born.into_iter().enumerate() {
                work(cx, 1 + born.body.len() as u64 / 64, &Ref::default())?;
                if pos > 0 || (!last_removed && last_nl.is_empty()) {
                    block.extend_from_slice(nl);
                }
                for _ in 0..blanks {
                    block.extend_from_slice(nl);
                }
                let has_override = self
                    .args
                    .range((stmt, 0, 0)..=(stmt, usize::MAX, usize::MAX))
                    .next()
                    .is_some()
                    || self
                        .small_lists
                        .range((stmt, 0, 0)..=(stmt, usize::MAX, usize::MAX))
                        .next()
                        .is_some();
                if has_override {
                    let Some(rendered) = self.render_stmt_with_tx(None, stmt) else {
                        return Err(Error::Rejected);
                    };
                    block.extend_from_slice(&rendered);
                } else {
                    block.extend_from_slice(format!("#{}=", born.id).as_bytes());
                    block.extend_from_slice(&born.body);
                    block.push(b';');
                }
            }
            for _ in 0..blank_lines {
                block.extend_from_slice(nl);
            }
            block.extend_from_slice(&last_nl);
            patches.push((last_le..last_le, block));
        } else if blank_lines > 0 {
            // 足した文がすべて消えても、消した文の前の空行はバッチと同じく最後の実体の行の後に残す
            let Some((_, _, last_le)) = self.last_base_instance.clone() else {
                return Err(Error::Rejected);
            };
            work(cx, blank_lines as u64, &Ref::default())?;
            let nl = self.newline.as_bytes();
            let mut block = Vec::with_capacity(nl.len().saturating_mul(blank_lines));
            for _ in 0..blank_lines {
                block.extend_from_slice(nl);
            }
            patches.push((last_le..last_le, block));
        }

        patched_source(patches, &self.src, cx)
    }
}

fn number_in_slice(rs: RecordSlice<'_>, value: &Value) -> Option<f64> {
    match value {
        Value::Number(raw) => core::str::from_utf8(slice_in(rs, raw.clone())?)
            .ok()?
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite()),
        Value::Typed(part) => number_in_slice(rs, part.args().first()?),
        _ => None,
    }
}

fn curve_style_mm(file: &SxfFile, instances: &InstanceIndex, arg: Option<&Value>) -> Option<f64> {
    let val = arg?;
    match val {
        Value::Ref(mid) => {
            let m_rec_idx = instances.get(*mid)?;
            let m_entry = file.records().get(m_rec_idx)?;
            let m_part = m_entry.parts().iter().find(|p| {
                file.bytes(p.name())
                    .eq_ignore_ascii_case(b"LENGTH_MEASURE_WITH_UNIT")
            })?;
            number_from_file(file, m_part.args().first()?)
        }
        _ => number_from_file(file, val),
    }
}

fn number_from_file(file: &SxfFile, value: &Value) -> Option<f64> {
    match value {
        Value::Number(raw) => core::str::from_utf8(file.bytes(raw.clone()))
            .ok()?
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite()),
        Value::Typed(part) => number_from_file(file, part.args().first()?),
        _ => None,
    }
}

fn apply_ref_delta(counts: &mut RefCounts, id: u64, delta: i64) {
    if delta > 0 {
        for _ in 0..delta {
            counts.add(id);
        }
    } else if delta < 0 {
        for _ in 0..delta.unsigned_abs() {
            counts.sub(id);
        }
    }
}

/// 文字の実体を組む仮置きの書き方。バッチと同じ関数で同じ実体を足す
struct Staging<'a> {
    state: &'a P21State,
    tx: &'a mut P21StepTx,
}

impl Build for Staging<'_> {
    fn instance(&mut self, body: Vec<u8>) -> Option<u64> {
        self.state.alloc_instance(self.tx, body)
    }

    fn point(&mut self, x: f64, y: f64) -> Option<u64> {
        self.state.alloc_point(self.tx, x, y)
    }

    fn color(&mut self, code: i64) -> Option<u64> {
        self.state.resolve_color(self.tx, code)
    }

    fn font(&self, at: usize) -> Option<u64> {
        let known = &self.state.codes.fonts;
        match at.checked_sub(known.len()) {
            None => known.get(at).copied(),
            Some(added) => self.tx.added_fonts.get(added).copied(),
        }
    }

    fn slot(&self, id: u64, name: &str, at: usize) -> Option<Slot> {
        self.state.slot(self.tx, id, name, at)
    }

    fn reference(&self, slot: Slot) -> Option<u64> {
        self.state.reference(self.tx, slot)
    }

    fn list(&self, slot: Slot) -> Option<Vec<u64>> {
        self.state.small_list(self.tx, slot)
    }

    fn set_list(&mut self, slot: Slot, list: Vec<u64>) {
        self.tx.small_lists.insert(slot, list);
    }

    fn set_arg(&mut self, slot: Slot, value: String) {
        self.tx.args.insert(slot, value);
    }

    fn loosen(&mut self, id: u64) {
        self.tx.loose.push(id);
    }

    fn occurrence(&self, record: usize) -> Option<(Slot, Slot)> {
        self.state.occurrence(record)
    }

    fn record_id(&self, record: usize) -> Option<u64> {
        self.state.stmt_id(record)
    }

    fn layer(&mut self, id: u64, code: i64) -> Option<()> {
        self.state.assign_layer(self.tx, id, code)
    }

    fn render_with(&mut self, slot: Slot, value: String) -> Option<Vec<u8>> {
        let prior = self.tx.args.insert(slot, value);
        let rendered = self.state.render_stmt_with_tx(Some(self.tx), slot.0);
        if let Some(prior) = prior {
            self.tx.args.insert(slot, prior);
        } else {
            self.tx.args.remove(&slot);
        }
        let rendered = rendered?;
        let id = self.state.stmt_id(slot.0)?;
        let start = format!("#{id}=").len();
        Some(
            rendered
                .get(start..rendered.len().checked_sub(1)?)?
                .to_vec(),
        )
    }

    fn with_instance(&self, id: u64, f: &mut dyn FnMut(RecordSlice<'_>, &Record)) -> Option<()> {
        let stmt = self.state.instances.get(id)?;
        if self.state.is_removed(self.tx, stmt) {
            return None;
        }
        self.state.with_stmt_bytes(stmt, |rs, record| f(rs, record))
    }
}
