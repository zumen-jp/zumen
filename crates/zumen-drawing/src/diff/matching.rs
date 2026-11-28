//! 2 版の要素の対応付け（安定キー一致・幾何照合・曖昧性と許容差超過の診断）。

use std::collections::{BTreeMap, BTreeSet};

use zumen_base::{Cx, Diagnostic, Key, Kind, Stop, Value, codes};

use super::compare::{
    Comparison, IntrinsicSignature, compare_elements, geometric_distance, intrinsic_signature,
    same_primary_name,
};
use super::extract::{CurveSubKind, ElemView, UnsupportedReason};
use super::{DiffMatchKind, DiffMatching, ElementKind};

/// 対応付いた 1 組の要素
#[derive(Clone, Debug)]
pub(crate) struct MatchedPair {
    pub(crate) before_idx: usize,
    pub(crate) after_idx: usize,
    pub(crate) match_kind: DiffMatchKind,
    pub(crate) comparison: Comparison,
}

#[derive(Clone, Debug)]
struct CandidateEdge {
    b_idx: usize,
    a_idx: usize,
    tier: u8,
    kind_diff: bool,
    layer_diff: bool,
    name_diff: bool,
    dist: f64,
    comparison: Comparison,
}

impl CandidateEdge {
    fn rank_tuple(&self) -> (u8, bool, bool, bool) {
        (self.tier, self.kind_diff, self.layer_diff, self.name_diff)
    }

    fn is_strictly_better_than(&self, other: &Self, tie_eps: f64) -> bool {
        match self.rank_tuple().cmp(&other.rank_tuple()) {
            core::cmp::Ordering::Less => true,
            core::cmp::Ordering::Greater => false,
            core::cmp::Ordering::Equal => self.dist + tie_eps < other.dist,
        }
    }

    fn ties_with(&self, other: &Self, tie_eps: f64) -> bool {
        self.rank_tuple() == other.rank_tuple() && (self.dist - other.dist).abs() <= tie_eps
    }
}

fn is_flag(flags: &[bool], idx: usize) -> bool {
    flags.get(idx).copied().unwrap_or(false)
}

fn set_flag(flags: &mut [bool], idx: usize) {
    if let Some(slot) = flags.get_mut(idx) {
        *slot = true;
    }
}

fn report_unsupported(elem: &ElemView, reason: UnsupportedReason, cx: &mut Cx<'_>) {
    cx.report(
        Diagnostic::new(codes::DRAWING_DIFF_ELEMENT_UNSUPPORTED)
            .with("kind", Value::Key(elem.kind.as_str()))
            .with("reason", Value::Key(reason.as_str()))
            .at(elem.source.clone().with_id(elem.id.clone())),
    );
}

fn report_match_failed(elem: &ElemView, reason: &'static str, cx: &mut Cx<'_>) {
    cx.report(
        Diagnostic::new(codes::DRAWING_DIFF_MATCH_FAILED)
            .with("reason", Value::Key(reason))
            .at(elem.source.clone().with_id(elem.id.clone())),
    );
}

/// 異形式間で `Text` と `FormattedText` を同じ文字群として照合するための分類
fn match_family(kind: ElementKind) -> ElementKind {
    match kind {
        ElementKind::FormattedText => ElementKind::Text,
        other => other,
    }
}

