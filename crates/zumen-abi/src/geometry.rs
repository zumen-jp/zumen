//! 形の値（`geometry`）と図面モデルの形の行き来（決定 0139）。
//!
//! `entities` の読み取りでは Drawing2D の全 14 種類の要素を返す。点は要素の空間か用紙の座標、長さは同じ単位、
//! 角度は度で反時計回り。単独の円弧と楕円は反時計回りにたどる形で返す。

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use zumen_drawing::transform::{Point, transform};
use zumen_drawing::{
    Affine, Attribute, Axis, Branch, Callout, CalloutContent, Cell as DrawingCell, CellContent,
    CellFormat, Clip, Dimension, DimensionKind as Kind, DimensionText, Dogleg, Edge, Fit, Flow,
    FormattedText, Grid, HeightMeaning, Horizontal, Label, Leader, Length, LineSpacing, MarkerKey,
    ModelLength, ModelPoint, PaperLength, PaperPoint, PathKind, Placement, PointLook, Polyline,
    Rotation, Shape, Spline, Symbol, SymbolKey, Table, Text, Underlay,
    UnderlayFrame as DrawingUnderlayFrame, UnderlayKind as DrawingUnderlayKind, Vertex, Vertical,
};

use crate::bounds::Planar;
mod hatch;
use crate::messages::{
    ArcGeometry, Attachment, CalloutBranch, CalloutDogleg, CalloutGeometry, CalloutPath,
    CircleGeometry, ClothoidGeometry, DimensionAxis, DimensionGeometry, DimensionKind,
    DimensionLabel, EllipseGeometry, FormattedTextGeometry, Geometry, GeometryClip, HatchEdge,
    LeaderGeometry, LineGeometry, PointGeometry, PointMarker, PolylineGeometry, SplineGeometry,
    SymbolAttribute, SymbolGeometry, SymbolGrid, TableCell, TableCellContent, TableGeometry,
    TextFit, TextGeometry, TextHorizontal, TextVertical, UnderlayCornersFrame, UnderlayFrame,
    UnderlayGeometry, UnderlayKind, UnderlayPixelsFrame, UnderlayScaledFrame,
};
pub(crate) use hatch::work as hatch_work;

/// API の apply が書き戻す DXF と DWG の、ブロックの記号の名前空間
const BLOCK: &str = "dxf.block";

/// 点の既定義のマーカーの表の名前空間（決定 0160）
const MARKERS: [&str; 2] = ["sxf.marker", "jww.point"];

/// 形の値と行き来できる点
pub(crate) trait Spot: Planar + Point + PartialEq {
    /// 用紙の点。用紙の長さは図面の単位から mm に直したもので、直す倍率は書き戻す側だけが知る
    const PAPER: bool;

    /// この点と同じ座標の系の、値が `value` の長さ
    fn length_of(self, value: f64) -> Length;
}

impl Spot for ModelPoint {
    const PAPER: bool = false;

    fn length_of(self, value: f64) -> Length {
        Length::Model(ModelLength {
            space: self.space,
            value,
        })
    }
}

impl Spot for PaperPoint {
    const PAPER: bool = true;

    fn length_of(self, value: f64) -> Length {
        Length::Paper(PaperLength(value))
    }
}

/// 形の値。点と違う座標の系の長さを持つ形や非有限値など表せない形だけは `None`
pub(crate) fn geometry_of<P: Spot>(shape: &Shape<P>) -> Option<Geometry> {
    let xy = |point: P| Point::xy(point).to_vec();
    Some(match shape {
        Shape::Hatch(fill) => Geometry::Hatch(hatch::geometry_of(fill)?),
        Shape::Line { start, end } | Shape::Curve(Edge::Line { start, end }) => {
            Geometry::Line(LineGeometry {
                start: xy(*start),
                end: xy(*end),
            })
        }
        Shape::Circle { center, radius } => Geometry::Circle(CircleGeometry {
            center: xy(*center),
            radius: center.length(*radius)?,
        }),
        Shape::Curve(Edge::Arc {
            center,
            radius,
            start,
            end,
            counterclockwise,
        }) => {
            let (start, end) = if *counterclockwise {
                (*start, *end)
            } else {
                (*end, *start)
            };
            Geometry::Arc(ArcGeometry {
                center: xy(*center),
                radius: center.length(*radius)?,
                start_angle: start,
                end_angle: end,
                counterclockwise: None,
            })
        }
        Shape::Curve(Edge::Elliptic {
            center,
            major,
            ratio,
            start,
            end,
            counterclockwise,
        }) => {
            // 時計回りの弧は、同じ点をたどる反時計回りの弧にする
            let (start, end) = if *counterclockwise {
                (*start, *end)
            } else {
                (*end, *start)
            };
            Geometry::Ellipse(EllipseGeometry {
                center: xy(*center),
                major: xy(*major),
                ratio: *ratio,
                start_angle: start,
                end_angle: end,
                counterclockwise: None,
            })
        }
        Shape::Curve(Edge::Spline(spline)) => Geometry::Spline(spline_geometry(spline)?),
        Shape::Curve(Edge::Clothoid {
            origin,
            parameter,
            angle,
            counterclockwise,
            start,
            end,
        }) => Geometry::Clothoid(clothoid_geometry(
            *origin,
            *parameter,
            *angle,
            *counterclockwise,
            *start,
            *end,
        )?),
        Shape::Polyline(line) => {
            let curved = line.vertices.iter().any(|v| v.bulge != 0.0);
            let origin = line.vertices.first().map(|v| v.point);
            let length_of = |value: Length| -> Option<f64> {
                let v = match origin {
                    Some(point) => point.length(value)?,
                    None => spot_length::<P>(value)?,
                };
                v.is_finite().then_some(v)
            };
            let width = match line.width {
                Some(w) => Some(length_of(w)?),
                None => None,
            };
            let vertex_widths = if line.vertex_widths.is_empty() {
                None
            } else {
                let mut out = Vec::with_capacity(line.vertex_widths.len());
                for [start, end] in &line.vertex_widths {
                    out.push(vec![length_of(*start)?, length_of(*end)?]);
                }
                Some(out)
            };
            Geometry::Polyline(PolylineGeometry {
                points: line.vertices.iter().map(|v| xy(v.point)).collect(),
                bulges: curved.then(|| line.vertices.iter().map(|v| v.bulge).collect()),
                closed: line.closed,
                width,
                vertex_widths,
            })
        }
        Shape::Text(text) => {
            if !text.width_factor.is_finite() || text.width_factor <= 0.0 {
                return None;
            }
            let (point, end, fit, horizontal, vertical, rotation) = match text.placement {
                Placement::Anchor {
                    point,
                    horizontal,
                    vertical,
                } => (
                    point,
                    None,
                    None,
                    match horizontal {
                        Horizontal::Left => None,
                        Horizontal::Center => Some(TextHorizontal::Center),
                        Horizontal::Right => Some(TextHorizontal::Right),
                        Horizontal::Middle => Some(TextHorizontal::Middle),
                    },
                    match vertical {
                        Vertical::Baseline => None,
                        Vertical::Bottom => Some(TextVertical::Bottom),
                        Vertical::Middle => Some(TextVertical::Middle),
                        Vertical::Top => Some(TextVertical::Top),
                    },
                    text.rotation,
                ),
                Placement::Between { first, second, fit } => {
                    let ([x0, y0], [x1, y1]) = (Point::xy(first), Point::xy(second));
                    if x0 == x1 && y0 == y1 {
                        return None;
                    }
                    let rotation = libm::atan2(y1 - y0, x1 - x0).to_degrees();
                    (
                        first,
                        Some(xy(second)),
                        Some(match fit {
                            Fit::Aligned => TextFit::Aligned,
                            Fit::Fit => TextFit::Fit,
                        }),
                        None,
                        None,
                        rotation,
                    )
                }
            };
            // 実寸の空間の文字が用紙の長さで高さを持つ（JWW）なら、用紙の mm で返して印を付ける（#884）
            let (height, height_on_paper) =
                match (point.length(text.height.value), text.height.value) {
                    (Some(height), _) => (height, None),
                    (None, Length::Paper(PaperLength(height))) if !P::PAPER => (height, Some(true)),
                    (None, _) => return None,
                };
            Geometry::Text(TextGeometry {
                content: text.content.clone(),
                position: xy(point),
                end,
                fit,
                horizontal,
                vertical,
                height,
                height_on_paper,
                rotation,
                width_factor: (text.width_factor != 1.0).then_some(text.width_factor),
                oblique: (text.oblique != 0.0).then_some(text.oblique),
                backward: text.backward.then_some(true),
                upside_down: text.upside_down.then_some(true),
                style: Some(text.style.clone()),
                style_id: None,
            })
        }
        Shape::Formatted(text) => Geometry::FormattedText(FormattedTextGeometry {
            content: text.content.clone(),
            position: xy(text.point),
            height: text.point.length(text.height.value)?,
            rotation: degrees(text.rotation),
            attachment: attachment_of(text.horizontal, text.vertical),
            width: match text.width {
                Some(width) => Some(text.point.length(width)?),
                None => None,
            },
            style: Some(text.style.clone()),
            style_id: None,
        }),
        Shape::Symbol(symbol) => {
            let grid = symbol_grid_of(symbol)?;
            let namespace = (!matches!(
                symbol.key.namespace.as_ref(),
                BLOCK | "jww.block" | "sxf.sfig"
            ))
            .then(|| symbol.key.namespace.to_string());
            Geometry::Symbol(SymbolGeometry {
                name: symbol.key.name.clone(),
                namespace,
                position: xy(symbol.position),
                scale: symbol.scale.to_vec(),
                rotation: symbol.rotation,
                grid,
                attributes: (!symbol.attributes.is_empty()).then(|| {
                    symbol
                        .attributes
                        .iter()
                        .map(|attribute| SymbolAttribute {
                            tag: attribute.tag.clone(),
                            value: attribute.text.content.clone(),
                        })
                        .collect()
                }),
            })
        }
        Shape::Dimension(dimension) => Geometry::Dimension(dimension_geometry(dimension)?),
        // 注記の ID は、同じ空間か用紙の要素の並びから、呼ぶ側が書く
        Shape::Leader(leader) => Geometry::Leader(LeaderGeometry {
            path: leader
                .path
                .iter()
                .map(|point| Point::xy(*point).to_vec())
                .collect(),
            spline: leader.spline,
            arrow: leader.arrow,
            annotation: None,
            style: leader.style.clone(),
            style_id: None,
        }),
        Shape::Callout(callout) => Geometry::Callout(callout_geometry(callout)?),
        Shape::Table(table) => Geometry::Table(table_geometry(table)?),
        Shape::Underlay(underlay) => Geometry::Underlay(underlay_geometry(underlay)?),
        Shape::Point(dot) => Geometry::Point(PointGeometry {
            position: xy(dot.position),
            rotation: dot.rotation,
            marker: match &dot.look {
                PointLook::Document => None,
                PointLook::Marker { key, scale } => Some(PointMarker {
                    namespace: key.namespace.to_string(),
                    code: key.code.clone(),
                    scale: *scale,
                }),
                _ => None,
            },
            construction: dot.construction.then_some(true),
        }),
        _ => return None,
    })
}

