//! 画層・線種・文字スタイル・寸法スタイルの表の編集（追加・置き換え・削除）の純差分書き戻し（#950）。
//!
//! 100 万要素規模のモデル空間を毎回走査せずに、`LiveState::shell_db` と `LiveState::model_refs` だけを使って
//! 参照検査・テンプレート複製・レコード書き戻し・再持ち上げ・可逆履歴の記録を行う。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use zumen_base::{Cx, Diagnostic, Diagnostics, Key, Ref, codes};
use zumen_drawing::{
    Applied, Changes, DimensionDisplayRecord, DimensionStyle, Draft, Edit, Element, Hash, Inherit,
    Layer, LayerId, LineType, LineTypeId, MarkContent, ModelPoint, Shape, TextStyle, id,
};
use zumen_live::TextSpan;
use zumen_sdk::Error;

use super::super::apply::{
    Born, Target, dimension_style, layer, line_type, next_handle_from, owned_xdictionary,
    text_style, unsupported,
};
use super::super::{FIT_DATA, Lifter, Out, SHEET, TABLE_CONTENT, extension_work, source, work};
use super::backing::{
    DwgBornRecord, DwgLiveBacking, DwgRecordPatch, DxfHeaderValues, DxfLiveBacking, DxfRecordOp,
    LiveBacking,
};
use super::edit::{FastAttempt, record_dwg_diff, stage_dxf_record_op};
use super::open::{LiveState, RecordKey, TABLE_NOTE_ORDER};
use super::paper::StagedSheetPlan;
use super::refs::{ModelRefDelta, ShellOp, shell_pointed};
use super::shape::{LayerSlotEntry, LineTypeSlotEntry, LiveKind, SlotCatalog};
use crate::charset::Charset;
use crate::db::{AcadDb, Data, Object, Origin, Section, Value};
use crate::dwg::single::{DwgControlOp, DwgSingle, DwgTableNameOp, DwgTableNames};
use crate::dxf::live_io::OverlayRecord;

/// 表の編集（`LAYER`・`LTYPE`・`STYLE`・`DIMSTYLE` の追加・置き換え・削除）か
#[inline]
pub(super) const fn is_table_edit(edit: &Edit) -> bool {
    matches!(
        edit,
        Edit::AddLayer { .. }
            | Edit::ReplaceLayer { .. }
            | Edit::RemoveLayer { .. }
            | Edit::AddLineType { .. }
            | Edit::ReplaceLineType { .. }
            | Edit::RemoveLineType { .. }
            | Edit::AddTextStyle { .. }
            | Edit::ReplaceTextStyle { .. }
            | Edit::RemoveTextStyle { .. }
            | Edit::AddDimensionStyle { .. }
            | Edit::ReplaceDimensionStyle { .. }
            | Edit::RemoveDimensionStyle { .. }
    )
}

/// 表の編集 1 段階分の可逆な常駐状態差分
#[derive(Clone)]
pub(super) struct TableStep {
    /// 画層・線種カタログの前後
    pub catalog: Option<(SlotCatalog, SlotCatalog)>,
    /// `implicit.{layers,line_types}.table` の前後
    pub implicit_table_counts: Option<((u32, u32), (u32, u32))>,
    /// `default_line_type_slot` の前後
    pub default_line_type_slot: Option<(Option<u32>, Option<u32>)>,
    /// `defined_text_styles` の前後
    pub defined_text_styles: Option<(Vec<TextStyle>, Vec<TextStyle>)>,
    /// `dimension_styles` の前後
    pub dimension_styles: Option<(Vec<DimensionStyle>, Vec<DimensionStyle>)>,
    /// `dimension_display` の前後
    pub dimension_display: Option<(Vec<DimensionDisplayRecord>, Vec<DimensionDisplayRecord>)>,
    /// `single_tables.names` の前後
    pub single_table_names: Option<(super::parts::TableNameMap, super::parts::TableNameMap)>,
    /// 正規 `LayerId` の番号が動いたか（表示バッファーの再同期が必要）
    pub layer_shift: bool,
    /// `symbols`・`sheets` の `LayerId` 写像（`old -> new`）
    pub layer_id_remap: Vec<(LayerId, LayerId)>,
    /// `symbols`・`sheets` の `LineTypeId` 写像（`old -> new`）
    pub line_type_id_remap: Vec<(LineTypeId, LineTypeId)>,
    /// `Pools::text_specs` のスタイル名書き換え `(spec_idx, before, after)`
    pub text_spec_style_edits: Vec<(u32, TextSpan, TextSpan)>,
    /// `shapes.generals` の要素書き換え `(general_idx, before, after)`
    pub general_style_edits: Vec<(usize, Element<ModelPoint>, Element<ModelPoint>)>,
    /// `symbols` の属性定義スタイル名書き換え `(sym_idx, attr_idx, before, after)`
    pub symbol_attr_style_edits: Vec<(usize, usize, String, String)>,
    /// 変えた表のレコードの、変えたあとの変換の診断（除いたレコードと診断のないレコードは `None`）。
    /// [`apply_table_step`] は当てず、呼ぶ側が履歴の診断の差し替えへ移す
    pub record_notes: BTreeMap<RecordKey, Option<Vec<Diagnostic>>>,
}

impl TableStep {
    pub(super) fn approx_bytes(&self) -> usize {
        let cat_bytes = self.catalog.as_ref().map_or(0, |(a, b)| {
            (a.layers.len() + a.line_types.len() + b.layers.len() + b.line_types.len()) * 160
        });
        let ts_bytes = self
            .defined_text_styles
            .as_ref()
            .map_or(0, |(a, b)| (a.len() + b.len()) * 128);
        let ds_bytes = self
            .dimension_styles
            .as_ref()
            .map_or(0, |(a, b)| (a.len() + b.len()) * 128);
        let dd_bytes = self
            .dimension_display
            .as_ref()
            .map_or(0, |(a, b)| (a.len() + b.len()) * 128);
        cat_bytes
            + ts_bytes
            + ds_bytes
            + dd_bytes
            + (self.layer_id_remap.len() + self.line_type_id_remap.len()) * 8
            + self.text_spec_style_edits.len() * 24
            + self.general_style_edits.len() * 512
            + self.symbol_attr_style_edits.len() * 64
            + 128
    }
}

/// [`TableStep`] を `state` に適用（`forward == true`）または巻き戻し（`forward == false`）する
pub(super) fn apply_table_step(state: &mut LiveState, step: &TableStep, forward: bool) {
    if let Some((before, after)) = &step.catalog {
        state.catalog = if forward {
            after.clone()
        } else {
            before.clone()
        };
    }
    if let Some((before, after)) = step.implicit_table_counts {
        let (l_cnt, lt_cnt) = if forward { after } else { before };
        state.implicit.layers.table = l_cnt;
        state.implicit.line_types.table = lt_cnt;
    }
    if let Some((before, after)) = step.default_line_type_slot {
        state.default_line_type_slot = if forward { after } else { before };
    }
    if let Some((before, after)) = &step.defined_text_styles {
        state.defined_text_styles = if forward {
            after.clone()
        } else {
            before.clone()
        };
    }
    if let Some((before, after)) = &step.dimension_styles {
        state.dimension_styles = if forward {
            after.clone()
        } else {
            before.clone()
        };
    }
    if let Some((before, after)) = &step.dimension_display {
        state.dimension_display = if forward {
            after.clone()
        } else {
            before.clone()
        };
    }
    if let Some((before, after)) = &step.single_table_names {
        state.single_tables.names = if forward {
            Arc::clone(after)
        } else {
            Arc::clone(before)
        };
    }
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
    if forward {
        for &(spec_idx, _, after_span) in &step.text_spec_style_edits {
            if let Some(spec) = state.shapes.pools.text_specs.get_mut(spec_idx as usize) {
                spec.style = after_span;
            }
        }
        for (gen_idx, _, after_el) in &step.general_style_edits {
            if let Some(g) = state.shapes.generals.get_mut(*gen_idx) {
                g.element = after_el.clone();
            }
        }
        for (sym_idx, attr_idx, _, after_style) in &step.symbol_attr_style_edits {
            if let Some(sym) = state.symbols.get_mut(*sym_idx)
                && let Some(attr) = sym.attributes.get_mut(*attr_idx)
            {
                attr.attribute.text.style = after_style.clone();
            }
        }
    } else {
        for &(spec_idx, before_span, _) in step.text_spec_style_edits.iter().rev() {
            if let Some(spec) = state.shapes.pools.text_specs.get_mut(spec_idx as usize) {
                spec.style = before_span;
            }
        }
        for (gen_idx, before_el, _) in step.general_style_edits.iter().rev() {
            if let Some(g) = state.shapes.generals.get_mut(*gen_idx) {
                g.element = before_el.clone();
            }
        }
        for (sym_idx, attr_idx, before_style, _) in step.symbol_attr_style_edits.iter().rev() {
            if let Some(sym) = state.symbols.get_mut(*sym_idx)
                && let Some(attr) = sym.attributes.get_mut(*attr_idx)
            {
                attr.attribute.text.style = before_style.clone();
            }
        }
    }
}

pub(super) fn remap_non_model_layers(state: &mut LiveState, map: &BTreeMap<LayerId, LayerId>) {
    for sym in &mut state.symbols {
        for el in &mut sym.space.elements {
            if let Some(&mapped) = map.get(&el.layer) {
                el.layer = mapped;
            }
            if let Shape::Symbol(s) = &mut el.shape {
                for a in &mut s.attributes {
                    if let Some(&mapped) = map.get(&a.layer) {
                        a.layer = mapped;
                    }
                }
            }
        }
        for def in &mut sym.attributes {
            if let Some(&mapped) = map.get(&def.attribute.layer) {
                def.attribute.layer = mapped;
            }
        }
    }
    for sheet in &mut state.sheets {
        // ビューポートで凍結した画層（341）も、画層の番号で持つ
        for view in &mut sheet.views {
            for layer in &mut view.hidden_layers {
                if let Some(&mapped) = map.get(layer) {
                    *layer = mapped;
                }
            }
        }
        for el in &mut sheet.elements {
            if let Some(&mapped) = map.get(&el.layer) {
                el.layer = mapped;
            }
            if let Shape::Symbol(s) = &mut el.shape {
                for a in &mut s.attributes {
                    if let Some(&mapped) = map.get(&a.layer) {
                        a.layer = mapped;
                    }
                }
            }
        }
    }
}

