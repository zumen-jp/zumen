//! 図面モデル（[`Drawing2D`]）の指定空間・用紙・範囲から、明示的な表（`ACAD_TABLE`）・罫線表・表題欄を
//! 構造化して抽出する決定的な L3 解析（#945）。
//!
//! - 罫線の整列・交差・セル閉合・文字境界判定は `zumen-geom2d::topology::Grid`（間隔 = `tolerance / 4`）の
//!   整数格子で行う。
//! - 明示的な表（[`ExtractedTableKind::Explicit`]）と幾何罫線から抽出した表（[`ExtractedTableKind::Ruled`]）、
//!   および SXF 表題欄属性（[`ExtractedTitleBlockKind::SxfAttribute`]）・記号属性（[`ExtractedTitleBlockKind::SymbolAttribute`]）・
//!   罫線と文字から抽出した表題欄（[`ExtractedTitleBlockKind::Ruled`]）を型で明確に区別する。
//! - 斜め線・隙間・重なり・曖昧なセル結合・文字の境界跨ぎ・枠外文字は黙って補完・誤結合せず、
//!   [`ExtractIssue`] として理由・元要素 ID・出所を返す。
//! - 予算（`work`・`decoded_bytes`・`elements`・`segments`）と中断（[`Cx`]）を共有し、停止時は部分結果を返さない。

mod grid;
mod text;
mod title_block;

use std::cmp::Ordering;
use std::collections::BTreeSet;

use zumen_base::{Cx, Kind, Ref, Stop};
use zumen_geom2d::topology::Grid;

use crate::{
    Drawing2D, Element, Length, ModelPoint, PaperPoint, Shape, Sheet, SheetId, SpaceId, Unit, id,
};

/// 既定の許容差（対象空間・用紙の長さの単位）。`measure`・`intersect`・`regions`・`construct` とそろえる。
pub const DEFAULT_TOLERANCE: f64 = 0.001;

/// 抽出対象とする図面内の場所。空間と用紙を混ぜない。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetPlace {
    /// 実寸の空間
    Space(SpaceId),
    /// 用紙
    Sheet(SheetId),
}

/// 2 次元の軸平行な範囲。座標は対象空間・用紙の単位。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bbox {
    /// X の最小
    pub min_x: f64,
    /// Y の最小
    pub min_y: f64,
    /// X の最大
    pub max_x: f64,
    /// Y の最大
    pub max_y: f64,
}

impl Bbox {
    /// 有限かつ `min <= max` の範囲を作る。負の 0 は正の 0 にそろえる。
    pub fn new(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Option<Self> {
        if !(min_x.is_finite()
            && min_y.is_finite()
            && max_x.is_finite()
            && max_y.is_finite()
            && min_x <= max_x
            && min_y <= max_y)
        {
            return None;
        }
        Some(Self {
            min_x: positive_zero(min_x),
            min_y: positive_zero(min_y),
            max_x: positive_zero(max_x),
            max_y: positive_zero(max_y),
        })
    }

    /// 1 点だけの範囲。
    pub(crate) fn from_point(x: f64, y: f64) -> Option<Self> {
        Self::new(x, y, x, y)
    }

    /// 2 点を含む最小の範囲。
    pub(crate) fn from_segment(a: [f64; 2], b: [f64; 2]) -> Option<Self> {
        Self::new(
            a[0].min(b[0]),
            a[1].min(b[1]),
            a[0].max(b[0]),
            a[1].max(b[1]),
        )
    }

    /// 別の範囲と重なるか接する。
    pub fn overlaps(&self, other: &Self) -> bool {
        self.min_x <= other.max_x
            && self.max_x >= other.min_x
            && self.min_y <= other.max_y
            && self.max_y >= other.min_y
    }

    /// 別の範囲と内部で重なる（許容差を超える重なりを持つ）。
    pub(crate) fn overlaps_interior(&self, other: &Self, tolerance: f64) -> bool {
        let ix = self.max_x.min(other.max_x) - self.min_x.max(other.min_x);
        let iy = self.max_y.min(other.max_y) - self.min_y.max(other.min_y);
        ix > tolerance && iy > tolerance
    }

    /// 2 つの範囲を囲む最小の範囲。
    pub(crate) fn union(&self, other: &Self) -> Self {
        Self {
            min_x: positive_zero(self.min_x.min(other.min_x)),
            min_y: positive_zero(self.min_y.min(other.min_y)),
            max_x: positive_zero(self.max_x.max(other.max_x)),
            max_y: positive_zero(self.max_y.max(other.max_y)),
        }
    }

    /// 点が範囲（許容差で広げた境界を含む）の中にある。
    pub(crate) fn contains_point(&self, x: f64, y: f64, tolerance: f64) -> bool {
        x >= self.min_x - tolerance
            && x <= self.max_x + tolerance
            && y >= self.min_y - tolerance
            && y <= self.max_y + tolerance
    }

    /// 幅。
    pub(crate) fn width(&self) -> f64 {
        self.max_x - self.min_x
    }

    /// 高さ。
    pub(crate) fn height(&self) -> f64 {
        self.max_y - self.min_y
    }
}

/// 抽出の条件。
#[derive(Clone, Debug, PartialEq)]
pub struct ExtractOptions {
    /// 絞り込む範囲。`None` なら空間または用紙の全体を対象とする。
    pub region: Option<Bbox>,
    /// 罫線の整列・接続・境界判定の許容差（正の有限値）。既定は [`DEFAULT_TOLERANCE`]。
    pub tolerance: f64,
    /// 表（明示的な表と罫線表）を抽出するか。
    pub include_tables: bool,
    /// 表題欄（SXF 属性・記号属性・罫線表題欄）を抽出するか。
    pub include_title_blocks: bool,
}

impl Default for ExtractOptions {
    fn default() -> Self {
        Self {
            region: None,
            tolerance: DEFAULT_TOLERANCE,
            include_tables: true,
            include_title_blocks: true,
        }
    }
}

/// 抽出した表の由来。明示的な要素と幾何からの検出を型で区別する。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExtractedTableKind {
    /// `ACAD_TABLE` などの明示的な表要素
    Explicit,
    /// 直交する線分・折れ線と文字から幾何抽出した罫線表
    Ruled,
}

