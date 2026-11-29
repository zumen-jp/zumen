//! コーデックのテストのツール（決定 0017 のテストキット）。
//!
//! どれも、食い違いを人向けの文で返す。テストの側で `unwrap` する。予算は、[`stops_at_same_place`] と fuzz の関数
//! （[`survives`]・[`survives_lift`]・[`survives_with`] は [`fuzz_limits`]、[`survives_calls`] は
//! [`fuzz_call_limits`]）のほかは既定の上限を使う。

use std::collections::BTreeMap;

use zumen_base::{
    Budget, CancelToken, Cx, Diagnostic, Diagnostics, Kind, Limit, Limits, Stop, codes,
};

use crate::{Apply, ByteRange, Codec, Error, FileModel, Lift, Lower, Lowered};

/// 既定の予算で読む。結果と、足された診断を返す
pub fn read<C: Codec>(src: &[u8]) -> (Result<C::File, Error>, Vec<Diagnostic>) {
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let result = C::read(src, &mut Cx::new(&mut budget, &mut diag, &cancel));
    (result, diag.into_vec())
}

/// 既定の予算で書く
pub fn write<C: Codec>(file: &C::File) -> Result<Vec<u8>, String> {
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut out = Vec::new();
    C::write(
        file,
        &mut out,
        &mut Cx::new(&mut budget, &mut diag, &cancel),
    )
    .map_err(|e| format!("書けない: {e:?}（診断: {:?}）", diag.into_vec()))?;
    Ok(out)
}

fn read_ok<C: Codec>(src: &[u8]) -> Result<C::File, String> {
    match read::<C>(src) {
        (Ok(file), _) => Ok(file),
        (Err(e), diag) => Err(format!("読めない: {e:?}（診断: {diag:?}）")),
    }
}

/// 読んで、変えずに書くと、元のバイト列と一致する（L1 の往復）
pub fn roundtrip<C: Codec>(src: &[u8]) -> Result<(), String> {
    let out = write::<C>(&read_ok::<C>(src)?)?;
    if out == src {
        return Ok(());
    }
    let at = out
        .iter()
        .zip(src)
        .position(|(a, b)| a != b)
        .unwrap_or(out.len().min(src.len()));
    Err(format!(
        "書いたバイト列が元と違う（先頭から {at} バイトの所。元は {} バイト、書いたものは {} バイト）",
        src.len(),
        out.len()
    ))
}

/// レコードの元のバイト範囲が、重ならずに順に並び、入力の中に収まる
pub fn records_in_order<C: Codec>(src: &[u8]) -> Result<(), String> {
    let file = read_ok::<C>(src)?;
    let mut end = 0;
    for index in 0..file.record_count() {
        let record = file
            .record(index)
            .ok_or_else(|| format!("{index} 番目のレコードを辿れない"))?;
        let bytes = record
            .bytes
            .ok_or_else(|| format!("読んだ {index} 番目のレコードに、元のバイト範囲がない"))?;
        if bytes.start < end || bytes.end < bytes.start || bytes.end > src.len() as u64 {
            return Err(format!(
                "{index} 番目のレコードの範囲 {}..{} が、前のレコードと重なるか、入力の外にある",
                bytes.start, bytes.end
            ));
        }
        end = bytes.end;
    }
    Ok(())
}

/// 2 回読むと、同じレコードと同じ診断になる（決定 0007）
pub fn deterministic<C: Codec>(src: &[u8]) -> Result<(), String> {
    let (first, first_diag) = read::<C>(src);
    let (second, second_diag) = read::<C>(src);
    if first_diag != second_diag {
        return Err("2 回の読み込みで、診断が違う".to_string());
    }
    match (first, second) {
        (Ok(a), Ok(b)) => {
            let same = a.record_count() == b.record_count()
                && (0..a.record_count()).all(|i| a.record(i) == b.record(i));
            if same {
                Ok(())
            } else {
                Err("2 回の読み込みで、レコードが違う".to_string())
            }
        }
        (Err(a), Err(b)) if a == b => Ok(()),
        _ => Err("2 回の読み込みで、成否が違う".to_string()),
    }
}

/// `edit` が成功し、書いたものを読み直すと、変えていないレコードが元のバイトのまま、同じ順に残る
pub fn edit_keeps_untouched_records<C: Codec>(
    src: &[u8],
    edit: impl FnOnce(&mut C::File, &mut Cx) -> Result<(), Error>,
) -> Result<(), String> {
    let mut file = read_ok::<C>(src)?;
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    edit(&mut file, &mut Cx::new(&mut budget, &mut diag, &cancel))
        .map_err(|e| format!("変更できない: {e:?}（診断: {:?}）", diag.into_vec()))?;
    let out = write::<C>(&file)?;
    let reread = read_ok::<C>(&out)?;
    if reread.record_count() != file.record_count() {
        return Err(format!(
            "書いたものを読み直すと、レコードの数が {} から {} に変わる",
            file.record_count(),
            reread.record_count()
        ));
    }
    let mut touched = 0;
    for index in 0..file.record_count() {
        let before = file.record(index).and_then(|r| r.bytes);
        let after = reread.record(index).and_then(|r| r.bytes);
        let Some(before) = before else {
            touched += 1;
            continue;
        };
        if slice(src, before) != after.and_then(|a| slice(&out, a)) {
            return Err(format!(
                "変えていない {index} 番目のレコードのバイトが変わる"
            ));
        }
    }
    if touched == 0 {
        return Err("変更したレコードがない".to_string());
    }
    Ok(())
}

