//! `entities` の `view` 指定と、`fields: ["geometry"]` の全 Drawing2D 図形種返却の契約テスト（#943）。
#![cfg(feature = "drawing")]
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use zumen_abi1::{Session, Status};
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Key, Ref};
use zumen_drawing::*;
use zumen_json::Value;

fn open_drawing(drawing: &Drawing2D) -> Session {
    let source = binary::Source {
        format: "test-view-geometry".into(),
        family: "test".into(),
        hash: Hash([0x43; 16]),
    };
    let bytes = binary::write(
        &source,
        drawing,
        &mut Cx::new(
            &mut Budget::default(),
            &mut Diagnostics::new(),
            &CancelToken::new(),
        ),
    )
    .unwrap();
    let mut session = Session::new(b"").unwrap();
    session.push(b"a", &bytes).unwrap();
    let opened = session.call(br#"{"v":1,"op":"open","input":"a"}"#, &CancelToken::new());
    assert_eq!(opened.status, Status::Ok);
    session
}

fn call(session: &mut Session, request: &str) -> (Status, Value) {
    let reply = session.call(request.as_bytes(), &CancelToken::new());
    (reply.status, zumen_json::parse(&reply.response).unwrap())
}

fn as_str(v: &Value) -> Option<&str> {
    match v {
        Value::String(s) => Some(s),
        _ => None,
    }
}

fn as_u64(v: &Value) -> Option<u64> {
    match v {
        Value::Number(n) => n.to_safe_integer().and_then(|i| u64::try_from(i).ok()),
        _ => None,
    }
}

fn as_array(v: &Value) -> Option<&[Value]> {
    match v {
        Value::Array(a) => Some(a),
        _ => None,
    }
}

fn ids(value: &Value) -> Vec<&str> {
    let Some(Value::Array(items)) = value.pointer("/result/items") else {
        panic!("items: {value:?}");
    };
    items
        .iter()
        .map(|item| item.pointer("/id").and_then(as_str).unwrap())
        .collect()
}

fn layer(id: u32, name: &str, state: Option<LayerState>) -> Layer {
    Layer {
        id: LayerId(id),
        name: name.into(),
        state,
        style: None,
        follows_placement: false,
        description: None,
        source: Ref::at_record(u64::from(id)).with_key(Key::Handle(0x100 + u64::from(id))),
    }
}

fn line_el(
    record: u64,
    handle: u64,
    layer_id: u32,
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
) -> Element<ModelPoint> {
    let p = |x, y| ModelPoint {
        space: SpaceId(0),
        x,
        y,
    };
    Element {
        source: Ref::at_record(record).with_key(Key::Handle(handle)),
        layer: LayerId(layer_id),
        style: Style::BLOCK,
        shape: Shape::Line {
            start: p(x0, y0),
            end: p(x1, y1),
        },
    }
}

fn view_fixture() -> Drawing2D {
    let paper = |x, y| PaperPoint {
        sheet: SheetId(0),
        x,
        y,
    };
    // 5 つのレイヤ:
    // 1: 可視、2: 非表示、3: フリーズ、4: ビュー固有非表示、5: 重複 ID（先頭が可視、2 個目がフリーズ -> 可視）
    // 99: 定義にないレイヤ（walk と同じく既定で可視）
    let layers = vec![
        layer(
            1,
            "VISIBLE",
            Some(LayerState {
                visible: true,
                frozen: false,
                editable: true,
                printable: true,
            }),
        ),
        layer(
            2,
            "HIDDEN",
            Some(LayerState {
                visible: false,
                frozen: false,
                editable: true,
                printable: true,
            }),
        ),
        layer(
            3,
            "FROZEN",
            Some(LayerState {
                visible: true,
                frozen: true,
                editable: true,
                printable: true,
            }),
        ),
        layer(
            4,
            "VP_OFF",
            Some(LayerState {
                visible: true,
                frozen: false,
                editable: true,
                printable: true,
            }),
        ),
        layer(
            5,
            "DUP_FIRST_VISIBLE",
            Some(LayerState {
                visible: true,
                frozen: false,
                editable: true,
                printable: true,
            }),
        ),
        layer(
            5,
            "DUP_SECOND_FROZEN",
            Some(LayerState {
                visible: true,
                frozen: true,
                editable: true,
                printable: true,
            }),
        ),
    ];

    let elements = vec![
        // h1: (0,0)-(10,10) — view 0 (clip [0..20]x[0..20]) と view 1 (回転ひし形) の両方に重なる
        line_el(1, 0x1, 1, 0.0, 0.0, 10.0, 10.0),
        // h2: (5,5)-(6,6) — 非表示レイヤ 2 -> 常に除外
        line_el(2, 0x2, 2, 5.0, 5.0, 6.0, 6.0),
        // h3: (5,5)-(6,6) — フリーズレイヤ 3 -> 常に除外
        line_el(3, 0x3, 3, 5.0, 5.0, 6.0, 6.0),
        // h4: (5,5)-(6,6) — ビュー 0 のみ hidden_layers に含まれるレイヤ 4
        line_el(4, 0x4, 4, 5.0, 5.0, 6.0, 6.0),
        // h5: (19,19)-(19.5,19.5) — [0..20]x[0..20] の隅。view 0 には入るが、
        //     view 1 のひし形 (10,0)-(20,10)-(10,20)-(0,10) の AABB には入るのに多角形の外!
        line_el(5, 0x5, 5, 19.0, 19.0, 19.5, 19.5),
        // h6: (20,5)-(25,5) — view 0 の右辺 x=20 に接する -> 接するので含む。未定義レイヤ 99
        line_el(6, 0x6, 99, 20.0, 5.0, 25.0, 5.0),
        // h7: (50,50)-(60,60) — view 0・view 1 の外だが view 2（切り抜き空）には入る
        line_el(7, 0x7, 1, 50.0, 50.0, 60.0, 60.0),
    ];

    // view 0: スケール 0.5、平行移動 (10, 20)。モデル [0..20]x[0..20] <-> 用紙 [10..20]x[20..30]
    let view0 = View {
        sheet: SheetId(0),
        space: SpaceId(0),
        transform: Affine {
            m: [0.5, 0.0, 10.0, 0.0, 0.5, 20.0],
        },
        paper_unit: None,
        clip: vec![
            paper(10.0, 20.0),
            paper(20.0, 20.0),
            paper(20.0, 30.0),
            paper(10.0, 30.0),
        ],
        hidden_layers: vec![LayerId(4)],
        source: Ref::at_record(100).with_key(Key::Handle(0xA0)),
    };

    // view 1: 45 度回転。モデル空間でひし形 (10,0)-(20,10)-(10,20)-(0,10) になる用紙正方形
    // 恒等変換で直接ひし形を clip に置く（回転ビューを逆変換したひし形と同等）
    let c = libm::cos(core::f64::consts::FRAC_PI_4);
    let s = libm::sin(core::f64::consts::FRAC_PI_4);
    let rot_transform = Affine {
        m: [c, -s, 0.0, s, c, 0.0],
    };
    let map_pt = |mx: f64, my: f64| {
        paper(
            rot_transform.m[0] * mx + rot_transform.m[1] * my + rot_transform.m[2],
            rot_transform.m[3] * mx + rot_transform.m[4] * my + rot_transform.m[5],
        )
    };
    let view1 = View {
        sheet: SheetId(0),
        space: SpaceId(0),
        transform: rot_transform,
        paper_unit: None,
        clip: vec![
            map_pt(10.0, 0.0),
            map_pt(20.0, 10.0),
            map_pt(10.0, 20.0),
            map_pt(0.0, 10.0),
        ],
        hidden_layers: Vec::new(),
        source: Ref::at_record(101).with_key(Key::Handle(0xA1)),
    };

    // view 2: 切り抜き空（可視レイヤの全要素）
    let view2 = View {
        sheet: SheetId(0),
        space: SpaceId(0),
        transform: Affine::IDENTITY,
        paper_unit: None,
        clip: Vec::new(),
        hidden_layers: vec![LayerId(99)],
        source: Ref::at_record(102).with_key(Key::Handle(0xA2)),
    };

    Drawing2D {
        layers,
        spaces: vec![ModelSpace {
            id: SpaceId(0),
            unit: Unit::Millimeter,
            axes: Axes::EastNorth,
            order: (0..elements.len()).collect(),
            elements,
        }],
        sheets: vec![Sheet {
            id: SheetId(0),
            name: Some("Layout1".into()),
            size: None,
            elements: vec![Element {
                source: Ref::at_record(200).with_key(Key::Handle(0xF1)),
                layer: LayerId(1),
                style: Style::BLOCK,
                shape: Shape::Line {
                    start: paper(0.0, 0.0),
                    end: paper(5.0, 5.0),
                },
            }],
            views: vec![view0, view1, view2],
            order: vec![SheetItem::Element(0), SheetItem::View(0)],
            source: Ref::at_record(90).with_key(Key::Handle(0x51)),
        }],
        ..Drawing2D::default()
    }
}

#[test]
fn entities_view_matches_walk_visibility_rotated_clip_pagination_and_formats() {
    let drawing = view_fixture();
    let mut session = open_drawing(&drawing);

    // 1. view 0 (sheet/h51/view/0): h1, h5, h6（h2 非表示、h3 フリーズ、h4 view-hidden、h7 外）
    let (st, res0) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a","view":"sheet/h51/view/0","fields":["id","kind","bbox"]}"#,
    );
    assert_eq!(st, Status::Ok, "{res0:?}");
    assert_eq!(ids(&res0), ["space/0/h1", "space/0/h5", "space/0/h6"]);
    assert_eq!(
        res0.pointer("/result/total"),
        Some(&zumen_json::parse(b"3").unwrap())
    );

    // walk(Origin::View) の可視集合と一致することを確認する（切り抜き空の view 2 で全要素一致）
    let visits = drawing
        .walk(
            Origin::View {
                sheet: SheetId(0),
                view: 2,
            },
            &mut Cx::new(
                &mut Budget::default(),
                &mut Diagnostics::new(),
                &CancelToken::new(),
            ),
        )
        .unwrap();
    let walk_visible: Vec<&str> = visits
        .iter()
        .filter(|v| v.visible)
        .map(|v| v.id.as_str())
        .collect();
    let (st2, res2) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a","view":"sheet/h51/view/2","fields":["id"]}"#,
    );
    assert_eq!(st2, Status::Ok, "{res2:?}");
    assert_eq!(ids(&res2), walk_visible);
    assert_eq!(
        ids(&res2),
        ["space/0/h1", "space/0/h4", "space/0/h5", "space/0/h7"]
    );

    // 2. view 1 (回転ひし形): h5 (19,19)-(19.5,19.5) はひし形の AABB には入るが多角形の外なので除外される!
    //    h1 (0,0)-(10,10) の bbox [0..10]x[0..10] と h4 (5,5)-(6,6) はひし形に重なる。
    //    h6 (20,5)-(25,5) はひし形の外（x>=20 で y=5、ひし形は x=20 で y=10 の 1 点のみ）なので除外。
    let (st1, res1) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a","view":"sheet/h51/view/1","fields":["id"]}"#,
    );
    assert_eq!(st1, Status::Ok, "{res1:?}");
    assert_eq!(ids(&res1), ["space/0/h1", "space/0/h4"]);

    // 3. region・offset・limit と併用
    let (st_page, res_page) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a","view":"sheet/h51/view/0","region":[0,0,20,20],"offset":1,"limit":1,"fields":["id"]}"#,
    );
    assert_eq!(st_page, Status::Ok, "{res_page:?}");
    assert_eq!(ids(&res_page), ["space/0/h5"]);
    assert_eq!(
        res_page.pointer("/result/total"),
        Some(&zumen_json::parse(b"3").unwrap())
    );
    assert_eq!(
        res_page.pointer("/result/next_offset"),
        Some(&zumen_json::parse(b"2").unwrap())
    );

    // 4. format: "tsv" と "arrow" でも同じ結果と総数を返す
    let (st_tsv, res_tsv) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a","view":"sheet/h51/view/0","fields":["id","kind"],"format":"tsv"}"#,
    );
    assert_eq!(st_tsv, Status::Ok, "{res_tsv:?}");
    assert_eq!(
        res_tsv.pointer("/result/items"),
        Some(&Value::Array(Vec::new()))
    );
    assert_eq!(
        res_tsv.pointer("/result/total"),
        Some(&zumen_json::parse(b"3").unwrap())
    );
    let tsv_blob = res_tsv.pointer("/result/blob").and_then(as_u64).unwrap() as u32;
    let tsv_bytes = session.take(tsv_blob).unwrap();
    let tsv_text = std::str::from_utf8(&tsv_bytes).unwrap();
    assert_eq!(
        tsv_text,
        "id\tkind\nspace/0/h1\tline\nspace/0/h5\tline\nspace/0/h6\tline\n"
    );

    let (st_arrow, res_arrow) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a","view":"sheet/h51/view/0","fields":["id","kind"],"format":"arrow"}"#,
    );
    assert_eq!(st_arrow, Status::Ok, "{res_arrow:?}");
    assert_eq!(
        res_arrow.pointer("/result/total"),
        Some(&zumen_json::parse(b"3").unwrap())
    );
    let arrow_blob = res_arrow.pointer("/result/blob").and_then(as_u64).unwrap() as u32;
    assert!(!session.take(arrow_blob).unwrap().is_empty());
}

