//! 常駐殻 DB（`shell_db`）への可逆操作と、`ENTITIES` セクションの表・ハンドル参照索引（#950）。
//!
//! 100 万行規模のモデル空間エンティティを毎回走査せずに、画層・線種・文字スタイル・寸法スタイルの
//! 変更・追加・削除、拡張辞書の所有判定、および寸法・表の匿名ブロック専有判定を `O(殻サイズ)` で行う。

use std::collections::{BTreeMap, BTreeSet};

use crate::charset::Charset;
use crate::db::{Data, Object, Value};

use super::shape::{LineTypeSlotRef, LiveKind, LiveRow, LiveShapes};

/// `LiveState::shell_db` に対する 1 件の可逆操作。
#[derive(Clone, Debug)]
pub enum ShellOp {
    /// 既存位置 `pos` のオブジェクトを書き換える
    Replace {
        pos: usize,
        before: Object,
        after: Object,
    },
    /// 既存位置 `pos` のオブジェクトを墓石化する
    Tombstone {
        pos: usize,
        record: Option<u32>,
        object: Object,
    },
    /// 位置 `pos` に新しいオブジェクトを追加する
    Push {
        pos: usize,
        record: Option<u32>,
        object: Object,
    },
    /// ヘッダー変数 `name` の値を更新または削除する
    SetVar {
        name: Vec<u8>,
        before: Option<Vec<Value>>,
        after: Option<Vec<Value>>,
    },
}

impl ShellOp {
    /// 履歴予算用の概算バイト数（論理サイズのみ）
    pub fn approx_bytes(&self) -> usize {
        let obj_bytes = |o: &Object| -> usize {
            64 + o.kind.len()
                + o.values
                    .iter()
                    .map(|v| {
                        24 + match &v.data {
                            Data::Text(b) | Data::Binary(b) => b.len(),
                            _ => 0,
                        }
                    })
                    .sum::<usize>()
        };
        let vals_bytes = |vs: &[Value]| -> usize {
            vs.iter()
                .map(|v| {
                    24 + match &v.data {
                        Data::Text(b) | Data::Binary(b) => b.len(),
                        _ => 0,
                    }
                })
                .sum()
        };
        match self {
            Self::Replace { before, after, .. } => 32 + obj_bytes(before) + obj_bytes(after),
            Self::Tombstone { object, .. } | Self::Push { object, .. } => 32 + obj_bytes(object),
            Self::SetVar {
                name,
                before,
                after,
            } => {
                32 + name.len()
                    + before.as_deref().map_or(0, vals_bytes)
                    + after.as_deref().map_or(0, vals_bytes)
            }
        }
    }
}

/// `ENTITIES` セクション内の全図形が持つ表名・ハンドル・匿名ブロック参照の増分索引。
#[derive(Clone, Debug, Default)]
pub struct ModelRefIndex {
    /// 平面 6 種（`LiveRow`）の画層スロット別参照件数
    pub plain_layer_counts: Vec<u32>,
    /// 平面 6 種（`LiveRow`）の線種スロット別参照件数（`Own(slot)` のみ）
    pub plain_ltype_counts: Vec<u32>,
    /// 平面 6 種（`TEXT` と `INSERT` の `ATTRIB`）が指す折り畳み済み文字スタイル名ごとの件数
    pub plain_style_counts: BTreeMap<Vec<u8>, u32>,
    /// 非平面 `ENTITIES` レコード（一般図形・用紙要素・変換失敗図形・従属レコード）の画層名参照（`8`）
    pub non_plain_layer_names: BTreeMap<Vec<u8>, u32>,
    /// 非平面 `ENTITIES` レコードの XDATA 画層名参照（`1003`）
    pub non_plain_xdata_1003_names: BTreeMap<Vec<u8>, u32>,
    /// 非平面 `ENTITIES` レコードの線種名参照（`6`）
    pub non_plain_ltype_names: BTreeMap<Vec<u8>, u32>,
    /// 非平面 `ENTITIES` レコードの文字スタイル名参照（`7`）
    pub non_plain_style_names: BTreeMap<Vec<u8>, u32>,
    /// 非平面 `ENTITIES` レコードのコード `3` 文字列参照（`may_name` 対象）
    pub non_plain_code3_names: BTreeMap<Vec<u8>, u32>,
    /// 非平面 `ENTITIES` レコードの `DIMENSION` 系以外のコード `3` 文字列参照（`dimension_style::named_elsewhere` 用）
    pub non_plain_code3_other_names: BTreeMap<Vec<u8>, u32>,
    /// 非平面 `ENTITIES` レコードの `Data::Handle` 参照（ハンドル -> `{record -> 出現数}`）
    pub non_plain_handle_records: BTreeMap<u64, BTreeMap<u32, u32>>,
    /// `ENTITIES` セクションの匿名ブロック名参照（小文字 `*d...`・`*t...` -> レコード番号集合）
    pub entity_anon_block_names: BTreeMap<String, BTreeSet<u32>>,
    /// `ENTITIES` セクション内の `ACAD_TABLE` 件数（DXF `CLASS` 91 の増分更新用）
    pub acad_table_entity_count: u32,
    /// モデル行にも用紙要素にも載らなかった `ENTITIES` レコード番号（DXF 改名時の補完用）
    pub unmodelled_entity_records: Vec<u32>,
}

