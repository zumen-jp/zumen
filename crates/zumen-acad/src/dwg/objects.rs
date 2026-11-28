//! DWG のオブジェクトから、系統で共有するオブジェクトの表を作る（決定 0023）。
//!
//! どのオブジェクトにも、マップのハンドル（5。DIMSTYLE は 105）を置く。所有者（330）は、ハンドルの並びの
//! 先頭から読む（空間の図形は、ヘッダーの変数が指す空間のブロックのレコード）。図形は、画層の名前（8）と、共通のフィールドのうち既定の値でないものを置く。図形ごとのフィールドは、
//! 今は TEXT・ATTRIB・ATTDEF・TOLERANCE・LEADER・MLINE・VIEWPORT・INSERT・LINE・ARC・CIRCLE・POINT・MTEXT・SOLID・TRACE・3DFACE・
//! SHAPE・ELLIPSE・RAY・XLINE・LWPOLYLINE・SPLINE・HATCH・POLYLINE・VERTEX・DIMENSION を読む。表のレコードは、名前（2）と LAYER・STYLE・LTYPE・APPID・VIEW・UCS・VPORT・DIMSTYLE のフィールドを読む。
//! オブジェクトは、今は MLINESTYLE・DICTIONARY・ACDBDICTIONARYWDFLT・XRECORD・GROUP・DICTIONARYVAR・SCALE・LAYOUT・SPATIAL_FILTER などのフィールドを読む。
//! 図形が表のレコードをハンドルで指すフィールド（画層・線種・文字スタイル・ブロック・寸法スタイル）は、レコードの名前に直して置く。
//! 型が 500 以上のオブジェクトは、番号が同じクラスで種類を決める。
//! 読めないオブジェクトは、ハンドルだけを持たせて置き、診断を返す。

//!
//! このファイルは、オブジェクトの表の組み立てと、共通フィールド・ハンドルの配置を持つ。種類ごとの読み取りとビット位置の走査は、子のモジュールに分けて置く。
//!
//! - `layout`: 書き戻し・再符号化が参照する共通ヘッダーとハンドルのビット位置
//! - `records`: 表のレコード（LAYER・STYLE・LTYPE・VIEW・UCS・VPORT・DIMSTYLE・BLOCK_RECORD・APPID）
//! - `non_entities`: 図形でないオブジェクト（DICTIONARY・XRECORD・LAYOUT・GROUP・MLINESTYLE・TABLESTYLE など）
//! - `annotations`: 文字・属性・引出線・マルチライン・ビューポート・挿入・寸法
//! - `tables`: IMAGE・MULTILEADER・ACAD_TABLE
//! - `geometry`: 線・円弧・楕円・ポリライン・スプライン・頂点・ハッチング
use std::collections::BTreeMap;
use std::ops::Range;

use super::bits::Bits;
use super::header::{self, Header};
use super::kinds::{
    APPID, APPID_CONTROL, ARC, ATTDEF, ATTRIB, BLOCK, BLOCK_RECORD, BLOCK_RECORD_CONTROL, CIRCLE,
    DICTIONARY, DIMENSION_ALIGNED, DIMENSION_ANGULAR_2LINE, DIMENSION_ANGULAR_3PT,
    DIMENSION_DIAMETER, DIMENSION_LINEAR, DIMENSION_ORDINATE, DIMENSION_RADIUS, DIMSTYLE,
    DIMSTYLE_CONTROL, ELLIPSE, ENDBLK, FACE3D, GROUP, INSERT, LAYER, LAYER_CONTROL, LEADER, LINE,
    LTYPE, LTYPE_CONTROL, LWPOLYLINE, MINSERT, MLINE, MLINESTYLE, MTEXT, POINT, POLYLINE_2D,
    POLYLINE_3D, POLYLINE_MESH, POLYLINE_PFACE, RAY, SEQEND, SHAPE, SOLID, SPLINE, STYLE,
    STYLE_CONTROL, TEXT, TOLERANCE, TRACE, UCS, UCS_CONTROL, VERTEX_2D, VERTEX_3D, VERTEX_MESH,
    VERTEX_PFACE, VERTEX_PFACE_FACE, VIEW, VIEW_CONTROL, VIEWPORT, VP_ENT_HDR, VP_ENT_HDR_CONTROL,
    VPORT, VPORT_CONTROL, XLINE,
};
use super::{COMMON_OBJECT, DwgFile, Entry, Release, stopped_at};
use crate::db::{AcadDb, Data, DataType, Object, Origin, Section, Value, caret};
use zumen_base::{Cx, Diagnostic, Kind, Ref, SpecRef, codes};
use zumen_sdk::Error;

mod annotations;
mod geometry;
mod layout;
mod non_entities;
mod records;
mod tables;

use self::annotations::*;
#[cfg(test)]
pub(super) use self::annotations::{attribute, mtext};
pub(super) use self::annotations::{leader, mtext_embedded};
pub(super) use self::geometry::hatch_gradient;
use self::geometry::*;
pub(super) use self::layout::*;
use self::non_entities::*;
use self::records::*;
pub(super) use self::records::{DIM_FIELDS, Dim, dim_fields, view, vport};
pub(super) use self::tables::multileader;
use self::tables::*;

pub(super) const COMMON_ENTITY: SpecRef = SpecRef {
    spec: "ods_dwg_5_4_1",
    section: "20.4.1 Common entity data",
};

const EXTENDED_DATA: SpecRef = SpecRef {
    spec: "ods_dwg_5_4_1",
    section: "28 Extended Entity Data (Extended Object Data)",
};
const COMMON_ENTITY_HANDLES: SpecRef = SpecRef {
    spec: "ods_dwg_5_4_1",
    section: "20.4.2 Common entity handle data",
};

/// 型から、DXF の名前と属する所。クラスで決まる型（500 以上）と、知らない型は `None`
pub(super) fn kind(type_code: u16) -> Option<(&'static [u8], Section)> {
    let entity = |name: &'static [u8]| Some((name, Section::Entities));
    let table = |name: &'static [u8]| Some((name, Section::Tables));
    let object = |name: &'static [u8]| Some((name, Section::Objects));
    match type_code {
        TEXT => entity(b"TEXT"),
        ATTRIB => entity(b"ATTRIB"),
        ATTDEF => entity(b"ATTDEF"),
        BLOCK => Some((b"BLOCK", Section::Blocks)),
        ENDBLK => Some((b"ENDBLK", Section::Blocks)),
        SEQEND => entity(b"SEQEND"),
        INSERT | MINSERT => entity(b"INSERT"),
        VERTEX_2D..=VERTEX_PFACE_FACE => entity(b"VERTEX"),
        POLYLINE_2D | POLYLINE_3D | POLYLINE_PFACE | POLYLINE_MESH => entity(b"POLYLINE"),
        ARC => entity(b"ARC"),
        CIRCLE => entity(b"CIRCLE"),
        LINE => entity(b"LINE"),
        DIMENSION_ORDINATE..=DIMENSION_DIAMETER => entity(b"DIMENSION"),
        POINT => entity(b"POINT"),
        FACE3D => entity(b"3DFACE"),
        SOLID => entity(b"SOLID"),
        TRACE => entity(b"TRACE"),
        SHAPE => entity(b"SHAPE"),
        VIEWPORT => entity(b"VIEWPORT"),
        ELLIPSE => entity(b"ELLIPSE"),
        SPLINE => entity(b"SPLINE"),
        0x25 => entity(b"REGION"),
        0x26 => entity(b"3DSOLID"),
        0x27 => entity(b"BODY"),
        RAY => entity(b"RAY"),
        XLINE => entity(b"XLINE"),
        DICTIONARY => object(b"DICTIONARY"),
        0x2B => entity(b"OLEFRAME"),
        MTEXT => entity(b"MTEXT"),
        TOLERANCE => entity(b"TOLERANCE"),
        LEADER => entity(b"LEADER"),
        MLINE => entity(b"MLINE"),
        BLOCK_RECORD_CONTROL | LAYER_CONTROL | STYLE_CONTROL | LTYPE_CONTROL | VIEW_CONTROL
        | UCS_CONTROL | VPORT_CONTROL | APPID_CONTROL | DIMSTYLE_CONTROL => table(b"TABLE"),
        BLOCK_RECORD => table(b"BLOCK_RECORD"),
        LAYER => table(b"LAYER"),
        STYLE => table(b"STYLE"),
        LTYPE => table(b"LTYPE"),
        VIEW => table(b"VIEW"),
        UCS => table(b"UCS"),
        VPORT => table(b"VPORT"),
        APPID => table(b"APPID"),
        DIMSTYLE => table(b"DIMSTYLE"),
        // DXF にない表。名前は DWG のもの
        VP_ENT_HDR_CONTROL => table(b"VP_ENT_HDR_CONTROL"),
        VP_ENT_HDR => table(b"VP_ENT_HDR"),
        GROUP => object(b"GROUP"),
        MLINESTYLE => object(b"MLINESTYLE"),
        0x4A => entity(b"OLE2FRAME"),
        0x4B => object(b"DUMMY"),
        0x4C => object(b"LONG_TRANSACTION"),
        LWPOLYLINE => entity(b"LWPOLYLINE"),
        0x4E => entity(b"HATCH"),
        0x4F => object(b"XRECORD"),
        0x50 => object(b"ACDBPLACEHOLDER"),
        0x51 => object(b"VBA_PROJECT"),
        0x52 => object(b"LAYOUT"),
        0x1F2 => entity(b"ACAD_PROXY_ENTITY"),
        0x1F3 => object(b"ACAD_PROXY_OBJECT"),
        _ => None,
    }
}

impl super::Class {
    pub(super) fn kind(&self) -> (&[u8], Section) {
        (
            self.name.as_slice(),
            if self.entity {
                Section::Entities
            } else {
                Section::Objects
            },
        )
    }
}

impl DwgFile {
    /// 型から、DXF の名前と属する所。500 以上の型は、番号が同じクラスで決める。知らない型は `None`
    pub(crate) fn kind(&self, type_code: u16) -> Option<(&[u8], Section)> {
        if let Some(found) = kind(type_code) {
            return Some(found);
        }
        self.classes
            .iter()
            .find(|c| c.number == type_code)
            .map(super::Class::kind)
    }