/// `edit` が失敗し、ファイルモデルを書くと元のバイト列のままで、元のバイト範囲を持たないレコードもない
pub fn failed_edit_changes_nothing<C: Codec>(
    src: &[u8],
    edit: impl FnOnce(&mut C::File, &mut Cx) -> Result<(), Error>,
) -> Result<Vec<Diagnostic>, String> {
    let mut file = read_ok::<C>(src)?;
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    if edit(&mut file, &mut Cx::new(&mut budget, &mut diag, &cancel)).is_ok() {
        return Err("失敗するはずの変更が成功した".to_string());
    }
    if let Some(index) =
        (0..file.record_count()).find(|&i| file.record(i).is_some_and(|r| r.bytes.is_none()))
    {
        return Err(format!(
            "失敗した変更の後に、{index} 番目のレコードが変わっている"
        ));
    }
    if write::<C>(&file)? != src {
        return Err("失敗した変更の後に書くと、元のバイト列と違う".to_string());
    }
    Ok(diag.into_vec())
}

fn slice(src: &[u8], range: ByteRange) -> Option<&[u8]> {
    src.get(usize::try_from(range.start).ok()?..usize::try_from(range.end).ok()?)
}

/// 予算で止めると、同じ作業量で同じ所で止まる（決定 0010）。既定の予算で読んだときのレコードの数の半分を
/// 上限にして 2 回読み、どちらも同じ理由で止まり、同じ診断と同じ使った量になることを確かめる。レコードを 2 つ
/// より少なく数える入力では、止めずに 2 回読んで同じになることだけを確かめる
pub fn stops_at_same_place<C: Codec>(src: &[u8]) -> Result<(), String> {
    let full = limited(src, Limits::default(), C::read);
    let records = full.used.get(&Kind::Records).copied().unwrap_or(0);
    let limits = if records < 2 {
        Limits::default()
    } else {
        Limits::default().with(Kind::Records, Limit::Finite(records / 2))
    };
    let first = limited(src, limits, C::read);
    let second = limited(src, limits, C::read);
    if records >= 2 && first.stopped.is_none() {
        return Err(format!(
            "レコードの上限 {} で止まらなかった（既定の予算で {records} 数えた）",
            records / 2
        ));
    }
    if first != second {
        return Err(format!(
            "同じ上限で 2 回読むと結果が違う（1 回目: {first:?}、2 回目: {second:?}）"
        ));
    }
    Ok(())
}

/// 上限を決めて読んだ結果。比べられるように、止まった理由・診断・使った量だけを持つ
#[derive(Debug, PartialEq)]
struct Limited {
    read: bool,
    stopped: Option<Stop>,
    diagnostics: Vec<Diagnostic>,
    used: BTreeMap<Kind, u64>,
}

fn limited<T>(
    src: &[u8],
    limits: Limits,
    run: impl FnOnce(&[u8], &mut Cx) -> Result<T, Error>,
) -> Limited {
    let mut budget = Budget::new(limits);
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let result = run(src, &mut Cx::new(&mut budget, &mut diag, &cancel));
    let read = result.is_ok();
    let stopped = match result {
        Err(Error::Stopped(stop)) => Some(stop),
        _ => None,
    };
    let used = Kind::ALL
        .iter()
        .map(|kind| (*kind, budget.used(*kind)))
        .collect();
    Limited {
        read,
        stopped,
        diagnostics: diag.into_vec(),
        used,
    }
}

/// 同じバイト列から、記録した一覧と同じ ID が出る（ID の契約テスト）。`ids` は、バイト列を読んで ID の一覧を
/// 作る関数で、2 回呼んで同じになることも確かめる。`recorded` は 1 行に 1 つの ID で、空の行は飛ばす。ID を
/// 変えるときは、schema/README.md の「ID と編集の前提条件」に従う
pub fn ids_match(
    src: &[u8],
    recorded: &str,
    mut ids: impl FnMut(&[u8]) -> Result<Vec<String>, String>,
) -> Result<(), String> {
    let found = ids(src)?;
    if ids(src)? != found {
        return Err("同じバイト列から 2 回作った ID の一覧が違う".to_string());
    }
    let expected: Vec<&str> = recorded
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if let Some(at) = found
        .iter()
        .zip(&expected)
        .position(|(found, expected)| found != expected)
    {
        return Err(format!(
            "{at} 番目の ID が記録と違う（記録: {:?}、作った ID: {:?}）",
            expected.get(at),
            found.get(at)
        ));
    }
    if found.len() != expected.len() {
        return Err(format!(
            "ID の数が記録と違う（記録: {}、作った ID: {}）",
            expected.len(),
            found.len()
        ));
    }
    Ok(())
}

/// 既定の予算で、領域モデル `M` からファイルへ書き出す（[`Lower::lower`]）。結果と、足された診断を返す
pub fn lower<C, M>(
    model: &M,
    detail_limit: u64,
) -> (Result<Lowered<C::File>, Error>, Vec<Diagnostic>)
where
    C: Lower<M>,
{
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let result = C::lower(
        model,
        detail_limit,
        &mut Cx::new(&mut budget, &mut diag, &cancel),
    );
    (result, diag.into_vec())
}