/// 基準点がない要素で、点の座標の系（実寸か用紙か）に合う長さを取り出す
fn spot_length<P: Spot>(length: Length) -> Option<f64> {
    match (P::PAPER, length) {
        (true, Length::Paper(paper)) => Some(paper.0),
        (false, Length::Model(model)) => Some(model.value),
        _ => None,
    }
}

fn spline_geometry<P: Spot>(spline: &Spline<P>) -> Option<SplineGeometry> {
    if spline.degree < 1
        || spline.degree > 32767
        || (spline.control.is_empty() && spline.fit.is_empty())
    {
        return None;
    }
    let xy = |point: P| Point::xy(point).to_vec();
    Some(SplineGeometry {
        degree: spline.degree.into(),
        knots: spline.knots.clone(),
        control: spline.control.iter().map(|point| xy(*point)).collect(),
        weights: (!spline.weights.is_empty()).then(|| spline.weights.clone()),
        fit: (!spline.fit.is_empty()).then(|| spline.fit.iter().map(|point| xy(*point)).collect()),
        start_tangent: spline.start_tangent.map(Vec::from),
        end_tangent: spline.end_tangent.map(Vec::from),
        closed: spline.closed,
        periodic: spline.periodic,
    })
}

fn clothoid_geometry<P: Spot>(
    origin: P,
    parameter: Length,
    angle: f64,
    counterclockwise: bool,
    start: Length,
    end: Length,
) -> Option<ClothoidGeometry> {
    let [ox, oy] = Point::xy(origin);
    let parameter = origin.length(parameter)?;
    let start = origin.length(start)?;
    let end = origin.length(end)?;
    if !(ox.is_finite()
        && oy.is_finite()
        && parameter.is_finite()
        && parameter > 0.0
        && angle.is_finite()
        && start.is_finite()
        && end.is_finite())
    {
        return None;
    }
    Some(ClothoidGeometry {
        origin: vec![ox, oy],
        parameter,
        angle,
        counterclockwise,
        start,
        end,
    })
}

fn clip_geometry(clip: &Clip) -> Option<GeometryClip> {
    if !clip
        .vertices
        .iter()
        .all(|[x, y]| x.is_finite() && y.is_finite())
    {
        return None;
    }
    Some(GeometryClip {
        vertices: clip.vertices.iter().map(|xy| xy.to_vec()).collect(),
        inverted: clip.inverted,
    })
}

pub(super) fn hatch_edge_of<P: Spot>(edge: &Edge<P>) -> Option<HatchEdge> {
    let xy = |point: P| Point::xy(point).to_vec();
    Some(match edge {
        Edge::Line { start, end } => HatchEdge::Line(LineGeometry {
            start: xy(*start),
            end: xy(*end),
        }),
        Edge::Arc {
            center,
            radius,
            start,
            end,
            counterclockwise,
        } => HatchEdge::Arc(ArcGeometry {
            center: xy(*center),
            radius: center.length(*radius)?,
            start_angle: *start,
            end_angle: *end,
            counterclockwise: (!*counterclockwise).then_some(false),
        }),
        Edge::Elliptic {
            center,
            major,
            ratio,
            start,
            end,
            counterclockwise,
        } => HatchEdge::Ellipse(EllipseGeometry {
            center: xy(*center),
            major: xy(*major),
            ratio: *ratio,
            start_angle: *start,
            end_angle: *end,
            counterclockwise: (!*counterclockwise).then_some(false),
        }),
        Edge::Spline(spline) => HatchEdge::Spline(spline_geometry(spline)?),
        Edge::Clothoid {
            origin,
            parameter,
            angle,
            counterclockwise,
            start,
            end,
        } => HatchEdge::Clothoid(clothoid_geometry(
            *origin,
            *parameter,
            *angle,
            *counterclockwise,
            *start,
            *end,
        )?),
        _ => return None,
    })
}

fn underlay_geometry<P: Spot>(underlay: &Underlay<P>) -> Option<UnderlayGeometry> {
    let xy = |point: P| {
        let [x, y] = Point::xy(point);
        (x.is_finite() && y.is_finite()).then(|| vec![x, y])
    };
    let kind = match underlay.kind {
        DrawingUnderlayKind::Image => UnderlayKind::Image,
        DrawingUnderlayKind::Pdf => UnderlayKind::Pdf,
        DrawingUnderlayKind::Dwf => UnderlayKind::Dwf,
        DrawingUnderlayKind::Dgn => UnderlayKind::Dgn,
        _ => return None,
    };
    let frame = match &underlay.frame {
        DrawingUnderlayFrame::Pixels {
            size,
            origin,
            right,
            top,
        } => {
            if !size.iter().all(|v| v.is_finite()) {
                return None;
            }
            UnderlayFrame::Pixels(UnderlayPixelsFrame {
                size: size.to_vec(),
                origin: xy(*origin)?,
                right: xy(*right)?,
                top: xy(*top)?,
            })
        }
        DrawingUnderlayFrame::Corners { origin, right, top } => {
            UnderlayFrame::Corners(UnderlayCornersFrame {
                origin: xy(*origin)?,
                right: xy(*right)?,
                top: xy(*top)?,
            })
        }
        DrawingUnderlayFrame::Scaled {
            origin,
            scale,
            rotation,
        } => {
            let sx = origin.length(scale[0])?;
            let sy = origin.length(scale[1])?;
            if !(sx.is_finite() && sy.is_finite() && rotation.is_finite()) {
                return None;
            }
            UnderlayFrame::Scaled(UnderlayScaledFrame {
                origin: xy(*origin)?,
                scale: vec![sx, sy],
                rotation: *rotation,
            })
        }
        _ => return None,
    };
    let clip = match underlay.clip.as_ref() {
        Some(clip) => Some(clip_geometry(clip)?),
        None => None,
    };
    Some(UnderlayGeometry {
        kind,
        path: underlay.resource.path.clone(),
        page: underlay.page.clone(),
        frame,
        clip,
        visible: underlay.visible,
    })
}

/// 記号の格子間隔の座標の系を確かめ、形の値の格子にする
fn symbol_grid_of<P: Spot>(symbol: &Symbol<P>) -> Option<Option<SymbolGrid>> {
    Some(match &symbol.grid {
        Some(grid) => Some(SymbolGrid {
            columns: grid.columns.into(),
            rows: grid.rows.into(),
            column_spacing: symbol.position.length(grid.column_spacing)?,
            row_spacing: symbol.position.length(grid.row_spacing)?,
        }),
        None => None,
    })
}

/// 記号の名前空間と格子間隔の座標の系を確かめ、形の値の格子にする。固定のフィールドだけを調べる
pub(crate) fn symbol_grid<P: Spot>(symbol: &Symbol<P>) -> Option<Option<SymbolGrid>> {
    if !matches!(
        symbol.key.namespace.as_ref(),
        BLOCK | "jww.block" | "sxf.sfig"
    ) {
        return None;
    }
    symbol_grid_of(symbol)
}

/// 引出線つきの注記の形の値。長さは、枝または注記の点の空間か用紙のもの
fn callout_geometry<P: Spot>(callout: &Callout<P>) -> Option<CalloutGeometry> {
    let origin = callout
        .branches
        .iter()
        .find_map(|branch| {
            branch
                .lines
                .iter()
                .find_map(|line| line.first())
                .or(branch.end.as_ref())
                .copied()
        })
        .or(match &callout.content {
            CalloutContent::None => None,
            CalloutContent::Text(text) => Some(text.point),
            CalloutContent::Symbol { symbol, .. } => Some(symbol.position),
            _ => None,
        });
    let length_of = |value: Length| -> Option<f64> {
        match origin {
            Some(point) => point.length(value),
            None => spot_length::<P>(value),
        }
    };
    let xy = |point: &P| Point::xy(*point).to_vec();
    let (content, text, symbol) = match &callout.content {
        CalloutContent::None => (crate::messages::CalloutContent::None, None, None),
        CalloutContent::Text(text) => (
            crate::messages::CalloutContent::Text,
            Some(text.content.clone()),
            None,
        ),
        CalloutContent::Symbol { symbol, .. } => (
            crate::messages::CalloutContent::Symbol,
            None,
            Some(symbol.key.name.clone()),
        ),
        _ => return None,
    };
    Some(CalloutGeometry {
        branches: callout
            .branches
            .iter()
            .map(|branch| {
                Some(CalloutBranch {
                    lines: branch
                        .lines
                        .iter()
                        .map(|line| line.iter().map(xy).collect())
                        .collect(),
                    end: branch.end.as_ref().map(xy),
                    dogleg: match &branch.dogleg {
                        Some(dogleg) => Some(CalloutDogleg {
                            direction: dogleg.direction.to_vec(),
                            length: length_of(dogleg.length)?,
                        }),
                        None => None,
                    },
                })
            })
            .collect::<Option<_>>()?,
        path: match callout.path {
            PathKind::Straight => CalloutPath::Straight,
            PathKind::Spline => CalloutPath::Spline,
            PathKind::Hidden => CalloutPath::Hidden,
        },
        landing: callout.landing,
        arrow_size: length_of(callout.arrow_size)?,
        scale: callout.scale,
        content,
        text,
        symbol,
    })
}