    /// オブジェクトの表を作る。予算の上限か中断の合図で止めたときだけ失敗する
    pub fn objects(&self, cx: &mut Cx) -> Result<AcadDb, Error> {
        let header = self
            .header_section()
            .and_then(|(src, span)| header::header(src, span, self.release, cx));
        let classes_place = self
            .locators
            .iter()
            .find(|l| l.number == super::CLASSES_NUMBER && l.size > 0)
            .map(|l| Ref::at_bytes(u64::from(l.seeker), u64::from(l.seeker) + u64::from(l.size)))
            .or_else(|| {
                self.container
                    .as_ref()
                    .and_then(|c| c.section(b"AcDb:Classes"))
                    .filter(|s| !s.is_empty())
                    .map(|s| Ref::at_bytes(0, s.len() as u64))
            });
        // オブジェクトごとに全クラスを探索しない。重複した番号を読むときは従来通り最初の宣言を使う。
        let mut classes = BTreeMap::new();
        for class in &self.classes {
            cx.check(Kind::Work, 1)
                .map_err(|stop| match &classes_place {
                    Some(place) => stopped_at(cx, stop, place.clone()),
                    None => super::stopped(cx, stop),
                })?;
            classes.entry(class.number).or_insert_with(|| class.kind());
        }
        let mut found = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            let place = Ref::at_bytes(entry.span.start as u64, entry.span.end as u64);
            cx.check(Kind::Work, 1)
                .map_err(|stop| stopped_at(cx, stop, place))?;
            let kind = kind(entry.type_code).or_else(|| classes.get(&entry.type_code).cloned());
            let fields = kind.as_ref().and_then(|(name, section)| {
                // BLOCK と ENDBLK は、DXF では BLOCKS のセクションに属するが、DWG では図形として書かれる
                let entity = matches!(section, Section::Entities | Section::Blocks);
                read(self.data(entry), self.release, entry, name, entity, header)
            });
            found.push((kind, fields));
        }
        if let Some(first_sub) = self.entries.iter().find(|entry| {
            matches!(
                entry.type_code,
                ATTRIB | VERTEX_2D..=VERTEX_PFACE_FACE | SEQEND
            )
        }) {
            cx.check(
                Kind::DecodedBytes,
                (self.entries.len() as u64).saturating_mul(32),
            )
            .map_err(|stop| {
                stopped_at(
                    cx,
                    stop,
                    Ref::at_bytes(first_sub.span.start as u64, first_sub.span.end as u64),
                )
            })?;
            let handle_to_rec: BTreeMap<u64, usize> = self
                .entries
                .iter()
                .enumerate()
                .map(|(idx, entry)| (entry.handle, idx))
                .collect();
            let sub_owners = self.subentity_owners(|h| handle_to_rec.get(&h).copied(), cx)?;
            if !sub_owners.is_empty() {
                for (entry, (_, fields)) in self.entries.iter().zip(found.iter_mut()) {
                    if let (Some(f), Some(&parent_owner)) =
                        (fields.as_mut(), sub_owners.get(&entry.handle))
                    {
                        f.owner = Some(parent_owner);
                        f.values.retain(|v| v.code != 67);
                    }
                }
            }
        }
        if let Some(header) = header {
            let records = self
                .entries
                .iter()
                .zip(found.iter_mut())
                .filter(|(entry, _)| entry.type_code == BLOCK_RECORD)
                .filter(|(entry, _)| entry.handle != header.model && entry.handle != header.paper)
                .map(|(_, (_, fields))| fields.as_mut());
            number_anonymous(records);
        }
        // 図形は表のレコードとマルチラインスタイルをハンドルで指すので、先にその型と名前を集める
        let names: BTreeMap<u64, (u16, Vec<u8>)> = self
            .entries
            .iter()
            .zip(&found)
            .filter(|(entry, _)| is_table_record(entry.type_code) || entry.type_code == MLINESTYLE)
            .filter_map(|(entry, (_, fields))| {
                let name = fields.as_ref()?.values.iter().find(|v| v.code == 2)?;
                match &name.data {
                    Data::Text(name) => Some((entry.handle, (entry.type_code, name.clone()))),
                    _ => None,
                }
            })
            .collect();
        // DBCOLOR ごとの、RGB の値（420）と名前（430）
        let books: BTreeMap<u64, Vec<Value>> = self
            .entries
            .iter()
            .zip(&found)
            .filter(|(_, (kind, _))| kind.as_ref().is_some_and(|(kind, _)| *kind == b"DBCOLOR"))
            .filter_map(|(entry, (_, fields))| {
                let values = &fields.as_ref()?.values;
                let book: Vec<Value> = values
                    .iter()
                    .filter(|v| matches!(v.code, 420 | 430))
                    .cloned()
                    .collect();
                Some((entry.handle, book))
            })
            .collect();
        let mut objects = Vec::with_capacity(self.entries.len());
        // 所有者ごとの、これまでのビューポートの数
        let mut viewports: BTreeMap<u64, i64> = BTreeMap::new();
        // オブジェクトごとの拡張データ。ほかの値を移した後で、終わりに置く
        let mut extended = Vec::with_capacity(self.entries.len());
        for (entry, (kind, fields)) in self.entries.iter().zip(found) {
            let at = Ref::at_bytes(entry.span.start as u64, entry.span.end as u64);
            let handle_code = if entry.type_code == DIMSTYLE { 105 } else { 5 };
            let mut extra = Vec::new();
            let mut values = vec![Value {
                code: handle_code,
                data: Data::Handle(entry.handle),
            }];
            let (kind, section) = match kind {
                Some((kind, section)) => {
                    let entity = matches!(section, Section::Entities | Section::Blocks);
                    match fields {
                        Some(fields) => {
                            let (own, xdata) = fields.place(&names, &books, entry, cx, &at);
                            values.extend(own);
                            extra = xdata;
                        }
                        None => cx.report(
                            Diagnostic::new(codes::DWG_OBJECT_INVALID)
                                .with("type", i64::from(entry.type_code))
                                .at(at)
                                .cite(if entity { COMMON_ENTITY } else { COMMON_OBJECT }),
                        ),
                    }
                    (kind.to_vec(), section)
                }
                None => {
                    cx.report(
                        Diagnostic::new(codes::DWG_TYPE_UNSUPPORTED)
                            .with("type", i64::from(entry.type_code))
                            .at(at),
                    );
                    (Vec::new(), Section::Other(Vec::new()))
                }
            };
            let mut object = Object {
                kind,
                section,
                values,
                origin: Origin::Dwg {
                    offset: entry.span.start,
                    end: entry.span.end,
                },
            };
            // ビューポートの番号（69）は DWG に書かれない。所有者ごとにオブジェクトのマップの順（ハンドルの順）で
            // 1 から振る。1 は用紙そのものを表すビューポート（推定。docs/formats/dwg.md）
            if let (b"VIEWPORT", Some(owner)) = (object.kind.as_slice(), object.owner()) {
                let number = viewports.entry(owner).or_default();
                *number += 1;
                object.values.push(int(69, *number));
            }
            objects.push(object);
            extended.push(extra);
        }
        to_blocks(&mut objects);
        if let Some(header) = header {
            in_blocks(&mut objects, header);
        }
        for (object, xdata) in objects.iter_mut().zip(extended) {
            object.values.extend(xdata);
        }
        let mut db = AcadDb::default();
        for object in objects {
            db.push(object);
        }
        db.set_variable(b"$ACADVER", vec![text_value(1, self.version())]);
        db.set_variable(
            b"$DWGCODEPAGE",
            vec![text_value(3, code_page_name(self.code_page))],
        );
        if let Some(header) = header {
            let [x0, y0, x1, y1] = header.limits;
            db.set_variable(b"$INSUNITS", vec![int(70, i64::from(header.units))]);
            db.set_variable(b"$PLIMMIN", vec![real(10, x0), real(20, y0)]);
            db.set_variable(b"$PLIMMAX", vec![real(10, x1), real(20, y1)]);
            db.set_variable(b"$LTSCALE", vec![real(40, header.line_type_scale)]);
            db.set_variable(
                b"$PSLTSCALE",
                vec![int(70, i64::from(header.paper_line_types))],
            );
            db.set_variable(b"$PDMODE", vec![int(70, i64::from(header.point_mode))]);
            db.set_variable(b"$PDSIZE", vec![real(40, header.point_size)]);
        }
        Ok(db)
    }

    /// 親図形（`POLYLINE`・属性付き `INSERT` / `MINSERT`）のハンドルストリームから、自身の所有者だけでは親に繋がらない
    /// 子レコード（`VERTEX`・`ATTRIB`・`SEQEND`）の所有者を補う（#914）
    pub(super) fn subentity_owners(
        &self,
        lookup_record: impl Fn(u64) -> Option<usize>,
        cx: &mut Cx<'_>,
    ) -> Result<BTreeMap<u64, u64>, Error> {
        let mut unowned_subs: BTreeMap<u64, u16> = BTreeMap::new();
        for entry in &self.entries {
            if !matches!(
                entry.type_code,
                ATTRIB | VERTEX_2D..=VERTEX_PFACE_FACE | SEQEND
            ) {
                continue;
            }
            let valid_parent = fast_direct_owner(self.data(entry), self.release, entry, true, None)
                .and_then(&lookup_record)
                .and_then(|rec| self.entries.get(rec))
                .is_some_and(|parent| expected_subentity_parent(entry.type_code, parent.type_code));
            if !valid_parent {
                let place = Ref::at_bytes(entry.span.start as u64, entry.span.end as u64);
                cx.check(Kind::Work, 1)
                    .and_then(|()| cx.check(Kind::DecodedBytes, 24))
                    .map_err(|stop| stopped_at(cx, stop, place))?;
                unowned_subs.insert(entry.handle, entry.type_code);
            }
        }
        if unowned_subs.is_empty() {
            return Ok(BTreeMap::new());
        }
        let mut owners = BTreeMap::new();
        for entry in &self.entries {
            if !matches!(
                entry.type_code,
                INSERT | MINSERT | POLYLINE_2D | POLYLINE_3D | POLYLINE_PFACE | POLYLINE_MESH
            ) {
                continue;
            }
            let place = Ref::at_bytes(entry.span.start as u64, entry.span.end as u64);
            cx.check(Kind::Work, 1)
                .map_err(|stop| stopped_at(cx, stop, place.clone()))?;
            if let Some(children) = self.parent_owned_subentities(entry, &lookup_record, cx)? {
                for child_handle in children {
                    if let Some(&sub_type) = unowned_subs.get(&child_handle)
                        && expected_subentity_parent(sub_type, entry.type_code)
                    {
                        cx.check(Kind::DecodedBytes, 32)
                            .map_err(|stop| stopped_at(cx, stop, place.clone()))?;
                        owners.entry(child_handle).or_insert(entry.handle);
                    }
                }
            }
        }
        Ok(owners)
    }

    fn parent_owned_subentities(
        &self,
        entry: &Entry,
        lookup_record: &impl Fn(u64) -> Option<usize>,
        cx: &mut Cx<'_>,
    ) -> Result<Option<Vec<u64>>, Error> {
        let data = self.data(entry);
        let parsed = (|| -> Option<(Bits<'_>, Option<i32>)> {
            let mut bits = Bits::with_release(data, self.release);
            let handles_at = match entry.handles {
                Some(at) => {
                    bits.bot()?;
                    bits.split_strings(at)?;
                    at
                }
                None => {
                    bits.bs()?;
                    let at = usize::try_from(bits.rl()?).ok()?;
                    if self.release == Release::R2007 {
                        bits.split_strings(at)?;
                    }
                    at
                }
            };
            bits.handle()?;
            skip_extended_data(&mut bits)?;
            let common = entity_data(&mut bits)?;
            if bits.pos() > handles_at {
                return None;
            }
            let mut owned_count = None;
            let has_children = match entry.type_code {
                INSERT => {
                    let own = insert_with_owned(&mut bits, false, &mut owned_count)?;
                    let attribs = own.iter().any(|v| v.code == 66 && v.data == Data::Int(1));
                    if attribs && self.release >= Release::R2004 {
                        owned_count = Some(bits.bl()?);
                    }
                    attribs
                }
                MINSERT => {
                    let own = insert_with_owned(&mut bits, true, &mut owned_count)?;
                    own.iter().any(|v| v.code == 66 && v.data == Data::Int(1))
                }
                POLYLINE_2D => {
                    polyline2d(&mut bits)?;
                    if self.release >= Release::R2004 {
                        owned_count = Some(bits.bl()?);
                    }
                    true
                }
                POLYLINE_3D => {
                    polyline3d(&mut bits)?;
                    if self.release >= Release::R2004 {
                        owned_count = Some(bits.bl()?);
                    }
                    true
                }
                POLYLINE_PFACE => {
                    polyface(&mut bits)?;
                    if self.release >= Release::R2004 {
                        owned_count = Some(bits.bl()?);
                    }
                    true
                }
                POLYLINE_MESH => {
                    mesh(&mut bits)?;
                    if self.release >= Release::R2004 {
                        owned_count = Some(bits.bl()?);
                    }
                    true
                }
                _ => return None,
            };
            if !has_children {
                return None;
            }
            bits.seek(handles_at);
            if common.entmode == 0 {
                bits.handle()?;
            }
            for _ in 0..common.reactors {
                bits.handle()?;
            }
            if common.xdic {
                bits.handle()?;
            }
            if !common.no_links {
                bits.handle()?;
                bits.handle()?;
            }
            if common.color_handle {
                bits.handle()?;
            }
            bits.handle()?;
            if common.ltype_flags == 3 {
                bits.handle()?;
            }
            if common.plotstyle_handle {
                bits.handle()?;
            }
            for _ in 0..common.styles {
                bits.handle()?;
            }
            if matches!(entry.type_code, INSERT | MINSERT) {
                bits.handle()?;
            }
            Some((bits, owned_count))
        })();
        let Some((mut bits, owned_count)) = parsed else {
            return Ok(None);
        };
        let place = Ref::at_bytes(entry.span.start as u64, entry.span.end as u64);
        if self.release >= Release::R2004 {
            let Some(count) = owned_count.and_then(|c| usize::try_from(c).ok()) else {
                return Ok(None);
            };
            if count > self.entries.len() {
                return Ok(None);
            }
            let total = (count as u64).saturating_add(1);
            cx.check(Kind::Work, total)
                .and_then(|()| cx.check(Kind::DecodedBytes, total.saturating_mul(8)))
                .map_err(|stop| stopped_at(cx, stop, place))?;
            let mut out = Vec::with_capacity(count + 1);
            for _ in 0..=count {
                let Some(h) = bits.handle().and_then(|h| h.resolve(entry.handle)) else {
                    return Ok(None);
                };
                if h != 0 {
                    out.push(h);
                }
            }
            Ok(Some(out))
        } else {
            let Some((first, last, seqend)) = (|| {
                let first = bits.handle()?.resolve(entry.handle)?;
                let last = bits.handle()?.resolve(entry.handle)?;
                let seqend = bits.handle()?.resolve(entry.handle)?;
                Some((first, last, seqend))
            })() else {
                return Ok(None);
            };
            let mut out = Vec::new();
            let mut visited = std::collections::BTreeSet::new();
            let mut cur = first;
            while cur != 0 && !visited.contains(&cur) {
                cx.check(Kind::Work, 1)
                    .and_then(|()| cx.check(Kind::DecodedBytes, 32))
                    .map_err(|stop| stopped_at(cx, stop, place.clone()))?;
                let Some(child) = lookup_record(cur).and_then(|rec| self.entries.get(rec)) else {
                    break;
                };
                if child.type_code == SEQEND
                    || !expected_subentity_parent(child.type_code, entry.type_code)
                {
                    break;
                }
                visited.insert(cur);
                out.push(cur);
                if cur == last {
                    break;
                }
                let next = entity_links(self.data(child), cur).map_or(0, |links| links.next);
                cur = next;
            }
            if seqend != 0 {
                out.push(seqend);
            }
            Ok(Some(out))
        }
    }
}

