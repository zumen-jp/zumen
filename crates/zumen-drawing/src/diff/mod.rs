//! 図面の 2 つの版（[`Drawing2D`]）の要素差分解析（L3、#944）。
//!
//! 形式に依存しない L2（[`Drawing2D`]）の 2 版を比較し、安定キー（ハンドル・SXF インスタンス番号）による
//! 確定一致（[`DiffMatchKind::Id`]）と、キーを持たない形式や異形式間での許容差付き幾何・文字・レイヤ照合による
//! 推測一致（[`DiffMatchKind::Inferred`]）を明確に区別して返す。
//!
//! 単位や座標軸の向きが異なる空間の組・未対応要素・曖昧な複数候補・許容差超過は黙って無視せず、
//! 文脈 [`Cx`] へ診断を記録する。すべての計算は `libm` と全順序を使い、ネイティブと wasm で一致する。

mod compare;
mod extract;
mod matching;

use std::collections::BTreeSet;

use zumen_base::{Cx, Diagnostic, Kind, Ref, Stop, Value, codes};

use crate::{Axes, Drawing2D, Hash, ModelSpace, Sheet, Unit, id};

use extract::{ElemView, extract_elements};
use matching::match_place;

/// 幾何の一致判定に使う既定の許容差（空間の単位、用紙は mm）
pub const DEFAULT_GEOMETRY_TOLERANCE: f64 = 0.001;
/// 角度の一致判定に使う既定の許容差（度）
pub const DEFAULT_ANGLE_TOLERANCE: f64 = 0.001;
/// 既定の 1 ページあたりの最大返却件数
pub const DEFAULT_LIMIT: u64 = 1000;
/// 1 ページあたりの返却件数の上限
pub const MAX_LIMIT: u64 = 10_000;

/// 対応付けの方針
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiffMatching {
    /// 一意な安定キーによる一致を優先し、残りを許容差付き幾何照合で対応付ける
    #[default]
    Auto,
    /// 一意な安定キーによる一致のみを行う
    IdOnly,
    /// キーを使わず許容差付き幾何照合のみで対応付ける
    GeometricOnly,
}

/// 変更種別
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DiffChange {
    /// 追加
    Added,
    /// 削除
    Removed,
    /// 幾何変更
    GeometryChanged,
    /// 文字変更
    TextChanged,
    /// スタイル・レイヤ変更
    StyleChanged,
    /// 無変更
    Unchanged,
}

/// 差分項目の区分
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffStatus {
    /// 追加
    Added,
    /// 削除
    Removed,
    /// 変更
    Modified,
    /// 無変更
    Unchanged,
}

/// 2 要素の対応付けの根拠
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffMatchKind {
    /// 安定キー（ハンドル・SXF インスタンス番号）による確定一致
    Id,
    /// 許容差付きの幾何・文字・レイヤ照合による推測一致
    Inferred,
}

/// 要素の形の種類（L2 全 14 種）
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ElementKind {
    /// 線分
    Line,
    /// 円
    Circle,
    /// 曲線
    Curve,
    /// 折れ線
    Polyline,
    /// 文字
    Text,
    /// 書式付きの文字
    FormattedText,
    /// 寸法
    Dimension,
    /// 引出線
    Leader,
    /// 引出線付きの注記
    Callout,
    /// 表
    Table,
    /// アンダーレイ
    Underlay,
    /// 記号
    Symbol,
    /// ハッチング
    Hatch,
    /// 点
    Point,
}

impl ElementKind {
    /// 診断・API で使う種類のキー名
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::Circle => "circle",
            Self::Curve => "curve",
            Self::Polyline => "polyline",
            Self::Text => "text",
            Self::FormattedText => "formatted_text",
            Self::Dimension => "dimension",
            Self::Leader => "leader",
            Self::Callout => "callout",
            Self::Table => "table",
            Self::Underlay => "underlay",
            Self::Symbol => "symbol",
            Self::Hatch => "hatch",
            Self::Point => "point",
        }
    }
}

/// 軸に沿った長方形（要素の範囲）
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiffBbox {
    /// X の最小
    pub min_x: f64,
    /// Y の最小
    pub min_y: f64,
    /// X の最大
    pub max_x: f64,
    /// Y の最大
    pub max_y: f64,
}

