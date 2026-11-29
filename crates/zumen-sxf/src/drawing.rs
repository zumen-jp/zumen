//! SFC と P21 から図面モデル（L2）への変換（決定 0022・0121・0132）。
//!
//! 用紙・レイヤ・色・線種・線幅の表と、線分・折線・円・円弧・楕円・楕円弧・スプライン・クロソイド・文字・点マーカー・
//! 寸法・引出線・バルーン・複合曲線・ハッチング・表題欄・画像を移す。既定義シンボルを名前のキーで指す。部分図は実寸の空間にし、用紙への配置をビューにする。作図グループは、置いた所にそのまま展開する。作図部品は記号の定義にする。ほかのフィーチャは、まだ移さずに診断する。

use std::collections::BTreeMap;

use zumen_base::{Diagnostic, Key, Kind, Ref, codes};
use zumen_drawing::{
    Affine, Arrowhead, Axes, Boundary, Branch, Callout, CalloutContent, Color, ColorCode,
    ColorSystem, Dimension, DimensionKind, DimensionText, Draft, Drawing2D, Edge, Element, Field,
    FieldValue, Fill, Flow, Font, FontKind, Format, FormattedText, Hatch, HatchLoop, Height,
    HeightMeaning, Horizontal, Inherit, Islands, Label, Layer, LayerId, LayerState, Length,
    LineSpacing, LineType, LineTypeDefinition, LineTypeId, LineWeight, MarkerKey, ModelLength,
    ModelPoint, ModelSize, ModelSpace, PaperLength, PaperPoint, PathKind, Pattern, PatternBasis,
    PatternLine, PatternOrigin, Piece, Point, PointLook, Polyline, Position, Resource, Rotation,
    Scaled, Shape, Sheet, SheetId, SheetItem, SpaceId, Span, Spline, Style, Symbol,
    SymbolDefinition, SymbolKey, TitleBlock, TitleItem, Underlay, UnderlayFrame, UnderlayKind,
    Unit, Vertex, Vertical, View, check_draft_bytes, check_model_bytes,
};
use zumen_sdk::{Cx, Error, Lift};

use crate::saf::AttributeFile;
use crate::{Mode, Quote, SfcRecord, SxfFile, Value, p21};

pub(crate) mod apply;
pub mod live;
pub(super) mod lower;

/// 形式固有の情報の値の型の契約のバージョン。どの `sxf.*` の名前空間も同じバージョンにする（決定 0115・0156・0157）
const SCHEMA: u32 = 2;

pub(crate) const SHEET: SheetId = SheetId(0);

/// 既定義線種のコード 1〜15 の名前（SXF の共通既定義要素の表）
pub(crate) const LINE_TYPES: [&str; 15] = [
    "continuous",
    "dashed",
    "dashed spaced",
    "long dashed dotted",
    "long dashed double-dotted",
    "long dashed triplicate-dotted",
    "dotted",
    "chain",
    "chain double dash",
    "dashed dotted",
    "double-dashed dotted",
    "dashed double-dotted",
    "double-dashed double-dotted",
    "dashed triplicate-dotted",
    "double-dashed triplicate-dotted",
];

/// 既定義線幅のコード 1〜9 の太さ（mm）
pub(crate) const WIDTHS: [f64; 9] = [0.13, 0.18, 0.25, 0.35, 0.5, 0.7, 1.0, 1.4, 2.0];

/// 既定義色のコードの数。利用者定義色は、この次から数える
const PREDEFINED_COLORS: i64 = 16;
/// 利用者定義線種の最初のコード
const USER_LINE_TYPE: i64 = 16;
/// 利用者定義線幅の最初のコード
const USER_WIDTH: i64 = 11;

/// JIS の A 列の用紙の縦長の幅と高さ（mm）。用紙サイズ種別 0〜4
const A_SIZES: [[f64; 2]; 5] = [
    [841.0, 1189.0],
    [594.0, 841.0],
    [420.0, 594.0],
    [297.0, 420.0],
    [210.0, 297.0],
];

/// 自由サイズの用紙サイズ種別
const FREE_SIZE: i64 = 9;

/// 図面表題欄の項目の、キーと項目名。引数の順（推定。docs/formats/sxf.md）
const TITLE_ITEMS: [(&str, &str); 12] = [
    ("business_name", "事業名"),
    ("construction_name", "工事名"),
    ("contract_type", "契約区分"),
    ("drawing_name", "図面名"),
    ("drawing_number", "図面番号"),
    ("drawing_type", "図面種別"),
    ("scale", "尺度"),
    ("year", "作成年"),
    ("month", "作成月"),
    ("day", "作成日"),
    ("contractor", "受注会社名"),
    ("client", "発注事業者名"),
];

impl Lift<Drawing2D> for SxfFile {
    /// SFC はフィーチャのまま、P21 は実体を同じ形のフィーチャに組み直して変換する（決定 0132）
    fn lift(&self, cx: &mut Cx) -> Result<Drawing2D, Error> {
        self.lift_with(None, cx)
    }
}

impl SxfFile {
    /// 図面モデルに変換し、属性ファイル（SAF）があれば、属性ファイル用の属性付加機構の要素に属性を結ぶ（決定 0249）
    pub fn lift_with(
        &self,
        attributes: Option<&AttributeFile>,
        cx: &mut Cx,
    ) -> Result<Drawing2D, Error> {
        // 表・複合曲線・複合図形・用紙の段階をまたいで、診断を元のレコードの順に返す（決定 0009、#624）
        cx.with_diagnostics_in_record_order(|cx| self.lift_records(attributes, cx))
    }

    fn lift_records(
        &self,
        attributes: Option<&AttributeFile>,
        cx: &mut Cx,
    ) -> Result<Drawing2D, Error> {
        let records = match self.mode() {
            Mode::Sfc => sfc_records(self),
            Mode::P21 => p21::records(self, cx)?,
        };
        self.lift_from_records(&records, attributes, cx)
    }

    pub(crate) fn lift_from_records(
        &self,
        records: &[FeatureRecord],
        attributes: Option<&AttributeFile>,
        cx: &mut Cx,
    ) -> Result<Drawing2D, Error> {
        let mut lifter = Lifter::new(records, self);
        lifter.attributes = attributes;
        lifter.run(cx)
    }
}

/// フィーチャの引数。文字列は戻したもの
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Arg {
    Text(String),
    List(Vec<Arg>),
    /// 文字列でも並びでもない値
    Other,
}

/// 変換に通すフィーチャのレコード。SFC はフィーチャのコメント、P21 は組み直したもの
pub(crate) struct FeatureRecord {
    /// 出どころのレコードの番号
    pub(crate) record: usize,
    /// `_feature` を除いた名前
    pub(crate) name: String,
    /// 診断に書く種類。SFC はフィーチャの名前、P21 は実体の名前
    pub(crate) kind: String,
    pub(crate) args: Vec<Arg>,
}

pub(crate) fn sfc_records(file: &SxfFile) -> Vec<FeatureRecord> {
    file.records()
        .iter()
        .enumerate()
        .filter(|(_, record)| record.marker().is_some())
        .filter_map(|(record, entry)| {
            let part = entry.parts().first()?;
            let name = file.bytes(part.name());
            let name = name
                .len()
                .checked_sub(b"_feature".len())
                .and_then(|end| {
                    let (head, tail) = name.split_at(end);
                    tail.eq_ignore_ascii_case(b"_feature").then_some(head)
                })
                .unwrap_or(name);
            let mut kind = String::from_utf8_lossy(name).to_ascii_lowercase();
            kind.push_str("_feature");
            Some(FeatureRecord {
                record,
                name: String::from_utf8_lossy(name).into_owned(),
                kind,
                args: part
                    .args()
                    .iter()
                    .map(|value| sfc_arg(file, value))
                    .collect(),
            })
        })
        .collect()
}

/// SFC の値を引数にする。文字列は `\'…\'` の `\\` を戻し、改行を除いて、Shift_JIS として読む
fn sfc_arg(file: &SxfFile, value: &Value) -> Arg {
    let (raw, quote) = match value {
        Value::Text { raw, quote } => (file.bytes(raw.clone()), *quote),
        Value::Token(raw) => (file.bytes(raw.clone()), Quote::Plain),
        Value::List(items) => {
            return Arg::List(items.iter().map(|item| sfc_arg(file, item)).collect());
        }
        _ => return Arg::Other,
    };
    let mut bytes = Vec::with_capacity(raw.len());
    let mut rest = raw.iter().copied().peekable();
    while let Some(byte) = rest.next() {
        if matches!(byte, b'\r' | b'\n') {
            continue;
        }
        if matches!(byte, 0x81..=0x9f | 0xe0..=0xfc) {
            bytes.push(byte);
            bytes.extend(rest.next());
            continue;
        }
        if quote == Quote::Backslash && byte == b'\\' && rest.peek() == Some(&b'\\') {
            rest.next();
        }
        bytes.push(byte);
    }
    let (text, _) = encoding_rs::SHIFT_JIS.decode_without_bom_handling(&bytes);
    Arg::Text(text.into_owned())
}

/// フィーチャのレコード
#[derive(Clone, Copy)]
struct Feature<'f> {
    /// レコードの番号
    record: usize,
    /// そのレコードのインスタンスの番号（`#n`）
    instance: Option<u64>,
    name: &'f str,
    kind: &'f str,
    args: &'f [Arg],
}

impl Feature<'_> {
    fn is(&self, name: &[u8]) -> bool {
        self.name.as_bytes().eq_ignore_ascii_case(name)
    }

    /// 複合曲線の曲線（決定 0129）。P21 から組み直した未対応の曲線も含む
    fn is_curve(&self) -> bool {
        [
            "line",
            "polyline",
            "circle",
            "arc",
            "ellipse",
            "ellipse_arc",
            "spline",
            "clothoid",
        ]
        .iter()
        .any(|name| self.name.eq_ignore_ascii_case(name))
            || (self.name.is_empty() && self.kind == "composite_curve_segment")
    }

    /// 出所。インスタンスの番号があれば、変わらないキーとして足す（決定 0156）
    fn source(&self) -> Ref {
        let at = Ref::at_record(self.record as u64);
        match self.instance {
            Some(number) => at.with_key(Key::Instance(number)),
            None => at,
        }
    }

    fn kind(&self) -> String {
        self.kind.to_owned()
    }
}

/// 複合図形の定義（sfig_org）
struct Definition {
    /// 1・2 は部分図（数学座標系・測地座標系）、3 は作図グループ、4 は作図部品
    flag: i64,
    /// 前の定義の後に書いた要素のフィーチャの添字
    members: Vec<usize>,
    /// 部分図と作図部品なら、その空間
    space: Option<SpaceId>,
    /// 定義のフィーチャ
    source: Ref,
}

/// 複合曲線（composite_curve_org）。ハッチングは、ファイルの中の順の番号（1 から）で指す
struct Composite {
    /// 前の定義の後に書いた、曲線のフィーチャの添字
    members: Vec<usize>,
    /// 定義のフィーチャの添字
    feature: usize,
}

/// 展開している画像の作図グループ。範囲を示す折れ線を、画像のアンダーレイにする
#[derive(Clone)]
struct Raster {
    /// 範囲を示す折れ線のフィーチャの添字
    outline: usize,
    /// 画像のファイルの名前
    path: String,
    /// 作図グループの定義
    definition: Ref,
}

/// 置く先の空間。点と長さを作る
trait Place {
    /// 点
    type P: Copy;
    fn point(&self, x: f64, y: f64) -> Self::P;
    fn length(&self, value: f64) -> Length;
    fn element(&self, element: Element<Self::P>, out: &mut Out);
    /// 次に足す要素を指す、拡張の付く先の位置
    fn target(&self, out: &Out) -> Position;
    /// 用紙なら、部分図を置くビューを足す
    fn view(&self, view: View, out: &mut Out) -> bool;
    /// 置く先の要素の数
    fn count(&self, out: &Out) -> usize;
    /// 置く先の `index` の要素を指す、拡張の付く先の位置
    fn placed(&self, index: usize, out: &Out) -> Option<Position>;
}

struct OnSheet;

impl Place for OnSheet {
    type P = PaperPoint;

    fn point(&self, x: f64, y: f64) -> PaperPoint {
        PaperPoint { sheet: SHEET, x, y }
    }

    fn length(&self, value: f64) -> Length {
        Length::Paper(PaperLength(value))
    }