fn expected_subentity_parent(sub_type: u16, parent_type: u16) -> bool {
    match sub_type {
        ATTRIB => matches!(parent_type, INSERT | MINSERT),
        VERTEX_2D..=VERTEX_PFACE_FACE => {
            matches!(
                parent_type,
                POLYLINE_2D | POLYLINE_3D | POLYLINE_PFACE | POLYLINE_MESH
            )
        }
        SEQEND => matches!(
            parent_type,
            INSERT | MINSERT | POLYLINE_2D | POLYLINE_3D | POLYLINE_PFACE | POLYLINE_MESH
        ),
        _ => false,
    }
}

/// オブジェクトのデータから直接の所有者ハンドルだけを高速に読む
pub(super) fn fast_direct_owner(
    data: &[u8],
    release: Release,
    entry: &Entry,
    entity: bool,
    header: Option<Header>,
) -> Option<u64> {
    let mut bits = Bits::with_release(data, release);
    let handles_at = match entry.handles {
        Some(at) => {
            bits.bot()?;
            bits.split_strings(at)?;
            at
        }
        None => {
            bits.bs()?;
            let at = usize::try_from(bits.rl()?).ok()?;
            if release == Release::R2007 {
                bits.split_strings(at)?;
            }
            at
        }
    };
    bits.handle()?;
    skip_extended_data(&mut bits)?;
    if entity {
        let entmode = entity_data_entmode(&mut bits, release)?;
        match entmode {
            0 => {
                bits.seek(handles_at);
                bits.handle()?.resolve(entry.handle)
            }
            1 => header.map(|h| h.paper),
            2 => header.map(|h| h.model),
            _ => None,
        }
    } else {
        bits.seek(handles_at);
        bits.handle()?.resolve(entry.handle)
    }
}

/// DWG は、名前のないブロック（`*D`・`*U`・`*T` など）と、今の配置でない用紙空間（`*Paper_Space`）の
/// 名前に番号を持たない。DXF と同じく、モデル空間と今の用紙空間を除いたブロックのレコードの、
/// オブジェクトのマップの順（ハンドルの順）の位置を番号として名前の後ろに付ける（推定。サンプルの DWG と DXF の
/// 比較で確かめた。docs/formats/dwg.md）。`records` は、その順のレコードのフィールド
pub(super) fn number_anonymous<'a>(records: impl Iterator<Item = Option<&'a mut Fields>>) {
    // 番号を明示したブロックを含む外部実装の図面でも、その名前を予約しておく。
    let records: Vec<_> = records.collect();
    let mut reserved: std::collections::BTreeSet<_> = records
        .iter()
        .filter_map(|fields| {
            let value = fields.as_ref()?.values.iter().find(|v| v.code == 2)?;
            let Data::Text(name) = &value.data else {
                return None;
            };
            (name.starts_with(b"*") && name.last().is_some_and(u8::is_ascii_digit))
                .then(|| name.to_ascii_lowercase())
        })
        .collect();
    let mut next_by_prefix = BTreeMap::new();
    for (number, fields) in records.into_iter().enumerate() {
        let Some(name) = fields.and_then(|fields| fields.values.iter_mut().find(|v| v.code == 2))
        else {
            continue;
        };
        if let Data::Text(name) = &mut name.data
            && (name.eq_ignore_ascii_case(b"*Paper_Space")
                || name.split_first().is_some_and(|(first, rest)| {
                    *first == b'*' && !rest.is_empty() && rest.iter().all(u8::is_ascii_alphabetic)
                }))
        {
            let prefix = name.to_ascii_lowercase();
            let next = next_by_prefix.entry(prefix.clone()).or_insert(number);
            *next = (*next).max(number);
            loop {
                let suffix = next.to_string();
                *next += 1;
                let mut candidate = prefix.clone();
                candidate.extend_from_slice(suffix.as_bytes());
                if reserved.insert(candidate) {
                    name.extend_from_slice(suffix.as_bytes());
                    break;
                }
            }
        }
    }
}

/// BLOCK_RECORD から読んだフラグ・基点などを、そのレコードを所有者に持つ BLOCK の名前の後ろへ移す
fn to_blocks(objects: &mut [Object]) {
    let mut moved: BTreeMap<u64, Vec<Value>> = BTreeMap::new();
    for object in objects.iter_mut() {
        if object.kind != b"BLOCK_RECORD" {
            continue;
        }
        let Some(handle) = object.handle() else {
            continue;
        };
        // 70 は、最初のもの（フラグ）だけを移す。後の 70 は挿入の単位で、BLOCK_RECORD に残す
        let mut flags = false;
        let (block, own) = object.values.drain(..).partition(|value| {
            let first = value.code != 70 || !flags;
            flags |= value.code == 70;
            first && BLOCK_FIELDS.contains(&value.code)
        });
        object.values = own;
        moved.insert(handle, block);
    }
    for object in objects.iter_mut() {
        if object.kind != b"BLOCK" {
            continue;
        }
        if let Some(values) = object.owner().and_then(|owner| moved.remove(&owner)) {
            object.values.extend(values);
        }
    }
}

/// DWG は図形の所属を書かないので、DXF の ENTITIES と同じく、所有者をたどってモデル空間か用紙空間の
/// ブロックのレコードに着く図形だけを図形の所に置き、ほかのブロックのレコードに着く図形はブロックの所に移す。
/// 所有者が分からない図形は、図形の所に残す
fn in_blocks(objects: &mut [Object], header: Header) {
    let owners: BTreeMap<u64, Option<u64>> = objects
        .iter()
        .filter(|object| object.section == Section::Entities)
        .filter_map(|object| Some((object.handle()?, object.owner())))
        .collect();
    let moved: Vec<bool> = objects
        .iter()
        .map(|object| {
            if object.section != Section::Entities {
                return false;
            }
            let mut owner = object.owner();
            // 図形の所有者が図形（VERTEX の POLYLINE、ATTRIB の INSERT など）なら、その所有者へ。輪は数えて止める
            for _ in 0..owners.len() {
                match owner.and_then(|o| owners.get(&o)) {
                    Some(next) => owner = *next,
                    None => break,
                }
            }
            owner.is_some_and(|o| o != header.model && o != header.paper)
        })
        .collect();
    for (object, moved) in objects.iter_mut().zip(moved) {
        if moved {
            object.section = Section::Blocks;
        }
    }
}

/// 1 レコード単位の DWG 復号で使い回すスレッド単位の作業領域。
///
/// 共有メモリ並列 wasm やネイティブ並列読み込みで、レコードごとの一時 `Vec` 確保による
/// 大域アロケーターのロック競合を避けるために使う。各スレッドが 1 つ保持して繰り返し渡す。
#[derive(Debug)]
pub struct DwgDecodeScratch {
    pub(super) values: Vec<Value>,
    reactors: Vec<u64>,
    records: Vec<RecordRef>,
    xdata: Vec<(u64, Option<Vec<Xdata>>)>,
    points_xy: Vec<(f64, f64)>,
    bulges: Vec<f64>,
    widths: Vec<(f64, f64)>,
    utf16_buf: Vec<u16>,
    text_buf: Vec<u8>,
    pub(super) extra: Vec<Value>,
    text_pool: Vec<Vec<u8>>,
    pub(super) object: Object,
}

const MAX_TEXT_POOL: usize = 32;
const MAX_RETAINED_BYTES: usize = 4096;
const MAX_RETAINED_ITEMS: usize = 256;

impl Default for DwgDecodeScratch {
    fn default() -> Self {
        Self::new()
    }
}

impl DwgDecodeScratch {
    /// 空の作業領域を作る
    pub fn new() -> Self {
        Self {
            values: Vec::new(),
            reactors: Vec::new(),
            records: Vec::new(),
            xdata: Vec::new(),
            points_xy: Vec::new(),
            bulges: Vec::new(),
            widths: Vec::new(),
            utf16_buf: Vec::new(),
            text_buf: Vec::new(),
            extra: Vec::new(),
            text_pool: Vec::new(),
            object: Object {
                kind: Vec::new(),
                section: Section::Other(Vec::new()),
                values: Vec::new(),
                origin: Origin::New,
            },
        }
    }

    /// 直前に復号したオブジェクトを参照する
    pub fn object(&self) -> &Object {
        &self.object
    }

    /// 直前に復号したオブジェクトの所有権を取り出す（表・ブロック定義・用紙図形などの低頻度経路用）
    pub fn take_object(&mut self) -> Object {
        core::mem::replace(
            &mut self.object,
            Object {
                kind: Vec::new(),
                section: Section::Other(Vec::new()),
                values: Vec::new(),
                origin: Origin::New,
            },
        )
    }

    /// 次のレコード復号へ向けて、`Object` と一時列のバッファーを再利用プールへ回収して初期化する
    pub(super) fn recycle_for_next(&mut self) {
        recycle_value_buffers(&mut self.object.values, &mut self.text_pool);
        recycle_value_buffers(&mut self.values, &mut self.text_pool);
        recycle_value_buffers(&mut self.extra, &mut self.text_pool);
        self.object.kind.clear();
        if self.object.kind.capacity() > MAX_RETAINED_BYTES {
            self.object.kind.shrink_to(MAX_RETAINED_BYTES);
        }
        self.reactors.clear();
        if self.reactors.capacity() > MAX_RETAINED_ITEMS {
            self.reactors.shrink_to(MAX_RETAINED_ITEMS);
        }
        self.records.clear();
        if self.records.capacity() > MAX_RETAINED_ITEMS {
            self.records.shrink_to(MAX_RETAINED_ITEMS);
        }
        self.xdata.clear();
        if self.xdata.capacity() > MAX_RETAINED_ITEMS {
            self.xdata.shrink_to(MAX_RETAINED_ITEMS);
        }
        self.points_xy.clear();
        if self.points_xy.capacity() > MAX_RETAINED_ITEMS {
            self.points_xy.shrink_to(MAX_RETAINED_ITEMS);
        }
        self.bulges.clear();
        if self.bulges.capacity() > MAX_RETAINED_ITEMS {
            self.bulges.shrink_to(MAX_RETAINED_ITEMS);
        }
        self.widths.clear();
        if self.widths.capacity() > MAX_RETAINED_ITEMS {
            self.widths.shrink_to(MAX_RETAINED_ITEMS);
        }
        self.utf16_buf.clear();
        if self.utf16_buf.capacity() > MAX_RETAINED_BYTES {
            self.utf16_buf.shrink_to(MAX_RETAINED_BYTES);
        }
        self.text_buf.clear();
        if self.text_buf.capacity() > MAX_RETAINED_BYTES {
            self.text_buf.shrink_to(MAX_RETAINED_BYTES);
        }
    }

    /// 再利用プールから `Vec<u8>` を取り出して `src` を写す
    pub(super) fn clone_bytes(&mut self, src: &[u8]) -> Vec<u8> {
        take_pooled_bytes(&mut self.text_pool, src)
    }
}

fn recycle_value_buffers(values: &mut Vec<Value>, pool: &mut Vec<Vec<u8>>) {
    for value in values.drain(..) {
        match value.data {
            Data::Text(mut buf) | Data::Binary(mut buf)
                if pool.len() < MAX_TEXT_POOL
                    && buf.capacity() > 0
                    && buf.capacity() <= MAX_RETAINED_BYTES =>
            {
                buf.clear();
                pool.push(buf);
            }
            _ => {}
        }
    }
    if values.capacity() > MAX_RETAINED_ITEMS {
        values.shrink_to(MAX_RETAINED_ITEMS);
    }
}

fn take_pooled_bytes(pool: &mut Vec<Vec<u8>>, src: &[u8]) -> Vec<u8> {
    let mut buf = pool.pop().unwrap_or_else(|| Vec::with_capacity(src.len()));
    buf.clear();
    buf.extend_from_slice(src);
    buf
}

fn caret_into(text: &[u8], out: &mut Vec<u8>) {
    out.clear();
    out.reserve(text.len());
    for &byte in text {
        match byte {
            0..0x20 => out.extend([b'^', byte + 0x40]),
            b'^' => out.extend(*b"^ "),
            _ => out.push(byte),
        }
    }
}

pub(super) fn pooled_text_value(pool: &mut Vec<Vec<u8>>, code: i16, text: &[u8]) -> Value {
    let mut buf = pool.pop().unwrap_or_else(|| Vec::with_capacity(text.len()));
    caret_into(text, &mut buf);
    Value {
        code,
        data: Data::Text(buf),
    }
}

/// `DwgDecodeScratch` に読んだフィールドのメタ情報
pub(super) struct FieldsMeta {
    pub(super) owner: Option<u64>,
    xdic: Option<u64>,
    layer: Option<u64>,
    book: Option<u64>,
}