/// 表の形の値。挿入点と違う座標の系の長さを持つものや行数・列数とセル数が合わないものは `None`
fn table_geometry<P: Spot>(table: &Table<P>) -> Option<TableGeometry> {
    let [dx, dy] = table.direction;
    if !(dx.is_finite() && dy.is_finite() && (dx != 0.0 || dy != 0.0)) {
        return None;
    }
    let expected = table
        .row_heights
        .len()
        .checked_mul(table.column_widths.len())?;
    if table.cells.len() != expected {
        return None;
    }
    let len = |value: Length| -> Option<f64> {
        let v = table.position.length(value)?;
        (v.is_finite() && v > 0.0).then_some(v)
    };
    let row_heights: Vec<f64> = table
        .row_heights
        .iter()
        .map(|h| len(*h))
        .collect::<Option<_>>()?;
    let column_widths: Vec<f64> = table
        .column_widths
        .iter()
        .map(|w| len(*w))
        .collect::<Option<_>>()?;
    let cells = table
        .cells
        .iter()
        .map(|cell| {
            if !cell.rotation.is_finite() || cell.span[0] == 0 || cell.span[1] == 0 {
                return None;
            }
            let (content, text, symbol, symbol_namespace) = match &cell.content {
                CellContent::Empty => (TableCellContent::Empty, None, None, None),
                CellContent::Text { content, .. } if !content.is_empty() => {
                    (TableCellContent::Text, Some(content.clone()), None, None)
                }
                CellContent::Text { .. } => (TableCellContent::Empty, None, None, None),
                CellContent::Symbol(key) => (
                    TableCellContent::Symbol,
                    None,
                    Some(key.name.clone()),
                    (key.namespace != BLOCK).then(|| key.namespace.to_string()),
                ),
                _ => return None,
            };
            Some(TableCell {
                content,
                text,
                symbol,
                symbol_namespace,
                span: (cell.span != [1, 1])
                    .then(|| vec![u64::from(cell.span[0]), u64::from(cell.span[1])]),
                covered: cell.covered.then_some(true),
                rotation: (cell.rotation != 0.0).then_some(cell.rotation),
            })
        })
        .collect::<Option<_>>()?;
    Some(TableGeometry {
        position: Point::xy(table.position).to_vec(),
        direction: table.direction.to_vec(),
        row_heights,
        column_widths,
        cells,
    })
}

/// 表の形の値で作った表。`was` は置き換える前の表で、足すときは `None`
fn table_of<P: Spot>(
    table: &TableGeometry,
    was: Option<&Table<P>>,
    origin: P,
) -> Result<Table<P>, String> {
    let at = |field: &str| format!("geometry/{field}");
    let position = match *table.position.as_slice() {
        [x, y] if x.is_finite() && y.is_finite() => origin.at([x, y]),
        _ => return Err(at("position")),
    };
    let direction = match *table.direction.as_slice() {
        [x, y] if x.is_finite() && y.is_finite() && (x != 0.0 || y != 0.0) => [x, y],
        _ => return Err(at("direction")),
    };
    if table.row_heights.is_empty()
        || was.is_some_and(|old| table.row_heights.len() != old.row_heights.len())
    {
        return Err(at("row_heights"));
    }
    let mut row_heights = Vec::with_capacity(table.row_heights.len());
    for (index, &value) in table.row_heights.iter().enumerate() {
        if !(value.is_finite() && value > 0.0) {
            return Err(format!("geometry/row_heights/{index}"));
        }
        row_heights.push(origin.length_of(value));
    }
    if table.column_widths.is_empty()
        || was.is_some_and(|old| table.column_widths.len() != old.column_widths.len())
    {
        return Err(at("column_widths"));
    }
    let mut column_widths = Vec::with_capacity(table.column_widths.len());
    for (index, &value) in table.column_widths.iter().enumerate() {
        if !(value.is_finite() && value > 0.0) {
            return Err(format!("geometry/column_widths/{index}"));
        }
        column_widths.push(origin.length_of(value));
    }
    let expected = row_heights
        .len()
        .checked_mul(column_widths.len())
        .ok_or_else(|| at("cells"))?;
    if table.cells.len() != expected || was.is_some_and(|old| table.cells.len() != old.cells.len())
    {
        return Err(at("cells"));
    }
    let mut cells = Vec::with_capacity(table.cells.len());
    for (index, item) in table.cells.iter().enumerate() {
        if item.symbol_namespace.is_some() {
            return Err(format!("geometry/cells/{index}/symbol_namespace"));
        }
        let old_cell = was.and_then(|old| old.cells.get(index));
        let span = match item.span.as_deref() {
            None => [1, 1],
            Some(&[cols, rows]) => match (u32::try_from(cols), u32::try_from(rows)) {
                (Ok(cols), Ok(rows)) if cols >= 1 && rows >= 1 => [cols, rows],
                _ => return Err(format!("geometry/cells/{index}/span")),
            },
            Some(_) => return Err(format!("geometry/cells/{index}/span")),
        };
        if let Some(old_cell) = old_cell
            && span != old_cell.span
        {
            return Err(format!("geometry/cells/{index}/span"));
        }
        let covered = item.covered.unwrap_or(false);
        if let Some(old_cell) = old_cell
            && covered != old_cell.covered
        {
            return Err(format!("geometry/cells/{index}/covered"));
        }
        let rotation = match item.rotation {
            None => 0.0,
            Some(value) if value.is_finite() => value,
            Some(_) => return Err(format!("geometry/cells/{index}/rotation")),
        };
        let content = match (item.content, &item.text, &item.symbol) {
            (TableCellContent::Empty, None, None) => {
                if let Some(old_cell) = old_cell
                    && matches!(old_cell.content, CellContent::Symbol(_))
                {
                    return Err(format!("geometry/cells/{index}/content"));
                }
                CellContent::Empty
            }
            (TableCellContent::Text, Some(text), None) => {
                if text.is_empty() || text.contains(['\n', '\r']) {
                    return Err(format!("geometry/cells/{index}/text"));
                }
                if let Some(old_cell) = old_cell
                    && matches!(old_cell.content, CellContent::Symbol(_))
                {
                    return Err(format!("geometry/cells/{index}/content"));
                }
                let absolute = Cell::new(false);
                let spans = zumen_acad::mtext_spans(text, &|value| {
                    absolute.set(true);
                    origin.length_of(value)
                });
                if P::PAPER && absolute.get() {
                    return Err(format!("geometry/cells/{index}/text"));
                }
                CellContent::Text {
                    content: text.clone(),
                    spans,
                }
            }
            (TableCellContent::Symbol, None, Some(symbol)) => {
                if symbol.is_empty() {
                    return Err(format!("geometry/cells/{index}/symbol"));
                }
                if let Some(old_cell) = old_cell {
                    match &old_cell.content {
                        CellContent::Symbol(key) if key.namespace == BLOCK => {
                            if key.name != *symbol {
                                return Err(format!("geometry/cells/{index}/symbol"));
                            }
                        }
                        _ => return Err(format!("geometry/cells/{index}/content")),
                    }
                }
                CellContent::Symbol(SymbolKey {
                    namespace: BLOCK.into(),
                    name: symbol.clone(),
                })
            }
            (TableCellContent::Empty, Some(_), _) | (TableCellContent::Symbol, Some(_), _) => {
                return Err(format!("geometry/cells/{index}/text"));
            }
            (TableCellContent::Empty, None, Some(_)) | (TableCellContent::Text, _, Some(_)) => {
                return Err(format!("geometry/cells/{index}/symbol"));
            }
            (TableCellContent::Text, None, None) => {
                return Err(format!("geometry/cells/{index}/text"));
            }
            (TableCellContent::Symbol, None, None) => {
                return Err(format!("geometry/cells/{index}/symbol"));
            }
        };
        let value = match old_cell {
            Some(old_cell) if content == old_cell.content => old_cell.value.clone(),
            _ => None,
        };
        cells.push(DrawingCell {
            content,
            span,
            covered,
            value,
            rotation,
            format: old_cell.map_or_else(CellFormat::default, |old_cell| old_cell.format.clone()),
        });
    }
    Ok(Table {
        position,
        direction,
        row_heights,
        column_widths,
        cells,
        style: was.and_then(|old| old.style.clone()),
        formats: was.and_then(|old| old.formats.clone()),
        drawn: was.and_then(|old| old.drawn.clone()),
    })
}