#[test]
fn entities_view_rejects_invalid_ids_conflicts_and_recovers_after_budget_stop() {
    let drawing = view_fixture();
    let mut session = open_drawing(&drawing);

    for bad in [
        "",
        "space/0",
        "sheet/h51",
        "sheet/h51/view/",
        "sheet/h51/view/01",
        "sheet/h51/view/-1",
        "sheet/h51/view/abc",
        "sheet/h51/view/99",
        "sheet/missing/view/0",
    ] {
        let req = format!(r#"{{"v":1,"op":"entities","doc":"a","view":"{bad}"}}"#);
        let (st, res) = call(&mut session, &req);
        assert_eq!(st, Status::Failed, "{bad}: {res:?}");
        assert_eq!(
            res.pointer("/diagnostics/0/code"),
            Some(&Value::String("call.value.invalid".into())),
            "{bad}: {res:?}"
        );
        assert!(res.pointer("/result").is_none());
    }

    // place と view の同時指定は拒否
    let (st_both, res_both) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a","place":"space/0","view":"sheet/h51/view/0"}"#,
    );
    assert_eq!(st_both, Status::Failed);
    assert_eq!(
        res_both.pointer("/diagnostics/0/code"),
        Some(&Value::String("call.value.invalid".into()))
    );

    // 予算停止（work・decoded_bytes）と中断で部分結果・blob を残さず、その後も使える
    let valid_req = r#"{"v":1,"op":"entities","doc":"a","view":"sheet/h51/view/0","format":"tsv"}"#;
    let (st_w, res_w) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a","view":"sheet/h51/view/0","format":"tsv","budget":{"work":1}}"#,
    );
    assert_eq!(st_w, Status::Failed);
    assert_eq!(
        res_w.pointer("/diagnostics/0/code"),
        Some(&Value::String("budget.work.exceeded".into()))
    );
    assert!(res_w.pointer("/result").is_none());
    assert_eq!(res_w.pointer("/blobs"), Some(&Value::Array(Vec::new())));

    let token = CancelToken::new();
    token.cancel();
    let cancelled = session.call(valid_req.as_bytes(), &token);
    assert_eq!(cancelled.status, Status::Failed);

    // 停止後も正常に取得できる
    let (st_ok, res_ok) = call(&mut session, valid_req);
    assert_eq!(st_ok, Status::Ok, "{res_ok:?}");
    let blob = res_ok.pointer("/result/blob").and_then(as_u64).unwrap() as u32;
    assert!(!session.take(blob).unwrap().is_empty());

    // 特異変換のビューは drawing.metadata.failed で失敗し部分結果を返さない
    let mut bad_drawing = view_fixture();
    bad_drawing.sheets[0].views[0].transform = Affine {
        m: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    };
    let mut bad_session = open_drawing(&bad_drawing);
    let (st_sing, res_sing) = call(
        &mut bad_session,
        r#"{"v":1,"op":"entities","doc":"a","view":"sheet/h51/view/0"}"#,
    );
    assert_eq!(st_sing, Status::Failed);
    assert_eq!(
        res_sing.pointer("/diagnostics/0/code"),
        Some(&Value::String("drawing.metadata.failed".into()))
    );
    assert!(res_sing.pointer("/result").is_none());
}