pub(super) fn remap_non_model_line_types(
    state: &mut LiveState,
    map: &BTreeMap<LineTypeId, LineTypeId>,
) {
    let remap_lt = |lt: &mut Inherit<LineTypeId>| {
        if let Inherit::Own(id) = lt
            && let Some(&mapped) = map.get(id)
        {
            *id = mapped;
        }
    };
    for sym in &mut state.symbols {
        for el in &mut sym.space.elements {
            remap_lt(&mut el.style.line_type);
            match &mut el.shape {
                Shape::Symbol(s) => {
                    for a in &mut s.attributes {
                        remap_lt(&mut a.style.line_type);
                    }
                }
                Shape::Callout(c) => remap_lt(&mut c.line_style.line_type),
                _ => {}
            }
        }
        for def in &mut sym.attributes {
            remap_lt(&mut def.attribute.style.line_type);
        }
    }
    for sheet in &mut state.sheets {
        for el in &mut sheet.elements {
            remap_lt(&mut el.style.line_type);
            match &mut el.shape {
                Shape::Symbol(s) => {
                    for a in &mut s.attributes {
                        remap_lt(&mut a.style.line_type);
                    }
                }
                Shape::Callout(c) => remap_lt(&mut c.line_style.line_type),
                _ => {}
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TableKind {
    Layer,
    LineType,
    TextStyle,
    DimensionStyle,
}

impl TableKind {
    const fn dxf_kind(self) -> &'static [u8] {
        match self {
            Self::Layer => b"LAYER",
            Self::LineType => b"LTYPE",
            Self::TextStyle => b"STYLE",
            Self::DimensionStyle => b"DIMSTYLE",
        }
    }

    /// 殻 DB の位置 `pos` にあるこの種類のレコードの、開いたときの診断の鍵
    fn note_key(self, pos: usize) -> RecordKey {
        let rank = TABLE_NOTE_ORDER
            .iter()
            .position(|kind| *kind == self.dxf_kind())
            .unwrap_or(TABLE_NOTE_ORDER.len());
        (rank as u8, pos)
    }

    const fn kind_str(self) -> &'static str {
        match self {
            Self::Layer => "LAYER",
            Self::LineType => "LTYPE",
            Self::TextStyle => "STYLE",
            Self::DimensionStyle => "DIMSTYLE",
        }
    }
}

struct PlannedReplace {
    edit_idx: usize,
    kind: TableKind,
    target_id: String,
    shell_pos: usize,
    rec_id: u32,
    handle: Option<u64>,
    slot_or_idx: usize,
    old_values: Vec<Value>,
    new_values: Vec<Value>,
    old_name: Vec<u8>,
    new_name: Vec<u8>,
}

struct PlannedRemove {
    edit_idx: usize,
    kind: TableKind,
    /// 殻 DB 内のレコード本体の位置
    shell_pos: usize,
    handle: u64,
    slot_or_idx: usize,
    old_name: Vec<u8>,
    /// 殻 DB 内の削除対象位置（本体＋所有拡張辞書木）
    skip_shell: BTreeSet<usize>,
    /// DWG 用 `DwgControlOp`（`add: false`）
    dwg_control_op: Option<DwgControlOp>,
    /// 削除する全レコードの `(rec_id, handle, owner)`
    group_records: Vec<(u32, u64, Option<u64>)>,
}

struct PlannedAdd {
    edit_idx: usize,
    kind: TableKind,
    values: Vec<Value>,
    name_bytes: Vec<u8>,
}

struct TablePlan {
    replaces: Vec<PlannedReplace>,
    removes: Vec<PlannedRemove>,
    adds_layer: Vec<PlannedAdd>,
    adds_style: Vec<PlannedAdd>,
    adds_ltype: Vec<PlannedAdd>,
    adds_dimstyle: Vec<PlannedAdd>,
    has_rename: bool,
    has_remove: bool,
}

fn build_born_for_tables(state: &LiveState, target: Target, next_h: Option<u64>) -> Born {
    let layers_vec = state.catalog.build_layers();
    let ltypes_vec = state.catalog.build_line_types();
    let mut layers_map: BTreeMap<LayerId, String> =
        layers_vec.iter().map(|l| (l.id, l.name.clone())).collect();
    if !layers_map.values().any(|n| n.eq_ignore_ascii_case("0")) {
        let zero = LayerId(
            layers_map
                .keys()
                .next_back()
                .map_or(0, |id| id.0.saturating_add(1)),
        );
        layers_map.insert(zero, "0".to_owned());
    }
    let ltypes_map: BTreeMap<LineTypeId, String> = ltypes_vec
        .iter()
        .map(|lt| (lt.id, lt.name.clone()))
        .collect();
    Born::single(
        state.single_tables.model_owner,
        state.single_tables.markers,
        state.single_tables.version.clone(),
        state.charset,
        target,
        Arc::clone(&state.single_tables.names),
        layers_map,
        ltypes_map,
        Arc::clone(&state.single_tables.blocks),
        next_h,
    )
}

fn remap_source_for_diag(state: &LiveState, source: &Ref, cx: &mut Cx<'_>) -> Result<Ref, Error> {
    let mut out = source.clone();
    match &state.backing {
        LiveBacking::Dxf(dxf) => {
            if let Some(mapper) = dxf.record_mapper() {
                mapper.remap_ref(&mut out);
            }
        }
        LiveBacking::Dwg(dwg) => {
            if let Some(mapper) = dwg.source_mapper(cx)? {
                mapper.remap_ref(&mut out);
            }
        }
        LiveBacking::FallbackDxf(_) => {}
    }
    Ok(out)
}

pub(super) type StageTableResult = Result<(TableStep, Vec<(usize, Applied)>), FastAttempt>;

#[allow(clippy::too_many_arguments)]
fn reject_table_edit(
    state: &LiveState,
    single_edit: bool,
    edit_name: &str,
    kind: TableKind,
    target: Target,
    at: Option<&Ref>,
    unencodable: Option<char>,
    cx: &mut Cx<'_>,
) -> Result<FastAttempt, Error> {
    if !single_edit {
        return Ok(FastAttempt::Fallback);
    }
    let mut diag = unsupported(edit_name, kind.kind_str(), target);
    if let Some(place) = at {
        let remapped = remap_source_for_diag(state, place, cx)?;
        diag = diag.at(remapped);
    }
    cx.report(diag);
    if let Some(ch) = unencodable {
        cx.report(
            Diagnostic::new(codes::CHANGE_CHARACTER_UNSUPPORTED)
                .with("character", format!("U+{:04X}", u32::from(ch))),
        );
    }
    Ok(FastAttempt::Err(Error::Rejected))
}

fn find_shell_table_record(
    state: &LiveState,
    expected_source: &Ref,
    pred: fn(&Object) -> bool,
) -> Option<(usize, u32)> {
    if *expected_source == Ref::default() {
        return None;
    }
    // 1. DXF: `expected_source.record()` から `shell_pos_by_record` で O(log S)
    if let Some(rec) = expected_source.record()
        && let Ok(rec_u32) = u32::try_from(rec)
        && let Some(&pos) = state.shell_pos_by_record.get(&rec_u32)
        && let Some(obj) = state.shell_db.objects().get(pos)
        && pred(obj)
        && source(obj) == *expected_source
    {
        return Some((pos, rec_u32));
    }
    // 2. DWG: ハンドルから `live_record_of_handle` -> `shell_pos_by_record` で O(log S)
    if let LiveBacking::Dwg(dwg) = &state.backing
        && let Some(Key::Handle(h)) = expected_source.key()
        && let Some(rec_u32) = dwg.live_record_of_handle(h)
        && let Some(&pos) = state.shell_pos_by_record.get(&rec_u32)
        && let Some(obj) = state.shell_db.objects().get(pos)
        && pred(obj)
        && obj.handle() == Some(h)
    {
        return Some((pos, rec_u32));
    }
    // 3. ハンドルなしの DWG 等: 殻 DB の表レコードだけを線形探索
    for (pos, obj) in state.shell_db.objects().iter().enumerate() {
        if pred(obj) && source(obj) == *expected_source {
            let rec_u32 = state.shell_record_ids.get(pos).copied().flatten()?;
            return Some((pos, rec_u32));
        }
    }
    None
}

fn is_shell_live_non_entity(obj: &Object) -> bool {
    obj.section != Section::Entities
        && !(obj.kind.is_empty() && matches!(&obj.section, Section::Other(s) if s.is_empty()))
}

fn is_dimensioned_obj(obj: &Object) -> bool {
    matches!(obj.section, Section::Entities | Section::Blocks)
        && matches!(
            obj.kind.as_slice(),
            b"DIMENSION" | b"ARC_DIMENSION" | b"LARGE_RADIAL_DIMENSION" | b"LEADER" | b"TOLERANCE"
        )
}

fn is_may_name_dim(obj: &Object) -> bool {
    !dimension_style::is_dimension_style(obj) && obj.kind != b"DICTIONARY"
}

fn shell_layer_named_in_objects(
    db: &AcadDb,
    name: &[u8],
    cs: Charset,
    cx: &mut Cx<'_>,
    at: &Ref,
) -> Result<bool, Error> {
    for obj in db.objects() {
        work(cx, 1, at)?;
        if obj.section == Section::Objects {
            work(cx, obj.values.len() as u64, at)?;
            if obj
                .values
                .iter()
                .any(|v| v.code == 8 && matches!(&v.data, Data::Text(t) if cs.same(t, name)))
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn shell_ltype_named_elsewhere(
    db: &AcadDb,
    name: &[u8],
    cs: Charset,
    cx: &mut Cx<'_>,
    at: &Ref,
) -> Result<bool, Error> {
    for obj in db.objects() {
        work(cx, 1, at)?;
        if !is_shell_live_non_entity(obj) {
            continue;
        }
        let naming = obj.section == Section::Blocks
            || (obj.section == Section::Tables && obj.kind == b"LAYER");
        if !naming {
            work(cx, obj.values.len() as u64, at)?;
            if obj
                .values
                .iter()
                .any(|v| v.code == 6 && matches!(&v.data, Data::Text(t) if cs.same(t, name)))
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn shell_style_named_elsewhere(
    db: &AcadDb,
    name: &[u8],
    cs: Charset,
    cx: &mut Cx<'_>,
    at: &Ref,
) -> Result<bool, Error> {
    for obj in db.objects() {
        work(cx, 1, at)?;
        if !is_shell_live_non_entity(obj) {
            continue;
        }
        if obj.section != Section::Blocks {
            work(cx, obj.values.len() as u64, at)?;
            if obj
                .values
                .iter()
                .any(|v| v.code == 7 && matches!(&v.data, Data::Text(t) if cs.same(t, name)))
            {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn shell_dimstyle_name_in_use(
    state: &LiveState,
    name: &[u8],
    cx: &mut Cx<'_>,
    at: &Ref,
) -> Result<bool, Error> {
    let cs = state.charset;
    let folded = cs.fold(name);
    if state.model_refs.non_plain_code3_names.contains_key(&folded) {
        return Ok(true);
    }
    for obj in state.shell_db.objects() {
        work(cx, 1, at)?;
        if !is_shell_live_non_entity(obj) || !is_may_name_dim(obj) {
            continue;
        }
        work(cx, obj.values.len() as u64, at)?;
        if obj
            .values
            .iter()
            .any(|v| v.code == 3 && matches!(&v.data, Data::Text(t) if cs.same(t, name)))
        {
            return Ok(true);
        }
    }
    for (var, vals) in state.shell_db.variables() {
        work(cx, 1 + vals.len() as u64, at)?;
        if var.eq_ignore_ascii_case(b"$DIMSTYLE")
            && vals
                .iter()
                .any(|v| v.code == 2 && matches!(&v.data, Data::Text(t) if cs.same(t, name)))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn shell_dimstyle_named_elsewhere(
    state: &LiveState,
    name: &[u8],
    cx: &mut Cx<'_>,
    at: &Ref,
) -> Result<bool, Error> {
    let cs = state.charset;
    let folded = cs.fold(name);
    if state
        .model_refs
        .non_plain_code3_other_names
        .contains_key(&folded)
    {
        return Ok(true);
    }
    for obj in state.shell_db.objects() {
        work(cx, 1, at)?;
        if !is_shell_live_non_entity(obj) || is_dimensioned_obj(obj) || !is_may_name_dim(obj) {
            continue;
        }
        work(cx, obj.values.len() as u64, at)?;
        if obj
            .values
            .iter()
            .any(|v| v.code == 3 && matches!(&v.data, Data::Text(t) if cs.same(t, name)))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 殻 DB + ヘッダー変数 + `model_refs` 上で表レコード `record`（`skip` を除く）が参照されているか
fn table_record_referenced(
    state: &LiveState,
    kind: TableKind,
    skip: &BTreeSet<usize>,
    record: &Object,
    slot: Option<u32>,
    cx: &mut Cx<'_>,
    place: &Ref,
) -> Result<bool, Error> {
    let cs = state.charset;
    let Some(Data::Text(name)) = record.first(2) else {
        return Ok(true);
    };
    let handle = record.handle();
    let folded = cs.fold(name);
    // 1. まず O(1) で `ENTITIES` 側の参照を確認する
    let entity_refs = match kind {
        TableKind::Layer => state
            .model_refs
            .any_entity_refs_layer(slot, &folded, handle),
        TableKind::LineType => state
            .model_refs
            .any_entity_refs_ltype(slot, &folded, handle),
        TableKind::TextStyle => state.model_refs.any_entity_refs_style(&folded, handle),
        TableKind::DimensionStyle => state.model_refs.any_entity_refs_dimstyle(&folded, handle),
    };
    if entity_refs {
        return Ok(true);
    }
    // 2. 殻 DB（`TABLES`・`BLOCKS`・`OBJECTS`）を走査する
    for (at, obj) in state.shell_db.objects().iter().enumerate() {
        work(cx, 1, place)?;
        if skip.contains(&at) || !is_shell_live_non_entity(obj) {
            continue;
        }
        work(cx, obj.values.len() as u64, place)?;
        let hit = match kind {
            TableKind::Layer => obj.values.iter().any(|v| match &v.data {
                Data::Handle(h) => handle == Some(*h),
                Data::Text(t) => matches!(v.code, 8 | 1003) && cs.same(t, name),
                _ => false,
            }),
            TableKind::LineType => obj.values.iter().any(|v| match &v.data {
                Data::Handle(h) => handle == Some(*h),
                Data::Text(t) => v.code == 6 && cs.same(t, name),
                _ => false,
            }),
            TableKind::TextStyle => obj.values.iter().any(|v| match &v.data {
                Data::Handle(h) => handle == Some(*h),
                Data::Text(t) => v.code == 7 && cs.same(t, name),
                _ => false,
            }),
            TableKind::DimensionStyle => {
                let by_name = is_may_name_dim(obj);
                obj.values.iter().any(|v| match &v.data {
                    Data::Handle(h) => handle == Some(*h),
                    Data::Text(t) => by_name && v.code == 3 && cs.same(t, name),
                    _ => false,
                })
            }
        };
        if hit {
            return Ok(true);
        }
    }
    // 3. ヘッダー変数を確認する
    for (var, vals) in state.shell_db.variables() {
        work(cx, 1 + vals.len() as u64, place)?;
        let hit = match kind {
            TableKind::Layer => vals.iter().any(|v| match &v.data {
                Data::Handle(h) => handle == Some(*h),
                Data::Text(t) => matches!(v.code, 8 | 1003) && cs.same(t, name),
                _ => false,
            }),
            TableKind::LineType => vals.iter().any(|v| match &v.data {
                Data::Handle(h) => handle == Some(*h),
                Data::Text(t) => v.code == 6 && cs.same(t, name),
                _ => false,
            }),
            TableKind::TextStyle => vals.iter().any(|v| match &v.data {
                Data::Handle(h) => handle == Some(*h),
                Data::Text(t) => v.code == 7 && cs.same(t, name),
                _ => false,
            }),
            TableKind::DimensionStyle => {
                let is_dimstyle = var.eq_ignore_ascii_case(b"$DIMSTYLE");
                vals.iter().any(|v| match &v.data {
                    Data::Handle(h) => handle == Some(*h),
                    Data::Text(t) => is_dimstyle && v.code == 2 && cs.same(t, name),
                    _ => false,
                })
            }
        };
        if hit {
            return Ok(true);
        }
    }
    Ok(false)
}

/// 暗黙の文字スタイル（定義のない文字スタイル名参照）が存在するか O(ユニークスタイル数 + 殻) で調べる
fn collect_implicit_text_style_names(state: &LiveState) -> Vec<String> {
    let mut defined_lower: BTreeSet<String> = state
        .defined_text_styles
        .iter()
        .map(|s| s.name.to_ascii_lowercase())
        .collect();
    let mut implicit = Vec::new();
    let mut note = |name: &str| {
        if !name.is_empty() && defined_lower.insert(name.to_ascii_lowercase()) {
            implicit.push(name.to_owned());
        }
    };
    for &lt_slot in &state.catalog.active_line_type_slots {
        if let Some(entry) = state.catalog.line_types.get(lt_slot as usize)
            && let Some(def) = entry.defined.as_ref().and_then(|lt| lt.definition.as_ref())
        {
            for mark in &def.marks {
                if let MarkContent::Text {
                    style: Some(style), ..
                } = &mark.content
                {
                    note(style);
                }
            }
        }
    }
    // モデル空間（平面 6 種・一般図形）
    for raw_folded in state
        .model_refs
        .plain_style_counts
        .keys()
        .chain(state.model_refs.non_plain_style_names.keys())
    {
        if let Some(decoded) = state.charset.decode(raw_folded) {
            note(&decoded);
        }
    }
    let visit_shape = |shape: &Shape<ModelPoint>, note: &mut dyn FnMut(&str)| match shape {
        Shape::Text(t) => note(&t.style),
        Shape::Formatted(f) => note(&f.style),
        Shape::Symbol(s) => {
            for a in &s.attributes {
                note(&a.text.style);
                if let Some(f) = &a.formatted {
                    note(&f.style);
                }
            }
        }
        Shape::Callout(c) => {
            if let zumen_drawing::CalloutContent::Text(t) = &c.content {
                note(&t.style);
            }
        }
        _ => {}
    };
    for sym in &state.symbols {
        for el in &sym.space.elements {
            visit_shape(&el.shape, &mut note);
        }
        for def in &sym.attributes {
            note(&def.attribute.text.style);
            if let Some(f) = &def.attribute.formatted {
                note(&f.style);
            }
        }
    }
    for sheet in &state.sheets {
        for el in &sheet.elements {
            match &el.shape {
                Shape::Text(t) => note(&t.style),
                Shape::Formatted(f) => note(&f.style),
                Shape::Symbol(s) => {
                    for a in &s.attributes {
                        note(&a.text.style);
                        if let Some(f) = &a.formatted {
                            note(&f.style);
                        }
                    }
                }
                Shape::Callout(c) => {
                    if let zumen_drawing::CalloutContent::Text(t) = &c.content {
                        note(&t.style);
                    }
                }
                _ => {}
            }
        }
    }
    implicit
}

/// すべての表の編集を検証し計画を作る（状態はまだ一切変えない）
#[allow(clippy::too_many_arguments)]
fn plan_table_edits<'e>(
    state: &LiveState,
    changes: &'e Changes,
    table_edits: &[(usize, &'e Edit)],
    target: Target,
    next_h: Option<u64>,
    seen_targets: &mut BTreeSet<&'e str>,
    single_edit: bool,
    dxf_table_ends: Option<&BTreeMap<Vec<u8>, u32>>,
    dwg_ctx: Option<&DwgLiveBacking>,
    cx: &mut Cx<'_>,
) -> Result<Result<TablePlan, FastAttempt>, Error> {
    let cs = state.charset;
    let born = build_born_for_tables(state, target, next_h);
    let current_layers = state.catalog.build_layers();
    let current_ltypes = state.catalog.build_line_types();
    let implicit_text_styles = collect_implicit_text_style_names(state);

    // 殻 DB 上の表レコード名集合とブロックハンドル表を構築
    let block_handled =
        target == Target::Dxf && state.single_tables.version.as_slice() >= b"AC1015";
    let mut layer_names = BTreeSet::new();
    let mut ltype_names = BTreeSet::new();
    let mut style_names = BTreeSet::new();
    let mut dimstyle_names = BTreeSet::new();
    let mut block_handles: BTreeMap<Vec<u8>, Option<u64>> = BTreeMap::new();
    let mut zero_layer: Option<&Object> = None;
    let mut continuous_ltype: Option<&Object> = None;
    let mut standard_style: Option<&Object> = None;
    let mut standard_dimstyle: Option<&Object> = None;
    let mut fallback_dimstyle: Option<&Object> = None;

    for obj in state.shell_db.objects() {
        work(cx, 1, &Ref::default())?;
        if !is_shell_live_non_entity(obj) {
            continue;
        }
        if layer::is_layer(obj) {
            if let Some(n) = layer::name_of(obj) {
                layer_names.insert(cs.fold(n));
                if zero_layer.is_none() && n == b"0" {
                    zero_layer = Some(obj);
                }
            }
        } else if line_type::is_line_type(obj) {
            if let Some(Data::Text(n)) = obj.first(2) {
                ltype_names.insert(cs.fold(n));
                if continuous_ltype.is_none() && n.eq_ignore_ascii_case(b"Continuous") {
                    continuous_ltype = Some(obj);
                }
            }
        } else if obj.section == Section::Tables && obj.kind == b"STYLE" {
            if let Some(Data::Text(n)) = obj.first(2)
                && !n.is_empty()
            {
                style_names.insert(cs.fold(n));
                if standard_style.is_none()
                    && text_style::is_style(obj)
                    && text_style::fixed_name(n)
                {
                    standard_style = Some(obj);
                }
            }
        } else if dimension_style::is_dimension_style(obj) {
            if let Some(Data::Text(n)) = obj.first(2) {
                dimstyle_names.insert(cs.fold(n));
                if standard_dimstyle.is_none() && n.eq_ignore_ascii_case(b"Standard") {
                    standard_dimstyle = Some(obj);
                } else if fallback_dimstyle.is_none() && !n.is_empty() && !n.contains(&b'$') {
                    fallback_dimstyle = Some(obj);
                }
            }
        } else if block_handled
            && obj.kind == b"BLOCK_RECORD"
            && let (Some(Data::Text(n)), Some(h)) = (obj.first(2), obj.handle())
        {
            block_handles
                .entry(cs.fold(n))
                .and_modify(|f| *f = None)
                .or_insert(Some(h));
        }
    }
    // 暗黙の線種・文字スタイル名も重複防止集合へ加える
    for lt in current_ltypes.iter().filter(|lt| lt.definition.is_none()) {
        if let Some(Value {
            data: Data::Text(raw),
            ..
        }) = born.text_value(2, &lt.name)
        {
            ltype_names.insert(cs.fold(&raw));
        }
    }
    for name in &implicit_text_styles {
        if let Some(Value {
            data: Data::Text(raw),
            ..
        }) = born.text_value(2, name)
        {
            style_names.insert(cs.fold(&raw));
        }
    }

    let mut plan = TablePlan {
        replaces: Vec::new(),
        removes: Vec::new(),
        adds_layer: Vec::new(),
        adds_style: Vec::new(),
        adds_ltype: Vec::new(),
        adds_dimstyle: Vec::new(),
        has_rename: false,
        has_remove: false,
    };

    for &(edit_idx, edit) in table_edits {
        let _ = born.encoder().take();
        match edit {
            Edit::AddLayer { layer: new_layer } => {
                work(cx, 1 + new_layer.name.len() as u64 / 1024, &Ref::default())?;
                // 暗黙画層がある文書で同名や並び変化が起きるケースは安全のため構造経路へ
                if state.catalog.has_implicit {
                    return Ok(Err(FastAttempt::Fallback));
                }
                let has_end = dxf_table_ends.is_none_or(|m| m.contains_key(b"LAYER".as_slice()));
                let planned = zero_layer.and_then(|zero| {
                    let mut values = layer::template(zero, target);
                    layer::write(&born, &mut values, new_layer, None)?;
                    let raw = layer::value_name(&values)?.to_vec();
                    let folded = cs.fold(&raw);
                    (!layer::fixed_name(&folded) && has_end && layer_names.insert(folded))
                        .then_some((values, raw))
                });
                match planned {
                    Some((values, name_bytes)) => plan.adds_layer.push(PlannedAdd {
                        edit_idx,
                        kind: TableKind::Layer,
                        values,
                        name_bytes,
                    }),
                    None => {
                        return Ok(Err(reject_table_edit(
                            state,
                            single_edit,
                            "add_layer",
                            TableKind::Layer,
                            target,
                            None,
                            born.encoder().take(),
                            cx,
                        )?));
                    }
                }
            }
            Edit::ReplaceLayer {
                target: seen,
                layer: new_layer,
            } => {
                work(cx, 1 + new_layer.name.len() as u64 / 1024, &Ref::default())?;
                let Some((active_idx, was)) = current_layers
                    .iter()
                    .enumerate()
                    .find(|(_, l)| id::layer(l) == seen.id)
                else {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_MISSING)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                };
                let cur_hash = Hash::layer_checked(was, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic().at(was.source.clone()));
                    Error::Stopped(stop)
                })?;
                if cur_hash != seen.hash {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_STALE)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                }
                if state.noted_elsewhere.contains(&was.source) {
                    return Ok(Err(FastAttempt::Fallback));
                }
                let Some(&slot) = state.catalog.active_layer_slots.get(active_idx) else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                let found = seen_targets
                    .insert(seen.id.as_str())
                    .then(|| find_shell_table_record(state, &was.source, layer::is_layer))
                    .flatten();
                let named_in_obj = if let Some((pos, _)) = found
                    && target == Target::Dxf
                    && let Some(obj) = state.shell_db.objects().get(pos)
                    && let (
                        Some(old),
                        Some(Value {
                            data: Data::Text(req),
                            ..
                        }),
                    ) = (layer::name_of(obj), born.text_value(2, &new_layer.name))
                    && !cs.same(old, &req)
                {
                    shell_layer_named_in_objects(&state.shell_db, old, cs, cx, &was.source)?
                } else {
                    false
                };
                let planned = found.and_then(|(pos, rec_id)| {
                    let obj = state.shell_db.objects().get(pos)?;
                    let mut values = obj.values.clone();
                    layer::write(&born, &mut values, new_layer, Some((obj, was)))?;
                    let old = layer::name_of(obj)?.to_vec();
                    let name = layer::value_name(&values)?.to_vec();
                    if !cs.same(&old, &name) {
                        let free = !layer_names.contains(&cs.fold(&name))
                            && !layer::fixed_name(&name)
                            && !named_in_obj;
                        free.then_some(())?;
                        layer_names.remove(&cs.fold(&old));
                        layer_names.insert(cs.fold(&name));
                    }
                    Some(PlannedReplace {
                        edit_idx,
                        kind: TableKind::Layer,
                        target_id: seen.id.clone(),
                        shell_pos: pos,
                        rec_id,
                        handle: obj.handle(),
                        slot_or_idx: slot as usize,
                        old_values: obj.values.clone(),
                        new_values: values,
                        old_name: old,
                        new_name: name,
                    })
                });
                match planned {
                    Some(rep) => {
                        if rep.old_name != rep.new_name {
                            plan.has_rename = true;
                        }
                        plan.replaces.push(rep);
                    }
                    None => {
                        return Ok(Err(reject_table_edit(
                            state,
                            single_edit,
                            "replace_layer",
                            TableKind::Layer,
                            target,
                            Some(&was.source),
                            born.encoder().take(),
                            cx,
                        )?));
                    }
                }
            }
            Edit::RemoveLayer { target: seen } => {
                let Some((active_idx, was)) = current_layers
                    .iter()
                    .enumerate()
                    .find(|(_, l)| id::layer(l) == seen.id)
                else {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_MISSING)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                };
                let cur_hash = Hash::layer_checked(was, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic().at(was.source.clone()));
                    Error::Stopped(stop)
                })?;
                if cur_hash != seen.hash {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_STALE)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                }
                if state.noted_elsewhere.contains(&was.source) {
                    return Ok(Err(FastAttempt::Fallback));
                }
                let Some(&slot) = state.catalog.active_layer_slots.get(active_idx) else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                work(cx, changes.edits.len() as u64, &was.source)?;
                let pointed_edit = changes.edits.iter().any(|other| match other {
                    Edit::Add { element, .. } => match element.as_ref() {
                        zumen_drawing::Placed::Model(e) => e.layer == was.id,
                        zumen_drawing::Placed::Paper(e) => e.layer == was.id,
                    },
                    Edit::Restyle { style, .. } => style.layer == Some(was.id),
                    _ => false,
                });
                let unstable = current_layers
                    .iter()
                    .any(|l| l.id.0 > was.id.0 && !matches!(l.source.key(), Some(Key::Handle(_))));
                let found = (seen_targets.insert(seen.id.as_str()) && !pointed_edit && !unstable)
                    .then(|| find_shell_table_record(state, &was.source, layer::is_layer))
                    .flatten();
                let planned = match found {
                    Some((pos, rec_id)) => {
                        let Some(obj) = state.shell_db.objects().get(pos) else {
                            return Ok(Err(FastAttempt::Fallback));
                        };
                        if layer::removable(obj) {
                            plan_table_remove_record(
                                state,
                                TableKind::Layer,
                                edit_idx,
                                pos,
                                rec_id,
                                obj,
                                slot as usize,
                                Some(slot),
                                dwg_ctx,
                                cx,
                                &was.source,
                            )?
                        } else {
                            None
                        }
                    }
                    None => None,
                };
                match planned {
                    Some(rem) => {
                        layer_names.remove(&cs.fold(&rem.old_name));
                        plan.has_remove = true;
                        plan.removes.push(rem);
                    }
                    None => {
                        return Ok(Err(reject_table_edit(
                            state,
                            single_edit,
                            "remove_layer",
                            TableKind::Layer,
                            target,
                            Some(&was.source),
                            None,
                            cx,
                        )?));
                    }
                }
            }
            Edit::AddLineType { line_type: new_lt } => {
                work(cx, 1 + new_lt.name.len() as u64 / 1024, &Ref::default())?;
                let unstable = current_ltypes.iter().any(|lt| lt.definition.is_none());
                let has_end = dxf_table_ends.is_none_or(|m| m.contains_key(b"LTYPE".as_slice()));
                let planned = continuous_ltype.and_then(|cont| {
                    let mut values = line_type::template(cont, target);
                    line_type::write(&born, &mut values, new_lt, None, target)?;
                    let raw = line_type::value_name(&values)?.to_vec();
                    let folded = cs.fold(&raw);
                    (!unstable
                        && !line_type::fixed_name(&folded)
                        && has_end
                        && ltype_names.insert(folded))
                    .then_some((values, raw))
                });
                match planned {
                    Some((values, name_bytes)) => plan.adds_ltype.push(PlannedAdd {
                        edit_idx,
                        kind: TableKind::LineType,
                        values,
                        name_bytes,
                    }),
                    None => {
                        return Ok(Err(reject_table_edit(
                            state,
                            single_edit,
                            "add_line_type",
                            TableKind::LineType,
                            target,
                            None,
                            born.encoder().take(),
                            cx,
                        )?));
                    }
                }
            }
            Edit::ReplaceLineType {
                target: seen,
                line_type: new_lt,
            } => {
                work(cx, 1 + new_lt.name.len() as u64 / 1024, &Ref::default())?;
                let Some((active_idx, was)) = current_ltypes
                    .iter()
                    .enumerate()
                    .find(|(_, lt)| id::line_type(lt) == seen.id)
                else {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_MISSING)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                };
                let cur_hash = Hash::line_type_checked(was, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic().at(was.source.clone()));
                    Error::Stopped(stop)
                })?;
                if cur_hash != seen.hash {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_STALE)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                }
                if state.noted_elsewhere.contains(&was.source) {
                    return Ok(Err(FastAttempt::Fallback));
                }
                let Some(&slot) = state.catalog.active_line_type_slots.get(active_idx) else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                let found = seen_targets
                    .insert(seen.id.as_str())
                    .then(|| find_shell_table_record(state, &was.source, line_type::is_line_type))
                    .flatten();
                let named = if let Some((pos, _)) = found
                    && target == Target::Dxf
                    && let Some(obj) = state.shell_db.objects().get(pos)
                    && let (
                        Some(Data::Text(old)),
                        Some(Value {
                            data: Data::Text(req),
                            ..
                        }),
                    ) = (obj.first(2), born.text_value(2, &new_lt.name))
                    && !cs.same(old, &req)
                {
                    shell_ltype_named_elsewhere(&state.shell_db, old, cs, cx, &was.source)?
                } else {
                    false
                };
                let planned = found.and_then(|(pos, rec_id)| {
                    let obj = state.shell_db.objects().get(pos)?;
                    let mut values = obj.values.clone();
                    line_type::write(&born, &mut values, new_lt, Some((obj, was)), target)?;
                    let Some(Data::Text(old)) = obj.first(2) else {
                        return None;
                    };
                    let name = line_type::value_name(&values)?.to_vec();
                    if !cs.same(old, &name) {
                        let free = !ltype_names.contains(&cs.fold(&name))
                            && !line_type::fixed_name(&name)
                            && !named;
                        free.then_some(())?;
                        ltype_names.remove(&cs.fold(old));
                        ltype_names.insert(cs.fold(&name));
                    }
                    Some(PlannedReplace {
                        edit_idx,
                        kind: TableKind::LineType,
                        target_id: seen.id.clone(),
                        shell_pos: pos,
                        rec_id,
                        handle: obj.handle(),
                        slot_or_idx: slot as usize,
                        old_values: obj.values.clone(),
                        new_values: values,
                        old_name: old.clone(),
                        new_name: name,
                    })
                });
                match planned {
                    Some(rep) => {
                        if rep.old_name != rep.new_name {
                            plan.has_rename = true;
                        }
                        plan.replaces.push(rep);
                    }
                    None => {
                        return Ok(Err(reject_table_edit(
                            state,
                            single_edit,
                            "replace_line_type",
                            TableKind::LineType,
                            target,
                            Some(&was.source),
                            born.encoder().take(),
                            cx,
                        )?));
                    }
                }
            }
            Edit::RemoveLineType { target: seen } => {
                let Some((active_idx, was)) = current_ltypes
                    .iter()
                    .enumerate()
                    .find(|(_, lt)| id::line_type(lt) == seen.id)
                else {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_MISSING)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                };
                let cur_hash = Hash::line_type_checked(was, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic().at(was.source.clone()));
                    Error::Stopped(stop)
                })?;
                if cur_hash != seen.hash {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_STALE)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                }
                if state.noted_elsewhere.contains(&was.source) {
                    return Ok(Err(FastAttempt::Fallback));
                }
                let Some(&slot) = state.catalog.active_line_type_slots.get(active_idx) else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                work(cx, changes.edits.len() as u64, &was.source)?;
                let own = Inherit::Own(was.id);
                let pointed_edit = changes.edits.iter().any(|other| match other {
                    Edit::Add { element, .. } => match element.as_ref() {
                        zumen_drawing::Placed::Model(e) => e.style.line_type == own,
                        zumen_drawing::Placed::Paper(e) => e.style.line_type == own,
                    },
                    Edit::Restyle { style, .. } => style.line_type == Some(own),
                    Edit::ReplaceLayer { layer, .. } | Edit::AddLayer { layer } => {
                        layer.style.is_some_and(|st| st.line_type == Some(was.id))
                    }
                    _ => false,
                });
                let unstable = current_ltypes.iter().any(|lt| {
                    lt.id.0 > was.id.0 && !matches!(lt.source.key(), Some(Key::Handle(_)))
                });
                let found = (seen_targets.insert(seen.id.as_str()) && !pointed_edit && !unstable)
                    .then(|| find_shell_table_record(state, &was.source, line_type::is_line_type))
                    .flatten();
                let planned = match found {
                    Some((pos, rec_id)) => {
                        let Some(obj) = state.shell_db.objects().get(pos) else {
                            return Ok(Err(FastAttempt::Fallback));
                        };
                        if line_type::removable(obj) {
                            plan_table_remove_record(
                                state,
                                TableKind::LineType,
                                edit_idx,
                                pos,
                                rec_id,
                                obj,
                                slot as usize,
                                Some(slot),
                                dwg_ctx,
                                cx,
                                &was.source,
                            )?
                        } else {
                            None
                        }
                    }
                    None => None,
                };
                match planned {
                    Some(rem) => {
                        ltype_names.remove(&cs.fold(&rem.old_name));
                        plan.has_remove = true;
                        plan.removes.push(rem);
                    }
                    None => {
                        return Ok(Err(reject_table_edit(
                            state,
                            single_edit,
                            "remove_line_type",
                            TableKind::LineType,
                            target,
                            Some(&was.source),
                            None,
                            cx,
                        )?));
                    }
                }
            }
            Edit::AddTextStyle { style: new_style } => {
                work(cx, 1 + new_style.name.len() as u64 / 1024, &Ref::default())?;
                let unstable = !implicit_text_styles.is_empty();
                let has_end = dxf_table_ends.is_none_or(|m| m.contains_key(b"STYLE".as_slice()));
                let planned = standard_style.and_then(|std_obj| {
                    let mut values = text_style::template(std_obj, target);
                    text_style::write(&born, &mut values, new_style, None)?;
                    let Some(Data::Text(raw)) = layer::find(&values, 2) else {
                        return None;
                    };
                    let raw = raw.clone();
                    let folded = cs.fold(&raw);
                    (!unstable && has_end && style_names.insert(folded)).then_some((values, raw))
                });
                match planned {
                    Some((values, name_bytes)) => plan.adds_style.push(PlannedAdd {
                        edit_idx,
                        kind: TableKind::TextStyle,
                        values,
                        name_bytes,
                    }),
                    None => {
                        return Ok(Err(reject_table_edit(
                            state,
                            single_edit,
                            "add_text_style",
                            TableKind::TextStyle,
                            target,
                            None,
                            born.encoder().take(),
                            cx,
                        )?));
                    }
                }
            }
            Edit::ReplaceTextStyle {
                target: seen,
                style: new_style,
            } => {
                work(cx, 1 + new_style.name.len() as u64 / 1024, &Ref::default())?;
                let found_style = state
                    .defined_text_styles
                    .iter()
                    .enumerate()
                    .find(|(idx, s)| id::text_style(s, *idx) == seen.id);
                let Some((style_idx, was)) = found_style else {
                    // 暗黙の文字スタイルに対する置き換えは構造経路と同じ診断で拒む
                    let is_implicit = implicit_text_styles.iter().enumerate().any(|(i, name)| {
                        let s = TextStyle {
                            name: name.clone(),
                            definition: None,
                            source: Ref::default(),
                        };
                        id::text_style(&s, state.defined_text_styles.len() + i) == seen.id
                    });
                    if is_implicit {
                        return Ok(Err(FastAttempt::Fallback));
                    }
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_MISSING)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                };
                if Hash::text_style(was) != seen.hash {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_STALE)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                }
                if state.noted_elsewhere.contains(&was.source) {
                    return Ok(Err(FastAttempt::Fallback));
                }
                let found = seen_targets
                    .insert(seen.id.as_str())
                    .then(|| find_shell_table_record(state, &was.source, text_style::is_style))
                    .flatten();
                let named = if let Some((pos, _)) = found
                    && target == Target::Dxf
                    && let Some(obj) = state.shell_db.objects().get(pos)
                    && let (
                        Some(Data::Text(old)),
                        Some(Value {
                            data: Data::Text(req),
                            ..
                        }),
                    ) = (obj.first(2), born.text_value(2, &new_style.name))
                    && !cs.same(old, &req)
                {
                    shell_style_named_elsewhere(&state.shell_db, old, cs, cx, &was.source)?
                } else {
                    false
                };
                let planned = found.and_then(|(pos, rec_id)| {
                    let obj = state.shell_db.objects().get(pos)?;
                    let mut values = obj.values.clone();
                    text_style::write(&born, &mut values, new_style, Some((obj, was)))?;
                    let Some(Data::Text(old)) = obj.first(2) else {
                        return None;
                    };
                    let Some(Data::Text(name)) = layer::find(&values, 2) else {
                        return None;
                    };
                    let name = name.clone();
                    if !cs.same(old, &name) {
                        let free = !style_names.contains(&cs.fold(&name)) && !named;
                        free.then_some(())?;
                        style_names.remove(&cs.fold(old));
                        style_names.insert(cs.fold(&name));
                    }
                    Some(PlannedReplace {
                        edit_idx,
                        kind: TableKind::TextStyle,
                        target_id: seen.id.clone(),
                        shell_pos: pos,
                        rec_id,
                        handle: obj.handle(),
                        slot_or_idx: style_idx,
                        old_values: obj.values.clone(),
                        new_values: values,
                        old_name: old.clone(),
                        new_name: name,
                    })
                });
                match planned {
                    Some(rep) => {
                        if rep.old_name != rep.new_name {
                            plan.has_rename = true;
                        }
                        plan.replaces.push(rep);
                    }
                    None => {
                        return Ok(Err(reject_table_edit(
                            state,
                            single_edit,
                            "replace_text_style",
                            TableKind::TextStyle,
                            target,
                            Some(&was.source),
                            born.encoder().take(),
                            cx,
                        )?));
                    }
                }
            }
            Edit::RemoveTextStyle { target: seen } => {
                let found_style = state
                    .defined_text_styles
                    .iter()
                    .enumerate()
                    .find(|(idx, s)| id::text_style(s, *idx) == seen.id);
                let Some((style_idx, was)) = found_style else {
                    let is_implicit = implicit_text_styles.iter().enumerate().any(|(i, name)| {
                        let s = TextStyle {
                            name: name.clone(),
                            definition: None,
                            source: Ref::default(),
                        };
                        id::text_style(&s, state.defined_text_styles.len() + i) == seen.id
                    });
                    if is_implicit {
                        return Ok(Err(FastAttempt::Fallback));
                    }
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_MISSING)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                };
                if Hash::text_style(was) != seen.hash {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_STALE)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                }
                if state.noted_elsewhere.contains(&was.source) {
                    return Ok(Err(FastAttempt::Fallback));
                }
                let unstable = !implicit_text_styles.is_empty()
                    || state
                        .defined_text_styles
                        .iter()
                        .skip(style_idx + 1)
                        .any(|s| !matches!(s.source.key(), Some(Key::Handle(_))));
                let found = (seen_targets.insert(seen.id.as_str()) && !unstable)
                    .then(|| find_shell_table_record(state, &was.source, text_style::is_style))
                    .flatten();
                let planned = match found {
                    Some((pos, rec_id)) => {
                        let Some(obj) = state.shell_db.objects().get(pos) else {
                            return Ok(Err(FastAttempt::Fallback));
                        };
                        if text_style::removable(obj) {
                            plan_table_remove_record(
                                state,
                                TableKind::TextStyle,
                                edit_idx,
                                pos,
                                rec_id,
                                obj,
                                style_idx,
                                None,
                                dwg_ctx,
                                cx,
                                &was.source,
                            )?
                        } else {
                            None
                        }
                    }
                    None => None,
                };
                match planned {
                    Some(rem) => {
                        style_names.remove(&cs.fold(&rem.old_name));
                        plan.has_remove = true;
                        plan.removes.push(rem);
                    }
                    None => {
                        return Ok(Err(reject_table_edit(
                            state,
                            single_edit,
                            "remove_text_style",
                            TableKind::TextStyle,
                            target,
                            Some(&was.source),
                            None,
                            cx,
                        )?));
                    }
                }
            }
            Edit::AddDimensionStyle { style: new_style } => {
                work(cx, 1 + new_style.name.len() as u64 / 1024, &Ref::default())?;
                let new_name_used = if target == Target::Dxf {
                    match born.text_value(2, &new_style.name) {
                        Some(Value {
                            data: Data::Text(raw),
                            ..
                        }) => shell_dimstyle_name_in_use(state, &raw, cx, &Ref::default())?,
                        _ => false,
                    }
                } else {
                    false
                };
                let has_end = dxf_table_ends.is_none_or(|m| m.contains_key(b"DIMSTYLE".as_slice()));
                let block_of = |name: &str| -> Option<u64> {
                    block_handles
                        .get(cs.fold(&cs.encode(name).ok()?).as_slice())
                        .copied()
                        .flatten()
                };
                let blocks: Option<dimension_style::Blocks<'_>> =
                    block_handled.then_some(&block_of);
                let named_arrows = target == Target::Dxf && !block_handled;
                let tmpl = standard_dimstyle.or(fallback_dimstyle);
                let planned = tmpl.and_then(|std_obj| {
                    let mut values = dimension_style::template(std_obj, named_arrows);
                    dimension_style::write(&born, &mut values, new_style, None, blocks)?;
                    let Some(Data::Text(raw)) = layer::find(&values, 2) else {
                        return None;
                    };
                    let raw = raw.clone();
                    let folded = cs.fold(&raw);
                    (!new_name_used && has_end && dimstyle_names.insert(folded))
                        .then_some((values, raw))
                });
                match planned {
                    Some((values, name_bytes)) => plan.adds_dimstyle.push(PlannedAdd {
                        edit_idx,
                        kind: TableKind::DimensionStyle,
                        values,
                        name_bytes,
                    }),
                    None => {
                        return Ok(Err(reject_table_edit(
                            state,
                            single_edit,
                            "add_dimension_style",
                            TableKind::DimensionStyle,
                            target,
                            None,
                            born.encoder().take(),
                            cx,
                        )?));
                    }
                }
            }
            Edit::ReplaceDimensionStyle {
                target: seen,
                style: new_style,
            } => {
                work(cx, 1 + new_style.name.len() as u64 / 1024, &Ref::default())?;
                let Some((ds_idx, was)) = state
                    .dimension_styles
                    .iter()
                    .enumerate()
                    .find(|(idx, s)| id::dimension_style(s, *idx) == seen.id)
                else {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_MISSING)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                };
                let cur_hash = Hash::dimension_style_checked(was, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic().at(was.source.clone()));
                    Error::Stopped(stop)
                })?;
                if cur_hash != seen.hash {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_STALE)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                }
                if state.noted_elsewhere.contains(&was.source) {
                    return Ok(Err(FastAttempt::Fallback));
                }
                let found = seen_targets
                    .insert(seen.id.as_str())
                    .then(|| {
                        find_shell_table_record(
                            state,
                            &was.source,
                            dimension_style::is_dimension_style,
                        )
                    })
                    .flatten();
                let named = if let Some((pos, _)) = found
                    && target == Target::Dxf
                    && let Some(obj) = state.shell_db.objects().get(pos)
                    && let (
                        Some(Data::Text(old)),
                        Some(Value {
                            data: Data::Text(req),
                            ..
                        }),
                    ) = (obj.first(2), born.text_value(2, &new_style.name))
                    && old != &req
                {
                    shell_dimstyle_named_elsewhere(state, old, cx, &was.source)?
                } else {
                    false
                };
                let new_name_used = if let Some((pos, _)) = found
                    && target == Target::Dxf
                    && let Some(obj) = state.shell_db.objects().get(pos)
                    && let (
                        Some(Data::Text(old)),
                        Some(Value {
                            data: Data::Text(req),
                            ..
                        }),
                    ) = (obj.first(2), born.text_value(2, &new_style.name))
                    && !cs.same(old, &req)
                {
                    shell_dimstyle_name_in_use(state, &req, cx, &was.source)?
                } else {
                    false
                };
                let block_of = |name: &str| -> Option<u64> {
                    block_handles
                        .get(cs.fold(&cs.encode(name).ok()?).as_slice())
                        .copied()
                        .flatten()
                };
                let blocks: Option<dimension_style::Blocks<'_>> =
                    block_handled.then_some(&block_of);
                let planned = found.and_then(|(pos, rec_id)| {
                    let obj = state.shell_db.objects().get(pos)?;
                    let mut values = obj.values.clone();
                    dimension_style::write(
                        &born,
                        &mut values,
                        new_style,
                        Some((obj, was)),
                        blocks,
                    )?;
                    let Some(Data::Text(old)) = obj.first(2) else {
                        return None;
                    };
                    let Some(Data::Text(name)) = layer::find(&values, 2) else {
                        return None;
                    };
                    let name = name.clone();
                    if old != &name
                        && (named || dimension_style::has_children(dimstyle_names.iter(), old, cs))
                    {
                        return None;
                    }
                    if !cs.same(old, &name) {
                        let free = !dimstyle_names.contains(&cs.fold(&name)) && !new_name_used;
                        free.then_some(())?;
                        dimstyle_names.remove(&cs.fold(old));
                        dimstyle_names.insert(cs.fold(&name));
                    }
                    Some(PlannedReplace {
                        edit_idx,
                        kind: TableKind::DimensionStyle,
                        target_id: seen.id.clone(),
                        shell_pos: pos,
                        rec_id,
                        handle: obj.handle(),
                        slot_or_idx: ds_idx,
                        old_values: obj.values.clone(),
                        new_values: values,
                        old_name: old.clone(),
                        new_name: name,
                    })
                });
                match planned {
                    Some(rep) => {
                        if rep.old_name != rep.new_name {
                            plan.has_rename = true;
                        }
                        plan.replaces.push(rep);
                    }
                    None => {
                        return Ok(Err(reject_table_edit(
                            state,
                            single_edit,
                            "replace_dimension_style",
                            TableKind::DimensionStyle,
                            target,
                            Some(&was.source),
                            born.encoder().take(),
                            cx,
                        )?));
                    }
                }
            }
            Edit::RemoveDimensionStyle { target: seen } => {
                let Some((ds_idx, was)) = state
                    .dimension_styles
                    .iter()
                    .enumerate()
                    .find(|(idx, s)| id::dimension_style(s, *idx) == seen.id)
                else {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_MISSING)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                };
                let cur_hash = Hash::dimension_style_checked(was, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic().at(was.source.clone()));
                    Error::Stopped(stop)
                })?;
                if cur_hash != seen.hash {
                    if single_edit {
                        cx.report(
                            Diagnostic::new(codes::CHANGE_ELEMENT_STALE)
                                .with("id", seen.id.as_str()),
                        );
                        return Ok(Err(FastAttempt::Err(Error::Rejected)));
                    }
                    return Ok(Err(FastAttempt::Fallback));
                }
                if state.noted_elsewhere.contains(&was.source) {
                    return Ok(Err(FastAttempt::Fallback));
                }
                let unstable = state
                    .dimension_styles
                    .iter()
                    .skip(ds_idx + 1)
                    .any(|s| !matches!(s.source.key(), Some(Key::Handle(_))));
                let found = (seen_targets.insert(seen.id.as_str()) && !unstable)
                    .then(|| {
                        find_shell_table_record(
                            state,
                            &was.source,
                            dimension_style::is_dimension_style,
                        )
                    })
                    .flatten();
                let planned = match found {
                    Some((pos, rec_id)) => {
                        let Some(obj) = state.shell_db.objects().get(pos) else {
                            return Ok(Err(FastAttempt::Fallback));
                        };
                        let children = match obj.first(2) {
                            Some(Data::Text(n)) => {
                                dimension_style::has_children(dimstyle_names.iter(), n, cs)
                            }
                            _ => true,
                        };
                        if dimension_style::removable(obj) && !children {
                            plan_table_remove_record(
                                state,
                                TableKind::DimensionStyle,
                                edit_idx,
                                pos,
                                rec_id,
                                obj,
                                ds_idx,
                                None,
                                dwg_ctx,
                                cx,
                                &was.source,
                            )?
                        } else {
                            None
                        }
                    }
                    None => None,
                };
                match planned {
                    Some(rem) => {
                        dimstyle_names.remove(&cs.fold(&rem.old_name));
                        plan.has_remove = true;
                        plan.removes.push(rem);
                    }
                    None => {
                        return Ok(Err(reject_table_edit(
                            state,
                            single_edit,
                            "remove_dimension_style",
                            TableKind::DimensionStyle,
                            target,
                            Some(&was.source),
                            None,
                            cx,
                        )?));
                    }
                }
            }
            _ => return Ok(Err(FastAttempt::Fallback)),
        }
    }

    // 同一バッチ内で削除した線種を、同じバッチ内で追加・更新した画層が指していないか確かめる
    for rem in &plan.removes {
        if rem.kind == TableKind::LineType {
            let refers_removed = plan
                .adds_layer
                .iter()
                .map(|a| a.values.as_slice())
                .chain(
                    plan.replaces
                        .iter()
                        .filter(|r| r.kind == TableKind::Layer)
                        .map(|r| r.new_values.as_slice()),
                )
                .any(|vals| {
                    vals.iter().any(|v| {
                        v.code == 6 && matches!(&v.data, Data::Text(t) if cs.same(t, &rem.old_name))
                    })
                });
            if refers_removed {
                return Ok(Err(FastAttempt::Fallback));
            }
        }
    }

    Ok(Ok(plan))
}

