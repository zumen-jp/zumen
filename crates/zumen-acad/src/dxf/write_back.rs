//! 共有のオブジェクトの表の変更を、DXF のレコードに書き戻す（決定 0024）。
//!
//! 表と、今のファイルから作り直した表を、元のレコード（[`Origin::Dxf`]）ごとに比べる。値の並びが違う
//! レコードだけを、1 つの [`DxfTxn`] で直す。並びの前と後ろで同じ値は、元のタグのまま残す。間の値は、
//! グループ・コードの並びが同じなら値だけを差し替え、違えばタグを除いて足し直す。ヘッダーの変数も、
//! 変数の名前ごとに同じように比べる。
//!
//! 表から除いたオブジェクトのレコードは除く。表に足したオブジェクト（[`Origin::New`]）は、同じ所の後ろで
//! 最初の残したオブジェクトの前に、なければその所の ENDSEC の前に、新しいレコードとして足す（決定 0025）。
//! 表のハンドルのどれかが `$HANDSEED` 以上なら、`$HANDSEED` を最大のハンドルの次に進める。値を変えたか
//! 足した図形が設定済みの `$EXTMIN`・`$EXTMAX` の外にあれば、範囲を広げる。

use std::collections::{BTreeMap, BTreeSet};

use zumen_base::{Cx, Diagnostic, codes};
use zumen_sdk::{Error, Transact, Transaction};

use super::{DxfFile, DxfTxn};
use crate::db::{AcadDb, Data, Object, Origin, Section, Value};

impl DxfFile {
    /// 表 `db` のオブジェクトの値とヘッダーの変数の変更を、このファイルに書き戻す。`db` は、このファイルから
    /// 作った表を変えたもの。変えていないレコードは、元のバイトのまま残る。1 つでも書き戻せない変更が
    /// あれば、何も反映しない。今は、変数の削除は扱わない
    pub fn write_back(&mut self, db: &AcadDb, cx: &mut Cx) -> Result<(), Error> {
        let base = self.table(cx, false)?;
        let header = self.header_variables();
        let ends = self.section_ends();
        let mut txn = self.transaction();
        let staged = stage(&mut txn, db, &base, header, &ends);
        // 失敗した変更があれば、確定が最初の失敗を診断として返し、何も反映しない
        let committed = txn.commit(cx);
        staged.and(committed)
    }

    /// 所ごとの、最初の ENDSEC のレコードの番号
    fn section_ends(&self) -> Vec<(Section, usize)> {
        let mut ends: Vec<(Section, usize)> = Vec::new();
        let mut section = None;
        for (index, record) in self.records.iter().enumerate() {
            match self.kind(record) {
                b"SECTION" => section = Some(self.section(record)),
                b"ENDSEC" => {
                    if let Some(found) = section.take()
                        && !ends.iter().any(|(s, _)| *s == found)
                    {
                        ends.push((found, index));
                    }
                }
                b"EOF" => break,
                _ => {}
            }
        }
        ends
    }

    /// HEADER のレコードの番号と、変数ごとの値のタグの範囲（名前のタグの次から）。同じ名前が 2 度あれば、
    /// 最初のもの（表を作るときと同じ）
    fn header_variables(&self) -> Option<Header> {
        let record = self.records.iter().position(|r| {
            self.kind(r) == b"SECTION" && self.section(r) == Section::Other(b"HEADER".to_vec())
        })?;
        let tags = &self.records.get(record)?.tags;
        let mut variables = BTreeMap::new();
        let mut start = 0;
        for chunk in tags.chunk_by(|_, b| b.code != 9) {
            if let Some(head) = chunk.first().filter(|head| head.code == 9) {
                let name = self.value(head).trim_ascii().to_vec();
                variables.entry(name).or_insert(start + 1);
            }
            start += chunk.len();
        }
        Some(Header {
            record,
            end: tags.len(),
            variables,
        })
    }
}

/// HEADER のレコードの番号と、変数の値の始まりのタグの番号
struct Header {
    record: usize,
    /// タグの数
    end: usize,
    variables: BTreeMap<Vec<u8>, usize>,
}

fn insert_object(txn: &mut DxfTxn<'_>, at: usize, object: &Object) -> Result<(), Error> {
    let mut values = Vec::with_capacity(object.values.len());
    for value in &object.values {
        values.push((value.code, encode(txn, at, value)?));
    }
    let tags: Vec<(i16, &[u8])> = core::iter::once((0, object.kind.as_slice()))
        .chain(values.iter().map(|(code, bytes)| (*code, bytes.as_slice())))
        .collect();
    txn.insert_record(at, &tags)
}

