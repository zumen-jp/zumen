//! `zumen_drawing::diff` の L3 差分解析テスト（#944）。
#![allow(clippy::unwrap_used, clippy::panic)]

use std::borrow::Cow;

use zumen_base::{
    Budget, CancelToken, Cx, Diagnostics, Key, Kind, Limit, Limits, Ref, Stop, codes,
};
use zumen_drawing::diff::{
    DiffChange, DiffError, DiffMatchKind, DiffOptions, DiffStatus, diff, format_cursor,
    parse_cursor,
};
use zumen_drawing::{
    Axes, Color, ColorCode, ColorSystem, Dimension, DimensionKind, DimensionText, Drawing2D, Edge,
    Element, Height, HeightMeaning, Horizontal, Inherit, Label, Layer, LayerId, LayerStyle, Length,
    LineType, LineTypeId, LineWeight, ModelLength, ModelPoint, ModelSpace, PaperLength, PaperPoint,
    Placement, Point, PointLook, Polyline, Resource, Shape, Sheet, SheetId, SpaceId, Style, Symbol,
    SymbolKey, Text, Underlay, UnderlayFrame, UnderlayKind, Unit, Vertex, Vertical,
};

fn pt(x: f64, y: f64) -> ModelPoint {
    ModelPoint {
        space: SpaceId(0),
        x,
        y,
    }
}

fn paper_pt(x: f64, y: f64) -> PaperPoint {
    PaperPoint {
        sheet: SheetId(0),
        x,
        y,
    }
}

fn mlen(value: f64) -> Length {
    Length::Model(ModelLength {
        space: SpaceId(0),
        value,
    })
}

fn aci(value: u32) -> Color {
    Color {
        code: Some(ColorCode {
            system: ColorSystem::Aci,
            value,
        }),
        rgb: None,
    }
}

fn own_style(color: Color) -> Style {
    Style {
        color: Inherit::Own(color),
        line_type: Inherit::Layer,
        line_type_scale: 1.0,
        line_weight: Some(Inherit::Own(LineWeight::Default)),
        transparency: Inherit::Layer,
    }
}

fn layer(id: u32, name: &str, color: Option<Color>) -> Layer {
    Layer {
        id: LayerId(id),
        name: name.to_owned(),
        state: None,
        style: Some(LayerStyle {
            color,
            line_type: None,
            line_weight: Some(LineWeight::Default),
            transparency: None,
        }),
        follows_placement: false,
        description: None,
        source: Ref::default(),
    }
}

fn base_drawing(unit: Unit, axes: Axes, elements: Vec<Element<ModelPoint>>) -> Drawing2D {
    let mut drawing = Drawing2D::new();
    drawing.spaces = vec![ModelSpace {
        id: SpaceId(0),
        unit,
        axes,
        elements,
        order: Vec::new(),
    }];
    drawing.layers = vec![
        layer(0, "0", Some(aci(7))),
        layer(1, "WALL", Some(aci(1))),
        layer(2, "TEXT", Some(aci(3))),
    ];
    drawing.line_types = vec![LineType {
        id: LineTypeId(0),
        name: "Continuous".to_owned(),
        definition: None,
        source: Ref::default(),
    }];
    drawing
}