/// 1 組の空間または用紙について、`before` と `after` の要素を決定的に対応付ける
pub(crate) fn match_place(
    before: &[ElemView],
    after: &[ElemView],
    matching: DiffMatching,
    geo_tol: f64,
    ang_tol: f64,
    match_tol: f64,
    cx: &mut Cx<'_>,
) -> Result<Vec<MatchedPair>, Stop> {
    let mut b_matched = vec![false; before.len()];
    let mut a_matched = vec![false; after.len()];
    let mut b_ambiguous = vec![false; before.len()];
    let mut a_ambiguous = vec![false; after.len()];
    let mut pairs = Vec::new();

    // 段階 1: 一意な安定キー（ハンドル・SXF インスタンス番号）による確定一致
    if matching != DiffMatching::GeometricOnly {
        phase_id_match(
            before,
            after,
            geo_tol,
            ang_tol,
            &mut b_matched,
            &mut a_matched,
            &mut pairs,
            cx,
        )?;
    }

    if matching == DiffMatching::IdOnly {
        return Ok(pairs);
    }

    // 段階 2: 未対応要素の許容差付き幾何・文字・レイヤ照合（推測一致）
    let mut b_groups: BTreeMap<(ElementKind, CurveSubKind), Vec<usize>> = BTreeMap::new();
    let mut a_groups: BTreeMap<(ElementKind, CurveSubKind), Vec<usize>> = BTreeMap::new();
    let mut b_supported = vec![false; before.len()];
    let mut a_supported = vec![false; after.len()];

    for (idx, elem) in before.iter().enumerate() {
        cx.check(Kind::Work, 1)?;
        if is_flag(&b_matched, idx) {
            continue;
        }
        if let Some(reason) = elem.unsupported {
            report_unsupported(elem, reason, cx);
            continue;
        }
        set_flag(&mut b_supported, idx);
        b_groups
            .entry((match_family(elem.kind), elem.sub_kind))
            .or_default()
            .push(idx);
    }
    for (idx, elem) in after.iter().enumerate() {
        cx.check(Kind::Work, 1)?;
        if is_flag(&a_matched, idx) {
            continue;
        }
        if let Some(reason) = elem.unsupported {
            report_unsupported(elem, reason, cx);
            continue;
        }
        set_flag(&mut a_supported, idx);
        a_groups
            .entry((match_family(elem.kind), elem.sub_kind))
            .or_default()
            .push(idx);
    }

    for (group_key, b_indices) in &b_groups {
        let Some(a_indices) = a_groups.get(group_key) else {
            continue;
        };
        match_group(
            before,
            after,
            b_indices,
            a_indices,
            geo_tol,
            ang_tol,
            match_tol,
            &mut b_matched,
            &mut a_matched,
            &mut b_ambiguous,
            &mut a_ambiguous,
            &mut pairs,
            cx,
        )?;
    }

    // 段階 3: 未対応のまま残った要素の許容差超過（near-miss）を診断で報告する
    phase_tolerance_exceeded(
        before,
        after,
        geo_tol,
        ang_tol,
        &b_matched,
        &a_matched,
        &b_ambiguous,
        &a_ambiguous,
        &b_supported,
        &a_supported,
        cx,
    )?;

    Ok(pairs)
}

#[allow(clippy::too_many_arguments)]
fn phase_id_match(
    before: &[ElemView],
    after: &[ElemView],
    geo_tol: f64,
    ang_tol: f64,
    b_matched: &mut [bool],
    a_matched: &mut [bool],
    pairs: &mut Vec<MatchedPair>,
    cx: &mut Cx<'_>,
) -> Result<(), Stop> {
    let total = (before.len() as u64).saturating_add(after.len() as u64);
    cx.check(Kind::DecodedBytes, total.saturating_mul(32))?;
    let mut b_keys: BTreeMap<Key, Vec<usize>> = BTreeMap::new();
    let mut a_keys: BTreeMap<Key, Vec<usize>> = BTreeMap::new();
    for (idx, elem) in before.iter().enumerate() {
        cx.check(Kind::Work, 1)?;
        if let Some(key) = elem.stable_key {
            b_keys.entry(key).or_default().push(idx);
        }
    }
    for (idx, elem) in after.iter().enumerate() {
        cx.check(Kind::Work, 1)?;
        if let Some(key) = elem.stable_key {
            a_keys.entry(key).or_default().push(idx);
        }
    }
    for (key, b_list) in &b_keys {
        cx.check(Kind::Work, 1)?;
        if b_list.len() > 1 {
            for &idx in b_list {
                if let Some(elem) = before.get(idx) {
                    report_match_failed(elem, "duplicate_key", cx);
                }
            }
            continue;
        }
        let Some(a_list) = a_keys.get(key) else {
            continue;
        };
        if a_list.len() > 1 {
            for &idx in a_list {
                if let Some(elem) = after.get(idx) {
                    report_match_failed(elem, "duplicate_key", cx);
                }
            }
            continue;
        }
        let (Some(&b_idx), Some(&a_idx)) = (b_list.first(), a_list.first()) else {
            continue;
        };
        let (Some(b_elem), Some(a_elem)) = (before.get(b_idx), after.get(a_idx)) else {
            continue;
        };
        if b_elem.kind != a_elem.kind {
            report_match_failed(b_elem, "kind_mismatch", cx);
            continue;
        }
        if let Some(reason) = b_elem.unsupported
            && reason != UnsupportedReason::UnsupportedShape
        {
            report_unsupported(b_elem, reason, cx);
        }
        if let Some(reason) = a_elem.unsupported
            && reason != UnsupportedReason::UnsupportedShape
        {
            report_unsupported(a_elem, reason, cx);
        }
        let comparison = compare_elements(b_elem, a_elem, geo_tol, ang_tol, cx)?;
        set_flag(b_matched, b_idx);
        set_flag(a_matched, a_idx);
        pairs.push(MatchedPair {
            before_idx: b_idx,
            after_idx: a_idx,
            match_kind: DiffMatchKind::Id,
            comparison,
        });
    }
    for (key, a_list) in &a_keys {
        cx.check(Kind::Work, 1)?;
        if a_list.len() > 1 && !b_keys.contains_key(key) {
            for &idx in a_list {
                if let Some(elem) = after.get(idx) {
                    report_match_failed(elem, "duplicate_key", cx);
                }
            }
        }
    }
    Ok(())
}