/// 領域モデル `model` を書き出し、読み直して領域モデルへ戻したものが等価であることを確かめる
/// （L2 の `lower` → `read` → `lift` 往復、決定 0017）。
///
/// 同じ入力を 2 回書き出してバイト列・要素数・忠実度報告・診断が一致すること、`detail_limit = 0` でも
/// 集計・出力バイト列・診断が変わらないこと、書き出したバイト列の L1 往復（[`roundtrip`]）が通ることも確かめる
pub fn lower_model_roundtrip<C, M>(
    model: &M,
    detail_limit: u64,
    equivalent: impl Fn(&M, &M) -> Result<(), String>,
) -> Result<Lowered<C::File>, String>
where
    C: Lower<M>,
    C::File: Lift<M>,
{
    let (first, first_diag) = lower::<C, M>(model, detail_limit);
    let first = first.map_err(|e| format!("書き出せない: {e:?}（診断: {first_diag:?}）"))?;
    let (second, second_diag) = lower::<C, M>(model, detail_limit);
    let second = second.map_err(|e| format!("2 回目の書き出しに失敗: {e:?}"))?;
    if first_diag != second_diag {
        return Err("2 回の書き出しで、診断が違う".to_string());
    }
    if first.bytes != second.bytes
        || first.elements != second.elements
        || first.report != second.report
    {
        return Err("2 回の書き出しで、出力バイト列・要素数・忠実度報告が違う".to_string());
    }
    // 忠実度報告の整合
    if (first.report.details.len() as u64) > detail_limit {
        return Err(format!(
            "明細の件数 {} が上限 {detail_limit} を超えている",
            first.report.details.len()
        ));
    }
    let expected_truncated = first.report.total > first.report.details.len() as u64;
    if first.report.truncated != expected_truncated {
        return Err(format!(
            "truncated ({}) が total ({}) と details ({}) に合わない",
            first.report.truncated,
            first.report.total,
            first.report.details.len()
        ));
    }
    let counted: u64 = first
        .report
        .counts
        .iter()
        .fold(0, |acc, row| acc.saturating_add(row.count));
    if counted != first.report.total {
        return Err(format!(
            "集計の件数合計 {counted} が total ({}) と合わない",
            first.report.total
        ));
    }
    let output_sum: u64 = first
        .report
        .counts
        .iter()
        .fold(0, |acc, row| acc.saturating_add(row.output_elements));
    if output_sum != first.elements {
        return Err(format!(
            "集計の出力要素数合計 {output_sum} が elements ({}) と合わない",
            first.elements
        ));
    }
    // detail_limit = 0 でも集計・バイト列・要素数・診断が変わらない
    let (summary, summary_diag) = lower::<C, M>(model, 0);
    let summary = summary.map_err(|e| {
        format!("detail_limit = 0 の書き出しに失敗: {e:?}（診断: {summary_diag:?}）")
    })?;
    if summary.bytes != first.bytes
        || summary.elements != first.elements
        || summary.report.total != first.report.total
        || summary.report.counts != first.report.counts
        || summary_diag != first_diag
    {
        return Err(
            "detail_limit を変えると、出力バイト列・要素数・集計・診断が変わる".to_string(),
        );
    }
    if !summary.report.details.is_empty() || summary.report.truncated != (summary.report.total > 0)
    {
        return Err("detail_limit = 0 の明細または truncated が不正".to_string());
    }
    // L1 の整合と往復
    let written = write::<C>(&first.file)?;
    if written != first.bytes {
        return Err("Lowered::file を書き出したバイト列が Lowered::bytes と一致しない".to_string());
    }
    roundtrip::<C>(&first.bytes)?;
    // 読み直して L2 へ戻し、元のモデルとの等価を確かめる
    let reopened = read_ok::<C>(&first.bytes)?;
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let after = reopened
        .lift(&mut Cx::new(&mut budget, &mut diag, &cancel))
        .map_err(|e| {
            format!(
                "書き出し後の lift に失敗: {e:?}（診断: {:?}）",
                diag.into_vec()
            )
        })?;
    equivalent(model, &after)?;
    Ok(first)
}

/// 入力バイト列を読み、`lift` → `lower` → `read` → `lift` で元の領域モデルと等価になることを確かめる
/// （決定 0017 の L2 往復テスト）
pub fn lower_roundtrip<C, M>(
    src: &[u8],
    detail_limit: u64,
    equivalent: impl Fn(&M, &M) -> Result<(), String>,
) -> Result<Lowered<C::File>, String>
where
    C: Lower<M>,
    C::File: Lift<M>,
{
    let file = read_ok::<C>(src)?;
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let before = file
        .lift(&mut Cx::new(&mut budget, &mut diag, &cancel))
        .map_err(|e| {
            format!(
                "元の入力の lift に失敗: {e:?}（診断: {:?}）",
                diag.into_vec()
            )
        })?;
    lower_model_roundtrip::<C, M>(&before, detail_limit, equivalent)
}

/// L1 の往復（読んで変えずに書く）の前後で、すべての ID が変わらないことを確かめる（ID の契約テスト）
pub fn ids_preserved_by_roundtrip<C: Codec>(
    src: &[u8],
    mut ids: impl FnMut(&[u8]) -> Result<Vec<String>, String>,
) -> Result<(), String> {
    let before = ids(src)?;
    if ids(src)? != before {
        return Err("同じバイト列から 2 回作った ID の一覧が違う".to_string());
    }
    let out = write::<C>(&read_ok::<C>(src)?)?;
    if out != src {
        return Err("L1 の往復でバイト列が変わった".to_string());
    }
    let after = ids(&out)?;
    if after != before {
        return Err(format!(
            "L1 の往復の前後で ID が変わった（前: {before:?}、後: {after:?}）"
        ));
    }
    Ok(())
}

/// [`ids_after_edit`] が返す、書き戻したバイト列と変更の適用結果
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edited<O> {
    /// 書き戻したバイト列
    pub bytes: Vec<u8>,
    /// [`Apply::apply`] が返した適用結果
    pub applied: O,
}