#[test]
fn entities_geometry_covers_all_14_drawing2d_shapes_and_extended_variants() {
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
        // 6. FormattedText（非標準の attachment: Middle/Baseline でも返る）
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
        // 13a. Hatch — 連動 + 辺の並び（Line + 時計回り Arc + 楕円 + スプライン + クロソイド）+ グラデーション + 出所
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

    // 用紙上の模様付きハッチングも返せる（pattern_in_drawing_units: true）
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

    let drawing = Drawing2D {
        spaces: vec![ModelSpace {
            id: SpaceId(0),
            unit: Unit::Millimeter,
            axes: Axes::EastNorth,
            order: (0..elements.len()).collect(),
            elements,
        }],
        sheets: vec![Sheet {
            id: SheetId(0),
            name: Some("P1".into()),
            size: Some([PaperLength(297.0), PaperLength(210.0)]),
            elements: vec![paper_hatch],
            views: Vec::new(),
            order: vec![SheetItem::Element(0)],
            source: Ref::default(),
        }],
        ..Drawing2D::default()
    };

    let mut session = open_drawing(&drawing);
    let (st, res) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a","fields":["id","kind","geometry"]}"#,
    );
    assert_eq!(st, Status::Ok, "{res:?}");
    assert_eq!(
        res.pointer("/diagnostics"),
        Some(&Value::Array(Vec::new())),
        "{res:?}"
    );

    let items = res.pointer("/result/items").and_then(as_array).unwrap();
    assert_eq!(items.len(), 21);
    for item in items {
        assert!(
            item.pointer("/geometry").is_some(),
            "missing geometry: {item:?}"
        );
    }

    // 主要な新形状の中身を確かめる
    assert_eq!(
        items[2].pointer("/geometry/shape"),
        Some(&Value::String("line".into()))
    );
    assert!(items[5].pointer("/geometry/fit").is_some());
    assert!(
        !items[5]
            .pointer("/geometry/control")
            .and_then(as_array)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        items[6].pointer("/geometry/shape"),
        Some(&Value::String("clothoid".into()))
    );
    assert_eq!(
        items[7].pointer("/geometry/width"),
        Some(&zumen_json::parse(b"0.4").unwrap())
    );
    assert_eq!(
        items[7].pointer("/geometry/vertex_widths/0"),
        Some(&zumen_json::parse(b"[0.2,0.6]").unwrap())
    );
    assert_eq!(
        items[12].pointer("/geometry/shape"),
        Some(&Value::String("callout".into()))
    );
    assert_eq!(
        items[13].pointer("/geometry/cells/0/symbol_namespace"),
        Some(&Value::String("custom.ns".into()))
    );
    assert_eq!(
        items[14].pointer("/geometry/shape"),
        Some(&Value::String("underlay".into()))
    );
    assert_eq!(
        items[14].pointer("/geometry/kind"),
        Some(&Value::String("image".into()))
    );
    assert_eq!(
        items[14].pointer("/geometry/frame/kind"),
        Some(&Value::String("pixels".into()))
    );
    assert_eq!(
        items[15].pointer("/geometry/frame/kind"),
        Some(&Value::String("corners".into()))
    );
    assert_eq!(
        items[16].pointer("/geometry/frame/kind"),
        Some(&Value::String("scaled".into()))
    );
    assert_eq!(
        items[16].pointer("/geometry/clip/inverted"),
        Some(&Value::Bool(true))
    );
    assert_eq!(
        items[17].pointer("/geometry/namespace"),
        Some(&Value::String("custom.sym".into()))
    );
    assert_eq!(
        items[18].pointer("/geometry/fill"),
        Some(&Value::String("gradient".into()))
    );
    assert_eq!(
        items[18].pointer("/geometry/associative"),
        Some(&Value::Bool(true))
    );
    assert_eq!(
        items[18].pointer("/geometry/loops/0/boundary/shape"),
        Some(&Value::String("edges".into()))
    );
    assert_eq!(
        items[18].pointer("/geometry/loops/0/boundary/edges/1/counterclockwise"),
        Some(&Value::Bool(false))
    );
    assert_eq!(
        items[18].pointer("/geometry/loops/0/boundary/edges/4/shape"),
        Some(&Value::String("clothoid".into()))
    );
    assert_eq!(
        items[18].pointer("/geometry/loops/0/derived"),
        Some(&Value::Bool(true))
    );
    assert_eq!(
        items[18].pointer("/geometry/loops/0/sources/0/handle"),
        Some(&Value::String("1".into()))
    );
    // 用紙上のハッチング
    assert_eq!(
        items[20].pointer("/geometry/pattern_in_drawing_units"),
        Some(&Value::Bool(true))
    );
    assert_eq!(
        items[20].pointer("/geometry/loops/0/text_box"),
        Some(&Value::Bool(true))
    );

    // Arrow・TSV 形式でも全 21 要素を返せる
    for fmt in ["arrow", "tsv"] {
        let req = format!(
            r#"{{"v":1,"op":"entities","doc":"a","fields":["id","kind","geometry"],"format":"{fmt}"}}"#
        );
        let (st_f, res_f) = call(&mut session, &req);
        assert_eq!(st_f, Status::Ok, "{fmt}: {res_f:?}");
        assert_eq!(
            res_f.pointer("/result/total"),
            Some(&zumen_json::parse(b"21").unwrap())
        );
        let blob = res_f.pointer("/result/blob").and_then(as_u64).unwrap() as u32;
        assert!(!session.take(blob).unwrap().is_empty());
    }
}

