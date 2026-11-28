//! 図面要素の正規化と境界箱（bbox）・座標抽出。
//!
//! 実寸の空間（[`ModelPoint`]）と用紙（[`PaperPoint`]）の要素を共通の 2 次元表現に正規化し、
//! 形式や空間種別によらない比較と幾何照合を可能にする。すべての三角関数・距離計算は `libm` を通す。

use zumen_base::{Cx, Key, Kind, Ref, Stop};

use crate::{
    Arrowhead, AttributeValue, Axis, Background, Boundary, Callout, CalloutContent, Cell, Clip,
    Color, Dimension, DimensionKind, Drawing2D, Edge, Element, Fill, Fit, Flow, FormattedText,
    Hash, Hatch, HatchLoop, Horizontal, Inherit, Islands, KnotParameterization, Label, Leader,
    Length, LineSpacing, LineTypeId, LineWeight, ModelPoint, PaperPoint, PathKind, Placement,
    PointLook, Polyline, Rotation, Shape, Span, Spline, Symbol, SymbolKey, Table, TableFormats,
    Text, Transparency, Underlay, UnderlayFrame, UnderlayKind, Vertex, Vertical, id,
};

use super::{DiffBbox, DiffElement, ElementKind};

/// 要素 1 件の基本的な論理展開バイト数
const BASE_ELEMENT_BYTES: u64 = 256;

/// 要素の座標点に対する 2 次元射影と長さ解決
pub(crate) trait Planar: Copy {
    fn xy(self) -> [f64; 2];
    fn same_space_length(self, length: Length) -> Option<f64>;
}

impl Planar for ModelPoint {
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

impl Planar for PaperPoint {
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

/// 空間に属する長さか、実寸空間内の用紙上長さ（JWW の用紙高さ文字など）か
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ResolvedLength {
    Space(f64),
    Paper(f64),
}

fn resolve_any_length<P: Planar>(anchor: P, length: Length) -> Option<ResolvedLength> {
    if let Some(value) = anchor.same_space_length(length) {
        return value.is_finite().then_some(ResolvedLength::Space(value));
    }
    match length {
        Length::Paper(paper) if paper.0.is_finite() => Some(ResolvedLength::Paper(paper.0)),
        Length::Paper(_) | Length::Model(_) => None,
    }
}

fn resolve_space_length<P: Planar>(anchor: P, length: Length) -> Result<f64, UnsupportedReason> {
    match anchor.same_space_length(length) {
        Some(v) if v.is_finite() => Ok(v),
        Some(_) => Err(UnsupportedReason::NonFinite),
        None => Err(UnsupportedReason::LengthSpace),
    }
}

/// 曲線の細分類。異なる曲線の種別を幾何照合で混ぜない
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum CurveSubKind {
    None,
    Line,
    Arc,
    Elliptic,
    Spline,
    Clothoid,
}

/// 幾何照合ができない理由
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UnsupportedReason {
    NonFinite,
    LengthSpace,
    EmptyGeometry,
    UnsupportedShape,
}

impl UnsupportedReason {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::NonFinite => "non_finite",
            Self::LengthSpace => "length_space",
            Self::EmptyGeometry => "empty_geometry",
            Self::UnsupportedShape => "unsupported_shape",
        }
    }
}

/// 線種参照の正規化（表の数値 ID でなく名前で比較する）
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LineTypeRef {
    Layer,
    Block,
    Own(Option<String>),
}

/// 要素のレイヤ・スタイルの比較用スナップショット
#[derive(Clone, Debug)]
pub(crate) struct StyleView {
    pub(crate) layer_name: Option<String>,
    pub(crate) own_color: Inherit<Color>,
    pub(crate) resolved_color: Inherit<Color>,
    pub(crate) own_line_type: LineTypeRef,
    pub(crate) resolved_line_type: LineTypeRef,
    pub(crate) line_type_scale: f64,
    pub(crate) own_line_weight: Option<Inherit<LineWeight>>,
    pub(crate) resolved_line_weight: Option<Inherit<LineWeight>>,
    pub(crate) own_transparency: Inherit<Transparency>,
    pub(crate) resolved_transparency: Inherit<Transparency>,
}

/// 空間種別を消去した 2 次元の頂点
#[derive(Clone, Copy, Debug)]
pub(crate) struct Vertex2 {
    pub(crate) point: [f64; 2],
    pub(crate) bulge: f64,
}