    fn element(&self, element: Element<PaperPoint>, out: &mut Out) {
        out.order.push(SheetItem::Element(out.paper.len()));
        out.paper.push(element);
    }

    fn target(&self, out: &Out) -> Position {
        Position::Paper {
            sheet: SHEET,
            index: out.paper.len(),
        }
    }

    fn view(&self, view: View, out: &mut Out) -> bool {
        out.order.push(SheetItem::View(out.views.len()));
        out.views.push(view);
        true
    }

    fn count(&self, out: &Out) -> usize {
        out.paper.len()
    }

    fn placed(&self, index: usize, out: &Out) -> Option<Position> {
        (index < out.paper.len()).then_some(Position::Paper {
            sheet: SHEET,
            index,
        })
    }
}

struct InSpace(SpaceId);

impl Place for InSpace {
    type P = ModelPoint;

    fn point(&self, x: f64, y: f64) -> ModelPoint {
        ModelPoint {
            space: self.0,
            x,
            y,
        }
    }

    fn length(&self, value: f64) -> Length {
        Length::Model(ModelLength {
            space: self.0,
            value,
        })
    }

    fn element(&self, element: Element<ModelPoint>, out: &mut Out) {
        out.model.push(element);
    }

    fn target(&self, out: &Out) -> Position {
        Position::Model {
            space: self.0,
            index: out.model.len(),
        }
    }

    fn view(&self, _: View, _: &mut Out) -> bool {
        false
    }

    fn count(&self, out: &Out) -> usize {
        out.model.len()
    }

    fn placed(&self, index: usize, out: &Out) -> Option<Position> {
        (index < out.model.len()).then_some(Position::Model {
            space: self.0,
            index,
        })
    }
}

#[derive(Default)]
struct Out {
    paper: Vec<Element<PaperPoint>>,
    views: Vec<View>,
    order: Vec<SheetItem>,
    model: Vec<Element<ModelPoint>>,
    extensions: Vec<Draft>,
    model_bytes: u64,
}

#[derive(Clone, Copy)]
struct OutMark {
    layers: usize,
    line_types: usize,
    paper: usize,
    model: usize,
    views: usize,
    extensions: usize,
}

impl Out {
    fn mark(&self, layers: &[Layer], line_types: &[LineType]) -> OutMark {
        OutMark {
            layers: layers.len(),
            line_types: line_types.len(),
            paper: self.paper.len(),
            model: self.model.len(),
            views: self.views.len(),
            extensions: self.extensions.len(),
        }
    }

    fn charge_since(
        &mut self,
        mark: OutMark,
        layers: &[Layer],
        line_types: &[LineType],
        place: &Ref,
        cx: &mut Cx,
    ) -> Result<(), Error> {
        fn charge_slice<T: ModelSize>(
            slice: &[T],
            from: usize,
            place: &Ref,
            accounted: &mut u64,
            cx: &mut Cx,
        ) -> Result<(), Error> {
            for item in slice.get(from..).unwrap_or_default() {
                model_bytes(cx, item, place, accounted)?;
            }
            Ok(())
        }
        charge_slice(layers, mark.layers, place, &mut self.model_bytes, cx)?;
        charge_slice(
            line_types,
            mark.line_types,
            place,
            &mut self.model_bytes,
            cx,
        )?;
        charge_slice(&self.paper, mark.paper, place, &mut self.model_bytes, cx)?;
        charge_slice(&self.model, mark.model, place, &mut self.model_bytes, cx)?;
        charge_slice(&self.views, mark.views, place, &mut self.model_bytes, cx)?;
        draft_bytes(
            cx,
            &self.extensions,
            mark.extensions,
            place,
            &mut self.model_bytes,
        )?;
        Ok(())
    }
}

struct Lifter<'f> {
    features: Vec<Feature<'f>>,
    layers: Vec<Layer>,
    /// 定義のあるレイヤの数。コードは 1 から
    defined_layers: usize,
    line_types: Vec<LineType>,
    /// 利用者定義色の RGB。コードは 17 から
    colors: Vec<Option<[u8; 3]>>,
    /// 利用者定義線幅（mm）。コードは 11 から
    widths: Vec<Option<f64>>,
    /// 文字フォントの名前。コードは 1 から
    fonts: Vec<String>,
    /// 展開している画像の作図グループ
    raster: Option<Raster>,
    definitions: BTreeMap<String, Definition>,
    composites: Vec<Composite>,
    /// 属性ファイル（決定 0249）
    attributes: Option<&'f AttributeFile>,
}

/// 文書エンジンが保持する表の定義情報
#[derive(Clone)]
pub(crate) struct LifterTables {
    pub(crate) defined_layers: usize,
    pub(crate) base_layers: Vec<Layer>,
    pub(crate) base_line_types: Vec<LineType>,
    /// 空の複合曲線など、要素に現れないまま表に入った既定義線種
    pub(crate) extra_line_types: Vec<LineType>,
    pub(crate) colors: Vec<Option<[u8; 3]>>,
    pub(crate) widths: Vec<Option<f64>>,
    pub(crate) fonts: Vec<String>,
}

/// 画像の作図グループ（`$$RASTER$$` など）の枠と構成要素
#[derive(Clone)]
pub(crate) struct LiveRasterGroup {
    pub(crate) path: String,
    pub(crate) definition: Ref,
    /// グループ内のフィーチャのレコード番号（並び順）
    pub(crate) members: Vec<usize>,
    /// 範囲の枠になった折線のレコード番号
    pub(crate) outline_record: Option<usize>,
}

/// 文書エンジンの初期構築用に、変換途中の表と未確定の拡張も返す出力
pub(crate) struct LiveLiftOutput {
    pub(crate) drawing: Drawing2D,
    pub(crate) tables: LifterTables,
    pub(crate) raw_drafts: Vec<Draft>,
    pub(crate) raster_groups: Vec<LiveRasterGroup>,
}

pub(crate) fn lift_for_live(
    file: &SxfFile,
    records: &[FeatureRecord],
    attributes: Option<&AttributeFile>,
    cx: &mut Cx,
) -> Result<LiveLiftOutput, Error> {
    let mut lifter = Lifter::new(records, file);
    lifter.attributes = attributes;
    lifter.run_with_meta(cx)
}

/// 1 つのフィーチャを読んだ要素と、その要素の拡張
pub(crate) type Lifted<P> = Option<(Element<P>, Vec<Draft>)>;

pub(crate) fn lift_single_paper(
    tables: &LifterTables,
    instance: Option<u64>,
    record: &FeatureRecord,
    raster: Option<(&str, &Ref)>,
    symbol: impl FnOnce(&SymbolKey) -> Option<(SpaceId, Ref)>,
    cx: &mut Cx,
) -> Result<Lifted<PaperPoint>, Error> {
    let feature = Feature {
        record: record.record,
        instance,
        name: &record.name,
        kind: &record.kind,
        args: &record.args,
    };
    let mut lifter = Lifter {
        features: vec![feature],
        layers: Vec::new(),
        defined_layers: tables.defined_layers,
        line_types: tables.base_line_types.clone(),
        colors: tables.colors.clone(),
        widths: tables.widths.clone(),
        fonts: tables.fonts.clone(),
        raster: raster.map(|(path, def)| Raster {
            outline: 0,
            path: path.to_owned(),
            definition: def.clone(),
        }),
        definitions: BTreeMap::new(),
        composites: Vec::new(),
        attributes: None,
    };
    if feature.is(b"sfig_locate")
        && let Some(name) = lifter.args(feature).text(1)
        && let Some((space, source)) = symbol(&part(&name))
    {
        lifter.definitions.insert(
            name,
            Definition {
                flag: 4,
                members: Vec::new(),
                space: Some(space),
                source,
            },
        );
    }
    let mut out = Out::default();
    lifter.members(&[0], &OnSheet, &mut out, &mut Vec::new(), cx)?;
    Ok(out.paper.pop().map(|element| (element, out.extensions)))
}

pub(crate) fn lift_single_model(
    tables: &LifterTables,
    space: SpaceId,
    instance: Option<u64>,
    record: &FeatureRecord,
    raster: Option<(&str, &Ref)>,
    cx: &mut Cx,
) -> Result<Lifted<ModelPoint>, Error> {
    let feature = Feature {
        record: record.record,
        instance,
        name: &record.name,
        kind: &record.kind,
        args: &record.args,
    };
    let mut lifter = Lifter {
        features: vec![feature],
        layers: Vec::new(),
        defined_layers: tables.defined_layers,
        line_types: tables.base_line_types.clone(),
        colors: tables.colors.clone(),
        widths: tables.widths.clone(),
        fonts: tables.fonts.clone(),
        raster: raster.map(|(path, def)| Raster {
            outline: 0,
            path: path.to_owned(),
            definition: def.clone(),
        }),
        definitions: BTreeMap::new(),
        composites: Vec::new(),
        attributes: None,
    };
    let mut out = Out::default();
    lifter.members(&[0], &InSpace(space), &mut out, &mut Vec::new(), cx)?;
    Ok(out.model.pop().map(|element| (element, out.extensions)))
}

/// レイヤフィーチャの引数から、`id` のレイヤを読む
pub(crate) fn layer_feature(args: &[Arg], id: LayerId, source: Ref) -> Option<Layer> {
    let values = Args { values: args };
    let name = values.text(0)?;
    let visible = match values.int(1) {
        Some(flag) => flag != 0,
        None if args.len() < 2 => true,
        None => return None,
    };
    Some(Layer {
        id,
        name,
        // SXF のレイヤは表示の可否だけを持つ。印刷は表示に合わせ、編集はできるとする（推定）
        state: Some(LayerState {
            visible,
            printable: visible,
            editable: true,
            frozen: false,
        }),
        style: None,
        follows_placement: false,
        source,
        description: None,
    })
}

/// 要素が参照する未定義レイヤと既定義・未定義線種を、`Lifter::run` と同じ順で表に補う
pub(crate) fn ensure_element_tables(
    defined_layers: usize,
    layers: &mut Vec<Layer>,
    line_types: &mut Vec<LineType>,
    layer_id: LayerId,
    style: &Style,
) {
    let code = i64::from(layer_id.0);
    let defined = code >= 1 && usize::try_from(code).is_ok_and(|c| c <= defined_layers);
    if !defined && !layers.iter().any(|l| l.id == layer_id) {
        layers.push(Layer {
            id: layer_id,
            name: code.to_string(),
            state: None,
            style: None,
            follows_placement: false,
            source: Ref::default(),
            description: None,
        });
    }
    if let Inherit::Own(lt_id) = style.line_type
        && !line_types.iter().any(|lt| lt.id == lt_id)
    {
        let lt_code = i64::from(lt_id.0);
        let name = usize::try_from(lt_code - 1)
            .ok()
            .and_then(|at| LINE_TYPES.get(at))
            .map_or_else(|| lt_code.to_string(), |s| (*s).to_owned());
        line_types.push(LineType {
            id: lt_id,
            name,
            definition: None,
            source: Ref::default(),
        });
    }
}

impl<'f> Lifter<'f> {
    fn new(records: &'f [FeatureRecord], file: &SxfFile) -> Self {
        let features = records
            .iter()
            .map(|record| Feature {
                record: record.record,
                instance: file
                    .records()
                    .get(record.record)
                    .and_then(|entry| entry.id()),
                name: &record.name,
                kind: &record.kind,
                args: &record.args,
            })
            .collect();
        Self {
            features,
            layers: Vec::new(),
            defined_layers: 0,
            line_types: Vec::new(),
            colors: Vec::new(),
            widths: Vec::new(),
            fonts: Vec::new(),
            raster: None,
            definitions: BTreeMap::new(),
            composites: Vec::new(),
            attributes: None,
        }
    }

    fn run(self, cx: &mut Cx) -> Result<Drawing2D, Error> {
        Ok(self.run_with_meta(cx)?.drawing)
    }