/// CLASSES または OBJECTS がない図面では、決まった順にセクションの両端を同じトランザクションに置く。
/// 位置は次の SECTION または EOF の直前。途中で切れたセクションや二重の宣言へは足さない。
fn insert_missing_sections(txn: &mut DxfTxn<'_>, objects: &[&Object]) -> Result<(), Error> {
    use super::{Record, fresh_tag};
    for (section, name) in [
        (Section::Classes, b"CLASSES".as_slice()),
        (Section::Objects, b"OBJECTS".as_slice()),
    ] {
        let mut group = objects
            .iter()
            .copied()
            .filter(|o| o.section == section)
            .peekable();
        let Some(&first) = group.peek() else { continue };
        let file = &*txn.file;
        let mut depth = 0;
        let mut before = None;
        let mut complete = false;
        for (i, r) in file.records.iter().enumerate() {
            match file.kind(r) {
                b"SECTION" if depth == 0 => {
                    let here = file.section(r);
                    if here == section {
                        return Err(unsupported(txn, first));
                    }
                    if before.is_none()
                        && (section == Section::Classes
                            && matches!(
                                here,
                                Section::Tables
                                    | Section::Blocks
                                    | Section::Entities
                                    | Section::Objects
                            )
                            || section == Section::Objects
                                && matches!(&here, Section::Other(name) if name == b"ACDSDATA"))
                    {
                        before = Some(i)
                    }
                    depth = 1;
                }
                b"ENDSEC" if depth == 1 => depth = 0,
                b"EOF" if depth == 0 => {
                    before.get_or_insert(i);
                    complete = true;
                    break;
                }
                b"SECTION" | b"ENDSEC" | b"EOF" => return Err(unsupported(txn, first)),
                _ => {}
            }
        }
        let Some(at) = before.filter(|_| complete) else {
            return Err(unsupported(txn, first));
        };
        let delimiter = |tags| Record {
            span: 0..0,
            tags,
            edited: true,
        };
        txn.inserted.entry(at).or_default().push(delimiter(vec![
            fresh_tag(0, b"SECTION"),
            fresh_tag(2, name),
        ]));
        for object in group {
            insert_object(txn, at, object)?;
        }
        txn.inserted
            .entry(at)
            .or_default()
            .push(delimiter(vec![fresh_tag(0, b"ENDSEC")]));
    }
    Ok(())
}