/// 抽出した表題欄の由来。明示的な属性と幾何からの検出を型で区別する。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExtractedTitleBlockKind {
    /// SXF の図面表題欄属性（`drawing_attribute_feature`）
    SxfAttribute,
    /// 記号配置が持つ明示的な属性（`ATTRIB`）
    SymbolAttribute,
    /// 用紙枠・外枠・罫線格子と文字の位置関係から幾何抽出した表題欄
    Ruled,
}

/// 罫線表題欄が用紙枠・外枠のどの位置に接しているか。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TitleBlockAnchor {
    /// 右下
    BottomRight,
    /// 左下
    BottomLeft,
    /// 右上
    TopRight,
    /// 左上
    TopLeft,
    /// 下辺全体
    Bottom,
    /// 右辺全体
    Right,
    /// 上辺全体
    Top,
    /// 左辺全体
    Left,
    /// 枠内に含まれる
    Frame,
}

/// 抽出した表の 1 セル。結合セルは左上の起点セルだけを 1 件として返す。
#[derive(Clone, Debug, PartialEq)]
pub struct ExtractedTableCell {
    /// 0 始まりの行番号（上から下）
    pub row: u32,
    /// 0 始まりの列番号（左から右）
    pub column: u32,
    /// 結合する行数（1 以上）
    pub row_span: u32,
    /// 結合する列数（1 以上）
    pub col_span: u32,
    /// セル内の文字。空欄は空文字列で、推測して埋めない
    pub text: String,
    /// `ACAD_TABLE` のセルが記号を指すときの記号名
    pub symbol: Option<String>,
    /// セルの範囲
    pub bbox: Bbox,
    /// セル内の文字の元要素の公開 ID（読む順）
    pub text_element_ids: Vec<String>,
    /// セルを囲む罫線または明示的な表の元要素の公開 ID（決定順）
    pub border_element_ids: Vec<String>,
    /// このセルに関わる元要素の出所（重複なし・決定順）
    pub sources: Vec<Ref>,
}

/// 抽出した 1 つの表。
#[derive(Clone, Debug, PartialEq)]
pub struct ExtractedTable {
    /// 表の由来（明示的か罫線抽出か）
    pub kind: ExtractedTableKind,
    /// 明示的な表要素の公開 ID。罫線表は複数要素から成るため `None`
    pub id: Option<String>,
    /// 行数
    pub rows: u32,
    /// 列数
    pub columns: u32,
    /// 表の範囲
    pub bbox: Bbox,
    /// セルの一覧（`row`, `column` の昇順）
    pub cells: Vec<ExtractedTableCell>,
    /// この表を構成する全元要素の公開 ID（重複なし・決定順）
    pub element_ids: Vec<String>,
    /// この表を構成する全元要素の出所（重複なし・決定順）
    pub sources: Vec<Ref>,
}