/// オブジェクトから読んだフィールド
pub(super) struct Fields {
    /// 所有者（330）
    pub(super) owner: Option<u64>,
    /// リアクター（`{ACAD_REACTORS` の組の 330）。ハンドルのストリームの順（ODS 5.4.1 の 20.1・20.4.2）
    reactors: Vec<u64>,
    /// 図形の拡張辞書（`{ACAD_XDICTIONARY` の組の 360）
    xdic: Option<u64>,
    /// 図形の画層のハンドル
    layer: Option<u64>,
    /// 所有者と画層より後の値
    pub(super) values: Vec<Value>,
    /// 値の後に、名前に直して置く表のレコード
    records: Vec<RecordRef>,
    /// 登録アプリケーションのハンドルごとの拡張データ。読めなければ `None`
    xdata: Vec<(u64, Option<Vec<Xdata>>)>,
    /// 図形の色が指す DBCOLOR のハンドル
    book: Option<u64>,
}

/// 拡張データの値。画層は名前に直して 1003 に置く
#[derive(Debug)]
enum Xdata {
    Value(Value),
    Layer(u64),
}

/// 表のレコードを指すハンドル。`code` の値として、`record` の型のレコードの名前を置く
#[derive(Debug)]
struct RecordRef {
    code: i16,
    record: u16,
    handle: u64,
}

/// BLOCK_RECORD から読み、DXF と同じく BLOCK に置くフィールド
pub(super) const BLOCK_FIELDS: &[i16] = &[70, 10, 20, 30, 1, 4];

/// 名前（2）を持つ表のレコードの型か
pub(super) fn is_table_record(type_code: u16) -> bool {
    matches!(
        type_code,
        BLOCK_RECORD | LAYER | STYLE | LTYPE | VIEW | UCS | VPORT | APPID | DIMSTYLE | VP_ENT_HDR
    )
}

impl Fields {
    /// ハンドル（5）より後の値と、拡張データ（1001 から）を並べる。画層などは名前に直し、見つからなければ
    /// 診断を返す
    pub(super) fn place(
        self,
        names: &BTreeMap<u64, (u16, Vec<u8>)>,
        books: &BTreeMap<u64, Vec<Value>>,
        entry: &Entry,
        cx: &mut Cx,
        at: &Ref,
    ) -> (Vec<Value>, Vec<Value>) {
        match self.place_in(names, books, entry, cx, at, &mut unmetered_copy) {
            Ok(values) => values,
            Err(never) => match never {},
        }
    }

    /// 表から値をコピーする直前に検査する。配置と診断の順序は従来経路と共有する。
    pub(super) fn place_in<E>(
        self,
        names: &BTreeMap<u64, (u16, Vec<u8>)>,
        books: &BTreeMap<u64, Vec<Value>>,
        entry: &Entry,
        cx: &mut Cx,
        at: &Ref,
        before_copy: &mut impl FnMut(u64, u64, &mut Cx) -> Result<(), E>,
    ) -> Result<(Vec<Value>, Vec<Value>), E> {
        let mut values = Vec::new();
        // 拡張辞書は、DXF と同じく所有者の前に組で置く
        if let Some(xdic) = self.xdic {
            values.push(text_value(102, b"{ACAD_XDICTIONARY"));
            values.push(Value {
                code: 360,
                data: Data::Handle(xdic),
            });
            values.push(text_value(102, b"}"));
        }
        // リアクターは、DXF と同じく拡張辞書の組の後、所有者の前に組で置く（AutoCAD の書いた公開サンプルの
        // DXF は、両方を持つときこの順）
        if !self.reactors.is_empty() {
            before_copy(self.reactors.len() as u64 + 2, 0, cx)?;
            values.push(text_value(102, b"{ACAD_REACTORS"));
            for reactor in self.reactors {
                values.push(Value {
                    code: 330,
                    data: Data::Handle(reactor),
                });
            }
            values.push(text_value(102, b"}"));
        }
        if let Some(owner) = self.owner {
            values.push(Value {
                code: 330,
                data: Data::Handle(owner),
            });
        }
        if let Some(layer) = self.layer {
            match names.get(&layer).filter(|(record, _)| *record == LAYER) {
                Some((_, name)) => {
                    before_copy(1, name.len() as u64, cx)?;
                    values.push(Value {
                        code: 8,
                        data: Data::Text(name.clone()),
                    });
                }
                None => cx.report(
                    Diagnostic::new(codes::DWG_LAYER_MISSING)
                        .with("type", i64::from(entry.type_code))
                        .at(at.clone())
                        .cite(COMMON_ENTITY_HANDLES),
                ),
            }
        }
        let mut own = self.values;
        // 色見本帳の色は、DXF と同じく DBCOLOR の RGB の値（420）と名前（430）を色の番号の後に置く
        if let Some(book) = self.book.and_then(|handle| books.get(&handle)) {
            check_values_copy(book, cx, before_copy)?;
            let at = own.iter().position(|v| v.code == 62).map_or(0, |at| at + 1);
            own.splice(at..at, book.iter().cloned());
        }
        values.extend(own);
        for r in self.records {
            match names
                .get(&r.handle)
                .filter(|(record, _)| *record == r.record)
            {
                // 線種が ByLayer、文字スタイルが Standard の既定の値なら、DXF と同じく置かない
                Some((_, name))
                    if (r.code == 6 && name.eq_ignore_ascii_case(b"ByLayer"))
                        || (r.code == 7 && name.eq_ignore_ascii_case(b"Standard")) => {}
                Some((_, name)) => {
                    before_copy(1, name.len() as u64, cx)?;
                    values.push(Value {
                        code: r.code,
                        data: Data::Text(name.clone()),
                    });
                }
                None => cx.report(
                    Diagnostic::new(codes::DWG_RECORD_MISSING)
                        .with("type", i64::from(entry.type_code))
                        .with("code", i64::from(r.code))
                        .at(at.clone())
                        .cite(COMMON_ENTITY_HANDLES),
                ),
            }
        }
        // 拡張データ。登録アプリケーションの名前（1001）か画層の名前（1003）がなければ、そのアプリケーションの
        // ものを置かない
        let mut xdata = Vec::new();
        for (app, items) in self.xdata {
            let Some(items) = items else {
                cx.report(
                    Diagnostic::new(codes::DWG_XDATA_INVALID)
                        .with("type", i64::from(entry.type_code))
                        .at(at.clone())
                        .cite(EXTENDED_DATA),
                );
                continue;
            };
            let mut name = |handle: u64, record: u16| {
                let Some((_, name)) = names.get(&handle).filter(|(found, _)| *found == record)
                else {
                    return Ok(None);
                };
                before_copy(1, name.len() as u64, cx)?;
                Ok(Some(name.clone()))
            };
            let mut group = Vec::with_capacity(items.len() + 1);
            let mut missing = None;
            match name(app, APPID)? {
                Some(name) => group.push(Value {
                    code: 1001,
                    data: Data::Text(name),
                }),
                None => missing = Some(1001),
            }
            for item in items {
                match item {
                    Xdata::Value(value) => group.push(value),
                    Xdata::Layer(handle) => match name(handle, LAYER)? {
                        Some(name) => group.push(Value {
                            code: 1003,
                            data: Data::Text(name),
                        }),
                        None => missing = missing.or(Some(1003)),
                    },
                }
            }
            match missing {
                None => xdata.extend(group),
                Some(code) => cx.report(
                    Diagnostic::new(codes::DWG_RECORD_MISSING)
                        .with("type", i64::from(entry.type_code))
                        .with("code", i64::from(code))
                        .at(at.clone())
                        .cite(EXTENDED_DATA),
                ),
            }
        }
        Ok((values, xdata))
    }
}

/// `scratch` に読んだフィールドを `scratch.object.values` と `scratch.extra` へ直接配置する。
/// 配置順・診断・`before_copy` の呼び出し順序は [`Fields::place_in`] と完全に一致させる。
#[allow(clippy::too_many_arguments)]
pub(super) fn place_from_scratch<E>(
    meta: FieldsMeta,
    scratch: &mut DwgDecodeScratch,
    names: &BTreeMap<u64, (u16, Vec<u8>)>,
    books: &BTreeMap<u64, Vec<Value>>,
    entry: &Entry,
    cx: &mut Cx,
    at: &Ref,
    before_copy: &mut impl FnMut(u64, u64, &mut Cx) -> Result<(), E>,
) -> Result<(), E> {
    if let Some(xdic) = meta.xdic {
        scratch.object.values.push(pooled_text_value(
            &mut scratch.text_pool,
            102,
            b"{ACAD_XDICTIONARY",
        ));
        scratch.object.values.push(Value {
            code: 360,
            data: Data::Handle(xdic),
        });
        scratch
            .object
            .values
            .push(pooled_text_value(&mut scratch.text_pool, 102, b"}"));
    }
    if !scratch.reactors.is_empty() {
        before_copy(scratch.reactors.len() as u64 + 2, 0, cx)?;
        scratch.object.values.push(pooled_text_value(
            &mut scratch.text_pool,
            102,
            b"{ACAD_REACTORS",
        ));
        for reactor in scratch.reactors.drain(..) {
            scratch.object.values.push(Value {
                code: 330,
                data: Data::Handle(reactor),
            });
        }
        scratch
            .object
            .values
            .push(pooled_text_value(&mut scratch.text_pool, 102, b"}"));
    }
    if let Some(owner) = meta.owner {
        scratch.object.values.push(Value {
            code: 330,
            data: Data::Handle(owner),
        });
    }
    if let Some(layer) = meta.layer {
        match names.get(&layer).filter(|(record, _)| *record == LAYER) {
            Some((_, name)) => {
                before_copy(1, name.len() as u64, cx)?;
                let buf = take_pooled_bytes(&mut scratch.text_pool, name);
                scratch.object.values.push(Value {
                    code: 8,
                    data: Data::Text(buf),
                });
            }
            None => cx.report(
                Diagnostic::new(codes::DWG_LAYER_MISSING)
                    .with("type", i64::from(entry.type_code))
                    .at(at.clone())
                    .cite(COMMON_ENTITY_HANDLES),
            ),
        }
    }
    if let Some(book) = meta.book.and_then(|handle| books.get(&handle)) {
        check_values_copy(book, cx, before_copy)?;
        let pos = scratch
            .values
            .iter()
            .position(|v| v.code == 62)
            .map_or(0, |pos| pos + 1);
        scratch.values.splice(pos..pos, book.iter().cloned());
    }
    scratch.object.values.append(&mut scratch.values);
    for r in scratch.records.drain(..) {
        match names
            .get(&r.handle)
            .filter(|(record, _)| *record == r.record)
        {
            Some((_, name))
                if (r.code == 6 && name.eq_ignore_ascii_case(b"ByLayer"))
                    || (r.code == 7 && name.eq_ignore_ascii_case(b"Standard")) => {}
            Some((_, name)) => {
                before_copy(1, name.len() as u64, cx)?;
                let buf = take_pooled_bytes(&mut scratch.text_pool, name);
                scratch.object.values.push(Value {
                    code: r.code,
                    data: Data::Text(buf),
                });
            }
            None => cx.report(
                Diagnostic::new(codes::DWG_RECORD_MISSING)
                    .with("type", i64::from(entry.type_code))
                    .with("code", i64::from(r.code))
                    .at(at.clone())
                    .cite(COMMON_ENTITY_HANDLES),
            ),
        }
    }
    if !scratch.xdata.is_empty() {
        for (app, items) in scratch.xdata.drain(..) {
            let Some(items) = items else {
                cx.report(
                    Diagnostic::new(codes::DWG_XDATA_INVALID)
                        .with("type", i64::from(entry.type_code))
                        .at(at.clone())
                        .cite(EXTENDED_DATA),
                );
                continue;
            };
            let mut group = Vec::with_capacity(items.len() + 1);
            let mut missing = None;
            match names.get(&app).filter(|(found, _)| *found == APPID) {
                Some((_, name)) => {
                    before_copy(1, name.len() as u64, cx)?;
                    group.push(Value {
                        code: 1001,
                        data: Data::Text(take_pooled_bytes(&mut scratch.text_pool, name)),
                    });
                }
                None => missing = Some(1001),
            }
            for item in items {
                match item {
                    Xdata::Value(value) => group.push(value),
                    Xdata::Layer(handle) => match names
                        .get(&handle)
                        .filter(|(found, _)| *found == LAYER)
                    {
                        Some((_, name)) => {
                            before_copy(1, name.len() as u64, cx)?;
                            group.push(Value {
                                code: 1003,
                                data: Data::Text(take_pooled_bytes(&mut scratch.text_pool, name)),
                            });
                        }
                        None => missing = missing.or(Some(1003)),
                    },
                }
            }
            match missing {
                None => scratch.extra.extend(group),
                Some(code) => cx.report(
                    Diagnostic::new(codes::DWG_RECORD_MISSING)
                        .with("type", i64::from(entry.type_code))
                        .with("code", i64::from(code))
                        .at(at.clone())
                        .cite(EXTENDED_DATA),
                ),
            }
        }
    }
    Ok(())
}