fn stage(
    txn: &mut DxfTxn<'_>,
    db: &AcadDb,
    base: &AcadDb,
    header: Option<Header>,
    ends: &[(Section, usize)],
) -> Result<(), Error> {
    let before: BTreeMap<usize, &Object> = base
        .objects()
        .iter()
        .filter_map(|o| match o.origin {
            Origin::Dxf { record } => Some((record, o)),
            Origin::Dwg { .. } | Origin::New => None,
        })
        .collect();
    // 表のオブジェクトごとに、直すレコード。足したものは `None`
    let mut records = Vec::with_capacity(db.objects().len());
    // 値を変えたか足したオブジェクト。図面の範囲を広げるのに使う
    let mut touched = Vec::new();
    let mut kept = BTreeSet::new();
    for object in db.objects() {
        let record = match object.origin {
            Origin::New => None,
            Origin::Dxf { record } => Some(record).filter(|record| {
                before
                    .get(record)
                    .is_some_and(|o| o.kind == object.kind && o.section == object.section)
                    && kept.insert(*record)
            }),
            Origin::Dwg { .. } => None,
        };
        if record.is_none() && object.origin != Origin::New {
            return Err(unsupported(txn, object));
        }
        records.push(record);
    }
    // 表から除いたオブジェクトのレコードを除く
    for &record in before.keys().filter(|r| !kept.contains(r)) {
        txn.remove_record(record)?;
    }
    let mut missing = Vec::new();
    for (index, (object, record)) in db.objects().iter().zip(&records).enumerate() {
        match record {
            Some(record) => {
                let Some(old) = before.get(record) else {
                    return Err(unsupported(txn, object));
                };
                if old.values != object.values {
                    touched.push(object);
                }
                // 値の並びはグループ・コード 0 のタグの次から
                replace(txn, *record, 1, &old.values, &object.values)?;
            }
            None => {
                // 同じ所の、後ろで最初の残したオブジェクトの前に足す。なければ、その所の ENDSEC の前
                let next = db
                    .objects()
                    .iter()
                    .zip(&records)
                    .skip(index + 1)
                    .find_map(|(o, r)| r.filter(|_| o.section == object.section));
                let end = ends
                    .iter()
                    .find(|(section, _)| *section == object.section)
                    .map(|&(_, end)| end);
                if let Some(at) = next.or(end) {
                    insert_object(txn, at, object)?;
                } else if matches!(
                    (&object.section, object.kind.as_slice()),
                    (Section::Classes, b"CLASS")
                        | (Section::Objects, b"DICTIONARY" | b"TABLESTYLE")
                ) {
                    missing.push(object);
                } else {
                    return Err(unsupported(txn, object));
                }
                touched.push(object);
            }
        }
    }
    insert_missing_sections(txn, &missing)?;
    let mut fixed = extents(db, &touched);
    fixed.extend(handle_seed(db).map(|seed| (HANDSEED, seed)));
    let changed: Vec<_> = db
        .variables()
        .map(
            |(name, values)| match fixed.iter().find(|(fixed, _)| *fixed == name) {
                Some((_, fixed)) => (name, fixed.as_slice()),
                None => (name, values),
            },
        )
        .filter(|&(name, values)| base.variable(name) != Some(values))
        .collect();
    if changed.is_empty() {
        return Ok(());
    }
    let Some(header) = header else {
        return Err(
            txn.reject(Diagnostic::new(codes::DXF_OBJECT_UNSUPPORTED).with("kind", "HEADER"))
        );
    };
    // 新しい変数は最後に足す。後ろから直すと、前の変数のタグの番号は変わらない
    let mut end = header.end;
    for &(name, values) in &changed {
        if !header.variables.contains_key(name) {
            txn.insert_tag(header.record, end, 9, name)?;
            end += 1;
            replace(txn, header.record, end, &[], values)?;
            end += values.len();
        }
    }
    let mut known: Vec<_> = changed
        .iter()
        .filter_map(|&(name, values)| {
            let start = *header.variables.get(name)?;
            Some((start, base.variable(name).unwrap_or_default(), values))
        })
        .collect();
    known.sort_by_key(|&(start, ..)| core::cmp::Reverse(start));
    for (start, old, new) in known {
        replace(txn, header.record, start, old, new)?;
    }
    Ok(())
}

const HANDSEED: &[u8] = b"$HANDSEED";
const EXTMIN: &[u8] = b"$EXTMIN";
const EXTMAX: &[u8] = b"$EXTMAX";

/// 値を変えたか足したモデル空間の図形が `$EXTMIN`・`$EXTMAX` の外にあれば、図形を含むように広げた
/// 変数の値（DXF Reference「HEADER Section Group Codes」の $EXTMIN・$EXTMAX）。範囲は狭めない。
/// 囲む箱を値から決められる図形（LINE・POINT と、押し出しの向きが既定の CIRCLE）だけを見る。
/// 元の最小と最大が範囲を表す場合にだけ広げる。
fn extents(db: &AcadDb, touched: &[&Object]) -> Vec<(&'static [u8], Vec<Value>)> {
    let Some(found) = touched
        .iter()
        .filter_map(|o| bounds(o))
        .fold(None, |acc, next| merge_extents(acc, Some(next)))
    else {
        return Vec::new();
    };
    let updated = expand_drawing_extents(db.variable(EXTMIN), db.variable(EXTMAX), found);
    [EXTMIN, EXTMAX]
        .into_iter()
        .zip(updated)
        .filter_map(|(name, values)| Some((name, values?)))
        .collect()
}

/// モデル空間の図形を囲む箱の、最小と最大の角（WCS）
fn bounds(object: &Object) -> Option<[[f64; 3]; 2]> {
    entity_extents(
        &object.kind,
        object.section == Section::Entities,
        &object.values,
    )
}

