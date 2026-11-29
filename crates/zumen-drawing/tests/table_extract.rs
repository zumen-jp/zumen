//! `zumen_drawing::table_extract` の単体・異常系・予算・中断・変異テスト（#945）。

use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Key, Kind, Limit, Limits, Ref, Stop};
use zumen_drawing::table_extract::{
    Bbox, DEFAULT_TOLERANCE, ExtractError, ExtractOptions, ExtractedTableKind,
    ExtractedTitleBlockKind, IssueReason, TargetPlace, TitleBlockAnchor, extract, resolve_place,
};
use zumen_drawing::{
    Attribute, AttributeDefinition, Axes, Cell, CellContent, CellFormat, Drawing2D, Element, Fit,
    Flow, FormattedText, Height, HeightMeaning, Horizontal, LayerId, Length, LineSpacing,
    ModelLength, ModelPoint, ModelSpace, PaperLength, PaperPoint, Piece, Placement, Polyline,
    Rotation, Shape, Sheet, SheetId, SpaceId, Span, Style, Symbol, SymbolDefinition, SymbolKey,
    Table, Text, TitleBlock, TitleItem, Unit, Vertex, Vertical,
};

fn mp(x: f64, y: f64) -> ModelPoint {
    ModelPoint {
        space: SpaceId(0),
        x,
        y,
    }
}

fn pp(x: f64, y: f64) -> PaperPoint {
    PaperPoint {
        sheet: SheetId(0),
        x,
        y,
    }
}

fn ml(v: f64) -> Length {
    Length::Model(ModelLength {
        space: SpaceId(0),
        value: v,
    })
}

fn pl(v: f64) -> Length {
    Length::Paper(PaperLength(v))
}

fn handle_ref(rec: u64, h: u64) -> Ref {
    Ref::at_record(rec).with_key(Key::Handle(h))
}

fn line_m(rec: u64, h: u64, x0: f64, y0: f64, x1: f64, y1: f64) -> Element<ModelPoint> {
    Element {
        source: handle_ref(rec, h),
        layer: LayerId(0),
        style: Style::BLOCK,
        shape: Shape::Line {
            start: mp(x0, y0),
            end: mp(x1, y1),
        },
    }
}

fn line_p(rec: u64, h: u64, x0: f64, y0: f64, x1: f64, y1: f64) -> Element<PaperPoint> {
    Element {
        source: handle_ref(rec, h),
        layer: LayerId(0),
        style: Style::BLOCK,
        shape: Shape::Line {
            start: pp(x0, y0),
            end: pp(x1, y1),
        },
    }
}