#[allow(clippy::too_many_arguments)]
fn plan_table_remove_record(
    state: &LiveState,
    kind: TableKind,
    edit_idx: usize,
    pos: usize,
    rec_id: u32,
    obj: &Object,
    slot_or_idx: usize,
    slot_opt: Option<u32>,
    dwg_ctx: Option<&DwgLiveBacking>,
    cx: &mut Cx<'_>,
    place: &Ref,
) -> Result<Option<PlannedRemove>, Error> {
    let Some(handle) = obj.handle() else {
        return Ok(None);
    };
    let Some(Data::Text(old_name)) = obj.first(2) else {
        return Ok(None);
    };
    let Some(owned) = owned_xdictionary(&state.shell_db, obj, cx, place)? else {
        return Ok(None);
    };
    let owned_handles: BTreeSet<u64> = owned.values().copied().collect();
    let skip_shell: BTreeSet<usize> = owned.keys().copied().chain([pos]).collect();
    if table_record_referenced(state, kind, &skip_shell, obj, slot_opt, cx, place)? {
        return Ok(None);
    }
    if shell_pointed(&state.shell_db, &skip_shell, &owned_handles, cx, place)?
        || state
            .model_refs
            .any_other_entity_refs_handles(&owned_handles, &BTreeSet::new())
    {
        return Ok(None);
    }
    let mut group_records = Vec::with_capacity(skip_shell.len());
    for &p in &skip_shell {
        let Some(rec) = state.shell_record_ids.get(p).copied().flatten() else {
            return Ok(None);
        };
        let Some(o) = state.shell_db.objects().get(p) else {
            return Ok(None);
        };
        let Some(h) = o.handle() else {
            return Ok(None);
        };
        group_records.push((rec, h, o.owner()));
    }
    let dwg_control_op = if let Some(dwg) = dwg_ctx {
        let group_usize: Vec<(usize, u64, Option<u64>)> = group_records
            .iter()
            .map(|&(r, h, p)| (r as usize, h, p))
            .collect();
        let Some(op) = dwg.single.can_unlink_table_record(
            &dwg.base_file,
            rec_id as usize,
            handle,
            kind.dxf_kind(),
            &obj.values,
            &group_usize,
            &dwg.owner_count_deltas,
        ) else {
            return Ok(None);
        };
        Some(op)
    } else {
        None
    };
    Ok(Some(PlannedRemove {
        edit_idx,
        kind,
        shell_pos: pos,
        handle,
        slot_or_idx,
        old_name: old_name.clone(),
        skip_shell,
        dwg_control_op,
        group_records,
    }))
}