pub(super) fn unmetered_copy(_: u64, _: u64, _: &mut Cx) -> Result<(), core::convert::Infallible> {
    Ok(())
}

/// コピーする値の数と可変長部分を、確保容量によらない共通の単位で数える。
pub(super) fn check_copy(rows: u64, payload: u64, cx: &mut Cx) -> Result<(), Error> {
    cx.check(Kind::Work, rows.saturating_add(payload))
        .map_err(|stop| super::stopped(cx, stop))?;
    cx.check(
        Kind::DecodedBytes,
        rows.saturating_mul(64).saturating_add(payload),
    )
    .map_err(|stop| super::stopped(cx, stop))
}

pub(super) fn check_values_copy<E>(
    values: &[Value],
    cx: &mut Cx,
    before_copy: &mut impl FnMut(u64, u64, &mut Cx) -> Result<(), E>,
) -> Result<(), E> {
    before_copy(values.len() as u64, 0, cx)?;
    for value in values {
        if let Data::Text(bytes) | Data::Binary(bytes) = &value.data {
            before_copy(0, bytes.len() as u64, cx)?;
        }
    }
    Ok(())
}

/// 図形の共通のフィールドのうち、型ごとのフィールドとハンドルの並びを読むのに要るもの
struct Common {
    /// プロキシ画像の開始ビットとバイト数（ODS 5.4.1 の 21 共通の図形）。
    picture: Option<(usize, usize)>,
    /// 所有者の決まり方。0 は所有者のハンドルを持ち、1 は用紙空間、2 はモデル空間の図形
    entmode: u8,
    /// リアクターの数
    reactors: u32,
    /// 拡張辞書のハンドルを持つか
    xdic: bool,
    /// 前後の図形のハンドルを持たないか
    no_links: bool,
    /// 色を DBCOLOR のハンドルで指すか（R2004 から）
    color_handle: bool,
    /// 色（ENC）の始まりのビットの位置
    color_at: usize,
    /// 印刷スタイルの後のハンドルの数。材質（R2007 から、フラグが 3 のとき）と、表示スタイル
    /// （R2010 から、3 つの B のそれぞれが立つとき）
    styles: usize,
    /// 線種のフラグ。0 は ByLayer、1 は ByBlock、2 は Continuous、3 はハンドルで指す
    ltype_flags: u8,
    /// 印刷スタイルのハンドルを持つか（印刷スタイルのフラグが 3）
    plotstyle_handle: bool,
    values: Vec<Value>,
}

/// `scratch` の作業領域を再利用しながらオブジェクトのデータを読む。読めなければ `None`。
/// ホット経路の平面・基本図形ではレコードごとの一時 `Vec` 確保を行わない。
pub(super) fn read_into_scratch(
    data: &[u8],
    release: Release,
    entry: &Entry,
    kind: &[u8],
    entity: bool,
    header: Option<Header>,
    scratch: &mut DwgDecodeScratch,
) -> Option<FieldsMeta> {
    if !entity {
        let fields = read(data, release, entry, kind, false, header)?;
        scratch.values.clear();
        scratch.values.extend(fields.values);
        scratch.reactors.clear();
        scratch.reactors.extend(fields.reactors);
        scratch.records.clear();
        scratch.records.extend(fields.records);
        scratch.xdata.clear();
        scratch.xdata.extend(fields.xdata);
        return Some(FieldsMeta {
            owner: fields.owner,
            xdic: fields.xdic,
            layer: fields.layer,
            book: fields.book,
        });
    }

    let mut bits = Bits::with_release(data, release);
    let handles_at = match entry.handles {
        Some(at) => {
            bits.bot()?;
            bits.split_strings(at)?;
            at
        }
        None => {
            bits.bs()?;
            let at = usize::try_from(bits.rl()?).ok()?;
            if release == Release::R2007 {
                bits.split_strings(at)?;
            }
            at
        }
    };
    bits.handle()?;
    scratch.xdata.clear();
    loop {
        let size = usize::try_from(bits.bs()?).ok()?;
        if size == 0 {
            break;
        }
        let app = bits.handle()?.value;
        scratch.text_buf.clear();
        for _ in 0..size {
            scratch.text_buf.push(bits.rc()?);
        }
        let parsed = xdata(&scratch.text_buf, release);
        scratch.xdata.push((app, parsed));
    }

    scratch.values.clear();
    let common = entity_data_into(&mut bits, &mut scratch.values)?;
    let mut frozen = 0;
    let mut slots = 0;
    let mut hatch_sources = Vec::new();
    if bits.pos() <= handles_at {
        match entry.type_code {
            TEXT => text_into(
                &mut bits,
                &mut scratch.utf16_buf,
                &mut scratch.text_buf,
                &mut scratch.text_pool,
                &mut scratch.values,
            )?,
            ATTRIB | ATTDEF => attribute_into(
                &mut bits,
                entry.type_code == ATTDEF,
                &mut scratch.utf16_buf,
                &mut scratch.text_buf,
                &mut scratch.text_pool,
                &mut scratch.values,
            )?,
            TOLERANCE => scratch.values.extend(tolerance(&mut bits)?),
            LEADER => scratch.values.extend(leader(&mut bits)?),
            MLINE => scratch.values.extend(mline(&mut bits)?),
            VIEWPORT => scratch.values.extend(viewport(&mut bits, &mut frozen)?),
            INSERT => insert_into(&mut bits, false, &mut None, &mut scratch.values)?,
            MINSERT => insert_into(&mut bits, true, &mut None, &mut scratch.values)?,
            MTEXT => {
                scratch.values.extend(mtext(&mut bits)?);
                if bits.release() >= Release::R2018 {
                    scratch.values.extend(mtext_embedded(&mut bits, false)?);
                }
            }
            LINE => line_into(&mut bits, &mut scratch.values)?,
            ARC => arc_into(&mut bits, &mut scratch.values)?,
            CIRCLE => circle_into(&mut bits, &mut scratch.values)?,
            POINT => point_into(&mut bits, &mut scratch.values)?,
            SOLID | TRACE => solid_into(&mut bits, &mut scratch.values)?,
            FACE3D => face3d_into(&mut bits, &mut scratch.values)?,
            SHAPE => scratch.values.extend(shape(&mut bits)?),
            ELLIPSE => ellipse_into(&mut bits, &mut scratch.values)?,
            RAY | XLINE => ray_into(&mut bits, &mut scratch.values)?,
            LWPOLYLINE => lwpolyline_into(
                &mut bits,
                &mut scratch.points_xy,
                &mut scratch.bulges,
                &mut scratch.widths,
                &mut scratch.values,
            )?,
            SPLINE => scratch.values.extend(spline(&mut bits)?),
            VERTEX_2D => scratch.values.extend(vertex2d(&mut bits)?),
            VERTEX_3D | VERTEX_MESH | VERTEX_PFACE => scratch.values.extend(vertex3d(&mut bits)?),
            VERTEX_PFACE_FACE => scratch.values.extend(face_record(&mut bits)?),
            POLYLINE_2D => scratch.values.extend(polyline2d(&mut bits)?),
            POLYLINE_3D => scratch.values.extend(polyline3d(&mut bits)?),
            POLYLINE_PFACE => scratch.values.extend(polyface(&mut bits)?),
            POLYLINE_MESH => scratch.values.extend(mesh(&mut bits)?),
            DIMENSION_ORDINATE..=DIMENSION_DIAMETER => scratch
                .values
                .extend(dimension(&mut bits, entry.type_code)?),
            _ if kind == b"ARC_DIMENSION" => {
                scratch.values.extend(dimension(&mut bits, ARC_DIMENSION)?)
            }
            _ if kind == b"HATCH" => {
                let base = scratch.values.len();
                let own = hatch(&mut bits, &mut hatch_sources)?;
                for pos in &mut hatch_sources {
                    *pos += base;
                }
                scratch.values.extend(own);
            }
            _ if kind == b"IMAGE" => scratch.values.extend(image(&mut bits, release)?),
            _ if kind == b"MULTILEADER" => scratch
                .values
                .extend(multileader(&mut bits, release, &mut slots, None)?),
            _ if kind == b"ACAD_TABLE" && release < Release::R2010 => scratch
                .values
                .extend(table(&mut bits, release, &mut slots)?),
            _ if kind == b"ACAD_TABLE" => scratch
                .values
                .extend(table_content(&mut bits, release, &mut slots)?),
            _ => {}
        }
    }
    bits.seek(handles_at);
    let owner = match common.entmode {
        0 => Some(bits.handle()?.resolve(entry.handle)?),
        1 => header.map(|h| h.paper),
        2 => header.map(|h| h.model),
        _ => None,
    };
    scratch.reactors.clear();
    for _ in 0..common.reactors {
        scratch.reactors.push(bits.handle()?.resolve(entry.handle)?);
    }
    let xdic = if common.xdic {
        Some(bits.handle()?.resolve(entry.handle)?).filter(|handle| *handle != 0)
    } else {
        None
    };
    if !common.no_links {
        bits.handle()?;
        bits.handle()?;
    }
    let book = if common.color_handle {
        Some(bits.handle()?.resolve(entry.handle)?)
    } else {
        None
    };
    let layer = bits.handle()?.resolve(entry.handle)?;
    scratch.records.clear();
    if common.entmode == 1 {
        scratch.values.push(int(67, 1));
    }
    match common.ltype_flags {
        1 => scratch
            .values
            .push(pooled_text_value(&mut scratch.text_pool, 6, b"ByBlock")),
        2 => scratch
            .values
            .push(pooled_text_value(&mut scratch.text_pool, 6, b"Continuous")),
        3 => scratch.records.push(RecordRef {
            code: 6,
            record: LTYPE,
            handle: bits.handle()?.resolve(entry.handle)?,
        }),
        _ => {}
    }
    if common.plotstyle_handle {
        bits.handle()?;
    }
    for _ in 0..common.styles {
        bits.handle()?;
    }
    if slots > 0 {
        let mut read_handles = Vec::with_capacity(usize::try_from(slots).ok()?.min(data.len()));
        for _ in 0..slots {
            read_handles.push(bits.handle()?.resolve(entry.handle)?);
        }
        for value in &mut scratch.values {
            if let Data::Handle(handle) = &mut value.data
                && let Some(slot) = handle.checked_sub(SLOT)
            {
                *handle = *read_handles.get(usize::try_from(slot).ok()?)?;
            }
        }
        if kind == b"ACAD_TABLE" {
            if scratch
                .values
                .iter()
                .any(|v| v.code == 344 && v.data != Data::Handle(0))
            {
                return None;
            }
            let mut kept = Vec::with_capacity(scratch.values.len());
            for value in scratch.values.drain(..) {
                match (value.code, &value.data) {
                    (2, Data::Handle(handle)) => scratch.records.push(RecordRef {
                        code: 2,
                        record: BLOCK_RECORD,
                        handle: *handle,
                    }),
                    (7, Data::Handle(handle)) => scratch.records.push(RecordRef {
                        code: 7,
                        record: STYLE,
                        handle: *handle,
                    }),
                    _ => kept.push(value),
                }
            }
            scratch.values = kept;
        }
        scratch
            .values
            .retain(|v| !matches!(v.data, Data::Handle(0)));
    }
    if kind == b"IMAGE" {
        for (code, before) in [(340, 70), (360, 71)] {
            let handle = Value {
                code,
                data: Data::Handle(bits.handle()?.resolve(entry.handle)?),
            };
            let pos = scratch
                .values
                .iter()
                .position(|v| v.code == before)
                .unwrap_or(scratch.values.len());
            scratch.values.insert(pos, handle);
        }
    }
    if kind == b"HATCH" {
        let drained = core::mem::take(&mut scratch.values);
        scratch.values = place_hatch_sources(drained, &hatch_sources, &mut bits, entry.handle)?;
    }
    for _ in 0..frozen {
        scratch.values.push(Value {
            code: 341,
            data: Data::Handle(bits.handle()?.resolve(entry.handle)?),
        });
    }
    let pointed: &[(i16, u16)] = match entry.type_code {
        TEXT | MTEXT | ATTRIB | ATTDEF => &[(7, STYLE)],
        INSERT | MINSERT => &[(2, BLOCK_RECORD)],
        DIMENSION_ORDINATE..=DIMENSION_DIAMETER => &[(3, DIMSTYLE), (2, BLOCK_RECORD)],
        _ if kind == b"ARC_DIMENSION" => &[(3, DIMSTYLE), (2, BLOCK_RECORD)],
        TOLERANCE => &[(3, DIMSTYLE)],
        LEADER => &[(3, DIMSTYLE)],
        _ => &[],
    };
    if matches!(entry.type_code, LEADER | MLINE) {
        let annotation = bits.handle()?.resolve(entry.handle)?;
        if annotation != 0 {
            scratch.values.push(Value {
                code: 340,
                data: Data::Handle(annotation),
            });
        }
        if entry.type_code == MLINE {
            scratch.records.push(RecordRef {
                code: 2,
                record: MLINESTYLE,
                handle: annotation,
            });
        }
    }
    for &(code, record) in pointed {
        let handle = bits.handle()?.resolve(entry.handle)?;
        scratch.records.push(RecordRef {
            code,
            record,
            handle,
        });
    }
    Some(FieldsMeta {
        owner,
        xdic,
        layer: Some(layer),
        book,
    })
}