fn line_elem(
    source: Ref,
    layer_id: u32,
    color: Color,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> Element<ModelPoint> {
    Element {
        source,
        layer: LayerId(layer_id),
        style: own_style(color),
        shape: Shape::Line {
            start: pt(x1, y1),
            end: pt(x2, y2),
        },
    }
}

fn text_elem(
    source: Ref,
    layer_id: u32,
    color: Color,
    x: f64,
    y: f64,
    content: &str,
) -> Element<ModelPoint> {
    Element {
        source,
        layer: LayerId(layer_id),
        style: own_style(color),
        shape: Shape::Text(Text {
            content: content.to_owned(),
            height: Height {
                value: mlen(2.5),
                meaning: HeightMeaning::CapHeight,
            },
            placement: Placement::Anchor {
                point: pt(x, y),
                horizontal: Horizontal::Left,
                vertical: Vertical::Baseline,
            },
            rotation: 0.0,
            width_factor: 1.0,
            oblique: 0.0,
            backward: false,
            upside_down: false,
            style: "Standard".to_owned(),
        }),
    }
}

fn run_diff(
    before: &Drawing2D,
    after: &Drawing2D,
    options: &DiffOptions,
) -> (
    Result<zumen_drawing::diff::DiffResult, DiffError>,
    Diagnostics,
) {
    let mut budget = Budget::default();
    let mut diagnostics = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diagnostics, &cancel);
    let result = diff(before, after, options, &mut cx);
    (result, diagnostics)
}

#[test]
fn cursor_roundtrips_and_rejects_malformed_values() {
    assert_eq!(parse_cursor("v1:0"), Some(0));
    assert_eq!(parse_cursor("v1:42"), Some(42));
    assert_eq!(format_cursor(123), "v1:123");
    assert_eq!(parse_cursor(&format_cursor(999)), Some(999));
    for bad in [
        "",
        "0",
        "v2:0",
        "v1:",
        "v1:01",
        "v1:-1",
        "v1:abc",
        "v1:999999999999999999999",
    ] {
        assert_eq!(parse_cursor(bad), None, "{bad}");
    }
}

#[test]
fn stable_id_matching_classifies_all_change_kinds_and_compounds() {
    let h = |v: u64, rec: u64| Ref::at_record(rec).with_key(Key::Handle(v));
    let before = base_drawing(
        Unit::Millimeter,
        Axes::EastNorth,
        vec![
            // h10: 無変更（端点反転しても同一線分）
            line_elem(h(0x10, 1), 0, aci(7), 0.0, 0.0, 100.0, 0.0),
            // h11: 削除
            line_elem(h(0x11, 2), 0, aci(7), 0.0, 10.0, 50.0, 10.0),
            // h12: 大きく移動（安定 ID なら match_tolerance に関係なく一致）
            line_elem(h(0x12, 3), 0, aci(7), 0.0, 20.0, 50.0, 20.0),
            // h13: 文字変更
            text_elem(h(0x13, 4), 2, aci(3), 10.0, 30.0, "OLD"),
            // h14: レイヤ・色変更
            line_elem(h(0x14, 5), 0, aci(7), 0.0, 40.0, 50.0, 40.0),
            // h15: 複合変更（移動 + 文字変更 + 色変更）
            text_elem(h(0x15, 6), 2, aci(3), 10.0, 50.0, "A"),
        ],
    );
    let after = base_drawing(
        Unit::Millimeter,
        Axes::EastNorth,
        vec![
            line_elem(h(0x10, 10), 0, aci(7), 100.0, 0.0, 0.0, 0.0),
            line_elem(h(0x12, 11), 0, aci(7), 500.0, 20.0, 550.0, 20.0),
            text_elem(h(0x13, 12), 2, aci(3), 10.0, 30.0, "NEW"),
            line_elem(h(0x14, 13), 1, aci(2), 0.0, 40.0, 50.0, 40.0),
            text_elem(h(0x15, 14), 1, aci(1), 25.0, 50.0, "B"),
            // h16: 追加
            line_elem(h(0x16, 15), 1, aci(1), 0.0, 60.0, 80.0, 60.0),
        ],
    );

    let (res, diag) = run_diff(
        &before,
        &after,
        &DiffOptions {
            include_unchanged: true,
            ..DiffOptions::default()
        },
    );
    assert!(diag.is_empty(), "{diag:?}");
    let res = res.unwrap();
    assert_eq!(res.summary.before_elements, 6);
    assert_eq!(res.summary.after_elements, 6);
    assert_eq!(res.summary.unchanged, 1);
    assert_eq!(res.summary.removed, 1);
    assert_eq!(res.summary.added, 1);
    assert_eq!(res.summary.modified, 4);
    assert_eq!(res.summary.geometry_changed, 2);
    assert_eq!(res.summary.text_changed, 2);
    assert_eq!(res.summary.style_changed, 2);
    assert_eq!(res.summary.matched_by_id, 5);
    assert_eq!(res.summary.matched_inferred, 0);

    assert_eq!(res.items.len(), 7);
    assert_eq!(res.items[0].status, DiffStatus::Unchanged);
    assert_eq!(res.items[0].match_kind, Some(DiffMatchKind::Id));
    assert_eq!(res.items[1].status, DiffStatus::Removed);
    assert_eq!(res.items[1].match_kind, None);
    assert_eq!(res.items[1].before.as_ref().unwrap().id, "space/0/h11");
    assert_eq!(res.items[2].changes, vec![DiffChange::GeometryChanged]);
    assert_eq!(res.items[2].displacement, Some(500.0));
    assert_eq!(res.items[3].changes, vec![DiffChange::TextChanged]);
    assert_eq!(res.items[4].changes, vec![DiffChange::StyleChanged]);
    assert_eq!(
        res.items[5].changes,
        vec![
            DiffChange::GeometryChanged,
            DiffChange::TextChanged,
            DiffChange::StyleChanged,
        ]
    );
    assert_eq!(res.items[6].status, DiffStatus::Added);
    assert_eq!(res.items[6].after.as_ref().unwrap().id, "space/0/h16");
}