    fn run_with_meta(mut self, cx: &mut Cx) -> Result<LiveLiftOutput, Error> {
        let mut out = Out::default();
        let mut extensions = Vec::new();
        let mut title_blocks = Vec::new();
        let mut size = None;
        let mut pending = Vec::new();
        let mut sheet_members = Vec::new();
        let mut sheet_seen = false;
        let mut order = Vec::new();
        for index in 0..self.features.len() {
            let Some(&feature) = self.features.get(index) else {
                continue;
            };
            let source = feature.source();
            work(cx, 1, &source)?;
            let prev_layers = self.layers.len();
            let prev_lts = self.line_types.len();
            let prev_tbs = title_blocks.len();
            let prev_ext = extensions.len();
            let read = if feature.is(b"layer") {
                self.layer(feature)
            } else if feature.is(b"user_defined_colour") {
                self.user_colour(feature)
            } else if feature.is(b"user_defined_font") {
                self.user_font(feature)
            } else if feature.is(b"width") {
                self.width(feature)
            } else if feature.is(b"text_font") {
                self.args(feature).text(0).map(|name| self.fonts.push(name))
            } else if feature.is(b"pre_defined_colour") || feature.is(b"pre_defined_font") {
                // 既定義のものは、コードで決まる
                Some(())
            } else if feature.is(b"drawing_sheet") {
                sheet_seen = true;
                sheet_members.append(&mut pending);
                self.sheet(feature).map(|(sheet, extension)| {
                    size = sheet;
                    extensions.push(extension);
                })
            } else if feature.is(b"sfig_org") {
                let members = core::mem::take(&mut pending);
                self.definition(feature, members, &mut order)
            } else if feature.is(b"composite_curve_org") {
                // 曲線は複合曲線にまとめ、複合曲線を置いた所に、表示するなら曲線を置く（決定 0129）
                // 前の複合曲線は、曲線にしない
                let (members, kept) = core::mem::take(&mut pending)
                    .into_iter()
                    .partition(|at| !self.composites.iter().any(|c| c.feature == *at));
                pending = kept;
                self.composites.push(Composite {
                    members,
                    feature: index,
                });
                pending.push(index);
                Some(())
            } else if feature.is(b"drawing_attribute") {
                self.title_block(feature)
                    .map(|title_block| title_blocks.push(title_block))
            } else {
                pending.push(index);
                Some(())
            };
            if read.is_none() {
                invalid(cx, feature);
            }
            for item in self.layers.get(prev_layers..).unwrap_or_default() {
                model_bytes(cx, item, &source, &mut out.model_bytes)?;
            }
            for item in self.line_types.get(prev_lts..).unwrap_or_default() {
                model_bytes(cx, item, &source, &mut out.model_bytes)?;
            }
            for item in title_blocks.get(prev_tbs..).unwrap_or_default() {
                model_bytes(cx, item, &source, &mut out.model_bytes)?;
            }
            draft_bytes(cx, &extensions, prev_ext, &source, &mut out.model_bytes)?;
        }
        if !pending.is_empty() {
            if sheet_seen {
                // 仕様では用紙のフィーチャが最後だが、後の要素も落とさない（推定。docs/formats/sxf.md）
                cx.report(
                    Diagnostic::new(codes::SXF_MEMBER_ASSUMED).at(self.features_source(&pending)),
                );
            }
            sheet_members.append(&mut pending);
        }

        let base_layers = self.layers.clone();
        let base_line_types = self.line_types.clone();
        let mut raster_groups = Vec::new();
        for (name, definition) in &self.definitions {
            if definition.flag == 3
                && let Some(path) = raster_path(name)
            {
                let outline_record = definition
                    .members
                    .iter()
                    .copied()
                    .find(|index| {
                        self.features.get(*index).is_some_and(|feature| {
                            let args = self.args(*feature);
                            feature.is(b"polyline")
                                && args
                                    .nums(5)
                                    .zip(args.nums(6))
                                    .is_some_and(|(xs, ys)| xs.len() >= 4 && xs.len() == ys.len())
                        })
                    })
                    .and_then(|idx| self.features.get(idx).map(|f| f.record));
                let member_records = definition
                    .members
                    .iter()
                    .filter_map(|idx| self.features.get(*idx).map(|f| f.record))
                    .collect();
                raster_groups.push(LiveRasterGroup {
                    path,
                    definition: definition.source.clone(),
                    members: member_records,
                    outline_record,
                });
            }
        }

        let mut spaces = Vec::new();
        let mut symbols = Vec::new();
        for name in &order {
            let Some(definition) = self.definitions.get(name) else {
                continue;
            };
            let Some(space) = definition.space else {
                continue;
            };
            let members = definition.members.clone();
            let mut stack = vec![name.clone()];
            let (flag, source) = (definition.flag, definition.source.clone());
            self.members(&members, &InSpace(space), &mut out, &mut stack, cx)?;
            let prev_ext = out.extensions.len();
            attributes(name, 0, &InSpace(space), &mut out, source.clone());
            draft_bytes(cx, &out.extensions, prev_ext, &source, &mut out.model_bytes)?;
            let model = ModelSpace {
                id: space,
                unit: Unit::Millimeter,
                axes: axes(flag),
                order: (0..out.model.len()).collect(),
                elements: core::mem::take(&mut out.model),
            };
            if flag == 4 {
                // 作図部品は、原点を基点にした記号の定義にする（決定 0130）
                symbols.push(SymbolDefinition {
                    key: part(name),
                    space: model,
                    base: Some(ModelPoint {
                        space,
                        x: 0.0,
                        y: 0.0,
                    }),
                    attributes: Vec::new(),
                    anonymous: false,
                    external: None,
                    source,
                });
            } else {
                spaces.push(model);
            }
        }
        self.members(&sheet_members, &OnSheet, &mut out, &mut Vec::new(), cx)?;
        extensions.append(&mut out.extensions);
        let raw_drafts = extensions.clone();
        if let Some(file) = self.attributes {
            let prev_ext = extensions.len();
            bind(file, &mut extensions, cx);
            for draft in extensions.get(prev_ext..).unwrap_or_default() {
                let bytes = check_draft_bytes(draft, cx).map_err(|stop| {
                    cx.report(stop.to_diagnostic().at(draft.source.clone()));
                    Error::Stopped(stop)
                })?;
                out.model_bytes = out.model_bytes.saturating_add(bytes);
            }
        }
        let mut referenced_lts = Vec::new();
        for sp in &spaces {
            for e in &sp.elements {
                if let Inherit::Own(lt) = e.style.line_type {
                    referenced_lts.push(lt);
                }
            }
        }
        for sym in &symbols {
            for e in &sym.space.elements {
                if let Inherit::Own(lt) = e.style.line_type {
                    referenced_lts.push(lt);
                }
            }
        }
        for e in &out.paper {
            if let Inherit::Own(lt) = e.style.line_type {
                referenced_lts.push(lt);
            }
        }
        let extra_line_types = self
            .line_types
            .iter()
            .filter(|lt| {
                !base_line_types.iter().any(|b| b.id == lt.id) && !referenced_lts.contains(&lt.id)
            })
            .cloned()
            .collect();
        let tables = LifterTables {
            defined_layers: self.defined_layers,
            base_layers,
            base_line_types,
            extra_line_types,
            colors: self.colors,
            widths: self.widths,
            fonts: self.fonts,
        };
        let mut drawing = {
            let mut drawing_out = Drawing2D::new();
            drawing_out.spaces = spaces;
            drawing_out.sheets = vec![Sheet {
                id: SHEET,
                name: None,
                size,
                elements: out.paper,
                views: out.views,
                order: out.order,
                source: Ref::default(),
            }];
            drawing_out.layers = self.layers;
            drawing_out.line_types = self.line_types;
            drawing_out.title_blocks = title_blocks;
            drawing_out.symbols = symbols;
            drawing_out
        };
        // 要素がそろってから、形式固有の情報の付く先を ID とハッシュにする（決定 0156）
        drawing.settle_extensions(extensions, cx).map_err(|stop| {
            cx.report(stop.to_diagnostic());
            Error::Stopped(stop)
        })?;
        drawing
            .finish_model_bytes(out.model_bytes, cx)
            .map_err(|stop| {
                cx.report(stop.to_diagnostic());
                Error::Stopped(stop)
            })?;
        Ok(LiveLiftOutput {
            drawing,
            tables,
            raw_drafts,
            raster_groups,
        })
    }

    fn features_source(&self, indices: &[usize]) -> Ref {
        indices
            .first()
            .and_then(|index| self.features.get(*index))
            .map(Feature::source)
            .unwrap_or_default()
    }