fn dimension_geometry<P: Spot>(dimension: &Dimension<P>) -> Option<DimensionGeometry> {
    let xy = |point: P| Point::xy(point).to_vec();
    let (label, content) = match &dimension.label {
        Label::Measurement => (DimensionLabel::Measurement, None),
        Label::Override { content, .. } => (DimensionLabel::Override, Some(content.clone())),
        Label::Hidden => (DimensionLabel::Hidden, None),
    };
    let mut geometry = DimensionGeometry {
        kind: DimensionKind::Linear,
        first: None,
        second: None,
        line: None,
        rotation: None,
        oblique: None,
        vertex: None,
        first_line: None,
        second_line: None,
        arc: None,
        center: None,
        chord: None,
        opposite: None,
        leader: None,
        origin: None,
        feature: None,
        leader_end: None,
        axis: None,
        label,
        content,
        measurement: dimension
            .measurement
            .as_ref()
            .map(|measured| measured.value),
        measurement_key: dimension
            .measurement
            .as_ref()
            .map(|measured| measured.key.to_string()),
        text_position: dimension.text.position.map(xy),
        text_rotation: dimension.text.rotation,
        style: dimension.style.clone(),
        style_id: None,
    };
    match dimension.kind {
        Kind::Linear {
            first,
            second,
            line,
            rotation,
            oblique,
        } => {
            geometry.first = Some(xy(first));
            geometry.second = Some(xy(second));
            geometry.line = Some(xy(line));
            geometry.rotation = Some(rotation);
            geometry.oblique = Some(oblique);
        }
        Kind::Aligned {
            first,
            second,
            line,
            oblique,
        } => {
            geometry.kind = DimensionKind::Aligned;
            geometry.first = Some(xy(first));
            geometry.second = Some(xy(second));
            geometry.line = Some(xy(line));
            geometry.oblique = Some(oblique);
        }
        Kind::Angular {
            vertex,
            first,
            second,
            arc,
        } => {
            geometry.kind = DimensionKind::Angular;
            geometry.vertex = Some(xy(vertex));
            geometry.first = Some(xy(first));
            geometry.second = Some(xy(second));
            geometry.arc = Some(xy(arc));
        }
        Kind::AngularLines { first, second, arc } => {
            geometry.kind = DimensionKind::AngularLines;
            geometry.first_line = Some(first.map(xy).to_vec());
            geometry.second_line = Some(second.map(xy).to_vec());
            geometry.arc = Some(xy(arc));
        }
        Kind::ArcLength {
            center,
            first,
            second,
            arc,
        } => {
            geometry.kind = DimensionKind::ArcLength;
            geometry.center = Some(xy(center));
            geometry.first = Some(xy(first));
            geometry.second = Some(xy(second));
            geometry.arc = Some(xy(arc));
        }
        Kind::Radius {
            center,
            chord,
            leader,
        } => {
            geometry.kind = DimensionKind::Radius;
            geometry.center = Some(xy(center));
            geometry.chord = Some(xy(chord));
            geometry.leader = Some(center.length(leader)?);
        }
        Kind::Diameter {
            chord,
            opposite,
            leader,
        } => {
            geometry.kind = DimensionKind::Diameter;
            geometry.chord = Some(xy(chord));
            geometry.opposite = Some(xy(opposite));
            geometry.leader = Some(chord.length(leader)?);
        }
        Kind::Ordinate {
            origin,
            feature,
            leader_end,
            axis,
        } => {
            geometry.kind = DimensionKind::Ordinate;
            geometry.origin = Some(xy(origin));
            geometry.feature = Some(xy(feature));
            geometry.leader_end = Some(xy(leader_end));
            geometry.axis = Some(match axis {
                Axis::X => DimensionAxis::X,
                Axis::Y => DimensionAxis::Y,
            });
        }
        _ => return None,
    }
    Some(geometry)
}

/// 寸法の形の値で作った寸法。`was` は置き換える前の寸法で、足すときは `None`。種類が持たないフィールドと、
/// 欠けたフィールドは、そのフィールドの場所を返す。測定値は元の形式が保存した値なので、置き換えでは元と同じ値だけを、
/// 足すときは書かないことだけを受ける。寸法を描いた部品は、置き換えでは元のまま持ち、足すときは持たない
fn dimension_of<P: Spot>(
    geometry: &DimensionGeometry,
    was: Option<&Dimension<P>>,
    origin: P,
) -> Result<Dimension<P>, String> {
    let at = |field: &str| format!("geometry/{field}");
    let point = |xy: &Option<Vec<f64>>, field: &str| match xy.as_deref() {
        Some(&[x, y]) if x.is_finite() && y.is_finite() => Ok(origin.at([x, y])),
        _ => Err(at(field)),
    };
    let pair = |line: &Option<Vec<Vec<f64>>>, field: &str| match line.as_deref() {
        Some([a, b]) => Ok([
            point(&Some(a.clone()), &format!("{field}/0"))?,
            point(&Some(b.clone()), &format!("{field}/1"))?,
        ]),
        _ => Err(at(field)),
    };
    let angle = |value: Option<f64>, field: &str| match value {
        Some(value) if value.is_finite() => Ok(value),
        _ => Err(at(field)),
    };
    let length = |value: Option<f64>, field: &str| match value {
        Some(value) if value.is_finite() && value >= 0.0 => Ok(origin.length_of(value)),
        _ => Err(at(field)),
    };
    // 種類ごとのフィールド。ほかのフィールドがあれば、そのフィールドを指す
    let present = [
        ("first", geometry.first.is_some()),
        ("second", geometry.second.is_some()),
        ("line", geometry.line.is_some()),
        ("rotation", geometry.rotation.is_some()),
        ("oblique", geometry.oblique.is_some()),
        ("vertex", geometry.vertex.is_some()),
        ("first_line", geometry.first_line.is_some()),
        ("second_line", geometry.second_line.is_some()),
        ("arc", geometry.arc.is_some()),
        ("center", geometry.center.is_some()),
        ("chord", geometry.chord.is_some()),
        ("opposite", geometry.opposite.is_some()),
        ("leader", geometry.leader.is_some()),
        ("origin", geometry.origin.is_some()),
        ("feature", geometry.feature.is_some()),
        ("leader_end", geometry.leader_end.is_some()),
        ("axis", geometry.axis.is_some()),
    ];
    let fields: &[&str] = match geometry.kind {
        DimensionKind::Linear => &["first", "second", "line", "rotation", "oblique"],
        DimensionKind::Aligned => &["first", "second", "line", "oblique"],
        DimensionKind::Angular => &["vertex", "first", "second", "arc"],
        DimensionKind::AngularLines => &["first_line", "second_line", "arc"],
        DimensionKind::ArcLength => &["center", "first", "second", "arc"],
        DimensionKind::Radius => &["center", "chord", "leader"],
        DimensionKind::Diameter => &["chord", "opposite", "leader"],
        DimensionKind::Ordinate => &["origin", "feature", "leader_end", "axis"],
    };
    if let Some((field, _)) = present
        .iter()
        .find(|(field, present)| *present && !fields.contains(field))
    {
        return Err(at(field));
    }
    let kind = match geometry.kind {
        DimensionKind::Linear => Kind::Linear {
            first: point(&geometry.first, "first")?,
            second: point(&geometry.second, "second")?,
            line: point(&geometry.line, "line")?,
            rotation: angle(geometry.rotation, "rotation")?,
            oblique: angle(geometry.oblique, "oblique")?,
        },
        DimensionKind::Aligned => Kind::Aligned {
            first: point(&geometry.first, "first")?,
            second: point(&geometry.second, "second")?,
            line: point(&geometry.line, "line")?,
            oblique: angle(geometry.oblique, "oblique")?,
        },
        DimensionKind::Angular => Kind::Angular {
            vertex: point(&geometry.vertex, "vertex")?,
            first: point(&geometry.first, "first")?,
            second: point(&geometry.second, "second")?,
            arc: point(&geometry.arc, "arc")?,
        },
        DimensionKind::AngularLines => Kind::AngularLines {
            first: pair(&geometry.first_line, "first_line")?,
            second: pair(&geometry.second_line, "second_line")?,
            arc: point(&geometry.arc, "arc")?,
        },
        DimensionKind::ArcLength => Kind::ArcLength {
            center: point(&geometry.center, "center")?,
            first: point(&geometry.first, "first")?,
            second: point(&geometry.second, "second")?,
            arc: point(&geometry.arc, "arc")?,
        },
        DimensionKind::Radius => Kind::Radius {
            center: point(&geometry.center, "center")?,
            chord: point(&geometry.chord, "chord")?,
            leader: length(geometry.leader, "leader")?,
        },
        DimensionKind::Diameter => Kind::Diameter {
            chord: point(&geometry.chord, "chord")?,
            opposite: point(&geometry.opposite, "opposite")?,
            leader: length(geometry.leader, "leader")?,
        },
        DimensionKind::Ordinate => Kind::Ordinate {
            origin: point(&geometry.origin, "origin")?,
            feature: point(&geometry.feature, "feature")?,
            leader_end: point(&geometry.leader_end, "leader_end")?,
            axis: match geometry.axis {
                Some(DimensionAxis::X) => Axis::X,
                Some(DimensionAxis::Y) => Axis::Y,
                None => return Err(at("axis")),
            },
        },
    };
    let label = match (geometry.label, &geometry.content) {
        (DimensionLabel::Measurement, None) => Label::Measurement,
        (DimensionLabel::Hidden, None) => Label::Hidden,
        (DimensionLabel::Override, Some(content)) => {
            // 寸法値の文字の改行は \P で書く。生の改行は、書き戻すファイルの行を壊す
            if content.contains(['\n', '\r']) {
                return Err(at("content"));
            }
            let absolute = Cell::new(false);
            let spans = zumen_acad::dimension_spans(content, &|value| {
                absolute.set(true);
                origin.length_of(value)
            });
            if P::PAPER && absolute.get() {
                return Err(at("content"));
            }
            Label::Override {
                content: content.clone(),
                spans,
            }
        }
        (DimensionLabel::Measurement | DimensionLabel::Hidden, Some(_))
        | (DimensionLabel::Override, None) => return Err(at("content")),
    };
    // 測定値は、置き換えでは元と同じ値とフィールドだけを受け、足すときは書かない
    let measurement = was.and_then(|was| was.measurement.clone());
    let given = geometry
        .measurement
        .zip(geometry.measurement_key.as_deref());
    if geometry.measurement.is_some() != geometry.measurement_key.is_some() {
        let field = if geometry.measurement.is_some() {
            "measurement_key"
        } else {
            "measurement"
        };
        return Err(at(field));
    }
    if given.is_some()
        && given
            != measurement
                .as_ref()
                .map(|measured| (measured.value, measured.key.as_ref()))
    {
        return Err(at("measurement"));
    }
    let position = match &geometry.text_position {
        Some(_) => Some(point(&geometry.text_position, "text_position")?),
        None => None,
    };
    let rotation = match geometry.text_rotation {
        Some(rotation) => Some(angle(Some(rotation), "text_rotation")?),
        None => None,
    };
    if geometry.style.is_empty() || was.is_some_and(|was| was.style != geometry.style) {
        return Err(at("style"));
    }
    Ok(Dimension {
        kind,
        measurement,
        label,
        text: DimensionText {
            position,
            moved: match was {
                Some(was) if position == was.text.position => was.text.moved,
                _ => position.is_some(),
            },
            rotation,
            attachment: was.and_then(|was| was.text.attachment),
        },
        style: geometry.style.clone(),
        block: was.and_then(|was| was.block.clone()),
    })
}