#[test]
fn keyless_inferred_matching_tracks_moves_text_style_and_distinguishes_from_id() {
    let r = |n: u64| Ref::at_record(n);
    let before = base_drawing(
        Unit::Millimeter,
        Axes::EastNorth,
        vec![
            // r0: 削除（以降のレコード番号がずれる）
            line_elem(r(0), 0, aci(7), 0.0, 200.0, 50.0, 200.0),
            // r1: 無変更
            line_elem(r(1), 0, aci(7), 0.0, 0.0, 100.0, 0.0),
            // r2: 5 mm 移動
            line_elem(r(2), 0, aci(7), 0.0, 30.0, 100.0, 30.0),
            // r3: 文字変更
            text_elem(r(3), 2, aci(3), 10.0, 60.0, "DOOR-1"),
            // r4: 色・レイヤ変更
            line_elem(r(4), 0, aci(7), 0.0, 90.0, 80.0, 90.0),
        ],
    );
    let after = base_drawing(
        Unit::Millimeter,
        Axes::EastNorth,
        vec![
            line_elem(r(0), 0, aci(7), 0.0, 0.0, 100.0, 0.0),
            line_elem(r(1), 0, aci(7), 0.0, 35.0, 100.0, 35.0),
            text_elem(r(2), 2, aci(3), 10.0, 60.0, "DOOR-2"),
            line_elem(r(3), 1, aci(1), 0.0, 90.0, 80.0, 90.0),
            // r4: 追加
            line_elem(r(4), 1, aci(2), 0.0, 300.0, 40.0, 300.0),
        ],
    );

    let (res, diag) = run_diff(
        &before,
        &after,
        &DiffOptions {
            match_tolerance: Some(10.0),
            ..DiffOptions::default()
        },
    );
    assert!(diag.is_empty(), "{diag:?}");
    let res = res.unwrap();
    assert_eq!(res.summary.matched_by_id, 0);
    assert_eq!(res.summary.matched_inferred, 4);
    assert_eq!(res.summary.unchanged, 1);
    assert_eq!(res.summary.removed, 1);
    assert_eq!(res.summary.added, 1);
    assert_eq!(res.summary.modified, 3);
    assert_eq!(res.summary.geometry_changed, 1);
    assert_eq!(res.summary.text_changed, 1);
    assert_eq!(res.summary.style_changed, 1);
    // 既定で unchanged は返らない
    assert_eq!(res.items.len(), 5);
    assert!(res.items.iter().all(|i| i.status != DiffStatus::Unchanged));
    let moved = res
        .items
        .iter()
        .find(|i| i.changes == vec![DiffChange::GeometryChanged])
        .unwrap();
    assert_eq!(moved.match_kind, Some(DiffMatchKind::Inferred));
    assert_eq!(moved.displacement, Some(5.0));
}