    fn args(&self, feature: Feature<'f>) -> Args<'f> {
        Args {
            values: feature.args,
        }
    }

    fn layer(&mut self, feature: Feature<'f>) -> Option<()> {
        let id = LayerId(u32::try_from(self.defined_layers.checked_add(1)?).ok()?);
        let layer = layer_feature(feature.args, id, feature.source())?;
        self.defined_layers += 1;
        self.layers.push(layer);
        Some(())
    }

    fn user_colour(&mut self, feature: Feature<'f>) -> Option<()> {
        let args = self.args(feature);
        let channel = |at| args.int(at).and_then(|value| u8::try_from(value).ok());
        let rgb = (|| Some([channel(0)?, channel(1)?, channel(2)?]))();
        // 読めなくてもコードは数える。後の色のコードがずれないようにする
        self.colors.push(rgb);
        rgb.map(|_| ())
    }

    fn user_font(&mut self, feature: Feature<'f>) -> Option<()> {
        let args = self.args(feature);
        let code = USER_LINE_TYPE + 1 + self.user_line_types() as i64;
        let pattern = args.nums(2).filter(|pitch| {
            !pitch.is_empty() && pitch.len() % 2 == 0 && pitch.iter().all(|v| *v > 0.0)
        });
        let definition = pattern.map(|pitch| LineTypeDefinition {
            description: String::new(),
            // 線と間を交互に書く
            pattern: pitch
                .iter()
                .enumerate()
                .map(|(at, v)| if at % 2 == 0 { *v } else { -*v })
                .collect(),
            basis: PatternBasis::Paper,
            marks: Vec::new(),
        });
        let read = definition.is_some();
        self.line_types.push(LineType {
            id: LineTypeId(u32::try_from(code).ok()?),
            name: args.text(0).unwrap_or_default(),
            definition,
            source: feature.source(),
        });
        read.then_some(())
    }

    fn user_line_types(&self) -> usize {
        self.line_types
            .iter()
            .filter(|line_type| i64::from(line_type.id.0) > USER_LINE_TYPE)
            .count()
    }

    fn width(&mut self, feature: Feature<'f>) -> Option<()> {
        let width = self.args(feature).num(0).filter(|v| *v > 0.0);
        self.widths.push(width);
        width.map(|_| ())
    }

    /// 用紙の大きさと、種別を持つ形式固有の情報
    /// 図面表題欄。表示する要素との対応は持たない。足りない項目は空にする
    fn title_block(&self, feature: Feature<'f>) -> Option<TitleBlock> {
        let args = self.args(feature);
        let items = TITLE_ITEMS
            .iter()
            .enumerate()
            .map(|(at, (key, name))| {
                let value = if at < feature.args.len() {
                    args.text(at)?.trim().to_owned()
                } else {
                    String::new()
                };
                Some(TitleItem {
                    key: Some((*key).into()),
                    name: (*name).to_owned(),
                    value,
                    display: Vec::new(),
                })
            })
            .collect::<Option<_>>()?;
        Some(TitleBlock {
            items,
            source: feature.source(),
        })
    }

    fn sheet(&self, feature: Feature<'f>) -> Option<(Option<[PaperLength; 2]>, Draft)> {
        let args = self.args(feature);
        let kind = args.int(1)?;
        let orientation = args.int(2).unwrap_or(1);
        let size = match kind {
            FREE_SIZE => Some([args.num(3)?, args.num(4)?]).filter(|s| s.iter().all(|v| *v > 0.0)),
            _ => usize::try_from(kind)
                .ok()
                .and_then(|at| A_SIZES.get(at))
                .map(|&[w, h]| if orientation == 1 { [h, w] } else { [w, h] }),
        };
        let size = size?;
        let mut fields = vec![
            Field {
                key: "size".into(),
                code: None,
                value: FieldValue::Integer(kind),
            },
            Field {
                key: "orientation".into(),
                code: None,
                value: FieldValue::Integer(orientation),
            },
        ];
        if kind == FREE_SIZE {
            fields.extend([
                Field {
                    key: "width".into(),
                    code: None,
                    value: FieldValue::Real(size[0]),
                },
                Field {
                    key: "height".into(),
                    code: None,
                    value: FieldValue::Real(size[1]),
                },
            ]);
        }
        Some((
            Some(size.map(PaperLength)),
            Draft {
                namespace: "sxf.sheet".into(),
                name: args.text(0).unwrap_or_default(),
                version: None,
                schema: SCHEMA,
                at: Position::Document,
                fields,
                source: feature.source(),
            },
        ))
    }

    fn definition(
        &mut self,
        feature: Feature<'f>,
        members: Vec<usize>,
        order: &mut Vec<String>,
    ) -> Option<()> {
        let args = self.args(feature);
        let name = args.text(0)?;
        let flag = args.int(1).filter(|flag| (1..=4).contains(flag))?;
        if self.definitions.contains_key(&name) {
            // 同じ名前の 2 つ目の定義は使わない
            return None;
        }
        let space = matches!(flag, 1 | 2 | 4)
            .then(|| u32::try_from(self.spaces()).ok().map(SpaceId))
            .flatten();
        self.definitions.insert(
            name.clone(),
            Definition {
                flag,
                members,
                space,
                source: feature.source(),
            },
        );
        order.push(name);
        Some(())
    }

    fn spaces(&self) -> usize {
        self.definitions
            .values()
            .filter(|definition| definition.space.is_some())
            .count()
    }

    /// 要素のフィーチャを、置く先に移す
    fn members<C: Place>(
        &mut self,
        members: &[usize],
        at: &C,
        out: &mut Out,
        stack: &mut Vec<String>,
        cx: &mut Cx,
    ) -> Result<(), Error> {
        for index in members {
            let Some(&feature) = self.features.get(*index) else {
                continue;
            };
            let source = feature.source();
            work(cx, 1, &source)?;
            if feature.is(b"sfig_locate") {
                self.locate(feature, at, out, stack, cx)?;
                continue;
            }
            let mark = out.mark(&self.layers, &self.line_types);
            if feature.is(b"text_string") {
                if self.text(feature, at, out, cx).is_none() {
                    invalid(cx, feature);
                }
            } else if feature.is(b"externally_defined_symbol") {
                if self.predefined(feature, at, out, cx).is_none() {
                    invalid(cx, feature);
                }
            } else if feature.is(b"point_marker") {
                if self.marker(feature, at, out, cx).is_none() {
                    invalid(cx, feature);
                }
            } else if feature.is(b"composite_curve_org") {
                self.composite(*index, at, out, cx)?;
            } else if HATCHES.iter().any(|name| feature.is(name)) {
                if self.hatch(feature, at, out, cx).is_none() {
                    invalid(cx, feature);
                }
            } else if feature.is(b"label") || feature.is(b"balloon") {
                if self.callout(feature, at, out, cx).is_none() {
                    invalid(cx, feature);
                }
            } else if DIMENSIONS.iter().any(|name| feature.is(name)) {
                if self.dimension(feature, at, out, cx).is_none() {
                    invalid(cx, feature);
                }
            } else {
                let outline = self
                    .raster
                    .as_ref()
                    .filter(|r| r.outline == *index)
                    .cloned();
                let shape = match outline {
                    Some(raster) => self.underlay(feature, raster, at),
                    None => self.shape(feature, at),
                };
                match shape {
                    Shaped::Element(shape) => {
                        let element = self.element(feature, *shape, cx);
                        at.element(element, out);
                    }
                    Shaped::Invalid => invalid(cx, feature),
                    Shaped::NotYet => dropped(cx, feature),
                }
            }
            out.charge_since(mark, &self.layers, &self.line_types, &source, cx)?;
        }
        Ok(())
    }

    fn locate<C: Place>(
        &mut self,
        feature: Feature<'f>,
        at: &C,
        out: &mut Out,
        stack: &mut Vec<String>,
        cx: &mut Cx,
    ) -> Result<(), Error> {
        let args = self.args(feature);
        let Some(name) = args.text(1) else {
            invalid(cx, feature);
            return Ok(());
        };
        let Some(definition) = self.definitions.get(&name) else {
            cx.report(
                Diagnostic::new(codes::SXF_SFIG_MISSING)
                    .with("name", name)
                    .at(feature.source()),
            );
            return Ok(());
        };
        match (definition.flag, definition.space) {
            // 作図グループは、配置の値によらず、置いた所にそのまま展開する（S-F 3-5 の補足）
            (3, _) => {
                if stack.contains(&name) {
                    cx.report(
                        Diagnostic::new(codes::SXF_SFIG_CYCLE_INVALID)
                            .with("name", name)
                            .at(feature.source()),
                    );
                    return Ok(());
                }
                let members = definition.members.clone();
                let raster = self.raster(&name, definition, cx);
                cx.enter().map_err(|stop| stopped(cx, stop, feature))?;
                stack.push(name.clone());
                let outer = core::mem::replace(&mut self.raster, raster);
                let from = at.count(out);
                let result = self.members(&members, at, out, stack, cx);
                let prev_ext = out.extensions.len();
                attributes(&name, from, at, out, feature.source());
                self.raster = outer;
                stack.pop();
                cx.leave();
                result?;
                draft_bytes(
                    cx,
                    &out.extensions,
                    prev_ext,
                    &feature.source(),
                    &mut out.model_bytes,
                )?;
                Ok(())
            }
            (4, _) => {
                let Some(position) = (|| Some(at.point(args.num(2)?, args.num(3)?)))() else {
                    invalid(cx, feature);
                    return Ok(());
                };
                let (Some(rotation), Some(sx), Some(sy)) = (args.num(4), args.num(5), args.num(6))
                else {
                    invalid(cx, feature);
                    return Ok(());
                };
                let source = feature.source();
                let mark = out.mark(&self.layers, &self.line_types);
                let element = Element {
                    layer: self.layer_id(args.int(0), &source, cx),
                    style: Style {
                        color: Inherit::Layer,
                        line_type: Inherit::Layer,
                        line_type_scale: 1.0,
                        line_weight: None,
                        transparency: Inherit::Layer,
                    },
                    source: source.clone(),
                    shape: Shape::Symbol(Symbol {
                        key: part(&name),
                        position,
                        scale: [sx, sy],
                        rotation,
                        grid: None,
                        attributes: Vec::new(),
                        clip: None,
                    }),
                };
                at.element(element, out);
                out.charge_since(mark, &self.layers, &self.line_types, &source, cx)
            }
            (flag, Some(space)) => {
                let Some(transform) = (|| {
                    placement(
                        [args.num(2)?, args.num(3)?],
                        args.num(4)?,
                        [args.num(5)?, args.num(6)?],
                        axes(flag),
                    )
                })() else {
                    invalid(cx, feature);
                    return Ok(());
                };
                let source = feature.source();
                let view = View {
                    space,
                    sheet: SHEET,
                    transform,
                    clip: Vec::new(),
                    hidden_layers: Vec::new(),
                    paper_unit: None,
                    source: source.clone(),
                };
                if at.view(view, out) {
                    if let Some(added) = out.views.last() {
                        model_bytes(cx, added, &source, &mut out.model_bytes)?;
                    }
                    // 部分図の中の部分図は、外の部分図のビューに重ねて、用紙に置く（決定 0130）
                    stack.push(name.clone());
                    let result = self.nested(&name, transform, out, stack, cx);
                    stack.pop();
                    return result;
                }
                let in_part = stack
                    .first()
                    .and_then(|root| self.definitions.get(root))
                    .is_some_and(|root| root.flag == 4);
                if in_part {
                    // 作図部品の中の部分図は、置く用紙が決まらない
                    dropped(cx, feature);
                }
                Ok(())
            }
            _ => {
                invalid(cx, feature);
                Ok(())
            }
        }
    }

    /// 用紙に置いた部分図 `name` の中の、部分図の配置を、`outer` を重ねたビューにして用紙に置く。作図グループの中も見る
    fn nested(
        &mut self,
        name: &str,
        outer: Affine,
        out: &mut Out,
        stack: &mut Vec<String>,
        cx: &mut Cx,
    ) -> Result<(), Error> {
        let members = match self.definitions.get(name) {
            Some(definition) => definition.members.clone(),
            None => return Ok(()),
        };
        for index in members {
            let Some(&feature) = self.features.get(index) else {
                continue;
            };
            if !feature.is(b"sfig_locate") {
                continue;
            }
            let args = self.args(feature);
            let Some(inner) = args.text(1) else {
                continue;
            };
            let Some(definition) = self.definitions.get(&inner) else {
                continue;
            };
            let (flag, space) = (definition.flag, definition.space);
            // 輪になる配置は、部分図の空間に移すときに報告している
            if stack.contains(&inner) {
                continue;
            }
            let transform = match (flag, space) {
                (3, _) => outer,
                (1 | 2, Some(_)) => {
                    let placed = (|| {
                        placement(
                            [args.num(2)?, args.num(3)?],
                            args.num(4)?,
                            [args.num(5)?, args.num(6)?],
                            axes(flag),
                        )
                    })();
                    let Some(placed) = placed else {
                        continue;
                    };
                    // それぞれの配置が有限でも、重ねた尺度があふれうる。重ねた変換が有限でなければ、ビューにせず、
                    // その配置の中も置かない（#595）
                    let composed = compose(outer, placed);
                    if !composed.m.iter().all(|v| v.is_finite()) {
                        invalid(cx, feature);
                        continue;
                    }
                    composed
                }
                _ => continue,
            };
            if let (1 | 2, Some(space)) = (flag, space) {
                let source = feature.source();
                OnSheet.view(
                    View {
                        space,
                        sheet: SHEET,
                        transform,
                        clip: Vec::new(),
                        hidden_layers: Vec::new(),
                        paper_unit: None,
                        source: source.clone(),
                    },
                    out,
                );
                if let Some(added) = out.views.last() {
                    model_bytes(cx, added, &source, &mut out.model_bytes)?;
                }
            }
            cx.enter().map_err(|stop| stopped(cx, stop, feature))?;
            stack.push(inner.clone());
            let result = self.nested(&inner, transform, out, stack, cx);
            stack.pop();
            cx.leave();
            result?;
        }
        Ok(())
    }

    /// 画像の作図グループなら、その画像。名前の `$$RASTER$$` か、属性の `$$ATRU$$番号$$名称$$画像$$` の後が
    /// ファイルの名前で、グループの中の最初の 4 点以上の折れ線が範囲を示す（推定。docs/formats/sxf.md）。どれかの点の
    /// 座標を読めない折れ線（数として読めない値がある、x と y の数が違う）は、角に使わない点であっても飛ばす（推定。#651）
    fn raster(&self, name: &str, definition: &Definition, cx: &mut Cx) -> Option<Raster> {
        let path = raster_path(name)?;
        let outline = definition.members.iter().copied().find(|index| {
            self.features.get(*index).is_some_and(|feature| {
                let args = self.args(*feature);
                feature.is(b"polyline")
                    && args
                        .nums(5)
                        .zip(args.nums(6))
                        .is_some_and(|(xs, ys)| xs.len() >= 4 && xs.len() == ys.len())
            })
        });
        let Some(outline) = outline else {
            cx.report(
                Diagnostic::new(codes::SXF_RASTER_FRAME_MISSING)
                    .with("name", name.to_owned())
                    .at(definition.source.clone()),
            );
            return None;
        };
        Some(Raster {
            outline,
            path,
            definition: definition.source.clone(),
        })
    }

    /// 範囲を示す折れ線の 1・2・4 番目の点を角にした画像。2 番目の点が 1 番目から時計回りの側（上）にあれば、
    /// 4 番目の点を右下の角とする
    fn underlay<C: Place>(&self, feature: Feature<'f>, raster: Raster, at: &C) -> Shaped<C::P> {
        let args = self.args(feature);
        let corners = (|| {
            let xs = args.nums(5)?;
            let ys = args.nums(6)?;
            let corner = |i: usize| Some([*xs.get(i)?, *ys.get(i)?]);
            Some([corner(0)?, corner(1)?, corner(3)?])
        })();
        let Some([o, p, q]) = corners else {
            return Shaped::Invalid;
        };
        let cross = (p[0] - o[0]) * (q[1] - o[1]) - (p[1] - o[1]) * (q[0] - o[0]);
        if cross == 0.0 {
            return Shaped::Invalid;
        }
        let (right, top) = if cross < 0.0 { (q, p) } else { (p, q) };
        Shaped::Element(Box::new(Shape::Underlay(Underlay {
            kind: UnderlayKind::Image,
            resource: Resource {
                path: raster.path,
                definition: raster.definition,
            },
            page: None,
            frame: UnderlayFrame::Corners {
                origin: at.point(o[0], o[1]),
                right: at.point(right[0], right[1]),
                top: at.point(top[0], top[1]),
            },
            clip: None,
            visible: true,
        })))
    }

    fn shape<C: Place>(&self, feature: Feature<'f>, at: &C) -> Shaped<C::P> {
        let args = self.args(feature);
        let shape = if feature.is(b"line") {
            (|| {
                Some(Shape::Line {
                    start: at.point(args.num(4)?, args.num(5)?),
                    end: at.point(args.num(6)?, args.num(7)?),
                })
            })()
        } else if feature.is(b"polyline") {
            (|| {
                let xs = args.nums(5)?;
                let ys = args.nums(6)?;
                if xs.len() != ys.len() || xs.len() < 2 {
                    return None;
                }
                Some(Shape::Polyline(Polyline {
                    vertices: xs
                        .iter()
                        .zip(&ys)
                        .map(|(x, y)| Vertex {
                            point: at.point(*x, *y),
                            bulge: 0.0,
                        })
                        .collect(),
                    closed: false,
                    width: None,
                    vertex_widths: Vec::new(),
                    line_type_generation: false,
                }))
            })()
        } else if feature.is(b"circle") {
            (|| {
                Some(Shape::Circle {
                    center: at.point(args.num(4)?, args.num(5)?),
                    radius: at.length(args.num(6).filter(|r| *r > 0.0)?),
                })
            })()
        } else if feature.is(b"arc") {
            (|| {
                Some(Shape::Curve(Edge::Arc {
                    center: at.point(args.num(4)?, args.num(5)?),
                    radius: at.length(args.num(6).filter(|r| *r > 0.0)?),
                    start: args.num(8)?,
                    end: args.num(9)?,
                    // 向きのフラグは 0 が反時計回り
                    counterclockwise: args.int(7)? == 0,
                }))
            })()
        } else if feature.is(b"ellipse") {
            (|| {
                let center = [args.num(4)?, args.num(5)?];
                let radii = [args.num(6)?, args.num(7)?];
                ellipse(at, center, radii, args.num(8)?, [0.0, 360.0], true)
            })()
        } else if feature.is(b"ellipse_arc") {
            (|| {
                let center = [args.num(4)?, args.num(5)?];
                let radii = [args.num(6)?, args.num(7)?];
                let ccw = args.int(8)? == 0;
                ellipse(
                    at,
                    center,
                    radii,
                    args.num(9)?,
                    [args.num(10)?, args.num(11)?],
                    ccw,
                )
            })()
        } else if feature.is(b"spline") {
            (|| {
                let xs = args.nums(6)?;
                let ys = args.nums(7)?;
                Some(Shape::Curve(Edge::Spline(bezier(
                    &xs,
                    &ys,
                    // 開閉のフラグは 0 が閉じている（推定）
                    args.int(4)? == 0,
                    at,
                )?)))
            })()
        } else if feature.is(b"clothoid") {
            (|| {
                let start = args.num(9)?;
                let end = args.num(10)?;
                if start == end {
                    return None;
                }
                Some(Shape::Curve(Edge::Clothoid {
                    origin: at.point(args.num(4)?, args.num(5)?),
                    parameter: at.length(args.num(6).filter(|a| *a > 0.0)?),
                    // 向きのフラグは 0 が反時計回り
                    counterclockwise: args.int(7)? == 0,
                    angle: args.num(8)?,
                    start: at.length(start),
                    end: at.length(end),
                }))
            })()
        } else {
            return Shaped::NotYet;
        };
        shape.map_or(Shaped::Invalid, |shape| Shaped::Element(Box::new(shape)))
    }

    /// 点マーカー。引数は、レイヤと色のコード、点、マーカーのコード、回転、尺度。名前空間 `sxf.marker` と
    /// マーカーのコードの既定義のマーカーの点にする（決定 0160）
    fn marker<C: Place>(
        &mut self,
        feature: Feature<'f>,
        at: &C,
        out: &mut Out,
        cx: &mut Cx,
    ) -> Option<()> {
        let args = self.args(feature);
        let code = args.int(4)?;
        let scale = args.num(6)?;
        let shape = Shape::Point(Point {
            position: at.point(args.num(2)?, args.num(3)?),
            rotation: args.num(5)?,
            look: PointLook::Marker {
                key: MarkerKey {
                    namespace: "sxf.marker".into(),
                    code: code.to_string(),
                },
                scale,
            },
            construction: false,
        });
        let source = feature.source();
        let element = Element {
            layer: self.layer_id(args.int(0), &source, cx),
            style: Style {
                color: Inherit::Own(self.color(args.int(1), &source, cx)),
                line_type: Inherit::Layer,
                line_type_scale: 1.0,
                line_weight: None,
                transparency: Inherit::Layer,
            },
            source,
            shape,
        };
        at.element(element, out);
        Some(())
    }

    /// 既定義シンボル（決定 0130）。引数は、レイヤのコード・色を指定するか・色のコード・名前・配置の点・回転・尺度。
    /// 名前空間 `sxf.symbol` の、名前のキーで指す配置にする。色を指定しなければ、色はレイヤに従う（推定）
    fn predefined<C: Place>(
        &mut self,
        feature: Feature<'f>,
        at: &C,
        out: &mut Out,
        cx: &mut Cx,
    ) -> Option<()> {
        let args = self.args(feature);
        let source = feature.source();
        let color = match args.int(1)? {
            0 => Inherit::Layer,
            1 => Inherit::Own(self.color(args.int(2), &source, cx)),
            _ => return None,
        };
        let scale = args.num(7)?;
        let shape = Shape::Symbol(Symbol {
            key: SymbolKey {
                namespace: "sxf.symbol".into(),
                name: args.text(3)?,
            },
            position: at.point(args.num(4)?, args.num(5)?),
            scale: [scale; 2],
            rotation: args.num(6)?,
            grid: None,
            attributes: Vec::new(),
            clip: None,
        });
        let element = Element {
            layer: self.layer_id(args.int(0), &source, cx),
            style: Style {
                color,
                line_type: Inherit::Layer,
                line_type_scale: 1.0,
                line_weight: None,
                transparency: Inherit::Layer,
            },
            source,
            shape,
        };
        at.element(element, out);
        Some(())
    }

    /// 文字。引数は、レイヤ・色・フォントのコード、文字列、基点、文字範囲の高さと幅、字の間隔、回転、斜体、
    /// 9 点の配置、書く向き。範囲の幅と字の間隔は図面モデルのフィールドにないので、`sxf.text` の拡張に残す（決定 0122）
    fn text<C: Place>(
        &mut self,
        feature: Feature<'f>,
        at: &C,
        out: &mut Out,
        cx: &mut Cx,
    ) -> Option<()> {
        let args = self.args(feature);
        let source = feature.source();
        let (text, width, spacing) = self.annotation(feature, 1, at, &source, cx)?;
        let shape = Shape::Formatted(text);
        let element = Element {
            layer: self.layer_id(args.int(0), &source, cx),
            style: Style {
                color: Inherit::Own(self.color(args.int(1), &source, cx)),
                line_type: Inherit::Layer,
                line_type_scale: 1.0,
                line_weight: None,
                transparency: Inherit::Layer,
            },
            source: source.clone(),
            shape,
        };
        let target = at.target(out);
        out.extensions.push(Draft {
            namespace: "sxf.text".into(),
            name: String::new(),
            version: None,
            schema: SCHEMA,
            at: target,
            fields: vec![
                Field {
                    key: "width".into(),
                    code: None,
                    value: FieldValue::Real(width),
                },
                Field {
                    key: "spacing".into(),
                    code: None,
                    value: FieldValue::Real(spacing),
                },
            ],
            source,
        });
        at.element(element, out);
        Some(())
    }

    /// 寸法（決定 0127）。定義点・寸法値の文字は図面モデルのフィールドに、寸法線と補助線の端・矢印・文字範囲の幅と字の間隔・
    /// 書く向きは `sxf.dimension` の拡張に、要素と同じ座標で残す。SXF は測定値を持たないので、`measurement` は `None`
    fn dimension<C: Place>(
        &mut self,
        feature: Feature<'f>,
        at: &C,
        out: &mut Out,
        cx: &mut Cx,
    ) -> Option<()> {
        let args = self.args(feature);
        let point = |x: usize| Some([args.num(x)?, args.num(x + 1)?]);
        // 補助線は、有無・基点・始点・終点
        let extension = |x: usize| match args.int(x)? {
            0 => Some(None),
            1 => Some(Some([point(x + 1)?, point(x + 3)?, point(x + 5)?])),
            _ => None,
        };
        // 矢印は、コード・向き（0 なら矢印がない）・位置・倍率
        let arrow = |x: usize| match args.int(x + 1)? {
            0 => Some(None),
            direction => Some(Some((
                args.int(x)?,
                direction,
                point(x + 2)?,
                args.num(x + 4)?,
            ))),
        };
        let mut fields = Vec::new();
        let mut field = |key: &'static str, value: FieldValue| {
            fields.push(Field {
                key: key.into(),
                code: None,
                value,
            })
        };
        let xy = |[x, y]: [f64; 2]| FieldValue::Point([x, y, 0.0]);
        let extensions = |fields: &mut dyn FnMut(&'static str, FieldValue), x: [usize; 2]| {
            let keys = [
                ["extension1_start", "extension1_end"],
                ["extension2_start", "extension2_end"],
            ];
            let mut bases = [None, None];
            for ((x, [start_key, end_key]), slot) in x.into_iter().zip(keys).zip(&mut bases) {
                if let Some([base, start, end]) = extension(x)? {
                    *slot = Some(base);
                    fields(start_key, xy(start));
                    fields(end_key, xy(end));
                }
            }
            Some(bases)
        };
        let (kind, arrows, text) = if feature.is(b"linear_dim") {
            let (start, end) = (point(4)?, point(6)?);
            let [first, second] = extensions(&mut field, [8, 15])?;
            let rotation = degrees(end[0] - start[0], end[1] - start[1])?;
            field("line_start", xy(start));
            field("line_end", xy(end));
            let oblique = match extension(8)?.or(extension(15)?) {
                Some([_, from, to]) => oblique(start, end, from, to),
                None => 0.0,
            };
            let kind = DimensionKind::Linear {
                first: at.point(first.unwrap_or(start)[0], first.unwrap_or(start)[1]),
                second: at.point(second.unwrap_or(end)[0], second.unwrap_or(end)[1]),
                line: at.point(start[0], start[1]),
                rotation,
                oblique,
            };
            (kind, [22, 27].as_slice(), 32)
        } else if feature.is(b"curve_dim") || feature.is(b"angular_dim") {
            let center = point(4)?;
            let radius = args.num(6).filter(|r| *r > 0.0)?;
            let (from, to) = (args.num(7)?, args.num(8)?);
            let [first, second] = extensions(&mut field, [9, 16])?;
            field("radius", FieldValue::Real(radius));
            field("start_angle", FieldValue::Real(from));
            field("end_angle", FieldValue::Real(to));
            // 寸法の弧は、始めの角度から反時計回りに終わりの角度まで（推定。docs/formats/sxf.md）
            let sweep = (to - from).rem_euclid(360.0);
            let on = |angle: f64| {
                let radians = angle.to_radians();
                [
                    center[0] + radius * libm::cos(radians),
                    center[1] + radius * libm::sin(radians),
                ]
            };
            let [first, second] = [first.unwrap_or(on(from)), second.unwrap_or(on(to))];
            let arc = on(from + sweep / 2.0);
            // 角度の差があふれると、弧の点が NaN になる。中心と半径の和があふれると無限大になる（#595）
            if [first, second, arc]
                .iter()
                .flatten()
                .any(|v| !v.is_finite())
            {
                return None;
            }
            let [center, first, second, arc] =
                [center, first, second, arc].map(|[x, y]| at.point(x, y));
            let kind = if feature.is(b"curve_dim") {
                DimensionKind::ArcLength {
                    center,
                    first,
                    second,
                    arc,
                }
            } else {
                DimensionKind::Angular {
                    vertex: center,
                    first,
                    second,
                    arc,
                }
            };
            (kind, [23, 28].as_slice(), 33)
        } else if feature.is(b"radius_dim") {
            let (start, end) = (point(4)?, point(6)?);
            field("line_start", xy(start));
            field("line_end", xy(end));
            // 矢印に近い端を円の上の点とする。矢印がなければ終点（推定。docs/formats/sxf.md）
            let near = |p: [f64; 2], q: [f64; 2]| {
                let (x, y) = (p[0] - q[0], p[1] - q[1]);
                x * x + y * y
            };
            let (center, chord) = match arrow(8)? {
                Some((_, _, tip, _)) if near(start, tip) < near(end, tip) => (end, start),
                _ => (start, end),
            };
            let kind = DimensionKind::Radius {
                center: at.point(center[0], center[1]),
                chord: at.point(chord[0], chord[1]),
                leader: at.length(0.0),
            };
            (kind, [8].as_slice(), 13)
        } else {
            let (start, end) = (point(4)?, point(6)?);
            field("line_start", xy(start));
            field("line_end", xy(end));
            let kind = DimensionKind::Diameter {
                chord: at.point(start[0], start[1]),
                opposite: at.point(end[0], end[1]),
                leader: at.length(0.0),
            };
            (kind, [8, 13].as_slice(), 18)
        };
        let keys = [
            [
                "arrow1_code",
                "arrow1_direction",
                "arrow1_point",
                "arrow1_scale",
            ],
            [
                "arrow2_code",
                "arrow2_direction",
                "arrow2_point",
                "arrow2_scale",
            ],
        ];
        for (x, [code_key, direction_key, point_key, scale_key]) in arrows.iter().zip(keys) {
            if let Some((code, direction, tip, scale)) = arrow(*x)? {
                field(code_key, FieldValue::Integer(code));
                field(direction_key, FieldValue::Integer(direction));
                field(point_key, xy(tip));
                field(scale_key, FieldValue::Real(scale));
            }
        }
        let source = feature.source();
        let (label, placement) = match args.int(text)? {
            0 => (
                Label::Hidden,
                DimensionText {
                    position: None,
                    moved: false,
                    rotation: None,
                    attachment: None,
                },
            ),
            1 => {
                let content = args.text(text + 2)?;
                let height = args.num(text + 5).filter(|h| *h > 0.0)?;
                let width = args.num(text + 6).filter(|w| *w >= 0.0)?;
                let spacing = args.num(text + 7)?;
                let slant = args.num(text + 9)?;
                let anchor = args.int(text + 10).filter(|a| (1..=9).contains(a))? - 1;
                let horizontal = [Horizontal::Left, Horizontal::Center, Horizontal::Right]
                    .get(usize::try_from(anchor % 3).ok()?)
                    .copied()?;
                let vertical = [Vertical::Bottom, Vertical::Middle, Vertical::Top]
                    .get(usize::try_from(anchor / 3).ok()?)
                    .copied()?;
                let flow = match args.int(text + 11) {
                    None if feature.args.len() < text + 12 => 1,
                    Some(flow @ (1 | 2)) => flow,
                    _ => return None,
                };
                field("text_width", FieldValue::Real(width));
                field("text_spacing", FieldValue::Real(spacing));
                field("text_flow", FieldValue::Integer(flow));
                let font = args.int(text + 1).unwrap_or_default();
                let format = Format {
                    height: Some(Scaled::Value(at.length(height))),
                    oblique: (slant != 0.0).then_some(slant),
                    font: self.font(font, &source, cx),
                    ..Format::default()
                };
                let label = Label::Override {
                    spans: vec![Span {
                        piece: Piece::Text(content.clone()),
                        format,
                    }],
                    content,
                };
                let placement = DimensionText {
                    position: Some(at.point(args.num(text + 3)?, args.num(text + 4)?)),
                    moved: false,
                    rotation: Some(args.num(text + 8)?),
                    attachment: Some((horizontal, vertical)),
                };
                (label, placement)
            }
            _ => return None,
        };
        let shape = Shape::Dimension(Dimension {
            kind,
            measurement: None,
            label,
            text: placement,
            style: String::new(),
            block: None,
        });
        let element = self.element(feature, shape, cx);
        let target = at.target(out);
        out.extensions.push(Draft {
            namespace: "sxf.dimension".into(),
            name: String::new(),
            version: None,
            schema: SCHEMA,
            at: target,
            fields,
            source,
        });
        at.element(element, out);
        Some(())
    }