/// 形の値で作った形。`was` は置き換える前の形で、足すときは `None`。`origin` は、空間か用紙を決める点。
/// 合わない値は、`geometry` からのフィールドの場所を返す
pub(crate) fn shape_of<P: Spot>(
    geometry: &Geometry,
    was: Option<&Shape<P>>,
    origin: P,
) -> Result<Shape<P>, String> {
    let point = |xy: &[f64], field: &str| match *xy {
        [x, y] if x.is_finite() && y.is_finite() => Ok(origin.at([x, y])),
        _ => Err(format!("geometry/{field}")),
    };
    let positive = |value: f64, field: &str| {
        if value.is_finite() && value > 0.0 {
            Ok(origin.length_of(value))
        } else {
            Err(format!("geometry/{field}"))
        }
    };
    let finite = |value: f64, field: &str| {
        if value.is_finite() {
            Ok(value)
        } else {
            Err(format!("geometry/{field}"))
        }
    };
    let mismatch = || Err("geometry".to_string());
    // 文字の高さ。`height_on_paper` が真なら用紙の mm とする（#884）
    let text_height = |text: &TextGeometry| {
        let height = positive(text.height, "height")?;
        Ok::<_, String>(match (text.height_on_paper, height) {
            (Some(true), Length::Model(model)) => Length::Paper(PaperLength(model.value)),
            _ => height,
        })
    };
    // 2 点の間に合わせる文字の 2 点と合わせ方。AutoCAD は回転を 2 点から決め直すので、回転は 1 点目から
    // 2 点目への向きと同じでなければならない
    let between = |text: &TextGeometry| -> Result<Option<(P, P, Fit)>, String> {
        let (end, fit) = match (&text.end, text.fit) {
            (None, None) => return Ok(None),
            (Some(_), None) => return Err("geometry/fit".to_string()),
            (None, Some(_)) => return Err("geometry/end".to_string()),
            (Some(end), Some(fit)) => (end, fit),
        };
        let first = point(&text.position, "position")?;
        let second = point(end, "end")?;
        let ([x0, y0], [x1, y1]) = (Point::xy(first), Point::xy(second));
        if x0 == x1 && y0 == y1 {
            return Err("geometry/end".to_string());
        }
        let turn = (finite(text.rotation, "rotation")?
            - libm::atan2(y1 - y0, x1 - x0).to_degrees())
        .rem_euclid(360.0);
        if turn.min(360.0 - turn) > 1e-6 {
            return Err("geometry/rotation".to_string());
        }
        let fit = match fit {
            TextFit::Aligned => Fit::Aligned,
            TextFit::Fit => Fit::Fit,
        };
        Ok(Some((first, second, fit)))
    };
    Ok(match (geometry, was) {
        (Geometry::Hatch(fill), None) => Shape::Hatch(hatch::shape_of(fill, origin)?),
        (Geometry::Line(line), None | Some(Shape::Line { .. })) => Shape::Line {
            start: point(&line.start, "start")?,
            end: point(&line.end, "end")?,
        },
        (Geometry::Circle(circle), None | Some(Shape::Circle { .. })) => Shape::Circle {
            center: point(&circle.center, "center")?,
            radius: positive(circle.radius, "radius")?,
        },
        (Geometry::Arc(arc), None | Some(Shape::Curve(Edge::Arc { .. }))) => {
            if arc.counterclockwise == Some(false) {
                return Err("geometry/counterclockwise".to_string());
            }
            Shape::Curve(Edge::Arc {
                center: point(&arc.center, "center")?,
                radius: positive(arc.radius, "radius")?,
                start: finite(arc.start_angle, "start_angle")?,
                end: finite(arc.end_angle, "end_angle")?,
                counterclockwise: true,
            })
        }
        (Geometry::Ellipse(ellipse), None | Some(Shape::Curve(Edge::Elliptic { .. }))) => {
            if ellipse.counterclockwise == Some(false) {
                return Err("geometry/counterclockwise".to_string());
            }
            let center = point(&ellipse.center, "center")?;
            let major = point(&ellipse.major, "major")?;
            if Point::xy(major) == Point::xy(center) {
                return Err("geometry/major".to_string());
            }
            if !(ellipse.ratio > 0.0 && ellipse.ratio <= 1.0) {
                return Err("geometry/ratio".to_string());
            }
            Shape::Curve(Edge::Elliptic {
                center,
                major,
                ratio: ellipse.ratio,
                start: finite(ellipse.start_angle, "start_angle")?,
                end: finite(ellipse.end_angle, "end_angle")?,
                counterclockwise: true,
            })
        }
        (Geometry::Spline(spline), was @ (None | Some(Shape::Curve(Edge::Spline(_))))) => {
            let degree = u32::try_from(spline.degree)
                .ok()
                .filter(|degree| *degree >= 1)
                .ok_or_else(|| "geometry/degree".to_string())?;
            // 置き換えでは、制御点で決まるものとフィット点で決まるものを入れ替えない。DWG の場合（scenario）が
            // 変わるため
            let fitting = spline.fit.is_some();
            // フィット許容差とノットの取り方は、置き換える前の値のまま
            let kept = match was {
                Some(Shape::Curve(Edge::Spline(old))) => {
                    (old.fit_tolerance, old.knot_parameterization)
                }
                _ => (None, None),
            };
            if let Some(Shape::Curve(Edge::Spline(old))) = was
                && !old.fit.is_empty()
                && (!old.control.is_empty()
                    || !old.knots.is_empty()
                    || !old.weights.is_empty()
                    || old.start_tangent == Some([0.0, 0.0])
                    || old.end_tangent == Some([0.0, 0.0]))
            {
                return mismatch();
            }
            if let Some(Shape::Curve(Edge::Spline(old))) = was
                && old.fit.is_empty() == fitting
            {
                return Err(if fitting {
                    "geometry/fit"
                } else {
                    "geometry/control"
                }
                .to_string());
            }
            if let Some(fit) = &spline.fit {
                if !spline.knots.is_empty() {
                    return Err("geometry/knots".to_string());
                }
                if !spline.control.is_empty() {
                    return Err("geometry/control".to_string());
                }
                if spline.weights.is_some() {
                    return Err("geometry/weights".to_string());
                }
                if fit.len() < 2 {
                    return Err("geometry/fit".to_string());
                }
                let mut points = Vec::with_capacity(fit.len());
                for (index, xy) in fit.iter().enumerate() {
                    points.push(point(xy, &format!("fit/{index}"))?);
                }
                // 0 の接線は、DWG では接線なしと同じに書かれるので受けない
                let tangent = |given: &Option<Vec<f64>>, field: &str| match given.as_deref() {
                    None => Ok(None),
                    Some(&[x, y]) if x.is_finite() && y.is_finite() && (x != 0.0 || y != 0.0) => {
                        Ok(Some([x, y]))
                    }
                    Some(_) => Err(format!("geometry/{field}")),
                };
                return Ok(Shape::Curve(Edge::Spline(Spline {
                    degree,
                    knots: Vec::new(),
                    control: Vec::new(),
                    weights: Vec::new(),
                    fit: points,
                    start_tangent: tangent(&spline.start_tangent, "start_tangent")?,
                    end_tangent: tangent(&spline.end_tangent, "end_tangent")?,
                    closed: spline.closed,
                    periodic: spline.periodic,
                    fit_tolerance: kept.0,
                    knot_parameterization: kept.1,
                })));
            }
            if spline.start_tangent.is_some() {
                return Err("geometry/start_tangent".to_string());
            }
            if spline.end_tangent.is_some() {
                return Err("geometry/end_tangent".to_string());
            }
            let mut control = Vec::with_capacity(spline.control.len());
            for (index, xy) in spline.control.iter().enumerate() {
                control.push(point(xy, &format!("control/{index}"))?);
            }
            if control.len() <= degree as usize {
                return Err("geometry/control".to_string());
            }
            for (index, knot) in spline.knots.iter().enumerate() {
                finite(*knot, &format!("knots/{index}"))?;
            }
            // ノットは減らない並びで、周期的でなければ制御点の数と次数と 1 の和の数
            if spline
                .knots
                .windows(2)
                .any(|pair| matches!(*pair, [a, b] if b < a))
                || (!spline.periodic && spline.knots.len() != control.len() + degree as usize + 1)
            {
                return Err("geometry/knots".to_string());
            }
            let weights = match &spline.weights {
                None => Vec::new(),
                Some(weights)
                    if weights.len() == control.len()
                        && weights.iter().all(|w| w.is_finite() && *w > 0.0) =>
                {
                    weights.clone()
                }
                Some(_) => return Err("geometry/weights".to_string()),
            };
            Shape::Curve(Edge::Spline(Spline {
                degree,
                knots: spline.knots.clone(),
                control,
                weights,
                fit: Vec::new(),
                start_tangent: None,
                end_tangent: None,
                closed: spline.closed,
                periodic: spline.periodic,
                fit_tolerance: None,
                knot_parameterization: None,
            }))
        }
        (Geometry::Polyline(line), was) => {
            if line.vertex_widths.is_some() {
                return Err("geometry/vertex_widths".to_string());
            }
            // 幅と線種の生成は置き換える前の値のまま。頂点ごとの幅は頂点の数で決まるので、持つものは置き換えない
            let (width, line_type_generation) = match was {
                None => {
                    if line.width.is_some() {
                        return Err("geometry/width".to_string());
                    }
                    (None, false)
                }
                Some(Shape::Polyline(old)) if old.vertex_widths.is_empty() => {
                    if let Some(given_width) = line.width {
                        let expected = old.width.and_then(|w| origin.length(w));
                        if expected != Some(given_width) {
                            return Err("geometry/width".to_string());
                        }
                    }
                    (old.width, old.line_type_generation)
                }
                Some(_) => return mismatch(),
            };
            if line.points.len() < 2 {
                return Err("geometry/points".to_string());
            }
            let bulges = match &line.bulges {
                None => vec![0.0; line.points.len()],
                Some(bulges) if bulges.len() == line.points.len() => bulges.clone(),
                Some(_) => return Err("geometry/bulges".to_string()),
            };
            let mut vertices = Vec::with_capacity(line.points.len());
            for (index, (xy, bulge)) in line.points.iter().zip(bulges).enumerate() {
                vertices.push(Vertex {
                    point: point(xy, &format!("points/{index}"))?,
                    bulge: finite(bulge, &format!("bulges/{index}"))?,
                });
            }
            Shape::Polyline(Polyline {
                vertices,
                closed: line.closed,
                width,
                vertex_widths: Vec::new(),
                line_type_generation,
            })
        }
        // 足す文字は、AutoCAD の系統の TEXT の高さ（40）として書く。API の apply が書けるのは DXF と DWG だけ
        (Geometry::Text(text), None) => {
            if text.content.contains(['\n', '\r']) {
                return Err("geometry/content".to_string());
            }
            let placement = match between(text)? {
                Some((first, second, fit)) => {
                    if text.horizontal.is_some() {
                        return Err("geometry/horizontal".to_string());
                    }
                    if text.vertical.is_some() {
                        return Err("geometry/vertical".to_string());
                    }
                    Placement::Between { first, second, fit }
                }
                None => Placement::Anchor {
                    point: point(&text.position, "position")?,
                    horizontal: text.horizontal.map_or(Horizontal::Left, text_horizontal_of),
                    vertical: text.vertical.map_or(Vertical::Baseline, text_vertical_of),
                },
            };
            Shape::Text(Text {
                content: text.content.clone(),
                placement,
                height: zumen_drawing::Height {
                    value: text_height(text)?,
                    meaning: HeightMeaning::Declared("dxf.TEXT.40".into()),
                },
                rotation: finite(text.rotation, "rotation")?,
                width_factor: match text.width_factor {
                    Some(value) if value.is_finite() && value > 0.0 => value,
                    Some(_) => return Err("geometry/width_factor".to_string()),
                    None => 1.0,
                },
                oblique: match text.oblique {
                    Some(value) => finite(value, "oblique")?,
                    None => 0.0,
                },
                backward: text.backward.unwrap_or(false),
                upside_down: text.upside_down.unwrap_or(false),
                style: text.style.clone().unwrap_or_else(|| "Standard".to_string()),
            })
        }
        // 置き換える文字は、高さの意味と位置合わせを元の文字から受け継ぐ。文字スタイルの参照は書き戻す側が確かめる
        (Geometry::Text(text), Some(Shape::Text(old))) => {
            // 1 点に置く文字と 2 点の間に合わせる文字は、入れ替えない
            let placement = match (old.placement, between(text)?) {
                (
                    Placement::Anchor {
                        horizontal,
                        vertical,
                        ..
                    },
                    None,
                ) => {
                    if text
                        .horizontal
                        .is_some_and(|given| text_horizontal_of(given) != horizontal)
                    {
                        return Err("geometry/horizontal".to_string());
                    }
                    if text
                        .vertical
                        .is_some_and(|given| text_vertical_of(given) != vertical)
                    {
                        return Err("geometry/vertical".to_string());
                    }
                    Placement::Anchor {
                        point: point(&text.position, "position")?,
                        horizontal,
                        vertical,
                    }
                }
                (Placement::Between { fit: was, .. }, Some((first, second, fit))) => {
                    if fit != was {
                        return Err("geometry/fit".to_string());
                    }
                    if text.horizontal.is_some() {
                        return Err("geometry/horizontal".to_string());
                    }
                    if text.vertical.is_some() {
                        return Err("geometry/vertical".to_string());
                    }
                    Placement::Between { first, second, fit }
                }
                (Placement::Anchor { .. }, Some(_)) | (Placement::Between { .. }, None) => {
                    return Err("geometry/end".to_string());
                }
            };
            if text.content.contains(['\n', '\r']) {
                return Err("geometry/content".to_string());
            }
            Shape::Text(Text {
                content: text.content.clone(),
                placement,
                height: zumen_drawing::Height {
                    value: text_height(text)?,
                    meaning: old.height.meaning.clone(),
                },
                rotation: finite(text.rotation, "rotation")?,
                width_factor: match text.width_factor {
                    Some(value) if value.is_finite() && value > 0.0 => value,
                    Some(_) => return Err("geometry/width_factor".to_string()),
                    None => old.width_factor,
                },
                oblique: match text.oblique {
                    Some(value) => finite(value, "oblique")?,
                    None => old.oblique,
                },
                backward: text.backward.unwrap_or(old.backward),
                upside_down: text.upside_down.unwrap_or(old.upside_down),
                style: text
                    .style
                    .as_ref()
                    .filter(|style| !style.eq_ignore_ascii_case(&old.style))
                    .cloned()
                    .unwrap_or_else(|| old.style.clone()),
            })
        }
        (Geometry::FormattedText(text), was) => {
            let was = match was {
                None => None,
                Some(Shape::Formatted(old)) => Some(old),
                Some(_) => return mismatch(),
            };
            // MTEXT の改行は \P で書く。生の改行は、書き戻すファイルの行を壊す
            if text.content.contains(['\n', '\r']) {
                return Err("geometry/content".to_string());
            }
            // 区間は、書き戻す側が内容を解釈し直した区間と合わなければならない。用紙では、内容の中の絶対の
            // 高さなどを mm に直す倍率が分からないので、そうした書式を持つ内容は受けない
            let absolute = Cell::new(false);
            let spans = zumen_acad::mtext_spans(&text.content, &|value| {
                absolute.set(true);
                origin.length_of(value)
            });
            if P::PAPER && absolute.get() {
                return Err("geometry/content".to_string());
            }
            let rotation = finite(text.rotation, "rotation")?;
            let direction = || {
                let radians = rotation.to_radians();
                let (sin, cos) = (libm::sin(radians), libm::cos(radians));
                Rotation::Direction([cos, sin])
            };
            // 置き換えるときは元と同じ形（角度か向き）で持つ。DWG に足す MTEXT は向きでしか書けないので、
            // 0 でない角度は向きにして足す
            let rotation = match was.map(|old| old.rotation) {
                Some(old) if degrees(old) == rotation => old,
                Some(Rotation::Angle(_)) => Rotation::Angle(rotation),
                Some(Rotation::Direction(_)) => direction(),
                None if rotation == 0.0 => Rotation::Angle(0.0),
                None => direction(),
            };
            let (horizontal, vertical) = match (text.attachment, was) {
                (Some(attachment), _) => placement_of(attachment),
                (None, Some(old)) => (old.horizontal, old.vertical),
                (None, None) => (Horizontal::Left, Vertical::Top),
            };
            let width = match text.width {
                Some(width) => Some(positive(width, "width")?),
                None => None,
            };
            let point = point(&text.position, "position")?;
            let height = positive(text.height, "height")?;
            Shape::Formatted(match was {
                Some(old) => FormattedText {
                    content: text.content.clone(),
                    spans,
                    height: zumen_drawing::Height {
                        value: height,
                        meaning: old.height.meaning.clone(),
                    },
                    point,
                    horizontal,
                    vertical,
                    rotation,
                    width,
                    frame_height: old.frame_height,
                    flow: old.flow,
                    line_spacing: old.line_spacing,
                    background: old.background,
                    style: text
                        .style
                        .as_ref()
                        .filter(|style| !style.eq_ignore_ascii_case(&old.style))
                        .cloned()
                        .unwrap_or_else(|| old.style.clone()),
                },
                None => FormattedText {
                    content: text.content.clone(),
                    spans,
                    height: zumen_drawing::Height {
                        value: height,
                        meaning: HeightMeaning::Declared("dxf.MTEXT.40".into()),
                    },
                    point,
                    horizontal,
                    vertical,
                    rotation,
                    width,
                    frame_height: None,
                    flow: Flow::LeftToRight,
                    line_spacing: LineSpacing {
                        factor: 1.0,
                        exact: false,
                    },
                    background: None,
                    style: text.style.clone().unwrap_or_else(|| "Standard".to_string()),
                },
            })
        }
        (Geometry::Symbol(symbol), was) => {
            if symbol.namespace.is_some() {
                return Err("geometry/namespace".to_string());
            }
            let was = match was {
                None => None,
                Some(Shape::Symbol(old)) => Some(old),
                Some(_) => return mismatch(),
            };
            let position = point(&symbol.position, "position")?;
            let scale = match *symbol.scale.as_slice() {
                [x, y] if [x, y].iter().all(|v| v.is_finite() && *v != 0.0) => [x, y],
                _ => return Err("geometry/scale".to_string()),
            };
            let rotation = finite(symbol.rotation, "rotation")?;
            let grid = match &symbol.grid {
                None => None,
                Some(grid) => {
                    let count = |value: u64| u32::try_from(value).ok().filter(|n| *n >= 1);
                    let (Some(columns), Some(rows)) = (count(grid.columns), count(grid.rows))
                    else {
                        return Err("geometry/grid".to_string());
                    };
                    // 読み直すと、1×1 の格子は格子なしになる
                    if (columns, rows) == (1, 1) {
                        return Err("geometry/grid".to_string());
                    }
                    Some(Grid {
                        columns,
                        rows,
                        column_spacing: origin
                            .length_of(finite(grid.column_spacing, "grid/column_spacing")?),
                        row_spacing: origin
                            .length_of(finite(grid.row_spacing, "grid/row_spacing")?),
                    })
                }
            };
            let counts = |grid: &Option<Grid>| grid.as_ref().map(|g| (g.columns, g.rows));
            Shape::Symbol(match was {
                // 置き換えは、定義・格子の列と行の数・属性・切り抜きを変えない。属性は置く点などに合わせて
                // 動かせないので、属性を持つ記号は置く点・尺度・回転も変えない
                Some(old) => {
                    if symbol.name != old.key.name {
                        return Err("geometry/name".to_string());
                    }
                    if counts(&grid) != counts(&old.grid) {
                        return Err("geometry/grid".to_string());
                    }
                    // 属性は、数・順・タグを変えず、値だけを変えられる（表題欄の項目の書き換えなど）。
                    // 値は 1 行で、書式つきの値（複数行の属性）を持つ属性の値は変えない
                    let mut attributes = old.attributes.clone();
                    if let Some(given) = &symbol.attributes {
                        if given.len() != old.attributes.len() {
                            return Err("geometry/attributes".to_string());
                        }
                        for (index, (new, was)) in given.iter().zip(&mut attributes).enumerate() {
                            if new.tag != was.tag {
                                return Err(format!("geometry/attributes/{index}/tag"));
                            }
                            if new.value == was.text.content {
                                continue;
                            }
                            if new.value.contains(['\n', '\r']) || was.formatted.is_some() {
                                return Err(format!("geometry/attributes/{index}/value"));
                            }
                            was.text.content.clone_from(&new.value);
                        }
                    }
                    if !old.attributes.is_empty()
                        && (position != old.position
                            || scale != old.scale
                            || rotation != old.rotation)
                    {
                        return mismatch();
                    }
                    Symbol {
                        position,
                        scale,
                        rotation,
                        grid,
                        attributes,
                        ..old.clone()
                    }
                }
                None => Symbol {
                    key: SymbolKey {
                        namespace: BLOCK.into(),
                        name: symbol.name.clone(),
                    },
                    position,
                    scale,
                    rotation,
                    grid,
                    attributes: Vec::new(),
                    clip: None,
                },
            })
        }
        (Geometry::Dimension(dimension), None) => {
            Shape::Dimension(dimension_of(dimension, None, origin)?)
        }
        (Geometry::Dimension(dimension), Some(Shape::Dimension(was))) => {
            Shape::Dimension(dimension_of(dimension, Some(was), origin)?)
        }
        (Geometry::Table(table), None) => Shape::Table(table_of(table, None, origin)?),
        (Geometry::Table(table), Some(Shape::Table(was))) => {
            Shape::Table(table_of(table, Some(was), origin)?)
        }
        // 引出線は、経路・曲線か・矢印を替える。注記の参照は元のままにし、足すときは持たない。注記の ID が
        // 元の注記を指すかは、呼ぶ側が確かめる
        (Geometry::Leader(leader), was @ (None | Some(Shape::Leader(_)))) => {
            let was = match was {
                Some(Shape::Leader(was)) => Some(was),
                _ => None,
            };
            if leader.path.len() < 2 {
                return Err("geometry/path".to_string());
            }
            let path = leader
                .path
                .iter()
                .enumerate()
                .map(|(index, xy)| point(xy, &format!("path/{index}")))
                .collect::<Result<Vec<_>, _>>()?;
            if was.is_none() && leader.annotation.is_some() {
                return Err("geometry/annotation".to_string());
            }
            if leader.style.is_empty() || was.is_some_and(|was| was.style != leader.style) {
                return Err("geometry/style".to_string());
            }
            Shape::Leader(Leader {
                path,
                spline: leader.spline,
                arrow: leader.arrow,
                annotation: was.and_then(|was| was.annotation.clone()),
                style: leader.style.clone(),
            })
        }
        // 引出線つきの注記は、枝だけを替える。ほかのフィールドは元の値と同じでなければならない（決定 0185）
        (Geometry::Callout(callout), Some(Shape::Callout(was))) => {
            let current = callout_geometry(was).ok_or("geometry")?;
            for (field, same) in [
                ("path", callout.path == current.path),
                ("landing", callout.landing == current.landing),
                ("arrow_size", callout.arrow_size == current.arrow_size),
                ("scale", callout.scale == current.scale),
                ("content", callout.content == current.content),
                ("text", callout.text == current.text),
                ("symbol", callout.symbol == current.symbol),
            ] {
                if !same {
                    return Err(format!("geometry/{field}"));
                }
            }
            Shape::Callout(Callout {
                branches: branches_of(&callout.branches, origin)?,
                ..was.clone()
            })
        }
        // 足す注記は、中身を持たないものだけを作る。書き戻す側は、まだ MULTILEADER を足さない
        (Geometry::Callout(callout), None) => {
            if callout.content != crate::messages::CalloutContent::None
                || callout.text.is_some()
                || callout.symbol.is_some()
            {
                return Err("geometry/content".to_string());
            }
            Shape::Callout(Callout {
                branches: branches_of(&callout.branches, origin)?,
                content: CalloutContent::None,
                path: match callout.path {
                    CalloutPath::Straight => PathKind::Straight,
                    CalloutPath::Spline => PathKind::Spline,
                    CalloutPath::Hidden => PathKind::Hidden,
                },
                arrowhead: zumen_drawing::Arrowhead::Default,
                arrow_size: origin.length_of(finite(callout.arrow_size, "arrow_size")?),
                landing: callout.landing,
                scale: positive(callout.scale, "scale").map(|_| callout.scale)?,
                line_style: zumen_drawing::Style {
                    color: zumen_drawing::Inherit::Block,
                    line_type: zumen_drawing::Inherit::Block,
                    line_type_scale: 1.0,
                    line_weight: Some(zumen_drawing::Inherit::Block),
                    transparency: zumen_drawing::Inherit::Block,
                },
                content_color: zumen_drawing::Inherit::Block,
                style: None,
            })
        }
        // 点は、置き換えでも描き方（文書の点の表し方か既定義のマーカーか）を変えない（決定 0183）
        (Geometry::Point(dot), was @ (None | Some(Shape::Point(_)))) => {
            let look = match &dot.marker {
                None => PointLook::Document,
                Some(marker) => {
                    let namespace = MARKERS
                        .into_iter()
                        .find(|namespace| *namespace == marker.namespace)
                        .ok_or("geometry/marker/namespace")?;
                    PointLook::Marker {
                        key: MarkerKey {
                            namespace: namespace.into(),
                            code: marker.code.clone(),
                        },
                        scale: finite(marker.scale, "marker/scale")?,
                    }
                }
            };
            if let Some(Shape::Point(was)) = was
                && (was.look == PointLook::Document) != (look == PointLook::Document)
            {
                return Err("geometry/marker".to_string());
            }
            Shape::Point(zumen_drawing::Point {
                position: point(&dot.position, "position")?,
                rotation: finite(dot.rotation, "rotation")?,
                look,
                construction: dot.construction.unwrap_or(false),
            })
        }
        _ => return mismatch(),
    })
}