#[test]
fn reports_unit_and_axes_mismatch_as_error_diagnostics() {
    let mm = base_drawing(
        Unit::Millimeter,
        Axes::EastNorth,
        vec![line_elem(Ref::at_record(0), 0, aci(7), 0.0, 0.0, 10.0, 0.0)],
    );
    let meter = base_drawing(
        Unit::Meter,
        Axes::EastNorth,
        vec![line_elem(Ref::at_record(0), 0, aci(7), 0.0, 0.0, 10.0, 0.0)],
    );
    let unknown = base_drawing(
        Unit::Unknown,
        Axes::EastNorth,
        vec![line_elem(Ref::at_record(0), 0, aci(7), 0.0, 0.0, 10.0, 0.0)],
    );
    let north_east = base_drawing(
        Unit::Millimeter,
        Axes::NorthEast,
        vec![line_elem(Ref::at_record(0), 0, aci(7), 0.0, 0.0, 10.0, 0.0)],
    );

    let (res, diag) = run_diff(&mm, &meter, &DiffOptions::default());
    assert!(matches!(res, Err(DiffError::UnitMismatch { .. })));
    assert_eq!(
        diag.iter().next().unwrap().code(),
        codes::DRAWING_DIFF_UNIT_MIXED
    );

    let (res, diag) = run_diff(&mm, &unknown, &DiffOptions::default());
    assert!(matches!(res, Err(DiffError::UnitMismatch { .. })));
    assert_eq!(
        diag.iter().next().unwrap().code(),
        codes::DRAWING_DIFF_UNIT_MIXED
    );

    // Unknown 同士は比較できる
    let (res, diag) = run_diff(&unknown, &unknown, &DiffOptions::default());
    assert!(res.is_ok());
    assert!(diag.is_empty());

    let (res, diag) = run_diff(&mm, &north_east, &DiffOptions::default());
    assert!(matches!(res, Err(DiffError::AxesMismatch { .. })));
    assert_eq!(
        diag.iter().next().unwrap().code(),
        codes::DRAWING_DIFF_AXES_MIXED
    );
}