    /// 複合曲線（決定 0129）。表示するなら、曲線を、レイヤは曲線の、色・線種・線幅は複合曲線のコードで置く
    fn composite<C: Place>(
        &mut self,
        index: usize,
        at: &C,
        out: &mut Out,
        cx: &mut Cx,
    ) -> Result<(), Error> {
        let Some(&feature) = self.features.get(index) else {
            return Ok(());
        };
        let args = self.args(feature);
        // 引数は、色・線種・線幅のコードと、表示の有無（ないものは表示する）
        let visible = match args.int(3) {
            None if feature.args.len() < 4 => true,
            Some(flag @ (0 | 1)) => flag == 1,
            _ => {
                invalid(cx, feature);
                false
            }
        };
        if !visible {
            // まとめ方と既存 ID は保つ。曲線以外は表示しない場合にも診断し、黙って捨てない（#549）
            let source = feature.source();
            for composite in &self.composites {
                work(cx, 1, &source)?;
                if composite.feature != index {
                    continue;
                }
                for member in &composite.members {
                    let Some(&member) = self.features.get(*member) else {
                        continue;
                    };
                    work(cx, 1, &member.source())?;
                    if !member.is_curve() {
                        dropped(cx, member);
                    }
                }
                break;
            }
            return Ok(());
        }
        let source = feature.source();
        let color = self.color(args.int(0), &source, cx);
        let line_type = self.line_type(args.int(1), &source, cx);
        let line_weight = self.line_weight(args.int(2), &source, cx);
        let members = self
            .composites
            .iter()
            .find(|c| c.feature == index)
            .map(|c| c.members.clone())
            .unwrap_or_default();
        for member in members {
            let Some(&curve) = self.features.get(member) else {
                continue;
            };
            work(cx, 1, &curve.source())?;
            match self.shape(curve, at) {
                Shaped::Element(shape) => {
                    let layer = self.args(curve).int(0);
                    let element = Element {
                        layer: self.layer_id(layer, &curve.source(), cx),
                        style: Style {
                            color: Inherit::Own(color),
                            line_type: Inherit::Own(line_type),
                            line_type_scale: 1.0,
                            line_weight: line_weight
                                .map(|width| Inherit::Own(LineWeight::Width(width))),
                            transparency: Inherit::Layer,
                        },
                        source: curve.source(),
                        shape: *shape,
                    };
                    at.element(element, out);
                }
                Shaped::Invalid => invalid(cx, curve),
                Shaped::NotYet => dropped(cx, curve),
            }
        }
        Ok(())
    }