fn text_m(rec: u64, h: u64, x: f64, y: f64, height: f64, content: &str) -> Element<ModelPoint> {
    Element {
        source: handle_ref(rec, h),
        layer: LayerId(0),
        style: Style::BLOCK,
        shape: Shape::Text(Text {
            content: content.to_owned(),
            height: Height {
                value: ml(height),
                meaning: HeightMeaning::Frame,
            },
            placement: Placement::Anchor {
                point: mp(x, y),
                horizontal: Horizontal::Center,
                vertical: Vertical::Middle,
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

fn text_p(rec: u64, h: u64, x: f64, y: f64, height: f64, content: &str) -> Element<PaperPoint> {
    Element {
        source: handle_ref(rec, h),
        layer: LayerId(0),
        style: Style::BLOCK,
        shape: Shape::Text(Text {
            content: content.to_owned(),
            height: Height {
                value: pl(height),
                meaning: HeightMeaning::Frame,
            },
            placement: Placement::Anchor {
                point: pp(x, y),
                horizontal: Horizontal::Center,
                vertical: Vertical::Middle,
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

fn model_drawing(elements: Vec<Element<ModelPoint>>) -> Drawing2D {
    let order = (0..elements.len()).collect();
    Drawing2D {
        spaces: vec![ModelSpace {
            id: SpaceId(0),
            unit: Unit::Millimeter,
            axes: Axes::EastNorth,
            elements,
            order,
        }],
        ..Drawing2D::default()
    }
}

fn sheet_drawing(size: Option<[f64; 2]>, elements: Vec<Element<PaperPoint>>) -> Drawing2D {
    let order = (0..elements.len())
        .map(zumen_drawing::SheetItem::Element)
        .collect();
    Drawing2D {
        sheets: vec![Sheet {
            id: SheetId(0),
            name: Some("Layout1".to_owned()),
            size: size.map(|[w, h]| [PaperLength(w), PaperLength(h)]),
            elements,
            views: Vec::new(),
            order,
            source: Ref::default(),
        }],
        ..Drawing2D::default()
    }
}

fn run_extract(
    drawing: &Drawing2D,
    target: TargetPlace,
    options: &ExtractOptions,
) -> Result<zumen_drawing::table_extract::ExtractOutput, ExtractError> {
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    extract(drawing, target, options, &mut cx)
}

/// 結合セル（row=0 の col_span=2、col=0 の row_span=2）を持つ 3x3 罫線表の抽出と入力順序不変性を確かめる。
#[test]
fn ruled_table_with_merged_cells_and_order_invariance() {
    // 格子: X = [0, 20, 40, 60], Y = [0, 10, 20, 30]
    // 行 0 (y=20..30): [0..40] = "タイトル" (col_span=2), [40..60] = "備考"
    // 行 1..2 (y=0..20): [0..20] = "区分A" (row_span=2)
    // 行 1 (y=10..20): [20..40] = "100", [40..60] = "m"
    // 行 2 (y=0..10): [20..40] = "200", [40..60] = "kg"
    let elements = vec![
        // 水平線
        line_m(1, 0x10, 0.0, 30.0, 60.0, 30.0),
        line_m(2, 0x11, 0.0, 20.0, 60.0, 20.0),
        line_m(3, 0x12, 20.0, 10.0, 60.0, 10.0),
        line_m(4, 0x13, 0.0, 0.0, 60.0, 0.0),
        // 垂直線
        line_m(5, 0x14, 0.0, 0.0, 0.0, 30.0),
        line_m(6, 0x15, 20.0, 0.0, 20.0, 20.0),
        line_m(7, 0x16, 40.0, 0.0, 40.0, 30.0),
        line_m(8, 0x17, 60.0, 0.0, 60.0, 30.0),
        // 文字
        text_m(9, 0x20, 20.0, 25.0, 3.0, "タイトル"),
        text_m(10, 0x21, 50.0, 25.0, 3.0, "備考"),
        text_m(11, 0x22, 10.0, 10.0, 3.0, "区分A"),
        text_m(12, 0x23, 30.0, 15.0, 3.0, "100"),
        text_m(13, 0x24, 50.0, 15.0, 3.0, "m"),
        text_m(14, 0x25, 30.0, 5.0, 3.0, "200"),
        text_m(15, 0x26, 50.0, 5.0, 3.0, "kg"),
    ];
    let drawing = model_drawing(elements.clone());
    let out = run_extract(
        &drawing,
        TargetPlace::Space(SpaceId(0)),
        &ExtractOptions::default(),
    )
    .unwrap();

    assert!(out.issues.is_empty(), "unexpected issues: {:?}", out.issues);
    assert_eq!(out.tables.len(), 1);
    assert!(out.title_blocks.is_empty());

    let table = &out.tables[0];
    assert_eq!(table.kind, ExtractedTableKind::Ruled);
    assert_eq!(table.id, None);
    assert_eq!((table.rows, table.columns), (3, 3));
    assert_eq!(table.bbox, Bbox::new(0.0, 0.0, 60.0, 30.0).unwrap());
    assert_eq!(table.cells.len(), 7);

    let summary: Vec<_> = table
        .cells
        .iter()
        .map(|c| (c.row, c.column, c.row_span, c.col_span, c.text.as_str()))
        .collect();
    assert_eq!(
        summary,
        vec![
            (0, 0, 1, 2, "タイトル"),
            (0, 2, 1, 1, "備考"),
            (1, 0, 2, 1, "区分A"),
            (1, 1, 1, 1, "100"),
            (1, 2, 1, 1, "m"),
            (2, 1, 1, 1, "200"),
            (2, 2, 1, 1, "kg"),
        ]
    );
    assert_eq!(table.cells[0].text_element_ids, vec!["space/0/h20"]);
    assert_eq!(
        table.cells[0].border_element_ids,
        vec!["space/0/h10", "space/0/h11", "space/0/h14", "space/0/h16",]
    );
    assert!(table.cells[0].sources.contains(&handle_ref(9, 0x20)));
    assert!(table.cells[0].sources.contains(&handle_ref(1, 0x10)));

    // 入力要素の並びを逆転し、線分の始終点も入れ替えても完全に同じセル構造・ID 集合になる
    let mut reversed: Vec<_> = elements.into_iter().rev().collect();
    for el in &mut reversed {
        if let Shape::Line { start, end } = &mut el.shape {
            std::mem::swap(start, end);
        }
    }
    let rev_drawing = model_drawing(reversed);
    let rev_out = run_extract(
        &rev_drawing,
        TargetPlace::Space(SpaceId(0)),
        &ExtractOptions::default(),
    )
    .unwrap();
    assert_eq!(rev_out.tables, out.tables);
    assert_eq!(rev_out.issues, out.issues);
}

/// 閉じた折れ線（Polyline）と線分を組み合わせた罫線表でも正しく抽出できる。
#[test]
fn ruled_table_from_polyline_frame_and_lines() {
    let outer = Element {
        source: handle_ref(1, 0x30),
        layer: LayerId(0),
        style: Style::BLOCK,
        shape: Shape::Polyline(Polyline {
            vertices: vec![
                Vertex {
                    point: mp(0.0, 0.0),
                    bulge: 0.0,
                },
                Vertex {
                    point: mp(40.0, 0.0),
                    bulge: 0.0,
                },
                Vertex {
                    point: mp(40.0, 20.0),
                    bulge: 0.0,
                },
                Vertex {
                    point: mp(0.0, 20.0),
                    bulge: 0.0,
                },
            ],
            closed: true,
            width: None,
            vertex_widths: Vec::new(),
            line_type_generation: false,
        }),
    };
    let elements = vec![
        outer,
        line_m(2, 0x31, 0.0, 10.0, 40.0, 10.0),
        line_m(3, 0x32, 20.0, 0.0, 20.0, 20.0),
        text_m(4, 0x33, 10.0, 15.0, 2.5, "品名"),
        text_m(5, 0x34, 30.0, 15.0, 2.5, "数量"),
        text_m(6, 0x35, 10.0, 5.0, 2.5, "ボルト"),
        text_m(7, 0x36, 30.0, 5.0, 2.5, "12"),
    ];
    let drawing = model_drawing(elements);
    let out = run_extract(
        &drawing,
        TargetPlace::Space(SpaceId(0)),
        &ExtractOptions::default(),
    )
    .unwrap();
    assert!(out.issues.is_empty());
    assert_eq!(out.tables.len(), 1);
    let table = &out.tables[0];
    assert_eq!((table.rows, table.columns), (2, 2));
    assert_eq!(table.cells[0].text, "品名");
    assert!(
        table.cells[0]
            .border_element_ids
            .contains(&"space/0/h30".to_owned())
    );
    assert_eq!(table.cells[3].text, "12");
}

/// 明示的な `ACAD_TABLE` と幾何罫線表が `kind` で明確に区別されることを確かめる。
#[test]
fn explicit_acad_table_is_distinguished_from_ruled_table() {
    let acad_table = Element {
        source: handle_ref(1, 0x100),
        layer: LayerId(0),
        style: Style::BLOCK,
        shape: Shape::Table(Table {
            position: mp(0.0, 100.0),
            direction: [1.0, 0.0],
            row_heights: vec![ml(10.0), ml(8.0)],
            column_widths: vec![ml(30.0), ml(20.0)],
            cells: vec![
                Cell {
                    content: CellContent::Text {
                        content: "PARTS".to_owned(),
                        spans: vec![Span {
                            piece: Piece::Text("PARTS".to_owned()),
                            format: Default::default(),
                        }],
                    },
                    span: [2, 1],
                    covered: false,
                    value: None,
                    rotation: 0.0,
                    format: CellFormat::default(),
                },
                Cell {
                    content: CellContent::Empty,
                    span: [1, 1],
                    covered: true,
                    value: None,
                    rotation: 0.0,
                    format: CellFormat::default(),
                },
                Cell {
                    content: CellContent::Text {
                        content: "BOLT".to_owned(),
                        spans: Vec::new(),
                    },
                    span: [1, 1],
                    covered: false,
                    value: None,
                    rotation: 0.0,
                    format: CellFormat::default(),
                },
                Cell {
                    content: CellContent::Symbol(SymbolKey {
                        namespace: "dxf.block".into(),
                        name: "MARK".to_owned(),
                    }),
                    span: [1, 1],
                    covered: false,
                    value: None,
                    rotation: 0.0,
                    format: CellFormat::default(),
                },
            ],
            style: None,
            formats: None,
            drawn: None,
        }),
    };
    let elements = vec![
        acad_table,
        // 別の場所に幾何罫線表（1x2）を置く
        line_m(2, 0x200, 100.0, 0.0, 140.0, 0.0),
        line_m(3, 0x201, 100.0, 10.0, 140.0, 10.0),
        line_m(4, 0x202, 100.0, 0.0, 100.0, 10.0),
        line_m(5, 0x203, 120.0, 0.0, 120.0, 10.0),
        line_m(6, 0x204, 140.0, 0.0, 140.0, 10.0),
        text_m(7, 0x205, 110.0, 5.0, 2.5, "A"),
        text_m(8, 0x206, 130.0, 5.0, 2.5, "B"),
    ];
    let drawing = model_drawing(elements);
    let out = run_extract(
        &drawing,
        TargetPlace::Space(SpaceId(0)),
        &ExtractOptions::default(),
    )
    .unwrap();
    assert!(out.issues.is_empty());
    assert_eq!(out.tables.len(), 2);

    assert_eq!(out.tables[0].kind, ExtractedTableKind::Explicit);
    assert_eq!(out.tables[0].id.as_deref(), Some("space/0/h100"));
    assert_eq!(out.tables[0].cells.len(), 3);
    assert_eq!(
        (
            out.tables[0].cells[0].row,
            out.tables[0].cells[0].column,
            out.tables[0].cells[0].row_span,
            out.tables[0].cells[0].col_span,
            out.tables[0].cells[0].text.as_str()
        ),
        (0, 0, 1, 2, "PARTS")
    );
    assert_eq!(out.tables[0].cells[2].symbol.as_deref(), Some("MARK"));

    assert_eq!(out.tables[1].kind, ExtractedTableKind::Ruled);
    assert_eq!(out.tables[1].id, None);
    assert_eq!(out.tables[1].cells[0].text, "A");
    assert_eq!(out.tables[1].cells[1].text, "B");
}

/// SXF 表題欄属性・記号属性（ATTRIB）・外枠付き罫線表題欄の 3 種類が型で区別して抽出されることを確かめる。
#[test]
fn title_blocks_distinguish_sxf_symbol_and_ruled() {
    // A3 用紙（420x297）、外枠（10,10)-(410,287) の右下に罫線表題欄（260,10)-(410,40) を配置
    let mut elements = vec![
        // 外枠（右辺・下辺は表題欄と共有）
        line_p(1, 0x10, 10.0, 10.0, 410.0, 10.0),
        line_p(2, 0x11, 10.0, 287.0, 410.0, 287.0),
        line_p(3, 0x12, 10.0, 10.0, 10.0, 287.0),
        line_p(4, 0x13, 410.0, 10.0, 410.0, 287.0),
        // 右下表題欄の内部罫線（2行×2列: x=[260, 310, 410], y=[10, 25, 40]）
        line_p(5, 0x14, 260.0, 40.0, 410.0, 40.0),
        line_p(6, 0x15, 260.0, 25.0, 410.0, 25.0),
        line_p(7, 0x16, 260.0, 10.0, 260.0, 40.0),
        line_p(8, 0x17, 310.0, 10.0, 310.0, 40.0),
        // 表題欄の文字（2行目の値は空欄にして推測しないことも確かめる）
        text_p(9, 0x18, 285.0, 32.5, 3.0, "図面名"),
        text_p(10, 0x19, 360.0, 32.5, 3.0, "平面図"),
        text_p(11, 0x1A, 285.0, 17.5, 3.0, "尺度"),
    ];

    // ATTRIB 表題欄ブロックも配置する
    let sym_key = SymbolKey {
        namespace: "dxf.block".into(),
        name: "TITLE_BLK".to_owned(),
    };
    elements.push(Element {
        source: handle_ref(12, 0x40),
        layer: LayerId(0),
        style: Style::BLOCK,
        shape: Shape::Symbol(Symbol {
            key: sym_key.clone(),
            position: pp(20.0, 20.0),
            scale: [1.0, 1.0],
            rotation: 0.0,
            grid: None,
            attributes: vec![Attribute {
                tag: "DWG_NO".to_owned(),
                text: Text {
                    content: "A-101".to_owned(),
                    height: Height {
                        value: pl(3.5),
                        meaning: HeightMeaning::Frame,
                    },
                    placement: Placement::Anchor {
                        point: pp(30.0, 22.0),
                        horizontal: Horizontal::Left,
                        vertical: Vertical::Baseline,
                    },
                    rotation: 0.0,
                    width_factor: 1.0,
                    oblique: 0.0,
                    backward: false,
                    upside_down: false,
                    style: "Standard".to_owned(),
                },
                formatted: None,
                hidden: false,
                layer: LayerId(0),
                style: Style::BLOCK,
                source: handle_ref(13, 0x41),
            }],
            clip: None,
        }),
    });

    let mut drawing = sheet_drawing(Some([420.0, 297.0]), elements);
    drawing.symbols.push(SymbolDefinition {
        key: sym_key,
        space: ModelSpace {
            id: SpaceId(99),
            unit: Unit::Millimeter,
            axes: Axes::EastNorth,
            elements: Vec::new(),
            order: Vec::new(),
        },
        base: None,
        attributes: vec![AttributeDefinition {
            attribute: Attribute {
                tag: "DWG_NO".to_owned(),
                text: Text {
                    content: String::new(),
                    height: Height {
                        value: Length::Model(ModelLength {
                            space: SpaceId(99),
                            value: 3.5,
                        }),
                        meaning: HeightMeaning::Frame,
                    },
                    placement: Placement::Anchor {
                        point: ModelPoint {
                            space: SpaceId(99),
                            x: 0.0,
                            y: 0.0,
                        },
                        horizontal: Horizontal::Left,
                        vertical: Vertical::Baseline,
                    },
                    rotation: 0.0,
                    width_factor: 1.0,
                    oblique: 0.0,
                    backward: false,
                    upside_down: false,
                    style: "Standard".to_owned(),
                },
                formatted: None,
                hidden: false,
                layer: LayerId(0),
                style: Style::BLOCK,
                source: Ref::at_record(100),
            },
            prompt: "図面番号".to_owned(),
            constant: false,
            verify: false,
            preset: false,
        }],
        anonymous: false,
        external: None,
        source: Ref::at_record(99),
    });
    drawing.title_blocks.push(TitleBlock {
        items: vec![
            TitleItem {
                key: Some("construction_name".into()),
                name: "工事名".to_owned(),
                value: "道路改良工事".to_owned(),
                display: Vec::new(),
            },
            TitleItem {
                key: Some("scale".into()),
                name: "尺度".to_owned(),
                value: String::new(),
                display: Vec::new(),
            },
        ],
        source: Ref::at_record(200).with_key(Key::Instance(10)),
    });

    let out = run_extract(
        &drawing,
        TargetPlace::Sheet(SheetId(0)),
        &ExtractOptions::default(),
    )
    .unwrap();
    assert!(out.issues.is_empty(), "issues: {:?}", out.issues);
    assert_eq!(out.outer_frame, Bbox::new(10.0, 10.0, 410.0, 287.0));
    assert_eq!(out.title_blocks.len(), 3);

    // 1. SXF 属性
    let sxf = &out.title_blocks[0];
    assert_eq!(sxf.kind, ExtractedTitleBlockKind::SxfAttribute);
    assert_eq!(sxf.items.len(), 2);
    assert_eq!(sxf.items[0].key.as_deref(), Some("construction_name"));
    assert_eq!(sxf.items[0].label, "工事名");
    assert_eq!(sxf.items[0].value, "道路改良工事");
    assert_eq!(sxf.items[1].value, "");

    // 2. ATTRIB 記号属性
    let sym = &out.title_blocks[1];
    assert_eq!(sym.kind, ExtractedTitleBlockKind::SymbolAttribute);
    assert_eq!(sym.id.as_deref(), Some("sheet/0/h40"));
    assert_eq!(sym.symbol_name.as_deref(), Some("TITLE_BLK"));
    assert_eq!(sym.items[0].label, "DWG_NO");
    assert_eq!(sym.items[0].prompt.as_deref(), Some("図面番号"));
    assert_eq!(sym.items[0].value, "A-101");
    assert_eq!(sym.items[0].sources, vec![handle_ref(13, 0x41)]);

    // 3. 罫線表題欄（外枠の右下）
    let ruled = &out.title_blocks[2];
    assert_eq!(ruled.kind, ExtractedTitleBlockKind::Ruled);
    assert_eq!(ruled.anchor, Some(TitleBlockAnchor::BottomRight));
    assert_eq!(ruled.table_index, Some(0));
    assert_eq!(ruled.items.len(), 2);
    assert_eq!(
        (ruled.items[0].label.as_str(), ruled.items[0].value.as_str()),
        ("図面名", "平面図")
    );
    assert_eq!(
        (ruled.items[1].label.as_str(), ruled.items[1].value.as_str()),
        ("尺度", "")
    );
}

/// 異常系: 斜め線・内部隙間・角の隙間・重なり・曖昧な L 字結合・文字の境界跨ぎ・枠外文字を診断し、誤結合しない。
#[test]
fn anomalies_report_diagnostics_without_silent_mismerge() {
    // 1) 斜め線がセルを斜めに横切る
    {
        let elements = vec![
            line_m(1, 0x10, 0.0, 0.0, 40.0, 0.0),
            line_m(2, 0x11, 0.0, 10.0, 40.0, 10.0),
            line_m(3, 0x12, 0.0, 0.0, 0.0, 10.0),
            line_m(4, 0x13, 20.0, 0.0, 20.0, 10.0),
            line_m(5, 0x14, 40.0, 0.0, 40.0, 10.0),
            // 斜め線
            line_m(6, 0x15, 0.0, 10.0, 20.0, 0.0),
        ];
        let out = run_extract(
            &model_drawing(elements),
            TargetPlace::Space(SpaceId(0)),
            &ExtractOptions::default(),
        )
        .unwrap();
        assert!(out.issues.iter().any(|i| {
            i.reason == IssueReason::DiagonalLine
                && i.element_id == "space/0/h15"
                && i.source == handle_ref(6, 0x15)
        }));
    }

    // 2) 内部の仕切り線に隙間がある（y=0..8 で止まり y=10 に届かない）→ 黙って col_span=2 に誤結合しない
    {
        let elements = vec![
            line_m(1, 0x20, 0.0, 0.0, 40.0, 0.0),
            line_m(2, 0x21, 0.0, 10.0, 40.0, 10.0),
            line_m(3, 0x22, 0.0, 20.0, 40.0, 20.0),
            line_m(4, 0x23, 0.0, 0.0, 0.0, 20.0),
            line_m(5, 0x24, 40.0, 0.0, 40.0, 20.0),
            // 上段は完全に仕切るが、下段は y=2..10 で隙間あり
            line_m(6, 0x25, 20.0, 2.0, 20.0, 20.0),
        ];
        let out = run_extract(
            &model_drawing(elements),
            TargetPlace::Space(SpaceId(0)),
            &ExtractOptions::default(),
        )
        .unwrap();
        assert!(
            out.tables.is_empty(),
            "broken divider must not be silently merged"
        );
        assert!(
            out.issues
                .iter()
                .any(|i| { i.reason == IssueReason::LineGap && i.element_id == "space/0/h25" })
        );
    }

    // 3) 角に隙間がある（右辺が y=2..20 で底辺 y=0 に届かない）
    {
        let elements = vec![
            line_m(1, 0x30, 0.0, 0.0, 40.0, 0.0),
            line_m(2, 0x31, 0.0, 10.0, 40.0, 10.0),
            line_m(3, 0x32, 0.0, 20.0, 40.0, 20.0),
            line_m(4, 0x33, 0.0, 0.0, 0.0, 20.0),
            line_m(5, 0x34, 20.0, 0.0, 20.0, 20.0),
            line_m(6, 0x35, 40.0, 2.0, 40.0, 20.0),
        ];
        let out = run_extract(
            &model_drawing(elements),
            TargetPlace::Space(SpaceId(0)),
            &ExtractOptions::default(),
        )
        .unwrap();
        assert!(
            out.tables.is_empty(),
            "open corner must not emit complete table"
        );
        assert!(
            out.issues
                .iter()
                .any(|i| { i.reason == IssueReason::LineGap && i.element_id == "space/0/h35" })
        );
    }

    // 4) 同一罫線上の重なり
    {
        let elements = vec![
            line_m(1, 0x40, 0.0, 0.0, 40.0, 0.0),
            line_m(2, 0x41, 10.0, 0.0, 30.0, 0.0), // 重なり
            line_m(3, 0x42, 0.0, 10.0, 40.0, 10.0),
            line_m(4, 0x43, 0.0, 0.0, 0.0, 10.0),
            line_m(5, 0x44, 20.0, 0.0, 20.0, 10.0),
            line_m(6, 0x45, 40.0, 0.0, 40.0, 10.0),
        ];
        let out = run_extract(
            &model_drawing(elements),
            TargetPlace::Space(SpaceId(0)),
            &ExtractOptions::default(),
        )
        .unwrap();
        assert!(out.issues.iter().any(|i| {
            i.reason == IssueReason::OverlappingLines && i.element_id == "space/0/h41"
        }));
    }

    // 5) 非矩形 L 字セル（曖昧なセル結合）
    {
        let elements = vec![
            line_m(1, 0x50, 0.0, 0.0, 40.0, 0.0),
            line_m(2, 0x51, 0.0, 20.0, 40.0, 20.0),
            line_m(3, 0x52, 0.0, 0.0, 0.0, 20.0),
            line_m(4, 0x53, 40.0, 0.0, 40.0, 20.0),
            // 右上 1 セルだけ区切る → 残り 3 セルが L 字
            line_m(5, 0x54, 20.0, 10.0, 40.0, 10.0),
            line_m(6, 0x55, 20.0, 10.0, 20.0, 20.0),
        ];
        let out = run_extract(
            &model_drawing(elements),
            TargetPlace::Space(SpaceId(0)),
            &ExtractOptions::default(),
        )
        .unwrap();
        assert!(
            out.tables.is_empty(),
            "L-shaped face must not be mis-merged"
        );
        assert!(
            out.issues
                .iter()
                .any(|i| i.reason == IssueReason::AmbiguousMerge)
        );
    }

    // 6) 文字の境界跨ぎ（アンカーが境界上、Between 跨ぎ、FormattedText 枠幅跨ぎ）と枠外文字
    {
        let between_text = Element {
            source: handle_ref(10, 0x67),
            layer: LayerId(0),
            style: Style::BLOCK,
            shape: Shape::Text(Text {
                content: "跨ぎBetween".to_owned(),
                height: Height {
                    value: ml(2.0),
                    meaning: HeightMeaning::Frame,
                },
                placement: Placement::Between {
                    first: mp(15.0, 5.0),
                    second: mp(25.0, 5.0),
                    fit: Fit::Fit,
                },
                rotation: 0.0,
                width_factor: 1.0,
                oblique: 0.0,
                backward: false,
                upside_down: false,
                style: "Standard".to_owned(),
            }),
        };
        let wide_mtext = Element {
            source: handle_ref(11, 0x68),
            layer: LayerId(0),
            style: Style::BLOCK,
            shape: Shape::Formatted(FormattedText {
                content: "跨ぎMTEXT".to_owned(),
                spans: Vec::new(),
                height: Height {
                    value: ml(2.0),
                    meaning: HeightMeaning::Frame,
                },
                point: mp(12.0, 5.0),
                horizontal: Horizontal::Left,
                vertical: Vertical::Middle,
                rotation: Rotation::Angle(0.0),
                width: Some(ml(15.0)), // x=12..27 で x=20 を跨ぐ
                frame_height: Some(ml(3.0)),
                flow: Flow::LeftToRight,
                line_spacing: LineSpacing {
                    factor: 1.0,
                    exact: false,
                },
                background: None,
                style: "Standard".to_owned(),
            }),
        };
        let elements = vec![
            line_m(1, 0x60, 0.0, 0.0, 40.0, 0.0),
            line_m(2, 0x61, 0.0, 10.0, 40.0, 10.0),
            line_m(3, 0x62, 0.0, 0.0, 0.0, 10.0),
            line_m(4, 0x63, 20.0, 0.0, 20.0, 10.0),
            line_m(5, 0x64, 40.0, 0.0, 40.0, 10.0),
            text_m(6, 0x65, 20.0, 5.0, 2.0, "線上文字"), // 境界 x=20 上
            between_text,
            wide_mtext,
            text_m(12, 0x69, 43.0, 5.0, 2.0, "枠外"), // 表の右 3mm 外（枠外文字）
        ];
        let out = run_extract(
            &model_drawing(elements),
            TargetPlace::Space(SpaceId(0)),
            &ExtractOptions::default(),
        )
        .unwrap();
        assert_eq!(out.tables.len(), 1);
        // どの境界跨ぎ文字もセルへ誤って入っていない
        assert_eq!(out.tables[0].cells[0].text, "");
        assert_eq!(out.tables[0].cells[1].text, "");
        for id in ["space/0/h65", "space/0/h67", "space/0/h68"] {
            assert!(
                out.issues.iter().any(|i| {
                    i.reason == IssueReason::TextCrossingBoundary && i.element_id == id
                }),
                "missing TextCrossingBoundary for {id}: {:?}",
                out.issues
            );
        }
        assert!(out.issues.iter().any(|i| {
            i.reason == IssueReason::TextOutsideFrame && i.element_id == "space/0/h69"
        }));
    }
}

/// 共有予算（Work・DecodedBytes・Elements・Segments）と中断の原子性を確かめる。
#[test]
fn budget_and_cancellation_are_atomic() {
    let elements = vec![
        line_m(1, 0x10, 0.0, 0.0, 40.0, 0.0),
        line_m(2, 0x11, 0.0, 10.0, 40.0, 10.0),
        line_m(3, 0x12, 0.0, 20.0, 40.0, 20.0),
        line_m(4, 0x13, 0.0, 0.0, 0.0, 20.0),
        line_m(5, 0x14, 20.0, 0.0, 20.0, 20.0),
        line_m(6, 0x15, 40.0, 0.0, 40.0, 20.0),
        text_m(7, 0x16, 10.0, 15.0, 2.5, "A"),
        text_m(8, 0x17, 30.0, 15.0, 2.5, "B"),
        text_m(9, 0x18, 10.0, 5.0, 2.5, "C"),
        text_m(10, 0x19, 30.0, 5.0, 2.5, "D"),
    ];
    let drawing = model_drawing(elements);
    let opts = ExtractOptions::default();

    let mut full_budget = Budget::default();
    let mut full_diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut full_budget, &mut full_diag, &cancel);
    let baseline = extract(&drawing, TargetPlace::Space(SpaceId(0)), &opts, &mut cx).unwrap();
    assert_eq!(baseline.tables.len(), 1);

    for kind in [
        Kind::Work,
        Kind::DecodedBytes,
        Kind::Elements,
        Kind::Segments,
    ] {
        let used = full_budget.used(kind);
        assert!(used > 0, "kind {kind:?} should have non-zero usage");
        // 上限 used - 1 で停止し、上限 used で成功する
        for (limit, expect_ok) in [(used - 1, false), (used, true)] {
            let mut b = Budget::new(Limits::default().with(kind, Limit::Finite(limit)));
            let mut d = Diagnostics::new();
            let c = CancelToken::new();
            let mut cx = Cx::new(&mut b, &mut d, &c);
            let res = extract(&drawing, TargetPlace::Space(SpaceId(0)), &opts, &mut cx);
            assert_eq!(res.is_ok(), expect_ok, "kind={kind:?}, limit={limit}");
            assert!(
                d.is_empty(),
                "extract must not leave partial diagnostics in Cx"
            );
            if !expect_ok {
                assert!(matches!(res, Err(ExtractError::Stopped(Stop::Exceeded(_)))));
            }
        }
    }

    // 中断合図
    let cancelled = CancelToken::new();
    cancelled.cancel();
    let mut b = Budget::default();
    let mut d = Diagnostics::new();
    let mut cx = Cx::new(&mut b, &mut d, &cancelled);
    let res = extract(&drawing, TargetPlace::Space(SpaceId(0)), &opts, &mut cx);
    assert!(matches!(res, Err(ExtractError::Stopped(Stop::Cancelled))));
    assert!(d.is_empty());

    // 中断後も同じ図面から正常抽出できる
    let again = run_extract(&drawing, TargetPlace::Space(SpaceId(0)), &opts).unwrap();
    assert_eq!(again, baseline);
}

/// 許容差・範囲・対象空間の不正入力と `resolve_place` を確かめる。
#[test]
fn validates_tolerance_region_and_place() {
    let drawing = model_drawing(Vec::new());
    for bad_tol in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let opts = ExtractOptions {
            tolerance: bad_tol,
            ..ExtractOptions::default()
        };
        assert_eq!(
            run_extract(&drawing, TargetPlace::Space(SpaceId(0)), &opts),
            Err(ExtractError::InvalidTolerance)
        );
    }
    let bad_region = ExtractOptions {
        region: Some(Bbox {
            min_x: 10.0,
            min_y: 0.0,
            max_x: 5.0,
            max_y: 10.0,
        }),
        ..ExtractOptions::default()
    };
    assert_eq!(
        run_extract(&drawing, TargetPlace::Space(SpaceId(0)), &bad_region),
        Err(ExtractError::InvalidRegion)
    );
    assert_eq!(
        run_extract(
            &drawing,
            TargetPlace::Space(SpaceId(9)),
            &ExtractOptions::default()
        ),
        Err(ExtractError::PlaceNotFound)
    );

    let mut b = Budget::default();
    let mut d = Diagnostics::new();
    let c = CancelToken::new();
    let mut cx = Cx::new(&mut b, &mut d, &c);
    assert_eq!(
        resolve_place(&drawing, "space/0", &mut cx).unwrap(),
        Some((
            TargetPlace::Space(SpaceId(0)),
            "space/0".to_owned(),
            Unit::Millimeter
        ))
    );
    assert_eq!(resolve_place(&drawing, "sheet/0", &mut cx).unwrap(), None);
    assert_eq!(DEFAULT_TOLERANCE, 0.001);
}

/// 極端な座標の外れ値が混在していてもパニックせず、正常な表を抽出して外れ値だけ診断する。
#[test]
fn extreme_outlier_coordinates_do_not_poison_normal_table() {
    let elements = vec![
        line_m(1, 0x10, 0.0, 0.0, 40.0, 0.0),
        line_m(2, 0x11, 0.0, 10.0, 40.0, 10.0),
        line_m(3, 0x12, 0.0, 0.0, 0.0, 10.0),
        line_m(4, 0x13, 20.0, 0.0, 20.0, 10.0),
        line_m(5, 0x14, 40.0, 0.0, 40.0, 10.0),
        line_m(6, 0x15, 1.0e20, 1.0e20, 1.0e20 + 10.0, 1.0e20), // 極端な外れ値
        line_m(7, 0x16, f64::NAN, 0.0, 10.0, 0.0),              // 非有限
    ];
    let out = run_extract(
        &model_drawing(elements),
        TargetPlace::Space(SpaceId(0)),
        &ExtractOptions::default(),
    )
    .unwrap();
    assert_eq!(out.tables.len(), 1);
    assert_eq!((out.tables[0].rows, out.tables[0].columns), (1, 2));
    assert!(
        out.issues
            .iter()
            .any(|i| { i.reason == IssueReason::InvalidGeometry && i.element_id == "space/0/h15" })
    );
    assert!(
        out.issues
            .iter()
            .any(|i| { i.reason == IssueReason::InvalidGeometry && i.element_id == "space/0/h16" })
    );
}

/// セルの辺ごとに 1 本ずつ引いた罫線でも、各セルの罫線は自分の 4 辺の線分だけを持つ
/// （つないだ区間のすべての線分を各セルに配らない）。
#[test]
fn per_edge_lines_give_each_cell_only_its_own_borders() {
    const N: u64 = 3;
    let step = 10.0;
    let mut elements = Vec::new();
    let mut rec = 0_u64;
    let mut next = || {
        rec += 1;
        rec
    };
    for i in 0..=N {
        for j in 0..N {
            let (a, b, c) = (i as f64 * step, j as f64 * step, (j + 1) as f64 * step);
            let r = next();
            elements.push(line_m(r, 0x100 + r, b, a, c, a));
            let r = next();
            elements.push(line_m(r, 0x100 + r, a, b, a, c));
        }
    }
    for row in 0..N {
        for col in 0..N {
            let r = next();
            let x = (col as f64 + 0.5) * step;
            let y = (row as f64 + 0.5) * step;
            elements.push(text_m(r, 0x100 + r, x, y, 3.0, "x"));
        }
    }
    let out = run_extract(
        &model_drawing(elements),
        TargetPlace::Space(SpaceId(0)),
        &ExtractOptions::default(),
    )
    .unwrap();
    assert_eq!(out.tables.len(), 1);
    let table = &out.tables[0];
    assert_eq!((table.rows, table.columns), (N as u32, N as u32));
    assert_eq!(table.cells.len(), (N * N) as usize);
    for cell in &table.cells {
        assert_eq!(
            cell.border_element_ids.len(),
            4,
            "cell ({}, {}): {:?}",
            cell.row,
            cell.column,
            cell.border_element_ids
        );
    }
}

/// 64 バイト変異テスト: `binary` シリアライズ済み図面を 1 バイトずつ反転してもパニックせず決定的に動く。
#[cfg(feature = "binary")]
#[test]
fn sixty_four_byte_mutation_never_panics_and_is_deterministic() {
    use zumen_drawing::binary;

    let elements = vec![
        line_m(1, 0x10, 0.0, 0.0, 40.0, 0.0),
        line_m(2, 0x11, 0.0, 10.0, 40.0, 10.0),
        line_m(3, 0x12, 0.0, 0.0, 0.0, 10.0),
        line_m(4, 0x13, 20.0, 0.0, 20.0, 10.0),
        line_m(5, 0x14, 40.0, 0.0, 40.0, 10.0),
        text_m(6, 0x15, 10.0, 5.0, 2.5, "A"),
        text_m(7, 0x16, 30.0, 5.0, 2.5, "B"),
    ];
    let drawing = model_drawing(elements);
    let source = binary::Source {
        format: "test".to_owned(),
        family: "drawing".to_owned(),
        hash: zumen_drawing::Hash([0x11; 16]),
    };
    let mut b = Budget::default();
    let mut d = Diagnostics::new();
    let c = CancelToken::new();
    let raw = binary::write(&source, &drawing, &mut Cx::new(&mut b, &mut d, &c)).unwrap();

    let step = (raw.len() / 64).max(1);
    let opts = ExtractOptions::default();
    let small_limits = Limits::default()
        .with(Kind::Work, Limit::Finite(100_000))
        .with(Kind::DecodedBytes, Limit::Finite(1_048_576))
        .with(Kind::Elements, Limit::Finite(10_000))
        .with(Kind::Segments, Limit::Finite(10_000));

    for k in 0..64 {
        let pos = (k * step) % raw.len();
        let mut mutated = raw.clone();
        mutated[pos] ^= 0x5A;

        let run_once = |bytes: &[u8]| {
            let mut b = Budget::new(small_limits);
            let mut d = Diagnostics::new();
            let c = CancelToken::new();
            let mut cx = Cx::new(&mut b, &mut d, &c);
            let Ok((_, doc)) = binary::read(bytes, &mut cx) else {
                return None;
            };
            let target = if let Some(s) = doc.spaces.first() {
                TargetPlace::Space(s.id)
            } else {
                let sh = doc.sheets.first()?;
                TargetPlace::Sheet(sh.id)
            };
            Some(extract(&doc, target, &opts, &mut cx))
        };

        let first = run_once(&mutated);
        let second = run_once(&mutated);
        assert_eq!(
            first, second,
            "mutation at byte {pos} must be deterministic"
        );
    }
}

/// 2 行横長の用紙下辺表題欄・単独罫線表題欄のコロン記法・曖昧なスパン不一致・複数文字セル結合・重なり表・許容差境界を確かめる。
#[test]
fn title_block_strip_multiline_cells_tolerance_and_overlapping_tables() {
    // 1) 2 行横長の用紙下辺表題欄（上段=見出し、下段=値）
    {
        let elements = vec![
            line_p(1, 0x10, 10.0, 10.0, 410.0, 10.0),
            line_p(2, 0x11, 10.0, 20.0, 410.0, 20.0),
            line_p(3, 0x12, 10.0, 30.0, 410.0, 30.0),
            line_p(4, 0x13, 10.0, 10.0, 10.0, 30.0),
            line_p(5, 0x14, 210.0, 10.0, 210.0, 30.0),
            line_p(6, 0x15, 410.0, 10.0, 410.0, 30.0),
            text_p(7, 0x16, 110.0, 25.0, 3.0, "図面名"),
            text_p(8, 0x17, 310.0, 25.0, 3.0, "図面番号"),
            text_p(9, 0x18, 110.0, 15.0, 3.0, "詳細図"),
            text_p(10, 0x19, 310.0, 15.0, 3.0, "S-02"),
        ];
        let out = run_extract(
            &sheet_drawing(Some([420.0, 297.0]), elements),
            TargetPlace::Sheet(SheetId(0)),
            &ExtractOptions::default(),
        )
        .unwrap();
        assert!(out.issues.is_empty());
        assert_eq!(out.title_blocks.len(), 1);
        assert_eq!(out.title_blocks[0].anchor, Some(TitleBlockAnchor::Bottom));
        let pairs: Vec<_> = out.title_blocks[0]
            .items
            .iter()
            .map(|i| (i.label.as_str(), i.value.as_str()))
            .collect();
        assert_eq!(pairs, vec![("図面名", "詳細図"), ("図面番号", "S-02")]);
    }

    // 2) 同一セル内の複数行文字結合・インラインコロン表題欄・曖昧な行スパン不一致
    {
        // x=[0, 30, 80], y=[0, 10, 20, 30]
        // 行0: [0..30]="図面名", 行0..1 の右列 [30..80] が 2行結合（row_span=2）→ 行0・行1のラベルとスパン不一致で AmbiguousTitleItem
        // 行2: [0..30]="尺度: 1:100", [30..80]="1行目" + "2行目"（縦に2文字）
        let elements = vec![
            line_m(1, 0x20, 0.0, 0.0, 80.0, 0.0),
            line_m(2, 0x21, 0.0, 10.0, 80.0, 10.0),
            line_m(3, 0x22, 0.0, 20.0, 30.0, 20.0),
            line_m(4, 0x23, 0.0, 30.0, 80.0, 30.0),
            line_m(5, 0x24, 0.0, 0.0, 0.0, 30.0),
            line_m(6, 0x25, 30.0, 0.0, 30.0, 30.0),
            line_m(7, 0x26, 80.0, 0.0, 80.0, 30.0),
            text_m(8, 0x27, 15.0, 25.0, 2.5, "図面名"),
            text_m(9, 0x28, 15.0, 15.0, 2.5, "工事名"),
            text_m(10, 0x29, 55.0, 20.0, 2.5, "共有値"),
            text_m(11, 0x2A, 15.0, 5.0, 2.5, "尺度: 1:100"),
            text_m(12, 0x2B, 55.0, 7.0, 2.0, "上段"),
            text_m(13, 0x2C, 55.0, 3.0, 2.0, "下段"),
        ];
        let out = run_extract(
            &model_drawing(elements),
            TargetPlace::Space(SpaceId(0)),
            &ExtractOptions::default(),
        )
        .unwrap();
        assert_eq!(out.tables.len(), 1);
        assert_eq!(out.tables[0].cells.last().unwrap().text, "上段\n下段");
        assert_eq!(out.title_blocks.len(), 1);
        assert!(
            out.title_blocks[0]
                .items
                .iter()
                .any(|i| { i.label == "尺度" && i.value == "1:100" })
        );
        assert!(
            out.issues
                .iter()
                .any(|i| i.reason == IssueReason::AmbiguousTitleItem)
        );
    }

    // 3) 許容差内（0.005 <= 0.01）の微小ずれは整列し、許容差外（0.05 > 0.01）は黙って繋がない
    {
        let elements = vec![
            line_m(1, 0x30, 0.0, 0.0, 40.0, 0.004),
            line_m(2, 0x31, 0.0, 10.0, 40.0, 10.0),
            line_m(3, 0x32, 0.0, 0.0, 0.0, 10.0),
            line_m(4, 0x33, 20.0, 0.0, 20.0, 10.0),
            line_m(5, 0x34, 40.0, 0.0, 40.0, 10.0),
        ];
        let loose = ExtractOptions {
            tolerance: 0.01,
            ..ExtractOptions::default()
        };
        let tight = ExtractOptions {
            tolerance: 0.001,
            ..ExtractOptions::default()
        };
        let out_loose = run_extract(
            &model_drawing(elements.clone()),
            TargetPlace::Space(SpaceId(0)),
            &loose,
        )
        .unwrap();
        assert_eq!(out_loose.tables.len(), 1);
        assert!(out_loose.issues.is_empty());

        let out_tight = run_extract(
            &model_drawing(elements),
            TargetPlace::Space(SpaceId(0)),
            &tight,
        )
        .unwrap();
        assert!(out_tight.tables.is_empty());
        assert!(
            out_tight
                .issues
                .iter()
                .any(|i| i.reason == IssueReason::DiagonalLine)
        );
    }

    // 4) 文字の縦方向高さが水平罫線を跨ぐケース + 同一直線上の隙間
    {
        let elements = vec![
            line_m(1, 0x40, 0.0, 0.0, 40.0, 0.0),
            line_m(2, 0x41, 0.0, 10.0, 40.0, 10.0),
            line_m(3, 0x42, 0.0, 0.0, 0.0, 10.0),
            line_m(4, 0x43, 20.0, 0.0, 20.0, 10.0),
            line_m(5, 0x44, 40.0, 0.0, 40.0, 10.0),
            // y=8, height=6 (Middle → y=5..11 で上辺 y=10 を跨ぐ)
            text_m(6, 0x45, 10.0, 8.0, 6.0, "縦跨ぎ"),
        ];
        let out = run_extract(
            &model_drawing(elements),
            TargetPlace::Space(SpaceId(0)),
            &ExtractOptions::default(),
        )
        .unwrap();
        assert_eq!(out.tables.len(), 1);
        assert_eq!(out.tables[0].cells[0].text, "");
        assert!(out.issues.iter().any(|i| {
            i.reason == IssueReason::TextCrossingBoundary && i.element_id == "space/0/h45"
        }));
    }

    // 5) 空間的に重なる 2 つの表（Explicit と Ruled）を OverlappingTables で診断する
    {
        let acad_table = Element {
            source: handle_ref(1, 0x50),
            layer: LayerId(0),
            style: Style::BLOCK,
            shape: Shape::Table(Table {
                position: mp(10.0, 15.0),
                direction: [1.0, 0.0],
                row_heights: vec![ml(10.0)],
                column_widths: vec![ml(20.0)],
                cells: vec![Cell {
                    content: CellContent::Empty,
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
        };
        let elements = vec![
            acad_table,
            line_m(2, 0x51, 0.0, 0.0, 40.0, 0.0),
            line_m(3, 0x52, 0.0, 10.0, 40.0, 10.0),
            line_m(4, 0x53, 0.0, 0.0, 0.0, 10.0),
            line_m(5, 0x54, 20.0, 0.0, 20.0, 10.0),
            line_m(6, 0x55, 40.0, 0.0, 40.0, 10.0),
        ];
        let out = run_extract(
            &model_drawing(elements),
            TargetPlace::Space(SpaceId(0)),
            &ExtractOptions::default(),
        )
        .unwrap();
        assert_eq!(out.tables.len(), 2);
        assert!(
            out.issues
                .iter()
                .any(|i| i.reason == IssueReason::OverlappingTables)
        );
    }
}