/// モデル空間の図形（`in_entities` が真で `67` が `1` でない `LINE`・`POINT` と、押し出しの向きが既定の `CIRCLE`）を
/// 囲む箱の、最小と最大の角（WCS）
pub fn entity_extents(kind: &[u8], in_entities: bool, values: &[Value]) -> Option<[[f64; 3]; 2]> {
    let paper = values
        .iter()
        .find(|v| v.code == 67)
        .is_some_and(|v| v.data == Data::Int(1));
    if !in_entities || paper {
        return None;
    }
    let corners = |a: [f64; 3], b: [f64; 3]| Some([min3(a, b), max3(a, b)]);
    match kind {
        b"LINE" => corners(point(values, 10)?, point(values, 11)?),
        b"POINT" => {
            let at = point(values, 10)?;
            corners(at, at)
        }
        // 中心は OCS なので、押し出しの向きが既定（0,0,1）のときだけ WCS と同じになる
        b"CIRCLE" if extrusion_of(values)? == [0.0, 0.0, 1.0] => {
            let [x, y, z] = point(values, 10)?;
            let r = match values.iter().find(|v| v.code == 40)?.data {
                Data::Real(r) if r.is_finite() => r.abs(),
                _ => return None,
            };
            corners([x - r, y - r, z], [x + r, y + r, z])
        }
        _ => None,
    }
}

/// 2 つの 3 次元の箱を合わせる
pub fn merge_extents(a: Option<[[f64; 3]; 2]>, b: Option<[[f64; 3]; 2]>) -> Option<[[f64; 3]; 2]> {
    match (a, b) {
        (Some([a0, a1]), Some([b0, b1])) => Some([min3(a0, b0), max3(a1, b1)]),
        (Some(a), None) => Some(a),
        (None, b) => b,
    }
}

/// 設定済みの図面範囲だけを広げる。未設定の範囲は、編集した図形だけからは決められない。
pub(crate) fn expand_drawing_extents(
    min: Option<&[Value]>,
    max: Option<&[Value]>,
    found: [[f64; 3]; 2],
) -> [Option<Vec<Value>>; 2] {
    if let (Some(min), Some(max)) = (min, max)
        && let (Some(low), Some(high)) = (point(min, 10), point(max, 10))
        && low.into_iter().zip(high).all(|(lo, hi)| lo <= hi)
    {
        [
            widen_extents(false, min, found),
            widen_extents(true, max, found),
        ]
    } else {
        [None, None]
    }
}

/// `$EXTMIN`（`is_max` が偽）か `$EXTMAX`（真）の値 `values` を、箱 `found` を含むように広げる。
/// 変わらなければ `None`
pub fn widen_extents(is_max: bool, values: &[Value], found: [[f64; 3]; 2]) -> Option<Vec<Value>> {
    let [low, high] = found;
    let old = point(values, 10)?;
    let new = if is_max {
        max3(old, high)
    } else {
        min3(old, low)
    };
    if new == old {
        return None;
    }
    let mut updated = values.to_vec();
    for value in &mut updated {
        if let Some(axis) = [10, 20, 30].iter().position(|&code| code == value.code)
            && let Some(&v) = new.get(axis)
        {
            value.data = Data::Real(v);
        }
    }
    Some(updated)
}

/// 押し出しの向き（210・220・230）。なければ既定の（0,0,1）
fn extrusion_of(values: &[Value]) -> Option<[f64; 3]> {
    if !values.iter().any(|v| v.code == 210) {
        return Some([0.0, 0.0, 1.0]);
    }
    point(values, 210)
}

/// `code`・`code + 10`・`code + 20` の最初の実数を点として読む。Z がなければ 0 とする。
/// 有限の実数でなければ `None`
fn point(values: &[Value], code: i16) -> Option<[f64; 3]> {
    let real = |code: i16| {
        values
            .iter()
            .find(|v| v.code == code)
            .map(|v| match v.data {
                Data::Real(r) if r.is_finite() => Some(r),
                _ => None,
            })
    };
    Some([
        real(code)??,
        real(code + 10)??,
        real(code + 20).unwrap_or(Some(0.0))?,
    ])
}

fn min3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])]
}

fn max3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]
}

/// 表のハンドルのどれかが `$HANDSEED` 以上なら、最大のハンドルの次にした `$HANDSEED` の値。
/// `$HANDSEED` は、次に払い出すハンドルで、どのハンドルよりも大きい（DXF Reference「HEADER Section
/// Group Codes」の $HANDSEED）。表に `$HANDSEED` がなければ、足さない
fn handle_seed(db: &AcadDb) -> Option<Vec<Value>> {
    let values = db.variable(HANDSEED)?;
    let max = db.objects().iter().filter_map(Object::handle).max()?;
    advance_handseed(values, max)
}