    /// ハッチング（決定 0129）。外形と中抜きを複合曲線の番号で指し、輪にする
    fn hatch<C: Place>(
        &mut self,
        feature: Feature<'f>,
        at: &C,
        out: &mut Out,
        cx: &mut Cx,
    ) -> Option<()> {
        let args = self.args(feature);
        let source = feature.source();
        let mut fields = Vec::new();
        let (color, fill, region) = if feature.is(b"fill_area_style_colour") {
            (Some(args.int(1)), Fill::Solid, 2)
        } else if feature.is(b"fill_area_style_hatching") {
            let count = usize::try_from(args.int(1)?).ok()?;
            let mut lines = Vec::new();
            let mut first = None;
            for at in 2..2 + count {
                // 線ごとに、色・線種・線幅のコード・通る点・間隔・角度
                let [color, line_type, width, x, y, spacing, angle] = args.nums(at)?[..] else {
                    return None;
                };
                let code = |value: f64| (value.fract() == 0.0).then_some(value as i64);
                first = first.or(Some(code(color)?));
                fields.push(Field {
                    key: "color".into(),
                    code: None,
                    value: FieldValue::Integer(code(color)?),
                });
                fields.push(Field {
                    key: "line_type".into(),
                    code: None,
                    value: FieldValue::Integer(code(line_type)?),
                });
                fields.push(Field {
                    key: "line_width".into(),
                    code: None,
                    value: FieldValue::Integer(code(width)?),
                });
                let radians = angle.to_radians();
                lines.push(PatternLine {
                    angle,
                    base: [x, y],
                    offset: [-spacing * libm::sin(radians), spacing * libm::cos(radians)],
                    dashes: Vec::new(),
                });
            }
            let pattern = Pattern {
                name: String::new(),
                origin: PatternOrigin::UserDefined,
                angle: 0.0,
                scale: 1.0,
                double: false,
                lines,
            };
            (first.map(Some), Fill::Pattern(pattern), 2 + count)
        } else if feature.is(b"fill_area_style_tiles") {
            let keys = [
                "x",
                "y",
                "vector1",
                "vector1_angle",
                "vector2",
                "vector2_angle",
                "scale_x",
                "scale_y",
            ];
            for (key, at) in keys.into_iter().zip(3..) {
                fields.push(Field {
                    key: key.into(),
                    code: None,
                    value: FieldValue::Real(args.num(at)?),
                });
            }
            let pattern = Pattern {
                name: args.text(1)?,
                origin: PatternOrigin::Predefined,
                angle: args.num(11)?,
                scale: args.num(9)?,
                double: false,
                lines: Vec::new(),
            };
            (Some(args.int(2)), Fill::Pattern(pattern), 12)
        } else {
            let pattern = Pattern {
                name: args.text(1)?,
                origin: PatternOrigin::Predefined,
                angle: 0.0,
                scale: 1.0,
                double: false,
                lines: Vec::new(),
            };
            (None, Fill::Pattern(pattern), 2)
        };
        // 外形の番号・中抜きの数・中抜きの番号の並び
        let outer = args.int(region)?;
        let holes = match args.int(region + 1)? {
            0 => args.nums(region + 2).unwrap_or_default(),
            count => args
                .nums(region + 2)
                .filter(|ids| usize::try_from(count).is_ok_and(|n| n == ids.len()))?,
        };
        let mut loops = Vec::new();
        for (position, id) in core::iter::once(outer as f64).chain(holes).enumerate() {
            let composite = (id.fract() == 0.0 && id >= 1.0)
                .then(|| self.composites.get(id as usize - 1))
                .flatten()?;
            let mut edges = Vec::new();
            let mut sources = Vec::new();
            for member in &composite.members {
                let curve = *self.features.get(*member)?;
                sources.push(curve.source());
                match self.shape(curve, at) {
                    Shaped::Element(shape) => match *shape {
                        Shape::Line { start, end } => edges.push(Edge::Line { start, end }),
                        Shape::Curve(edge) => edges.push(edge),
                        Shape::Circle { center, radius } => edges.push(Edge::Arc {
                            center,
                            radius,
                            start: 0.0,
                            end: 360.0,
                            counterclockwise: true,
                        }),
                        Shape::Polyline(polyline) => {
                            edges.extend(polyline.vertices.windows(2).filter_map(|pair| {
                                let [a, b] = pair else { return None };
                                Some(Edge::Line {
                                    start: a.point,
                                    end: b.point,
                                })
                            }));
                        }
                        _ => return None,
                    },
                    _ => return None,
                }
            }
            loops.push(HatchLoop {
                boundary: Boundary::Edges(edges),
                external: position == 0,
                outermost: position == 0,
                derived: false,
                text_box: false,
                sources,
            });
        }
        let color = match color {
            Some(code) => Inherit::Own(self.color(code, &source, cx)),
            None => Inherit::Layer,
        };
        let element = Element {
            layer: self.layer_id(args.int(0), &source, cx),
            style: Style {
                color,
                line_type: Inherit::Layer,
                line_type_scale: 1.0,
                line_weight: None,
                transparency: Inherit::Layer,
            },
            source: source.clone(),
            shape: Shape::Hatch(Hatch {
                loops,
                islands: Islands::Nested,
                fill,
                associative: false,
                seeds: Vec::new(),
            }),
        };
        if !fields.is_empty() {
            let target = at.target(out);
            out.extensions.push(Draft {
                namespace: "sxf.hatch".into(),
                name: String::new(),
                version: None,
                schema: SCHEMA,
                at: target,
                fields,
                source,
            });
        }
        at.element(element, out);
        Some(())
    }