#[test]
fn reports_ambiguous_tolerance_exceeded_and_unsupported_diagnostics() {
    // 1) 曖昧な複数候補（上下に等距離 ±2 mm）
    let before = base_drawing(
        Unit::Millimeter,
        Axes::EastNorth,
        vec![line_elem(
            Ref::at_record(1),
            0,
            aci(7),
            0.0,
            0.0,
            100.0,
            0.0,
        )],
    );
    let after = base_drawing(
        Unit::Millimeter,
        Axes::EastNorth,
        vec![
            line_elem(Ref::at_record(2), 0, aci(7), 0.0, 2.0, 100.0, 2.0),
            line_elem(Ref::at_record(3), 0, aci(7), 0.0, -2.0, 100.0, -2.0),
        ],
    );
    let (res, diag) = run_diff(
        &before,
        &after,
        &DiffOptions {
            match_tolerance: Some(5.0),
            ..DiffOptions::default()
        },
    );
    let res = res.unwrap();
    assert_eq!(res.summary.matched_inferred, 0);
    assert_eq!(res.summary.removed, 1);
    assert_eq!(res.summary.added, 2);
    assert!(diag.iter().any(|d| {
        d.code() == codes::DRAWING_DIFF_MATCH_FAILED
            && d.param("reason") == Some(&zumen_base::Value::Key("ambiguous"))
    }));

    // 2) 許容差超過（25 mm 移動、match_tolerance = 10 mm）
    let after_far = base_drawing(
        Unit::Millimeter,
        Axes::EastNorth,
        vec![line_elem(
            Ref::at_record(2),
            0,
            aci(7),
            0.0,
            25.0,
            100.0,
            25.0,
        )],
    );
    let (res, diag) = run_diff(
        &before,
        &after_far,
        &DiffOptions {
            match_tolerance: Some(10.0),
            ..DiffOptions::default()
        },
    );
    let res = res.unwrap();
    assert_eq!(res.summary.matched_inferred, 0);
    assert_eq!(res.summary.removed, 1);
    assert_eq!(res.summary.added, 1);
    assert!(diag.iter().any(|d| {
        d.code() == codes::DRAWING_DIFF_MATCH_FAILED
            && d.param("reason") == Some(&zumen_base::Value::Key("tolerance_exceeded"))
    }));

    // 3) 未対応要素（非有限座標、用紙長さ半径、外部アンダーレイ、空折れ線）
    let bad_before = base_drawing(
        Unit::Millimeter,
        Axes::EastNorth,
        vec![
            line_elem(Ref::at_record(10), 0, aci(7), f64::NAN, 0.0, 10.0, 0.0),
            Element {
                source: Ref::at_record(11),
                layer: LayerId(0),
                style: own_style(aci(7)),
                shape: Shape::Circle {
                    center: pt(0.0, 0.0),
                    radius: Length::Paper(PaperLength(5.0)),
                },
            },
            Element {
                source: Ref::at_record(12),
                layer: LayerId(0),
                style: own_style(aci(7)),
                shape: Shape::Underlay(Underlay {
                    kind: UnderlayKind::Image,
                    resource: Resource {
                        path: "bg.png".to_owned(),
                        definition: Ref::default(),
                    },
                    page: None,
                    frame: UnderlayFrame::Corners {
                        origin: pt(0.0, 0.0),
                        right: pt(10.0, 0.0),
                        top: pt(0.0, 10.0),
                    },
                    clip: None,
                    visible: true,
                }),
            },
            Element {
                source: Ref::at_record(13),
                layer: LayerId(0),
                style: own_style(aci(7)),
                shape: Shape::Polyline(Polyline {
                    vertices: Vec::new(),
                    closed: false,
                    width: None,
                    vertex_widths: Vec::new(),
                    line_type_generation: false,
                }),
            },
        ],
    );
    let simple_after = base_drawing(
        Unit::Millimeter,
        Axes::EastNorth,
        vec![line_elem(
            Ref::at_record(20),
            0,
            aci(7),
            0.0,
            0.0,
            10.0,
            0.0,
        )],
    );
    let (res, diag) = run_diff(&bad_before, &simple_after, &DiffOptions::default());
    assert!(res.is_ok());
    let reasons: Vec<_> = diag
        .iter()
        .filter(|d| d.code() == codes::DRAWING_DIFF_ELEMENT_UNSUPPORTED)
        .filter_map(|d| d.param("reason").cloned())
        .collect();
    for expected in [
        "non_finite",
        "length_space",
        "unsupported_shape",
        "empty_geometry",
    ] {
        assert!(
            reasons.contains(&zumen_base::Value::Key(expected)),
            "missing {expected} in {reasons:?}"
        );
    }
}