/// 引出線つきの注記の枝。線は 1 つ以上の頂点を持ち、折れ曲がりの向きは 0 でなく、長さは 0 以上とする
fn branches_of<P: Spot>(branches: &[CalloutBranch], origin: P) -> Result<Vec<Branch<P>>, String> {
    let point = |xy: &[f64], field: String| match *xy {
        [x, y] if x.is_finite() && y.is_finite() => Ok(origin.at([x, y])),
        _ => Err(format!("geometry/{field}")),
    };
    branches
        .iter()
        .enumerate()
        .map(|(at, branch)| {
            let lines = branch
                .lines
                .iter()
                .enumerate()
                .map(|(index, line)| {
                    if line.is_empty() {
                        return Err(format!("geometry/branches/{at}/lines/{index}"));
                    }
                    line.iter()
                        .enumerate()
                        .map(|(vertex, xy)| {
                            point(xy, format!("branches/{at}/lines/{index}/{vertex}"))
                        })
                        .collect()
                })
                .collect::<Result<Vec<_>, _>>()?;
            let end = match &branch.end {
                Some(xy) => Some(point(xy, format!("branches/{at}/end"))?),
                None => None,
            };
            let dogleg = match &branch.dogleg {
                Some(dogleg) => {
                    let direction = match *dogleg.direction.as_slice() {
                        [x, y] if x.is_finite() && y.is_finite() && (x != 0.0 || y != 0.0) => {
                            [x, y]
                        }
                        _ => return Err(format!("geometry/branches/{at}/dogleg/direction")),
                    };
                    if !(dogleg.length.is_finite() && dogleg.length >= 0.0) {
                        return Err(format!("geometry/branches/{at}/dogleg/length"));
                    }
                    Some(Dogleg {
                        direction,
                        length: origin.length_of(dogleg.length),
                    })
                }
                None => None,
            };
            Ok(Branch { lines, end, dogleg })
        })
        .collect()
}