/// 抽出した表題欄の 1 項目。
#[derive(Clone, Debug, PartialEq)]
pub struct ExtractedTitleBlockItem {
    /// 形式が明示する共通キー（SXF の表題欄属性のみ）。幾何抽出や `ATTRIB` から推測しない
    pub key: Option<String>,
    /// 元の項目名・属性タグ・見出しセルの文字。翻訳しない
    pub label: String,
    /// 属性定義のプロンプト（`symbol_attribute` で非空のときのみ）
    pub prompt: Option<String>,
    /// 値または幾何抽出の値候補。空欄は空文字列で、推測して埋めない
    pub value: String,
    /// 非表示属性であるか（`symbol_attribute` のみ）
    pub hidden: bool,
    /// 項目の位置範囲。SXF の表題欄属性など座標を持たない場合は `None`
    pub bbox: Option<Bbox>,
    /// 項目名・タグの元要素の公開 ID
    pub label_element_ids: Vec<String>,
    /// 値の元要素の公開 ID
    pub value_element_ids: Vec<String>,
    /// この項目の元要素の出所（重複なし・決定順）
    pub sources: Vec<Ref>,
}

/// 抽出した 1 つの表題欄。
#[derive(Clone, Debug, PartialEq)]
pub struct ExtractedTitleBlock {
    /// 表題欄の由来
    pub kind: ExtractedTitleBlockKind,
    /// 記号配置の公開 ID（`symbol_attribute` のみ）
    pub id: Option<String>,
    /// 記号定義の名前（`symbol_attribute` のみ）
    pub symbol_name: Option<String>,
    /// 罫線表題欄の元になった [`ExtractOutput::tables`] の 0 始まり位置（`ruled` かつ表も含むとき）
    pub table_index: Option<u32>,
    /// 用紙枠・外枠に対する表題欄の配置（`ruled` で枠との関係が分かったとき）
    pub anchor: Option<TitleBlockAnchor>,
    /// 表題欄の範囲。SXF 属性は `None`
    pub bbox: Option<Bbox>,
    /// 項目の一覧
    pub items: Vec<ExtractedTitleBlockItem>,
    /// この表題欄を構成する全元要素の公開 ID（重複なし・決定順）
    pub element_ids: Vec<String>,
    /// この表題欄を構成する全元要素の出所（重複なし・決定順）
    pub sources: Vec<Ref>,
}

/// 抽出時に検出した異常・曖昧さの理由。
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum IssueReason {
    /// 表・罫線格子に接する、または交差する斜め線
    DiagonalLine,
    /// 閉じていない罫線・隙間・セル内に突き出た途切れ線
    LineGap,
    /// 同一罫線上で許容差を超えて重なる線分
    OverlappingLines,
    /// 矩形で表せない（L 字型など）曖昧なセル結合
    AmbiguousMerge,
    /// セル境界に載る、または境界を跨ぐ文字
    TextCrossingBoundary,
    /// 用紙枠・外枠・表枠の外にある文字
    TextOutsideFrame,
    /// 項目名と値の対応を一意に決められない表題欄セル
    AmbiguousTitleItem,
    /// 空間的に重なる 2 つの表
    OverlappingTables,
    /// 非有限座標や整数格子の範囲外の図形
    InvalidGeometry,
    /// 格子のセル数が上限を超えたため解析を省いた
    GridLimit,
}

impl IssueReason {
    /// 診断カタログの `reason` キー。
    pub const fn as_key(self) -> &'static str {
        match self {
            Self::DiagonalLine => "diagonal-line",
            Self::LineGap => "line-gap",
            Self::OverlappingLines => "overlapping-lines",
            Self::AmbiguousMerge => "ambiguous-merge",
            Self::TextCrossingBoundary => "text-crossing-boundary",
            Self::TextOutsideFrame => "text-outside-frame",
            Self::AmbiguousTitleItem => "ambiguous-title-item",
            Self::OverlappingTables => "overlapping-tables",
            Self::InvalidGeometry => "invalid-geometry",
            Self::GridLimit => "grid-limit",
        }
    }
}

/// 抽出時に検出した異常・曖昧さの記録。黙って誤結合せず理由と場所を返す。
#[derive(Clone, Debug, PartialEq)]
pub struct ExtractIssue {
    /// 問題のある元要素または対象の公開 ID
    pub element_id: String,
    /// 理由
    pub reason: IssueReason,
    /// 元要素の出所
    pub source: Ref,
    /// 該当箇所の範囲（座標がある場合）
    pub bbox: Option<Bbox>,
}