/// オブジェクトのデータを読む。読めなければ `None`
pub(super) fn read(
    data: &[u8],
    release: Release,
    entry: &Entry,
    kind: &[u8],
    entity: bool,
    header: Option<Header>,
) -> Option<Fields> {
    let mut bits = Bits::with_release(data, release);
    // R2010 からは、型は BOT で、ハンドルのストリームの位置はセクションの大きさで決まる。文字列のストリームは
    // ハンドルのストリームの前にある
    let handles_at = match entry.handles {
        Some(at) => {
            bits.bot()?;
            bits.split_strings(at)?;
            at
        }
        None => {
            bits.bs()?;
            let at = usize::try_from(bits.rl()?).ok()?;
            if release == Release::R2007 {
                bits.split_strings(at)?;
            }
            at
        }
    };
    bits.handle()?;
    let xdata = extended_data(&mut bits)?
        .into_iter()
        .map(|(app, bytes)| (app, xdata(&bytes, release)))
        .collect::<Vec<_>>();
    if entity {
        let common = entity_data(&mut bits)?;
        let mut frozen = 0;
        // データの中で、ハンドルのストリームから読むハンドルの数（MULTILEADER）
        let mut slots = 0;
        let mut hatch_sources = Vec::new();
        let own = if bits.pos() <= handles_at {
            match entry.type_code {
                TEXT => text(&mut bits)?,
                ATTRIB | ATTDEF => attribute(&mut bits, entry.type_code == ATTDEF)?,
                TOLERANCE => tolerance(&mut bits)?,
                LEADER => leader(&mut bits)?,
                MLINE => mline(&mut bits)?,
                VIEWPORT => viewport(&mut bits, &mut frozen)?,
                INSERT => insert(&mut bits, false)?,
                MINSERT => insert(&mut bits, true)?,
                MTEXT => {
                    let mut values = mtext(&mut bits)?;
                    if bits.release() >= Release::R2018 {
                        values.extend(mtext_embedded(&mut bits, false)?);
                    }
                    values
                }
                LINE => line(&mut bits)?,
                ARC => arc(&mut bits)?,
                CIRCLE => circle(&mut bits)?,
                POINT => point(&mut bits)?,
                SOLID | TRACE => solid(&mut bits)?,
                FACE3D => face3d(&mut bits)?,
                SHAPE => shape(&mut bits)?,
                ELLIPSE => ellipse(&mut bits)?,
                RAY | XLINE => ray(&mut bits)?,
                LWPOLYLINE => lwpolyline(&mut bits)?,
                SPLINE => spline(&mut bits)?,
                VERTEX_2D => vertex2d(&mut bits)?,
                VERTEX_3D | VERTEX_MESH | VERTEX_PFACE => vertex3d(&mut bits)?,
                VERTEX_PFACE_FACE => face_record(&mut bits)?,
                POLYLINE_2D => polyline2d(&mut bits)?,
                POLYLINE_3D => polyline3d(&mut bits)?,
                POLYLINE_PFACE => polyface(&mut bits)?,
                POLYLINE_MESH => mesh(&mut bits)?,
                DIMENSION_ORDINATE..=DIMENSION_DIAMETER => dimension(&mut bits, entry.type_code)?,
                // ARC_DIMENSION は型が固定でなく、クラスで決まる
                _ if kind == b"ARC_DIMENSION" => dimension(&mut bits, ARC_DIMENSION)?,
                // HATCH は型が固定でなく、クラスで決まる
                _ if kind == b"HATCH" => hatch(&mut bits, &mut hatch_sources)?,
                _ if kind == b"IMAGE" => image(&mut bits, release)?,
                _ if kind == b"MULTILEADER" => multileader(&mut bits, release, &mut slots, None)?,
                _ if kind == b"ACAD_TABLE" && release < Release::R2010 => {
                    table(&mut bits, release, &mut slots)?
                }
                // R2010 からの ACAD_TABLE は、内容を TABLECONTENT の形で持つ（ODS 5.4.1 の 20.4.96.2）
                _ if kind == b"ACAD_TABLE" => table_content(&mut bits, release, &mut slots)?,
                _ => Vec::new(),
            }
        } else {
            Vec::new()
        };
        // 図形のハンドルの並び: 所有者（entmode が 0 のとき。1・2 のときはヘッダーの変数が指す空間）・リアクター・拡張辞書・前後の図形
        // （nolinks が 0 のとき）・色（R2004 で、ENC の 0x4000 が立つとき）・画層・線種と印刷スタイル（フラグが 3 のとき）・型ごとのハンドル
        bits.seek(handles_at);
        let owner = match common.entmode {
            0 => Some(bits.handle()?.resolve(entry.handle)?),
            1 => header.map(|h| h.paper),
            2 => header.map(|h| h.model),
            _ => None,
        };
        // リアクターは、ハンドルのストリームから読めた数だけ持つ。数は確保の前に信じない
        let mut reactors = Vec::new();
        for _ in 0..common.reactors {
            reactors.push(bits.handle()?.resolve(entry.handle)?);
        }
        let xdic = if common.xdic {
            Some(bits.handle()?.resolve(entry.handle)?).filter(|handle| *handle != 0)
        } else {
            None
        };
        if !common.no_links {
            bits.handle()?;
            bits.handle()?;
        }
        let book = if common.color_handle {
            Some(bits.handle()?.resolve(entry.handle)?)
        } else {
            None
        };
        let layer = bits.handle()?.resolve(entry.handle)?;
        let mut records = Vec::new();
        let base = common.values.len();
        for pos in &mut hatch_sources {
            *pos += base;
        }
        let mut values = common.values;
        values.extend(own);
        // 用紙空間の図形は、DXF と同じく 67 = 1 を置く
        if common.entmode == 1 {
            values.push(int(67, 1));
        }
        match common.ltype_flags {
            1 => values.push(text_value(6, b"ByBlock")),
            2 => values.push(text_value(6, b"Continuous")),
            3 => records.push(RecordRef {
                code: 6,
                record: LTYPE,
                handle: bits.handle()?.resolve(entry.handle)?,
            }),
            _ => {}
        }
        if common.plotstyle_handle {
            bits.handle()?;
        }
        for _ in 0..common.styles {
            bits.handle()?;
        }
        // MULTILEADER は、データの中のハンドルを、データの順にハンドルのストリームから読む。仮の値を読んだ値で
        // 置き換え、0 のハンドルと置かないハンドルは除く
        if slots > 0 {
            let mut read = Vec::with_capacity(usize::try_from(slots).ok()?.min(data.len()));
            for _ in 0..slots {
                read.push(bits.handle()?.resolve(entry.handle)?);
            }
            for value in &mut values {
                if let Data::Handle(handle) = &mut value.data
                    && let Some(slot) = handle.checked_sub(SLOT)
                {
                    *handle = *read.get(usize::try_from(slot).ok()?)?;
                }
            }
            // ACAD_TABLE の文字のセルのフィールド（344）は、0 のときだけ文字を持つ。文字を読んだので、0 でなければ
            // 読めないとする。ブロック（2）と文字スタイル（7）は、名前に直す
            if kind == b"ACAD_TABLE" {
                if values
                    .iter()
                    .any(|v| v.code == 344 && v.data != Data::Handle(0))
                {
                    return None;
                }
                let mut kept = Vec::with_capacity(values.len());
                for value in values {
                    match (value.code, &value.data) {
                        (2, Data::Handle(handle)) => records.push(RecordRef {
                            code: 2,
                            record: BLOCK_RECORD,
                            handle: *handle,
                        }),
                        (7, Data::Handle(handle)) => records.push(RecordRef {
                            code: 7,
                            record: STYLE,
                            handle: *handle,
                        }),
                        _ => kept.push(value),
                    }
                }
                values = kept;
            }
            values.retain(|v| !matches!(v.data, Data::Handle(0)));
        }
        // IMAGE は、画像の定義（340）と、そのリアクター（360）のハンドルを持つ。DXF と同じく、表示のフラグ（70）と
        // 切り抜きの境界の種類（71）の前に置く
        if kind == b"IMAGE" {
            for (code, before) in [(340, 70), (360, 71)] {
                let handle = Value {
                    code,
                    data: Data::Handle(bits.handle()?.resolve(entry.handle)?),
                };
                let at = values
                    .iter()
                    .position(|v| v.code == before)
                    .unwrap_or(values.len());
                values.insert(at, handle);
            }
        }
        // HATCH は、輪ごとの境界の図形の数（97）だけ、境界の図形のハンドル（330）を持つ。数の後に置く
        if kind == b"HATCH" {
            values = place_hatch_sources(values, &hatch_sources, &mut bits, entry.handle)?;
        }
        // VIEWPORT は、型ごとのハンドルの初めに、ビューポートで凍結した画層（341）を持つ
        for _ in 0..frozen {
            values.push(Value {
                code: 341,
                data: Data::Handle(bits.handle()?.resolve(entry.handle)?),
            });
        }
        // 寸法は、寸法スタイル（3）とブロック（2）の順に指す
        let pointed: &[(i16, u16)] = match entry.type_code {
            TEXT | MTEXT | ATTRIB | ATTDEF => &[(7, STYLE)],
            INSERT | MINSERT => &[(2, BLOCK_RECORD)],
            DIMENSION_ORDINATE..=DIMENSION_DIAMETER => &[(3, DIMSTYLE), (2, BLOCK_RECORD)],
            _ if kind == b"ARC_DIMENSION" => &[(3, DIMSTYLE), (2, BLOCK_RECORD)],
            TOLERANCE => &[(3, DIMSTYLE)],
            LEADER => &[(3, DIMSTYLE)],
            _ => &[],
        };
        // LEADER は寸法スタイルの前に注釈のハンドルを、MLINE はマルチラインスタイルのハンドルを持つ（340）
        if matches!(entry.type_code, LEADER | MLINE) {
            let annotation = bits.handle()?.resolve(entry.handle)?;
            if annotation != 0 {
                values.push(Value {
                    code: 340,
                    data: Data::Handle(annotation),
                });
            }
            // MLINE は、スタイルの名前も 2 に置く
            if entry.type_code == MLINE {
                records.push(RecordRef {
                    code: 2,
                    record: MLINESTYLE,
                    handle: annotation,
                });
            }
        }
        for &(code, record) in pointed {
            let handle = bits.handle()?.resolve(entry.handle)?;
            records.push(RecordRef {
                code,
                record,
                handle,
            });
        }
        Some(Fields {
            owner,
            reactors,
            xdic,
            layer: Some(layer),
            values,
            records,
            xdata,
            book,
        })
    } else {
        let reactors = bits.bl()?;
        // R2004 からは、拡張辞書のハンドルがないことを表す B が続く。R2013 からは、さらに
        // DS のデータを持つかの B が続く
        let xdic = release == Release::R2000 || !bits.bit()?;
        if release >= Release::R2013 {
            bits.bit()?;
        }
        let mut entries = Vec::new();
        // 型ごとのハンドルを置くコード。0 のハンドルは置かない。コードが 0 のハンドルは読み飛ばし、
        // 6 のハンドルは線種の名前に直す
        let mut handles = Vec::new();
        let mut records = Vec::new();
        // SORTENTSTABLE の並べ替えのハンドル。データのストリームにあり、図形のハンドルはハンドルのストリームにある
        let sortents = kind == b"SORTENTSTABLE";
        let mut sorts = Vec::new();
        let mut values = if is_table_record(entry.type_code) {
            table_record(&mut bits, entry.type_code, &mut handles)?
        } else if entry.type_code == MLINESTYLE {
            mlinestyle(&mut bits)?
        } else if entry.type_code == DICTIONARY || kind == b"ACDBDICTIONARYWDFLT" {
            // 既定の項目を持つ辞書は、項目の後に既定の項目のハンドル（340）を持つ
            if kind == b"ACDBDICTIONARYWDFLT" {
                handles.push(340);
            }
            dictionary(&mut bits, &mut entries)?
        } else if kind == b"XRECORD" {
            xrecord(&mut bits)?
        } else if kind == b"DBCOLOR" && release < Release::R2004 {
            // R2000 の DXF は、DBCOLOR に色の値を書かない
            Vec::new()
        } else if kind == b"DBCOLOR" {
            // 色（CMC）だけを持つ。DXF と同じく、番号（62）・RGB の値（420）・名前（430）を置く。真の色は、
            // 図形と同じく番号を置かない（DWG の番号は 0 で、DXF は近い番号を書く）
            let (color, name) = bits.cmc_named()?;
            let mut values = Vec::new();
            match color.rgb {
                Some(rgb) => values.push(int(420, i64::from(rgb))),
                None => values.push(int(62, i64::from(color.index))),
            }
            if let Some(name) = name {
                values.push(text_value(430, &name));
            }
            values
        } else if entry.type_code == GROUP {
            group(&mut bits, &mut handles)?
        } else if kind == b"DICTIONARYVAR" {
            vec![
                int(280, i64::from(bits.rc()?)),
                text_value(1, &bits.text()?),
            ]
        } else if kind == b"DIMASSOC" {
            // 並びは推定なので、読めなければ、従来どおり所有者だけを持つ
            let at = bits.pos();
            dimassoc(&mut bits, &mut handles).unwrap_or_else(|| {
                bits.seek(at);
                Vec::new()
            })
        } else if kind == b"SCALE" {
            scale(&mut bits)?
        } else if kind == b"SPATIAL_FILTER" {
            spatial_filter(&mut bits)?
        } else if kind == b"IMAGEDEF" {
            imagedef(&mut bits)?
        } else if kind == b"IMAGEDEF_REACTOR" {
            vec![int(90, i64::from(bits.bl()?))]
        } else if kind == b"LAYOUT" {
            layout(&mut bits, release, &mut handles)?
        } else if kind == b"GEODATA" {
            geodata(&mut bits, &mut handles)?
        } else if kind == b"TABLESTYLE" && release < Release::R2010 {
            // 行ごとの文字スタイル（7）のハンドルは、ハンドルのストリームで仮の値を埋める
            handles.extend([7; 3]);
            tablestyle(&mut bits)?
        } else if kind == b"TABLESTYLE" {
            tablestyle_r2010(&mut bits, &mut handles)?
        } else if sortents {
            for _ in 0..bits.bl()? {
                sorts.push(bits.handle()?.resolve(entry.handle)?);
            }
            Vec::new()
        } else {
            Vec::new()
        };
        // オブジェクトのハンドルの並び: 所有者・リアクター・拡張辞書・型ごとのハンドル
        bits.seek(handles_at);
        let owner = bits.handle()?.resolve(entry.handle)?;
        // 拡張辞書は、図形と同じく DXF の組で置く。0 のハンドルは、ないものとする。型ごとのハンドルを
        // 持たないオブジェクトは、ハンドルのストリームがリアクターと拡張辞書を持たないことがあるので、読めなければ
        // 拡張辞書を持たないとする
        // リアクターも同じく、読めなければ持たないとする
        let mut reactor_handles = Vec::new();
        let xdic = (|| {
            for _ in 0..reactors {
                reactor_handles.push(bits.handle().and_then(|h| h.resolve(entry.handle)));
                reactor_handles.last()?.as_ref()?;
            }
            if !xdic {
                return None;
            }
            bits.handle()?.resolve(entry.handle)
        })()
        .filter(|handle| *handle != 0);
        let reactors = reactor_handles
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .filter(|read| usize::try_from(reactors).ok() == Some(read.len()))
            .unwrap_or_default();
        if !entries.is_empty() || !handles.is_empty() || sortents {
            // SORTENTSTABLE は、ブロックのレコード（330）と、図形（331）と並べ替えのハンドル（5）の組を持つ
            if sortents {
                values.push(Value {
                    code: 330,
                    data: Data::Handle(bits.handle()?.resolve(entry.handle)?),
                });
                for sort in sorts {
                    values.push(Value {
                        code: 331,
                        data: Data::Handle(bits.handle()?.resolve(entry.handle)?),
                    });
                    values.push(Value {
                        code: 5,
                        data: Data::Handle(sort),
                    });
                }
            }
            // 辞書の項目は、名前（3）と指すオブジェクトの組。所有するなら 360、しないなら 350
            let code = if values.iter().any(|v| v.code == 280) {
                360
            } else {
                350
            };
            for name in entries {
                let item = bits.handle()?.resolve(entry.handle)?;
                values.push(text_value(3, &name));
                values.push(Value {
                    code,
                    data: Data::Handle(item),
                });
            }
            for (index, code) in handles.into_iter().enumerate() {
                let handle = bits.handle()?.resolve(entry.handle)?;
                let numbered = SLOT + index as u64;
                let slot_pos = values
                    .iter()
                    .position(|value| value.code == code && value.data == Data::Handle(numbered))
                    .or_else(|| {
                        values.iter().position(|value| {
                            value.code == code && value.data == Data::Handle(SLOT)
                        })
                    });
                let slot = slot_pos.and_then(|pos| values.get_mut(pos));
                match (code, slot) {
                    (0, _) => {}
                    // TABLESTYLE の行の 7 と LTYPE の要素の 340 は、0 でも区切りとして残す
                    (_, Some(slot)) => slot.data = Data::Handle(handle),
                    (6, None) if handle != 0 => records.push(RecordRef {
                        code,
                        record: LTYPE,
                        handle,
                    }),
                    (_, None) if handle != 0 => values.push(Value {
                        code,
                        data: Data::Handle(handle),
                    }),
                    _ => {}
                }
            }
        }
        Some(Fields {
            owner: Some(owner),
            reactors,
            xdic,
            layer: None,
            values,
            records,
            xdata,
            book: None,
        })
    }
}