/// `changes` を当てて書いた結果が決定的に定まり、書き戻し後の ID が `expected_after` の規則に一致することを
/// 確かめる（変更後の ID 契約テスト）。書き戻したバイト列と [`Apply::Output`] を返す
pub fn ids_after_edit<C, Ch>(
    src: &[u8],
    changes: &Ch,
    expected_after: &str,
    mut ids: impl FnMut(&[u8]) -> Result<Vec<String>, String>,
) -> Result<Edited<<C::File as Apply<Ch>>::Output>, String>
where
    C: Codec,
    C::File: Apply<Ch>,
{
    let run = || {
        let mut file = read_ok::<C>(src)?;
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let applied = file.apply(changes, &mut Cx::new(&mut budget, &mut diag, &cancel));
        let diagnostics = diag.into_vec();
        let applied =
            applied.map_err(|e| format!("apply に失敗: {e:?}（診断: {diagnostics:?}）"))?;
        let bytes = write::<C>(&file)?;
        Ok::<_, String>((bytes, applied, diagnostics))
    };
    let (first_bytes, applied, first_diag) = run()?;
    let (second_bytes, _, second_diag) = run()?;
    if first_bytes != second_bytes || first_diag != second_diag {
        return Err("同じ変更を 2 回当てた結果（バイト列または診断）が一致しない".to_string());
    }
    ids_match(&first_bytes, expected_after, &mut ids)?;
    Ok(Edited {
        bytes: first_bytes,
        applied,
    })
}

/// 予算の検査で試す上限の並び。0..used の全域（32 以下）または境界と均等な点を返す
fn budget_samples(used: u64) -> Vec<u64> {
    if used == 0 {
        return Vec::new();
    }
    if used <= 32 {
        return (0..used).collect();
    }
    let step = usize::try_from((used / 24).max(1)).unwrap_or(usize::MAX);
    let mut samples: Vec<u64> = (0..used).step_by(step).collect();
    for boundary in [0, 1, used / 2, used - 1] {
        if boundary < used {
            samples.push(boundary);
        }
    }
    samples.sort_unstable();
    samples.dedup();
    samples
}

fn check_clean_file<C: Codec>(file: &C::File, src: &[u8], context: &str) -> Result<(), String> {
    if let Some(index) =
        (0..file.record_count()).find(|&i| file.record(i).is_some_and(|r| r.bytes.is_none()))
    {
        return Err(format!(
            "{context}: 中断・停止したのに {index} 番目のレコードが変更されている"
        ));
    }
    if write::<C>(file)? != src {
        return Err(format!(
            "{context}: 中断・停止した後に書き出すと元のバイト列と違う"
        ));
    }
    Ok(())
}

