//! DWG の高速な追記・ページ流用保存（`save_compact`）。
//!
//! 従来の全体保存（`DwgTxn` ＋ `Dwg::write`）の契約を変えずに、別経路として次を行う。
//! - `DwgFile`・`Container`・展開済み `AcDb:AcDbObjects`・`entries` を丸ごと複製しない。
//! - **R2000（`AC1015`）**: 元のファイルバイト列を 1 度だけ写し、変更・追加オブジェクトだけを末尾へ追記して
//!   ヘッダー変数とオブジェクト・マップとセクション記録・CRC16 を更新する。
//! - **R2004・R2010・R2013・R2018**: 未変更セクションと `AcDb:AcDbObjects` の先頭フルページを
//!   圧縮済みバイト列のまま無再圧縮で流用（`r2004::write_compact`）し、変更・追加オブジェクトが掛かる
//!   末尾ページと `AcDb:Handles`（および変更があったときだけ `AcDb:Header`・`AcDb:AuxHeader`）だけを
//!   高速 ODS-4 圧縮してシステムページとヘッダーを組み直す。
//! - **R2007（`AC1021`）**: 読み取り専用のため、無変更時は元のバイト列をそのまま返し、変更がある場合は
//!   従来と同じく `DWG_EDIT_UNSUPPORTED` で拒む。

use std::collections::{BTreeMap, BTreeSet};

use zumen_base::{Cx, Diagnostic, Kind, codes};
use zumen_sdk::Error;

use super::edit::{
    self, AUX_HEADER, AUX_NUMBER, push_object, push_object_map_sorted, rewrite_header,
    set_aux_handle_seed, set_locator, type_code,
};
use super::header::{self, Values};
use super::r2004::{self, CompactSection};
use super::single::DwgControlOp;
use super::{
    DwgFile, Entry, LOCATOR_SIZE, LOCATORS_START, OBJECT_MAP_NUMBER, R2004_SECTIONS, Release,
    invalid, stopped,
};

/// 1 回のトランザクションに畳んだ差分を、複製と未変更ページの再圧縮を避けて DWG バイト列へ書き出す。
#[allow(clippy::too_many_arguments)]
pub(super) fn save_compact(
    file: &DwgFile,
    record_of_handle: impl Fn(u64) -> Option<usize>,
    has_duplicate_handle: bool,
    staged: &BTreeMap<usize, Vec<u8>>,
    removed_records: &BTreeSet<usize>,
    removed_by_block: &BTreeMap<u64, BTreeSet<u64>>,
    added: &[(u64, Vec<u8>, Option<u64>)],
    control_ops: &[DwgControlOp],
    new_seed: Option<u64>,
    point_mode: Option<i16>,
    point_size: Option<f64>,
    cx: &mut Cx<'_>,
) -> Result<Vec<u8>, Error> {
    let plan = plan(
        file,
        record_of_handle,
        has_duplicate_handle,
        staged,
        removed_records,
        removed_by_block,
        added,
        control_ops,
        new_seed,
        point_mode,
        point_size,
        cx,
    )?;
    let CompactPlan::Write {
        changes,
        removed,
        added,
        seed,
        values,
    } = plan
    else {
        return write_unchanged(file, cx);
    };
    match &file.container {
        Some(container) => write_r2004_compact(
            file, container, &changes, &removed, &added, seed, values, cx,
        ),
        None => write_r2000_compact(file, &changes, &removed, &added, seed, values, cx),
    }
}

/// 後ろに足す保存が書くオブジェクト。保存と、保存したときの出所の位置（`DwgSourceLayout`）の両方が使う
pub(super) enum CompactPlan {
    /// 元のバイト列をそのまま返す
    Unchanged,
    /// 変更・追加したオブジェクトを、`changes`（レコード番号の順）、`added` の順に後ろへ足す
    Write {
        changes: BTreeMap<usize, Vec<u8>>,
        removed: BTreeSet<usize>,
        added: Vec<(u64, Vec<u8>, Option<u64>)>,
        seed: Option<u64>,
        values: Values,
    },
}