/// 抽出の全体の出力。
#[derive(Clone, Debug, PartialEq)]
pub struct ExtractOutput {
    /// 対象とした空間または用紙の公開 ID
    pub from: String,
    /// 対象空間の長さの単位。用紙なら [`Unit::Millimeter`]
    pub unit: Unit,
    /// 使用した許容差
    pub tolerance: f64,
    /// `zumen-geom2d::topology::Grid` の整数格子の間隔（`tolerance / 4`）
    pub grid_spacing: f64,
    /// 用紙枠または検出した外枠の範囲
    pub outer_frame: Option<Bbox>,
    /// 抽出した表の一覧
    pub tables: Vec<ExtractedTable>,
    /// 抽出した表題欄の一覧
    pub title_blocks: Vec<ExtractedTitleBlock>,
    /// 抽出時に見つけた異常・曖昧さ（決定順・重複なし）
    pub issues: Vec<ExtractIssue>,
}

/// 抽出を開始または完了できなかった失敗。
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExtractError {
    /// 許容差が正の有限値でないか、整数格子の間隔が 0 に丸められる
    InvalidTolerance,
    /// 範囲が有限でないか、`min > max`
    InvalidRegion,
    /// 指定した空間または用紙が図面にない
    PlaceNotFound,
    /// 座標が整数格子の範囲を超える
    NumericRange,
    /// 確保に失敗した
    Allocation,
    /// 予算超過または中断による停止（部分結果は返さない）
    Stopped(Stop),
}

impl From<Stop> for ExtractError {
    fn from(stop: Stop) -> Self {
        Self::Stopped(stop)
    }
}

/// 座標と同一空間の長さを持つ点（モデル空間または用紙）。
pub(crate) trait PlanarPoint: Copy {
    fn xy(self) -> [f64; 2];
    fn same_space_length(self, length: Length) -> Option<f64>;
}

impl PlanarPoint for ModelPoint {
    fn xy(self) -> [f64; 2] {
        [self.x, self.y]
    }

    fn same_space_length(self, length: Length) -> Option<f64> {
        match length {
            Length::Model(model) if model.space == self.space => Some(model.value),
            Length::Model(_) | Length::Paper(_) => None,
        }
    }
}

impl PlanarPoint for PaperPoint {
    fn xy(self) -> [f64; 2] {
        [self.x, self.y]
    }

    fn same_space_length(self, length: Length) -> Option<f64> {
        match length {
            Length::Paper(paper) => Some(paper.0),
            Length::Model(_) => None,
        }
    }
}

/// 公開 ID（`space/0`・`sheet/0`・`sheet/h22` など）から抽出対象の場所と単位を解決する。
pub fn resolve_place(
    drawing: &Drawing2D,
    from: &str,
    cx: &mut Cx<'_>,
) -> Result<Option<(TargetPlace, String, Unit)>, Stop> {
    for space in &drawing.spaces {
        cx.check(Kind::Work, 2)?;
        let place = id::space(space.id);
        if place == from {
            return Ok(Some((TargetPlace::Space(space.id), place, space.unit)));
        }
    }
    let mut sheets = id::SheetNamer::default();
    for sheet in &drawing.sheets {
        cx.check(Kind::Work, 4)?;
        let place = sheets.next(sheet);
        if place == from {
            return Ok(Some((
                TargetPlace::Sheet(sheet.id),
                place,
                Unit::Millimeter,
            )));
        }
    }
    Ok(None)
}