fn grid_cell(pt: [f64; 2], cell: f64) -> Option<(i64, i64)> {
    let gx = libm::floor(pt[0] / cell);
    let gy = libm::floor(pt[1] / cell);
    (gx.is_finite() && gy.is_finite() && gx.abs() < 4e18 && gy.abs() < 4e18)
        .then_some((gx as i64, gy as i64))
}

fn change_tier(c: &Comparison) -> u8 {
    match (c.geometry_changed, c.text_changed, c.style_changed) {
        (false, false, false) => 0,
        (false, false, true) => 1,
        (false, true, false) => 2,
        (false, true, true) => 3,
        (true, false, false) => 4,
        (true, false, true) => 5,
        (true, true, false) => 6,
        (true, true, true) => 7,
    }
}

#[allow(clippy::too_many_arguments)]
fn match_group(
    before: &[ElemView],
    after: &[ElemView],
    b_indices: &[usize],
    a_indices: &[usize],
    geo_tol: f64,
    ang_tol: f64,
    match_tol: f64,
    b_matched: &mut [bool],
    a_matched: &mut [bool],
    b_ambiguous: &mut [bool],
    a_ambiguous: &mut [bool],
    pairs: &mut Vec<MatchedPair>,
    cx: &mut Cx<'_>,
) -> Result<(), Stop> {
    let cell = if match_tol > 0.0 { match_tol } else { 1.0 };
    cx.check(
        Kind::DecodedBytes,
        (a_indices.len() as u64).saturating_mul(32),
    )?;
    let mut grid: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
    let mut overflow: Vec<usize> = Vec::new();
    for &a_idx in a_indices {
        cx.check(Kind::Work, 1)?;
        let Some(a_elem) = after.get(a_idx) else {
            continue;
        };
        match a_elem.center.and_then(|pt| grid_cell(pt, cell)) {
            Some(key) => grid.entry(key).or_default().push(a_idx),
            None => overflow.push(a_idx),
        }
    }

    let mut exact_edges: Vec<CandidateEdge> = Vec::new();
    let mut mod_edges: Vec<CandidateEdge> = Vec::new();
    let mut scratch: Vec<usize> = Vec::new();

    for &b_idx in b_indices {
        cx.check(Kind::Work, 1)?;
        let Some(b_elem) = before.get(b_idx) else {
            continue;
        };
        scratch.clear();
        match b_elem.center.and_then(|pt| grid_cell(pt, cell)) {
            Some((gx, gy)) => {
                for dx in -1_i64..=1 {
                    for dy in -1_i64..=1 {
                        if let Some(nx) = gx.checked_add(dx)
                            && let Some(ny) = gy.checked_add(dy)
                            && let Some(bucket) = grid.get(&(nx, ny))
                        {
                            scratch.extend_from_slice(bucket);
                        }
                    }
                }
                scratch.extend_from_slice(&overflow);
            }
            None => {
                scratch.extend_from_slice(a_indices);
            }
        }
        scratch.sort_unstable();
        scratch.dedup();
        for &a_idx in &scratch {
            let Some(a_elem) = after.get(a_idx) else {
                continue;
            };
            let Some(dist) = geometric_distance(b_elem, a_elem, geo_tol, ang_tol, cx)? else {
                continue;
            };
            if dist > match_tol {
                continue;
            }
            let comparison = compare_elements(b_elem, a_elem, geo_tol, ang_tol, cx)?;
            let tier = change_tier(&comparison);
            cx.check(Kind::DecodedBytes, 64)?;
            let edge = CandidateEdge {
                b_idx,
                a_idx,
                tier,
                kind_diff: b_elem.kind != a_elem.kind,
                layer_diff: b_elem.style.layer_name != a_elem.style.layer_name,
                name_diff: !same_primary_name(b_elem, a_elem),
                dist,
                comparison,
            };
            if tier == 0 {
                exact_edges.push(edge);
            } else {
                mod_edges.push(edge);
            }
        }
    }

    // パス 2a: 無変更（tier == 0）の完全一致候補を決定順に 1 対 1 で対応付ける
    exact_edges.sort_by(|x, y| {
        x.dist
            .to_bits()
            .cmp(&y.dist.to_bits())
            .then_with(|| x.b_idx.cmp(&y.b_idx))
            .then_with(|| x.a_idx.cmp(&y.a_idx))
    });
    for edge in exact_edges {
        cx.check(Kind::Work, 1)?;
        if !is_flag(b_matched, edge.b_idx) && !is_flag(a_matched, edge.a_idx) {
            set_flag(b_matched, edge.b_idx);
            set_flag(a_matched, edge.a_idx);
            pairs.push(MatchedPair {
                before_idx: edge.b_idx,
                after_idx: edge.a_idx,
                match_kind: DiffMatchKind::Inferred,
                comparison: edge.comparison,
            });
        }
    }

    // パス 2b: 変更あり（tier >= 1）の候補を相互一意最良（mutual unique best）で反復対応付けし、
    // 同点の複数候補は推測せず曖昧として診断する
    mod_edges.retain(|e| !is_flag(b_matched, e.b_idx) && !is_flag(a_matched, e.a_idx));
    if mod_edges.is_empty() {
        return Ok(());
    }
    let tie_eps = if match_tol >= 1e-6 {
        1e-9
    } else if match_tol > 0.0 {
        (match_tol * 1e-3).max(1e-12)
    } else {
        1e-12
    };

    loop {
        if mod_edges.is_empty() {
            break;
        }
        cx.check(Kind::Work, (mod_edges.len() as u64).max(1))?;

        let mut b_best: BTreeMap<usize, (usize, bool)> = BTreeMap::new();
        let mut a_best: BTreeMap<usize, (usize, bool)> = BTreeMap::new();

        for (ei, edge) in mod_edges.iter().enumerate() {
            update_best(&mut b_best, edge.b_idx, ei, &mod_edges, tie_eps);
            update_best(&mut a_best, edge.a_idx, ei, &mod_edges, tie_eps);
        }

        let mut accepted: Vec<usize> = Vec::new();
        for (&b_idx, &(ei, b_tied)) in &b_best {
            if b_tied {
                continue;
            }
            let Some(edge) = mod_edges.get(ei) else {
                continue;
            };
            if let Some(&(a_ei, a_tied)) = a_best.get(&edge.a_idx)
                && !a_tied
                && mod_edges.get(a_ei).is_some_and(|e| e.b_idx == b_idx)
            {
                accepted.push(ei);
            }
        }

        if !accepted.is_empty() {
            for ei in accepted {
                let Some(edge) = mod_edges.get(ei) else {
                    continue;
                };
                if !is_flag(b_matched, edge.b_idx) && !is_flag(a_matched, edge.a_idx) {
                    set_flag(b_matched, edge.b_idx);
                    set_flag(a_matched, edge.a_idx);
                    pairs.push(MatchedPair {
                        before_idx: edge.b_idx,
                        after_idx: edge.a_idx,
                        match_kind: DiffMatchKind::Inferred,
                        comparison: edge.comparison,
                    });
                }
            }
            mod_edges.retain(|e| !is_flag(b_matched, e.b_idx) && !is_flag(a_matched, e.a_idx));
            continue;
        }

        // 相互一意最良が存在しない場合、同点の曖昧候補を報告して推測対応付けを行わない
        let mut reported_b: BTreeSet<usize> = BTreeSet::new();
        let mut reported_a: BTreeSet<usize> = BTreeSet::new();
        for (&b_idx, &(_, tied)) in &b_best {
            if tied && reported_b.insert(b_idx) {
                set_flag(b_ambiguous, b_idx);
                if let Some(elem) = before.get(b_idx) {
                    report_match_failed(elem, "ambiguous", cx);
                }
            }
        }
        for (&a_idx, &(_, tied)) in &a_best {
            if tied && reported_a.insert(a_idx) {
                set_flag(a_ambiguous, a_idx);
                if let Some(elem) = after.get(a_idx) {
                    report_match_failed(elem, "ambiguous", cx);
                }
            }
        }
        // 同点に巻き込まれた反対側の要素も段階 3 の許容差超過と重複報告しないよう印を付ける
        for edge in &mod_edges {
            if is_flag(b_ambiguous, edge.b_idx) {
                set_flag(a_ambiguous, edge.a_idx);
            }
            if is_flag(a_ambiguous, edge.a_idx) {
                set_flag(b_ambiguous, edge.b_idx);
            }
        }
        break;
    }

    Ok(())
}