/// その場編集（[`Apply`]）と書き出し（[`Codec::write`]）の予算境界・中断原子性を確かめる（決定 0010・0017）。
///
/// - 事前にキャンセルしたとき、[`Error::Stopped`]（[`Stop::Cancelled`]）で失敗し、元のファイルモデルを変更せず、
///   `write` の出力バッファーにも部分出力を残さない。
/// - 既定の予算で消費したすべての予算単位について、0 から消費量未満の各境界で確実に
///   [`Stop::Exceeded`] で停止し、2 回実行して同じ停止理由・診断・消費量になり、元の文書と出力バッファーを汚さない
pub fn apply_atomic<C, Ch>(src: &[u8], changes: &Ch) -> Result<(), String>
where
    C: Codec,
    C::File: Apply<Ch>,
{
    // 基準実行: apply と write が成功し、それぞれ予算を消費することを確かめる
    let mut baseline_file = read_ok::<C>(src)?;
    let mut apply_budget = Budget::default();
    let mut apply_diag = Diagnostics::new();
    let cancel = CancelToken::new();
    baseline_file
        .apply(
            changes,
            &mut Cx::new(&mut apply_budget, &mut apply_diag, &cancel),
        )
        .map_err(|e| {
            format!(
                "基準の apply に失敗: {e:?}（診断: {:?}）",
                apply_diag.into_vec()
            )
        })?;
    let apply_used: Vec<(Kind, u64)> = Kind::ALL
        .iter()
        .copied()
        .map(|kind| (kind, apply_budget.used(kind)))
        .filter(|&(_, used)| used > 0)
        .collect();
    if apply_used.is_empty() {
        return Err("apply がどの予算単位も消費していない".to_string());
    }

    let mut write_budget = Budget::default();
    let mut write_diag = Diagnostics::new();
    let mut baseline_out = Vec::new();
    C::write(
        &baseline_file,
        &mut baseline_out,
        &mut Cx::new(&mut write_budget, &mut write_diag, &cancel),
    )
    .map_err(|e| {
        format!(
            "基準の write に失敗: {e:?}（診断: {:?}）",
            write_diag.into_vec()
        )
    })?;
    let write_used: Vec<(Kind, u64)> = Kind::ALL
        .iter()
        .copied()
        .map(|kind| (kind, write_budget.used(kind)))
        .filter(|&(_, used)| used > 0)
        .collect();
    if write_used.is_empty() {
        return Err("write がどの予算単位も消費していない".to_string());
    }

    // apply の事前キャンセル原子性
    {
        let mut file = read_ok::<C>(src)?;
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let cancelled = CancelToken::new();
        cancelled.cancel();
        let result = file.apply(changes, &mut Cx::new(&mut budget, &mut diag, &cancelled));
        if !matches!(result, Err(Error::Stopped(Stop::Cancelled))) {
            return Err(format!(
                "事前キャンセルした apply が Cancelled で止まらなかった: {:?}",
                result.err()
            ));
        }
        check_clean_file::<C>(&file, src, "apply キャンセル")?;
    }

    // apply の各予算境界での原子性と決定性
    for (kind, used) in apply_used {
        for limit in budget_samples(used) {
            let run_once = || -> Result<Limited, String> {
                let mut file = read_ok::<C>(src)?;
                let mut budget = Budget::new(Limits::default().with(kind, Limit::Finite(limit)));
                let mut diag = Diagnostics::new();
                let cancel = CancelToken::new();
                let result = file.apply(changes, &mut Cx::new(&mut budget, &mut diag, &cancel));
                let stopped = match result {
                    Err(Error::Stopped(stop)) => Some(stop),
                    Ok(_) => {
                        return Err(format!(
                            "apply が {kind:?} 上限 {limit}（基準 {used}）で止まらなかった"
                        ));
                    }
                    Err(other) => {
                        return Err(format!(
                            "apply が {kind:?} 上限 {limit} で Stopped でなく {other:?} を返した"
                        ));
                    }
                };
                if !matches!(stopped, Some(Stop::Exceeded(ex)) if ex.kind == kind) {
                    return Err(format!(
                        "apply が {kind:?} 上限 {limit} で別の理由 {stopped:?} で止まった"
                    ));
                }
                check_clean_file::<C>(&file, src, &format!("apply {kind:?}={limit}"))?;
                let diagnostics = diag.into_vec();
                if diagnostics
                    .iter()
                    .any(|d| d.code() == codes::INTERNAL_PANIC_CAUGHT)
                {
                    return Err(format!(
                        "apply {kind:?}={limit} で internal.panic.caught が出た"
                    ));
                }
                let recorded_used = Kind::ALL.iter().map(|k| (*k, budget.used(*k))).collect();
                Ok(Limited {
                    read: false,
                    stopped,
                    diagnostics,
                    used: recorded_used,
                })
            };
            let first = run_once()?;
            let second = run_once()?;
            if first != second {
                return Err(format!(
                    "apply の {kind:?} 上限 {limit} で 2 回の停止結果が違う（1 回目: {first:?}、2 回目: {second:?}）"
                ));
            }
        }
    }

    // write の事前キャンセル原子性（部分出力を残さない）
    {
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let cancelled = CancelToken::new();
        cancelled.cancel();
        let mut out = Vec::new();
        let result = C::write(
            &baseline_file,
            &mut out,
            &mut Cx::new(&mut budget, &mut diag, &cancelled),
        );
        if !matches!(result, Err(Error::Stopped(Stop::Cancelled))) {
            return Err(format!(
                "事前キャンセルした write が Cancelled で止まらなかった: {result:?}"
            ));
        }
        if !out.is_empty() {
            return Err(format!(
                "キャンセルした write が {} バイトの部分出力を残した",
                out.len()
            ));
        }
    }

    // write の各予算境界での原子性と決定性
    for (kind, used) in write_used {
        for limit in budget_samples(used) {
            let run_once = || -> Result<Limited, String> {
                let mut budget = Budget::new(Limits::default().with(kind, Limit::Finite(limit)));
                let mut diag = Diagnostics::new();
                let cancel = CancelToken::new();
                let mut out = Vec::new();
                let result = C::write(
                    &baseline_file,
                    &mut out,
                    &mut Cx::new(&mut budget, &mut diag, &cancel),
                );
                let stopped = match result {
                    Err(Error::Stopped(stop)) => Some(stop),
                    Ok(()) => {
                        return Err(format!(
                            "write が {kind:?} 上限 {limit}（基準 {used}）で止まらなかった"
                        ));
                    }
                    Err(other) => {
                        return Err(format!(
                            "write が {kind:?} 上限 {limit} で Stopped でなく {other:?} を返した"
                        ));
                    }
                };
                if !matches!(stopped, Some(Stop::Exceeded(ex)) if ex.kind == kind) {
                    return Err(format!(
                        "write が {kind:?} 上限 {limit} で別の理由 {stopped:?} で止まった"
                    ));
                }
                if !out.is_empty() {
                    return Err(format!(
                        "write が {kind:?} 上限 {limit} で {} バイトの部分出力を残した",
                        out.len()
                    ));
                }
                let diagnostics = diag.into_vec();
                if diagnostics
                    .iter()
                    .any(|d| d.code() == codes::INTERNAL_PANIC_CAUGHT)
                {
                    return Err(format!(
                        "write {kind:?}={limit} で internal.panic.caught が出た"
                    ));
                }
                let recorded_used = Kind::ALL.iter().map(|k| (*k, budget.used(*k))).collect();
                Ok(Limited {
                    read: false,
                    stopped,
                    diagnostics,
                    used: recorded_used,
                })
            };
            let first = run_once()?;
            let second = run_once()?;
            if first != second {
                return Err(format!(
                    "write の {kind:?} 上限 {limit} で 2 回の停止結果が違う（1 回目: {first:?}、2 回目: {second:?}）"
                ));
            }
        }
    }

    Ok(())
}