/// 空間種別を消去した 2 次元の辺
#[derive(Clone, Debug)]
pub(crate) enum Edge2 {
    Line {
        start: [f64; 2],
        end: [f64; 2],
    },
    Arc {
        center: [f64; 2],
        radius: f64,
        start: f64,
        end: f64,
        counterclockwise: bool,
    },
    Elliptic {
        center: [f64; 2],
        major: [f64; 2],
        ratio: f64,
        start: f64,
        end: f64,
        counterclockwise: bool,
    },
    Spline(Spline2),
    Clothoid {
        origin: [f64; 2],
        parameter: f64,
        angle: f64,
        counterclockwise: bool,
        start: f64,
        end: f64,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct Spline2 {
    pub(crate) degree: u32,
    pub(crate) knots: Vec<f64>,
    pub(crate) control: Vec<[f64; 2]>,
    pub(crate) weights: Vec<f64>,
    pub(crate) fit: Vec<[f64; 2]>,
    pub(crate) start_tangent: Option<[f64; 2]>,
    pub(crate) end_tangent: Option<[f64; 2]>,
    pub(crate) closed: bool,
    pub(crate) periodic: bool,
    pub(crate) fit_tolerance: Option<f64>,
    pub(crate) knot_parameterization: Option<KnotParameterization>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum TextPlacement2 {
    Anchor {
        point: [f64; 2],
        horizontal: Horizontal,
        vertical: Vertical,
    },
    Between {
        first: [f64; 2],
        second: [f64; 2],
        fit: Fit,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct Text2 {
    pub(crate) content: String,
    pub(crate) height: Option<ResolvedLength>,
    pub(crate) placement: TextPlacement2,
    pub(crate) rotation: f64,
    pub(crate) width_factor: f64,
    pub(crate) oblique: f64,
    pub(crate) backward: bool,
    pub(crate) upside_down: bool,
    pub(crate) style: String,
}

#[derive(Clone, Debug)]
pub(crate) struct Formatted2 {
    pub(crate) content: String,
    pub(crate) spans: Vec<Span>,
    pub(crate) height: Option<ResolvedLength>,
    pub(crate) point: [f64; 2],
    pub(crate) horizontal: Horizontal,
    pub(crate) vertical: Vertical,
    pub(crate) rotation_deg: f64,
    pub(crate) width: Option<ResolvedLength>,
    pub(crate) frame_height: Option<ResolvedLength>,
    pub(crate) flow: Flow,
    pub(crate) line_spacing: LineSpacing,
    pub(crate) background: Option<Background>,
    pub(crate) style: String,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum DimensionKind2 {
    Linear {
        first: [f64; 2],
        second: [f64; 2],
        line: [f64; 2],
        rotation: f64,
        oblique: f64,
    },
    Aligned {
        first: [f64; 2],
        second: [f64; 2],
        line: [f64; 2],
        oblique: f64,
    },
    Angular {
        vertex: [f64; 2],
        first: [f64; 2],
        second: [f64; 2],
        arc: [f64; 2],
    },
    AngularLines {
        first: [[f64; 2]; 2],
        second: [[f64; 2]; 2],
        arc: [f64; 2],
    },
    ArcLength {
        center: [f64; 2],
        first: [f64; 2],
        second: [f64; 2],
        arc: [f64; 2],
    },
    Radius {
        center: [f64; 2],
        chord: [f64; 2],
        leader: Option<ResolvedLength>,
    },
    Diameter {
        chord: [f64; 2],
        opposite: [f64; 2],
        leader: Option<ResolvedLength>,
    },
    Ordinate {
        origin: [f64; 2],
        feature: [f64; 2],
        leader_end: [f64; 2],
        axis: Axis,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct Dimension2 {
    pub(crate) kind: DimensionKind2,
    pub(crate) measurement: Option<f64>,
    pub(crate) label: Label,
    pub(crate) text_position: Option<[f64; 2]>,
    pub(crate) text_moved: bool,
    pub(crate) text_rotation: Option<f64>,
    pub(crate) text_attachment: Option<(Horizontal, Vertical)>,
    pub(crate) style: String,
}

#[derive(Clone, Debug)]
pub(crate) struct Attribute2 {
    pub(crate) tag: String,
    pub(crate) text: Text2,
    pub(crate) formatted: Option<Formatted2>,
    pub(crate) hidden: bool,
    pub(crate) style: StyleView,
}

#[derive(Clone, Debug)]
pub(crate) struct Grid2 {
    pub(crate) columns: u32,
    pub(crate) rows: u32,
    pub(crate) column_spacing: Option<ResolvedLength>,
    pub(crate) row_spacing: Option<ResolvedLength>,
}

#[derive(Clone, Debug)]
pub(crate) struct Symbol2 {
    pub(crate) key: SymbolKey,
    pub(crate) position: [f64; 2],
    pub(crate) scale: [f64; 2],
    pub(crate) rotation: f64,
    pub(crate) grid: Option<Grid2>,
    pub(crate) attributes: Vec<Attribute2>,
    pub(crate) clip: Option<Clip>,
}

#[derive(Clone, Debug)]
pub(crate) struct Branch2 {
    pub(crate) lines: Vec<Vec<[f64; 2]>>,
    pub(crate) end: Option<[f64; 2]>,
    pub(crate) dogleg_dir: Option<[f64; 2]>,
    pub(crate) dogleg_len: Option<ResolvedLength>,
}

#[derive(Clone, Debug)]
pub(crate) enum CalloutContent2 {
    None,
    Text(Box<Formatted2>),
    Symbol {
        symbol: Box<Symbol2>,
        values: Vec<String>,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct Callout2 {
    pub(crate) branches: Vec<Branch2>,
    pub(crate) content: CalloutContent2,
    pub(crate) path: PathKind,
    pub(crate) arrowhead: Arrowhead,
    pub(crate) arrow_size: Option<ResolvedLength>,
    pub(crate) landing: bool,
    pub(crate) scale: f64,
    pub(crate) line_style: StyleView,
    pub(crate) content_color: Inherit<Color>,
}

#[derive(Clone, Debug)]
pub(crate) struct Table2 {
    pub(crate) position: [f64; 2],
    pub(crate) direction_deg: f64,
    pub(crate) row_heights: Vec<Option<ResolvedLength>>,
    pub(crate) column_widths: Vec<Option<ResolvedLength>>,
    pub(crate) cells: Vec<Cell>,
    pub(crate) formats: Option<Box<TableFormats>>,
}

#[derive(Clone, Debug)]
pub(crate) enum HatchBoundary2 {
    Polyline {
        vertices: Vec<Vertex2>,
        closed: bool,
    },
    Edges(Vec<Edge2>),
}

#[derive(Clone, Debug)]
pub(crate) struct HatchLoop2 {
    pub(crate) boundary: HatchBoundary2,
    pub(crate) external: bool,
    pub(crate) outermost: bool,
    pub(crate) derived: bool,
    pub(crate) text_box: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Hatch2 {
    pub(crate) loops: Vec<HatchLoop2>,
    pub(crate) islands: Islands,
    pub(crate) fill: Fill,
    pub(crate) associative: bool,
    pub(crate) seeds: Vec<[f64; 2]>,
}

#[derive(Clone, Debug)]
pub(crate) enum UnderlayFrame2 {
    Pixels {
        size: [f64; 2],
        origin: [f64; 2],
        right: [f64; 2],
        top: [f64; 2],
    },
    Corners {
        origin: [f64; 2],
        right: [f64; 2],
        top: [f64; 2],
    },
    Scaled {
        origin: [f64; 2],
        scale: [Option<ResolvedLength>; 2],
        rotation: f64,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct Underlay2 {
    pub(crate) kind: UnderlayKind,
    pub(crate) path: String,
    pub(crate) page: Option<String>,
    pub(crate) frame: UnderlayFrame2,
    pub(crate) clip: Option<Clip>,
    pub(crate) visible: bool,
}

/// 空間種別を消去した要素の形
#[derive(Clone, Debug)]
pub(crate) enum Geom2 {
    Line {
        start: [f64; 2],
        end: [f64; 2],
    },
    Circle {
        center: [f64; 2],
        radius: f64,
    },
    Curve(Edge2),
    Polyline {
        vertices: Vec<Vertex2>,
        closed: bool,
        width: Option<ResolvedLength>,
        vertex_widths: Vec<[Option<ResolvedLength>; 2]>,
        line_type_generation: bool,
    },
    Text(Text2),
    Formatted(Box<Formatted2>),
    Dimension(Box<Dimension2>),
    Leader {
        path: Vec<[f64; 2]>,
        spline: bool,
        arrow: Option<bool>,
        style: String,
    },
    Callout(Box<Callout2>),
    Table(Box<Table2>),
    Underlay(Box<Underlay2>),
    Symbol(Box<Symbol2>),
    Hatch(Box<Hatch2>),
    Point {
        position: [f64; 2],
        rotation: f64,
        look: PointLook,
        construction: bool,
    },
    /// 座標が非有限、または長さの空間が不整合などで比較用幾何を組めなかった要素
    Opaque,
}

/// 比較・照合に使う 1 要素の正規化表現
#[derive(Clone, Debug)]
pub(crate) struct ElemView {
    pub(crate) id: String,
    pub(crate) place: String,
    pub(crate) stable_key: Option<Key>,
    pub(crate) source: Ref,
    pub(crate) hash: Hash,
    pub(crate) kind: ElementKind,
    pub(crate) sub_kind: CurveSubKind,
    pub(crate) style: StyleView,
    pub(crate) geom: Geom2,
    pub(crate) bbox: Option<DiffBbox>,
    pub(crate) center: Option<[f64; 2]>,
    pub(crate) unsupported: Option<UnsupportedReason>,
}

impl ElemView {
    pub(crate) fn to_public(&self) -> DiffElement {
        DiffElement {
            id: self.id.clone(),
            place: self.place.clone(),
            kind: self.kind,
            layer: self.style.layer_name.clone(),
            hash: self.hash,
            source: self.source.clone(),
            bbox: self.bbox,
        }
    }
}

/// 空間または用紙の要素一覧を、予算・中断を確かめながら正規化する
pub(crate) fn extract_elements<P: Planar + crate::Encode>(
    drawing: &Drawing2D,
    place: &str,
    elements: &[Element<P>],
    cx: &mut Cx<'_>,
) -> Result<Vec<ElemView>, Stop> {
    let count = u64::try_from(elements.len()).unwrap_or(u64::MAX);
    cx.check(Kind::Elements, count)?;
    cx.check(Kind::DecodedBytes, count.saturating_mul(BASE_ELEMENT_BYTES))?;
    let mut out = Vec::with_capacity(elements.len());
    let mut namer = id::Namer::new(place);
    for (index, element) in elements.iter().enumerate() {
        cx.check(Kind::Work, 1)?;
        let elem_id = namer.next(index, element);
        let hash = Hash::element_checked(element, cx)?;
        let kind = element_kind(&element.shape);
        let sub_kind = curve_sub_kind(&element.shape);
        let style = extract_style(drawing, element.layer, &element.style, cx)?;
        let bbox = shape_bbox(&element.shape);
        let center = bbox.and_then(|b| {
            let cx_val = (b.min_x + b.max_x) * 0.5;
            let cy_val = (b.min_y + b.max_y) * 0.5;
            (cx_val.is_finite() && cy_val.is_finite())
                .then_some([clean_zero(cx_val), clean_zero(cy_val)])
        });
        let (geom, mut unsupported) = match extract_geom(drawing, &element.shape, cx)? {
            Ok(geom) => (geom, None),
            Err(reason) => (Geom2::Opaque, Some(reason)),
        };
        if !element.style.line_type_scale.is_finite() && unsupported.is_none() {
            unsupported = Some(UnsupportedReason::NonFinite);
        }
        if matches!(element.shape, Shape::Underlay(_)) && unsupported.is_none() {
            // アンダーレイは外部の画像・PDF を指し、コアは中身を開かないため幾何照合の推測対象にしない
            unsupported = Some(UnsupportedReason::UnsupportedShape);
        }
        if unsupported.is_none() && center.is_none() {
            unsupported = Some(UnsupportedReason::EmptyGeometry);
        }
        cx.check(
            Kind::DecodedBytes,
            (elem_id.len() as u64).saturating_add(
                style
                    .layer_name
                    .as_ref()
                    .map_or(0, |name| name.len() as u64),
            ),
        )?;
        out.push(ElemView {
            id: elem_id,
            place: place.to_owned(),
            stable_key: element.source.key(),
            source: element.source.clone(),
            hash,
            kind,
            sub_kind,
            style,
            geom,
            bbox,
            center,
            unsupported,
        });
    }
    Ok(out)
}

pub(crate) fn clean_zero(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v }
}

fn finite_pt<P: Planar>(p: P) -> Result<[f64; 2], UnsupportedReason> {
    let [x, y] = p.xy();
    if x.is_finite() && y.is_finite() {
        Ok([clean_zero(x), clean_zero(y)])
    } else {
        Err(UnsupportedReason::NonFinite)
    }
}

fn finite_f64(v: f64) -> Result<f64, UnsupportedReason> {
    if v.is_finite() {
        Ok(clean_zero(v))
    } else {
        Err(UnsupportedReason::NonFinite)
    }
}

fn resolve_line_type(drawing: &Drawing2D, lt: Inherit<LineTypeId>) -> LineTypeRef {
    match lt {
        Inherit::Layer => LineTypeRef::Layer,
        Inherit::Block => LineTypeRef::Block,
        Inherit::Own(id) => LineTypeRef::Own(drawing.line_type(id).map(|l| l.name.clone())),
    }
}

fn extract_style(
    drawing: &Drawing2D,
    layer_id: crate::LayerId,
    style: &crate::Style,
    cx: &mut Cx<'_>,
) -> Result<StyleView, Stop> {
    cx.check(Kind::Work, 1)?;
    let layer = drawing.layer(layer_id);
    let layer_name = layer.map(|l| l.name.clone());
    let layer_style = layer.and_then(|l| l.style.as_ref());
    let resolved_color = match style.color {
        Inherit::Layer => layer_style
            .and_then(|s| s.color)
            .map_or(Inherit::Layer, Inherit::Own),
        other => other,
    };
    let resolved_lt_id = match style.line_type {
        Inherit::Layer => layer_style
            .and_then(|s| s.line_type)
            .map_or(Inherit::Layer, Inherit::Own),
        other => other,
    };
    let resolved_line_weight = style.line_weight.map(|own| match own {
        Inherit::Layer => layer_style
            .and_then(|s| s.line_weight)
            .map_or(Inherit::Layer, Inherit::Own),
        other => other,
    });
    let resolved_transparency = match style.transparency {
        Inherit::Layer => layer_style
            .and_then(|s| s.transparency)
            .map_or(Inherit::Layer, Inherit::Own),
        other => other,
    };
    Ok(StyleView {
        layer_name,
        own_color: style.color,
        resolved_color,
        own_line_type: resolve_line_type(drawing, style.line_type),
        resolved_line_type: resolve_line_type(drawing, resolved_lt_id),
        line_type_scale: style.line_type_scale,
        own_line_weight: style.line_weight,
        resolved_line_weight,
        own_transparency: style.transparency,
        resolved_transparency,
    })
}

fn extract_geom<P: Planar>(
    drawing: &Drawing2D,
    shape: &Shape<P>,
    cx: &mut Cx<'_>,
) -> Result<Result<Geom2, UnsupportedReason>, Stop> {
    Ok(match shape {
        Shape::Line { start, end } => match (finite_pt(*start), finite_pt(*end)) {
            (Ok(start), Ok(end)) => Ok(Geom2::Line { start, end }),
            (Err(e), _) | (_, Err(e)) => Err(e),
        },
        Shape::Circle { center, radius } => {
            match (finite_pt(*center), resolve_space_length(*center, *radius)) {
                (Ok(center), Ok(radius)) if radius >= 0.0 => Ok(Geom2::Circle { center, radius }),
                (Ok(_), Ok(_)) => Err(UnsupportedReason::NonFinite),
                (Err(e), _) | (_, Err(e)) => Err(e),
            }
        }
        Shape::Curve(edge) => match extract_edge(edge, cx)? {
            Ok(edge) => Ok(Geom2::Curve(edge)),
            Err(e) => Err(e),
        },
        Shape::Polyline(poly) => extract_polyline(poly, cx)?,
        Shape::Text(text) => extract_text(text, cx)?.map(Geom2::Text),
        Shape::Formatted(formatted) => {
            extract_formatted(formatted, cx)?.map(|f| Geom2::Formatted(Box::new(f)))
        }
        Shape::Dimension(dim) => extract_dimension(dim, cx)?.map(|d| Geom2::Dimension(Box::new(d))),
        Shape::Leader(leader) => extract_leader(leader, cx)?,
        Shape::Callout(callout) => {
            extract_callout(drawing, callout, cx)?.map(|c| Geom2::Callout(Box::new(c)))
        }
        Shape::Table(table) => extract_table(table, cx)?.map(|t| Geom2::Table(Box::new(t))),
        Shape::Underlay(underlay) => {
            extract_underlay(underlay, cx)?.map(|u| Geom2::Underlay(Box::new(u)))
        }
        Shape::Symbol(symbol) => {
            extract_symbol(drawing, symbol, cx)?.map(|s| Geom2::Symbol(Box::new(s)))
        }
        Shape::Hatch(hatch) => extract_hatch(hatch, cx)?.map(|h| Geom2::Hatch(Box::new(h))),
        Shape::Point(point) => match (finite_pt(point.position), finite_f64(point.rotation)) {
            (Ok(position), Ok(rotation)) => {
                if let PointLook::Marker { scale, .. } = &point.look
                    && !scale.is_finite()
                {
                    return Ok(Err(UnsupportedReason::NonFinite));
                }
                Ok(Geom2::Point {
                    position,
                    rotation,
                    look: point.look.clone(),
                    construction: point.construction,
                })
            }
            (Err(e), _) | (_, Err(e)) => Err(e),
        },
    })
}

fn extract_edge<P: Planar>(
    edge: &Edge<P>,
    cx: &mut Cx<'_>,
) -> Result<Result<Edge2, UnsupportedReason>, Stop> {
    cx.check(Kind::Work, 1)?;
    Ok(match edge {
        Edge::Line { start, end } => match (finite_pt(*start), finite_pt(*end)) {
            (Ok(start), Ok(end)) => Ok(Edge2::Line { start, end }),
            (Err(e), _) | (_, Err(e)) => Err(e),
        },
        Edge::Arc {
            center,
            radius,
            start,
            end,
            counterclockwise,
        } => {
            let center_pt = match finite_pt(*center) {
                Ok(v) => v,
                Err(e) => return Ok(Err(e)),
            };
            let r = match resolve_space_length(*center, *radius) {
                Ok(v) if v >= 0.0 => v,
                Ok(_) => return Ok(Err(UnsupportedReason::NonFinite)),
                Err(e) => return Ok(Err(e)),
            };
            let (s, e) = match (finite_f64(*start), finite_f64(*end)) {
                (Ok(s), Ok(e)) => (s, e),
                (Err(err), _) | (_, Err(err)) => return Ok(Err(err)),
            };
            Ok(Edge2::Arc {
                center: center_pt,
                radius: r,
                start: s,
                end: e,
                counterclockwise: *counterclockwise,
            })
        }
        Edge::Elliptic {
            center,
            major,
            ratio,
            start,
            end,
            counterclockwise,
        } => {
            let (Ok(c), Ok(m), Ok(r), Ok(s), Ok(e)) = (
                finite_pt(*center),
                finite_pt(*major),
                finite_f64(*ratio),
                finite_f64(*start),
                finite_f64(*end),
            ) else {
                return Ok(Err(UnsupportedReason::NonFinite));
            };
            Ok(Edge2::Elliptic {
                center: c,
                major: m,
                ratio: r,
                start: s,
                end: e,
                counterclockwise: *counterclockwise,
            })
        }
        Edge::Spline(spline) => extract_spline(spline, cx)?.map(Edge2::Spline),
        Edge::Clothoid {
            origin,
            parameter,
            angle,
            counterclockwise,
            start,
            end,
        } => {
            let o = match finite_pt(*origin) {
                Ok(v) => v,
                Err(e) => return Ok(Err(e)),
            };
            let param = match resolve_space_length(*origin, *parameter) {
                Ok(v) if v > 0.0 => v,
                Ok(_) => return Ok(Err(UnsupportedReason::NonFinite)),
                Err(e) => return Ok(Err(e)),
            };
            let s = match resolve_space_length(*origin, *start) {
                Ok(v) => v,
                Err(e) => return Ok(Err(e)),
            };
            let e = match resolve_space_length(*origin, *end) {
                Ok(v) => v,
                Err(e) => return Ok(Err(e)),
            };
            let a = match finite_f64(*angle) {
                Ok(v) => v,
                Err(err) => return Ok(Err(err)),
            };
            Ok(Edge2::Clothoid {
                origin: o,
                parameter: param,
                angle: a,
                counterclockwise: *counterclockwise,
                start: s,
                end: e,
            })
        }
    })
}

fn extract_spline<P: Planar>(
    spline: &Spline<P>,
    cx: &mut Cx<'_>,
) -> Result<Result<Spline2, UnsupportedReason>, Stop> {
    let n = spline
        .control
        .len()
        .saturating_add(spline.fit.len())
        .saturating_add(spline.knots.len())
        .saturating_add(spline.weights.len());
    let n_u64 = u64::try_from(n).unwrap_or(u64::MAX);
    cx.check(Kind::Work, n_u64.max(1))?;
    cx.check(Kind::DecodedBytes, n_u64.saturating_mul(24))?;
    if spline.control.is_empty() && spline.fit.is_empty() {
        return Ok(Err(UnsupportedReason::EmptyGeometry));
    }
    let mut control = Vec::with_capacity(spline.control.len());
    for &p in &spline.control {
        match finite_pt(p) {
            Ok(pt) => control.push(pt),
            Err(e) => return Ok(Err(e)),
        }
    }
    let mut fit = Vec::with_capacity(spline.fit.len());
    for &p in &spline.fit {
        match finite_pt(p) {
            Ok(pt) => fit.push(pt),
            Err(e) => return Ok(Err(e)),
        }
    }
    if !spline.knots.iter().all(|v| v.is_finite())
        || !spline.weights.iter().all(|v| v.is_finite())
        || spline.fit_tolerance.is_some_and(|v| !v.is_finite())
        || spline
            .start_tangent
            .is_some_and(|[x, y]| !(x.is_finite() && y.is_finite()))
        || spline
            .end_tangent
            .is_some_and(|[x, y]| !(x.is_finite() && y.is_finite()))
    {
        return Ok(Err(UnsupportedReason::NonFinite));
    }
    Ok(Ok(Spline2 {
        degree: spline.degree,
        knots: spline.knots.clone(),
        control,
        weights: spline.weights.clone(),
        fit,
        start_tangent: spline.start_tangent,
        end_tangent: spline.end_tangent,
        closed: spline.closed,
        periodic: spline.periodic,
        fit_tolerance: spline.fit_tolerance,
        knot_parameterization: spline.knot_parameterization,
    }))
}

fn extract_polyline<P: Planar>(
    poly: &Polyline<P>,
    cx: &mut Cx<'_>,
) -> Result<Result<Geom2, UnsupportedReason>, Stop> {
    let n = u64::try_from(poly.vertices.len()).unwrap_or(u64::MAX);
    cx.check(Kind::Work, n.max(1))?;
    cx.check(Kind::DecodedBytes, n.saturating_mul(32))?;
    let Some(first) = poly.vertices.first() else {
        return Ok(Err(UnsupportedReason::EmptyGeometry));
    };
    let mut vertices = Vec::with_capacity(poly.vertices.len());
    for v in &poly.vertices {
        match (finite_pt(v.point), finite_f64(v.bulge)) {
            (Ok(point), Ok(bulge)) => vertices.push(Vertex2 { point, bulge }),
            (Err(e), _) | (_, Err(e)) => return Ok(Err(e)),
        }
    }
    let width = match poly.width {
        Some(w) => match resolve_any_length(first.point, w) {
            Some(v) => Some(v),
            None => return Ok(Err(UnsupportedReason::LengthSpace)),
        },
        None => None,
    };
    let mut vertex_widths = Vec::with_capacity(poly.vertex_widths.len());
    cx.check(
        Kind::DecodedBytes,
        (poly.vertex_widths.len() as u64).saturating_mul(32),
    )?;
    for &[a, b] in &poly.vertex_widths {
        cx.check(Kind::Work, 1)?;
        vertex_widths.push([
            resolve_any_length(first.point, a),
            resolve_any_length(first.point, b),
        ]);
    }
    Ok(Ok(Geom2::Polyline {
        vertices,
        closed: poly.closed,
        width,
        vertex_widths,
        line_type_generation: poly.line_type_generation,
    }))
}

fn extract_text<P: Planar>(
    text: &Text<P>,
    cx: &mut Cx<'_>,
) -> Result<Result<Text2, UnsupportedReason>, Stop> {
    let bytes = (text.content.len() as u64).saturating_add(text.style.len() as u64);
    cx.check(Kind::Work, bytes.div_ceil(64).max(1))?;
    cx.check(Kind::DecodedBytes, bytes)?;
    let (anchor, placement) = match text.placement {
        Placement::Anchor {
            point,
            horizontal,
            vertical,
        } => match finite_pt(point) {
            Ok(pt) => (
                point,
                TextPlacement2::Anchor {
                    point: pt,
                    horizontal,
                    vertical,
                },
            ),
            Err(e) => return Ok(Err(e)),
        },
        Placement::Between { first, second, fit } => match (finite_pt(first), finite_pt(second)) {
            (Ok(p1), Ok(p2)) => (
                first,
                TextPlacement2::Between {
                    first: p1,
                    second: p2,
                    fit,
                },
            ),
            (Err(e), _) | (_, Err(e)) => return Ok(Err(e)),
        },
    };
    let (Ok(rotation), Ok(width_factor), Ok(oblique)) = (
        finite_f64(text.rotation),
        finite_f64(text.width_factor),
        finite_f64(text.oblique),
    ) else {
        return Ok(Err(UnsupportedReason::NonFinite));
    };
    let height = resolve_any_length(anchor, text.height.value);
    if height.is_none() {
        return Ok(Err(match text.height.value {
            Length::Model(m) if !m.value.is_finite() => UnsupportedReason::NonFinite,
            Length::Paper(p) if !p.0.is_finite() => UnsupportedReason::NonFinite,
            _ => UnsupportedReason::LengthSpace,
        }));
    }
    Ok(Ok(Text2 {
        content: text.content.clone(),
        height,
        placement,
        rotation,
        width_factor,
        oblique,
        backward: text.backward,
        upside_down: text.upside_down,
        style: text.style.clone(),
    }))
}

fn extract_formatted<P: Planar>(
    ft: &FormattedText<P>,
    cx: &mut Cx<'_>,
) -> Result<Result<Formatted2, UnsupportedReason>, Stop> {
    let bytes = (ft.content.len() as u64)
        .saturating_add(ft.style.len() as u64)
        .saturating_add((ft.spans.len() as u64).saturating_mul(64));
    cx.check(Kind::Work, bytes.div_ceil(64).max(1))?;
    cx.check(Kind::DecodedBytes, bytes)?;
    let point = match finite_pt(ft.point) {
        Ok(pt) => pt,
        Err(e) => return Ok(Err(e)),
    };
    let rotation_deg = match ft.rotation {
        Rotation::Angle(deg) => match finite_f64(deg) {
            Ok(v) => v,
            Err(e) => return Ok(Err(e)),
        },
        Rotation::Direction([dx, dy]) => {
            if !(dx.is_finite() && dy.is_finite()) {
                return Ok(Err(UnsupportedReason::NonFinite));
            }
            if dx == 0.0 && dy == 0.0 {
                0.0
            } else {
                clean_zero(libm::atan2(dy, dx).to_degrees())
            }
        }
    };
    if !ft.line_spacing.factor.is_finite() {
        return Ok(Err(UnsupportedReason::NonFinite));
    }
    let height = resolve_any_length(ft.point, ft.height.value);
    if height.is_none() {
        return Ok(Err(UnsupportedReason::LengthSpace));
    }
    let width = match ft.width {
        Some(w) => {
            let Some(resolved) = resolve_any_length(ft.point, w) else {
                return Ok(Err(UnsupportedReason::LengthSpace));
            };
            Some(resolved)
        }
        None => None,
    };
    let frame_height = match ft.frame_height {
        Some(h) => {
            let Some(resolved) = resolve_any_length(ft.point, h) else {
                return Ok(Err(UnsupportedReason::LengthSpace));
            };
            Some(resolved)
        }
        None => None,
    };
    Ok(Ok(Formatted2 {
        content: ft.content.clone(),
        spans: ft.spans.clone(),
        height,
        point,
        horizontal: ft.horizontal,
        vertical: ft.vertical,
        rotation_deg,
        width,
        frame_height,
        flow: ft.flow,
        line_spacing: ft.line_spacing,
        background: ft.background,
        style: ft.style.clone(),
    }))
}

fn extract_dimension<P: Planar>(
    dim: &Dimension<P>,
    cx: &mut Cx<'_>,
) -> Result<Result<Dimension2, UnsupportedReason>, Stop> {
    cx.check(Kind::Work, 4)?;
    cx.check(Kind::DecodedBytes, 256 + dim.style.len() as u64)?;
    let kind = match &dim.kind {
        DimensionKind::Linear {
            first,
            second,
            line,
            rotation,
            oblique,
        } => {
            let (Ok(first), Ok(second), Ok(line), Ok(rotation), Ok(oblique)) = (
                finite_pt(*first),
                finite_pt(*second),
                finite_pt(*line),
                finite_f64(*rotation),
                finite_f64(*oblique),
            ) else {
                return Ok(Err(UnsupportedReason::NonFinite));
            };
            DimensionKind2::Linear {
                first,
                second,
                line,
                rotation,
                oblique,
            }
        }
        DimensionKind::Aligned {
            first,
            second,
            line,
            oblique,
        } => {
            let (Ok(first), Ok(second), Ok(line), Ok(oblique)) = (
                finite_pt(*first),
                finite_pt(*second),
                finite_pt(*line),
                finite_f64(*oblique),
            ) else {
                return Ok(Err(UnsupportedReason::NonFinite));
            };
            DimensionKind2::Aligned {
                first,
                second,
                line,
                oblique,
            }
        }
        DimensionKind::Angular {
            vertex,
            first,
            second,
            arc,
        } => {
            let (Ok(vertex), Ok(first), Ok(second), Ok(arc)) = (
                finite_pt(*vertex),
                finite_pt(*first),
                finite_pt(*second),
                finite_pt(*arc),
            ) else {
                return Ok(Err(UnsupportedReason::NonFinite));
            };
            DimensionKind2::Angular {
                vertex,
                first,
                second,
                arc,
            }
        }
        DimensionKind::AngularLines { first, second, arc } => {
            let (Ok(f0), Ok(f1), Ok(s0), Ok(s1), Ok(arc)) = (
                finite_pt(first[0]),
                finite_pt(first[1]),
                finite_pt(second[0]),
                finite_pt(second[1]),
                finite_pt(*arc),
            ) else {
                return Ok(Err(UnsupportedReason::NonFinite));
            };
            DimensionKind2::AngularLines {
                first: [f0, f1],
                second: [s0, s1],
                arc,
            }
        }
        DimensionKind::ArcLength {
            center,
            first,
            second,
            arc,
        } => {
            let (Ok(center), Ok(first), Ok(second), Ok(arc)) = (
                finite_pt(*center),
                finite_pt(*first),
                finite_pt(*second),
                finite_pt(*arc),
            ) else {
                return Ok(Err(UnsupportedReason::NonFinite));
            };
            DimensionKind2::ArcLength {
                center,
                first,
                second,
                arc,
            }
        }
        DimensionKind::Radius {
            center,
            chord,
            leader,
        } => {
            let (Ok(c), Ok(ch)) = (finite_pt(*center), finite_pt(*chord)) else {
                return Ok(Err(UnsupportedReason::NonFinite));
            };
            DimensionKind2::Radius {
                center: c,
                chord: ch,
                leader: resolve_any_length(*center, *leader),
            }
        }
        DimensionKind::Diameter {
            chord,
            opposite,
            leader,
        } => {
            let (Ok(ch), Ok(op)) = (finite_pt(*chord), finite_pt(*opposite)) else {
                return Ok(Err(UnsupportedReason::NonFinite));
            };
            DimensionKind2::Diameter {
                chord: ch,
                opposite: op,
                leader: resolve_any_length(*chord, *leader),
            }
        }
        DimensionKind::Ordinate {
            origin,
            feature,
            leader_end,
            axis,
        } => {
            let (Ok(origin), Ok(feature), Ok(leader_end)) = (
                finite_pt(*origin),
                finite_pt(*feature),
                finite_pt(*leader_end),
            ) else {
                return Ok(Err(UnsupportedReason::NonFinite));
            };
            DimensionKind2::Ordinate {
                origin,
                feature,
                leader_end,
                axis: *axis,
            }
        }
    };
    let text_position = match dim.text.position {
        Some(p) => match finite_pt(p) {
            Ok(pt) => Some(pt),
            Err(e) => return Ok(Err(e)),
        },
        None => None,
    };
    let text_rotation = match dim.text.rotation {
        Some(r) => match finite_f64(r) {
            Ok(v) => Some(v),
            Err(e) => return Ok(Err(e)),
        },
        None => None,
    };
    let measurement = match &dim.measurement {
        Some(m) => match finite_f64(m.value) {
            Ok(v) => Some(v),
            Err(e) => return Ok(Err(e)),
        },
        None => None,
    };
    Ok(Ok(Dimension2 {
        kind,
        measurement,
        label: dim.label.clone(),
        text_position,
        text_moved: dim.text.moved,
        text_rotation,
        text_attachment: dim.text.attachment,
        style: dim.style.clone(),
    }))
}

fn extract_leader<P: Planar>(
    leader: &Leader<P>,
    cx: &mut Cx<'_>,
) -> Result<Result<Geom2, UnsupportedReason>, Stop> {
    let n = u64::try_from(leader.path.len()).unwrap_or(u64::MAX);
    cx.check(Kind::Work, n.max(1))?;
    cx.check(
        Kind::DecodedBytes,
        n.saturating_mul(24)
            .saturating_add(leader.style.len() as u64),
    )?;
    if leader.path.is_empty() {
        return Ok(Err(UnsupportedReason::EmptyGeometry));
    }
    let mut path = Vec::with_capacity(leader.path.len());
    for &p in &leader.path {
        match finite_pt(p) {
            Ok(pt) => path.push(pt),
            Err(e) => return Ok(Err(e)),
        }
    }
    Ok(Ok(Geom2::Leader {
        path,
        spline: leader.spline,
        arrow: leader.arrow,
        style: leader.style.clone(),
    }))
}

fn extract_symbol<P: Planar>(
    drawing: &Drawing2D,
    symbol: &Symbol<P>,
    cx: &mut Cx<'_>,
) -> Result<Result<Symbol2, UnsupportedReason>, Stop> {
    cx.check(
        Kind::Work,
        1_u64.saturating_add(symbol.attributes.len() as u64),
    )?;
    cx.check(
        Kind::DecodedBytes,
        128_u64
            .saturating_add(symbol.key.name.len() as u64)
            .saturating_add((symbol.attributes.len() as u64).saturating_mul(128)),
    )?;
    let (Ok(position), Ok(sx), Ok(sy), Ok(rotation)) = (
        finite_pt(symbol.position),
        finite_f64(symbol.scale[0]),
        finite_f64(symbol.scale[1]),
        finite_f64(symbol.rotation),
    ) else {
        return Ok(Err(UnsupportedReason::NonFinite));
    };
    let grid = symbol.grid.map(|g| Grid2 {
        columns: g.columns,
        rows: g.rows,
        column_spacing: resolve_any_length(symbol.position, g.column_spacing),
        row_spacing: resolve_any_length(symbol.position, g.row_spacing),
    });
    let mut attributes = Vec::with_capacity(symbol.attributes.len());
    for attr in &symbol.attributes {
        let text = match extract_text(&attr.text, cx)? {
            Ok(t) => t,
            Err(e) => return Ok(Err(e)),
        };
        let formatted = match &attr.formatted {
            Some(ft) => match extract_formatted(ft, cx)? {
                Ok(f) => Some(f),
                Err(e) => return Ok(Err(e)),
            },
            None => None,
        };
        let style = extract_style(drawing, attr.layer, &attr.style, cx)?;
        attributes.push(Attribute2 {
            tag: attr.tag.clone(),
            text,
            formatted,
            hidden: attr.hidden,
            style,
        });
    }
    if let Some(clip) = &symbol.clip
        && !clip
            .vertices
            .iter()
            .all(|[x, y]| x.is_finite() && y.is_finite())
    {
        return Ok(Err(UnsupportedReason::NonFinite));
    }
    Ok(Ok(Symbol2 {
        key: symbol.key.clone(),
        position,
        scale: [sx, sy],
        rotation,
        grid,
        attributes,
        clip: symbol.clip.clone(),
    }))
}

fn extract_callout<P: Planar>(
    drawing: &Drawing2D,
    callout: &Callout<P>,
    cx: &mut Cx<'_>,
) -> Result<Result<Callout2, UnsupportedReason>, Stop> {
    cx.check(
        Kind::Work,
        1_u64.saturating_add(callout.branches.len() as u64),
    )?;
    if !callout.scale.is_finite() {
        return Ok(Err(UnsupportedReason::NonFinite));
    }
    let mut anchor: Option<P> = None;
    let mut branches = Vec::with_capacity(callout.branches.len());
    for branch in &callout.branches {
        cx.check(Kind::Work, 1 + branch.lines.len() as u64)?;
        let mut lines = Vec::with_capacity(branch.lines.len());
        for line in &branch.lines {
            cx.check(Kind::Work, line.len() as u64)?;
            cx.check(Kind::DecodedBytes, (line.len() as u64).saturating_mul(24))?;
            let mut pts = Vec::with_capacity(line.len());
            for &p in line {
                anchor.get_or_insert(p);
                match finite_pt(p) {
                    Ok(pt) => pts.push(pt),
                    Err(e) => return Ok(Err(e)),
                }
            }
            lines.push(pts);
        }
        let end = match branch.end {
            Some(p) => {
                anchor.get_or_insert(p);
                match finite_pt(p) {
                    Ok(pt) => Some(pt),
                    Err(e) => return Ok(Err(e)),
                }
            }
            None => None,
        };
        let (dogleg_dir, dogleg_len) = match branch.dogleg {
            Some(d) => {
                if !(d.direction[0].is_finite() && d.direction[1].is_finite()) {
                    return Ok(Err(UnsupportedReason::NonFinite));
                }
                let len = anchor.and_then(|a| resolve_any_length(a, d.length));
                (Some(d.direction), len)
            }
            None => (None, None),
        };
        branches.push(Branch2 {
            lines,
            end,
            dogleg_dir,
            dogleg_len,
        });
    }
    let content = match &callout.content {
        CalloutContent::None => CalloutContent2::None,
        CalloutContent::Text(ft) => {
            anchor.get_or_insert(ft.point);
            match extract_formatted(ft, cx)? {
                Ok(f) => CalloutContent2::Text(Box::new(f)),
                Err(e) => return Ok(Err(e)),
            }
        }
        CalloutContent::Symbol { symbol, values } => {
            anchor.get_or_insert(symbol.position);
            match extract_symbol(drawing, symbol, cx)? {
                Ok(s) => CalloutContent2::Symbol {
                    symbol: Box::new(s),
                    values: values
                        .iter()
                        .map(|AttributeValue { text, .. }| text.clone())
                        .collect(),
                },
                Err(e) => return Ok(Err(e)),
            }
        }
    };
    if anchor.is_none() {
        return Ok(Err(UnsupportedReason::EmptyGeometry));
    }
    let arrow_size = anchor.and_then(|a| resolve_any_length(a, callout.arrow_size));
    let line_style = extract_style(drawing, crate::LayerId(0), &callout.line_style, cx)?;
    Ok(Ok(Callout2 {
        branches,
        content,
        path: callout.path,
        arrowhead: callout.arrowhead.clone(),
        arrow_size,
        landing: callout.landing,
        scale: callout.scale,
        line_style,
        content_color: callout.content_color,
    }))
}

fn extract_table<P: Planar>(
    table: &Table<P>,
    cx: &mut Cx<'_>,
) -> Result<Result<Table2, UnsupportedReason>, Stop> {
    let n = table
        .cells
        .len()
        .saturating_add(table.row_heights.len())
        .saturating_add(table.column_widths.len());
    cx.check(Kind::Work, (n as u64).max(1))?;
    cx.check(Kind::DecodedBytes, (n as u64).saturating_mul(64))?;
    let position = match finite_pt(table.position) {
        Ok(pt) => pt,
        Err(e) => return Ok(Err(e)),
    };
    let [dx, dy] = table.direction;
    if !(dx.is_finite() && dy.is_finite()) {
        return Ok(Err(UnsupportedReason::NonFinite));
    }
    let direction_deg = if dx == 0.0 && dy == 0.0 {
        0.0
    } else {
        clean_zero(libm::atan2(dy, dx).to_degrees())
    };
    let row_heights = table
        .row_heights
        .iter()
        .map(|&l| resolve_any_length(table.position, l))
        .collect();
    let column_widths = table
        .column_widths
        .iter()
        .map(|&l| resolve_any_length(table.position, l))
        .collect();
    Ok(Ok(Table2 {
        position,
        direction_deg,
        row_heights,
        column_widths,
        cells: table.cells.clone(),
        formats: table.formats.clone(),
    }))
}

fn extract_underlay<P: Planar>(
    underlay: &Underlay<P>,
    cx: &mut Cx<'_>,
) -> Result<Result<Underlay2, UnsupportedReason>, Stop> {
    cx.check(Kind::Work, 1)?;
    cx.check(
        Kind::DecodedBytes,
        128_u64.saturating_add(underlay.resource.path.len() as u64),
    )?;
    let frame = match &underlay.frame {
        UnderlayFrame::Pixels {
            size,
            origin,
            right,
            top,
        } => {
            let (Ok(sx), Ok(sy), Ok(origin), Ok(right), Ok(top)) = (
                finite_f64(size[0]),
                finite_f64(size[1]),
                finite_pt(*origin),
                finite_pt(*right),
                finite_pt(*top),
            ) else {
                return Ok(Err(UnsupportedReason::NonFinite));
            };
            UnderlayFrame2::Pixels {
                size: [sx, sy],
                origin,
                right,
                top,
            }
        }
        UnderlayFrame::Corners { origin, right, top } => {
            let (Ok(origin), Ok(right), Ok(top)) =
                (finite_pt(*origin), finite_pt(*right), finite_pt(*top))
            else {
                return Ok(Err(UnsupportedReason::NonFinite));
            };
            UnderlayFrame2::Corners { origin, right, top }
        }
        UnderlayFrame::Scaled {
            origin,
            scale,
            rotation,
        } => {
            let (Ok(o), Ok(rotation)) = (finite_pt(*origin), finite_f64(*rotation)) else {
                return Ok(Err(UnsupportedReason::NonFinite));
            };
            UnderlayFrame2::Scaled {
                origin: o,
                scale: [
                    resolve_any_length(*origin, scale[0]),
                    resolve_any_length(*origin, scale[1]),
                ],
                rotation,
            }
        }
    };
    if let Some(clip) = &underlay.clip
        && !clip
            .vertices
            .iter()
            .all(|[x, y]| x.is_finite() && y.is_finite())
    {
        return Ok(Err(UnsupportedReason::NonFinite));
    }
    Ok(Ok(Underlay2 {
        kind: underlay.kind,
        path: underlay.resource.path.clone(),
        page: underlay.page.clone(),
        frame,
        clip: underlay.clip.clone(),
        visible: underlay.visible,
    }))
}

fn extract_hatch<P: Planar>(
    hatch: &Hatch<P>,
    cx: &mut Cx<'_>,
) -> Result<Result<Hatch2, UnsupportedReason>, Stop> {
    cx.check(
        Kind::Work,
        1_u64
            .saturating_add(hatch.loops.len() as u64)
            .saturating_add(hatch.seeds.len() as u64),
    )?;
    if hatch.loops.is_empty() {
        return Ok(Err(UnsupportedReason::EmptyGeometry));
    }
    let mut loops = Vec::with_capacity(hatch.loops.len());
    let mut has_point = false;
    for lp in &hatch.loops {
        let boundary = match &lp.boundary {
            Boundary::Polyline { vertices, closed } => {
                let n = u64::try_from(vertices.len()).unwrap_or(u64::MAX);
                cx.check(Kind::Work, n.max(1))?;
                cx.check(Kind::DecodedBytes, n.saturating_mul(24))?;
                let mut vs = Vec::with_capacity(vertices.len());
                for v in vertices {
                    has_point = true;
                    match (finite_pt(v.point), finite_f64(v.bulge)) {
                        (Ok(point), Ok(bulge)) => vs.push(Vertex2 { point, bulge }),
                        (Err(e), _) | (_, Err(e)) => return Ok(Err(e)),
                    }
                }
                HatchBoundary2::Polyline {
                    vertices: vs,
                    closed: *closed,
                }
            }
            Boundary::Edges(edges) => {
                let n = u64::try_from(edges.len()).unwrap_or(u64::MAX);
                cx.check(Kind::Work, n.max(1))?;
                cx.check(Kind::DecodedBytes, n.saturating_mul(48))?;
                let mut es = Vec::with_capacity(edges.len());
                for edge in edges {
                    has_point = true;
                    match extract_edge(edge, cx)? {
                        Ok(e) => es.push(e),
                        Err(err) => return Ok(Err(err)),
                    }
                }
                HatchBoundary2::Edges(es)
            }
        };
        loops.push(HatchLoop2 {
            boundary,
            external: lp.external,
            outermost: lp.outermost,
            derived: lp.derived,
            text_box: lp.text_box,
        });
    }
    if !has_point {
        return Ok(Err(UnsupportedReason::EmptyGeometry));
    }
    let mut seeds = Vec::with_capacity(hatch.seeds.len());
    for &s in &hatch.seeds {
        match finite_pt(s) {
            Ok(pt) => seeds.push(pt),
            Err(e) => return Ok(Err(e)),
        }
    }
    Ok(Ok(Hatch2 {
        loops,
        islands: hatch.islands,
        fill: hatch.fill.clone(),
        associative: hatch.associative,
        seeds,
    }))
}

pub(crate) fn element_kind<P>(shape: &Shape<P>) -> ElementKind {
    match shape {
        Shape::Line { .. } => ElementKind::Line,
        Shape::Circle { .. } => ElementKind::Circle,
        Shape::Curve(_) => ElementKind::Curve,
        Shape::Polyline(_) => ElementKind::Polyline,
        Shape::Text(_) => ElementKind::Text,
        Shape::Formatted(_) => ElementKind::FormattedText,
        Shape::Dimension(_) => ElementKind::Dimension,
        Shape::Leader(_) => ElementKind::Leader,
        Shape::Callout(_) => ElementKind::Callout,
        Shape::Table(_) => ElementKind::Table,
        Shape::Underlay(_) => ElementKind::Underlay,
        Shape::Symbol(_) => ElementKind::Symbol,
        Shape::Hatch(_) => ElementKind::Hatch,
        Shape::Point(_) => ElementKind::Point,
    }
}

fn curve_sub_kind<P>(shape: &Shape<P>) -> CurveSubKind {
    match shape {
        Shape::Curve(Edge::Line { .. }) => CurveSubKind::Line,
        Shape::Curve(Edge::Arc { .. }) => CurveSubKind::Arc,
        Shape::Curve(Edge::Elliptic { .. }) => CurveSubKind::Elliptic,
        Shape::Curve(Edge::Spline(_)) => CurveSubKind::Spline,
        Shape::Curve(Edge::Clothoid { .. }) => CurveSubKind::Clothoid,
        _ => CurveSubKind::None,
    }
}

// ---------- 境界箱（bbox）計算（crates/zumen-abi/src/bounds.rs と同等の決定的計算） ----------

pub(crate) fn shape_bbox<P: Planar>(shape: &Shape<P>) -> Option<DiffBbox> {
    let mut b = Bounds(None);
    match shape {
        Shape::Line { start, end } => {
            b.point(*start);
            b.point(*end);
        }
        Shape::Circle { center, radius } => match center.same_space_length(*radius) {
            Some(r) if r.is_finite() => b.arc(center.xy(), r, 0.0, 360.0),
            _ => b.point(*center),
        },
        Shape::Curve(edge) => b.edge(edge),
        Shape::Polyline(polyline) => b.vertices(&polyline.vertices, polyline.closed),
        Shape::Text(text) => b.text(text),
        Shape::Formatted(formatted) => b.point(formatted.point),
        Shape::Dimension(dimension) => {
            match &dimension.kind {
                DimensionKind::Linear {
                    first,
                    second,
                    line,
                    ..
                }
                | DimensionKind::Aligned {
                    first,
                    second,
                    line,
                    ..
                } => b.points([*first, *second, *line]),
                DimensionKind::Angular {
                    vertex,
                    first,
                    second,
                    arc,
                }
                | DimensionKind::ArcLength {
                    center: vertex,
                    first,
                    second,
                    arc,
                } => b.points([*vertex, *first, *second, *arc]),
                DimensionKind::AngularLines { first, second, arc } => {
                    b.points([first[0], first[1], second[0], second[1], *arc]);
                }
                DimensionKind::Radius { center, chord, .. } => b.points([*center, *chord]),
                DimensionKind::Diameter {
                    chord, opposite, ..
                } => b.points([*chord, *opposite]),
                DimensionKind::Ordinate {
                    origin,
                    feature,
                    leader_end,
                    ..
                } => b.points([*origin, *feature, *leader_end]),
            }
            if let Some(position) = dimension.text.position {
                b.point(position);
            }
        }
        Shape::Leader(leader) => b.points(leader.path.iter().copied()),
        Shape::Callout(callout) => b.callout(callout),
        Shape::Table(table) => b.table(table),
        Shape::Underlay(underlay) => match &underlay.frame {
            UnderlayFrame::Pixels {
                origin, right, top, ..
            }
            | UnderlayFrame::Corners { origin, right, top } => {
                b.points([*origin, *right, *top]);
                let [[ox, oy], [rx, ry], [tx, ty]] = [origin.xy(), right.xy(), top.xy()];
                b.add(rx + tx - ox, ry + ty - oy);
            }
            UnderlayFrame::Scaled { origin, .. } => b.point(*origin),
        },
        Shape::Symbol(symbol) => b.symbol(symbol),
        Shape::Point(point) => b.point(point.position),
        Shape::Hatch(hatch) => {
            for HatchLoop { boundary, .. } in &hatch.loops {
                match boundary {
                    Boundary::Polyline { vertices, closed } => b.vertices(vertices, *closed),
                    Boundary::Edges(edges) => edges.iter().for_each(|edge| b.edge(edge)),
                }
            }
        }
    }
    b.0.map(|e| DiffBbox {
        min_x: clean_zero(e.min_x),
        min_y: clean_zero(e.min_y),
        max_x: clean_zero(e.max_x),
        max_y: clean_zero(e.max_y),
    })
}

struct Bounds(Option<DiffBbox>);

impl Bounds {
    fn add(&mut self, x: f64, y: f64) {
        if !(x.is_finite() && y.is_finite()) {
            return;
        }
        self.0 = Some(match self.0.take() {
            None => DiffBbox {
                min_x: x,
                min_y: y,
                max_x: x,
                max_y: y,
            },
            Some(e) => DiffBbox {
                min_x: e.min_x.min(x),
                min_y: e.min_y.min(y),
                max_x: e.max_x.max(x),
                max_y: e.max_y.max(y),
            },
        });
    }

    fn point<P: Planar>(&mut self, point: P) {
        let [x, y] = point.xy();
        self.add(x, y);
    }

    fn points<P: Planar>(&mut self, points: impl IntoIterator<Item = P>) {
        points.into_iter().for_each(|point| self.point(point));
    }

    fn arc(&mut self, [cx, cy]: [f64; 2], r: f64, from: f64, sweep: f64) {
        let extremes = [
            (0.0, cx + r, cy),
            (90.0, cx, cy + r),
            (180.0, cx - r, cy),
            (270.0, cx, cy - r),
        ];
        for (angle, x, y) in extremes {
            if (angle - from).rem_euclid(360.0) <= sweep {
                self.add(x, y);
            }
        }
    }

    fn edge<P: Planar>(&mut self, edge: &Edge<P>) {
        match edge {
            Edge::Line { start, end } => self.points([*start, *end]),
            Edge::Arc {
                center,
                radius,
                start,
                end,
                counterclockwise,
            } => {
                let Some(r) = center.same_space_length(*radius) else {
                    return self.point(*center);
                };
                if !(r.is_finite() && start.is_finite() && end.is_finite()) {
                    return self.point(*center);
                }
                let [cx, cy] = center.xy();
                for angle in [*start, *end] {
                    let t = angle.to_radians();
                    self.add(cx + r * libm::cos(t), cy + r * libm::sin(t));
                }
                let (from, sw) = arc_sweep(*start, *end, *counterclockwise);
                self.arc([cx, cy], r, from, sw);
            }
            Edge::Elliptic {
                center,
                major,
                ratio,
                start,
                end,
                counterclockwise,
            } => {
                let [cx, cy] = center.xy();
                let [ax, ay] = major.xy();
                if !(cx.is_finite()
                    && cy.is_finite()
                    && ax.is_finite()
                    && ay.is_finite()
                    && ratio.is_finite()
                    && start.is_finite()
                    && end.is_finite())
                {
                    return;
                }
                let (mx, my) = (ax - cx, ay - cy);
                let (nx, ny) = (-my * ratio, mx * ratio);
                let mut at = |degrees: f64| {
                    let t = degrees.to_radians();
                    let (c, s) = (libm::cos(t), libm::sin(t));
                    self.add(cx + mx * c + nx * s, cy + my * c + ny * s);
                };
                at(*start);
                at(*end);
                let (from, sw) = arc_sweep(*start, *end, *counterclockwise);
                for (along, across) in [(mx, nx), (my, ny)] {
                    let extreme = libm::atan2(across, along).to_degrees();
                    for angle in [extreme, extreme + 180.0] {
                        if (angle - from).rem_euclid(360.0) <= sw {
                            at(angle);
                        }
                    }
                }
            }
            Edge::Spline(spline) => {
                self.points(spline.control.iter().copied());
                self.points(spline.fit.iter().copied());
            }
            Edge::Clothoid {
                origin,
                parameter,
                angle,
                counterclockwise,
                start,
                end,
            } => {
                let (Some(a), Some(s0), Some(s1)) = (
                    origin.same_space_length(*parameter),
                    origin.same_space_length(*start),
                    origin.same_space_length(*end),
                ) else {
                    return self.point(*origin);
                };
                if !(a > 0.0
                    && a.is_finite()
                    && s0.is_finite()
                    && s1.is_finite()
                    && angle.is_finite())
                {
                    return self.point(*origin);
                }
                self.clothoid(origin.xy(), a, *angle, *counterclockwise, [s0, s1]);
            }
        }
    }

    fn clothoid(
        &mut self,
        [ox, oy]: [f64; 2],
        a: f64,
        angle: f64,
        counterclockwise: bool,
        [s0, s1]: [f64; 2],
    ) {
        const MAX_EXTREMES: f64 = 1024.0;
        let side = if counterclockwise { 1.0 } else { -1.0 };
        let t = angle.to_radians();
        let (c, s) = (libm::cos(t), libm::sin(t));
        let mut at = |length: f64| {
            let (x, y) = clothoid_point(a, side, length);
            self.add(ox + c * x - s * y, oy + s * x + c * y);
        };
        let (lo, hi) = (s0.min(s1), s0.max(s1));
        at(lo);
        at(hi);
        let turn = |length: f64| (length * length / (2.0 * a * a)).to_degrees();
        let mut extremes = Vec::new();
        for (from, to, sign) in [
            (lo.max(0.0), hi.max(0.0), 1.0),
            ((-hi).max(0.0), (-lo).max(0.0), -1.0),
        ] {
            if to <= from {
                continue;
            }
            let (p, q) = (turn(from), turn(to));
            let (first, last) = if side > 0.0 {
                (((angle + p) / 90.0).ceil(), ((angle + q) / 90.0).floor())
            } else {
                (((angle - q) / 90.0).ceil(), ((angle - p) / 90.0).floor())
            };
            if last - first >= MAX_EXTREMES {
                let r = lo.abs().max(hi.abs());
                self.add(ox - r, oy - r);
                self.add(ox + r, oy + r);
                return;
            }
            let mut k = first;
            let mut left = last - first;
            while left >= 0.0 {
                let phi = side * (90.0 * k - angle);
                extremes.push(sign * libm::sqrt(2.0 * a * a * phi.to_radians()));
                k += 1.0;
                left -= 1.0;
            }
        }
        extremes.into_iter().for_each(at);
    }

    fn vertices<P: Planar>(&mut self, vertices: &[Vertex<P>], closed: bool) {
        self.points(vertices.iter().map(|v| v.point));
        let next = vertices
            .iter()
            .skip(1)
            .chain(vertices.first().filter(|_| closed));
        for (vertex, next) in vertices.iter().zip(next) {
            let bulge = vertex.bulge;
            if bulge == 0.0 || !bulge.is_finite() {
                continue;
            }
            let ([px, py], [qx, qy]) = (vertex.point.xy(), next.point.xy());
            let (dx, dy) = (qx - px, qy - py);
            if dx == 0.0 && dy == 0.0 {
                continue;
            }
            let f = (1.0 - bulge * bulge) / (4.0 * bulge);
            let (cx, cy) = ((px + qx) / 2.0 - f * dy, (py + qy) / 2.0 + f * dx);
            let r = libm::hypot(px - cx, py - cy);
            let (sx, sy) = if bulge > 0.0 { (px, py) } else { (qx, qy) };
            let from = libm::atan2(sy - cy, sx - cx).to_degrees();
            let sw = 4.0 * libm::atan(bulge.abs()).to_degrees();
            self.arc([cx, cy], r, from, sw);
        }
    }

    fn text<P: Planar>(&mut self, text: &Text<P>) {
        match text.placement {
            Placement::Anchor { point, .. } => self.point(point),
            Placement::Between { first, second, .. } => self.points([first, second]),
        }
    }

    fn callout<P: Planar>(&mut self, callout: &Callout<P>) {
        for branch in &callout.branches {
            self.points(branch.lines.iter().flatten().copied());
            self.points(branch.end);
        }
        match &callout.content {
            CalloutContent::Text(text) => self.point(text.point),
            CalloutContent::Symbol { symbol, .. } => self.symbol(symbol),
            CalloutContent::None => {}
        }
    }

    fn table<P: Planar>(&mut self, table: &Table<P>) {
        self.point(table.position);
        let [dx, dy] = table.direction;
        let norm = libm::hypot(dx, dy);
        let sum = |lengths: &[Length]| -> Option<f64> {
            lengths
                .iter()
                .map(|l| table.position.same_space_length(*l))
                .sum()
        };
        let (Some(width), Some(height)) = (sum(&table.column_widths), sum(&table.row_heights))
        else {
            return;
        };
        if !(norm > 0.0 && norm.is_finite()) {
            return;
        }
        let (ux, uy) = (dx / norm, dy / norm);
        let [px, py] = table.position.xy();
        self.add(px + width * ux, py + width * uy);
        self.add(px + height * uy, py - height * ux);
        self.add(px + width * ux + height * uy, py + width * uy - height * ux);
    }

    fn symbol<P: Planar>(&mut self, symbol: &Symbol<P>) {
        self.point(symbol.position);
        for attribute in &symbol.attributes {
            self.text(&attribute.text);
            if let Some(formatted) = &attribute.formatted {
                self.point(formatted.point);
            }
        }
    }
}

pub(crate) fn arc_sweep(start: f64, end: f64, counterclockwise: bool) -> (f64, f64) {
    let (from, to) = if counterclockwise {
        (start, end)
    } else {
        (end, start)
    };
    let difference = to - from;
    if difference.abs() >= 360.0 {
        (from.rem_euclid(360.0), 360.0)
    } else {
        (from.rem_euclid(360.0), difference.rem_euclid(360.0))
    }
}

fn clothoid_point(a: f64, side: f64, length: f64) -> (f64, f64) {
    let steps = 32.0 * (length.abs() / a).ceil().clamp(1.0, 256.0);
    let h = length / steps;
    let (mut x, mut y) = (0.0, 0.0);
    let mut k = 0.0;
    while k <= steps {
        let weight = if k == 0.0 || k == steps {
            1.0
        } else if k % 2.0 == 1.0 {
            4.0
        } else {
            2.0
        };
        let t = h * k;
        let phi = t * t / (2.0 * a * a);
        x += weight * libm::cos(phi);
        y += weight * libm::sin(phi);
        k += 1.0;
    }
    (x * h / 3.0, side * y * h / 3.0)
}