/// 拡張データ（EED）を、登録アプリケーションのハンドルとデータのバイト列の組で読む（ODS 5.4.1 の 28）
fn extended_data(bits: &mut Bits) -> Option<Vec<(u64, Vec<u8>)>> {
    let mut found = Vec::new();
    loop {
        let size = usize::try_from(bits.bs()?).ok()?;
        if size == 0 {
            return Some(found);
        }
        let app = bits.handle()?.value;
        let bytes = (0..size).map(|_| bits.rc()).collect::<Option<Vec<_>>>()?;
        found.push((app, bytes));
    }
}

/// 拡張データのバイト列の値（ODS 5.4.1 の 28）。DXF と同じく、1 バイトの種類に 1000 を足したグループ・コードで
/// 置く。文字列は、R2007 から（読めるバージョンでは R2010 から）は RS の長さと UTF-16LE、それより前は RC の長さと RS のコード・ページと
/// バイト列。画層と図形のハンドルは 8 バイト。知らない種類か、バイト列が足りなければ `None`
fn xdata(bytes: &[u8], release: Release) -> Option<Vec<Xdata>> {
    let mut rest = bytes;
    let mut take = |n: usize| -> Option<&[u8]> {
        let (head, tail) = rest.split_at_checked(n)?;
        rest = tail;
        Some(head)
    };
    let mut items = Vec::new();
    loop {
        let Some(&[kind]) = take(1) else {
            return Some(items);
        };
        let code = 1000 + i16::from(kind);
        let value = |data| Xdata::Value(Value { code, data });
        // ハンドルは上位のバイトから並ぶ（サンプルの DWG と DXF で確かめた）
        let handle = |bytes: &[u8]| {
            bytes
                .iter()
                .fold(0u64, |sum, byte| sum << 8 | u64::from(*byte))
        };
        match kind {
            0 if release >= Release::R2007 => {
                let len = usize::from(u16::from_le_bytes(take(2)?.try_into().ok()?));
                let mut units: Vec<u16> = take(len * 2)?
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|unit| u16::from_le_bytes(*unit))
                    .collect();
                if units.last() == Some(&0) {
                    units.pop();
                }
                items.push(Xdata::Value(text_value(
                    code,
                    String::from_utf16_lossy(&units).as_bytes(),
                )));
            }
            0 => {
                let len = usize::from(*take(1)?.first()?);
                take(2)?;
                let mut raw = take(len)?.to_vec();
                if raw.last() == Some(&0) {
                    raw.pop();
                }
                items.push(Xdata::Value(text_value(code, &raw)));
            }
            2 => items.push(value(Data::Text(match take(1)? {
                [0] => b"{".to_vec(),
                [1] => b"}".to_vec(),
                _ => return None,
            }))),
            3 => items.push(Xdata::Layer(handle(take(8)?))),
            4 => {
                let len = usize::from(*take(1)?.first()?);
                items.push(value(Data::Binary(take(len)?.to_vec())));
            }
            5 => items.push(value(Data::Handle(handle(take(8)?)))),
            10..=13 => {
                for axis in 0..3 {
                    let real = f64::from_le_bytes(take(8)?.try_into().ok()?);
                    items.push(Xdata::Value(Value {
                        code: code + axis * 10,
                        data: Data::Real(real),
                    }));
                }
            }
            40..=42 => items.push(value(Data::Real(f64::from_le_bytes(
                take(8)?.try_into().ok()?,
            )))),
            70 => items.push(value(Data::Int(i64::from(i16::from_le_bytes(
                take(2)?.try_into().ok()?,
            ))))),
            71 => items.push(value(Data::Int(i64::from(i32::from_le_bytes(
                take(4)?.try_into().ok()?,
            ))))),
            _ => return None,
        }
    }
}

struct CommonMeta {
    picture: Option<(usize, usize)>,
    entmode: u8,
    reactors: u32,
    xdic: bool,
    no_links: bool,
    color_handle: bool,
    color_at: usize,
    styles: usize,
    ltype_flags: u8,
    plotstyle_handle: bool,
}

/// 図形の共通のフィールド（ODS 5.4.1 の 20.4.1）。既定の値でない色（62）・線種の尺度（48）・
/// 非表示（60）・透過性（440）を値にする。R2004 からは、リアクターの数の後に拡張辞書がないことを表す B があり、
/// 前後の図形のハンドルはない
fn entity_data(bits: &mut Bits) -> Option<Common> {
    let mut values = Vec::new();
    let meta = entity_data_into(bits, &mut values)?;
    Some(Common {
        picture: meta.picture,
        entmode: meta.entmode,
        reactors: meta.reactors,
        xdic: meta.xdic,
        no_links: meta.no_links,
        color_handle: meta.color_handle,
        color_at: meta.color_at,
        styles: meta.styles,
        ltype_flags: meta.ltype_flags,
        plotstyle_handle: meta.plotstyle_handle,
        values,
    })
}

fn entity_data_into(bits: &mut Bits, values: &mut Vec<Value>) -> Option<CommonMeta> {
    // 図形の絵の大きさは、R2010 からは BLL
    let picture = if bits.bit()? {
        let size = if bits.release() >= Release::R2010 {
            bits.bll()?
        } else {
            u64::try_from(bits.rl()?).ok()?
        };
        let size = usize::try_from(size).ok()?;
        let start = bits.pos();
        bits.skip_bytes(size)?;
        Some((start, size))
    } else {
        None
    };
    let entmode = bits.bb()?;
    let reactors = u32::try_from(bits.bl()?).ok()?;
    let release = bits.release();
    let r2004 = release >= Release::R2004;
    let xdic = !r2004 || !bits.bit()?;
    if release >= Release::R2013 {
        bits.bit()?;
    }
    let no_links = r2004 || bits.bit()?;
    let color_at = bits.pos();
    let color = bits.enc()?;
    let ltype_scale = bits.bd()?;
    let ltype_flags = bits.bb()?;
    let plotstyle_flags = bits.bb()?;
    // R2007 からは、材質のフラグ（BB）と影のフラグ（RC）、R2010 からは、表示スタイルを持つかの 3 つの B が続く（図面で確かめた）
    let mut styles = 0;
    if release >= Release::R2007 {
        if bits.bb()? == 3 {
            styles += 1;
        }
        bits.rc()?;
    }
    if release >= Release::R2010 {
        for _ in 0..3 {
            if bits.bit()? {
                styles += 1;
            }
        }
    }
    let invisible = bits.bs()?;
    let weight = bits.rc()?;
    // 真の色は、DXF が近い番号を 62 に置くが、近さの決まりが分からないので 420 だけを置く
    match color.rgb {
        Some(rgb) => values.push(int(420, i64::from(rgb))),
        None if color.index != 256 => values.push(int(62, i64::from(color.index))),
        None => {}
    }
    if ltype_scale != 1.0 {
        values.push(real(48, ltype_scale));
    }
    if invisible != 0 {
        values.push(int(60, i64::from(invisible)));
    }
    // 透過性（440）。DXF と同じく、レイヤから継承する値（上位のバイトが 0）なら置かない
    if let Some(transparency) = color.transparency.filter(|value| value >> 24 != 0) {
        values.push(int(440, i64::from(transparency)));
    }
    // 線の太さ（370）。DXF と同じく、ByLayer なら置かない
    if let Some(weight) = lineweight(u16::from(weight)).filter(|weight| *weight != -1) {
        values.push(int(370, weight));
    }
    Some(CommonMeta {
        picture,
        entmode,
        reactors,
        xdic,
        no_links,
        color_handle: color.book,
        color_at,
        styles,
        ltype_flags,
        plotstyle_handle: plotstyle_flags == 3,
    })
}