fn update_best(
    table: &mut BTreeMap<usize, (usize, bool)>,
    key: usize,
    ei: usize,
    edges: &[CandidateEdge],
    tie_eps: f64,
) {
    let Some(cand) = edges.get(ei) else {
        return;
    };
    match table.get_mut(&key) {
        None => {
            table.insert(key, (ei, false));
        }
        Some((best_ei, tied)) => {
            let Some(best) = edges.get(*best_ei) else {
                return;
            };
            if cand.is_strictly_better_than(best, tie_eps) {
                *best_ei = ei;
                *tied = false;
            } else if cand.ties_with(best, tie_eps) {
                *tied = true;
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn phase_tolerance_exceeded(
    before: &[ElemView],
    after: &[ElemView],
    geo_tol: f64,
    ang_tol: f64,
    b_matched: &[bool],
    a_matched: &[bool],
    b_ambiguous: &[bool],
    a_ambiguous: &[bool],
    b_supported: &[bool],
    a_supported: &[bool],
    cx: &mut Cx<'_>,
) -> Result<(), Stop> {
    type SigKey = (ElementKind, CurveSubKind, IntrinsicSignature);
    let mut b_sigs: BTreeMap<SigKey, Vec<usize>> = BTreeMap::new();
    let mut a_sigs: BTreeMap<SigKey, usize> = BTreeMap::new();

    for (idx, elem) in before.iter().enumerate() {
        cx.check(Kind::Work, 1)?;
        if is_flag(b_matched, idx) || is_flag(b_ambiguous, idx) || !is_flag(b_supported, idx) {
            continue;
        }
        if let Some(sig) = intrinsic_signature(elem, geo_tol, ang_tol) {
            cx.check(Kind::DecodedBytes, 64)?;
            b_sigs
                .entry((match_family(elem.kind), elem.sub_kind, sig))
                .or_default()
                .push(idx);
        }
    }
    for (idx, elem) in after.iter().enumerate() {
        cx.check(Kind::Work, 1)?;
        if is_flag(a_matched, idx) || is_flag(a_ambiguous, idx) || !is_flag(a_supported, idx) {
            continue;
        }
        if let Some(sig) = intrinsic_signature(elem, geo_tol, ang_tol) {
            cx.check(Kind::DecodedBytes, 32)?;
            *a_sigs
                .entry((match_family(elem.kind), elem.sub_kind, sig))
                .or_insert(0) += 1;
        }
    }

    for (sig_key, b_list) in &b_sigs {
        cx.check(Kind::Work, 1)?;
        if a_sigs.contains_key(sig_key) {
            for &b_idx in b_list {
                if let Some(elem) = before.get(b_idx) {
                    report_match_failed(elem, "tolerance_exceeded", cx);
                }
            }
        }
    }
    Ok(())
}