/// 足す記号の属性。AutoCAD が挿入するときと同じく、定義の属性の定義のうち値が決まっていないものを、記号の
/// 置く点・尺度・回転で写して作り、`given` のタグの値で既定の値を替える。実寸の空間に、X と Y の尺度の大きさが
/// 同じで置く記号だけに作る。用紙では、定義の長さを mm に直す倍率を書き戻す側しか知らず、尺度の大きさが違えば
/// 文字の形を保って写せないため。必要な属性を作れないときは失敗する
pub(crate) fn attributes_of<P: Spot>(
    definition: Option<&zumen_drawing::SymbolDefinition>,
    symbol: &Symbol<P>,
    given: Option<&[SymbolAttribute]>,
) -> Result<Vec<Attribute<P>>, String> {
    let given = given.unwrap_or_default();
    let mut supplied = BTreeMap::new();
    for (index, attribute) in given.iter().enumerate() {
        if attribute.value.contains(['\n', '\r']) {
            return Err(format!("geometry/attributes/{index}/value"));
        }
        if supplied
            .insert(attribute.tag.to_ascii_lowercase(), attribute)
            .is_some()
        {
            return Err(format!("geometry/attributes/{index}/tag"));
        }
    }
    let Some(definition) = definition else {
        return Ok(Vec::new());
    };
    let defined: Vec<_> = definition
        .attributes
        .iter()
        .filter(|definition| !definition.constant)
        .map(|definition| &definition.attribute)
        .collect();
    let tags: BTreeSet<_> = defined
        .iter()
        .map(|item| item.tag.to_ascii_lowercase())
        .collect();
    for (index, attribute) in given.iter().enumerate() {
        if !tags.contains(&attribute.tag.to_ascii_lowercase()) {
            return Err(format!("geometry/attributes/{index}/tag"));
        }
    }
    let [sx, sy] = symbol.scale;
    let made = (!P::PAPER && sx.abs() == sy.abs())
        .then(|| {
            let [bx, by] = definition.base.map_or([0.0, 0.0], |base| [base.x, base.y]);
            let [px, py] = Point::xy(symbol.position);
            let radians = symbol.rotation.to_radians();
            let (sin, cos) = (libm::sin(radians), libm::cos(radians));
            let [a, b, d, e] = [cos * sx, -sin * sy, sin * sx, cos * sy];
            let affine = Affine {
                m: [a, b, px - (a * bx + b * by), d, e, py - (d * bx + e * by)],
            };
            defined
                .iter()
                .map(|defined| {
                    if defined.formatted.is_some() {
                        return None;
                    }
                    let Shape::Text(mut text) = transform(
                        &Shape::Text(lifted(&defined.text, symbol.position)?),
                        &affine,
                    )?
                    else {
                        return None;
                    };
                    if let Some(value) = supplied.get(&defined.tag.to_ascii_lowercase()) {
                        text.content = value.value.clone();
                    }
                    Some(Attribute {
                        tag: defined.tag.clone(),
                        text,
                        formatted: None,
                        hidden: defined.hidden,
                        layer: defined.layer,
                        style: defined.style,
                        source: defined.source.clone(),
                    })
                })
                .collect::<Option<Vec<_>>>()
        })
        .flatten();
    match made {
        Some(attributes) => Ok(attributes),
        None if defined.is_empty() && given.is_empty() => Ok(Vec::new()),
        None => Err("geometry/attributes".to_string()),
    }
}