/// HATCH の輪ごとの境界の図形の数（97、`source_positions` の位置）の直後に、ハンドルのストリームから 330 を挿む。
/// R2010 以降の SPLINE 辺のフィット点数（97）と混同しないよう、輪の末尾の位置だけを対象にする
fn place_hatch_sources(
    values: Vec<Value>,
    source_positions: &[usize],
    bits: &mut Bits,
    owner_handle: u64,
) -> Option<Vec<Value>> {
    let mut placed = Vec::with_capacity(values.len());
    let mut next_pos = source_positions.iter().copied().peekable();
    for (index, value) in values.into_iter().enumerate() {
        let count = if next_pos.peek() == Some(&index) {
            next_pos.next();
            match &value.data {
                Data::Int(count) => usize::try_from(*count).ok()?,
                _ => return None,
            }
        } else {
            0
        };
        placed.push(value);
        for _ in 0..count {
            placed.push(Value {
                code: 330,
                data: Data::Handle(bits.handle()?.resolve(owner_handle)?),
            });
        }
    }
    Some(placed)
}

/// 押し出しの向きが既定の (0, 0, 1) か
fn is_up(extrusion: &[Value]) -> bool {
    matches!(
        extrusion,
        [x, y, z]
            if x.data == Data::Real(0.0)
                && y.data == Data::Real(0.0)
                && z.data == Data::Real(1.0)
    )
}

/// 値の実数の並び
fn reals(values: &[Value]) -> Vec<Option<f64>> {
    values
        .iter()
        .map(|v| match v.data {
            Data::Real(r) => Some(r),
            _ => None,
        })
        .collect()
}

/// 2RD の点を、`code`・`code + 10` に置く
fn point2(bits: &mut Bits, code: i16) -> Option<Vec<Value>> {
    Some(vec![real(code, bits.rd()?), real(code + 10, bits.rd()?)])
}

/// 3BD の点を、`code`・`code + 10`・`code + 20` に置く（固定長配列版・確保なし）
fn point3_arr(bits: &mut Bits, code: i16) -> Option<[Value; 3]> {
    Some([
        real(code, bits.bd()?),
        real(code + 10, bits.bd()?),
        real(code + 20, bits.bd()?),
    ])
}

/// 3BD の点を、`code`・`code + 10`・`code + 20` に置く
fn point3(bits: &mut Bits, code: i16) -> Option<Vec<Value>> {
    Some(point3_arr(bits, code)?.to_vec())
}

/// BT の厚さ（39）と BE の押し出しの向き（210・220・230）を、既定の値でなければ置く
fn thickness_and_extrusion(bits: &mut Bits, values: &mut Vec<Value>) -> Option<()> {
    // BT: 1 なら厚さは 0
    if !bits.bit()? {
        values.push(real(39, bits.bd()?));
    }
    // BE: 1 なら押し出しの向きは (0, 0, 1)
    if !bits.bit()? {
        values.extend(point3_arr(bits, 210)?);
    }
    Some(())
}

fn int(code: i16, value: i64) -> Value {
    Value {
        code,
        data: Data::Int(value),
    }
}

/// 図形の文字列の値。DXF と同じく、制御文字を `^` と文字で、`^` を `^ ` で書く
fn text_value(code: i16, text: &[u8]) -> Value {
    Value {
        code,
        data: Data::Text(caret(text)),
    }
}

/// ヘッダーのコード・ページの番号（ODS 5.4.1 の 3）を、AutoCAD 2027 が R2000 の DWG の文字を戻すのと同じ表を選ぶ、DXF の
/// `$DWGCODEPAGE` の名前にする。番号は ODA のコード・ページの列挙の順（1 から ASCII・ISO8859-1〜9・DOS437 …）による。
/// AutoCAD 2027 で番号を 0〜70 に変えた DWG を開き、名前の表で戻す番号と、CP949 で戻す 26（JOHAB）を確かめた。
/// ほかの番号（DOS の番号・`ANSI_1361`・`ANSI_1200`・表にない番号など）は、AutoCAD と同じく `ANSI_1252` とする
/// （docs/formats/dwg.md）
pub(super) fn code_page_name(number: u16) -> &'static [u8] {
    match number {
        2 => b"ISO8859-1",
        3 => b"ISO8859-2",
        8 => b"ISO8859-7",
        10 => b"ISO8859-9",
        22 => b"DOS932",
        24 => b"BIG5",
        25 => b"KSC5601",
        26 | 40 => b"ANSI_949",
        28 => b"ANSI_1250",
        29 => b"ANSI_1251",
        31 => b"GB2312",
        32 => b"ANSI_1253",
        33 => b"ANSI_1254",
        34 => b"ANSI_1255",
        35 => b"ANSI_1256",
        36 => b"ANSI_1257",
        37 => b"ANSI_874",
        38 => b"ANSI_932",
        39 => b"ANSI_936",
        41 => b"ANSI_950",
        44 => b"ANSI_1258",
        _ => b"ANSI_1252",
    }
}

fn real(code: i16, value: f64) -> Value {
    Value {
        code,
        data: Data::Real(value),
    }
}

#[cfg(test)]
mod copy_tests {
    use super::*;
    use zumen_base::{Budget, CancelToken, Diagnostics, Limit, Limits, Stop};

    fn fields() -> Fields {
        Fields {
            owner: Some(1),
            reactors: Vec::new(),
            xdic: Some(2),
            layer: Some(10),
            values: vec![int(62, 7), real(10, 2.0)],
            records: vec![
                RecordRef {
                    code: 6,
                    record: LTYPE,
                    handle: 99,
                },
                RecordRef {
                    code: 6,
                    record: LTYPE,
                    handle: 11,
                },
                RecordRef {
                    code: 7,
                    record: STYLE,
                    handle: 12,
                },
                RecordRef {
                    code: 3,
                    record: DIMSTYLE,
                    handle: 13,
                },
                RecordRef {
                    code: 7,
                    record: STYLE,
                    handle: 14,
                },
            ],
            xdata: vec![
                (20, None),
                (
                    21,
                    Some(vec![
                        Xdata::Layer(10),
                        Xdata::Value(text_value(1000, b"value")),
                    ]),
                ),
                (22, Some(vec![Xdata::Layer(99), Xdata::Layer(10)])),
            ],
            book: Some(15),
        }
    }

    fn names() -> BTreeMap<u64, (u16, Vec<u8>)> {
        BTreeMap::from([
            (10, (LAYER, b"Layer".to_vec())),
            (11, (LTYPE, b"ByLayer".to_vec())),
            (12, (STYLE, b"Standard".to_vec())),
            (13, (DIMSTYLE, b"Dimension".to_vec())),
            (14, (STYLE, b"Title".to_vec())),
            (21, (APPID, b"Application".to_vec())),
        ])
    }

    fn books() -> BTreeMap<u64, Vec<Value>> {
        BTreeMap::from([(15, vec![int(420, 0x123456), text_value(430, b"Book$Color")])])
    }

    fn entry() -> Entry {
        Entry {
            handle: 100,
            span: 0..0,
            data: 0..0,
            handles: None,
            type_code: LINE,
        }
    }

    #[test]
    #[expect(clippy::print_stdout, reason = "ネイティブと WASI の比較記録")]
    fn table_copies_share_budget_and_preserve_values_and_diagnostics() {
        let (mut names, mut books) = (names(), books());
        let entry = entry();
        let at = Ref::at_bytes(20, 40);
        let cancel = CancelToken::new();
        let mut legacy_budget = Budget::new(
            Limits::default()
                .with(Kind::Work, Limit::Finite(0))
                .with(Kind::DecodedBytes, Limit::Finite(0)),
        );
        let mut expected_diagnostics = Diagnostics::new();
        let expected = fields().place(
            &names,
            &books,
            &entry,
            &mut Cx::new(&mut legacy_budget, &mut expected_diagnostics, &cancel),
            &at,
        );
        assert_eq!(legacy_budget.used(Kind::Work), 0);
        assert_eq!(legacy_budget.used(Kind::DecodedBytes), 0);
        let expected_diagnostics = expected_diagnostics.iter().cloned().collect::<Vec<_>>();
        assert_eq!(
            expected_diagnostics
                .iter()
                .map(|diagnostic| diagnostic.code())
                .collect::<Vec<_>>(),
            [
                codes::DWG_RECORD_MISSING,
                codes::DWG_XDATA_INVALID,
                codes::DWG_RECORD_MISSING
            ],
        );
        let mut measured = Budget::default();
        let mut diagnostics = Diagnostics::new();
        assert_eq!(
            fields()
                .place_in(
                    &names,
                    &books,
                    &entry,
                    &mut Cx::new(&mut measured, &mut diagnostics, &cancel),
                    &at,
                    &mut check_copy
                )
                .unwrap(),
            expected,
        );
        assert_eq!(
            diagnostics.iter().cloned().collect::<Vec<_>>(),
            expected_diagnostics
        );

        // 未参照の表と既存文字列の余分な容量は、作業量にもコピー量にも含めない。
        names.insert(1000, (LAYER, vec![b'x'; 65_536]));
        books.insert(1001, vec![text_value(430, &vec![b'y'; 65_536])]);
        names.get_mut(&10).unwrap().1.reserve(32_768);
        for kind in [Kind::Work, Kind::DecodedBytes] {
            let needed = measured.used(kind);
            assert!(needed > 0);
            for available in [0, needed / 2, needed - 1, needed] {
                let mut budget =
                    Budget::new(Limits::default().with(kind, Limit::Finite(available + 11)));
                budget.spend(kind, 11).unwrap();
                let mut diagnostics = Diagnostics::new();
                let result = fields().place_in(
                    &names,
                    &books,
                    &entry,
                    &mut Cx::new(&mut budget, &mut diagnostics, &cancel),
                    &at,
                    &mut check_copy,
                );
                if available < needed {
                    assert!(matches!(result, Err(Error::Stopped(_))));
                    assert!(
                        diagnostics
                            .iter()
                            .any(|diagnostic| diagnostic.code() == kind.exceeded_code())
                    );
                } else {
                    assert_eq!(result.unwrap(), expected);
                    assert_eq!(budget.used(kind), needed + 11);
                    assert_eq!(
                        diagnostics.iter().cloned().collect::<Vec<_>>(),
                        expected_diagnostics
                    );
                }
            }
        }
        cancel.cancel();
        let mut budget = Budget::default();
        assert_eq!(
            fields().place_in(
                &names,
                &books,
                &entry,
                &mut Cx::new(&mut budget, &mut Diagnostics::new(), &cancel),
                &at,
                &mut check_copy
            ),
            Err(Error::Stopped(Stop::Cancelled))
        );
        assert_eq!(budget.used(Kind::Work), 0);
        assert_eq!(budget.used(Kind::DecodedBytes), 0);
        println!(
            "dwg-table-copies work={} decoded={}",
            measured.used(Kind::Work),
            measured.used(Kind::DecodedBytes)
        );
    }

    #[test]
    fn omitted_defaults_and_missing_references_do_not_copy_table_values() {
        let (names, books) = (names(), books());
        let mut fields = fields();
        fields.layer = None;
        fields.book = None;
        fields
            .records
            .retain(|record| matches!(record.handle, 11 | 12 | 99));
        fields.xdata.clear();
        let mut budget = Budget::new(
            Limits::default()
                .with(Kind::Work, Limit::Finite(0))
                .with(Kind::DecodedBytes, Limit::Finite(0)),
        );
        let mut diagnostics = Diagnostics::new();
        let cancel = CancelToken::new();
        let (values, xdata) = fields
            .place_in(
                &names,
                &books,
                &entry(),
                &mut Cx::new(&mut budget, &mut diagnostics, &cancel),
                &Ref::default(),
                &mut check_copy,
            )
            .unwrap();
        assert!(values.iter().all(|value| !matches!(value.code, 6..=8)));
        assert!(xdata.is_empty());
        assert_eq!(
            diagnostics
                .iter()
                .map(|diagnostic| diagnostic.code())
                .collect::<Vec<_>>(),
            [codes::DWG_RECORD_MISSING]
        );
        assert_eq!(budget.used(Kind::Work), 0);
        assert_eq!(budget.used(Kind::DecodedBytes), 0);
    }
}

#[cfg(test)]
mod code_page_tests {
    use super::code_page_name;

    /// AutoCAD 2027 が R2000 の DWG の文字を戻した表と同じ名前にする（#327。番号を 0〜70 に変えた DWG を開いて確かめた）
    #[test]
    fn code_page_numbers_follow_autocad() {
        let named = [
            (2, "ISO8859-1"),
            (3, "ISO8859-2"),
            (8, "ISO8859-7"),
            (10, "ISO8859-9"),
            (22, "DOS932"),
            (24, "BIG5"),
            (25, "KSC5601"),
            (26, "ANSI_949"),
            (28, "ANSI_1250"),
            (30, "ANSI_1252"),
            (31, "GB2312"),
            (37, "ANSI_874"),
            (38, "ANSI_932"),
            (41, "ANSI_950"),
            (44, "ANSI_1258"),
        ];
        for (number, name) in named {
            assert_eq!(code_page_name(number), name.as_bytes(), "{number}");
        }
        // ASCII・ISO8859-3・DOS437・DOS869・MAC-ROMAN・DOS866・ANSI_1361・ANSI_1200 と表にない番号は CP1252 で読む
        for number in [0, 1, 4, 11, 21, 23, 27, 42, 43, 45, 437, u16::MAX] {
            assert_eq!(code_page_name(number), b"ANSI_1252", "{number}");
        }
    }
}