fn make_table_lifter<'a>(state: &LiveState, empty_layouts: &'a BTreeMap<u64, usize>) -> Lifter<'a> {
    let ver = state.single_tables.version.as_slice();
    Lifter {
        layouts: empty_layouts,
        sheet: SHEET,
        charset: state.charset,
        fit_data: ver >= FIT_DATA,
        table_content: ver >= TABLE_CONTENT,
        version: (!ver.is_empty()).then(|| String::from_utf8_lossy(ver).into_owned()),
        mm: state.unit.millimeters(),
        unit: state.unit,
        origin: [0.0, 0.0],
    }
}

/// 持ち上げた表のレコードと、その拡張データの下書きと、開いたときにそのレコードの分として出る診断
type LiftedEntry<T> = (T, Vec<Draft>, Vec<Diagnostic>);

/// 画層のレコードを持ち上げる。返す診断は、開いたときにそのレコードの分として出る診断と同じ
fn lift_layer_entry(
    state: &LiveState,
    db: &AcadDb,
    catalog: &SlotCatalog,
    object: &Object,
    cx: &mut Cx<'_>,
) -> Result<Option<LiftedEntry<Layer>>, Error> {
    let empty_layouts = BTreeMap::new();
    let lifter = make_table_lifter(state, &empty_layouts);
    let mut out = Out {
        line_types: catalog.build_line_types(),
        ..Out::default()
    };
    for (idx, lt) in out.line_types.iter().enumerate() {
        let id = LineTypeId(idx as u32);
        out.line_type_names
            .entry(lt.name.to_ascii_lowercase())
            .or_insert(id);
        if let Some(Key::Handle(h)) = lt.source.key() {
            out.line_type_handles.entry(h).or_insert(id);
        }
    }
    let src = source(object);
    if lifter.layer_record(object, src.clone(), &mut out).is_err() {
        return Ok(None);
    }
    let Some(mut layer) = out.layers.pop() else {
        return Ok(None);
    };
    // `LayerSlotEntry::defined` には正規 ID でなく内部線種スロット番号を持たせる（`SlotCatalog::build_layers` で写像される）
    if let Some(style) = &mut layer.style
        && let Some(lt_id) = style.line_type
    {
        let Some(lt_slot) = catalog.slot_of_line_type_id(lt_id) else {
            return Ok(None);
        };
        style.line_type = Some(LineTypeId(lt_slot));
    }
    let mut drafts = Vec::new();
    let mut notes = Diagnostics::with_max_places(usize::MAX);
    if object.values.iter().any(|v| matches!(v.code, 102 | 360))
        || object.values.iter().any(|v| v.code >= 1000)
    {
        extension_work(db, object, cx)?;
        let mut quiet = Diagnostics::new();
        {
            let mut local_cx = Cx::new(cx.budget, &mut quiet, cx.cancel);
            lifter.extend(
                db,
                object,
                zumen_drawing::Position::Layer(LayerId(0)),
                &mut out,
                &mut local_cx,
            );
        }
        drafts = out.extensions;
        record_dictionary_notes(&lifter, db, object, &mut notes, cx);
    }
    Ok(Some((layer, drafts, notes.into_vec())))
}

/// 開いたときと同じ、表のレコードの拡張辞書の診断（開くときの表の読みは、XDATA でなく拡張辞書だけを読む）
fn record_dictionary_notes(
    lifter: &Lifter<'_>,
    db: &AcadDb,
    object: &Object,
    notes: &mut Diagnostics,
    cx: &mut Cx<'_>,
) {
    let mut local_cx = Cx::new(cx.budget, notes, cx.cancel);
    lifter.dictionary(
        db,
        object,
        zumen_drawing::Position::Layer(LayerId(0)),
        &mut Out::default(),
        &mut local_cx,
    );
}