/// [`ModelRefIndex`] に対する 1 段階分の可逆差分。
#[derive(Clone, Debug, Default)]
pub struct ModelRefDelta {
    pub plain_layers: Vec<(u32, i32)>,
    pub plain_ltypes: Vec<(u32, i32)>,
    pub plain_styles: Vec<(Vec<u8>, i32)>,
    pub non_plain_layers: Vec<(Vec<u8>, i32)>,
    pub non_plain_xdata_1003: Vec<(Vec<u8>, i32)>,
    pub non_plain_ltypes: Vec<(Vec<u8>, i32)>,
    pub non_plain_styles: Vec<(Vec<u8>, i32)>,
    pub non_plain_code3: Vec<(Vec<u8>, i32)>,
    pub non_plain_code3_other: Vec<(Vec<u8>, i32)>,
    pub non_plain_handles: Vec<(u64, u32, i32)>,
    pub anon_names: Vec<(String, u32, bool)>,
    pub acad_table_delta: i32,
}

impl ModelRefDelta {
    pub fn approx_bytes(&self) -> usize {
        let map_bytes =
            |v: &[(Vec<u8>, i32)]| -> usize { v.iter().map(|(k, _)| 24 + k.len()).sum() };
        self.plain_layers.len() * 8
            + self.plain_ltypes.len() * 8
            + map_bytes(&self.plain_styles)
            + map_bytes(&self.non_plain_layers)
            + map_bytes(&self.non_plain_xdata_1003)
            + map_bytes(&self.non_plain_ltypes)
            + map_bytes(&self.non_plain_styles)
            + map_bytes(&self.non_plain_code3)
            + map_bytes(&self.non_plain_code3_other)
            + self.non_plain_handles.len() * 16
            + self
                .anon_names
                .iter()
                .map(|(s, _, _)| 24 + s.len())
                .sum::<usize>()
    }