/// ブロックと表のコントロールの付け替えまで済ませ、後ろに足すオブジェクトを決める。検証と予算は保存と同じ
#[allow(clippy::too_many_arguments)]
pub(super) fn plan(
    file: &DwgFile,
    record_of_handle: impl Fn(u64) -> Option<usize>,
    has_duplicate_handle: bool,
    staged: &BTreeMap<usize, Vec<u8>>,
    removed_records: &BTreeSet<usize>,
    removed_by_block: &BTreeMap<u64, BTreeSet<u64>>,
    added: &[(u64, Vec<u8>, Option<u64>)],
    control_ops: &[DwgControlOp],
    new_seed: Option<u64>,
    point_mode: Option<i16>,
    point_size: Option<f64>,
    cx: &mut Cx<'_>,
) -> Result<CompactPlan, Error> {
    cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
    let values = Values {
        point_mode,
        point_size,
        ..Values::default()
    };
    let no_block_removals = removed_by_block.values().all(BTreeSet::is_empty);
    if staged.is_empty()
        && removed_records.is_empty()
        && no_block_removals
        && added.is_empty()
        && control_ops.is_empty()
        && new_seed.is_none()
        && !values.any()
    {
        return Ok(CompactPlan::Unchanged);
    }
    if file.release == Release::R2007 {
        cx.report(Diagnostic::new(codes::DWG_EDIT_UNSUPPORTED).with("version", "AC1021"));
        return Err(Error::Rejected);
    }

    let staged_bytes = staged
        .values()
        .map(|bytes| bytes.len() as u64)
        .fold(0u64, u64::saturating_add);
    let added_bytes = added
        .iter()
        .map(|(_, bytes, _)| bytes.len() as u64)
        .fold(0u64, u64::saturating_add);
    cx.check(
        Kind::Work,
        (staged.len() + added.len() + removed_records.len() + control_ops.len()) as u64 + 1,
    )
    .map_err(|stop| stopped(cx, stop))?;
    cx.check(Kind::DecodedBytes, staged_bytes.saturating_add(added_bytes))
        .map_err(|stop| stopped(cx, stop))?;

    let mut changes: BTreeMap<usize, Vec<u8>> = staged.clone();
    let mut added_copy: Vec<(u64, Vec<u8>, Option<u64>)> = added.to_vec();
    let reuses_removed_handle = added_copy.iter().any(|(handle, _, _)| {
        record_of_handle(*handle).is_some_and(|rec| removed_records.contains(&rec))
    });

    if reuses_removed_handle {
        for &op in control_ops.iter().filter(|op| !op.add) {
            patch_control_on(file, &record_of_handle, &mut changes, op)?;
        }
        for (&block_handle, rem_handles) in removed_by_block {
            if rem_handles.is_empty() {
                continue;
            }
            let block_record = record_of_handle(block_handle).ok_or(Error::Rejected)?;
            let mut no_added = Vec::new();
            file.patch_block_and_added(
                block_record,
                block_handle,
                &record_of_handle,
                &mut changes,
                rem_handles,
                &mut no_added,
            )
            .ok_or(Error::Rejected)?;
        }
        for &rec in removed_records {
            changes.remove(&rec);
        }
        let post_record_of =
            |h: u64| record_of_handle(h).filter(|rec| !removed_records.contains(rec));
        let add_blocks: BTreeSet<u64> = added_copy.iter().filter_map(|(_, _, b)| *b).collect();
        let empty = BTreeSet::new();
        for block_handle in add_blocks {
            let block_record = post_record_of(block_handle).ok_or(Error::Rejected)?;
            file.patch_block_and_added(
                block_record,
                block_handle,
                post_record_of,
                &mut changes,
                &empty,
                &mut added_copy,
            )
            .ok_or(Error::Rejected)?;
        }
        for &op in control_ops.iter().filter(|op| op.add) {
            patch_control_on(file, &post_record_of, &mut changes, op)?;
        }
    } else {
        for &op in control_ops.iter().filter(|op| !op.add) {
            patch_control_on(file, &record_of_handle, &mut changes, op)?;
        }
        let mut touched_blocks: BTreeSet<u64> = removed_by_block
            .iter()
            .filter(|(_, s)| !s.is_empty())
            .map(|(&h, _)| h)
            .collect();
        touched_blocks.extend(added_copy.iter().filter_map(|(_, _, b)| *b));
        let empty = BTreeSet::new();
        for block_handle in touched_blocks {
            let block_record = record_of_handle(block_handle).ok_or(Error::Rejected)?;
            let rem_handles = removed_by_block.get(&block_handle).unwrap_or(&empty);
            file.patch_block_and_added(
                block_record,
                block_handle,
                &record_of_handle,
                &mut changes,
                rem_handles,
                &mut added_copy,
            )
            .ok_or(Error::Rejected)?;
        }
        for &op in control_ops.iter().filter(|op| op.add) {
            patch_control_on(file, &record_of_handle, &mut changes, op)?;
        }
        for &rec in removed_records {
            changes.remove(&rec);
        }
    }

    // `DwgTxn` と同じ検証を、複製なしで事前に通す
    for &rec in removed_records {
        if rec >= file.entries.len() {
            cx.report(Diagnostic::new(codes::DWG_OBJECT_MISSING).with("record", rec as u64));
            return Err(Error::Rejected);
        }
    }
    for (&rec, data) in &changes {
        if rec >= file.entries.len() {
            cx.report(Diagnostic::new(codes::DWG_OBJECT_MISSING).with("record", rec as u64));
            return Err(Error::Rejected);
        }
        if type_code(data, file.release).is_none() {
            cx.report(Diagnostic::new(codes::DWG_DATA_INVALID).with("record", rec as u64));
            return Err(Error::Rejected);
        }
    }
    let mut added_handles: BTreeSet<u64> = BTreeSet::new();
    for (idx, (handle, data, _)) in added_copy.iter().enumerate() {
        let taken_in_base = if has_duplicate_handle {
            file.entries
                .iter()
                .enumerate()
                .any(|(i, e)| !removed_records.contains(&i) && e.handle == *handle)
        } else {
            record_of_handle(*handle).is_some_and(|rec| !removed_records.contains(&rec))
        };
        if taken_in_base || !added_handles.insert(*handle) {
            cx.report(Diagnostic::new(codes::DWG_CHANGE_UNSUPPORTED).with("kind", "handle"));
            return Err(Error::Rejected);
        }
        if type_code(data, file.release).is_none() {
            let rec = file.entries.len() + idx;
            cx.report(Diagnostic::new(codes::DWG_DATA_INVALID).with("record", rec as u64));
            return Err(Error::Rejected);
        }
    }

    if changes.is_empty()
        && removed_records.is_empty()
        && added_copy.is_empty()
        && new_seed.is_none()
        && !values.any()
    {
        return Ok(CompactPlan::Unchanged);
    }
    Ok(CompactPlan::Write {
        changes,
        removed: removed_records.clone(),
        added: added_copy,
        seed: new_seed,
        values,
    })
}