/// 線種のレコードを持ち上げる。返す診断は、開いたときにそのレコードの分として出る診断と同じ
fn lift_line_type_entry(
    state: &LiveState,
    db: &AcadDb,
    object: &Object,
    cx: &mut Cx<'_>,
) -> Result<Option<LiftedEntry<LineType>>, Error> {
    let empty_layouts = BTreeMap::new();
    let lifter = make_table_lifter(state, &empty_layouts);
    let mut out = Out::default();
    let src = source(object);
    let mut notes = Diagnostics::with_max_places(usize::MAX);
    let res = {
        let mut local_cx = Cx::new(cx.budget, &mut notes, cx.cancel);
        lifter.line_type_record(db, object, src.clone(), &mut out, &mut local_cx)
    };
    if res.is_err() {
        return Ok(None);
    }
    let Some(lt) = out.line_types.pop() else {
        return Ok(None);
    };
    let mut drafts = Vec::new();
    if object.values.iter().any(|v| matches!(v.code, 102 | 360))
        || object.values.iter().any(|v| v.code >= 1000)
    {
        extension_work(db, object, cx)?;
        let mut quiet2 = Diagnostics::new();
        {
            let mut local_cx = Cx::new(cx.budget, &mut quiet2, cx.cancel);
            lifter.extend(
                db,
                object,
                zumen_drawing::Position::LineType(LineTypeId(0)),
                &mut out,
                &mut local_cx,
            );
        }
        drafts = out.extensions;
        record_dictionary_notes(&lifter, db, object, &mut notes, cx);
    }
    Ok(Some((lt, drafts, notes.into_vec())))
}

fn lift_text_style_entry(state: &LiveState, object: &Object) -> Option<TextStyle> {
    let empty_layouts = BTreeMap::new();
    let lifter = make_table_lifter(state, &empty_layouts);
    let mut out = Out::default();
    let src = source(object);
    lifter.text_style_record(object, src, &mut out).ok()?;
    out.text_styles.pop()
}

fn lift_dimension_style_entry(
    state: &LiveState,
    db: &AcadDb,
    object: &Object,
) -> Option<(DimensionStyle, Option<DimensionDisplayRecord>)> {
    let empty_layouts = BTreeMap::new();
    let lifter = make_table_lifter(state, &empty_layouts);
    let mut out = Out::default();
    let src = source(object);
    lifter
        .dimension_style_record(db, object, src, &mut out)
        .ok()?;
    let style = out.dimension_styles.pop()?;
    let disp = out.dimension_display.pop();
    Some((style, disp))
}

/// 殻 DB の全 `DIMSTYLE` レコードから `dimension_display` を再構築する（O(寸法スタイル数)）
fn rebuild_dimension_display(state: &LiveState, db: &AcadDb) -> Vec<DimensionDisplayRecord> {
    let empty_layouts = BTreeMap::new();
    let lifter = make_table_lifter(state, &empty_layouts);
    let mut out = Out::default();
    for obj in db.objects() {
        if dimension_style::is_dimension_style(obj) {
            let _ = lifter.dimension_style_record(db, obj, source(obj), &mut out);
        }
    }
    out.dimension_display
}

/// 殻 DB の表レコードから `single_tables.names` を再構築する（O(殻サイズ)）
fn rebuild_single_table_names(
    db: &AcadDb,
    cs: Charset,
) -> Arc<BTreeMap<&'static [u8], BTreeMap<String, String>>> {
    const TABLES: [&[u8]; 5] = [b"LAYER", b"LTYPE", b"STYLE", b"BLOCK_RECORD", b"DIMSTYLE"];
    let mut names: BTreeMap<&'static [u8], BTreeMap<String, String>> = BTreeMap::new();
    for obj in db.objects() {
        if !is_shell_live_non_entity(obj) {
            continue;
        }
        let Some(&table) = TABLES.iter().find(|&&t| obj.kind == t) else {
            continue;
        };
        let Some(Data::Text(raw)) = obj.first(2) else {
            continue;
        };
        let Some(decoded) = cs.decode(raw) else {
            continue;
        };
        names
            .entry(table)
            .or_default()
            .insert(decoded.to_lowercase(), decoded);
    }
    Arc::new(names)
}

fn rebuild_catalog_layer_maps(catalog: &mut SlotCatalog) {
    catalog.by_layer_lower.clear();
    for (idx, &slot) in catalog.active_layer_slots.iter().enumerate() {
        if let Some(remap) = catalog.layer_remap.get_mut(slot as usize) {
            *remap = LayerId(idx as u32);
        }
        if let Some(entry) = catalog.layers.get(slot as usize) {
            catalog
                .by_layer_lower
                .entry(entry.name.to_ascii_lowercase())
                .or_insert(slot);
        }
    }
}

fn rebuild_catalog_ltype_maps(catalog: &mut SlotCatalog) {
    catalog.by_line_type_lower.clear();
    for (idx, &slot) in catalog.active_line_type_slots.iter().enumerate() {
        if let Some(remap) = catalog.line_type_remap.get_mut(slot as usize) {
            *remap = LineTypeId(idx as u32);
        }
        if let Some(entry) = catalog.line_types.get(slot as usize) {
            catalog
                .by_line_type_lower
                .entry(entry.name.to_ascii_lowercase())
                .or_insert(slot);
        }
    }
}

/// 文字スタイル・寸法スタイルの改名で要素内の文字列名が変わる箇所を `TableStep`・`symbol_edits`・`sheet_plan` へ積む
#[allow(clippy::too_many_arguments)]
fn stage_style_string_renames(
    state: &LiveState,
    kind: TableKind,
    old_name: &[u8],
    new_name: &[u8],
    step: &mut TableStep,
    symbol_edits: &mut Vec<(u32, u32, Element<ModelPoint>, Element<ModelPoint>)>,
    sheet_plan: &mut StagedSheetPlan,
    cx: &mut Cx<'_>,
) -> Result<bool, Error> {
    let cs = state.charset;
    let Some(new_str) = cs.decode(new_name) else {
        return Ok(false);
    };
    let matches_old = |s: &str| -> bool { cs.encode(s).is_ok_and(|raw| cs.same(&raw, old_name)) };
    let folded_old = cs.fold(old_name);

    match kind {
        TableKind::TextStyle => {
            // 1. 平面 6 種（`Pools::text_specs`）
            if state
                .model_refs
                .plain_style_counts
                .contains_key(&folded_old)
            {
                // `Pools::bytes` への追記は取り消しに無害だが、ここでは変更する `spec` の番号だけ控えるのは
                // `state` を可変借用できないため、参照がある平面 TEXT 改名は安全にフォールバックするか
                // 既存のプール文字列を使う。通常 0 件（追加・改名・削除）なのでフォールバックも極小。
                return Ok(false);
            }
            // 2. 一般図形
            if state
                .model_refs
                .non_plain_style_names
                .contains_key(&folded_old)
            {
                for (g_idx, g) in state.shapes.generals.iter().enumerate() {
                    work(cx, 1, &g.element.source)?;
                    let mut el = g.element.clone();
                    if rename_shape_text_style(&mut el.shape, &matches_old, &new_str) {
                        step.general_style_edits
                            .push((g_idx, g.element.clone(), el));
                    }
                }
            }
            // 3. ブロック定義と属性定義
            for (sym_idx, sym) in state.symbols.iter().enumerate() {
                for (el_idx, el) in sym.space.elements.iter().enumerate() {
                    let mut next = el.clone();
                    if rename_shape_text_style(&mut next.shape, &matches_old, &new_str) {
                        symbol_edits.push((sym_idx as u32, el_idx as u32, el.clone(), next));
                    }
                }
                for (a_idx, def) in sym.attributes.iter().enumerate() {
                    if matches_old(&def.attribute.text.style) {
                        step.symbol_attr_style_edits.push((
                            sym_idx,
                            a_idx,
                            def.attribute.text.style.clone(),
                            new_str.clone(),
                        ));
                    }
                }
            }
            // 4. 用紙の要素
            for (sh_idx, sheet) in state.sheets.iter().enumerate() {
                for (el_idx, el) in sheet.elements.iter().enumerate() {
                    let mut next = el.clone();
                    if rename_paper_shape_text_style(&mut next.shape, &matches_old, &new_str) {
                        let pos = zumen_drawing::Position::Paper {
                            sheet: sheet.id,
                            index: el_idx,
                        };
                        let existing_drafts: Vec<Draft> = state
                            .non_model_drafts
                            .iter()
                            .filter(|d| d.at == pos)
                            .cloned()
                            .collect();
                        sheet_plan.edits.push((
                            sh_idx as u32,
                            el_idx as u32,
                            el.clone(),
                            next,
                            existing_drafts,
                        ));
                    }
                }
            }
        }
        TableKind::DimensionStyle => {
            if state
                .model_refs
                .non_plain_code3_names
                .contains_key(&folded_old)
            {
                for (g_idx, g) in state.shapes.generals.iter().enumerate() {
                    work(cx, 1, &g.element.source)?;
                    let mut el = g.element.clone();
                    if rename_shape_dim_style(&mut el.shape, &matches_old, &new_str) {
                        step.general_style_edits
                            .push((g_idx, g.element.clone(), el));
                    }
                }
            }
            for (sym_idx, sym) in state.symbols.iter().enumerate() {
                for (el_idx, el) in sym.space.elements.iter().enumerate() {
                    let mut next = el.clone();
                    if rename_shape_dim_style(&mut next.shape, &matches_old, &new_str) {
                        symbol_edits.push((sym_idx as u32, el_idx as u32, el.clone(), next));
                    }
                }
            }
            for (sh_idx, sheet) in state.sheets.iter().enumerate() {
                for (el_idx, el) in sheet.elements.iter().enumerate() {
                    let mut next = el.clone();
                    if rename_paper_shape_dim_style(&mut next.shape, &matches_old, &new_str) {
                        let pos = zumen_drawing::Position::Paper {
                            sheet: sheet.id,
                            index: el_idx,
                        };
                        let existing_drafts: Vec<Draft> = state
                            .non_model_drafts
                            .iter()
                            .filter(|d| d.at == pos)
                            .cloned()
                            .collect();
                        sheet_plan.edits.push((
                            sh_idx as u32,
                            el_idx as u32,
                            el.clone(),
                            next,
                            existing_drafts,
                        ));
                    }
                }
            }
        }
        _ => {}
    }
    Ok(true)
}

fn rename_shape_text_style(
    shape: &mut Shape<ModelPoint>,
    matches_old: &dyn Fn(&str) -> bool,
    new_str: &str,
) -> bool {
    let mut changed = false;
    match shape {
        Shape::Text(t) => {
            if matches_old(&t.style) {
                t.style = new_str.to_owned();
                changed = true;
            }
        }
        Shape::Formatted(f) => {
            if matches_old(&f.style) {
                f.style = new_str.to_owned();
                changed = true;
            }
        }
        Shape::Symbol(s) => {
            for a in &mut s.attributes {
                if matches_old(&a.text.style) {
                    a.text.style = new_str.to_owned();
                    changed = true;
                }
                if let Some(f) = &mut a.formatted
                    && matches_old(&f.style)
                {
                    f.style = new_str.to_owned();
                    changed = true;
                }
            }
        }
        _ => {}
    }
    changed
}

fn rename_paper_shape_text_style(
    shape: &mut Shape<zumen_drawing::PaperPoint>,
    matches_old: &dyn Fn(&str) -> bool,
    new_str: &str,
) -> bool {
    let mut changed = false;
    match shape {
        Shape::Text(t) => {
            if matches_old(&t.style) {
                t.style = new_str.to_owned();
                changed = true;
            }
        }
        Shape::Formatted(f) => {
            if matches_old(&f.style) {
                f.style = new_str.to_owned();
                changed = true;
            }
        }
        Shape::Symbol(s) => {
            for a in &mut s.attributes {
                if matches_old(&a.text.style) {
                    a.text.style = new_str.to_owned();
                    changed = true;
                }
                if let Some(f) = &mut a.formatted
                    && matches_old(&f.style)
                {
                    f.style = new_str.to_owned();
                    changed = true;
                }
            }
        }
        _ => {}
    }
    changed
}

fn rename_shape_dim_style(
    shape: &mut Shape<ModelPoint>,
    matches_old: &dyn Fn(&str) -> bool,
    new_str: &str,
) -> bool {
    match shape {
        Shape::Dimension(d) if matches_old(&d.style) => {
            d.style = new_str.to_owned();
            true
        }
        Shape::Leader(l) if matches_old(&l.style) => {
            l.style = new_str.to_owned();
            true
        }
        _ => false,
    }
}

fn rename_paper_shape_dim_style(
    shape: &mut Shape<zumen_drawing::PaperPoint>,
    matches_old: &dyn Fn(&str) -> bool,
    new_str: &str,
) -> bool {
    match shape {
        Shape::Dimension(d) if matches_old(&d.style) => {
            d.style = new_str.to_owned();
            true
        }
        Shape::Leader(l) if matches_old(&l.style) => {
            l.style = new_str.to_owned();
            true
        }
        _ => false,
    }
}

fn apply_dxf_rename_to_values(
    kind: TableKind,
    obj_section: &Section,
    obj_kind: &[u8],
    values: &mut [Value],
    old_name: &[u8],
    new_name: &[u8],
    cs: Charset,
) -> bool {
    let mut changed = false;
    match kind {
        TableKind::Layer => {
            let entity = matches!(obj_section, Section::Entities | Section::Blocks);
            for v in values.iter_mut() {
                if ((v.code == 8 && entity) || v.code == 1003)
                    && matches!(&v.data, Data::Text(t) if cs.same(t, old_name))
                {
                    v.data = Data::Text(new_name.to_vec());
                    changed = true;
                }
            }
        }
        TableKind::LineType => {
            let naming = matches!(obj_section, Section::Entities | Section::Blocks)
                || (*obj_section == Section::Tables && obj_kind == b"LAYER");
            if naming {
                for v in values.iter_mut() {
                    if v.code == 6 && matches!(&v.data, Data::Text(t) if cs.same(t, old_name)) {
                        v.data = Data::Text(new_name.to_vec());
                        changed = true;
                    }
                }
            }
        }
        TableKind::TextStyle => {
            if matches!(obj_section, Section::Entities | Section::Blocks) {
                for v in values.iter_mut() {
                    if v.code == 7 && matches!(&v.data, Data::Text(t) if cs.same(t, old_name)) {
                        v.data = Data::Text(new_name.to_vec());
                        changed = true;
                    }
                }
            }
        }
        TableKind::DimensionStyle => {
            let dimmed = matches!(obj_section, Section::Entities | Section::Blocks)
                && matches!(
                    obj_kind,
                    b"DIMENSION"
                        | b"ARC_DIMENSION"
                        | b"LARGE_RADIAL_DIMENSION"
                        | b"LEADER"
                        | b"TOLERANCE"
                );
            if dimmed {
                for v in values.iter_mut() {
                    if v.code == 3 && matches!(&v.data, Data::Text(t) if cs.same(t, old_name)) {
                        v.data = Data::Text(new_name.to_vec());
                        changed = true;
                    }
                }
            }
        }
    }
    changed
}

fn dxf_seed_from_values(handseed: Option<&[Value]>) -> Option<u64> {
    handseed.and_then(|vals| {
        vals.iter().find_map(|v| match v.data {
            Data::Handle(h) if v.code == 5 => Some(h),
            _ => None,
        })
    })
}