#[test]
fn supports_cross_space_model_to_sheet_diff_and_pagination() {
    let model = base_drawing(
        Unit::Millimeter,
        Axes::EastNorth,
        vec![
            line_elem(Ref::at_record(1), 0, aci(7), 0.0, 0.0, 100.0, 0.0),
            line_elem(Ref::at_record(2), 0, aci(7), 0.0, 10.0, 100.0, 10.0),
            line_elem(Ref::at_record(3), 0, aci(7), 0.0, 20.0, 100.0, 20.0),
        ],
    );
    let sheet_doc = {
        let mut drawing_out = Drawing2D::new();
        drawing_out.sheets = vec![Sheet {
            id: SheetId(0),
            name: Some("S".to_owned()),
            size: Some([PaperLength(420.0), PaperLength(297.0)]),
            elements: vec![
                Element {
                    source: Ref::at_record(10),
                    layer: LayerId(0),
                    style: own_style(aci(7)),
                    shape: Shape::Line {
                        start: paper_pt(0.0, 0.0),
                        end: paper_pt(100.0, 0.0),
                    },
                },
                Element {
                    source: Ref::at_record(11),
                    layer: LayerId(0),
                    style: own_style(aci(1)),
                    shape: Shape::Line {
                        start: paper_pt(0.0, 10.0),
                        end: paper_pt(100.0, 10.0),
                    },
                },
                Element {
                    source: Ref::at_record(12),
                    layer: LayerId(0),
                    style: own_style(aci(7)),
                    shape: Shape::Line {
                        start: paper_pt(0.0, 50.0),
                        end: paper_pt(100.0, 50.0),
                    },
                },
            ],
            views: Vec::new(),
            order: Vec::new(),
            source: Ref::default(),
        }];
        drawing_out.layers = vec![layer(0, "0", Some(aci(7)))];
        drawing_out
    };

    let mut page1_opts = DiffOptions {
        before_place: Some("space/0".to_owned()),
        after_place: Some("sheet/0".to_owned()),
        include_unchanged: true,
        offset: 0,
        limit: 2,
        ..DiffOptions::default()
    };
    let (p1, d1) = run_diff(&model, &sheet_doc, &page1_opts);
    assert!(
        d1.iter()
            .all(|d| d.code() != codes::DRAWING_DIFF_UNIT_MIXED)
    );
    let p1 = p1.unwrap();
    assert_eq!(p1.total, 4);
    assert_eq!(p1.items.len(), 2);
    assert_eq!(p1.next_offset, Some(2));
    assert_eq!(p1.summary.unchanged, 1);
    assert_eq!(p1.summary.modified, 1);
    assert_eq!(p1.summary.removed, 1);
    assert_eq!(p1.summary.added, 1);

    page1_opts.offset = p1.next_offset.unwrap();
    let (p2, _) = run_diff(&model, &sheet_doc, &page1_opts);
    let p2 = p2.unwrap();
    assert_eq!(p2.items.len(), 2);
    assert_eq!(p2.next_offset, None);
}