/// 図面差分のオプション
#[derive(Clone, Debug, PartialEq)]
pub struct DiffOptions {
    /// 比較元で比較する空間・用紙・記号定義の公開 ID
    pub before_place: Option<String>,
    /// 比較先で比較する空間・用紙・記号定義の公開 ID
    pub after_place: Option<String>,
    /// 対応付けの方針
    pub matching: DiffMatching,
    /// 幾何の一致許容差（既定: [`DEFAULT_GEOMETRY_TOLERANCE`]）
    pub geometry_tolerance: f64,
    /// 角度の一致許容差（度、既定: [`DEFAULT_ANGLE_TOLERANCE`]）
    pub angle_tolerance: f64,
    /// 幾何照合の最大距離（`None` のときは `geometry_tolerance` と同じ値を使う）
    pub match_tolerance: Option<f64>,
    /// 返す変更種別の絞り込み。`None` なら `include_unchanged` に従う
    pub changes: Option<Vec<DiffChange>>,
    /// `changes` が `None` のときに `Unchanged` も返すか
    pub include_unchanged: bool,
    /// 返す最初の項目の位置（カーソルから解いたオフセット）
    pub offset: u64,
    /// 返す項目数の上限（1〜[`MAX_LIMIT`]）
    pub limit: u64,
}

impl Default for DiffOptions {
    fn default() -> Self {
        Self {
            before_place: None,
            after_place: None,
            matching: DiffMatching::Auto,
            geometry_tolerance: DEFAULT_GEOMETRY_TOLERANCE,
            angle_tolerance: DEFAULT_ANGLE_TOLERANCE,
            match_tolerance: None,
            changes: None,
            include_unchanged: false,
            offset: 0,
            limit: DEFAULT_LIMIT,
        }
    }
}

/// 比較した空間または用紙の組
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffPlace {
    /// 比較元の公開 ID
    pub before_place: Option<String>,
    /// 比較先の公開 ID
    pub after_place: Option<String>,
    /// 比較に用いた長さの単位
    pub unit: Unit,
}

/// 差分全体の集計
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiffSummary {
    /// 比較元の対象要素の総数
    pub before_elements: u64,
    /// 比較先の対象要素の総数
    pub after_elements: u64,
    /// 追加された要素の数
    pub added: u64,
    /// 削除された要素の数
    pub removed: u64,
    /// 変更された対応組の数
    pub modified: u64,
    /// 無変更の対応組の数
    pub unchanged: u64,
    /// 幾何変更を含む対応組の数
    pub geometry_changed: u64,
    /// 文字変更を含む対応組の数
    pub text_changed: u64,
    /// スタイル・レイヤ変更を含む対応組の数
    pub style_changed: u64,
    /// 安定キーで確定一致した対応組の数
    pub matched_by_id: u64,
    /// 幾何・文字・レイヤ照合で推測対応付けた組の数
    pub matched_inferred: u64,
}

/// 片側の要素の識別・ハッシュ・出所・範囲
#[derive(Clone, Debug, PartialEq)]
pub struct DiffElement {
    /// 要素の公開 ID
    pub id: String,
    /// 要素が属する空間・用紙・記号定義の公開 ID
    pub place: String,
    /// 形の種類
    pub kind: ElementKind,
    /// レイヤの元の名前
    pub layer: Option<String>,
    /// 要素ハッシュ
    pub hash: Hash,
    /// 元の形式のレコード・バイト範囲・キー
    pub source: Ref,
    /// 形の定義から求めた範囲
    pub bbox: Option<DiffBbox>,
}

/// 差分の 1 項目
#[derive(Clone, Debug, PartialEq)]
pub struct DiffItem {
    /// 区分
    pub status: DiffStatus,
    /// 該当する変更種別の列（固定順）
    pub changes: Vec<DiffChange>,
    /// 対応付けの根拠（`Added`・`Removed` は `None`）
    pub match_kind: Option<DiffMatchKind>,
    /// 比較元の要素（`Added` は `None`）
    pub before: Option<DiffElement>,
    /// 比較先の要素（`Removed` は `None`）
    pub after: Option<DiffElement>,
    /// 対応付いた 2 要素の幾何のずれの大きさ
    pub displacement: Option<f64>,
}