/// `$HANDSEED` の値 `values` が `max_handle` 以下なら、`max_handle + 1` に進めた値を返す。進める必要がなければ `None`
pub fn advance_handseed(values: &[Value], max_handle: u64) -> Option<Vec<Value>> {
    let (at, seed) = values.iter().enumerate().find_map(|(i, v)| match v.data {
        Data::Handle(seed) if v.code == 5 => Some((i, seed)),
        _ => None,
    })?;
    if max_handle < seed {
        return None;
    }
    let mut fixed = values.to_vec();
    let value = fixed.get_mut(at)?;
    value.data = Data::Handle(max_handle.checked_add(1)?);
    Some(fixed)
}

/// 書き戻せないオブジェクトを診断にする
fn unsupported(txn: &mut DxfTxn<'_>, object: &Object) -> Error {
    let kind = String::from_utf8_lossy(&object.kind).into_owned();
    txn.reject(Diagnostic::new(codes::DXF_OBJECT_UNSUPPORTED).with("kind", kind))
}

/// レコードのタグの列に対する 1 つの編集
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TagEdit {
    /// `at` 番目のタグの値を差し替える
    Set {
        /// レコードの中のタグの番号
        at: usize,
        /// 新しい値のバイト列（改行を含まない）
        value: Vec<u8>,
    },
    /// `at` 番目のタグを除く
    Remove {
        /// レコードの中のタグの番号
        at: usize,
    },
    /// `at` 番目のタグの前にタグを足す
    Insert {
        /// レコードの中のタグの番号
        at: usize,
        /// グループ・コード
        code: i16,
        /// 値のバイト列（改行を含まない）
        value: Vec<u8>,
    },
}

/// `offset` 番目のタグから並ぶ値 `old` を `new` に直す編集の列。前後の同じ値は残し、グループ・コードの並びが同じなら
/// 値だけを差し替え、違えば除いて足し直す。符号化できない実数があれば、そのグループ・コードを `Err` で返す
pub fn diff_values(offset: usize, old: &[Value], new: &[Value]) -> Result<Vec<TagEdit>, i16> {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let (old, new) = (
        old.get(prefix..).unwrap_or_default(),
        new.get(prefix..).unwrap_or_default(),
    );
    let suffix = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let old = old.get(..old.len() - suffix).unwrap_or_default();
    let new = new.get(..new.len() - suffix).unwrap_or_default();
    let at = offset + prefix;
    let same_codes = old.len() == new.len() && old.iter().zip(new).all(|(a, b)| a.code == b.code);
    let mut edits = Vec::new();
    if same_codes {
        for (i, (a, b)) in old.iter().zip(new).enumerate() {
            if a != b {
                let value = super::value_bytes(&b.data)
                    .map(|bytes| bytes.into_owned())
                    .ok_or(b.code)?;
                edits.push(TagEdit::Set { at: at + i, value });
            }
        }
        return Ok(edits);
    }
    for i in (0..old.len()).rev() {
        edits.push(TagEdit::Remove { at: at + i });
    }
    for (i, value) in new.iter().enumerate() {
        let bytes = super::value_bytes(&value.data)
            .map(|bytes| bytes.into_owned())
            .ok_or(value.code)?;
        edits.push(TagEdit::Insert {
            at: at + i,
            code: value.code,
            value: bytes,
        });
    }
    Ok(edits)
}

/// `record` の `offset` 番目のタグから並ぶ値 `old` を、`new` に直す
fn replace(
    txn: &mut DxfTxn<'_>,
    record: usize,
    offset: usize,
    old: &[Value],
    new: &[Value],
) -> Result<(), Error> {
    let edits = diff_values(offset, old, new)
        .map_err(|code| txn.reject(super::on_tag(codes::DXF_REAL_UNSUPPORTED, record, code)))?;
    for edit in edits {
        match edit {
            TagEdit::Set { at, value } => txn.set_value(record, at, &value)?,
            TagEdit::Remove { at } => txn.remove_tag(record, at)?,
            TagEdit::Insert { at, code, value } => txn.insert_tag(record, at, code, &value)?,
        }
    }
    Ok(())
}

/// 値を DXF の値の行にする（DXF Reference「Group Code Value Types」）。表を作るときの読み方の逆
fn encode(txn: &mut DxfTxn<'_>, record: usize, value: &Value) -> Result<Vec<u8>, Error> {
    super::value_bytes(&value.data)
        .map(|bytes| bytes.into_owned())
        .ok_or_else(|| {
            txn.reject(super::on_tag(
                codes::DXF_REAL_UNSUPPORTED,
                record,
                value.code,
            ))
        })
}