/// 図面の指定した空間または用紙から、表と表題欄を構造化して抽出する。
///
/// 予算超過または中断時は `Err(ExtractError::Stopped(_))` を返し、部分結果は返さない。
pub fn extract(
    drawing: &Drawing2D,
    target: TargetPlace,
    options: &ExtractOptions,
    cx: &mut Cx<'_>,
) -> Result<ExtractOutput, ExtractError> {
    cx.check(Kind::Work, 1)?;
    let probe_grid =
        Grid::new([0.0, 0.0], options.tolerance).map_err(|_| ExtractError::InvalidTolerance)?;
    let grid_spacing = probe_grid.spacing();
    if let Some(region) = options.region
        && Bbox::new(region.min_x, region.min_y, region.max_x, region.max_y).is_none()
    {
        return Err(ExtractError::InvalidRegion);
    }

    match target {
        TargetPlace::Space(space_id) => {
            let space = drawing
                .spaces
                .iter()
                .find(|s| s.id == space_id)
                .ok_or(ExtractError::PlaceNotFound)?;
            let place = id::space(space.id);
            let include_sxf_title_blocks = drawing.sheets.is_empty();
            extract_from_elements(
                drawing,
                &place,
                space.unit,
                None,
                &space.elements,
                include_sxf_title_blocks,
                options,
                grid_spacing,
                cx,
            )
        }
        TargetPlace::Sheet(sheet_id) => {
            let mut sheets = id::SheetNamer::default();
            let mut found: Option<(&Sheet, String)> = None;
            for sheet in &drawing.sheets {
                cx.check(Kind::Work, 2)?;
                let place = sheets.next(sheet);
                if sheet.id == sheet_id {
                    found = Some((sheet, place));
                    break;
                }
            }
            let (sheet, place) = found.ok_or(ExtractError::PlaceNotFound)?;
            let sheet_frame = sheet.size.and_then(|[w, h]| {
                if w.0 > 0.0 && h.0 > 0.0 {
                    Bbox::new(0.0, 0.0, w.0, h.0)
                } else {
                    None
                }
            });
            extract_from_elements(
                drawing,
                &place,
                Unit::Millimeter,
                sheet_frame,
                &sheet.elements,
                true,
                options,
                grid_spacing,
                cx,
            )
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn extract_from_elements<P: PlanarPoint>(
    drawing: &Drawing2D,
    place: &str,
    unit: Unit,
    sheet_frame: Option<Bbox>,
    elements: &[Element<P>],
    include_sxf_title_blocks: bool,
    options: &ExtractOptions,
    grid_spacing: f64,
    cx: &mut Cx<'_>,
) -> Result<ExtractOutput, ExtractError> {
    let mut issues: Vec<ExtractIssue> = Vec::new();
    let mut explicit_tables: Vec<ExtractedTable> = Vec::new();
    let mut symbol_title_blocks: Vec<ExtractedTitleBlock> = Vec::new();
    let mut raw_segments: Vec<grid::RawSegment> = Vec::new();
    let mut texts: Vec<text::TextItem> = Vec::new();
    let mut other_geometry_boxes: Vec<Bbox> = Vec::new();

    let mut namer = id::Namer::new(place);
    for (index, element) in elements.iter().enumerate() {
        cx.check(Kind::Work, 2)?;
        cx.check(Kind::DecodedBytes, 64)?;
        let element_id = namer.next(index, element);
        match &element.shape {
            Shape::Line { start, end } => {
                grid::collect_line(
                    start.xy(),
                    end.xy(),
                    &element_id,
                    &element.source,
                    options.region,
                    &mut raw_segments,
                    &mut issues,
                    cx,
                )?;
            }
            Shape::Polyline(polyline) => {
                grid::collect_polyline(
                    polyline,
                    &element_id,
                    &element.source,
                    options.region,
                    &mut raw_segments,
                    &mut issues,
                    cx,
                )?;
            }
            Shape::Text(t) => {
                text::collect_text(
                    t,
                    index,
                    &element_id,
                    &element.source,
                    options.region,
                    &mut texts,
                    &mut issues,
                    cx,
                )?;
            }
            Shape::Formatted(ft) => {
                text::collect_formatted(
                    ft,
                    index,
                    &element_id,
                    &element.source,
                    options.region,
                    &mut texts,
                    &mut issues,
                    cx,
                )?;
            }
            Shape::Table(table) => {
                if options.include_tables {
                    collect_explicit_table(
                        table,
                        &element_id,
                        &element.source,
                        options.region,
                        &mut explicit_tables,
                        &mut issues,
                        cx,
                    )?;
                }
            }
            Shape::Symbol(symbol) => {
                if options.include_title_blocks && !symbol.attributes.is_empty() {
                    title_block::collect_symbol_title_block(
                        drawing,
                        symbol,
                        &element_id,
                        &element.source,
                        options.region,
                        &mut symbol_title_blocks,
                        &mut issues,
                        cx,
                    )?;
                }
                if let Some(bbox) =
                    Bbox::from_point(symbol.position.xy()[0], symbol.position.xy()[1])
                {
                    other_geometry_boxes.push(bbox);
                }
            }
            Shape::Circle { center, .. } => {
                let [x, y] = center.xy();
                if let Some(bbox) = Bbox::from_point(x, y) {
                    other_geometry_boxes.push(bbox);
                }
            }
            Shape::Point(point) => {
                let [x, y] = point.position.xy();
                if let Some(bbox) = Bbox::from_point(x, y) {
                    other_geometry_boxes.push(bbox);
                }
            }
            _ => {}
        }
    }

    // 罫線格子（表および罫線表題欄の基盤）の検出
    let ruled = grid::detect_ruled_grids(
        &raw_segments,
        &texts,
        &other_geometry_boxes,
        sheet_frame,
        options.tolerance,
        &mut issues,
        cx,
    )?;

    // 文字を各罫線表セルに割り当て、境界跨ぎ・枠外文字を診断する
    let mut ruled_tables = text::assign_texts_to_tables(
        ruled.grids,
        &texts,
        ruled.grid,
        ruled.outer_frame,
        sheet_frame,
        options.region,
        options.tolerance,
        &mut issues,
        cx,
    )?;

    // 表の最終一覧を確定順に並べる（明示的な表 → 罫線表。表題欄からの index 参照もこの順に合わせる）
    sort_tables(&mut explicit_tables, cx)?;
    sort_ruled_tables(&mut ruled_tables, cx)?;

    // 表どうしの空間的な重なりを診断する
    check_overlapping_tables(
        &explicit_tables,
        &ruled_tables,
        options.tolerance,
        &mut issues,
        cx,
    )?;

    let mut tables: Vec<ExtractedTable> = Vec::new();
    let mut ruled_table_indices: Vec<Option<u32>> = Vec::new();
    if options.include_tables {
        let total = explicit_tables.len().saturating_add(ruled_tables.len());
        cx.check(Kind::DecodedBytes, (total as u64).saturating_mul(128))?;
        tables
            .try_reserve(total)
            .map_err(|_| ExtractError::Allocation)?;
        tables.extend(explicit_tables);
        for rt in &ruled_tables {
            let idx = u32::try_from(tables.len()).map_err(|_| ExtractError::NumericRange)?;
            ruled_table_indices.push(Some(idx));
            tables.push(rt.table.clone());
        }
    } else {
        ruled_table_indices.resize(ruled_tables.len(), None);
    }

    let mut title_blocks: Vec<ExtractedTitleBlock> = Vec::new();
    if options.include_title_blocks {
        // 1. SXF 明示的表題欄属性（文書レベル、region 指定がないとき）
        if include_sxf_title_blocks && options.region.is_none() {
            title_block::collect_sxf_title_blocks(drawing, &mut title_blocks, cx)?;
        }
        // 2. 記号属性（ATTRIB）由来の表題欄
        title_blocks.extend(symbol_title_blocks);
        // 3. 罫線格子と文字・用紙枠/外枠からの幾何抽出表題欄
        title_block::extract_ruled_title_blocks(
            &ruled_tables,
            &ruled_table_indices,
            ruled.outer_frame,
            sheet_frame,
            options.tolerance,
            &mut title_blocks,
            &mut issues,
            cx,
        )?;
    }

    sort_and_dedup_issues(&mut issues, cx)?;

    Ok(ExtractOutput {
        from: place.to_owned(),
        unit,
        tolerance: options.tolerance,
        grid_spacing,
        outer_frame: ruled.outer_frame,
        tables,
        title_blocks,
        issues,
    })
}

fn collect_explicit_table<P: PlanarPoint>(
    table: &crate::Table<P>,
    element_id: &str,
    source: &Ref,
    region: Option<Bbox>,
    out: &mut Vec<ExtractedTable>,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    let rows = table.row_heights.len();
    let cols = table.column_widths.len();
    if rows == 0 || cols == 0 {
        issues.push(ExtractIssue {
            element_id: element_id.to_owned(),
            reason: IssueReason::InvalidGeometry,
            source: source.clone(),
            bbox: None,
        });
        return Ok(());
    }
    let [dx, dy] = table.direction;
    let norm = libm::hypot(dx, dy);
    let [px, py] = table.position.xy();
    if !(px.is_finite() && py.is_finite() && norm.is_finite() && norm > 0.0) {
        issues.push(ExtractIssue {
            element_id: element_id.to_owned(),
            reason: IssueReason::InvalidGeometry,
            source: source.clone(),
            bbox: None,
        });
        return Ok(());
    }
    let (ux, uy) = (dx / norm, dy / norm);
    let mut row_offsets = Vec::new();
    let mut col_offsets = Vec::new();
    row_offsets
        .try_reserve(rows + 1)
        .map_err(|_| ExtractError::Allocation)?;
    col_offsets
        .try_reserve(cols + 1)
        .map_err(|_| ExtractError::Allocation)?;
    row_offsets.push(0.0_f64);
    let mut y_acc = 0.0_f64;
    for &h_len in &table.row_heights {
        cx.check(Kind::Work, 1)?;
        let Some(h) = table.position.same_space_length(h_len) else {
            issues.push(ExtractIssue {
                element_id: element_id.to_owned(),
                reason: IssueReason::InvalidGeometry,
                source: source.clone(),
                bbox: None,
            });
            return Ok(());
        };
        if !h.is_finite() || h < 0.0 {
            issues.push(ExtractIssue {
                element_id: element_id.to_owned(),
                reason: IssueReason::InvalidGeometry,
                source: source.clone(),
                bbox: None,
            });
            return Ok(());
        }
        y_acc += h;
        row_offsets.push(y_acc);
    }
    col_offsets.push(0.0_f64);
    let mut x_acc = 0.0_f64;
    for &w_len in &table.column_widths {
        cx.check(Kind::Work, 1)?;
        let Some(w) = table.position.same_space_length(w_len) else {
            issues.push(ExtractIssue {
                element_id: element_id.to_owned(),
                reason: IssueReason::InvalidGeometry,
                source: source.clone(),
                bbox: None,
            });
            return Ok(());
        };
        if !w.is_finite() || w < 0.0 {
            issues.push(ExtractIssue {
                element_id: element_id.to_owned(),
                reason: IssueReason::InvalidGeometry,
                source: source.clone(),
                bbox: None,
            });
            return Ok(());
        }
        x_acc += w;
        col_offsets.push(x_acc);
    }

    let rect_bbox = |x0: f64, y0: f64, x1: f64, y1: f64| -> Option<Bbox> {
        let corners = [
            (px + x0 * ux + y0 * uy, py + x0 * uy - y0 * ux),
            (px + x1 * ux + y0 * uy, py + x1 * uy - y0 * ux),
            (px + x1 * ux + y1 * uy, py + x1 * uy - y1 * ux),
            (px + x0 * ux + y1 * uy, py + x0 * uy - y1 * ux),
        ];
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for (cx_p, cy_p) in corners {
            if !(cx_p.is_finite() && cy_p.is_finite()) {
                return None;
            }
            min_x = min_x.min(cx_p);
            min_y = min_y.min(cy_p);
            max_x = max_x.max(cx_p);
            max_y = max_y.max(cy_p);
        }
        Bbox::new(min_x, min_y, max_x, max_y)
    };

    let Some(table_bbox) = rect_bbox(0.0, 0.0, x_acc, y_acc) else {
        issues.push(ExtractIssue {
            element_id: element_id.to_owned(),
            reason: IssueReason::InvalidGeometry,
            source: source.clone(),
            bbox: None,
        });
        return Ok(());
    };
    if let Some(region) = region
        && !table_bbox.overlaps(&region)
    {
        return Ok(());
    }

    let expected_cells = rows.checked_mul(cols).ok_or(ExtractError::NumericRange)?;
    if table.cells.len() != expected_cells {
        issues.push(ExtractIssue {
            element_id: element_id.to_owned(),
            reason: IssueReason::InvalidGeometry,
            source: source.clone(),
            bbox: Some(table_bbox),
        });
        return Ok(());
    }

    cx.check(Kind::Elements, expected_cells as u64)?;
    cx.check(Kind::Work, (expected_cells as u64).saturating_mul(2))?;
    cx.check(
        Kind::DecodedBytes,
        (expected_cells as u64).saturating_mul(128),
    )?;

    let mut cells = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            cx.check(Kind::Work, 0)?;
            let Some(cell) = table.cells.get(r * cols + c) else {
                continue;
            };
            if cell.covered {
                continue;
            }
            // Drawing2D::Table の Cell::span は [col_span, row_span]
            let raw_col_span = cell.span[0].max(1) as usize;
            let raw_row_span = cell.span[1].max(1) as usize;
            let col_end = c.saturating_add(raw_col_span);
            let row_end = r.saturating_add(raw_row_span);
            let (col_end, row_end) = if col_end > cols || row_end > rows {
                issues.push(ExtractIssue {
                    element_id: element_id.to_owned(),
                    reason: IssueReason::AmbiguousMerge,
                    source: source.clone(),
                    bbox: Some(table_bbox),
                });
                (col_end.min(cols), row_end.min(rows))
            } else {
                (col_end, row_end)
            };
            let (Some(&x0), Some(&x1), Some(&y0), Some(&y1)) = (
                col_offsets.get(c),
                col_offsets.get(col_end),
                row_offsets.get(r),
                row_offsets.get(row_end),
            ) else {
                continue;
            };
            let Some(cell_bbox) = rect_bbox(x0, y0, x1, y1) else {
                continue;
            };
            let (cell_text, symbol) = match &cell.content {
                crate::CellContent::Empty => (String::new(), None),
                crate::CellContent::Text { content, spans } => {
                    let s = text::plain_text_from_spans(content, spans);
                    cx.check(Kind::DecodedBytes, s.len() as u64)?;
                    (s, None)
                }
                crate::CellContent::Symbol(key) => (String::new(), Some(key.name.clone())),
            };
            let text_element_ids = if !cell_text.is_empty() || symbol.is_some() {
                vec![element_id.to_owned()]
            } else {
                Vec::new()
            };
            cells.push(ExtractedTableCell {
                row: u32::try_from(r).map_err(|_| ExtractError::NumericRange)?,
                column: u32::try_from(c).map_err(|_| ExtractError::NumericRange)?,
                row_span: u32::try_from(row_end - r).map_err(|_| ExtractError::NumericRange)?,
                col_span: u32::try_from(col_end - c).map_err(|_| ExtractError::NumericRange)?,
                text: cell_text,
                symbol,
                bbox: cell_bbox,
                text_element_ids,
                border_element_ids: vec![element_id.to_owned()],
                sources: vec![source.clone()],
            });
        }
    }

    out.push(ExtractedTable {
        kind: ExtractedTableKind::Explicit,
        id: Some(element_id.to_owned()),
        rows: u32::try_from(rows).map_err(|_| ExtractError::NumericRange)?,
        columns: u32::try_from(cols).map_err(|_| ExtractError::NumericRange)?,
        bbox: table_bbox,
        cells,
        element_ids: vec![element_id.to_owned()],
        sources: vec![source.clone()],
    });
    Ok(())
}

fn compare_table(a: &ExtractedTable, b: &ExtractedTable) -> Ordering {
    a.kind
        .cmp(&b.kind)
        .then_with(|| b.bbox.max_y.total_cmp(&a.bbox.max_y))
        .then_with(|| a.bbox.min_x.total_cmp(&b.bbox.min_x))
        .then_with(|| a.bbox.max_x.total_cmp(&b.bbox.max_x))
        .then_with(|| b.bbox.min_y.total_cmp(&a.bbox.min_y))
        .then_with(|| a.id.cmp(&b.id))
        .then_with(|| a.element_ids.cmp(&b.element_ids))
}

fn sort_tables(tables: &mut [ExtractedTable], cx: &mut Cx<'_>) -> Result<(), ExtractError> {
    let n = tables.len() as u64;
    if n > 1 {
        let log = u64::from(tables.len().ilog2()) + 1;
        cx.check(Kind::Work, n.saturating_mul(log))?;
        tables.sort_by(compare_table);
    }
    Ok(())
}

fn sort_ruled_tables(
    tables: &mut [text::RuledTableWithMeta],
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    let n = tables.len() as u64;
    if n > 1 {
        let log = u64::from(tables.len().ilog2()) + 1;
        cx.check(Kind::Work, n.saturating_mul(log))?;
        tables.sort_by(|a, b| compare_table(&a.table, &b.table));
    }
    Ok(())
}

fn check_overlapping_tables(
    explicit: &[ExtractedTable],
    ruled: &[text::RuledTableWithMeta],
    tolerance: f64,
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    let total = explicit.len() + ruled.len();
    if total < 2 {
        return Ok(());
    }
    let pairs = (total as u64).saturating_mul((total as u64).saturating_sub(1)) / 2;
    cx.check(Kind::Work, pairs)?;
    let get = |i: usize| -> Option<&ExtractedTable> {
        if i < explicit.len() {
            explicit.get(i)
        } else {
            ruled.get(i - explicit.len()).map(|r| &r.table)
        }
    };
    for i in 0..total {
        for j in (i + 1)..total {
            cx.check(Kind::Work, 0)?;
            let (Some(a), Some(b)) = (get(i), get(j)) else {
                continue;
            };
            if a.bbox.overlaps_interior(&b.bbox, tolerance) {
                for t in [a, b] {
                    let elem_id =
                        t.id.clone()
                            .or_else(|| t.element_ids.first().cloned())
                            .unwrap_or_default();
                    let src = t.sources.first().cloned().unwrap_or_default();
                    issues.push(ExtractIssue {
                        element_id: elem_id,
                        reason: IssueReason::OverlappingTables,
                        source: src,
                        bbox: Some(t.bbox),
                    });
                }
            }
        }
    }
    Ok(())
}

fn sort_and_dedup_issues(
    issues: &mut Vec<ExtractIssue>,
    cx: &mut Cx<'_>,
) -> Result<(), ExtractError> {
    let n = issues.len() as u64;
    if n > 1 {
        let log = u64::from(issues.len().ilog2()) + 1;
        cx.check(Kind::Work, n.saturating_mul(log))?;
        issues.sort_by(|a, b| {
            a.element_id
                .cmp(&b.element_id)
                .then_with(|| a.reason.cmp(&b.reason))
                .then_with(|| a.source.cmp(&b.source))
        });
        issues.dedup_by(|a, b| {
            a.element_id == b.element_id && a.reason == b.reason && a.source == b.source
        });
    }
    Ok(())
}

pub(crate) fn positive_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

pub(crate) fn dedup_sources(sources: impl IntoIterator<Item = Ref>) -> Vec<Ref> {
    let set: BTreeSet<Ref> = sources.into_iter().collect();
    set.into_iter().collect()
}

pub(crate) fn dedup_strings(items: impl IntoIterator<Item = String>) -> Vec<String> {
    let set: BTreeSet<String> = items.into_iter().collect();
    set.into_iter().collect()
}