    /// 引出線とバルーン（決定 0128）。引出線の頂点は矢印の側から並ぶ。矢印は、名前空間 `sxf.arrow` の、矢印のコードを
    /// 名前にした記号のキーで指す。バルーンの円と、文字範囲の幅と字の間隔は、`sxf.callout` の拡張に残す
    fn callout<C: Place>(
        &mut self,
        feature: Feature<'f>,
        at: &C,
        out: &mut Out,
        cx: &mut Cx,
    ) -> Option<()> {
        let args = self.args(feature);
        let xs = args.nums(5)?;
        let ys = args.nums(6)?;
        if xs.len() != ys.len() || xs.len() < 2 {
            return None;
        }
        let mut fields = Vec::new();
        let balloon = feature.is(b"balloon");
        if balloon {
            let radius = args.num(9).filter(|r| *r > 0.0)?;
            fields.push(Field {
                key: "center".into(),
                code: None,
                value: FieldValue::Point([args.num(7)?, args.num(8)?, 0.0]),
            });
            fields.push(Field {
                key: "radius".into(),
                code: None,
                value: FieldValue::Real(radius),
            });
        }
        let arrow = if balloon { 10 } else { 7 };
        let code = args.int(arrow)?;
        let scale = args.num(arrow + 1)?;
        let source = feature.source();
        let content = match args.int(arrow + 2)? {
            0 => CalloutContent::None,
            1 => {
                let (text, width, spacing) =
                    self.annotation(feature, arrow + 2, at, &source, cx)?;
                fields.push(Field {
                    key: "text_width".into(),
                    code: None,
                    value: FieldValue::Real(width),
                });
                fields.push(Field {
                    key: "text_spacing".into(),
                    code: None,
                    value: FieldValue::Real(spacing),
                });
                CalloutContent::Text(Box::new(text))
            }
            _ => return None,
        };
        let shape = Shape::Callout(Callout {
            branches: vec![Branch {
                lines: vec![xs.iter().zip(&ys).map(|(x, y)| at.point(*x, *y)).collect()],
                end: None,
                dogleg: None,
            }],
            content,
            path: PathKind::Straight,
            arrowhead: Arrowhead::Symbol(SymbolKey {
                namespace: "sxf.arrow".into(),
                name: code.to_string(),
            }),
            // 矢印の形と大きさは、コードの表で決まる（推定。docs/formats/sxf.md）
            arrow_size: at.length(1.0),
            landing: false,
            line_style: Style::BLOCK,
            content_color: Inherit::Block,
            scale,
            style: None,
        });
        let element = self.element(feature, shape, cx);
        if !fields.is_empty() {
            let target = at.target(out);
            out.extensions.push(Draft {
                namespace: "sxf.callout".into(),
                name: String::new(),
                version: None,
                schema: SCHEMA,
                at: target,
                fields,
                source,
            });
        }
        at.element(element, out);
        Some(())
    }

    /// 文字の値（`at` の次から、フォントのコード・文字列・基点・文字範囲の高さと幅・字の間隔・回転・斜体・9 点の配置・
    /// 書く向き）を、書式つきの文字にする。文字範囲の幅と字の間隔も返す（決定 0122）
    fn annotation<C: Place>(
        &self,
        feature: Feature<'f>,
        at: usize,
        place: &C,
        source: &Ref,
        cx: &mut Cx,
    ) -> Option<(FormattedText<C::P>, f64, f64)> {
        let args = self.args(feature);
        let content = args.text(at + 2)?;
        let height = args.num(at + 5).filter(|h| *h > 0.0)?;
        let width = args.num(at + 6).filter(|w| *w >= 0.0)?;
        let spacing = args.num(at + 7)?;
        let slant = args.num(at + 9)?;
        // 1 が左下で、右へ、上へ数える
        let anchor = args.int(at + 10).filter(|a| (1..=9).contains(a))? - 1;
        let horizontal = [Horizontal::Left, Horizontal::Center, Horizontal::Right]
            .get(usize::try_from(anchor % 3).ok()?)
            .copied()?;
        let vertical = [Vertical::Bottom, Vertical::Middle, Vertical::Top]
            .get(usize::try_from(anchor / 3).ok()?)
            .copied()?;
        // 書く向きは、1 が横書き、2 が縦書き。ないものは横書きとする
        let flow = match args.int(at + 11) {
            None if feature.args.len() < at + 12 => Flow::LeftToRight,
            Some(1) => Flow::LeftToRight,
            Some(2) => Flow::TopToBottom,
            _ => return None,
        };
        let format = Format {
            oblique: (slant != 0.0).then_some(slant),
            font: self.font(args.int(at + 1).unwrap_or_default(), source, cx),
            ..Format::default()
        };
        let text = FormattedText {
            spans: vec![Span {
                piece: Piece::Text(content.clone()),
                format,
            }],
            content,
            height: Height {
                value: place.length(height),
                meaning: HeightMeaning::Frame,
            },
            point: place.point(args.num(at + 3)?, args.num(at + 4)?),
            horizontal,
            vertical,
            rotation: Rotation::Angle(args.num(at + 8)?),
            width: None,
            frame_height: Some(place.length(height)),
            flow,
            line_spacing: LineSpacing {
                factor: 1.0,
                exact: false,
            },
            background: None,
            style: String::new(),
        };
        Some((text, width, spacing))
    }

    /// 文字のフォントのコードを、`text_font_feature` の順の名前にする。なければ診断して `None`
    fn font(&self, code: i64, source: &Ref, cx: &mut Cx) -> Option<Font> {
        let name = usize::try_from(code)
            .ok()
            .and_then(|code| code.checked_sub(1))
            .and_then(|at| self.fonts.get(at));
        if name.is_none() {
            missing(cx, "font", code, source);
        }
        name.map(|name| Font {
            name: name.clone(),
            kind: FontKind::Named {
                bold: false,
                italic: false,
                charset: None,
                pitch: None,
            },
        })
    }

    /// レイヤ・色・線種・線幅のコード（引数の 0〜3）で、要素を作る
    fn element<P>(&mut self, feature: Feature<'f>, shape: Shape<P>, cx: &mut Cx) -> Element<P> {
        let args = self.args(feature);
        let source = feature.source();
        let layer = self.layer_id(args.int(0), &source, cx);
        let color = self.color(args.int(1), &source, cx);
        let line_type = self.line_type(args.int(2), &source, cx);
        let line_weight = self.line_weight(args.int(3), &source, cx);
        Element {
            source,
            layer,
            style: Style {
                color: Inherit::Own(color),
                line_type: Inherit::Own(line_type),
                line_type_scale: 1.0,
                line_weight: line_weight.map(|width| Inherit::Own(LineWeight::Width(width))),
                transparency: Inherit::Layer,
            },
            shape,
        }
    }

    fn layer_id(&mut self, code: Option<i64>, source: &Ref, cx: &mut Cx) -> LayerId {
        let code = code.unwrap_or_default();
        let id = LayerId(u32::try_from(code).unwrap_or_default());
        let defined = code >= 1 && usize::try_from(code).is_ok_and(|c| c <= self.defined_layers);
        if !defined {
            missing(cx, "layer", code, source);
            if self.layer_of(id).is_none() {
                // 名前で指すだけのレイヤと同じに、定義のないレイヤを足す
                self.layers.push(Layer {
                    id,
                    name: code.to_string(),
                    state: None,
                    style: None,
                    follows_placement: false,
                    source: Ref::default(),
                    description: None,
                });
            }
        }
        id
    }

    fn layer_of(&self, id: LayerId) -> Option<&Layer> {
        self.layers.iter().find(|layer| layer.id == id)
    }

    fn color(&self, code: Option<i64>, source: &Ref, cx: &mut Cx) -> Color {
        let code = code.unwrap_or_default();
        let rgb = code
            .checked_sub(PREDEFINED_COLORS + 1)
            .and_then(|at| usize::try_from(at).ok())
            .and_then(|at| self.colors.get(at).copied());
        let defined = (1..=PREDEFINED_COLORS).contains(&code) || rgb.is_some();
        if !defined {
            missing(cx, "colour", code, source);
        }
        Color {
            code: Some(ColorCode {
                system: ColorSystem::Sxf,
                value: u32::try_from(code).unwrap_or_default(),
            }),
            // 既定義色の RGB は表から引かない（図面モデルは、ファイルが持つ RGB だけを持つ）
            rgb: rgb.flatten(),
        }
    }

    fn line_type(&mut self, code: Option<i64>, source: &Ref, cx: &mut Cx) -> LineTypeId {
        let code = code.unwrap_or_default();
        let id = LineTypeId(u32::try_from(code).unwrap_or_default());
        if self.line_types.iter().any(|line_type| line_type.id == id) {
            return id;
        }
        let name = usize::try_from(code - 1)
            .ok()
            .and_then(|at| LINE_TYPES.get(at));
        let name = match name {
            Some(name) => (*name).to_string(),
            None => {
                missing(cx, "line type", code, source);
                code.to_string()
            }
        };
        // 既定義線種は名前で決まり、ファイルは線と間の長さを持たない
        self.line_types.push(LineType {
            id,
            name,
            definition: None,
            source: Ref::default(),
        });
        id
    }

    fn line_weight(&self, code: Option<i64>, source: &Ref, cx: &mut Cx) -> Option<PaperLength> {
        let code = code.unwrap_or_default();
        let predefined = usize::try_from(code - 1)
            .ok()
            .and_then(|at| WIDTHS.get(at).copied());
        let user = code
            .checked_sub(USER_WIDTH)
            .and_then(|at| usize::try_from(at).ok())
            .and_then(|at| self.widths.get(at).copied())
            .flatten();
        let width = predefined.or(user);
        if width.is_none() {
            missing(cx, "width", code, source);
        }
        width.map(PaperLength)
    }
}

enum Shaped<P> {
    Element(Box<Shape<P>>),
    Invalid,
    NotYet,
}

/// 楕円か楕円弧。半径の大きい方の軸を長軸にし、角度は媒介変数の角度とする（推定。docs/formats/sxf.md）
fn ellipse<C: Place>(
    at: &C,
    [cx, cy]: [f64; 2],
    [rx, ry]: [f64; 2],
    rotation: f64,
    [start, end]: [f64; 2],
    counterclockwise: bool,
) -> Option<Shape<C::P>> {
    if !(rx > 0.0 && ry > 0.0) {
        return None;
    }
    let (major, ratio, shift) = if rx >= ry {
        (rx, ry / rx, 0.0)
    } else {
        (ry, rx / ry, 90.0)
    };
    // 半径の比が小さすぎて 0 に丸められた楕円は、潰れた楕円にしない（#728）
    if ratio <= 0.0 {
        return None;
    }
    let angle = (rotation + shift).to_radians();
    // 中心と半径の和があふれた長軸の端の点は、楕円にしない（#595）
    let tip = [cx + major * libm::cos(angle), cy + major * libm::sin(angle)];
    if !tip.iter().all(|v| v.is_finite()) {
        return None;
    }
    Some(Shape::Curve(Edge::Elliptic {
        center: at.point(cx, cy),
        major: at.point(tip[0], tip[1]),
        ratio,
        start: start - shift,
        end: end - shift,
        counterclockwise,
    }))
}

/// 部分図の点の並び。測地座標系の部分図（2）は X が北、Y が東（決定 0019）
fn axes(flag: i64) -> Axes {
    if flag == 2 {
        Axes::NorthEast
    } else {
        Axes::EastNorth
    }
}

/// 部分図の配置。部分図の点を、東・北の順に直してから、尺度・回転・移動の順に用紙へ写す
fn placement([x, y]: [f64; 2], angle: f64, [sx, sy]: [f64; 2], axes: Axes) -> Option<Affine> {
    if sx == 0.0 || sy == 0.0 {
        return None;
    }
    let radians = angle.to_radians();
    let (cos, sin) = (libm::cos(radians), libm::sin(radians));
    let placed = Affine {
        m: [sx * cos, -sy * sin, x, sx * sin, sy * cos, y],
    };
    let m = compose(
        placed,
        Affine {
            m: axes.to_east_north(),
        },
    )
    .m;
    m.iter().all(|v| v.is_finite()).then_some(Affine { m })
}

/// 名前が属性付加機構の記述（`$$ATRU$$…`・`$$ATRF$$…` など）の複合図形なら、`from` から後に置いた要素に、名前と、
/// `$$` で区切った値を `sxf.attribute` の拡張で付ける（決定 0131）
fn attributes<C: Place>(name: &str, from: usize, at: &C, out: &mut Out, source: Ref) {
    if !name.starts_with("$$ATR") {
        return;
    }
    let mut fields = vec![Field {
        key: "name".into(),
        code: None,
        value: FieldValue::Text(name.to_owned()),
    }];
    fields.extend(name.split("$$").skip(1).map(|part| Field {
        key: "part".into(),
        code: None,
        value: FieldValue::Text(part.to_owned()),
    }));
    for index in from..at.count(out) {
        let Some(target) = at.placed(index, out) else {
            continue;
        };
        out.extensions.push(Draft {
            namespace: "sxf.attribute".into(),
            name: String::new(),
            version: None,
            schema: SCHEMA,
            at: target,
            fields: fields.clone(),
            source: source.clone(),
        });
    }
}