/// L2 からの変換書き出し（[`Lower::lower`]）の予算境界・中断原子性と決定性を確かめる（決定 0010・0017）。
///
/// - 事前にキャンセルしたとき、[`Error::Stopped`]（[`Stop::Cancelled`]）で失敗する。
/// - 既定の予算で消費したすべての予算単位について、0 から消費量未満の各境界で確実に
///   [`Stop::Exceeded`] で停止し、2 回実行して同じ停止理由・診断・消費量になる
pub fn lower_atomic<C, M>(model: &M, detail_limit: u64) -> Result<(), String>
where
    C: Lower<M>,
{
    let mut baseline_budget = Budget::default();
    let mut baseline_diag = Diagnostics::new();
    let cancel = CancelToken::new();
    C::lower(
        model,
        detail_limit,
        &mut Cx::new(&mut baseline_budget, &mut baseline_diag, &cancel),
    )
    .map_err(|e| {
        format!(
            "基準の lower に失敗: {e:?}（診断: {:?}）",
            baseline_diag.into_vec()
        )
    })?;
    let used_kinds: Vec<(Kind, u64)> = Kind::ALL
        .iter()
        .copied()
        .map(|kind| (kind, baseline_budget.used(kind)))
        .filter(|&(_, used)| used > 0)
        .collect();
    if used_kinds.is_empty() {
        return Err("lower がどの予算単位も消費していない".to_string());
    }

    // 事前キャンセル
    {
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let cancelled = CancelToken::new();
        cancelled.cancel();
        let result = C::lower(
            model,
            detail_limit,
            &mut Cx::new(&mut budget, &mut diag, &cancelled),
        );
        if !matches!(result, Err(Error::Stopped(Stop::Cancelled))) {
            return Err(format!(
                "事前キャンセルした lower が Cancelled で止まらなかった: {:?}",
                result.err()
            ));
        }
    }

    // 各予算境界での停止と決定性
    for (kind, used) in used_kinds {
        for limit in budget_samples(used) {
            let run_once = || -> Result<Limited, String> {
                let mut budget = Budget::new(Limits::default().with(kind, Limit::Finite(limit)));
                let mut diag = Diagnostics::new();
                let cancel = CancelToken::new();
                let result = C::lower(
                    model,
                    detail_limit,
                    &mut Cx::new(&mut budget, &mut diag, &cancel),
                );
                let stopped = match result {
                    Err(Error::Stopped(stop)) => Some(stop),
                    Ok(_) => {
                        return Err(format!(
                            "lower が {kind:?} 上限 {limit}（基準 {used}）で止まらなかった"
                        ));
                    }
                    Err(other) => {
                        return Err(format!(
                            "lower が {kind:?} 上限 {limit} で Stopped でなく {other:?} を返した"
                        ));
                    }
                };
                if !matches!(stopped, Some(Stop::Exceeded(ex)) if ex.kind == kind) {
                    return Err(format!(
                        "lower が {kind:?} 上限 {limit} で別の理由 {stopped:?} で止まった"
                    ));
                }
                let diagnostics = diag.into_vec();
                if diagnostics
                    .iter()
                    .any(|d| d.code() == codes::INTERNAL_PANIC_CAUGHT)
                {
                    return Err(format!(
                        "lower {kind:?}={limit} で internal.panic.caught が出た"
                    ));
                }
                let recorded_used = Kind::ALL.iter().map(|k| (*k, budget.used(*k))).collect();
                Ok(Limited {
                    read: false,
                    stopped,
                    diagnostics,
                    used: recorded_used,
                })
            };
            let first = run_once()?;
            let second = run_once()?;
            if first != second {
                return Err(format!(
                    "lower の {kind:?} 上限 {limit} で 2 回の停止結果が違う（1 回目: {first:?}、2 回目: {second:?}）"
                ));
            }
        }
    }

    Ok(())
}

/// [`survives`] と同じことを、読んで `lift` し `lower` するまでで確かめる。すべての段階が同じ予算を使う
pub fn survives_lower<C, M>(data: &[u8], detail_limit: u64) -> Result<(), String>
where
    C: Lower<M>,
    C::File: Lift<M>,
{
    survives_with(data, |src, cx| {
        let model = Lift::<M>::lift(&C::read(src, cx)?, cx)?;
        C::lower(&model, detail_limit, cx)
    })
}

/// fuzz の上限。どの入力でも、すぐに止まるようにする。[`survives`] のほかに確かめることのある fuzz の target も、
/// この上限で読む
pub fn fuzz_limits() -> Limits {
    Limits::default()
        .with(Kind::DecodedBytes, Limit::Finite(64 << 20))
        .with(Kind::ModelBytes, Limit::Finite(64 << 20))
        .with(Kind::Records, Limit::Finite(1 << 20))
        .with(Kind::Elements, Limit::Finite(1 << 20))
        .with(Kind::Segments, Limit::Finite(1 << 20))
        .with(Kind::Work, Limit::Finite(1 << 24))
}

/// fuzz で渡すバイト列を読む（決定 0010・0017）。小さい予算の中で止まり、2 回読んで同じ結果（読めたか・止まった
/// 理由・診断・使った量）になることを確かめる。パニックしないことは、呼ぶ側の fuzz のツールが確かめる。cargo-fuzz の
/// target から呼び、`Err` ならパニックにして知らせる
pub fn survives<C: Codec>(data: &[u8]) -> Result<(), String> {
    survives_with(data, C::read)
}

/// [`survives`] と同じことを、読んでから領域モデル `M` に移すまでで確かめる。移す処理も、読む処理と同じ予算から使う
pub fn survives_lift<C: Codec, M>(data: &[u8]) -> Result<(), String>
where
    C::File: Lift<M>,
{
    survives_with(data, |src, cx| Lift::<M>::lift(&C::read(src, cx)?, cx))
}

/// [`survives`] と同じことを、`run` で確かめる。`run` は、受け取ったバイト列を文脈の予算の中で読む関数。コーデックで
/// ない読み取り（L0 の ZIP・XML・ISO 10303-21 や、成果品・写真・表など）と、読んだ後の処理までを試すのに使う
pub fn survives_with<T>(
    data: &[u8],
    run: impl Fn(&[u8], &mut Cx) -> Result<T, Error>,
) -> Result<(), String> {
    let first = limited(data, fuzz_limits(), &run);
    let second = limited(data, fuzz_limits(), &run);
    if first != second {
        return Err(format!(
            "同じバイト列を 2 回読むと結果が違う（1 回目: {first:?}、2 回目: {second:?}）"
        ));
    }
    Ok(())
}

