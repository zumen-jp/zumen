//! `entities` の `fields: ["geometry"]` で Drawing2D の全 14 図形種と拡張バリアントを返す合成入力。
#![cfg_attr(test, allow(dead_code))]

use zumen_base::{Key, Ref};
use zumen_drawing::*;

/// Drawing2D の全 14 種類の要素と、表せない 1 要素（用紙長の半径を持つモデル円）を含む合成図面。
pub fn fixture() -> (binary::Source, Drawing2D) {
    let mp = |x, y| ModelPoint {
        space: SpaceId(0),
        x,
        y,
    };
    let ml = |v| {
        Length::Model(ModelLength {
            space: SpaceId(0),
            value: v,
        })
    };
    let pp = |x, y| PaperPoint {
        sheet: SheetId(0),
        x,
        y,
    };

    let shapes: Vec<Shape<ModelPoint>> = vec![
        // 1. Line
        Shape::Line {
            start: mp(0.0, 0.0),
            end: mp(5.0, 0.0),
        },
        // 2. Circle
        Shape::Circle {
            center: mp(1.0, 2.0),
            radius: ml(3.0),
        },
        // 3a. Curve(Edge::Line)
        Shape::Curve(Edge::Line {
            start: mp(0.0, 1.0),
            end: mp(2.0, 3.0),
        }),
        // 3b. Curve(Edge::Arc)
        Shape::Curve(Edge::Arc {
            center: mp(0.0, 0.0),
            radius: ml(2.0),
            start: 0.0,
            end: 90.0,
            counterclockwise: true,
        }),
        // 3c. Curve(Edge::Elliptic)
        Shape::Curve(Edge::Elliptic {
            center: mp(0.0, 0.0),
            major: mp(4.0, 0.0),
            ratio: 0.5,
            start: 0.0,
            end: 180.0,
            counterclockwise: true,
        }),
        // 3d. Curve(Edge::Spline) — 制御点とフィット点・接線を両方持つハイブリッド
        Shape::Curve(Edge::Spline(Spline {
            degree: 3,
            knots: vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            control: vec![mp(0.0, 0.0), mp(1.0, 2.0), mp(3.0, 2.0), mp(4.0, 0.0)],
            weights: vec![1.0, 1.0, 1.0, 1.0],
            fit: vec![mp(0.0, 0.0), mp(2.0, 1.5), mp(4.0, 0.0)],
            start_tangent: Some([1.0, 0.0]),
            end_tangent: Some([1.0, 0.0]),
            closed: false,
            periodic: false,
            fit_tolerance: None,
            knot_parameterization: None,
        })),
        // 3e. Curve(Edge::Clothoid)
        Shape::Curve(Edge::Clothoid {
            origin: mp(10.0, 20.0),
            parameter: ml(50.0),
            angle: 15.0,
            counterclockwise: true,
            start: ml(-10.0),
            end: ml(25.0),
        }),
        // 4. Polyline — 一定幅と頂点ごとの幅
        Shape::Polyline(Polyline {
            vertices: vec![
                Vertex {
                    point: mp(0.0, 0.0),
                    bulge: 0.0,
                },
                Vertex {
                    point: mp(5.0, 0.0),
                    bulge: 0.5,
                },
            ],
            closed: false,
            width: Some(ml(0.4)),
            vertex_widths: vec![[ml(0.2), ml(0.6)], [ml(0.6), ml(0.2)]],
            line_type_generation: false,
        }),
        // 5. Text
        Shape::Text(Text {
            content: "Hello".into(),
            height: Height {
                value: ml(2.5),
                meaning: HeightMeaning::Frame,
            },
            placement: Placement::Anchor {
                point: mp(1.0, 1.0),
                horizontal: Horizontal::Left,
                vertical: Vertical::Baseline,
            },
            rotation: 0.0,
            width_factor: 1.0,
            oblique: 0.0,
            backward: false,
            upside_down: false,
            style: "Standard".into(),
        }),
        // 6. FormattedText（非標準の attachment でも返る）
        Shape::Formatted(FormattedText {
            content: "MText".into(),
            spans: Vec::new(),
            height: Height {
                value: ml(2.5),
                meaning: HeightMeaning::Frame,
            },
            point: mp(2.0, 2.0),
            horizontal: Horizontal::Middle,
            vertical: Vertical::Baseline,
            rotation: Rotation::Angle(0.0),
            width: None,
            frame_height: None,
            flow: Flow::LeftToRight,
            line_spacing: LineSpacing {
                factor: 1.0,
                exact: false,
            },
            background: None,
            style: "Standard".into(),
        }),
        // 7. Dimension
        Shape::Dimension(Dimension {
            kind: DimensionKind::Linear {
                first: mp(0.0, 0.0),
                second: mp(10.0, 0.0),
                line: mp(0.0, 2.0),
                rotation: 0.0,
                oblique: 0.0,
            },
            measurement: None,
            label: Label::Measurement,
            text: DimensionText {
                position: None,
                moved: false,
                rotation: None,
                attachment: None,
            },
            style: "Standard".into(),
            block: None,
        }),
        // 8. Leader
        Shape::Leader(Leader {
            path: vec![mp(0.0, 0.0), mp(3.0, 4.0)],
            spline: false,
            arrow: Some(true),
            annotation: None,
            style: "Standard".into(),
        }),
        // 9. Callout（枝が空でも返る）
        Shape::Callout(Callout {
            branches: Vec::new(),
            content: CalloutContent::None,
            path: PathKind::Straight,
            arrowhead: Arrowhead::Default,
            arrow_size: ml(2.0),
            landing: false,
            scale: 1.0,
            line_style: Style::BLOCK,
            content_color: Inherit::Block,
            style: None,
        }),
        // 10. Table（カスタム名前空間の記号セルを含む）
        Shape::Table(Table {
            position: mp(0.0, 0.0),
            direction: [1.0, 0.0],
            row_heights: vec![ml(5.0)],
            column_widths: vec![ml(10.0)],
            cells: vec![Cell {
                content: CellContent::Symbol(SymbolKey {
                    namespace: "custom.ns".into(),
                    name: "ICON".into(),
                }),
                span: [1, 1],
                covered: false,
                value: None,
                rotation: 0.0,
                format: CellFormat::default(),
            }],
            style: None,
            formats: None,
            drawn: None,
        }),
        // 11a. Underlay (Image, Pixels, Clip)
        Shape::Underlay(Underlay {
            kind: UnderlayKind::Image,
            resource: Resource {
                path: "photo.png".into(),
                definition: Ref::at_record(50),
            },
            page: None,
            frame: UnderlayFrame::Pixels {
                size: [640.0, 480.0],
                origin: mp(0.0, 0.0),
                right: mp(64.0, 0.0),
                top: mp(0.0, 48.0),
            },
            clip: Some(Clip {
                vertices: vec![[0.0, 0.0], [640.0, 480.0]],
                inverted: false,
            }),
            visible: true,
        }),
        // 11b. Underlay (Pdf, Corners, Page)
        Shape::Underlay(Underlay {
            kind: UnderlayKind::Pdf,
            resource: Resource {
                path: "sheet.pdf".into(),
                definition: Ref::default(),
            },
            page: Some("1".into()),
            frame: UnderlayFrame::Corners {
                origin: mp(0.0, 0.0),
                right: mp(100.0, 0.0),
                top: mp(0.0, 70.0),
            },
            clip: None,
            visible: true,
        }),
        // 11c. Underlay (Dgn, Scaled, Inverted clip)
        Shape::Underlay(Underlay {
            kind: UnderlayKind::Dgn,
            resource: Resource {
                path: "ref.dgn".into(),
                definition: Ref::default(),
            },
            page: Some("Default".into()),
            frame: UnderlayFrame::Scaled {
                origin: mp(5.0, 5.0),
                scale: [ml(2.0), ml(2.0)],
                rotation: 30.0,
            },
            clip: Some(Clip {
                vertices: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]],
                inverted: true,
            }),
            visible: false,
        }),
        // 12. Symbol（カスタム名前空間）
        Shape::Symbol(Symbol {
            key: SymbolKey {
                namespace: "custom.sym".into(),
                name: "PART".into(),
            },
            position: mp(3.0, 4.0),
            scale: [1.0, 1.0],
            rotation: 45.0,
            grid: None,
            attributes: Vec::new(),
            clip: None,
        }),
        // 13a. Hatch — 連動 + 辺の並び + グラデーション + 出所
        Shape::Hatch(Hatch {
            loops: vec![HatchLoop {
                boundary: Boundary::Edges(vec![
                    Edge::Line {
                        start: mp(0.0, 0.0),
                        end: mp(10.0, 0.0),
                    },
                    Edge::Arc {
                        center: mp(10.0, 5.0),
                        radius: ml(5.0),
                        start: 270.0,
                        end: 90.0,
                        counterclockwise: false,
                    },
                    Edge::Elliptic {
                        center: mp(5.0, 10.0),
                        major: mp(10.0, 10.0),
                        ratio: 0.5,
                        start: 0.0,
                        end: 180.0,
                        counterclockwise: false,
                    },
                    Edge::Spline(Spline {
                        degree: 2,
                        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                        control: vec![mp(0.0, 10.0), mp(-2.0, 5.0), mp(0.0, 0.0)],
                        weights: Vec::new(),
                        fit: Vec::new(),
                        start_tangent: None,
                        end_tangent: None,
                        closed: false,
                        periodic: false,
                        fit_tolerance: None,
                        knot_parameterization: None,
                    }),
                    Edge::Clothoid {
                        origin: mp(0.0, 0.0),
                        parameter: ml(10.0),
                        angle: 0.0,
                        counterclockwise: false,
                        start: ml(0.0),
                        end: ml(2.0),
                    },
                ]),
                external: true,
                outermost: true,
                derived: true,
                text_box: false,
                sources: vec![Ref::at_record(1).with_key(Key::Handle(0x1))],
            }],
            islands: Islands::Outer,
            fill: Fill::Gradient(Gradient {
                name: "LINEAR".into(),
                angle: 45.0,
                shift: 0.25,
                colors: vec![[255, 0, 0], [0, 0, 255]],
                tint: None,
            }),
            associative: true,
            seeds: vec![mp(5.0, 5.0)],
        }),
        // 14. Point
        Shape::Point(Point {
            position: mp(7.0, 8.0),
            rotation: 0.0,
            look: PointLook::Document,
            construction: false,
        }),
        // 15. 表せない要素（モデル空間の円に用紙長の半径 -> geometry 省略 + 警告）
        Shape::Circle {
            center: mp(0.0, 0.0),
            radius: Length::Paper(PaperLength(1.0)),
        },
    ];

    let elements: Vec<_> = shapes
        .into_iter()
        .enumerate()
        .map(|(i, shape)| Element {
            source: Ref::at_record(i as u64 + 1).with_key(Key::Handle(i as u64 + 1)),
            layer: LayerId(0),
            style: Style::BLOCK,
            shape,
        })
        .collect();

    let paper_hatch = Element {
        source: Ref::at_record(99).with_key(Key::Handle(0x99)),
        layer: LayerId(0),
        style: Style::BLOCK,
        shape: Shape::Hatch(Hatch {
            loops: vec![HatchLoop {
                boundary: Boundary::Polyline {
                    vertices: vec![
                        Vertex {
                            point: pp(0.0, 0.0),
                            bulge: 0.0,
                        },
                        Vertex {
                            point: pp(10.0, 0.0),
                            bulge: 0.0,
                        },
                        Vertex {
                            point: pp(10.0, 10.0),
                            bulge: 0.0,
                        },
                    ],
                    closed: true,
                },
                external: true,
                outermost: true,
                derived: false,
                text_box: true,
                sources: Vec::new(),
            }],
            islands: Islands::Nested,
            fill: Fill::Pattern(Pattern {
                name: "ANSI31".into(),
                origin: PatternOrigin::Predefined,
                angle: 0.0,
                scale: 1.0,
                double: false,
                lines: vec![PatternLine {
                    angle: 45.0,
                    base: [0.0, 0.0],
                    offset: [0.0, 3.175],
                    dashes: Vec::new(),
                }],
            }),
            associative: false,
            seeds: Vec::new(),
        }),
    };

    let drawing = {
        let mut drawing_out = Drawing2D::new();
        drawing_out.spaces = vec![ModelSpace {
            id: SpaceId(0),
            unit: Unit::Millimeter,
            axes: Axes::EastNorth,
            order: (0..elements.len()).collect(),
            elements,
        }];
        drawing_out.sheets = vec![Sheet {
            id: SheetId(0),
            name: Some("P1".into()),
            size: Some([PaperLength(297.0), PaperLength(210.0)]),
            elements: vec![paper_hatch],
            views: Vec::new(),
            order: vec![SheetItem::Element(0)],
            source: Ref::at_record(200).with_key(Key::Handle(0xC8)),
        }];
        drawing_out
    };

    (
        binary::Source {
            format: "test-entity-geometry-all".into(),
            family: "drawing".into(),
            hash: Hash([0x62; 16]),
        },
        drawing,
    )
}

#[cfg(not(test))]
fn main() -> Result<(), String> {
    use zumen_base::{Budget, CancelToken, Cx, Diagnostics};
    let (source, drawing) = fixture();
    let bytes = binary::write(
        &source,
        &drawing,
        &mut Cx::new(
            &mut Budget::default(),
            &mut Diagnostics::new(),
            &CancelToken::new(),
        ),
    )
    .map_err(|e| format!("{e:?}"))?;
    let hex = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let result = include_str!("entity_geometry_all_case.json").replace("$HEX", &hex);
    let output = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../bindings/conformance/cases/entity_geometry_all.json");
    if std::env::args().nth(1).as_deref() == Some("--check") {
        if std::fs::read_to_string(output)
            .map_err(|e| e.to_string())?
            .replace("\r\n", "\n")
            != result.replace("\r\n", "\n")
        {
            return Err("全図形種 geometry の適合入力が古い".into());
        }
    } else {
        std::fs::write(output, result).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
fn main() {}