fn write_unchanged(file: &DwgFile, cx: &mut Cx<'_>) -> Result<Vec<u8>, Error> {
    if let Some(container) = &file.container
        && container.replaced()
    {
        // 組み直す前に、出力と作業領域の上限とページの数を数える
        let (bytes, pages) = r2004::write_cost(&file.src, container);
        cx.check(Kind::Work, pages)
            .map_err(|stop| stopped(cx, stop))?;
        cx.check(Kind::DecodedBytes, bytes)
            .map_err(|stop| stopped(cx, stop))?;
        let rebuilt = r2004::write(&file.src, container)
            .ok_or_else(|| r2004::invalid(cx, "r2004 container", 0..file.src.len()))?;
        return Ok(rebuilt);
    }
    cx.check(Kind::DecodedBytes, file.src.len() as u64)
        .map_err(|stop| stopped(cx, stop))?;
    Ok(file.src.clone())
}

fn patch_control_on(
    file: &DwgFile,
    record_of: &impl Fn(u64) -> Option<usize>,
    changes: &mut BTreeMap<usize, Vec<u8>>,
    op: DwgControlOp,
) -> Result<(), Error> {
    let rec = record_of(op.control_handle).ok_or(Error::Rejected)?;
    let cur = match changes.get(&rec) {
        Some(bytes) => bytes.clone(),
        None => encoded_of(file, rec).ok_or(Error::Rejected)?,
    };
    let next =
        super::write_back::patch_control_encoded(file.release, &cur, op).ok_or(Error::Rejected)?;
    changes.insert(rec, next);
    Ok(())
}

fn encoded_of(file: &DwgFile, record: usize) -> Option<Vec<u8>> {
    let entry = file.entries.get(record)?;
    let raw = file.data(entry);
    if file.release >= Release::R2010 {
        let handles_at = entry.handles?;
        let handle_bits = raw.len().checked_mul(8)?.checked_sub(handles_at)?;
        let mut out = Vec::with_capacity(raw.len() + 8);
        super::bits::push_modular_char(&mut out, handle_bits as i64, false);
        out.extend_from_slice(raw);
        Some(out)
    } else {
        Some(raw.to_vec())
    }
}

/// R2000（`AC1015`）の追記保存。元バイト列を 1 回だけ写し、変更・追加オブジェクトを末尾へ追記する。
#[allow(clippy::too_many_arguments)]
fn write_r2000_compact(
    file: &DwgFile,
    changes: &BTreeMap<usize, Vec<u8>>,
    removed_records: &BTreeSet<usize>,
    added: &[(u64, Vec<u8>, Option<u64>)],
    new_seed: Option<u64>,
    values: Values,
    cx: &mut Cx<'_>,
) -> Result<Vec<u8>, Error> {
    let work = (changes.len() + added.len() + file.entries.len()) as u64 + 1;
    cx.check(Kind::Work, work)
        .map_err(|stop| stopped(cx, stop))?;
    let extra_objects: u64 = changes
        .values()
        .map(|d| d.len() as u64 + 6)
        .chain(added.iter().map(|(_, d, _)| d.len() as u64 + 6))
        .fold(0u64, u64::saturating_add);
    cx.check(
        Kind::DecodedBytes,
        (file.src.len() as u64).saturating_add(extra_objects),
    )
    .map_err(|stop| stopped(cx, stop))?;

    let mut out = Vec::with_capacity(
        file.src
            .len()
            .saturating_add(usize::try_from(extra_objects).unwrap_or(0)),
    );
    out.extend_from_slice(&file.src);

    let header_at = file
        .locators
        .iter()
        .find(|l| l.number == header::NUMBER && l.size > 0)
        .map(|l| l.seeker as usize);
    let release = file.release;
    let rewritten = rewrite_header(&mut out, header_at, release, new_seed, values, cx)?;
    let mut moved_header = None;
    if let Some((span, section)) = rewritten {
        if section.len() == span.len() {
            edit::put(&mut out, span.start, &section).ok_or(Error::Rejected)?;
        } else {
            moved_header = Some(section);
        }
    }
    if let Some(value) = new_seed {
        let span = |l: &super::Locator| {
            l.seeker as usize..(l.seeker as usize).saturating_add(l.size as usize)
        };
        let head_end = LOCATORS_START + file.locators.len() * LOCATOR_SIZE + 2 + 16;
        if let Some(range) = file
            .locators
            .iter()
            .find(|l| l.number == AUX_NUMBER)
            .map(span)
            .filter(|range| {
                range.start >= head_end
                    && file.locators.iter().all(|l| {
                        let other = span(l);
                        l.number == AUX_NUMBER
                            || l.size == 0
                            || other.end <= range.start
                            || range.end <= other.start
                    })
            })
            && let Some(aux) = out.get_mut(range)
        {
            let _ = set_aux_handle_seed(aux, release, value);
        }
    }

    let mut new_offsets: BTreeMap<usize, usize> = BTreeMap::new();
    for (&rec, data) in changes {
        let Some(entry) = file.entries.get(rec) else {
            return Err(Error::Rejected);
        };
        let pushed = push_object(&mut out, entry.handle, data, release).ok_or(Error::Rejected)?;
        new_offsets.insert(rec, pushed.span.start);
    }
    let mut added_entries: Vec<(u64, usize)> = Vec::with_capacity(added.len());
    for (handle, data, _) in added {
        let pushed = push_object(&mut out, *handle, data, release).ok_or(Error::Rejected)?;
        added_entries.push((*handle, pushed.span.start));
    }

    let mut locators = file.locators.clone();
    if let Some(section) = moved_header {
        cx.check(Kind::DecodedBytes, section.len() as u64)
            .map_err(|stop| stopped(cx, stop))?;
        let at = out.len();
        out.extend_from_slice(&section);
        let (Ok(seeker), Ok(size)) = (u32::try_from(at), u32::try_from(section.len())) else {
            return Err(invalid(cx, "header variables", at..out.len()));
        };
        set_locator(&mut out, &mut locators, header::NUMBER, seeker, size)
            .ok_or_else(|| invalid(cx, "header", 0..at))?;
    }

    let map_start = out.len();
    append_object_map(
        &mut out,
        &file.entries,
        &new_offsets,
        removed_records,
        &added_entries,
        cx,
    )?;
    let map_size = out.len() - map_start;
    cx.check(Kind::DecodedBytes, map_size as u64)
        .map_err(|stop| stopped(cx, stop))?;
    let at = out.len();
    let (Ok(seeker), Ok(size)) = (u32::try_from(map_start), u32::try_from(map_size)) else {
        return Err(invalid(cx, "object-map", map_start..at));
    };
    if !locators.iter().any(|l| l.number == OBJECT_MAP_NUMBER) {
        return Err(invalid(cx, "object-map", 0..at));
    }
    set_locator(&mut out, &mut locators, OBJECT_MAP_NUMBER, seeker, size)
        .ok_or_else(|| invalid(cx, "header", 0..at))?;
    cx.check(Kind::Work, 0).map_err(|stop| stopped(cx, stop))?;
    Ok(out)
}