    /// 平面 6 種の行 1 件分の参照を `sign`（`+1` または `-1`）で積む
    pub fn push_plain_row(&mut self, row: &LiveRow, shapes: &LiveShapes, cs: Charset, sign: i32) {
        if row.kind == LiveKind::General {
            return;
        }
        self.plain_layers.push((row.layer_slot, sign));
        if row.extra != u32::MAX
            && let Some(extra) = shapes.pools.extras.get(row.extra as usize)
            && let LineTypeSlotRef::Own(lt_slot) = extra.line_type
        {
            self.plain_ltypes.push((lt_slot, sign));
        }
        match row.kind {
            LiveKind::Text => {
                if let Some(tg) = shapes.texts.get(row.shape as usize)
                    && let Some(spec) = shapes.pools.text_specs.get(tg.spec as usize)
                {
                    let style_str = shapes.pools.bytes.str_of(spec.style);
                    if !style_str.is_empty()
                        && let Ok(raw) = cs.encode(style_str)
                    {
                        self.plain_styles.push((cs.fold(&raw), sign));
                    }
                }
            }
            LiveKind::Insert => {
                if let Some(ins) = shapes.inserts.get(row.shape as usize) {
                    let bname = shapes.pools.bytes.str_of(ins.name);
                    let lower = bname.to_lowercase();
                    if is_anon_parts_name(&lower) {
                        self.anon_names.push((lower, row.record, sign > 0));
                    }
                    let start = ins.attrib_start as usize;
                    let end = start.saturating_add(ins.attrib_count as usize);
                    for idx in start..end {
                        let Some(ar) = shapes.pools.attribs.get(idx) else {
                            break;
                        };
                        self.plain_layers.push((ar.layer_slot(), sign));
                        if ar.extra != u32::MAX
                            && let Some(extra) = shapes.pools.extras.get(ar.extra as usize)
                            && let LineTypeSlotRef::Own(lt_slot) = extra.line_type
                        {
                            self.plain_ltypes.push((lt_slot, sign));
                        }
                        if let Some(spec) = shapes.pools.text_specs.get(ar.text.spec as usize) {
                            let style_str = shapes.pools.bytes.str_of(spec.style);
                            if !style_str.is_empty()
                                && let Ok(raw) = cs.encode(style_str)
                            {
                                self.plain_styles.push((cs.fold(&raw), sign));
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// 非平面 `ENTITIES` レコード 1 件分の参照を `sign`（`+1` または `-1`）で積む
    #[allow(clippy::too_many_arguments)]
    pub fn push_non_plain_object(
        &mut self,
        record: u32,
        kind: &[u8],
        values: &[Value],
        cs: Charset,
        model_owner: Option<u64>,
        paper_owner: Option<u64>,
        dup_handles: bool,
        sign: i32,
    ) {
        if kind == b"ACAD_TABLE" {
            self.acad_table_delta = self.acad_table_delta.saturating_add(sign);
        }
        let is_dimstyle = kind == b"DIMSTYLE";
        let is_dict = kind == b"DICTIONARY";
        let may_name_dim = !is_dimstyle && !is_dict;
        let is_dimensioned = matches!(
            kind,
            b"DIMENSION" | b"ARC_DIMENSION" | b"LARGE_RADIAL_DIMENSION" | b"LEADER" | b"TOLERANCE"
        );
        let mut seen_anon_name = BTreeSet::new();
        for v in values {
            match (v.code, &v.data) {
                (8, Data::Text(raw)) => {
                    self.non_plain_layers.push((cs.fold(raw), sign));
                }
                (1003, Data::Text(raw)) => {
                    self.non_plain_xdata_1003.push((cs.fold(raw), sign));
                }
                (6, Data::Text(raw)) => {
                    self.non_plain_ltypes.push((cs.fold(raw), sign));
                }
                (7, Data::Text(raw)) => {
                    self.non_plain_styles.push((cs.fold(raw), sign));
                }
                (3, Data::Text(raw)) if may_name_dim => {
                    let folded = cs.fold(raw);
                    if !is_dimensioned {
                        self.non_plain_code3_other.push((folded.clone(), sign));
                    }
                    self.non_plain_code3.push((folded, sign));
                }
                (2, Data::Text(raw)) => {
                    if let Some(decoded) = cs.decode(raw) {
                        let lower = decoded.to_lowercase();
                        if is_anon_parts_name(&lower) && seen_anon_name.insert(lower.clone()) {
                            self.anon_names.push((lower, record, sign > 0));
                        }
                    }
                }
                (code, Data::Handle(h)) if *h != 0 => {
                    let skip_self = code == 5 && !dup_handles;
                    let skip_space =
                        code == 330 && (Some(*h) == model_owner || Some(*h) == paper_owner);
                    if !skip_self && !skip_space {
                        self.non_plain_handles.push((*h, record, sign));
                    }
                }
                _ => {}
            }
        }
    }
}

fn add_vec_count(vec: &mut Vec<u32>, slot: u32, delta: i32) {
    let idx = slot as usize;
    if delta > 0 {
        if vec.len() <= idx {
            vec.resize(idx + 1, 0);
        }
        if let Some(c) = vec.get_mut(idx) {
            *c = c.saturating_add(delta as u32);
        }
    } else if delta < 0
        && let Some(c) = vec.get_mut(idx)
    {
        *c = c.saturating_sub(delta.unsigned_abs());
    }
}

fn add_map_count(map: &mut BTreeMap<Vec<u8>, u32>, key: &[u8], delta: i32) {
    if delta > 0 {
        let entry = map.entry(key.to_vec()).or_default();
        *entry = entry.saturating_add(delta as u32);
    } else if delta < 0
        && let Some(cur) = map.get_mut(key)
    {
        *cur = cur.saturating_sub(delta.unsigned_abs());
        if *cur == 0 {
            map.remove(key);
        }
    }
}

fn add_handle_record_count(
    map: &mut BTreeMap<u64, BTreeMap<u32, u32>>,
    handle: u64,
    record: u32,
    delta: i32,
) {
    if delta > 0 {
        let rec_map = map.entry(handle).or_default();
        let entry = rec_map.entry(record).or_default();
        *entry = entry.saturating_add(delta as u32);
    } else if delta < 0
        && let Some(rec_map) = map.get_mut(&handle)
    {
        if let Some(cur) = rec_map.get_mut(&record) {
            *cur = cur.saturating_sub(delta.unsigned_abs());
            if *cur == 0 {
                rec_map.remove(&record);
            }
        }
        if rec_map.is_empty() {
            map.remove(&handle);
        }
    }
}

impl ModelRefIndex {
    /// 平面 6 種の行 1 件を直接計上する（開くときの高速経路用）
    pub fn note_plain_row(&mut self, row: &LiveRow, shapes: &LiveShapes, cs: Charset) {
        if row.kind == LiveKind::General {
            return;
        }
        add_vec_count(&mut self.plain_layer_counts, row.layer_slot, 1);
        if row.extra != u32::MAX
            && let Some(extra) = shapes.pools.extras.get(row.extra as usize)
            && let LineTypeSlotRef::Own(lt_slot) = extra.line_type
        {
            add_vec_count(&mut self.plain_ltype_counts, lt_slot, 1);
        }
        match row.kind {
            LiveKind::Text => {
                if let Some(tg) = shapes.texts.get(row.shape as usize)
                    && let Some(spec) = shapes.pools.text_specs.get(tg.spec as usize)
                {
                    let style_str = shapes.pools.bytes.str_of(spec.style);
                    if !style_str.is_empty()
                        && let Ok(raw) = cs.encode(style_str)
                    {
                        add_map_count(&mut self.plain_style_counts, &cs.fold(&raw), 1);
                    }
                }
            }
            LiveKind::Insert => {
                if let Some(ins) = shapes.inserts.get(row.shape as usize) {
                    let bname = shapes.pools.bytes.str_of(ins.name);
                    let lower = bname.to_lowercase();
                    if is_anon_parts_name(&lower) {
                        self.entity_anon_block_names
                            .entry(lower)
                            .or_default()
                            .insert(row.record);
                    }
                    let start = ins.attrib_start as usize;
                    let end = start.saturating_add(ins.attrib_count as usize);
                    for idx in start..end {
                        let Some(ar) = shapes.pools.attribs.get(idx) else {
                            break;
                        };
                        add_vec_count(&mut self.plain_layer_counts, ar.layer_slot(), 1);
                        if ar.extra != u32::MAX
                            && let Some(extra) = shapes.pools.extras.get(ar.extra as usize)
                            && let LineTypeSlotRef::Own(lt_slot) = extra.line_type
                        {
                            add_vec_count(&mut self.plain_ltype_counts, lt_slot, 1);
                        }
                        if let Some(spec) = shapes.pools.text_specs.get(ar.text.spec as usize) {
                            let style_str = shapes.pools.bytes.str_of(spec.style);
                            if !style_str.is_empty()
                                && let Ok(raw) = cs.encode(style_str)
                            {
                                add_map_count(&mut self.plain_style_counts, &cs.fold(&raw), 1);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// 非平面 `ENTITIES` レコード 1 件を直接計上する（開くときの経路用）
    #[allow(clippy::too_many_arguments)]
    pub fn note_non_plain_object(
        &mut self,
        record: u32,
        kind: &[u8],
        values: &[Value],
        cs: Charset,
        model_owner: Option<u64>,
        paper_owner: Option<u64>,
        dup_handles: bool,
    ) {
        let mut delta = ModelRefDelta::default();
        delta.push_non_plain_object(
            record,
            kind,
            values,
            cs,
            model_owner,
            paper_owner,
            dup_handles,
            1,
        );
        self.apply_delta(&delta, true);
    }

    /// 差分を適用（`forward == true`）または巻き戻す（`forward == false`）
    pub fn apply_delta(&mut self, delta: &ModelRefDelta, forward: bool) {
        let sign = if forward { 1 } else { -1 };
        let table_delta = delta.acad_table_delta * sign;
        if table_delta > 0 {
            self.acad_table_entity_count = self
                .acad_table_entity_count
                .saturating_add(table_delta as u32);
        } else if table_delta < 0 {
            self.acad_table_entity_count = self
                .acad_table_entity_count
                .saturating_sub(table_delta.unsigned_abs());
        }
        for &(slot, d) in &delta.plain_layers {
            add_vec_count(&mut self.plain_layer_counts, slot, d * sign);
        }
        for &(slot, d) in &delta.plain_ltypes {
            add_vec_count(&mut self.plain_ltype_counts, slot, d * sign);
        }
        for (k, d) in &delta.plain_styles {
            add_map_count(&mut self.plain_style_counts, k, d * sign);
        }
        for (k, d) in &delta.non_plain_layers {
            add_map_count(&mut self.non_plain_layer_names, k, d * sign);
        }
        for (k, d) in &delta.non_plain_xdata_1003 {
            add_map_count(&mut self.non_plain_xdata_1003_names, k, d * sign);
        }
        for (k, d) in &delta.non_plain_ltypes {
            add_map_count(&mut self.non_plain_ltype_names, k, d * sign);
        }
        for (k, d) in &delta.non_plain_styles {
            add_map_count(&mut self.non_plain_style_names, k, d * sign);
        }
        for (k, d) in &delta.non_plain_code3 {
            add_map_count(&mut self.non_plain_code3_names, k, d * sign);
        }
        for (k, d) in &delta.non_plain_code3_other {
            add_map_count(&mut self.non_plain_code3_other_names, k, d * sign);
        }
        for &(h, rec, d) in &delta.non_plain_handles {
            add_handle_record_count(&mut self.non_plain_handle_records, h, rec, d * sign);
        }
        // 名前の集合への出し入れは、件数と違って順に依る。置き換えは「外す」「入れる」の順に積むので、戻すときは
        // 後ろから回す（前から回すと「入れる」「外す」になり、残るはずのレコードが集合から消える）
        let anon: Box<dyn Iterator<Item = &(String, u32, bool)>> = if forward {
            Box::new(delta.anon_names.iter())
        } else {
            Box::new(delta.anon_names.iter().rev())
        };
        for (name, rec, is_add) in anon {
            let insert = if forward { *is_add } else { !*is_add };
            if insert {
                self.entity_anon_block_names
                    .entry(name.clone())
                    .or_default()
                    .insert(*rec);
            } else if let Some(set) = self.entity_anon_block_names.get_mut(name) {
                set.remove(rec);
                if set.is_empty() {
                    self.entity_anon_block_names.remove(name);
                }
            }
        }
    }

    /// `ENTITIES` のいずれかが画層（スロット・折り畳み名・ハンドル）を参照しているか
    pub fn any_entity_refs_layer(
        &self,
        slot: Option<u32>,
        folded_name: &[u8],
        handle: Option<u64>,
    ) -> bool {
        if slot.is_some_and(|s| {
            self.plain_layer_counts
                .get(s as usize)
                .copied()
                .unwrap_or(0)
                > 0
        }) {
            return true;
        }
        if self.non_plain_layer_names.contains_key(folded_name)
            || self.non_plain_xdata_1003_names.contains_key(folded_name)
        {
            return true;
        }
        handle.is_some_and(|h| self.non_plain_handle_records.contains_key(&h))
    }

    /// `ENTITIES` のいずれかが線種（スロット・折り畳み名・ハンドル）を参照しているか
    pub fn any_entity_refs_ltype(
        &self,
        slot: Option<u32>,
        folded_name: &[u8],
        handle: Option<u64>,
    ) -> bool {
        if slot.is_some_and(|s| {
            self.plain_ltype_counts
                .get(s as usize)
                .copied()
                .unwrap_or(0)
                > 0
        }) {
            return true;
        }
        if self.non_plain_ltype_names.contains_key(folded_name) {
            return true;
        }
        handle.is_some_and(|h| self.non_plain_handle_records.contains_key(&h))
    }

    /// `ENTITIES` のいずれかが文字スタイル（折り畳み名・ハンドル）を参照しているか
    pub fn any_entity_refs_style(&self, folded_name: &[u8], handle: Option<u64>) -> bool {
        if self.plain_style_counts.contains_key(folded_name)
            || self.non_plain_style_names.contains_key(folded_name)
        {
            return true;
        }
        handle.is_some_and(|h| self.non_plain_handle_records.contains_key(&h))
    }

    /// `ENTITIES` のいずれかが寸法スタイル（折り畳み名・ハンドル）を参照しているか
    pub fn any_entity_refs_dimstyle(&self, folded_name: &[u8], handle: Option<u64>) -> bool {
        if self.non_plain_code3_names.contains_key(folded_name) {
            return true;
        }
        handle.is_some_and(|h| self.non_plain_handle_records.contains_key(&h))
    }

    /// `skip_records` 以外の `ENTITIES` レコードが `handles` のいずれかを指しているか
    pub fn any_other_entity_refs_handles(
        &self,
        handles: &BTreeSet<u64>,
        skip_records: &BTreeSet<u32>,
    ) -> bool {
        handles.iter().any(|h| {
            self.non_plain_handle_records
                .get(h)
                .is_some_and(|recs| recs.keys().any(|r| !skip_records.contains(r)))
        })
    }
}

pub fn is_anon_parts_name(lower: &str) -> bool {
    lower.starts_with("*d") || lower.starts_with("*t")
}

/// 殻 DB（`Section::Entities` スタブと墓石を除く）およびヘッダー変数が `handles` のいずれかを指すか
pub fn shell_pointed(
    db: &crate::db::AcadDb,
    skip: &BTreeSet<usize>,
    handles: &BTreeSet<u64>,
    cx: &mut zumen_base::Cx<'_>,
    place: &zumen_base::Ref,
) -> Result<bool, zumen_sdk::Error> {
    if handles.is_empty() {
        return Ok(false);
    }
    let points = |data: &Data| matches!(data, Data::Handle(found) if handles.contains(found));
    for (at, object) in db.objects().iter().enumerate() {
        super::super::work(cx, 1, place)?;
        if skip.contains(&at)
            || object.section == crate::db::Section::Entities
            || (object.kind.is_empty()
                && matches!(&object.section, crate::db::Section::Other(s) if s.is_empty()))
        {
            continue;
        }
        super::super::work(cx, object.values.len() as u64, place)?;
        if object.values.iter().any(|value| points(&value.data)) {
            return Ok(true);
        }
    }
    for (_, values) in db.variables() {
        super::super::work(cx, 1 + values.len() as u64, place)?;
        if values.iter().any(|value| points(&value.data)) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// ペーパー空間の `*Paper_Space` ブロックレコードのハンドルを引く
pub fn space_paper_owner(state: &super::open::LiveState) -> Option<u64> {
    match &state.backing {
        super::backing::LiveBacking::Dwg(dwg) => dwg.single.paper_owner(),
        _ => state
            .shell_db
            .objects()
            .iter()
            .find(|o| {
                o.section == crate::db::Section::Tables
                    && o.kind == b"BLOCK_RECORD"
                    && matches!(o.first(2), Some(Data::Text(n)) if n.eq_ignore_ascii_case(b"*Paper_Space"))
            })
            .and_then(Object::handle),
    }
}