#[test]
fn apply_rejects_read_only_geometry_extensions_without_mutating_document() {
    let mut session = Session::new(b"").unwrap();
    let (st, _) = call(
        &mut session,
        r#"{"v":1,"op":"create","format":"dxf","to":"d","unit":"millimeter"}"#,
    );
    assert_eq!(st, Status::Ok);

    for geometry in [
        r#"{"shape":"clothoid","origin":[0,0],"parameter":10,"angle":0,"counterclockwise":true,"start":0,"end":5}"#,
        r#"{"shape":"underlay","kind":"image","path":"a.png","frame":{"kind":"corners","origin":[0,0],"right":[1,0],"top":[0,1]},"visible":true}"#,
        r#"{"shape":"polyline","points":[[0,0],[1,0]],"closed":false,"width":0.5}"#,
        r#"{"shape":"polyline","points":[[0,0],[1,0]],"closed":false,"vertex_widths":[[0.1,0.2],[0.2,0.1]]}"#,
        r#"{"shape":"arc","center":[0,0],"radius":1,"start_angle":0,"end_angle":90,"counterclockwise":false}"#,
        r#"{"shape":"hatch","loops":[{"boundary":{"shape":"edges","edges":[{"shape":"line","start":[0,0],"end":[1,0]}]},"external":true,"outermost":true}],"islands":"nested","fill":"solid"}"#,
        r#"{"shape":"hatch","loops":[{"boundary":{"shape":"polyline","points":[[0,0],[1,0],[1,1]],"closed":true},"external":true,"outermost":true}],"islands":"nested","fill":"gradient","gradient":{"name":"LINEAR","angle":0,"shift":0,"colors":[[255,0,0],[0,0,255]]}}"#,
        r#"{"shape":"hatch","loops":[{"boundary":{"shape":"polyline","points":[[0,0],[1,0],[1,1]],"closed":true},"external":true,"outermost":true}],"islands":"nested","fill":"solid","associative":true}"#,
    ] {
        let req = format!(
            r#"{{"v":1,"op":"apply","doc":"d","edits":[{{"kind":"add","place":"space/0","layer":"0","geometry":{geometry}}}]}}"#
        );
        let (st_add, res_add) = call(&mut session, &req);
        assert_eq!(st_add, Status::Failed, "{geometry}: {res_add:?}");
        assert!(res_add.pointer("/result").is_none());
    }
}