/// R2004〜R2018 の追記・ページ流用保存。未変更セクションと `AcDb:AcDbObjects` の先頭フルページを
/// 無再圧縮で流用し、追記分が掛かる末尾ページと更新セクションだけを高速圧縮する。
#[allow(clippy::too_many_arguments)]
fn write_r2004_compact(
    file: &DwgFile,
    container: &r2004::Container,
    changes: &BTreeMap<usize, Vec<u8>>,
    removed_records: &BTreeSet<usize>,
    added: &[(u64, Vec<u8>, Option<u64>)],
    new_seed: Option<u64>,
    values: Values,
    cx: &mut Cx<'_>,
) -> Result<Vec<u8>, Error> {
    let objects_changed = !changes.is_empty() || !added.is_empty();
    let handles_changed = objects_changed || !removed_records.is_empty();
    let header_changed = new_seed.is_some() || values.any();
    let work = (changes.len()
        + added.len()
        + if handles_changed {
            file.entries.len()
        } else {
            0
        }) as u64
        + 1;
    cx.check(Kind::Work, work)
        .map_err(|stop| stopped(cx, stop))?;

    let release = file.release;
    let orig_objects_len = container
        .section(R2004_SECTIONS[3])
        .ok_or_else(|| invalid(cx, "section", 0..6))?
        .len();

    let extra_objects: u64 = changes
        .values()
        .map(|d| d.len() as u64 + 6)
        .chain(added.iter().map(|(_, d, _)| d.len() as u64 + 6))
        .fold(0u64, u64::saturating_add);
    if objects_changed {
        cx.check(Kind::DecodedBytes, extra_objects)
            .map_err(|stop| stopped(cx, stop))?;
    }
    let mut appended_objects = Vec::with_capacity(usize::try_from(extra_objects).unwrap_or(0));
    let mut new_offsets: BTreeMap<usize, usize> = BTreeMap::new();
    for (&rec, data) in changes {
        let Some(entry) = file.entries.get(rec) else {
            return Err(Error::Rejected);
        };
        let Some(obj_offset) = orig_objects_len.checked_add(appended_objects.len()) else {
            return Err(Error::Rejected);
        };
        push_object(&mut appended_objects, entry.handle, data, release).ok_or(Error::Rejected)?;
        new_offsets.insert(rec, obj_offset);
    }
    let mut added_entries: Vec<(u64, usize)> = Vec::with_capacity(added.len());
    for (handle, data, _) in added {
        let Some(obj_offset) = orig_objects_len.checked_add(appended_objects.len()) else {
            return Err(Error::Rejected);
        };
        push_object(&mut appended_objects, *handle, data, release).ok_or(Error::Rejected)?;
        added_entries.push((*handle, obj_offset));
    }

    // ヘッダーの変数と補助ヘッダーは、変更があるときだけ小セクションを写して直す
    let mut new_header = None;
    if header_changed {
        let base_head = container
            .section(R2004_SECTIONS[0])
            .ok_or_else(|| invalid(cx, "section", 0..6))?;
        cx.check(Kind::DecodedBytes, base_head.len() as u64)
            .map_err(|stop| stopped(cx, stop))?;
        let mut head = base_head.to_vec();
        if let Some((span, section)) =
            rewrite_header(&mut head, Some(0), release, new_seed, values, cx)?
        {
            if section.len() == span.len() {
                edit::put(&mut head, span.start, &section).ok_or(Error::Rejected)?;
            } else {
                head.splice(span, section);
            }
        }
        new_header = Some(head);
    }
    let mut new_aux = None;
    if let Some(value) = new_seed
        && let Some(base_aux) = container.section(AUX_HEADER)
    {
        let mut aux = base_aux.to_vec();
        if set_aux_handle_seed(&mut aux, release, value).is_some() {
            cx.check(Kind::DecodedBytes, aux.len() as u64)
                .map_err(|stop| stopped(cx, stop))?;
            new_aux = Some(aux);
        }
    }

    let mut new_handles = Vec::new();
    if handles_changed {
        append_object_map(
            &mut new_handles,
            &file.entries,
            &new_offsets,
            removed_records,
            &added_entries,
            cx,
        )?;
        cx.check(Kind::DecodedBytes, new_handles.len() as u64)
            .map_err(|stop| stopped(cx, stop))?;
    }

    let mut updates: Vec<(&[u8], CompactSection<'_>)> = Vec::with_capacity(4);
    if objects_changed {
        updates.push((R2004_SECTIONS[3], CompactSection::Append(&appended_objects)));
    }
    if let Some(ref head) = new_header {
        updates.push((R2004_SECTIONS[0], CompactSection::Replace(head)));
    }
    if handles_changed {
        updates.push((R2004_SECTIONS[2], CompactSection::Replace(&new_handles)));
    }
    if let Some(ref aux) = new_aux {
        updates.push((AUX_HEADER, CompactSection::Replace(aux)));
    }

    let rebuilt = r2004::write_compact(&file.src, container, &updates, cx)?
        .ok_or_else(|| r2004::invalid(cx, "r2004 container", 0..file.src.len()))?;
    Ok(rebuilt)
}

/// 元の `entries` がハンドル昇順なら並び替えなしでマージしてマップを書き、
/// 非昇順（破損・fuzz 入力）のときだけ安定ソートへフォールバックする。
fn append_object_map(
    out: &mut Vec<u8>,
    base_entries: &[Entry],
    new_offsets: &BTreeMap<usize, usize>,
    removed: &BTreeSet<usize>,
    added: &[(u64, usize)],
    cx: &mut Cx<'_>,
) -> Result<(), Error> {
    let base_sorted = base_entries.windows(2).all(|pair| match pair {
        [left, right] => left.handle <= right.handle,
        _ => true,
    });
    if base_sorted {
        let mut added_sorted = added.to_vec();
        added_sorted.sort_by_key(|&(handle, _)| handle);
        let base_iter = base_entries.iter().enumerate().filter_map(|(rec, entry)| {
            if removed.contains(&rec) {
                return None;
            }
            let offset = new_offsets.get(&rec).copied().unwrap_or(entry.span.start);
            Some((entry.handle, offset))
        });
        let merged = SortedMerge {
            base: base_iter.peekable(),
            added: added_sorted.into_iter().peekable(),
        };
        push_object_map_sorted(out, merged);
        return Ok(());
    }

    let count = base_entries.len().saturating_add(added.len());
    cx.check(Kind::DecodedBytes, (count as u64).saturating_mul(16))
        .map_err(|stop| stopped(cx, stop))?;
    let mut order: Vec<(u64, usize)> = Vec::with_capacity(count);
    for (rec, entry) in base_entries.iter().enumerate() {
        if !removed.contains(&rec) {
            let offset = new_offsets.get(&rec).copied().unwrap_or(entry.span.start);
            order.push((entry.handle, offset));
        }
    }
    order.extend_from_slice(added);
    order.sort_by_key(|&(handle, _)| handle);
    push_object_map_sorted(out, order);
    Ok(())
}

struct SortedMerge<I: Iterator<Item = (u64, usize)>, J: Iterator<Item = (u64, usize)>> {
    base: core::iter::Peekable<I>,
    added: core::iter::Peekable<J>,
}

impl<I: Iterator<Item = (u64, usize)>, J: Iterator<Item = (u64, usize)>> Iterator
    for SortedMerge<I, J>
{
    type Item = (u64, usize);

    fn next(&mut self) -> Option<Self::Item> {
        match (self.base.peek(), self.added.peek()) {
            (Some(&(bh, _)), Some(&(ah, _))) => {
                if bh <= ah {
                    self.base.next()
                } else {
                    self.added.next()
                }
            }
            (Some(_), None) => self.base.next(),
            (None, Some(_)) => self.added.next(),
            (None, None) => None,
        }
    }
}

#[cfg(all(test, feature = "drawing"))]
mod tests {
    use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits, Ref, Stop, codes};
    use zumen_drawing::{
        Affine, Changes, Color, ColorCode, ColorSystem, Edit, Element, Inherit, Layer, LayerId,
        LayerState, LayerStyle, ModelPoint, Placed, Position, Restyle, Seen, Shape, Style, id,
    };
    use zumen_sdk::{Codec, Error, Lift};

    use crate::{AcadLive, Dwg, SourceLayout};

    fn fresh_cx<T>(run: impl FnOnce(&mut Cx<'_>) -> T) -> (T, Diagnostics, Vec<u64>) {
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let result = run(&mut Cx::new(&mut budget, &mut diag, &cancel));
        let used = Kind::ALL
            .iter()
            .map(|&k| budget.used(k))
            .collect::<Vec<_>>();
        (result, diag, used)
    }

    fn ids_and_hashes(drawing: &zumen_drawing::Drawing2D) -> Vec<(String, zumen_drawing::Hash)> {
        let mut out = Vec::new();
        let _: Result<(), core::convert::Infallible> =
            id::each_element(drawing, |_, name, elem| {
                out.push((name, elem.hash()));
                Ok(())
            });
        out
    }

    fn strip_bytes(source: &mut Ref) {
        let mut next = Ref::default();
        if let Some(id) = source.id() {
            next = next.with_id(id);
        }
        if let Some(record) = source.record() {
            next = next.with_record(record);
        }
        if let Some(key) = source.key() {
            next = next.with_key(key);
        }
        *source = next;
    }

    fn without_byte_offsets(mut drawing: zumen_drawing::Drawing2D) -> zumen_drawing::Drawing2D {
        for space in &mut drawing.spaces {
            for el in &mut space.elements {
                strip_bytes(&mut el.source);
            }
        }
        for sheet in &mut drawing.sheets {
            strip_bytes(&mut sheet.source);
            for el in &mut sheet.elements {
                strip_bytes(&mut el.source);
            }
            for view in &mut sheet.views {
                strip_bytes(&mut view.source);
            }
        }
        for layer in &mut drawing.layers {
            strip_bytes(&mut layer.source);
        }
        for lt in &mut drawing.line_types {
            strip_bytes(&mut lt.source);
        }
        for ds in &mut drawing.dimension_styles {
            strip_bytes(&mut ds.source);
        }
        for ts in &mut drawing.text_styles {
            strip_bytes(&mut ts.source);
        }
        for sym in &mut drawing.symbols {
            strip_bytes(&mut sym.source);
            for el in &mut sym.space.elements {
                strip_bytes(&mut el.source);
            }
        }
        drawing
    }

    /// 文書エンジンの図面モデルが、保存を読み直して変換した `model` と出所のバイト位置まで同じで、
    /// オブジェクトの診断と変換の診断を続けたものが、読み直しの診断 `diag` と同じこと
    fn assert_reads_back(
        live: &AcadLive,
        model: &zumen_drawing::Drawing2D,
        diag: &Diagnostics,
        label: &str,
    ) {
        let (objects, _, _) = fresh_cx(|cx| live.dwg_object_diagnostics(cx));
        let (drawing, lifted, _) = fresh_cx(|cx| live.drawing(cx));
        assert_eq!(
            drawing.as_ref().ok(),
            Some(model),
            "{label}: live model mismatch"
        );
        assert!(objects.is_ok(), "{label}: live object diagnostics failed");
        let mut got = objects.unwrap_or_default();
        got.extend(lifted.iter().cloned());
        assert_eq!(
            got,
            diag.iter().cloned().collect::<Vec<_>>(),
            "{label}: live diagnostics mismatch"
        );
    }

    fn first_movable(drawing: &zumen_drawing::Drawing2D) -> Option<(Seen, LayerId)> {
        let mut found = None;
        let _: Result<(), core::convert::Infallible> =
            id::each_element(drawing, |pos, name, elem| {
                if found.is_none()
                    && matches!(pos, Position::Model { .. })
                    && let id::Found::Model(el) = elem
                    && matches!(
                        el.shape,
                        Shape::Line { .. }
                            | Shape::Circle { .. }
                            | Shape::Point(_)
                            | Shape::Polyline(_)
                    )
                {
                    found = Some((
                        Seen {
                            id: name,
                            hash: elem.hash(),
                        },
                        el.layer,
                    ));
                }
                Ok(())
            });
        found
    }

    #[test]
    fn compact_save_matches_full_save_across_releases_and_budget_boundaries() {
        let samples = [
            (
                "r2000",
                include_bytes!("../../../../samples/dwg/zumen-layout-r2000.dwg").as_slice(),
            ),
            (
                "r2004",
                include_bytes!("../../../../samples/dwg/zumen-arcdim-r2004.dwg").as_slice(),
            ),
            (
                "r2013",
                include_bytes!("../../../../samples/dwg/zumen-xclip-r2013.dwg").as_slice(),
            ),
            (
                "r2018",
                include_bytes!("../../../../samples/dwg/zumen-arcdim-r2018.dwg").as_slice(),
            ),
        ];

        for (label, bytes) in samples {
            let mut live_1t = fresh_cx(|cx| AcadLive::open_with_threads(bytes, 1, cx))
                .0
                .unwrap();
            let mut live_4t = fresh_cx(|cx| AcadLive::open_with_threads(bytes, 4, cx))
                .0
                .unwrap();

            // 無変更時は元バイト列と完全一致
            let unchanged = fresh_cx(|cx| live_1t.save_compact(cx)).0.unwrap();
            assert_eq!(unchanged, bytes, "{label}: unchanged save_compact mismatch");

            let initial = fresh_cx(|cx| live_1t.drawing(cx)).0.unwrap();
            let (target, layer) = first_movable(&initial).expect("movable entity");

            // 1. 移動 2 回 + 属性変更 + 線分追加 + 画層追加
            let step1 = Changes {
                document: None,
                edits: vec![Edit::Transform {
                    target: target.clone(),
                    transform: Affine::translation(1.5, -2.25),
                }],
            };
            let applied1 = fresh_cx(|cx| live_1t.apply(&step1, cx)).0.unwrap();
            let _ = fresh_cx(|cx| live_4t.apply(&step1, cx)).0.unwrap();
            let seen1 = Seen {
                id: applied1[0].id.clone().unwrap(),
                hash: applied1[0].hash.unwrap(),
            };

            let space = initial.spaces[0].id;
            let step2 = Changes {
                document: None,
                edits: vec![
                    Edit::Transform {
                        target: seen1.clone(),
                        transform: Affine::translation(-0.5, 3.0),
                    },
                    Edit::Add {
                        place: id::space(space),
                        element: Box::new(Placed::Model(Element {
                            layer,
                            style: Style {
                                color: Inherit::Own(Color {
                                    code: Some(ColorCode {
                                        system: ColorSystem::Aci,
                                        value: 3,
                                    }),
                                    rgb: None,
                                }),
                                line_type: Inherit::Layer,
                                line_type_scale: 1.0,
                                line_weight: Some(Inherit::Layer),
                                transparency: Inherit::Layer,
                            },
                            shape: Shape::Line {
                                start: ModelPoint {
                                    space,
                                    x: 1.0,
                                    y: 2.0,
                                },
                                end: ModelPoint {
                                    space,
                                    x: 11.0,
                                    y: 12.0,
                                },
                            },
                            source: Ref::default(),
                        })),
                    },
                    Edit::Add {
                        place: id::space(space),
                        element: Box::new(Placed::Model(Element {
                            layer,
                            style: Style {
                                color: Inherit::Own(Color {
                                    code: Some(ColorCode {
                                        system: ColorSystem::Aci,
                                        value: 1,
                                    }),
                                    rgb: None,
                                }),
                                line_type: Inherit::Layer,
                                line_type_scale: 1.0,
                                line_weight: Some(Inherit::Layer),
                                transparency: Inherit::Layer,
                            },
                            shape: Shape::Circle {
                                center: ModelPoint {
                                    space,
                                    x: 5.0,
                                    y: 6.0,
                                },
                                radius: zumen_drawing::Length::Model(zumen_drawing::ModelLength {
                                    space,
                                    value: 2.5,
                                }),
                            },
                            source: Ref::default(),
                        })),
                    },
                ],
            };
            let (applied2, diag2, _) = fresh_cx(|cx| live_1t.apply(&step2, cx));
            let applied2 = applied2.unwrap_or_else(|e| panic!("{label} step2: {e:?} {diag2:?}"));
            let _ = fresh_cx(|cx| live_4t.apply(&step2, cx)).0.unwrap();
            let seen2 = Seen {
                id: applied2[0].id.clone().unwrap(),
                hash: applied2[0].hash.unwrap(),
            };
            let added_circle = Seen {
                id: applied2[2].id.clone().unwrap(),
                hash: applied2[2].hash.unwrap(),
            };
            let step3 = Changes {
                document: None,
                edits: vec![
                    Edit::Restyle {
                        target: seen2,
                        style: Restyle {
                            color: Some(Inherit::Own(Color {
                                code: Some(ColorCode {
                                    system: ColorSystem::Aci,
                                    value: 5,
                                }),
                                rgb: None,
                            })),
                            ..Restyle::default()
                        },
                    },
                    Edit::Remove {
                        target: added_circle,
                    },
                ],
            };
            let _ = fresh_cx(|cx| live_1t.apply(&step3, cx)).0.unwrap();
            let _ = fresh_cx(|cx| live_4t.apply(&step3, cx)).0.unwrap();
            // 表コントロールの追加も対応する図面では続けて検証する
            let add_layer = Changes {
                document: None,
                edits: vec![Edit::AddLayer {
                    layer: Box::new(Layer {
                        id: LayerId(0),
                        name: "COMPACT_TEST".to_owned(),
                        style: Some(LayerStyle {
                            color: Some(Color {
                                code: Some(ColorCode {
                                    system: ColorSystem::Aci,
                                    value: 7,
                                }),
                                rgb: None,
                            }),
                            line_type: initial.line_types.first().map(|lt| lt.id),
                            line_weight: None,
                            transparency: None,
                        }),
                        state: Some(LayerState {
                            visible: true,
                            printable: true,
                            editable: true,
                            frozen: false,
                        }),
                        follows_placement: false,
                        description: None,
                        source: Ref::default(),
                    }),
                }],
            };
            if fresh_cx(|cx| live_1t.apply(&add_layer, cx)).0.is_ok() {
                let _ = fresh_cx(|cx| live_4t.apply(&add_layer, cx)).0.unwrap();
            }

            let full_bytes = fresh_cx(|cx| live_1t.save(cx)).0.unwrap();
            let (compact_1t, diag_1t, used_1t) = fresh_cx(|cx| live_1t.save_compact(cx));
            let compact_1t = compact_1t.unwrap();
            let (compact_4t, diag_4t, used_4t) = fresh_cx(|cx| live_4t.save_compact(cx));
            let compact_4t = compact_4t.unwrap();
            assert!(diag_1t.is_empty(), "{label}: {diag_1t:?}");
            assert_eq!(compact_1t, compact_4t, "{label}: 1T vs 4T compact bytes");
            assert_eq!(
                diag_1t.iter().cloned().collect::<Vec<_>>(),
                diag_4t.iter().cloned().collect::<Vec<_>>(),
                "{label}: 1T vs 4T diagnostics"
            );
            assert_eq!(used_1t, used_4t, "{label}: 1T vs 4T budget");

            // 全体保存と追記保存を再読し、モデル・ID・ハッシュ・診断の完全一致を確認
            let (full_model, full_diag, _) = fresh_cx(|cx| {
                let file = Dwg::read(&full_bytes, cx)?;
                file.lift(cx)
            });
            let (compact_model, compact_diag, _) = fresh_cx(|cx| {
                let file = Dwg::read(&compact_1t, cx)?;
                file.lift(cx)
            });
            let full_model = full_model.unwrap();
            let compact_model = compact_model.unwrap();
            assert_eq!(
                without_byte_offsets(compact_model.clone()),
                without_byte_offsets(full_model.clone()),
                "{label}: reloaded model mismatch"
            );
            assert_eq!(
                ids_and_hashes(&compact_model),
                ids_and_hashes(&full_model),
                "{label}: ids/hashes mismatch"
            );
            assert_eq!(
                compact_diag.iter().cloned().collect::<Vec<_>>(),
                full_diag.iter().cloned().collect::<Vec<_>>(),
                "{label}: diagnostics mismatch"
            );

            // 出所を合わせる保存を選ぶと、文書エンジンの図面モデルと診断の場所は、その保存を読み直したときと
            // バイト位置まで同じ。取り消し・やり直しのあとも保つ
            // R2000 と R2013 の見本では、2 つの保存で要素の出所のバイト位置が違う（ほかは同じ位置に並ぶ）
            if matches!(label, "r2000" | "r2013") {
                assert_ne!(
                    compact_model, full_model,
                    "{label}: byte offsets should differ"
                );
            }
            let mut sourced = live_1t.clone();
            for (layout, model, diag) in [
                (SourceLayout::Full, &full_model, &full_diag),
                (SourceLayout::Compact, &compact_model, &compact_diag),
            ] {
                sourced.set_source_layout(layout);
                assert_reads_back(&sourced, model, diag, &format!("{label} {layout:?}"));
            }
            assert_eq!(sourced.source_layout(), SourceLayout::Compact);
            assert!(fresh_cx(|cx| sourced.undo(cx)).0.unwrap());
            let undone = fresh_cx(|cx| sourced.save_compact(cx)).0.unwrap();
            let (undone_model, undone_diag, _) = fresh_cx(|cx| Dwg::read(&undone, cx)?.lift(cx));
            let undone_model = undone_model.unwrap();
            assert_reads_back(
                &sourced,
                &undone_model,
                &undone_diag,
                &format!("{label} undo"),
            );
            assert!(fresh_cx(|cx| sourced.redo(cx)).0.unwrap());
            assert_reads_back(
                &sourced,
                &compact_model,
                &compact_diag,
                &format!("{label} redo"),
            );

            // 追記保存した結果をさらに開き直して再編集・再追記保存できること
            let mut reopened = fresh_cx(|cx| AcadLive::open_with_threads(&compact_1t, 1, cx))
                .0
                .unwrap();
            let reopened_drawing = fresh_cx(|cx| reopened.drawing(cx)).0.unwrap();
            assert_eq!(
                reopened_drawing, compact_model,
                "{label}: live reopen mismatch"
            );
            let (target2, _) = first_movable(&reopened_drawing).unwrap();
            let step_again = Changes {
                document: None,
                edits: vec![Edit::Transform {
                    target: target2,
                    transform: Affine::translation(0.25, 0.5),
                }],
            };
            let _ = fresh_cx(|cx| reopened.apply(&step_again, cx)).0.unwrap();
            let second_compact = fresh_cx(|cx| reopened.save_compact(cx)).0.unwrap();
            let second_full = fresh_cx(|cx| reopened.save(cx)).0.unwrap();
            let m_c = fresh_cx(|cx| Dwg::read(&second_compact, cx)?.lift(cx))
                .0
                .unwrap();
            let m_f = fresh_cx(|cx| Dwg::read(&second_full, cx)?.lift(cx))
                .0
                .unwrap();
            assert_eq!(
                without_byte_offsets(m_c),
                without_byte_offsets(m_f),
                "{label}: second compact save mismatch"
            );

            // 有限予算・中断の原子性（状態を変えず、既定の停止診断を返す）
            for kind in [Kind::Work, Kind::DecodedBytes] {
                let needed = used_1t[kind as usize];
                assert!(needed > 0, "{label}: {kind:?} should be > 0");
                for available in [0, needed / 2, needed - 1] {
                    let mut budget =
                        Budget::new(Limits::default().with(kind, Limit::Finite(available)));
                    let mut diag = Diagnostics::new();
                    let cancel = CancelToken::new();
                    let res = live_1t.save_compact(&mut Cx::new(&mut budget, &mut diag, &cancel));
                    assert!(
                        matches!(res, Err(Error::Stopped(_))),
                        "{label}: {kind:?} {available}"
                    );
                    assert!(
                        diag.iter().any(|d| d.code() == kind.exceeded_code()),
                        "{label}: missing exceeded diagnostic for {kind:?}"
                    );
                }
            }
            let cancel = CancelToken::new();
            cancel.cancel();
            let mut budget = Budget::default();
            let mut diag = Diagnostics::new();
            assert_eq!(
                live_1t.save_compact(&mut Cx::new(&mut budget, &mut diag, &cancel)),
                Err(Error::Stopped(Stop::Cancelled))
            );
            assert_eq!(budget.used(Kind::Work), 0);
            assert_eq!(budget.used(Kind::DecodedBytes), 0);

            // 取り消しで元バイト列へ戻り、やり直しで追記保存が再現すること
            let before_undo = compact_1t;
            while fresh_cx(|cx| live_1t.undo(cx)).0.unwrap() {}
            assert_eq!(
                fresh_cx(|cx| live_1t.save_compact(cx)).0.unwrap(),
                bytes,
                "{label}: undo save_compact mismatch"
            );
            while fresh_cx(|cx| live_1t.redo(cx)).0.unwrap() {}
            assert_eq!(
                fresh_cx(|cx| live_1t.save_compact(cx)).0.unwrap(),
                before_undo,
                "{label}: redo save_compact mismatch"
            );
        }
    }

    #[test]
    fn compact_save_rejects_r2007_edits_and_preserves_unchanged() {
        // R2007（AC1021）は読み取り専用であり、変更付き save_compact は DWG_EDIT_UNSUPPORTED で拒む
        let mut r2007_stub = super::super::DwgFile {
            src: b"AC1021stub".to_vec(),
            release: super::super::Release::R2007,
            code_page: 30,
            locators: Vec::new(),
            container: None,
            r2007: None,
            classes: Vec::new(),
            entries: Vec::new(),
        };
        let unchanged = fresh_cx(|cx| {
            super::save_compact(
                &r2007_stub,
                |_| None,
                false,
                &std::collections::BTreeMap::new(),
                &std::collections::BTreeSet::new(),
                &std::collections::BTreeMap::new(),
                &[],
                &[],
                None,
                None,
                None,
                cx,
            )
        });
        assert_eq!(unchanged.0.unwrap(), r2007_stub.src);

        let (rejected, diag, _) = fresh_cx(|cx| {
            super::save_compact(
                &r2007_stub,
                |_| None,
                false,
                &std::collections::BTreeMap::new(),
                &std::collections::BTreeSet::new(),
                &std::collections::BTreeMap::new(),
                &[],
                &[],
                Some(0x100),
                None,
                None,
                cx,
            )
        });
        assert_eq!(rejected, Err(Error::Rejected));
        assert!(diag.iter().any(|d| d.code() == codes::DWG_EDIT_UNSUPPORTED));
        r2007_stub.src.clear();
    }
}