/// 違いを知らせるときに、応答から写す文字の数
const EXCERPT: usize = 400;

/// API の呼び出しの fuzz の上限（[`survives_calls`]、決定 0262）。[`fuzz_limits`] から、要素・幾何の分割・ほかの
/// 繰り返しの上限を小さくする。API を通す target は 1 つの入力で多くの op を呼び、配置を展開する所などは、上限まで
/// 使うと、ASan と計装を入れた fuzz の build で、1 つの入力が fuzz の時間切れ（30 秒）を超えるため
pub fn fuzz_call_limits() -> Limits {
    fuzz_limits()
        .with(Kind::Elements, Limit::Finite(1 << 16))
        .with(Kind::Segments, Limit::Finite(1 << 18))
        .with(Kind::Work, Limit::Finite(1 << 20))
}

/// [`survives`] と同じことを、API の関数の呼び出しの並びで確かめる（決定 0012・0262）。`calls` は、渡した上限
/// （[`fuzz_call_limits`]）を要求の予算にして API の関数を呼び、応答のバイト列（応答の JSON と、取り出したバイナリの
/// 結果）を順に返す関数。2 回呼んで、返したバイト列が順に同じになることを確かめる。予算は要求で渡すので、文脈は作らない
pub fn survives_calls(calls: impl Fn(&Limits) -> Vec<Vec<u8>>) -> Result<(), String> {
    let limits = fuzz_call_limits();
    let first = calls(&limits);
    let second = calls(&limits);
    let excerpt = |bytes: &[u8]| {
        let text = String::from_utf8_lossy(bytes);
        let mut chars = text.chars();
        let head: String = chars.by_ref().take(EXCERPT).collect();
        if chars.next().is_some() {
            format!("{head}…（{} バイト）", bytes.len())
        } else {
            head
        }
    };
    if let Some((index, (one, two))) = first
        .iter()
        .zip(&second)
        .enumerate()
        .find(|(_, (one, two))| one != two)
    {
        return Err(format!(
            "同じ呼び出しを 2 回すると、{index} 番目の応答が違う（1 回目: {}、2 回目: {}）",
            excerpt(one),
            excerpt(two)
        ));
    }
    if first.len() != second.len() {
        return Err(format!(
            "同じ呼び出しを 2 回すると、応答の数が違う（1 回目: {}、2 回目: {}）",
            first.len(),
            second.len()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_must_give_the_same_replies_twice() {
        assert_eq!(
            survives_calls(|limits| vec![format!("{:?}", limits.get(Kind::Work)).into_bytes()]),
            Ok(())
        );
        // 呼ぶたびに変わる応答
        let count = std::cell::Cell::new(0u8);
        let changing = survives_calls(|_| {
            count.set(count.get() + 1);
            vec![b"same".to_vec(), vec![count.get()]]
        });
        assert!(
            changing
                .as_ref()
                .is_err_and(|message| message.contains("1 番目の応答が違う")),
            "{changing:?}"
        );
        // 呼ぶたびに数が変わる応答
        let count = std::cell::Cell::new(0usize);
        let growing = survives_calls(|_| {
            count.set(count.get() + 1);
            vec![Vec::new(); count.get()]
        });
        assert!(
            growing
                .as_ref()
                .is_err_and(|message| message.contains("応答の数が違う")),
            "{growing:?}"
        );
        // 長い応答は、始めだけを写す
        let count = std::cell::Cell::new(0u8);
        let long = survives_calls(|_| {
            count.set(count.get() + 1);
            vec![vec![b'a' + count.get(); 1000]]
        })
        .unwrap_err();
        assert!(long.contains("…（1000 バイト）"), "{long}");
    }

    #[test]
    fn calls_get_the_call_limits() {
        let seen = std::cell::RefCell::new(Vec::new());
        survives_calls(|limits| {
            seen.borrow_mut().push(*limits);
            Vec::new()
        })
        .unwrap();
        assert_eq!(*seen.borrow(), vec![fuzz_call_limits(); 2]);
        // 呼び出しの上限は、fuzz の上限を超えない
        for &kind in Kind::ALL {
            match (fuzz_call_limits().get(kind), fuzz_limits().get(kind)) {
                (Limit::Finite(call), Limit::Finite(fuzz)) => assert!(call <= fuzz, "{kind:?}"),
                (call, fuzz) => panic!("{kind:?}: {call:?}・{fuzz:?}"),
            }
        }
    }

    struct Mini;

    #[derive(Clone, Debug, PartialEq)]
    struct MiniFile {
        src: Vec<u8>,
        items: Vec<(String, Option<ByteRange>)>,
    }

    impl Codec for Mini {
        type File = MiniFile;
        const FORMAT: &'static str = "mini";
        const SIGNATURES: &'static [crate::Signature] =
            &[crate::Signature::Lines { lines: &[b"MINI"] }];

        fn read(src: &[u8], cx: &mut Cx) -> Result<MiniFile, Error> {
            cx.check(Kind::InputBytes, src.len() as u64)?;
            let mut lines = src.split(|&b| b == b'\n');
            if lines.next() != Some(b"MINI") {
                return Err(Error::Invalid);
            }
            let mut offset = 5_u64;
            let mut items = Vec::new();
            for row in lines {
                let end = offset + row.len() as u64;
                if !row.is_empty() {
                    cx.check(Kind::Records, 1)?;
                    let text = core::str::from_utf8(row).map_err(|_| Error::Invalid)?;
                    items.push((text.to_owned(), Some(ByteRange { start: offset, end })));
                }
                offset = end + 1;
            }
            Ok(MiniFile {
                src: src.to_vec(),
                items,
            })
        }

        fn write(file: &MiniFile, out: &mut Vec<u8>, cx: &mut Cx) -> Result<(), Error> {
            cx.check(Kind::Work, 1)?;
            let mut staged = Vec::new();
            cx.check(Kind::DecodedBytes, 5)?;
            staged.extend_from_slice(b"MINI\n");
            for (text, range) in &file.items {
                cx.check(Kind::Work, 1)?;
                let line = match range.and_then(|r| slice(&file.src, r)) {
                    Some(raw) => raw,
                    None => text.as_bytes(),
                };
                cx.check(Kind::DecodedBytes, line.len() as u64 + 1)?;
                staged.extend_from_slice(line);
                staged.push(b'\n');
            }
            out.extend_from_slice(&staged);
            Ok(())
        }
    }

    impl FileModel for MiniFile {
        fn record_count(&self) -> usize {
            self.items.len()
        }

        fn record(&self, index: usize) -> Option<crate::RecordInfo<'_>> {
            self.items.get(index).map(|(_, range)| crate::RecordInfo {
                kind: b"ITEM",
                bytes: *range,
            })
        }
    }

    impl Lift<Vec<String>> for MiniFile {
        fn lift(&self, cx: &mut Cx) -> Result<Vec<String>, Error> {
            cx.check(Kind::Elements, self.items.len() as u64)?;
            Ok(self.items.iter().map(|(text, _)| text.clone()).collect())
        }
    }

    impl Apply<String> for MiniFile {
        type Output = usize;

        fn apply(&mut self, value: &String, cx: &mut Cx) -> Result<usize, Error> {
            cx.check(Kind::Work, 2)?;
            cx.check(Kind::DecodedBytes, value.len() as u64 + 1)?;
            let mut next = self.items.clone();
            next.push((value.clone(), None));
            let id = next.len() - 1;
            self.items = next;
            Ok(id)
        }
    }

    impl Lower<Vec<String>> for Mini {
        fn lower(
            model: &Vec<String>,
            detail_limit: u64,
            cx: &mut Cx,
        ) -> Result<Lowered<MiniFile>, Error> {
            use crate::conversion::{ConversionFidelity, Report};
            let mut report = Report::new(detail_limit);
            let mut items = Vec::new();
            for (index, item) in model.iter().enumerate() {
                cx.check(Kind::Work, 1)?;
                cx.check(Kind::Elements, 1)?;
                items.push((item.clone(), None));
                report.record(
                    "item",
                    ConversionFidelity::Equivalent,
                    &zumen_base::Ref::at_record(index as u64),
                    1,
                    cx,
                )?;
            }
            let raw_file = MiniFile {
                src: Vec::new(),
                items,
            };
            let mut bytes = Vec::new();
            Mini::write(&raw_file, &mut bytes, cx)?;
            let file = crate::quietly(cx, |cx| Mini::read(&bytes, cx))?;
            let report = report.finish(cx)?;
            Ok(Lowered {
                file,
                bytes,
                elements: model.len() as u64,
                report,
            })
        }
    }

    #[test]
    fn roundtrip_id_and_atomicity_helpers_pass_for_conforming_codec() {
        let src = b"MINI\nalpha\nbeta\n";
        let ids = |bytes: &[u8]| -> Result<Vec<String>, String> {
            let file = read::<Mini>(bytes).0.map_err(|e| format!("{e:?}"))?;
            Ok((0..file.record_count()).map(|i| format!("r{i}")).collect())
        };
        roundtrip::<Mini>(src).unwrap();
        lower_roundtrip::<Mini, Vec<String>>(src, 10, |a, b| {
            if a == b {
                Ok(())
            } else {
                Err(format!("{a:?} != {b:?}"))
            }
        })
        .unwrap();
        ids_preserved_by_roundtrip::<Mini>(src, ids).unwrap();
        let edited =
            ids_after_edit::<Mini, String>(src, &"gamma".to_owned(), "r0\nr1\nr2\n", ids).unwrap();
        assert_eq!(edited.applied, 2);
        assert_eq!(edited.bytes, b"MINI\nalpha\nbeta\ngamma\n");
        apply_atomic::<Mini, String>(src, &"gamma".to_owned()).unwrap();
        lower_atomic::<Mini, Vec<String>>(&vec!["alpha".into(), "beta".into()], 1).unwrap();
        survives_lower::<Mini, Vec<String>>(src, 4).unwrap();
    }

    /// 途中で出力を汚す壊れた書き手を `apply_atomic` が検出する
    struct LeakyWrite;

    impl Codec for LeakyWrite {
        type File = MiniFile;
        const FORMAT: &'static str = "leaky";
        const SIGNATURES: &'static [crate::Signature] = Mini::SIGNATURES;

        fn read(src: &[u8], cx: &mut Cx) -> Result<MiniFile, Error> {
            Mini::read(src, cx)
        }

        fn write(file: &MiniFile, out: &mut Vec<u8>, cx: &mut Cx) -> Result<(), Error> {
            out.extend_from_slice(b"MINI\n");
            cx.check(Kind::Work, 1)?;
            for (text, _) in &file.items {
                cx.check(Kind::Work, 1)?;
                out.extend_from_slice(text.as_bytes());
                out.push(b'\n');
            }
            Ok(())
        }
    }

    #[test]
    fn apply_atomic_rejects_partial_write_output() {
        let err =
            apply_atomic::<LeakyWrite, String>(b"MINI\nalpha\n", &"beta".to_owned()).unwrap_err();
        assert!(err.contains("部分出力"), "{err}");
    }
}