/// DXF（ASCII・バイナリ共通）の表編集バッチをステージングする
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_table_edits_dxf<'e>(
    state: &LiveState,
    dxf: &DxfLiveBacking,
    changes: &'e Changes,
    table_edits: &[(usize, &'e Edit)],
    has_other_edits: bool,
    single_edit: bool,
    seen_targets: &mut BTreeSet<&'e str>,
    cur_max_h: &mut Option<u64>,
    next_born_rec: &mut u32,
    next_shell_pos: &mut usize,
    record_ops: &mut Vec<DxfRecordOp>,
    born_added: &mut Vec<(u32, OverlayRecord, Vec<Value>)>,
    removed_records: &mut Vec<u32>,
    header_extra_edits: &mut BTreeMap<Vec<u8>, Vec<Value>>,
    staged_shell_ops: &mut Vec<ShellOp>,
    staged_removed_shell: &mut BTreeSet<usize>,
    symbol_edits: &mut Vec<(u32, u32, Element<ModelPoint>, Element<ModelPoint>)>,
    sheet_plan: &mut StagedSheetPlan,
    model_ref_delta: &mut ModelRefDelta,
    cx: &mut Cx<'_>,
) -> Result<StageTableResult, Error> {
    let seed = dxf_seed_from_values(dxf.header.handseed.as_deref());
    let next_h = next_handle_from(*cur_max_h, seed);
    let plan = match plan_table_edits(
        state,
        changes,
        table_edits,
        Target::Dxf,
        next_h,
        seen_targets,
        single_edit,
        Some(&dxf.table_end_records),
        None,
        cx,
    )? {
        Ok(p) => p,
        Err(attempt) => return Ok(Err(attempt)),
    };
    let has_adds = !plan.adds_layer.is_empty()
        || !plan.adds_style.is_empty()
        || !plan.adds_ltype.is_empty()
        || !plan.adds_dimstyle.is_empty();
    if has_other_edits
        && (plan.has_rename || plan.has_remove || (!removed_records.is_empty() && has_adds))
    {
        return Ok(Err(FastAttempt::Fallback));
    }
    if plan.has_remove && has_adds {
        // 同一バッチで最大ハンドルを削除＋追加すると `next_free_handle` が下がりうる
        if seed.is_none_or(|s| cur_max_h.is_some_and(|m| s <= m)) {
            return Ok(Err(FastAttempt::Fallback));
        }
    }
    // 同じ表の複数変更や改名＋追加が絡む複雑な表バッチは安全にフォールバック可能か確認
    let multiple_renames = plan
        .replaces
        .iter()
        .filter(|r| r.old_name != r.new_name)
        .count()
        > 1;
    if multiple_renames {
        return Ok(Err(FastAttempt::Fallback));
    }

    let cs = state.charset;
    // 更新後の殻 DB 作業用クローン（殻サイズのみ、モデル空間 100 万件は含まない）
    let mut work_shell = state.shell_db.clone();
    let mut touched_dxf_recs: BTreeSet<u32> = BTreeSet::new();

    // 1. 表の置き換えを適用
    for rep in &plan.replaces {
        if !touched_dxf_recs.insert(rep.rec_id) {
            return Ok(Err(FastAttempt::Fallback));
        }
        let Some(op) =
            stage_dxf_record_op(dxf, rep.rec_id, &rep.old_values, rep.new_values.clone())
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        record_ops.push(op);
        if let Some(obj) = work_shell.objects().get(rep.shell_pos).cloned() {
            let mut next_obj = obj;
            next_obj.values = rep.new_values.clone();
            work_shell.swap_object(rep.shell_pos, next_obj);
        }
    }

    // 2. 表の削除を適用
    for rem in &plan.removes {
        for &(r, _, _) in &rem.group_records {
            removed_records.push(r);
        }
        for &p in &rem.skip_shell {
            if let Some(obj) = state.shell_db.objects().get(p) {
                let rec_opt = state.shell_record_ids.get(p).copied().flatten();
                staged_removed_shell.insert(p);
                staged_shell_ops.push(ShellOp::Tombstone {
                    pos: p,
                    record: rec_opt,
                    object: obj.clone(),
                });
                work_shell.tombstone_at(p);
            }
        }
    }

    // 3. 表の追加を `apply.rs` と同じ順（LAYER -> STYLE -> LTYPE -> DIMSTYLE）で適用
    let mut born_applied_records: Vec<(usize, TableKind, u32, usize, Option<u64>)> = Vec::new();
    for add in plan
        .adds_layer
        .iter()
        .chain(&plan.adds_style)
        .chain(&plan.adds_ltype)
        .chain(&plan.adds_dimstyle)
    {
        let kind_bytes = add.kind.dxf_kind();
        let Some(&end_rec) = dxf.table_end_records.get(kind_bytes) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let handle = next_handle_from(*cur_max_h, seed);
        let mut obj = layer::record(kind_bytes, add.values.clone(), handle);
        if add.kind == TableKind::DimensionStyle
            && handle.is_some()
            && let Some(first) = obj.values.first_mut()
        {
            first.code = 105;
        }
        let rec_id = *next_born_rec;
        *next_born_rec = next_born_rec.saturating_add(1);
        obj.origin = Origin::Dxf {
            record: rec_id as usize,
        };
        let Ok(ov) = dxf.build_born_overlay_checked(kind_bytes, &obj.values, Some(end_rec)) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if let Some(h) = handle {
            *cur_max_h = Some(cur_max_h.map_or(h, |m| m.max(h)));
        }
        born_added.push((rec_id, ov, obj.values.clone()));
        let pos = *next_shell_pos;
        *next_shell_pos = next_shell_pos.saturating_add(1);
        staged_shell_ops.push(ShellOp::Push {
            pos,
            record: Some(rec_id),
            object: obj.clone(),
        });
        let pushed_pos = work_shell.push_returning_pos(obj);
        debug_assert_eq!(pushed_pos, pos);
        born_applied_records.push((add.edit_idx, add.kind, rec_id, pos, handle));
    }

    // 4. DXF の改名伝播（`shell_db`・ヘッダー変数・必要時のみ `ENTITIES`）
    let mut table_step = TableStep {
        catalog: None,
        implicit_table_counts: None,
        default_line_type_slot: None,
        defined_text_styles: None,
        dimension_styles: None,
        dimension_display: None,
        single_table_names: None,
        layer_shift: false,
        layer_id_remap: Vec::new(),
        line_type_id_remap: Vec::new(),
        text_spec_style_edits: Vec::new(),
        general_style_edits: Vec::new(),
        symbol_attr_style_edits: Vec::new(),
        record_notes: BTreeMap::new(),
    };
    let mut renamed_layers_for_ltype: BTreeSet<usize> = BTreeSet::new();
    for rep in &plan.replaces {
        if rep.old_name == rep.new_name {
            continue;
        }
        let folded_old = cs.fold(&rep.old_name);
        let folded_new = cs.fold(&rep.new_name);
        // XDATA 1003 が付く画層改名は拡張情報の再持ち上げが必要なので安全にフォールバック
        if rep.kind == TableKind::Layer
            && state
                .model_refs
                .non_plain_xdata_1003_names
                .contains_key(&folded_old)
        {
            return Ok(Err(FastAttempt::Fallback));
        }
        // `ENTITIES` 側に参照がある改名（0 件なら走査しない）
        let has_entity_ref = match rep.kind {
            TableKind::Layer => state.model_refs.any_entity_refs_layer(
                Some(rep.slot_or_idx as u32),
                &folded_old,
                None,
            ),
            TableKind::LineType => state.model_refs.any_entity_refs_ltype(
                Some(rep.slot_or_idx as u32),
                &folded_old,
                None,
            ),
            TableKind::TextStyle => state.model_refs.any_entity_refs_style(&folded_old, None),
            TableKind::DimensionStyle => {
                state.model_refs.any_entity_refs_dimstyle(&folded_old, None)
            }
        };
        if has_entity_ref {
            // `ENTITIES` に多数の参照がある DXF 改名は既存レコードの書き換えが必要
            if !stage_dxf_entity_renames(
                state,
                dxf,
                rep,
                &mut touched_dxf_recs,
                record_ops,
                model_ref_delta,
                cx,
            )? {
                return Ok(Err(FastAttempt::Fallback));
            }
        }
        // 殻 DB（`BLOCKS`・`LAYER`・`OBJECTS`）の改名伝播
        for pos in 0..work_shell.objects().len() {
            if staged_removed_shell.contains(&pos) {
                continue;
            }
            let Some(obj) = work_shell.objects().get(pos) else {
                continue;
            };
            if !is_shell_live_non_entity(obj) {
                continue;
            }
            if rep.kind == TableKind::Layer
                && obj.values.iter().any(|v| {
                    v.code == 1003 && matches!(&v.data, Data::Text(t) if cs.same(t, &rep.old_name))
                })
            {
                return Ok(Err(FastAttempt::Fallback));
            }
            let mut next_vals = obj.values.clone();
            if apply_dxf_rename_to_values(
                rep.kind,
                &obj.section,
                &obj.kind,
                &mut next_vals,
                &rep.old_name,
                &rep.new_name,
                cs,
            ) {
                let Some(rec_id) = state.shell_record_ids.get(pos).copied().flatten() else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                if !touched_dxf_recs.insert(rec_id) {
                    return Ok(Err(FastAttempt::Fallback));
                }
                let Some(op) = stage_dxf_record_op(dxf, rec_id, &obj.values, next_vals.clone())
                else {
                    return Ok(Err(FastAttempt::Fallback));
                };
                record_ops.push(op);
                let is_layer_obj = layer::is_layer(obj);
                let mut next_obj = obj.clone();
                next_obj.values = next_vals;
                work_shell.swap_object(pos, next_obj);
                if rep.kind == TableKind::LineType && is_layer_obj {
                    renamed_layers_for_ltype.insert(pos);
                }
            }
        }
        // ヘッダー変数の改名伝播
        let header_updates: Vec<(Vec<u8>, Vec<Value>, Vec<Value>)> = work_shell
            .variables()
            .filter_map(|(var, vals)| {
                let mut next_vals = vals.to_vec();
                let mut hit = false;
                for v in &mut next_vals {
                    let matched = match rep.kind {
                        TableKind::Layer => {
                            var.eq_ignore_ascii_case(b"$CLAYER")
                                && matches!(&v.data, Data::Text(t) if cs.same(t, &rep.old_name))
                        }
                        TableKind::LineType => {
                            v.code == 6
                                && matches!(&v.data, Data::Text(t) if cs.same(t, &rep.old_name))
                        }
                        TableKind::TextStyle => {
                            v.code == 7
                                && matches!(&v.data, Data::Text(t) if cs.same(t, &rep.old_name))
                        }
                        TableKind::DimensionStyle => {
                            var.eq_ignore_ascii_case(b"$DIMSTYLE")
                                && v.code == 2
                                && matches!(&v.data, Data::Text(t) if cs.same(t, &rep.old_name))
                        }
                    };
                    if matched {
                        v.data = Data::Text(rep.new_name.clone());
                        hit = true;
                    }
                }
                hit.then(|| (var.to_vec(), vals.to_vec(), next_vals))
            })
            .collect();
        for (var_name, before_vals, after_vals) in header_updates {
            work_shell.set_variable(&var_name, after_vals.clone());
            header_extra_edits.insert(var_name.clone(), after_vals.clone());
            staged_shell_ops.push(ShellOp::SetVar {
                name: var_name,
                before: Some(before_vals),
                after: Some(after_vals),
            });
        }
        // スタイル文字列参照の更新（文字スタイル・寸法スタイル）
        if matches!(rep.kind, TableKind::TextStyle | TableKind::DimensionStyle)
            && !stage_style_string_renames(
                state,
                rep.kind,
                &rep.old_name,
                &rep.new_name,
                &mut table_step,
                symbol_edits,
                sheet_plan,
                cx,
            )?
        {
            return Ok(Err(FastAttempt::Fallback));
        }
        // `model_refs` の非平面名カウントを新名へ移す（0 件なら何もしない）
        if folded_old != folded_new {
            match rep.kind {
                TableKind::Layer => {
                    if let Some(&c) = state.model_refs.non_plain_layer_names.get(&folded_old) {
                        model_ref_delta
                            .non_plain_layers
                            .push((folded_old, -(c as i32)));
                        model_ref_delta
                            .non_plain_layers
                            .push((folded_new, c as i32));
                    }
                }
                TableKind::LineType => {
                    if let Some(&c) = state.model_refs.non_plain_ltype_names.get(&folded_old) {
                        model_ref_delta
                            .non_plain_ltypes
                            .push((folded_old, -(c as i32)));
                        model_ref_delta
                            .non_plain_ltypes
                            .push((folded_new, c as i32));
                    }
                }
                TableKind::TextStyle => {
                    if let Some(&c) = state.model_refs.non_plain_style_names.get(&folded_old) {
                        model_ref_delta
                            .non_plain_styles
                            .push((folded_old, -(c as i32)));
                        model_ref_delta
                            .non_plain_styles
                            .push((folded_new, c as i32));
                    }
                }
                TableKind::DimensionStyle => {
                    if let Some(&c) = state.model_refs.non_plain_code3_names.get(&folded_old) {
                        model_ref_delta
                            .non_plain_code3
                            .push((folded_old, -(c as i32)));
                        model_ref_delta.non_plain_code3.push((folded_new, c as i32));
                    }
                }
            }
        }
    }
    let _ = renamed_layers_for_ltype;

    // 5. 常駐モデル（`catalog`・`defined_text_styles`・`dimension_styles`・`dimension_display`）を更新し `Applied` を組む
    let applied = finalize_table_model_updates(
        state,
        &work_shell,
        &plan,
        &born_applied_records,
        &mut table_step,
        cx,
    )?;
    let Some(applied) = applied else {
        return Ok(Err(FastAttempt::Fallback));
    };
    Ok(Ok((table_step, applied)))
}

/// DXF でモデル・用紙の `ENTITIES` に参照がある表改名のレコード差分を作る
fn stage_dxf_entity_renames(
    state: &LiveState,
    dxf: &DxfLiveBacking,
    rep: &PlannedReplace,
    touched_dxf_recs: &mut BTreeSet<u32>,
    record_ops: &mut Vec<DxfRecordOp>,
    _model_ref_delta: &mut ModelRefDelta,
    cx: &mut Cx<'_>,
) -> Result<bool, Error> {
    let cs = state.charset;
    let mut target_records: BTreeSet<u32> = BTreeSet::new();
    match rep.kind {
        TableKind::Layer => {
            let slot = rep.slot_or_idx as u32;
            // 平面・一般モデル行を走査して一致するレコードを拾う
            for row_idx in 0..state.table.len() {
                let Some(rid) = zumen_live::RowId::from_index(row_idx) else {
                    break;
                };
                let Some(row) = state.table.row(rid) else {
                    continue;
                };
                work(cx, 1, &Ref::default())?;
                if row.layer_slot == slot {
                    target_records.insert(row.record);
                }
                if row.kind == LiveKind::Insert
                    && let Some(ins) = state.shapes.inserts.get(row.shape as usize)
                {
                    let start = ins.attrib_start as usize;
                    let end = start.saturating_add(ins.attrib_count as usize);
                    for i in start..end {
                        if let Some(a) = state.shapes.pools.attribs.get(i)
                            && a.layer_slot() == slot
                        {
                            target_records.insert(a.record);
                        }
                    }
                } else if row.kind == LiveKind::General
                    && let Some(g) = state.shapes.generals.get(row.shape as usize)
                {
                    for &f_rec in g.follower_records.iter() {
                        target_records.insert(f_rec);
                    }
                }
            }
        }
        TableKind::LineType => {
            let slot = rep.slot_or_idx as u32;
            for row_idx in 0..state.table.len() {
                let Some(rid) = zumen_live::RowId::from_index(row_idx) else {
                    break;
                };
                let Some(row) = state.table.row(rid) else {
                    continue;
                };
                work(cx, 1, &Ref::default())?;
                if row.kind == LiveKind::General {
                    target_records.insert(row.record);
                    if let Some(g) = state.shapes.generals.get(row.shape as usize) {
                        target_records.extend(g.follower_records.iter().copied());
                    }
                } else {
                    if row.extra != u32::MAX
                        && let Some(ex) = state.shapes.pools.extras.get(row.extra as usize)
                        && ex.line_type == super::shape::LineTypeSlotRef::Own(slot)
                    {
                        target_records.insert(row.record);
                    }
                    if row.kind == LiveKind::Insert
                        && let Some(ins) = state.shapes.inserts.get(row.shape as usize)
                    {
                        let start = ins.attrib_start as usize;
                        let end = start.saturating_add(ins.attrib_count as usize);
                        for i in start..end {
                            if let Some(a) = state.shapes.pools.attribs.get(i)
                                && a.extra != u32::MAX
                                && let Some(ex) = state.shapes.pools.extras.get(a.extra as usize)
                                && ex.line_type == super::shape::LineTypeSlotRef::Own(slot)
                            {
                                target_records.insert(a.record);
                            }
                        }
                    }
                }
            }
        }
        TableKind::TextStyle => {
            // 平面 TEXT の `TextSpec` 書き換えは `stage_style_string_renames` 側でフォールバックする
            if state
                .model_refs
                .plain_style_counts
                .contains_key(&cs.fold(&rep.old_name))
            {
                return Ok(false);
            }
            for row_idx in 0..state.table.len() {
                let Some(rid) = zumen_live::RowId::from_index(row_idx) else {
                    break;
                };
                let Some(row) = state.table.row(rid) else {
                    continue;
                };
                if row.kind == LiveKind::General {
                    work(cx, 1, &Ref::default())?;
                    target_records.insert(row.record);
                    if let Some(g) = state.shapes.generals.get(row.shape as usize) {
                        target_records.extend(g.follower_records.iter().copied());
                    }
                }
            }
        }
        TableKind::DimensionStyle => {
            for row_idx in 0..state.table.len() {
                let Some(rid) = zumen_live::RowId::from_index(row_idx) else {
                    break;
                };
                let Some(row) = state.table.row(rid) else {
                    continue;
                };
                if row.kind == LiveKind::General {
                    work(cx, 1, &Ref::default())?;
                    target_records.insert(row.record);
                }
            }
        }
    }
    // `ENTITIES` ペーパー空間の要素および未モデル化レコードも確認
    if state
        .sheet_frames
        .get(&SHEET)
        .is_some_and(|f| !f.home.blocks)
        && let Some(sheet0) = state.sheets.first()
    {
        for el in &sheet0.elements {
            if let Some(rec) = el.source.record()
                && let Ok(r) = u32::try_from(rec)
            {
                target_records.insert(r);
                if let Some(foll) = state.sheet_insert_followers.get(&r) {
                    target_records.extend(foll.iter().copied());
                }
            }
        }
    }
    target_records.extend(state.model_refs.unmodelled_entity_records.iter().copied());

    for rec in target_records {
        let Some((kind_vec, old_vals)) = dxf.decode_current(rec, b"") else {
            continue;
        };
        let mut new_vals = old_vals.clone();
        if apply_dxf_rename_to_values(
            rep.kind,
            &Section::Entities,
            &kind_vec,
            &mut new_vals,
            &rep.old_name,
            &rep.new_name,
            cs,
        ) {
            if !touched_dxf_recs.insert(rec) {
                return Ok(false);
            }
            let Some(op) = stage_dxf_record_op(dxf, rec, &old_vals, new_vals) else {
                return Ok(false);
            };
            record_ops.push(op);
        }
    }
    Ok(true)
}

/// DWG の表編集バッチをステージングする
#[allow(clippy::too_many_arguments)]
pub(super) fn stage_table_edits_dwg<'e>(
    state: &LiveState,
    dwg: &DwgLiveBacking,
    changes: &'e Changes,
    table_edits: &[(usize, &'e Edit)],
    has_other_edits: bool,
    single_edit: bool,
    seen_targets: &mut BTreeSet<&'e str>,
    cur_seed: &mut Option<u64>,
    step_new_seed: &mut Option<u64>,
    cur_max_h: &mut Option<u64>,
    next_born_rec: &mut u32,
    next_shell_pos: &mut usize,
    step_updated: &mut Vec<crate::dwg::single::UpdatedDwgRecord>,
    step_removed_handles: &mut BTreeSet<u64>,
    step_added: &mut Vec<(u64, Vec<u8>, Option<u64>)>,
    step_control_ops: &mut Vec<DwgControlOp>,
    step_table_name_ops: &mut Vec<DwgTableNameOp>,
    owner_count_deltas: &mut Vec<(u64, i32)>,
    patched_diffs: &mut Vec<(u32, Option<DwgRecordPatch>, DwgRecordPatch)>,
    born_diffs: &mut Vec<(u32, Option<DwgBornRecord>, DwgBornRecord)>,
    removed_records: &mut Vec<u32>,
    staged_shell_ops: &mut Vec<ShellOp>,
    staged_removed_shell: &mut BTreeSet<usize>,
    symbol_edits: &mut Vec<(u32, u32, Element<ModelPoint>, Element<ModelPoint>)>,
    sheet_plan: &mut StagedSheetPlan,
    model_ref_delta: &mut ModelRefDelta,
    cx: &mut Cx<'_>,
) -> Result<StageTableResult, Error> {
    let next_h = next_handle_from(*cur_max_h, *cur_seed);
    let plan = match plan_table_edits(
        state,
        changes,
        table_edits,
        Target::Dwg(*cur_seed),
        next_h,
        seen_targets,
        single_edit,
        None,
        Some(dwg),
        cx,
    )? {
        Ok(p) => p,
        Err(attempt) => return Ok(Err(attempt)),
    };
    let has_adds = !plan.adds_layer.is_empty()
        || !plan.adds_style.is_empty()
        || !plan.adds_ltype.is_empty()
        || !plan.adds_dimstyle.is_empty();
    if has_other_edits
        && (plan.has_rename || plan.has_remove || (!removed_records.is_empty() && has_adds))
    {
        return Ok(Err(FastAttempt::Fallback));
    }
    if plan.has_remove && has_adds && cur_seed.is_none_or(|s| cur_max_h.is_some_and(|m| s <= m)) {
        return Ok(Err(FastAttempt::Fallback));
    }

    let cs = state.charset;
    let mut staged_tables: DwgTableNames = dwg.single.table_names_snapshot();
    let mut work_shell = state.shell_db.clone();
    let mut replaced_shell: BTreeMap<usize, Object> = BTreeMap::new();
    let mut touched_dwg_recs: BTreeSet<u32> = BTreeSet::new();

    // 1. 表名改名と表削除を `staged_tables` へ先行反映（`apply_step_to` は `table_name_ops` を先に当てる）
    for rep in &plan.replaces {
        if rep.old_name != rep.new_name {
            let Some(h) = rep.handle else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let Some(tc) = DwgSingle::table_type_code(rep.kind.dxf_kind()) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let op = DwgTableNameOp {
                type_code: tc,
                handle: h,
                before: Some(rep.old_name.clone()),
                after: Some(rep.new_name.clone()),
            };
            staged_tables.apply_op(&op);
            step_table_name_ops.push(op);
        }
    }
    for rem in &plan.removes {
        let Some(tc) = DwgSingle::table_type_code(rem.kind.dxf_kind()) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let op = DwgTableNameOp {
            type_code: tc,
            handle: rem.handle,
            before: Some(rem.old_name.clone()),
            after: None,
        };
        staged_tables.apply_op(&op);
        step_table_name_ops.push(op);
    }

    // 2. 表の置き換えを符号化・復号（DWG の角度丸めなどを settled 値で一致させる）
    for rep in &plan.replaces {
        let Some(h) = rep.handle else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if !touched_dwg_recs.insert(rep.rec_id) {
            return Ok(Err(FastAttempt::Fallback));
        }
        let Some((kind_vec, sec, cur_enc, old_vals)) = dwg.current_record_data(rep.rec_id, cx)?
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some(new_enc) = dwg.single.encode_record_edit_with_tables(
            Some(&staged_tables),
            &cur_enc,
            sec.clone(),
            &kind_vec,
            &old_vals,
            &rep.new_values,
        ) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let Some((_, _, settled_vals)) =
            dwg.single
                .decode_encoded_with_tables(Some(&staged_tables), h, &new_enc, cx)?
        else {
            return Ok(Err(FastAttempt::Fallback));
        };
        step_updated.push((
            h,
            sec.clone(),
            kind_vec.clone(),
            old_vals,
            rep.new_values.clone(),
        ));
        record_dwg_diff(
            dwg,
            rep.rec_id,
            h,
            &kind_vec,
            sec,
            settled_vals.clone(),
            new_enc,
            patched_diffs,
            born_diffs,
        );
        if let Some(mut next_obj) = work_shell.objects().get(rep.shell_pos).cloned() {
            next_obj.values = settled_vals;
            replaced_shell.insert(rep.shell_pos, next_obj.clone());
            work_shell.swap_object(rep.shell_pos, next_obj);
        }
    }

    // 3. 表の削除を反映
    for rem in &plan.removes {
        let Some(ctrl_op) = rem.dwg_control_op else {
            return Ok(Err(FastAttempt::Fallback));
        };
        step_control_ops.push(ctrl_op);
        for &(r, h, parent_opt) in &rem.group_records {
            step_removed_handles.insert(h);
            removed_records.push(r);
            if let Some(p) = parent_opt {
                owner_count_deltas.push((p, -1));
            }
        }
        for &p in &rem.skip_shell {
            if let Some(obj) = state.shell_db.objects().get(p) {
                let rec_opt = state.shell_record_ids.get(p).copied().flatten();
                staged_removed_shell.insert(p);
                staged_shell_ops.push(ShellOp::Tombstone {
                    pos: p,
                    record: rec_opt,
                    object: obj.clone(),
                });
                work_shell.tombstone_at(p);
            }
        }
    }

    // 4. 表の追加を `apply.rs` と同じ順（LAYER -> STYLE -> LTYPE -> DIMSTYLE）で符号化・復号
    let mut born_applied_records: Vec<(usize, TableKind, u32, usize, Option<u64>)> = Vec::new();
    let mut born_objects: Vec<(usize, TableKind, Vec<u8>, Object)> = Vec::new();
    for add in plan
        .adds_layer
        .iter()
        .chain(&plan.adds_style)
        .chain(&plan.adds_ltype)
        .chain(&plan.adds_dimstyle)
    {
        let kind_bytes = add.kind.dxf_kind();
        let Some(handle) = next_handle_from(*cur_max_h, *cur_seed) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let mut obj = layer::record(kind_bytes, add.values.clone(), Some(handle));
        if add.kind == TableKind::DimensionStyle
            && let Some(first) = obj.values.first_mut()
        {
            first.code = 105;
        }
        *cur_max_h = Some(cur_max_h.map_or(handle, |m| m.max(handle)));
        born_objects.push((add.edit_idx, add.kind, add.name_bytes.clone(), obj));
    }
    if !born_objects.is_empty() {
        let Some(seed_val) = *cur_seed else {
            return Ok(Err(FastAttempt::Fallback));
        };
        let objects_only: Vec<Object> = born_objects.iter().map(|(_, _, _, o)| o.clone()).collect();
        let Some(batch) = dwg.single.encode_born_objects(
            &dwg.base_file,
            &state.shell_db,
            &replaced_shell,
            staged_removed_shell,
            &objects_only,
            seed_val,
            |_| false,
            |h| dwg.live_type_code(h),
            |h| dwg.is_alive_handle(h) && !step_removed_handles.contains(&h),
        ) else {
            return Ok(Err(FastAttempt::Fallback));
        };
        if batch.records.len() != born_objects.len() {
            return Ok(Err(FastAttempt::Fallback));
        }
        // 新規表レコード名を `staged_tables` に登録してから復号する
        for ((_, kind, name_bytes, _), &(h, _, _)) in born_objects.iter().zip(&batch.records) {
            let Some(tc) = DwgSingle::table_type_code(kind.dxf_kind()) else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let op = DwgTableNameOp {
                type_code: tc,
                handle: h,
                before: None,
                after: Some(name_bytes.clone()),
            };
            staged_tables.apply_op(&op);
            step_table_name_ops.push(op);
        }
        for ((edit_idx, kind, _, _), ((h, enc, adopt), ctrl_op)) in born_objects.into_iter().zip(
            batch
                .records
                .into_iter()
                .zip(batch.control_ops.iter().copied()),
        ) {
            let Some((dec_kind, dec_sec, settled_vals)) =
                dwg.single
                    .decode_encoded_with_tables(Some(&staged_tables), h, &enc, cx)?
            else {
                return Ok(Err(FastAttempt::Fallback));
            };
            let rec_id = *next_born_rec;
            *next_born_rec = next_born_rec.saturating_add(1);
            step_added.push((h, enc.clone(), adopt));
            step_control_ops.push(ctrl_op);
            let born_rec = DwgBornRecord {
                handle: h,
                kind: dec_kind.clone(),
                section: dec_sec.clone(),
                values: settled_vals.clone(),
                encoded: enc,
                adopt_block: adopt,
                control_op: Some((ctrl_op.control_handle, ctrl_op.type_code)),
            };
            born_diffs.push((rec_id, None, born_rec));
            let obj = Object {
                kind: dec_kind,
                section: dec_sec,
                values: settled_vals,
                origin: Origin::New,
            };
            let pos = *next_shell_pos;
            *next_shell_pos = next_shell_pos.saturating_add(1);
            staged_shell_ops.push(ShellOp::Push {
                pos,
                record: Some(rec_id),
                object: obj.clone(),
            });
            let pushed_pos = work_shell.push_returning_pos(obj);
            debug_assert_eq!(pushed_pos, pos);
            born_applied_records.push((edit_idx, kind, rec_id, pos, Some(h)));
        }
        *cur_seed = Some(batch.next_seed);
        *step_new_seed = Some(batch.next_seed);
    }

    // 5. DWG の改名伝播（`patched`/`born` の復号キャッシュと `shell_db` の名前文字列を同期、DWG バイト列は変えない）
    let mut table_step = TableStep {
        catalog: None,
        implicit_table_counts: None,
        default_line_type_slot: None,
        defined_text_styles: None,
        dimension_styles: None,
        dimension_display: None,
        single_table_names: None,
        layer_shift: false,
        layer_id_remap: Vec::new(),
        line_type_id_remap: Vec::new(),
        text_spec_style_edits: Vec::new(),
        general_style_edits: Vec::new(),
        symbol_attr_style_edits: Vec::new(),
        record_notes: BTreeMap::new(),
    };
    for rep in &plan.replaces {
        if rep.old_name == rep.new_name {
            continue;
        }
        let folded_old = cs.fold(&rep.old_name);
        let folded_new = cs.fold(&rep.new_name);
        // `dwg.patched` / `dwg.born` の復号キャッシュを更新（ディスク上のバイト列は変更なし）
        let mut cached_updated_recs: BTreeSet<u32> = BTreeSet::new();
        for (&rec_id, p) in &dwg.patched {
            if dwg.gone.contains(&rec_id) || touched_dwg_recs.contains(&rec_id) {
                continue;
            }
            let mut next_vals = p.values.clone();
            if apply_dwg_cached_rename(
                rep.kind,
                &p.section,
                &p.kind,
                &mut next_vals,
                &rep.old_name,
                &rep.new_name,
                cs,
            ) {
                let mut after = p.clone();
                after.values = next_vals;
                patched_diffs.push((rec_id, Some(p.clone()), after));
                cached_updated_recs.insert(rec_id);
            }
        }
        for (&rec_id, b) in &dwg.born {
            if dwg.gone.contains(&rec_id) || touched_dwg_recs.contains(&rec_id) {
                continue;
            }
            let mut next_vals = b.values.clone();
            if apply_dwg_cached_rename(
                rep.kind,
                &b.section,
                &b.kind,
                &mut next_vals,
                &rep.old_name,
                &rep.new_name,
                cs,
            ) {
                let mut after = b.clone();
                after.values = next_vals;
                born_diffs.push((rec_id, Some(b.clone()), after));
                cached_updated_recs.insert(rec_id);
            }
        }
        // 殻 DB の復号済み値（`BLOCKS`・`LAYER` 等）も新しい名前に合わせる
        for pos in 0..work_shell.objects().len() {
            if staged_removed_shell.contains(&pos) || pos == rep.shell_pos {
                continue;
            }
            let Some(obj) = work_shell.objects().get(pos) else {
                continue;
            };
            if !is_shell_live_non_entity(obj) {
                continue;
            }
            let mut next_vals = obj.values.clone();
            if apply_dwg_cached_rename(
                rep.kind,
                &obj.section,
                &obj.kind,
                &mut next_vals,
                &rep.old_name,
                &rep.new_name,
                cs,
            ) {
                let mut next_obj = obj.clone();
                next_obj.values = next_vals;
                let already_via_diff = state
                    .shell_record_ids
                    .get(pos)
                    .copied()
                    .flatten()
                    .is_some_and(|r| cached_updated_recs.contains(&r));
                if !already_via_diff {
                    staged_shell_ops.push(ShellOp::Replace {
                        pos,
                        before: obj.clone(),
                        after: next_obj.clone(),
                    });
                }
                work_shell.swap_object(pos, next_obj);
            }
        }
        // スタイル文字列参照の更新（文字スタイル・寸法スタイル）
        if matches!(rep.kind, TableKind::TextStyle | TableKind::DimensionStyle)
            && !stage_style_string_renames(
                state,
                rep.kind,
                &rep.old_name,
                &rep.new_name,
                &mut table_step,
                symbol_edits,
                sheet_plan,
                cx,
            )?
        {
            return Ok(Err(FastAttempt::Fallback));
        }
        // `model_refs` の非平面名カウントを新名へ移す
        if folded_old != folded_new {
            match rep.kind {
                TableKind::Layer => {
                    if let Some(&c) = state.model_refs.non_plain_layer_names.get(&folded_old) {
                        model_ref_delta
                            .non_plain_layers
                            .push((folded_old, -(c as i32)));
                        model_ref_delta
                            .non_plain_layers
                            .push((folded_new, c as i32));
                    }
                }
                TableKind::LineType => {
                    if let Some(&c) = state.model_refs.non_plain_ltype_names.get(&folded_old) {
                        model_ref_delta
                            .non_plain_ltypes
                            .push((folded_old, -(c as i32)));
                        model_ref_delta
                            .non_plain_ltypes
                            .push((folded_new, c as i32));
                    }
                }
                TableKind::TextStyle => {
                    if let Some(&c) = state.model_refs.non_plain_style_names.get(&folded_old) {
                        model_ref_delta
                            .non_plain_styles
                            .push((folded_old, -(c as i32)));
                        model_ref_delta
                            .non_plain_styles
                            .push((folded_new, c as i32));
                    }
                }
                TableKind::DimensionStyle => {
                    if let Some(&c) = state.model_refs.non_plain_code3_names.get(&folded_old) {
                        model_ref_delta
                            .non_plain_code3
                            .push((folded_old, -(c as i32)));
                        model_ref_delta.non_plain_code3.push((folded_new, c as i32));
                    }
                }
            }
        }
    }

    let applied = finalize_table_model_updates(
        state,
        &work_shell,
        &plan,
        &born_applied_records,
        &mut table_step,
        cx,
    )?;
    let Some(applied) = applied else {
        return Ok(Err(FastAttempt::Fallback));
    };
    Ok(Ok((table_step, applied)))
}

fn apply_dwg_cached_rename(
    kind: TableKind,
    section: &Section,
    obj_kind: &[u8],
    values: &mut [Value],
    old_name: &[u8],
    new_name: &[u8],
    cs: Charset,
) -> bool {
    let mut changed = false;
    match kind {
        TableKind::Layer => {
            if matches!(section, Section::Entities | Section::Blocks) {
                for v in values.iter_mut() {
                    if v.code == 8 && matches!(&v.data, Data::Text(t) if cs.same(t, old_name)) {
                        v.data = Data::Text(new_name.to_vec());
                        changed = true;
                    }
                }
            }
        }
        TableKind::LineType => {
            if matches!(section, Section::Entities | Section::Blocks) {
                for v in values.iter_mut() {
                    if v.code == 6 && matches!(&v.data, Data::Text(t) if cs.same(t, old_name)) {
                        v.data = Data::Text(new_name.to_vec());
                        changed = true;
                    }
                }
            }
        }
        TableKind::TextStyle => {
            if matches!(section, Section::Entities | Section::Blocks) {
                for v in values.iter_mut() {
                    if v.code == 7 && matches!(&v.data, Data::Text(t) if cs.same(t, old_name)) {
                        v.data = Data::Text(new_name.to_vec());
                        changed = true;
                    }
                }
            }
        }
        TableKind::DimensionStyle => {
            let dimmed = matches!(section, Section::Entities | Section::Blocks)
                && matches!(
                    obj_kind,
                    b"DIMENSION"
                        | b"ARC_DIMENSION"
                        | b"LARGE_RADIAL_DIMENSION"
                        | b"LEADER"
                        | b"TOLERANCE"
                );
            if dimmed {
                for v in values.iter_mut() {
                    if v.code == 3 && matches!(&v.data, Data::Text(t) if cs.same(t, old_name)) {
                        v.data = Data::Text(new_name.to_vec());
                        changed = true;
                    }
                }
            }
        }
    }
    changed
}

/// 変えた表のレコード `key` の、変えたあとの診断を控える。開いたときの診断も変えたあとの診断もなければ控えない
fn stage_record_notes(
    state: &LiveState,
    step: &mut TableStep,
    key: RecordKey,
    notes: Vec<Diagnostic>,
) {
    if notes.is_empty() && state.lift_notes.of_record(key).is_none() {
        return;
    }
    step.record_notes
        .insert(key, (!notes.is_empty()).then_some(notes));
}

/// 更新後の殻 DB から `TableStep` のモデル差分と各編集の `Applied` を組み立てる
fn finalize_table_model_updates(
    state: &LiveState,
    work_shell: &AcadDb,
    plan: &TablePlan,
    born_records: &[(usize, TableKind, u32, usize, Option<u64>)],
    step: &mut TableStep,
    cx: &mut Cx<'_>,
) -> Result<Option<Vec<(usize, Applied)>>, Error> {
    let touches_catalog = plan
        .replaces
        .iter()
        .any(|r| matches!(r.kind, TableKind::Layer | TableKind::LineType))
        || plan
            .removes
            .iter()
            .any(|r| matches!(r.kind, TableKind::Layer | TableKind::LineType))
        || !plan.adds_layer.is_empty()
        || !plan.adds_ltype.is_empty();
    let style_renamed = plan
        .replaces
        .iter()
        .any(|r| r.kind == TableKind::TextStyle && r.old_name != r.new_name);
    let touches_text_styles = plan.replaces.iter().any(|r| r.kind == TableKind::TextStyle)
        || plan.removes.iter().any(|r| r.kind == TableKind::TextStyle)
        || !plan.adds_style.is_empty();
    let touches_dim_styles = plan
        .replaces
        .iter()
        .any(|r| r.kind == TableKind::DimensionStyle)
        || plan
            .removes
            .iter()
            .any(|r| r.kind == TableKind::DimensionStyle)
        || !plan.adds_dimstyle.is_empty();

    // 除いたレコードの、開いたときの診断は出なくなる。文字スタイルと寸法スタイルのレコード自身には開いたときに
    // 診断が出ないので、診断を持つものを変えるなら構造経路に任せる
    for rem in &plan.removes {
        stage_record_notes(state, step, rem.kind.note_key(rem.shell_pos), Vec::new());
    }
    if plan.replaces.iter().any(|rep| {
        matches!(rep.kind, TableKind::TextStyle | TableKind::DimensionStyle)
            && state
                .lift_notes
                .of_record(rep.kind.note_key(rep.shell_pos))
                .is_some()
    }) {
        return Ok(None);
    }

    let mut next_catalog = if touches_catalog || style_renamed {
        Some(state.catalog.clone())
    } else {
        None
    };
    let mut next_text_styles = touches_text_styles.then(|| state.defined_text_styles.clone());
    let mut next_dim_styles = touches_dim_styles.then(|| state.dimension_styles.clone());
    let mut next_default_lt = state.default_line_type_slot;

    // 1. 線種を先に更新（画層の線種 ID 解決が最新の線種表を参照するため）
    if let Some(cat) = next_catalog.as_mut() {
        let mut ltype_removed_slots: BTreeSet<u32> = BTreeSet::new();
        for rem in plan
            .removes
            .iter()
            .filter(|r| r.kind == TableKind::LineType)
        {
            ltype_removed_slots.insert(rem.slot_or_idx as u32);
        }
        if !ltype_removed_slots.is_empty() {
            let old_active = cat.active_line_type_slots.clone();
            cat.active_line_type_slots
                .retain(|s| !ltype_removed_slots.contains(s));
            rebuild_catalog_ltype_maps(cat);
            let mut lt_remap = Vec::new();
            for (old_idx, &slot) in old_active.iter().enumerate() {
                if !ltype_removed_slots.contains(&slot) {
                    let old_id = LineTypeId(old_idx as u32);
                    let new_id = cat.line_type_id(slot);
                    if old_id != new_id {
                        lt_remap.push((old_id, new_id));
                    }
                }
            }
            step.line_type_id_remap = lt_remap;
            if let Some(def_slot) = next_default_lt
                && ltype_removed_slots.contains(&def_slot)
            {
                next_default_lt = cat.by_line_type_lower.get("continuous").copied();
            }
        }
        for rep in plan
            .replaces
            .iter()
            .filter(|r| r.kind == TableKind::LineType)
        {
            let Some(obj) = work_shell.objects().get(rep.shell_pos) else {
                return Ok(None);
            };
            let Some((lifted, drafts, notes)) = lift_line_type_entry(state, work_shell, obj, cx)?
            else {
                return Ok(None);
            };
            stage_record_notes(state, step, rep.kind.note_key(rep.shell_pos), notes);
            if let Some(entry) = cat.line_types.get_mut(rep.slot_or_idx) {
                entry.name = lifted.name.clone();
                entry.defined = Some(lifted);
                entry.drafts = drafts;
            }
        }
        // 文字スタイルの改名で LTYPE の文字マーク `style` が変わりうるため、マークを持つ線種だけ再持ち上げ
        if style_renamed {
            for &lt_slot in &cat.active_line_type_slots {
                let has_text_mark = cat
                    .line_types
                    .get(lt_slot as usize)
                    .and_then(|e| e.defined.as_ref())
                    .and_then(|lt| lt.definition.as_ref())
                    .is_some_and(|d| {
                        d.marks
                            .iter()
                            .any(|m| matches!(m.content, MarkContent::Text { .. }))
                    });
                if has_text_mark
                    && let Some(src_ref) = cat
                        .line_types
                        .get(lt_slot as usize)
                        .and_then(|e| e.defined.as_ref())
                        .map(|lt| lt.source.clone())
                    && let Some((pos, _)) =
                        find_shell_table_record(state, &src_ref, line_type::is_line_type)
                    && let Some(obj) = work_shell.objects().get(pos)
                    && let Some((lifted, drafts, notes)) =
                        lift_line_type_entry(state, work_shell, obj, cx)?
                    && let Some(entry) = cat.line_types.get_mut(lt_slot as usize)
                {
                    stage_record_notes(state, step, TableKind::LineType.note_key(pos), notes);
                    entry.defined = Some(lifted);
                    entry.drafts = drafts;
                }
            }
        }
        for &(_, _, _, shell_pos, _) in born_records
            .iter()
            .filter(|&&(_, k, ..)| k == TableKind::LineType)
        {
            let Some(obj) = work_shell.objects().get(shell_pos) else {
                return Ok(None);
            };
            // 足したレコードの診断は持たないので、診断が出るなら構造経路に任せる
            let Some((lifted, drafts, notes)) = lift_line_type_entry(state, work_shell, obj, cx)?
            else {
                return Ok(None);
            };
            if !notes.is_empty() {
                return Ok(None);
            }
            let slot = cat.line_types.len() as u32;
            let active_idx = cat.active_line_type_slots.len() as u32;
            cat.line_types.push(LineTypeSlotEntry {
                name: lifted.name.clone(),
                defined: Some(lifted),
                drafts,
                pinned_outside_model: true,
                model_refs: 0,
                spelled_otherwise: false,
            });
            cat.line_type_remap.push(LineTypeId(active_idx));
            cat.active_line_type_slots.push(slot);
        }
        rebuild_catalog_ltype_maps(cat);

        // 2. 画層を更新
        let mut layer_removed_slots: BTreeSet<u32> = BTreeSet::new();
        for rem in plan.removes.iter().filter(|r| r.kind == TableKind::Layer) {
            layer_removed_slots.insert(rem.slot_or_idx as u32);
        }
        if !layer_removed_slots.is_empty() {
            let old_active = cat.active_layer_slots.clone();
            cat.active_layer_slots
                .retain(|s| !layer_removed_slots.contains(s));
            rebuild_catalog_layer_maps(cat);
            let mut l_remap = Vec::new();
            for (old_idx, &slot) in old_active.iter().enumerate() {
                if !layer_removed_slots.contains(&slot) {
                    let old_id = LayerId(old_idx as u32);
                    let new_id = cat.layer_id(slot);
                    if old_id != new_id {
                        l_remap.push((old_id, new_id));
                    }
                }
            }
            if !l_remap.is_empty() {
                step.layer_shift = true;
                step.layer_id_remap = l_remap;
            }
        }
        for rep in plan.replaces.iter().filter(|r| r.kind == TableKind::Layer) {
            let Some(obj) = work_shell.objects().get(rep.shell_pos) else {
                return Ok(None);
            };
            let Some((lifted, drafts, notes)) = lift_layer_entry(state, work_shell, cat, obj, cx)?
            else {
                return Ok(None);
            };
            stage_record_notes(state, step, rep.kind.note_key(rep.shell_pos), notes);
            if let Some(entry) = cat.layers.get_mut(rep.slot_or_idx) {
                entry.name = lifted.name.clone();
                entry.defined = Some(lifted);
                entry.drafts = drafts;
            }
        }
        for &(_, _, _, shell_pos, _) in born_records
            .iter()
            .filter(|&&(_, k, ..)| k == TableKind::Layer)
        {
            let Some(obj) = work_shell.objects().get(shell_pos) else {
                return Ok(None);
            };
            let Some((lifted, drafts, notes)) = lift_layer_entry(state, work_shell, cat, obj, cx)?
            else {
                return Ok(None);
            };
            if !notes.is_empty() {
                return Ok(None);
            }
            let slot = cat.layers.len() as u32;
            let active_idx = cat.active_layer_slots.len() as u32;
            cat.layers.push(LayerSlotEntry {
                name: lifted.name.clone(),
                defined: Some(lifted),
                drafts,
                pinned_outside_model: true,
                model_refs: 0,
                spelled_otherwise: false,
            });
            cat.layer_remap.push(LayerId(active_idx));
            cat.active_layer_slots.push(slot);
        }
        rebuild_catalog_layer_maps(cat);
    }

    // 3. 文字スタイルを更新
    if let Some(styles) = next_text_styles.as_mut() {
        for rep in plan
            .replaces
            .iter()
            .filter(|r| r.kind == TableKind::TextStyle)
        {
            let Some(obj) = work_shell.objects().get(rep.shell_pos) else {
                return Ok(None);
            };
            let Some(lifted) = lift_text_style_entry(state, obj) else {
                return Ok(None);
            };
            if let Some(slot) = styles.get_mut(rep.slot_or_idx) {
                *slot = lifted;
            }
        }
        let mut removed_indices: Vec<usize> = plan
            .removes
            .iter()
            .filter(|r| r.kind == TableKind::TextStyle)
            .map(|r| r.slot_or_idx)
            .collect();
        removed_indices.sort_unstable();
        removed_indices.dedup();
        for idx in removed_indices.into_iter().rev() {
            if idx < styles.len() {
                styles.remove(idx);
            }
        }
        for &(_, _, _, shell_pos, _) in born_records
            .iter()
            .filter(|&&(_, k, ..)| k == TableKind::TextStyle)
        {
            let Some(obj) = work_shell.objects().get(shell_pos) else {
                return Ok(None);
            };
            let Some(lifted) = lift_text_style_entry(state, obj) else {
                return Ok(None);
            };
            styles.push(lifted);
        }
    }

    // 4. 寸法スタイルと `dimension_display` を更新
    if let Some(dstyles) = next_dim_styles.as_mut() {
        for rep in plan
            .replaces
            .iter()
            .filter(|r| r.kind == TableKind::DimensionStyle)
        {
            let Some(obj) = work_shell.objects().get(rep.shell_pos) else {
                return Ok(None);
            };
            let Some((lifted, _)) = lift_dimension_style_entry(state, work_shell, obj) else {
                return Ok(None);
            };
            if let Some(slot) = dstyles.get_mut(rep.slot_or_idx) {
                *slot = lifted;
            }
        }
        let mut removed_indices: Vec<usize> = plan
            .removes
            .iter()
            .filter(|r| r.kind == TableKind::DimensionStyle)
            .map(|r| r.slot_or_idx)
            .collect();
        removed_indices.sort_unstable();
        removed_indices.dedup();
        for idx in removed_indices.into_iter().rev() {
            if idx < dstyles.len() {
                dstyles.remove(idx);
            }
        }
        for &(_, _, _, shell_pos, _) in born_records
            .iter()
            .filter(|&&(_, k, ..)| k == TableKind::DimensionStyle)
        {
            let Some(obj) = work_shell.objects().get(shell_pos) else {
                return Ok(None);
            };
            let Some((lifted, _)) = lift_dimension_style_entry(state, work_shell, obj) else {
                return Ok(None);
            };
            dstyles.push(lifted);
        }
    }
    if touches_dim_styles || style_renamed {
        let next_disp = rebuild_dimension_display(state, work_shell);
        if next_disp != state.dimension_display {
            step.dimension_display = Some((state.dimension_display.clone(), next_disp));
        }
    }

    // 5. 各表編集の `Applied`（ID とハッシュ）を組み立てる
    let after_layers = next_catalog
        .as_ref()
        .map_or_else(|| state.catalog.build_layers(), SlotCatalog::build_layers);
    let after_ltypes = next_catalog.as_ref().map_or_else(
        || state.catalog.build_line_types(),
        SlotCatalog::build_line_types,
    );
    let after_tstyles = next_text_styles
        .as_deref()
        .unwrap_or(&state.defined_text_styles);
    let after_dstyles = next_dim_styles
        .as_deref()
        .unwrap_or(&state.dimension_styles);

    let mut applied = Vec::new();
    for rem in &plan.removes {
        applied.push((
            rem.edit_idx,
            Applied {
                id: None,
                hash: None,
            },
        ));
    }
    for rep in &plan.replaces {
        let ap = build_table_applied(
            rep.kind,
            Some(rep.target_id.clone()),
            &after_layers,
            &after_ltypes,
            after_tstyles,
            after_dstyles,
            cx,
        )?;
        applied.push((rep.edit_idx, ap));
    }
    for &(edit_idx, kind, _, _, handle) in born_records {
        let target_id = handle.map(|h| match kind {
            TableKind::Layer => format!("layer/h{h:X}"),
            TableKind::LineType => format!("line-type/h{h:X}"),
            TableKind::TextStyle => format!("text-style/h{h:X}"),
            TableKind::DimensionStyle => format!("dimension-style/h{h:X}"),
        });
        let ap = build_table_applied(
            kind,
            target_id,
            &after_layers,
            &after_ltypes,
            after_tstyles,
            after_dstyles,
            cx,
        )?;
        applied.push((edit_idx, ap));
    }

    if let Some(cat) = next_catalog {
        let next_layer_table = cat
            .active_layer_slots
            .iter()
            .filter(|&&s| {
                cat.layers
                    .get(s as usize)
                    .is_some_and(|e| e.defined.is_some())
            })
            .count() as u32;
        let next_ltype_table = cat
            .active_line_type_slots
            .iter()
            .filter(|&&s| {
                cat.line_types
                    .get(s as usize)
                    .is_some_and(|e| e.defined.is_some())
            })
            .count() as u32;
        step.implicit_table_counts = Some((
            (state.implicit.layers.table, state.implicit.line_types.table),
            (next_layer_table, next_ltype_table),
        ));
        if next_default_lt != state.default_line_type_slot {
            step.default_line_type_slot = Some((state.default_line_type_slot, next_default_lt));
        }
        step.catalog = Some((state.catalog.clone(), cat));
    }
    if let Some(ts) = next_text_styles {
        step.defined_text_styles = Some((state.defined_text_styles.clone(), ts));
    }
    if let Some(ds) = next_dim_styles {
        step.dimension_styles = Some((state.dimension_styles.clone(), ds));
    }
    if plan.has_rename || plan.has_remove || !born_records.is_empty() {
        let next_names = rebuild_single_table_names(work_shell, state.charset);
        step.single_table_names = Some((Arc::clone(&state.single_tables.names), next_names));
    }

    Ok(Some(applied))
}

fn build_table_applied(
    kind: TableKind,
    id_opt: Option<String>,
    layers: &[Layer],
    ltypes: &[LineType],
    tstyles: &[TextStyle],
    dstyles: &[DimensionStyle],
    cx: &mut Cx<'_>,
) -> Result<Applied, Error> {
    let Some(target_id) = id_opt else {
        return Ok(Applied {
            id: None,
            hash: None,
        });
    };
    let hash_opt = match kind {
        TableKind::Layer => {
            if let Some(l) = layers.iter().find(|l| id::layer(l) == target_id)
                && l.source.key().is_some()
            {
                Some(Hash::layer_checked(l, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic().at(l.source.clone()));
                    Error::Stopped(stop)
                })?)
            } else {
                None
            }
        }
        TableKind::LineType => {
            if let Some(lt) = ltypes.iter().find(|lt| id::line_type(lt) == target_id)
                && lt.source.key().is_some()
            {
                Some(Hash::line_type_checked(lt, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic().at(lt.source.clone()));
                    Error::Stopped(stop)
                })?)
            } else {
                None
            }
        }
        TableKind::TextStyle => {
            if let Some((_, ts)) = tstyles
                .iter()
                .enumerate()
                .find(|(idx, s)| id::text_style(s, *idx) == target_id)
                && ts.source.key().is_some()
            {
                Some(Hash::text_style(ts))
            } else {
                None
            }
        }
        TableKind::DimensionStyle => {
            if let Some((_, ds)) = dstyles
                .iter()
                .enumerate()
                .find(|(idx, s)| id::dimension_style(s, *idx) == target_id)
                && ds.source.key().is_some()
            {
                Some(Hash::dimension_style_checked(ds, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic().at(ds.source.clone()));
                    Error::Stopped(stop)
                })?)
            } else {
                None
            }
        }
    };
    match hash_opt {
        Some(hash) => Ok(Applied {
            id: Some(target_id),
            hash: Some(hash),
        }),
        None => Ok(Applied {
            id: None,
            hash: None,
        }),
    }
}

/// DXF ヘッダー変数 `extra` 差分を `after_header` にマージする
pub(super) fn merge_header_extra(
    header: &mut DxfHeaderValues,
    edits: BTreeMap<Vec<u8>, Vec<Value>>,
) {
    for (k, v) in edits {
        header.extra.insert(k, v);
    }
}