/// 図面差分の結果
#[derive(Clone, Debug, PartialEq)]
pub struct DiffResult {
    /// 適用した対応付けの方針
    pub matching: DiffMatching,
    /// 適用した幾何の一致許容差
    pub geometry_tolerance: f64,
    /// 適用した角度の一致許容差（度）
    pub angle_tolerance: f64,
    /// 適用した幾何照合の最大距離
    pub match_tolerance: f64,
    /// 比較した空間・用紙の組
    pub places: Vec<DiffPlace>,
    /// 全体の集計
    pub summary: DiffSummary,
    /// ページ内の差分項目
    pub items: Vec<DiffItem>,
    /// 絞り込み後の総件数
    pub total: u64,
    /// 続きのページがあるときの次のオフセット
    pub next_offset: Option<u64>,
}

/// 図面差分のエラー
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiffError {
    /// 引数の値が不正（JSON Pointer を返す）
    InvalidOption(&'static str),
    /// 対応する空間・用紙の長さの単位が異なる
    UnitMismatch {
        /// 空間・用紙の組の表示名
        place: String,
        /// 比較元の単位
        before: Unit,
        /// 比較先の単位
        after: Unit,
    },
    /// 対応する空間の座標軸の向きが異なる
    AxesMismatch {
        /// 空間の組の表示名
        place: String,
        /// 比較元の軸の向き
        before: Axes,
        /// 比較先の軸の向き
        after: Axes,
    },
    /// 予算超過または中断
    Stopped(Stop),
}

impl From<Stop> for DiffError {
    fn from(stop: Stop) -> Self {
        Self::Stopped(stop)
    }
}

/// ページング用のカーソル文字列（`v1:<非負整数>`）をオフセットへ解く
pub fn parse_cursor(cursor: &str) -> Option<u64> {
    let rest = cursor.strip_prefix("v1:")?;
    if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if rest.len() > 1 && rest.starts_with('0') {
        return None;
    }
    rest.parse::<u64>().ok()
}

/// オフセットをページング用のカーソル文字列にする
pub fn format_cursor(offset: u64) -> String {
    format!("v1:{offset}")
}

enum PlaceRef<'a> {
    Space {
        id: String,
        space: &'a ModelSpace,
        source: Ref,
    },
    Sheet {
        id: String,
        sheet: &'a Sheet,
    },
}

impl<'a> PlaceRef<'a> {
    fn place_id(&self) -> &str {
        match self {
            Self::Space { id, .. } | Self::Sheet { id, .. } => id,
        }
    }

    fn unit(&self) -> Unit {
        match self {
            Self::Space { space, .. } => space.unit,
            Self::Sheet { .. } => Unit::Millimeter,
        }
    }

    fn axes(&self) -> Axes {
        match self {
            Self::Space { space, .. } => space.axes,
            Self::Sheet { .. } => Axes::EastNorth,
        }
    }

    fn source(&self) -> Ref {
        match self {
            Self::Space { id, source, .. } => source.clone().with_id(id.clone()),
            Self::Sheet { id, sheet } => sheet.source.clone().with_id(id.clone()),
        }
    }

    fn extract(&self, drawing: &Drawing2D, cx: &mut Cx<'_>) -> Result<Vec<ElemView>, Stop> {
        match self {
            Self::Space { id, space, .. } => extract_elements(drawing, id, &space.elements, cx),
            Self::Sheet { id, sheet } => extract_elements(drawing, id, &sheet.elements, cx),
        }
    }
}

fn unit_key(unit: Unit) -> &'static str {
    match unit {
        Unit::Millimeter => "millimeter",
        Unit::Centimeter => "centimeter",
        Unit::Meter => "meter",
        Unit::Inch => "inch",
        Unit::Foot => "foot",
        Unit::Unknown => "unknown",
    }
}

fn axes_key(axes: Axes) -> &'static str {
    match axes {
        Axes::EastNorth => "east_north",
        Axes::NorthEast => "north_east",
    }
}

fn collect_top_places<'a>(
    drawing: &'a Drawing2D,
    cx: &mut Cx<'_>,
) -> Result<Vec<PlaceRef<'a>>, Stop> {
    let mut places = Vec::with_capacity(drawing.spaces.len().saturating_add(drawing.sheets.len()));
    for space in &drawing.spaces {
        cx.check(Kind::Work, 1)?;
        places.push(PlaceRef::Space {
            id: id::space(space.id),
            space,
            source: Ref::default(),
        });
    }
    let mut sheets = id::SheetNamer::default();
    for sheet in &drawing.sheets {
        cx.check(Kind::Work, 1)?;
        places.push(PlaceRef::Sheet {
            id: sheets.next(sheet),
            sheet,
        });
    }
    Ok(places)
}