#[test]
fn covers_arc_polyline_symbol_dimension_and_point_comparisons() {
    let h = |v: u64| Ref::at_record(v).with_key(Key::Handle(v));
    let mk = |angle_end: f64, dim_label: Label, sym_x: f64, pt_rot: f64| {
        base_drawing(
            Unit::Millimeter,
            Axes::EastNorth,
            vec![
                Element {
                    source: h(0x20),
                    layer: LayerId(0),
                    style: own_style(aci(7)),
                    shape: Shape::Curve(Edge::Arc {
                        center: pt(0.0, 0.0),
                        radius: mlen(10.0),
                        start: 0.0,
                        end: angle_end,
                        counterclockwise: true,
                    }),
                },
                Element {
                    source: h(0x21),
                    layer: LayerId(0),
                    style: own_style(aci(7)),
                    shape: Shape::Polyline(Polyline {
                        vertices: vec![
                            Vertex {
                                point: pt(0.0, 0.0),
                                bulge: 0.0,
                            },
                            Vertex {
                                point: pt(10.0, 0.0),
                                bulge: 0.0,
                            },
                        ],
                        closed: false,
                        width: None,
                        vertex_widths: Vec::new(),
                        line_type_generation: false,
                    }),
                },
                Element {
                    source: h(0x22),
                    layer: LayerId(0),
                    style: own_style(aci(7)),
                    shape: Shape::Dimension(Dimension {
                        kind: DimensionKind::Linear {
                            first: pt(0.0, 0.0),
                            second: pt(100.0, 0.0),
                            line: pt(50.0, 10.0),
                            rotation: 0.0,
                            oblique: 0.0,
                        },
                        measurement: Some(zumen_drawing::Measured {
                            value: 100.0,
                            key: Cow::Borrowed("dxf.42"),
                        }),
                        label: dim_label,
                        text: DimensionText {
                            position: Some(pt(50.0, 12.0)),
                            moved: false,
                            rotation: None,
                            attachment: None,
                        },
                        style: "Standard".to_owned(),
                        block: Some("*D1".to_owned()),
                    }),
                },
                Element {
                    source: h(0x23),
                    layer: LayerId(0),
                    style: own_style(aci(7)),
                    shape: Shape::Symbol(Symbol {
                        key: SymbolKey {
                            namespace: Cow::Borrowed("dxf.block"),
                            name: "DOOR".to_owned(),
                        },
                        position: pt(sym_x, 0.0),
                        scale: [1.0, 1.0],
                        rotation: 0.0,
                        grid: None,
                        attributes: Vec::new(),
                        clip: None,
                    }),
                },
                Element {
                    source: h(0x24),
                    layer: LayerId(0),
                    style: own_style(aci(7)),
                    shape: Shape::Point(Point {
                        position: pt(5.0, 5.0),
                        rotation: pt_rot,
                        look: PointLook::Document,
                        construction: false,
                    }),
                },
            ],
        )
    };
    let before = mk(90.0, Label::Measurement, 0.0, 0.0);
    let after = mk(
        120.0,
        Label::Override {
            content: "100mm".to_owned(),
            spans: Vec::new(),
        },
        3.0,
        45.0,
    );
    let (res, diag) = run_diff(&before, &after, &DiffOptions::default());
    assert!(diag.is_empty(), "{diag:?}");
    let res = res.unwrap();
    assert_eq!(res.summary.unchanged, 1); // polyline
    assert_eq!(res.summary.modified, 4);
    assert_eq!(res.summary.geometry_changed, 3); // arc, symbol, point
    assert_eq!(res.summary.text_changed, 1); // dimension label
}

#[test]
fn enforces_budgets_and_cancellation() {
    let before = base_drawing(
        Unit::Millimeter,
        Axes::EastNorth,
        (0..20)
            .map(|i| {
                line_elem(
                    Ref::at_record(i),
                    0,
                    aci(7),
                    0.0,
                    i as f64 * 10.0,
                    50.0,
                    i as f64 * 10.0,
                )
            })
            .collect(),
    );
    let after = before.clone();

    for (kind, limit) in [
        (Kind::Work, 5),
        (Kind::DecodedBytes, 1024),
        (Kind::Elements, 10),
    ] {
        let mut limits = Limits::default();
        limits.set(kind, Limit::Finite(limit));
        let mut budget = Budget::new(limits);
        let mut diagnostics = Diagnostics::new();
        let cancel = CancelToken::new();
        let mut cx = Cx::new(&mut budget, &mut diagnostics, &cancel);
        let err = diff(&before, &after, &DiffOptions::default(), &mut cx).unwrap_err();
        assert!(
            matches!(err, DiffError::Stopped(Stop::Exceeded(e)) if e.kind == kind),
            "{kind:?}: {err:?}"
        );
    }

    let mut budget = Budget::default();
    let mut diagnostics = Diagnostics::new();
    let cancel = CancelToken::new();
    cancel.cancel();
    let mut cx = Cx::new(&mut budget, &mut diagnostics, &cancel);
    let err = diff(&before, &after, &DiffOptions::default(), &mut cx).unwrap_err();
    assert!(matches!(err, DiffError::Stopped(Stop::Cancelled)));
}