/// 定義の空間の文字を、座標を変えずに `origin` の空間に移す
fn lifted<P: Spot>(text: &Text<ModelPoint>, origin: P) -> Option<Text<P>> {
    let at = |point: ModelPoint| origin.at([point.x, point.y]);
    let Length::Model(height) = text.height.value else {
        return None;
    };
    Some(Text {
        content: text.content.clone(),
        placement: match text.placement {
            Placement::Anchor {
                point,
                horizontal,
                vertical,
            } => Placement::Anchor {
                point: at(point),
                horizontal,
                vertical,
            },
            Placement::Between { first, second, fit } => Placement::Between {
                first: at(first),
                second: at(second),
                fit,
            },
        },
        height: zumen_drawing::Height {
            value: origin.length_of(height.value),
            meaning: text.height.meaning.clone(),
        },
        rotation: text.rotation,
        width_factor: text.width_factor,
        oblique: text.oblique,
        backward: text.backward,
        upside_down: text.upside_down,
        style: text.style.clone(),
    })
}

/// 向きの角度（度）
fn degrees(rotation: Rotation) -> f64 {
    match rotation {
        Rotation::Angle(angle) => angle,
        Rotation::Direction([x, y]) => libm::atan2(y, x).to_degrees(),
    }
}

/// 1 点に置く文字の水平の位置合わせ
fn text_horizontal_of(horizontal: TextHorizontal) -> Horizontal {
    match horizontal {
        TextHorizontal::Left => Horizontal::Left,
        TextHorizontal::Center => Horizontal::Center,
        TextHorizontal::Right => Horizontal::Right,
        TextHorizontal::Middle => Horizontal::Middle,
    }
}

/// 1 点に置く文字の垂直の位置合わせ
fn text_vertical_of(vertical: TextVertical) -> Vertical {
    match vertical {
        TextVertical::Baseline => Vertical::Baseline,
        TextVertical::Bottom => Vertical::Bottom,
        TextVertical::Middle => Vertical::Middle,
        TextVertical::Top => Vertical::Top,
    }
}

/// 枠の位置合わせの値。MTEXT の 9 つの位置のほかは `None`
fn attachment_of(horizontal: Horizontal, vertical: Vertical) -> Option<Attachment> {
    Some(match (vertical, horizontal) {
        (Vertical::Top, Horizontal::Left) => Attachment::TopLeft,
        (Vertical::Top, Horizontal::Center) => Attachment::TopCenter,
        (Vertical::Top, Horizontal::Right) => Attachment::TopRight,
        (Vertical::Middle, Horizontal::Left) => Attachment::MiddleLeft,
        (Vertical::Middle, Horizontal::Center) => Attachment::MiddleCenter,
        (Vertical::Middle, Horizontal::Right) => Attachment::MiddleRight,
        (Vertical::Bottom, Horizontal::Left) => Attachment::BottomLeft,
        (Vertical::Bottom, Horizontal::Center) => Attachment::BottomCenter,
        (Vertical::Bottom, Horizontal::Right) => Attachment::BottomRight,
        _ => return None,
    })
}

/// 位置合わせの値の、水平と垂直の位置合わせ
fn placement_of(attachment: Attachment) -> (Horizontal, Vertical) {
    match attachment {
        Attachment::TopLeft => (Horizontal::Left, Vertical::Top),
        Attachment::TopCenter => (Horizontal::Center, Vertical::Top),
        Attachment::TopRight => (Horizontal::Right, Vertical::Top),
        Attachment::MiddleLeft => (Horizontal::Left, Vertical::Middle),
        Attachment::MiddleCenter => (Horizontal::Center, Vertical::Middle),
        Attachment::MiddleRight => (Horizontal::Right, Vertical::Middle),
        Attachment::BottomLeft => (Horizontal::Left, Vertical::Bottom),
        Attachment::BottomCenter => (Horizontal::Center, Vertical::Bottom),
        Attachment::BottomRight => (Horizontal::Right, Vertical::Bottom),
    }
}

/// 形の空間か用紙を決める点
pub(crate) fn origin_of<P: Copy>(shape: &Shape<P>) -> Option<P> {
    match shape {
        Shape::Hatch(fill) => fill
            .loops
            .iter()
            .find_map(|boundary| match &boundary.boundary {
                zumen_drawing::Boundary::Polyline { vertices, .. } => {
                    vertices.first().map(|v| v.point)
                }
                zumen_drawing::Boundary::Edges(edges) => {
                    edges.first().and_then(|edge| match edge {
                        Edge::Arc { center, .. } => Some(*center),
                        _ => None,
                    })
                }
                _ => None,
            }),
        Shape::Line { start, .. } => Some(*start),
        Shape::Circle { center, .. }
        | Shape::Curve(Edge::Arc { center, .. } | Edge::Elliptic { center, .. }) => Some(*center),
        Shape::Polyline(line) => line.vertices.first().map(|v| v.point),
        Shape::Text(text) => match text.placement {
            Placement::Anchor { point, .. } => Some(point),
            Placement::Between { first, .. } => Some(first),
        },
        Shape::Formatted(text) => Some(text.point),
        Shape::Symbol(symbol) => Some(symbol.position),
        Shape::Curve(Edge::Spline(spline)) => {
            spline.control.first().or(spline.fit.first()).copied()
        }
        Shape::Leader(leader) => leader.path.first().copied(),
        Shape::Callout(callout) => callout.branches.iter().find_map(|branch| {
            branch
                .lines
                .iter()
                .find_map(|line| line.first())
                .or(branch.end.as_ref())
                .copied()
        }),
        Shape::Point(dot) => Some(dot.position),
        Shape::Table(table) => Some(table.position),
        Shape::Dimension(dimension) => match dimension.kind {
            Kind::Linear { first, .. }
            | Kind::Aligned { first, .. }
            | Kind::ArcLength { first, .. } => Some(first),
            Kind::Angular { vertex, .. } => Some(vertex),
            Kind::AngularLines { first, .. } => Some(first[0]),
            Kind::Radius { center, .. } => Some(center),
            Kind::Diameter { chord, .. } => Some(chord),
            Kind::Ordinate { origin, .. } => Some(origin),
            _ => None,
        },
        _ => None,
    }
}