/// 属性ファイル用の属性付加機構（`$$ATRF$$図形識別番号$$属性ファイル名`、附属書の属性付加機構編の 2-4-1）の
/// `sxf.attribute` の拡張が付いた要素に、属性ファイルの同じ図形識別番号の図形の属性を、属性ごとに `sxf.saf` の
/// 拡張で付ける（決定 0249）。図形のない番号と、要素のない図形は診断する
pub(crate) fn bind(file: &AttributeFile, extensions: &mut Vec<Draft>, cx: &mut Cx) {
    let mut bound = vec![false; file.figures.len()];
    let mut missing = Vec::new();
    let mut drafts = Vec::new();
    for draft in extensions.iter() {
        if draft.namespace != "sxf.attribute" {
            continue;
        }
        let parts: Vec<&str> = draft
            .fields
            .iter()
            .filter(|field| field.key == "part")
            .filter_map(|field| match &field.value {
                FieldValue::Text(text) => Some(text.as_str()),
                _ => None,
            })
            .collect();
        let (Some(&"ATRF"), Some(id)) = (parts.first(), parts.get(1)) else {
            continue;
        };
        let Some(index) = file.figures.iter().position(|figure| figure.id == *id) else {
            if !missing.contains(id) {
                missing.push(*id);
                cx.report(
                    Diagnostic::new(codes::SXF_SAF_FIGURE_MISSING)
                        .with("figure", *id)
                        .at(draft.source.clone()),
                );
            }
            continue;
        };
        let (Some(figure), Some(flag)) = (file.figures.get(index), bound.get_mut(index)) else {
            continue;
        };
        *flag = true;
        for attribute in &figure.attributes {
            let text = |key: &'static str, value: &str| Field {
                key: key.into(),
                code: None,
                value: FieldValue::Text(value.to_owned()),
            };
            let mut fields = vec![
                text("figure", &figure.id),
                text("figure_name", &figure.name),
                text("set", &attribute.set),
            ];
            if let Some(set) = file.sets.iter().find(|set| set.id == attribute.set) {
                fields.push(text("set_name", &set.name));
                fields.push(text("set_version", &set.version));
                fields.push(text("designed_by", &set.designed_by));
            }
            if !attribute.groups.is_empty() {
                fields.push(text("group", &attribute.groups.join("/")));
            }
            if let Some(kind) = &attribute.kind {
                fields.push(text("type", kind));
            }
            if let Some(unit) = &attribute.unit {
                fields.push(text("unit", unit));
            }
            fields.push(text("value", &attribute.value));
            drafts.push(Draft {
                namespace: "sxf.saf".into(),
                name: attribute.name.clone(),
                version: Some(file.version.clone()),
                schema: SCHEMA,
                at: draft.at,
                fields,
                source: draft.source.clone(),
            });
        }
    }
    for (figure, bound) in file.figures.iter().zip(bound) {
        if !bound {
            cx.report(
                Diagnostic::new(codes::SXF_SAF_FIGURE_DROPPED)
                    .with("figure", figure.id.as_str())
                    .at(figure.source.clone()),
            );
        }
    }
    extensions.append(&mut drafts);
}

/// `inner` で写してから `outer` で写す変換
fn compose(outer: Affine, inner: Affine) -> Affine {
    let [a, b, c, d, e, f] = outer.m;
    let [p, q, r, s, t, u] = inner.m;
    Affine {
        m: [
            a * p + b * s,
            a * q + b * t,
            a * r + b * u + c,
            d * p + e * s,
            d * q + e * t,
            d * r + e * u + f,
        ],
    }
}

/// 作図部品の記号のキー
fn part(name: &str) -> SymbolKey {
    SymbolKey {
        namespace: "sxf.sfig".into(),
        name: name.to_owned(),
    }
}

/// フィーチャの引数を読む
struct Args<'f> {
    values: &'f [Arg],
}

impl Args<'_> {
    fn text(&self, at: usize) -> Option<String> {
        match self.values.get(at)? {
            Arg::Text(text) => Some(text.clone()),
            _ => None,
        }
    }

    fn num(&self, at: usize) -> Option<f64> {
        number(self.text(at)?.trim())
    }

    fn int(&self, at: usize) -> Option<i64> {
        let value = self.num(at)?;
        (value.fract() == 0.0 && value.abs() < 9.0e15).then_some(value as i64)
    }

    /// 数の並び。`(…)` の並びか、`'(1,2)'` のように囲んだ文字列
    fn nums(&self, at: usize) -> Option<Vec<f64>> {
        match self.values.get(at)? {
            Arg::List(items) => items
                .iter()
                .map(|item| {
                    let one = Args {
                        values: core::slice::from_ref(item),
                    };
                    one.num(0)
                })
                .collect(),
            _ => {
                let text = self.text(at)?;
                let inner = text.trim().strip_prefix('(')?.strip_suffix(')')?.trim();
                if inner.is_empty() {
                    return Some(Vec::new());
                }
                inner.split(',').map(|item| number(item.trim())).collect()
            }
        }
    }
}

/// 3 次のベジェ曲線をつないだもの（制御点が 3n + 1 個）を、内側のノットを 3 重にした 3 次の B スプラインにする。
/// 形は変わらない
fn bezier<C: Place>(xs: &[f64], ys: &[f64], closed: bool, at: &C) -> Option<Spline<C::P>> {
    let count = xs.len();
    if count != ys.len() || count < 4 || !(count - 1).is_multiple_of(3) {
        return None;
    }
    let pieces = (count - 1) / 3;
    let mut knots = vec![0.0; 4];
    let mut knot = 0.0;
    for _ in 1..pieces {
        knot += 1.0;
        knots.extend([knot; 3]);
    }
    knots.extend([knot + 1.0; 4]);
    Some(Spline {
        degree: 3,
        knots,
        control: xs.iter().zip(ys).map(|(x, y)| at.point(*x, *y)).collect(),
        weights: Vec::new(),
        fit: Vec::new(),
        start_tangent: None,
        end_tangent: None,
        closed,
        periodic: false,
        fit_tolerance: None,
        knot_parameterization: None,
    })
}

/// 作図グループの名前が示す画像のファイルの名前
fn raster_path(name: &str) -> Option<String> {
    let parts: Vec<&str> = name.split("$$").collect();
    let path = match parts.iter().position(|part| *part == "ATRU") {
        // $$ATRU$$番号$$名称$$属性名$$値
        Some(at) => (parts.get(at + 3) == Some(&"画像")).then(|| parts.get(at + 4..))??,
        None => {
            let at = parts.iter().position(|part| *part == "RASTER")?;
            parts.get(at + 1..)?
        }
    };
    let path = path.join("$$");
    (!path.is_empty()).then_some(path)
}

fn number(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|value| value.is_finite())
}

pub(crate) fn work(cx: &mut Cx, amount: u64, place: &Ref) -> Result<(), Error> {
    cx.check(Kind::Work, amount).map_err(|stop| {
        cx.report(stop.to_diagnostic().at(place.clone()));
        Error::Stopped(stop)
    })
}

fn model_bytes<T: ModelSize>(
    cx: &mut Cx,
    value: &T,
    place: &Ref,
    accounted: &mut u64,
) -> Result<(), Error> {
    let bytes = check_model_bytes(value, cx).map_err(|stop| {
        cx.report(stop.to_diagnostic().at(place.clone()));
        Error::Stopped(stop)
    })?;
    *accounted = accounted.saturating_add(bytes);
    Ok(())
}

fn draft_bytes(
    cx: &mut Cx,
    drafts: &[Draft],
    from: usize,
    place: &Ref,
    accounted: &mut u64,
) -> Result<(), Error> {
    for draft in drafts.get(from..).unwrap_or_default() {
        let bytes = check_draft_bytes(draft, cx).map_err(|stop| {
            cx.report(stop.to_diagnostic().at(place.clone()));
            Error::Stopped(stop)
        })?;
        *accounted = accounted.saturating_add(bytes);
    }
    Ok(())
}

fn stopped(cx: &mut Cx, stop: zumen_sdk::Stop, feature: Feature) -> Error {
    cx.report(stop.to_diagnostic().at(feature.source()));
    Error::Stopped(stop)
}

/// ハッチングのフィーチャの名前（`_feature` を除く）
const HATCHES: [&[u8]; 4] = [
    b"fill_area_style_colour",
    b"fill_area_style_hatching",
    b"fill_area_style_tiles",
    b"externally_defined_hatch",
];

/// 寸法のフィーチャの名前（`_feature` を除く）
const DIMENSIONS: [&[u8]; 5] = [
    b"linear_dim",
    b"curve_dim",
    b"angular_dim",
    b"radius_dim",
    b"diameter_dim",
];

/// 向きの角度（度）。長さがなければ `None`
fn degrees(x: f64, y: f64) -> Option<f64> {
    (x != 0.0 || y != 0.0).then(|| libm::atan2(y, x).to_degrees())
}

/// 補助線の傾き（度）。寸法線に垂直なら 0（決定 0127）
fn oblique(start: [f64; 2], end: [f64; 2], from: [f64; 2], to: [f64; 2]) -> f64 {
    let plain = (
        [end[0] - start[0], end[1] - start[1]],
        [to[0] - from[0], to[1] - from[1]],
    );
    // あふれも潰れもしない値は、前と同じ式で求める。そうでなければ、2 の冪で割った向きで求める（#728）
    let (u, v) = match judged(plain.0, plain.1) {
        Some(_) => plain,
        None => (direction(start, end), direction(from, to)),
    };
    match (degrees(v[0], v[1]), judged(u, v)) {
        (Some(angle), Some(true)) => angle.rem_euclid(180.0),
        _ => 0.0,
    }
}

/// 寸法線の向き `u` と補助線の向き `v` が垂直でないか（内積が長さの積の 1e-9 倍より大きいか）。内積か、比べる
/// 値が、あふれるか非正規数に潰れるなら `None`。向きの長さが 0 のときも、比べる値が 0 になるので `None`
fn judged(u: [f64; 2], v: [f64; 2]) -> Option<bool> {
    let dot = u[0] * v[0] + u[1] * v[1];
    // 前と同じ順に掛ける
    let limit = 1.0e-9 * (libm::hypot(u[0], u[1]) * libm::hypot(v[0], v[1]));
    (limit.is_normal() && (dot == 0.0 || dot.is_normal())).then(|| dot.abs() > limit)
}

/// `from` から `to` への向き。内積と長さの積があふれも潰れもしないよう、大きいほうの成分の指数を 0 にする 2 の冪で
/// 割る（#728）。割ったあとの成分が非正規数にならなければ、向きの角度と、垂直かを決める比は割る前と同じになる
fn direction(from: [f64; 2], to: [f64; 2]) -> [f64; 2] {
    let difference = [to[0] - from[0], to[1] - from[1]];
    // 差があふれれば、半分どうしの差から求める（有限の値の半分の差はあふれない）
    let difference = if difference.iter().all(|v| v.is_finite()) {
        difference
    } else {
        [to[0] * 0.5 - from[0] * 0.5, to[1] * 0.5 - from[1] * 0.5]
    };
    let largest = difference[0].abs().max(difference[1].abs());
    if !(largest > 0.0 && largest.is_finite()) {
        return difference;
    }
    let exponent = libm::frexp(largest).1;
    difference.map(|v| libm::scalbn(v, -exponent))
}

fn dropped(cx: &mut Cx, feature: Feature) {
    cx.report(
        Diagnostic::new(codes::SXF_LIFT_DROPPED)
            .with("kind", feature.kind())
            .at(feature.source()),
    );
}

fn invalid(cx: &mut Cx, feature: Feature) {
    cx.report(
        Diagnostic::new(codes::SXF_LIFT_INVALID)
            .with("kind", feature.kind())
            .at(feature.source()),
    );
}

fn missing(cx: &mut Cx, kind: &'static str, code: i64, source: &Ref) {
    cx.report(
        Diagnostic::new(codes::SXF_CODE_MISSING)
            .with("kind", kind)
            .with("code", code)
            .at(source.clone()),
    );
}