fn find_place<'a>(
    drawing: &'a Drawing2D,
    target: &str,
    cx: &mut Cx<'_>,
) -> Result<Option<PlaceRef<'a>>, Stop> {
    for space in &drawing.spaces {
        cx.check(Kind::Work, 1)?;
        let pid = id::space(space.id);
        if pid == target {
            return Ok(Some(PlaceRef::Space {
                id: pid,
                space,
                source: Ref::default(),
            }));
        }
    }
    let mut definitions = id::DefinitionNamer::default();
    for definition in &drawing.symbols {
        cx.check(Kind::Work, 1)?;
        let pid = definitions.next(definition);
        if pid == target {
            return Ok(Some(PlaceRef::Space {
                id: pid,
                space: &definition.space,
                source: definition.source.clone(),
            }));
        }
    }
    let mut sheets = id::SheetNamer::default();
    for sheet in &drawing.sheets {
        cx.check(Kind::Work, 1)?;
        let pid = sheets.next(sheet);
        if pid == target {
            return Ok(Some(PlaceRef::Sheet { id: pid, sheet }));
        }
    }
    Ok(None)
}

/// 2 つの図面モデル（[`Drawing2D`]）を比較し、要素ごとの差分と集計を決定順に返す
pub fn diff(
    before: &Drawing2D,
    after: &Drawing2D,
    options: &DiffOptions,
    cx: &mut Cx<'_>,
) -> Result<DiffResult, DiffError> {
    cx.check(Kind::Work, 1)?;
    if !options.geometry_tolerance.is_finite() || options.geometry_tolerance < 0.0 {
        return Err(DiffError::InvalidOption("/geometry_tolerance"));
    }
    if !options.angle_tolerance.is_finite() || options.angle_tolerance < 0.0 {
        return Err(DiffError::InvalidOption("/angle_tolerance"));
    }
    let match_tolerance = options
        .match_tolerance
        .unwrap_or(options.geometry_tolerance);
    if !match_tolerance.is_finite() || match_tolerance < options.geometry_tolerance {
        return Err(DiffError::InvalidOption("/match_tolerance"));
    }
    if options.limit == 0 || options.limit > MAX_LIMIT {
        return Err(DiffError::InvalidOption("/limit"));
    }
    if options.changes.is_some() && options.include_unchanged {
        return Err(DiffError::InvalidOption("/include_unchanged"));
    }
    let filter: BTreeSet<DiffChange> = match &options.changes {
        Some(list) => {
            let mut set = BTreeSet::new();
            for &c in list {
                cx.check(Kind::Work, 1)?;
                if !set.insert(c) {
                    return Err(DiffError::InvalidOption("/changes"));
                }
            }
            set
        }
        None => {
            let mut set = BTreeSet::from([
                DiffChange::Added,
                DiffChange::Removed,
                DiffChange::GeometryChanged,
                DiffChange::TextChanged,
                DiffChange::StyleChanged,
            ]);
            if options.include_unchanged {
                set.insert(DiffChange::Unchanged);
            }
            set
        }
    };

    // 比較対象となる空間・用紙の組を組み立てる
    let place_pairs: Vec<(Option<PlaceRef<'_>>, Option<PlaceRef<'_>>)> =
        match (&options.before_place, &options.after_place) {
            (None, None) => {
                let b_places = collect_top_places(before, cx)?;
                let a_places = collect_top_places(after, cx)?;
                let mut pairs = Vec::new();
                let mut used_a = vec![false; a_places.len()];
                for bp in b_places {
                    cx.check(Kind::Work, 1)?;
                    let mut paired = None;
                    for (ap, used) in a_places.iter().zip(used_a.iter_mut()) {
                        if !*used && ap.place_id() == bp.place_id() {
                            *used = true;
                            paired = Some(match ap {
                                PlaceRef::Space { id, space, source } => PlaceRef::Space {
                                    id: id.clone(),
                                    space,
                                    source: source.clone(),
                                },
                                PlaceRef::Sheet { id, sheet } => PlaceRef::Sheet {
                                    id: id.clone(),
                                    sheet,
                                },
                            });
                            break;
                        }
                    }
                    pairs.push((Some(bp), paired));
                }
                for (ap, used) in a_places.into_iter().zip(used_a) {
                    if !used {
                        pairs.push((None, Some(ap)));
                    }
                }
                pairs
            }
            (Some(bp_id), Some(ap_id)) => {
                let bp = find_place(before, bp_id, cx)?
                    .ok_or(DiffError::InvalidOption("/before_place"))?;
                let ap = find_place(after, ap_id, cx)?
                    .ok_or(DiffError::InvalidOption("/after_place"))?;
                vec![(Some(bp), Some(ap))]
            }
            (Some(bp_id), None) => {
                let bp = find_place(before, bp_id, cx)?
                    .ok_or(DiffError::InvalidOption("/before_place"))?;
                let ap = find_place(after, bp_id, cx)?;
                vec![(Some(bp), ap)]
            }
            (None, Some(ap_id)) => {
                let ap = find_place(after, ap_id, cx)?
                    .ok_or(DiffError::InvalidOption("/after_place"))?;
                let bp = find_place(before, ap_id, cx)?;
                vec![(bp, Some(ap))]
            }
        };

    // 単位と座標軸の互換性を先にすべて検査し、比較不能なら途中で結果を返さず失敗させる
    for (bp, ap) in &place_pairs {
        if let (Some(b), Some(a)) = (bp, ap) {
            let label = if b.place_id() == a.place_id() {
                b.place_id().to_owned()
            } else {
                format!("{} -> {}", b.place_id(), a.place_id())
            };
            if b.unit() != a.unit() {
                cx.report(
                    Diagnostic::new(codes::DRAWING_DIFF_UNIT_MIXED)
                        .with("place", label.as_str())
                        .with("before", Value::Key(unit_key(b.unit())))
                        .with("after", Value::Key(unit_key(a.unit())))
                        .at(b.source()),
                );
                return Err(DiffError::UnitMismatch {
                    place: label,
                    before: b.unit(),
                    after: a.unit(),
                });
            }
            if b.axes() != a.axes() {
                cx.report(
                    Diagnostic::new(codes::DRAWING_DIFF_AXES_MIXED)
                        .with("place", label.as_str())
                        .with("before", Value::Key(axes_key(b.axes())))
                        .with("after", Value::Key(axes_key(a.axes())))
                        .at(b.source()),
                );
                return Err(DiffError::AxesMismatch {
                    place: label,
                    before: b.axes(),
                    after: a.axes(),
                });
            }
        }
    }

    let mut places = Vec::with_capacity(place_pairs.len());
    let mut summary = DiffSummary::default();
    let mut all_filtered: Vec<DiffItem> = Vec::new();
    let mut filtered_total: u64 = 0;
    let page_start = options.offset;
    let page_end = options.offset.saturating_add(options.limit);

    for (bp, ap) in place_pairs {
        let unit = bp
            .as_ref()
            .or(ap.as_ref())
            .map_or(Unit::Unknown, PlaceRef::unit);
        places.push(DiffPlace {
            before_place: bp.as_ref().map(|p| p.place_id().to_owned()),
            after_place: ap.as_ref().map(|p| p.place_id().to_owned()),
            unit,
        });

        let b_elems = match &bp {
            Some(p) => p.extract(before, cx)?,
            None => Vec::new(),
        };
        let a_elems = match &ap {
            Some(p) => p.extract(after, cx)?,
            None => Vec::new(),
        };
        summary.before_elements = summary.before_elements.saturating_add(b_elems.len() as u64);
        summary.after_elements = summary.after_elements.saturating_add(a_elems.len() as u64);

        let pairs = if !b_elems.is_empty() && !a_elems.is_empty() {
            match_place(
                &b_elems,
                &a_elems,
                options.matching,
                options.geometry_tolerance,
                options.angle_tolerance,
                match_tolerance,
                cx,
            )?
        } else {
            Vec::new()
        };

        let mut b_pair: Vec<Option<usize>> = vec![None; b_elems.len()];
        let mut a_matched = vec![false; a_elems.len()];
        for (pi, pair) in pairs.iter().enumerate() {
            if let Some(slot) = b_pair.get_mut(pair.before_idx) {
                *slot = Some(pi);
            }
            if let Some(slot) = a_matched.get_mut(pair.after_idx) {
                *slot = true;
            }
        }

        // 決定順: 比較元の入力順（削除・変更・無変更）→ 追加要素の入力順
        for (b_elem, pair_index) in b_elems.iter().zip(b_pair.iter().copied()) {
            cx.check(Kind::Work, 1)?;
            cx.check(Kind::Elements, 1)?;
            let matched = pair_index.and_then(|pi| {
                let pair = pairs.get(pi)?;
                let a_elem = a_elems.get(pair.after_idx)?;
                Some((pair, a_elem))
            });
            let (status, changes, match_kind, after_pub, displacement) = match matched {
                None => {
                    summary.removed = summary.removed.saturating_add(1);
                    (
                        DiffStatus::Removed,
                        vec![DiffChange::Removed],
                        None,
                        None,
                        None,
                    )
                }
                Some((pair, a_elem)) => {
                    match pair.match_kind {
                        DiffMatchKind::Id => {
                            summary.matched_by_id = summary.matched_by_id.saturating_add(1);
                        }
                        DiffMatchKind::Inferred => {
                            summary.matched_inferred = summary.matched_inferred.saturating_add(1);
                        }
                    }
                    let c = pair.comparison;
                    let mut ch = Vec::with_capacity(3);
                    if c.geometry_changed {
                        summary.geometry_changed = summary.geometry_changed.saturating_add(1);
                        ch.push(DiffChange::GeometryChanged);
                    }
                    if c.text_changed {
                        summary.text_changed = summary.text_changed.saturating_add(1);
                        ch.push(DiffChange::TextChanged);
                    }
                    if c.style_changed {
                        summary.style_changed = summary.style_changed.saturating_add(1);
                        ch.push(DiffChange::StyleChanged);
                    }
                    let status = if ch.is_empty() {
                        summary.unchanged = summary.unchanged.saturating_add(1);
                        ch.push(DiffChange::Unchanged);
                        DiffStatus::Unchanged
                    } else {
                        summary.modified = summary.modified.saturating_add(1);
                        DiffStatus::Modified
                    };
                    (
                        status,
                        ch,
                        Some(pair.match_kind),
                        Some(a_elem.to_public()),
                        c.displacement,
                    )
                }
            };
            if changes.iter().any(|c| filter.contains(c)) {
                let pos = filtered_total;
                filtered_total = filtered_total.saturating_add(1);
                if pos >= page_start && pos < page_end {
                    let b_pub = b_elem.to_public();
                    let item_bytes = 256_u64
                        .saturating_add(b_pub.id.len() as u64)
                        .saturating_add(after_pub.as_ref().map_or(0, |e| e.id.len() as u64));
                    cx.check(Kind::DecodedBytes, item_bytes)?;
                    all_filtered.push(DiffItem {
                        status,
                        changes,
                        match_kind,
                        before: Some(b_pub),
                        after: after_pub,
                        displacement,
                    });
                }
            }
        }

        for (a_elem, matched) in a_elems.iter().zip(a_matched.iter().copied()) {
            if matched {
                continue;
            }
            cx.check(Kind::Work, 1)?;
            cx.check(Kind::Elements, 1)?;
            summary.added = summary.added.saturating_add(1);
            if filter.contains(&DiffChange::Added) {
                let pos = filtered_total;
                filtered_total = filtered_total.saturating_add(1);
                if pos >= page_start && pos < page_end {
                    let a_pub = a_elem.to_public();
                    let item_bytes = 256_u64.saturating_add(a_pub.id.len() as u64);
                    cx.check(Kind::DecodedBytes, item_bytes)?;
                    all_filtered.push(DiffItem {
                        status: DiffStatus::Added,
                        changes: vec![DiffChange::Added],
                        match_kind: None,
                        before: None,
                        after: Some(a_pub),
                        displacement: None,
                    });
                }
            }
        }
    }

    let next_offset = (page_end < filtered_total).then_some(page_end);
    Ok(DiffResult {
        matching: options.matching,
        geometry_tolerance: options.geometry_tolerance,
        angle_tolerance: options.angle_tolerance,
        match_tolerance,
        places,
        summary,
        items: all_filtered,
        total: filtered_total,
        next_offset,
    })
}
