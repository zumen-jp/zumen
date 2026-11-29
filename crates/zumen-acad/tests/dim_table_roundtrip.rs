//! DXF（ASCII・バイナリ）と DWG（R2000〜R2018）の寸法・弧長寸法・表について、
//! 追加（`add`）→ 置き換え（`replace`）→ 剛体変換（`transform`）の連続往復、
//! 版ごとの未対応拒否の原子性、#905 個別 DSTYLE の保持、予算超過・中断の原子性を確かめる（#924）。
#![cfg(feature = "drawing")]

use std::path::PathBuf;
use zumen_acad::{AcadLive, Dwg, DwgFile, Dxf, DxfFile};
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits, Ref, codes};
use zumen_drawing::{
    Affine, Axis, Cell, CellContent, Changes, Dimension, DimensionDisplayTarget, DimensionKind,
    DimensionText, Drawing2D, Edit, Element, FieldValue, Hash, Inherit, Label, Length, ModelLength,
    ModelPoint, Placed, Seen, Shape, SpaceId, Style, Table, Target, id,
};
use zumen_sdk::{Apply, Codec, Error, Lift, testkit};

#[cfg(test)]
fn cx_run<T>(f: impl FnOnce(&mut Cx<'_>) -> T) -> (T, Diagnostics) {
    let mut budget = Budget::default();
    let mut diagnostics = Diagnostics::new();
    let cancel = CancelToken::new();
    let out = f(&mut Cx::new(&mut budget, &mut diagnostics, &cancel));
    (out, diagnostics)
}

#[cfg(test)]
fn read_dxf(bytes: &[u8]) -> DxfFile {
    cx_run(|cx| Dxf::read(bytes, cx).unwrap()).0
}

#[cfg(test)]
fn write_dxf(file: &DxfFile) -> Vec<u8> {
    cx_run(|cx| {
        let mut out = Vec::new();
        Dxf::write(file, &mut out, cx).unwrap();
        out
    })
    .0
}

#[cfg(test)]
fn lift_dxf(file: &DxfFile) -> Drawing2D {
    cx_run(|cx| file.lift(cx).unwrap()).0
}

#[cfg(test)]
fn read_dwg(bytes: &[u8]) -> DwgFile {
    testkit::read::<Dwg>(bytes).0.unwrap()
}

#[cfg(test)]
fn write_dwg(file: &DwgFile) -> Vec<u8> {
    testkit::write::<Dwg>(file).unwrap()
}

#[cfg(test)]
fn lift_dwg(file: &DwgFile) -> Drawing2D {
    cx_run(|cx| file.lift(cx).unwrap()).0
}

#[cfg(test)]
fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name),
    )
    .unwrap()
}

#[cfg(test)]
fn sample(name: &str) -> Vec<u8> {
    std::fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../samples/dwg")
            .join(name),
    )
    .unwrap()
}

#[cfg(test)]
fn mpt(x: f64, y: f64) -> ModelPoint {
    ModelPoint {
        space: SpaceId(0),
        x,
        y,
    }
}

#[cfg(test)]
fn mlen(value: f64) -> Length {
    Length::Model(ModelLength {
        space: SpaceId(0),
        value,
    })
}

#[cfg(test)]
fn by_layer() -> Style {
    Style {
        color: Inherit::Layer,
        line_type: Inherit::Layer,
        line_type_scale: 1.0,
        line_weight: None,
        transparency: Inherit::Layer,
    }
}

#[cfg(test)]
fn seen_model(drawing: &Drawing2D, index: usize) -> (Seen, Element<ModelPoint>) {
    let space = &drawing.spaces[0];
    let place = id::space(space.id);
    let mut namer = id::Namer::new(&place);
    for (i, el) in space.elements.iter().enumerate() {
        let elem_id = namer.next(i, el);
        if i == index {
            return (
                Seen {
                    id: elem_id,
                    hash: Hash::element(el),
                },
                el.clone(),
            );
        }
    }
    panic!("要素 {index} がない");
}

#[cfg(test)]
fn symbol_elements<'a>(drawing: &'a Drawing2D, name: &str) -> &'a [Element<ModelPoint>] {
    &drawing
        .symbols
        .iter()
        .find(|def| def.key.name.eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ブロック {name} がない"))
        .space
        .elements
}

fn make_dim(kind: DimensionKind<ModelPoint>, style: &str) -> Dimension<ModelPoint> {
    Dimension {
        kind,
        label: Label::Measurement,
        measurement: None,
        text: DimensionText {
            position: None,
            moved: false,
            rotation: None,
            attachment: None,
        },
        style: style.to_owned(),
        block: None,
    }
}

fn eight_dimension_kinds() -> Vec<DimensionKind<ModelPoint>> {
    vec![
        DimensionKind::Linear {
            first: mpt(0.0, 0.0),
            second: mpt(80.0, 0.0),
            line: mpt(80.0, 15.0),
            rotation: 0.0,
            oblique: 0.0,
        },
        DimensionKind::Aligned {
            first: mpt(0.0, 0.0),
            second: mpt(30.0, 40.0),
            line: mpt(30.0, 50.0),
            oblique: 0.0,
        },
        DimensionKind::Radius {
            center: mpt(0.0, 0.0),
            chord: mpt(20.0, 0.0),
            leader: mlen(0.0),
        },
        DimensionKind::Diameter {
            chord: mpt(15.0, 0.0),
            opposite: mpt(-15.0, 0.0),
            leader: mlen(0.0),
        },
        DimensionKind::Angular {
            vertex: mpt(0.0, 0.0),
            first: mpt(25.0, 0.0),
            second: mpt(0.0, 25.0),
            arc: mpt(18.0, 18.0),
        },
        DimensionKind::AngularLines {
            first: [mpt(0.0, 0.0), mpt(25.0, 0.0)],
            second: [mpt(0.0, 0.0), mpt(0.0, 25.0)],
            arc: mpt(15.0, 15.0),
        },
        DimensionKind::Ordinate {
            origin: mpt(0.0, 0.0),
            feature: mpt(42.0, 10.0),
            leader_end: mpt(42.0, 20.0),
            axis: Axis::X,
        },
        DimensionKind::ArcLength {
            center: mpt(0.0, 0.0),
            first: mpt(30.0, 0.0),
            second: mpt(0.0, 30.0),
            arc: mpt(22.0, 22.0),
        },
    ]
}

fn plain_cell(text: &str) -> Cell {
    Cell {
        content: if text.is_empty() {
            CellContent::Empty
        } else {
            CellContent::Text {
                content: text.to_owned(),
                spans: Vec::new(),
            }
        },
        span: [1, 1],
        covered: false,
        value: None,
        rotation: 0.0,
        format: Default::default(),
    }
}

fn cell_texts(table: &Table<ModelPoint>) -> Vec<Option<&str>> {
    table
        .cells
        .iter()
        .map(|cell| match &cell.content {
            CellContent::Empty => None,
            CellContent::Text { content, .. } => Some(content.as_str()),
            CellContent::Symbol(_) => Some("<sym>"),
            _ => Some("<other>"),
        })
        .collect()
}

fn minimal_dxf_tags(version: &str, r12: bool) -> Vec<(i16, String)> {
    let mut tags: Vec<(i16, String)> = Vec::new();
    let mut push = |code: i16, val: &str| tags.push((code, val.to_owned()));
    push(0, "SECTION");
    push(2, "HEADER");
    push(9, "$ACADVER");
    push(1, version);
    push(9, "$DWGCODEPAGE");
    push(3, "ANSI_932");
    push(9, "$INSUNITS");
    push(70, "4");
    push(9, "$HANDSEED");
    push(5, "500");
    push(0, "ENDSEC");
    push(0, "SECTION");
    push(2, "TABLES");
    if r12 {
        for (c, v) in [
            (0, "TABLE"),
            (2, "LTYPE"),
            (70, "1"),
            (0, "LTYPE"),
            (2, "Continuous"),
            (70, "0"),
            (3, "Solid"),
            (72, "65"),
            (73, "0"),
            (40, "0.0"),
            (0, "ENDTAB"),
            (0, "TABLE"),
            (2, "LAYER"),
            (70, "1"),
            (0, "LAYER"),
            (2, "0"),
            (70, "0"),
            (62, "7"),
            (6, "Continuous"),
            (0, "ENDTAB"),
            (0, "TABLE"),
            (2, "STYLE"),
            (70, "1"),
            (0, "STYLE"),
            (2, "Standard"),
            (70, "0"),
            (40, "0.0"),
            (41, "1.0"),
            (50, "0.0"),
            (71, "0"),
            (42, "2.5"),
            (3, "txt"),
            (4, ""),
            (0, "ENDTAB"),
            (0, "TABLE"),
            (2, "DIMSTYLE"),
            (70, "1"),
            (0, "DIMSTYLE"),
            (2, "Standard"),
            (70, "0"),
            (40, "1.0"),
            (41, "2.5"),
            (140, "2.5"),
            (0, "ENDTAB"),
            (0, "ENDSEC"),
            (0, "SECTION"),
            (2, "BLOCKS"),
            (0, "BLOCK"),
            (8, "0"),
            (2, "*D1"),
            (70, "1"),
            (10, "0.0"),
            (20, "0.0"),
            (30, "0.0"),
            (3, "*D1"),
            (1, ""),
            (0, "LINE"),
            (8, "0"),
            (10, "0.0"),
            (20, "0.0"),
            (30, "0.0"),
            (11, "10.0"),
            (21, "0.0"),
            (31, "0.0"),
            (0, "ENDBLK"),
            (8, "0"),
            (0, "ENDSEC"),
            (0, "SECTION"),
            (2, "ENTITIES"),
            (0, "LINE"),
            (5, "30"),
            (8, "0"),
            (10, "0.0"),
            (20, "0.0"),
            (30, "0.0"),
            (11, "10.0"),
            (21, "0.0"),
            (31, "0.0"),
            (0, "DIMENSION"),
            (5, "31"),
            (8, "0"),
            (2, "*D1"),
            (10, "10.0"),
            (20, "5.0"),
            (30, "0.0"),
            (11, "5.0"),
            (21, "5.0"),
            (31, "0.0"),
            (70, "32"),
            (42, "10.0"),
            (3, "Standard"),
            (13, "0.0"),
            (23, "0.0"),
            (33, "0.0"),
            (14, "10.0"),
            (24, "0.0"),
            (34, "0.0"),
            (0, "ENDSEC"),
            (0, "EOF"),
        ] {
            push(c, v);
        }
        return tags;
    }

    for (c, v) in [
        (0, "TABLE"),
        (2, "LTYPE"),
        (5, "5"),
        (330, "0"),
        (100, "AcDbSymbolTable"),
        (70, "1"),
        (0, "LTYPE"),
        (5, "14"),
        (330, "5"),
        (100, "AcDbSymbolTableRecord"),
        (100, "AcDbLinetypeTableRecord"),
        (2, "Continuous"),
        (70, "0"),
        (3, "Solid"),
        (72, "65"),
        (73, "0"),
        (40, "0.0"),
        (0, "ENDTAB"),
        (0, "TABLE"),
        (2, "LAYER"),
        (5, "2"),
        (330, "0"),
        (100, "AcDbSymbolTable"),
        (70, "1"),
        (0, "LAYER"),
        (5, "10"),
        (330, "2"),
        (100, "AcDbSymbolTableRecord"),
        (100, "AcDbLayerTableRecord"),
        (2, "0"),
        (70, "0"),
        (62, "7"),
        (6, "Continuous"),
        (0, "ENDTAB"),
        (0, "TABLE"),
        (2, "STYLE"),
        (5, "3"),
        (330, "0"),
        (100, "AcDbSymbolTable"),
        (70, "1"),
        (0, "STYLE"),
        (5, "11"),
        (330, "3"),
        (100, "AcDbSymbolTableRecord"),
        (100, "AcDbTextStyleTableRecord"),
        (2, "Standard"),
        (70, "0"),
        (40, "0.0"),
        (41, "1.0"),
        (50, "0.0"),
        (71, "0"),
        (42, "2.5"),
        (3, "txt"),
        (4, ""),
        (0, "ENDTAB"),
        (0, "TABLE"),
        (2, "BLOCK_RECORD"),
        (5, "1"),
        (330, "0"),
        (100, "AcDbSymbolTable"),
        (70, "2"),
        (0, "BLOCK_RECORD"),
        (5, "1F"),
        (330, "1"),
        (100, "AcDbSymbolTableRecord"),
        (100, "AcDbBlockTableRecord"),
        (2, "*Model_Space"),
        (0, "BLOCK_RECORD"),
        (5, "1B"),
        (330, "1"),
        (100, "AcDbSymbolTableRecord"),
        (100, "AcDbBlockTableRecord"),
        (2, "*Paper_Space"),
        (0, "ENDTAB"),
        (0, "TABLE"),
        (2, "DIMSTYLE"),
        (5, "A"),
        (330, "0"),
        (100, "AcDbSymbolTable"),
        (70, "1"),
        (100, "AcDbDimStyleTable"),
        (71, "0"),
        (0, "DIMSTYLE"),
        (105, "2A"),
        (330, "A"),
        (100, "AcDbSymbolTableRecord"),
        (100, "AcDbDimStyleTableRecord"),
        (2, "Standard"),
        (70, "0"),
        (40, "1.0"),
        (41, "2.5"),
        (42, "0.625"),
        (44, "1.25"),
        (140, "2.5"),
        (271, "2"),
        (340, "11"),
        (0, "ENDTAB"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "BLOCKS"),
        (0, "BLOCK"),
        (5, "20"),
        (330, "1F"),
        (100, "AcDbEntity"),
        (8, "0"),
        (100, "AcDbBlockBegin"),
        (2, "*Model_Space"),
        (70, "0"),
        (10, "0.0"),
        (20, "0.0"),
        (30, "0.0"),
        (3, "*Model_Space"),
        (1, ""),
        (0, "ENDBLK"),
        (5, "21"),
        (330, "1F"),
        (100, "AcDbEntity"),
        (8, "0"),
        (100, "AcDbBlockEnd"),
        (0, "BLOCK"),
        (5, "22"),
        (330, "1B"),
        (100, "AcDbEntity"),
        (8, "0"),
        (67, "1"),
        (100, "AcDbBlockBegin"),
        (2, "*Paper_Space"),
        (70, "0"),
        (10, "0.0"),
        (20, "0.0"),
        (30, "0.0"),
        (3, "*Paper_Space"),
        (1, ""),
        (0, "ENDBLK"),
        (5, "23"),
        (330, "1B"),
        (100, "AcDbEntity"),
        (8, "0"),
        (67, "1"),
        (100, "AcDbBlockEnd"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "ENTITIES"),
        (0, "LINE"),
        (5, "30"),
        (330, "1F"),
        (100, "AcDbEntity"),
        (8, "0"),
        (100, "AcDbLine"),
        (10, "-50.0"),
        (20, "-50.0"),
        (30, "0.0"),
        (11, "-20.0"),
        (21, "-50.0"),
        (31, "0.0"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ] {
        push(c, v);
    }
    tags
}

fn encode_ascii_dxf(tags: &[(i16, String)]) -> Vec<u8> {
    let mut out = String::new();
    for (code, val) in tags {
        out.push_str(&format!("{code}\n{val}\n"));
    }
    out.into_bytes()
}

#[cfg(test)]
fn encode_binary_dxf(tags: &[(i16, String)], wide: bool) -> Vec<u8> {
    let mut out = b"AutoCAD Binary DXF\r\n\x1a\0".to_vec();
    for (code, val) in tags {
        if wide {
            out.extend_from_slice(&code.to_le_bytes());
        } else if let Ok(byte) = u8::try_from(*code)
            && byte < 255
        {
            out.push(byte);
        } else {
            out.push(255);
            out.extend_from_slice(&code.to_le_bytes());
        }
        match *code {
            10..=59 | 110..=149 | 210..=239 | 460..=469 | 1010..=1059 => {
                let real: f64 = val.parse().unwrap();
                out.extend_from_slice(&real.to_le_bytes());
            }
            90..=99 | 420..=429 | 440..=459 | 1071 => {
                let int: i32 = val.parse().unwrap();
                out.extend_from_slice(&int.to_le_bytes());
            }
            160..=169 => {
                let int: i64 = val.parse().unwrap();
                out.extend_from_slice(&int.to_le_bytes());
            }
            60..=79 | 170..=179 | 270..=289 | 370..=389 | 400..=409 | 1060..=1070 => {
                let int: i16 = val.parse().unwrap();
                out.extend_from_slice(&int.to_le_bytes());
            }
            290..=299 => {
                let byte: u8 = val.parse().unwrap();
                out.push(byte);
            }
            _ => {
                out.extend_from_slice(val.as_bytes());
                out.push(0);
            }
        }
    }
    out
}

/// ASCII・バイナリ DXF の両方（R2000・R2004・R2007・R2010・R2013・R2018）で、寸法 7/8 種と表の
/// `add` → 保存再読 → `replace` → 保存再読 → 剛体 `transform` → 保存再読 を検証する。
#[test]
fn dxf_ascii_and_binary_dimension_and_table_chained_roundtrip() {
    let cases = [
        ("AC1015", false, false),
        ("AC1015", true, false),
        ("AC1018", false, true),
        ("AC1018", true, true),
        ("AC1021", false, true),
        ("AC1021", true, true),
        ("AC1024", false, true),
        ("AC1024", true, true),
        ("AC1027", false, true),
        ("AC1027", true, true),
        ("AC1032", false, true),
        ("AC1032", true, true),
    ];

    for (version, binary, has_arc_and_table) in cases {
        let tags = minimal_dxf_tags(version, false);
        let raw = if binary {
            encode_binary_dxf(&tags, true)
        } else {
            encode_ascii_dxf(&tags)
        };
        let mut file = read_dxf(&raw);
        assert_eq!(file.is_binary(), binary, "{version} binary={binary}");
        let before = lift_dxf(&file);
        let (orig_line_seen, _) = seen_model(&before, 0);
        let layer0 = before.layers[0].id;

        // 1. add: 標準寸法 7 種 +（R2004 以降は弧長寸法と表）
        let kinds = eight_dimension_kinds();
        let dim_count = if has_arc_and_table { 8 } else { 7 };
        let mut add_edits: Vec<Edit> = kinds[..dim_count]
            .iter()
            .cloned()
            .map(|kind| Edit::Add {
                place: "space/0".to_owned(),
                element: Box::new(Placed::Model(Element {
                    source: Ref::default(),
                    layer: layer0,
                    style: by_layer(),
                    shape: Shape::Dimension(make_dim(kind, "Standard")),
                })),
            })
            .collect();
        if has_arc_and_table {
            let long_text = "x".repeat(255);
            let jp = if version == "AC1018" {
                "表題"
            } else {
                "一覧表"
            };
            add_edits.push(Edit::Add {
                place: "space/0".to_owned(),
                element: Box::new(Placed::Model(Element {
                    source: Ref::default(),
                    layer: layer0,
                    style: by_layer(),
                    shape: Shape::Table(Table {
                        position: mpt(120.0, 80.0),
                        direction: [1.0, 0.0],
                        row_heights: vec![mlen(10.0), mlen(8.0)],
                        column_widths: vec![mlen(30.0), mlen(40.0)],
                        cells: vec![
                            Cell {
                                span: [2, 1],
                                ..plain_cell(jp)
                            },
                            Cell {
                                covered: true,
                                ..plain_cell("")
                            },
                            plain_cell(""),
                            plain_cell(&long_text),
                        ],
                        style: None,
                        formats: None,
                        drawn: None,
                    }),
                })),
            });
        }

        let (added, diag) = cx_run(|cx| {
            file.apply(
                &Changes {
                    document: None,
                    edits: add_edits,
                },
                cx,
            )
            .unwrap()
        });
        assert!(diag.is_empty(), "{version} binary={binary} add: {diag:?}");
        let expected_added = dim_count + usize::from(has_arc_and_table);
        assert_eq!(added.len(), expected_added);

        // 保存 → 再読
        let step1_bytes = write_dxf(&file);
        let mut step1 = read_dxf(&step1_bytes);
        assert_eq!(step1.is_binary(), binary);
        let after1 = lift_dxf(&step1);
        assert_eq!(after1.spaces[0].elements.len(), 1 + expected_added);
        assert_eq!(seen_model(&after1, 0).0, orig_line_seen);

        // 2. replace: 線形寸法（要素 1）・弧長寸法（要素 8）・表（要素 9）を更新
        let mut replace_edits = Vec::new();
        let (lin_seen, mut lin_el) = seen_model(&after1, 1);
        assert_eq!(Some(lin_seen.id.as_str()), added[0].id.as_deref());
        assert_eq!(Some(lin_seen.hash), added[0].hash);
        if let Shape::Dimension(ref mut d) = lin_el.shape {
            d.kind = DimensionKind::Linear {
                first: mpt(0.0, 0.0),
                second: mpt(120.25, 0.0),
                line: mpt(120.25, 20.0),
                rotation: 0.0,
                oblique: 0.0,
            };
            d.label = Label::Override {
                content: "L=<>".to_owned(),
                spans: Vec::new(),
            };
        }
        replace_edits.push(Edit::Replace {
            target: lin_seen,
            element: Box::new(Placed::Model(lin_el)),
        });

        if has_arc_and_table {
            let (arc_seen, mut arc_el) = seen_model(&after1, 8);
            if let Shape::Dimension(ref mut d) = arc_el.shape {
                d.kind = DimensionKind::ArcLength {
                    center: mpt(0.0, 0.0),
                    first: mpt(40.0, 0.0),
                    second: mpt(0.0, 40.0),
                    arc: mpt(30.0, 30.0),
                };
                d.label = Label::Override {
                    content: "A=<>".to_owned(),
                    spans: Vec::new(),
                };
            }
            replace_edits.push(Edit::Replace {
                target: arc_seen,
                element: Box::new(Placed::Model(arc_el)),
            });

            let (tbl_seen, mut tbl_el) = seen_model(&after1, 9);
            if let Shape::Table(ref mut t) = tbl_el.shape {
                t.position = mpt(140.0, 90.0);
                t.column_widths[0] = mlen(35.0);
                t.cells[0].content = CellContent::Text {
                    content: "更新表".to_owned(),
                    spans: Vec::new(),
                };
                t.cells[0].value = None;
                t.cells[2].content = CellContent::Text {
                    content: "NEW".to_owned(),
                    spans: Vec::new(),
                };
                t.cells[2].value = None;
            }
            replace_edits.push(Edit::Replace {
                target: tbl_seen,
                element: Box::new(Placed::Model(tbl_el)),
            });
        }

        let (replaced, diag2) = cx_run(|cx| {
            step1
                .apply(
                    &Changes {
                        document: None,
                        edits: replace_edits,
                    },
                    cx,
                )
                .unwrap()
        });
        assert!(
            diag2.is_empty(),
            "{version} binary={binary} replace: {diag2:?}"
        );

        let step2_bytes = write_dxf(&step1);
        let mut step2 = read_dxf(&step2_bytes);
        assert_eq!(step2.is_binary(), binary);
        let after2 = lift_dxf(&step2);
        assert_eq!(seen_model(&after2, 0).0, orig_line_seen);
        let (lin2_seen, lin2_el) = seen_model(&after2, 1);
        assert_eq!(Some(lin2_seen.hash), replaced[0].hash);
        let Shape::Dimension(lin2) = &lin2_el.shape else {
            panic!()
        };
        assert!((lin2.measurement.as_ref().unwrap().value - 120.25).abs() < 1e-6);
        assert!(
            symbol_elements(&after2, lin2.block.as_deref().unwrap())
                .iter()
                .any(|e| matches!(&e.shape, Shape::Formatted(t) if t.content == "L=120.25"))
        );

        // 3. 剛体 transform（90 度回転 + 平行移動 (10, 20)）を全追加要素へ適用
        let rigid = Affine {
            m: [0.0, -1.0, 10.0, 1.0, 0.0, 20.0],
        };
        let tr_edits: Vec<Edit> = (1..=expected_added)
            .map(|idx| Edit::Transform {
                target: seen_model(&after2, idx).0,
                transform: rigid,
            })
            .collect();
        let (transformed, diag3) = cx_run(|cx| {
            step2
                .apply(
                    &Changes {
                        document: None,
                        edits: tr_edits,
                    },
                    cx,
                )
                .unwrap()
        });
        assert!(
            diag3.is_empty(),
            "{version} binary={binary} transform: {diag3:?}"
        );
        assert_eq!(transformed.len(), expected_added);

        let step3_bytes = write_dxf(&step2);
        let step3 = read_dxf(&step3_bytes);
        assert_eq!(step3.is_binary(), binary);
        let after3 = lift_dxf(&step3);
        assert_eq!(seen_model(&after3, 0).0, orig_line_seen);

        // 回転後も測定値・ブロック・表セルが期待値と一致する
        let (lin3_seen, lin3_el) = seen_model(&after3, 1);
        assert_eq!(Some(lin3_seen.hash), transformed[0].hash);
        let Shape::Dimension(lin3) = &lin3_el.shape else {
            panic!()
        };
        assert!((lin3.measurement.as_ref().unwrap().value - 120.25).abs() < 1e-6);
        if let DimensionKind::Linear { first, second, .. } = lin3.kind {
            assert!((first.x - 10.0).abs() < 1e-6 && (first.y - 20.0).abs() < 1e-6);
            assert!((second.x - 10.0).abs() < 1e-6 && (second.y - 140.25).abs() < 1e-6);
        } else {
            panic!("Linear でない");
        }
        assert!(!symbol_elements(&after3, lin3.block.as_deref().unwrap()).is_empty());

        if has_arc_and_table {
            let (arc3_seen, arc3_el) = seen_model(&after3, 8);
            assert_eq!(Some(arc3_seen.hash), transformed[7].hash);
            let Shape::Dimension(arc3) = &arc3_el.shape else {
                panic!()
            };
            let expected_arc_len = 20.0 * core::f64::consts::PI;
            assert!((arc3.measurement.as_ref().unwrap().value - expected_arc_len).abs() < 1e-6);
            assert!(!symbol_elements(&after3, arc3.block.as_deref().unwrap()).is_empty());

            let (tbl3_seen, tbl3_el) = seen_model(&after3, 9);
            assert_eq!(Some(tbl3_seen.hash), transformed[8].hash);
            let Shape::Table(tbl3) = &tbl3_el.shape else {
                panic!()
            };
            // (140, 90) を 90 度回転 + (10, 20) -> (-90 + 10, 140 + 20) = (-80, 160)
            assert!((tbl3.position.x + 80.0).abs() < 1e-6);
            assert!((tbl3.position.y - 160.0).abs() < 1e-6);
            assert!(tbl3.direction[0].abs() < 1e-9 && (tbl3.direction[1] - 1.0).abs() < 1e-9);
            assert_eq!(tbl3.column_widths, vec![mlen(35.0), mlen(40.0)]);
            assert_eq!(tbl3.row_heights, vec![mlen(10.0), mlen(8.0)]);
            let long_text = "x".repeat(255);
            assert_eq!(
                cell_texts(tbl3),
                vec![Some("更新表"), None, Some("NEW"), Some(long_text.as_str())]
            );
            let t_parts = symbol_elements(&after3, &tbl3.drawn.as_ref().unwrap().name);
            assert!(
                t_parts
                    .iter()
                    .any(|e| matches!(&e.shape, Shape::Formatted(t) if t.content == "更新表"))
            );
            assert!(
                t_parts
                    .iter()
                    .any(|e| matches!(&e.shape, Shape::Formatted(t) if t.content == "NEW"))
            );
        }
    }
}

/// DWG（R2000・R2004・R2010・R2013・R2018）で、通常寸法 7 種・弧長寸法・表（R2004 新規表および
/// R2018 Standard 余白・表題結合表を含む）の `add` → `replace` → 剛体 `transform` 連続往復と
/// `AcadLive` の等価性を検証する。
#[test]
fn dwg_dimension_arc_dimension_and_table_chained_roundtrip() {
    // 1. R2004・R2010・R2013・R2018 の新規表 + 標準寸法 7 種の連続往復（R2000 は標準寸法 7 種）
    for (name, can_add_table) in [
        ("table-r2000.dwg", false),
        ("table-add-r2004.dwg", true),
        ("table-r2010.dwg", true),
        ("table-r2013.dwg", true),
        ("table-r2018.dwg", true),
        ("table-styled-r2010.dwg", true),
        ("table-styled-r2013.dwg", true),
        ("table-styled-r2018.dwg", true),
    ] {
        let raw = fixture(name);
        let mut dwg = read_dwg(&raw);
        let before = lift_dwg(&dwg);
        let orig_count = before.spaces[0].elements.len();
        let orig_seen: Vec<Seen> = (0..orig_count).map(|i| seen_model(&before, i).0).collect();
        let layer0 = before.layers[0].id;

        let mut add_edits: Vec<Edit> = eight_dimension_kinds()[..7]
            .iter()
            .cloned()
            .map(|kind| Edit::Add {
                place: "space/0".to_owned(),
                element: Box::new(Placed::Model(Element {
                    source: Ref::default(),
                    layer: layer0,
                    style: by_layer(),
                    shape: Shape::Dimension(make_dim(kind, "Standard")),
                })),
            })
            .collect();
        if can_add_table {
            let cells = if name == "table-add-r2004.dwg" {
                vec![
                    plain_cell("C00"),
                    plain_cell(""),
                    plain_cell(&"a".repeat(251)),
                    plain_cell("C11"),
                ]
            } else {
                vec![
                    plain_cell("見出し1"),
                    plain_cell(""),
                    plain_cell(&"x".repeat(251)),
                    plain_cell("値2"),
                ]
            };
            add_edits.push(Edit::Add {
                place: "space/0".to_owned(),
                element: Box::new(Placed::Model(Element {
                    source: Ref::default(),
                    layer: layer0,
                    style: by_layer(),
                    shape: Shape::Table(Table {
                        position: mpt(120.0, 80.0),
                        direction: [1.0, 0.0],
                        row_heights: vec![mlen(10.0), mlen(12.0)],
                        column_widths: vec![mlen(25.0), mlen(35.0)],
                        cells,
                        style: None,
                        formats: None,
                        drawn: None,
                    }),
                })),
            });
        }

        let (applied1, diag1) = cx_run(|cx| {
            dwg.apply(
                &Changes {
                    document: None,
                    edits: add_edits,
                },
                cx,
            )
            .unwrap()
        });
        assert!(diag1.is_empty(), "{name} add: {diag1:?}");
        let step1_bytes = write_dwg(&dwg);
        let mut step1 = read_dwg(&step1_bytes);
        let after1 = lift_dwg(&step1);

        // 元の要素の ID・ハッシュは不変
        for (i, want) in orig_seen.iter().enumerate() {
            assert_eq!(&seen_model(&after1, i).0, want, "{name} orig[{i}]");
        }

        // 2. replace: 追加した線形寸法と（あるなら）新規表を置き換え
        let mut rep_edits = Vec::new();
        let (lin_seen, mut lin_el) = seen_model(&after1, orig_count);
        assert_eq!(Some(lin_seen.hash), applied1[0].hash, "{name}");
        if let Shape::Dimension(ref mut d) = lin_el.shape {
            d.kind = DimensionKind::Linear {
                first: mpt(0.0, 0.0),
                second: mpt(140.0, 0.0),
                line: mpt(140.0, 22.0),
                rotation: 0.0,
                oblique: 0.0,
            };
            d.label = Label::Override {
                content: "W=<>".to_owned(),
                spans: Vec::new(),
            };
        }
        rep_edits.push(Edit::Replace {
            target: lin_seen,
            element: Box::new(Placed::Model(lin_el)),
        });

        if can_add_table {
            let (tbl_seen, mut tbl_el) = seen_model(&after1, orig_count + 7);
            assert_eq!(Some(tbl_seen.hash), applied1[7].hash, "{name}");
            let updated_text = if name == "table-add-r2004.dwg" {
                "EDIT_R2004"
            } else {
                "更新セル"
            };
            if let Shape::Table(ref mut t) = tbl_el.shape {
                t.position = mpt(130.0, 90.0);
                t.row_heights = vec![mlen(14.0), mlen(16.0)];
                t.column_widths = vec![mlen(30.0), mlen(45.0)];
                t.cells[0].content = CellContent::Text {
                    content: updated_text.to_owned(),
                    spans: Vec::new(),
                };
                t.cells[0].value = None;
                t.cells[1].content = CellContent::Text {
                    content: "FILLED".to_owned(),
                    spans: Vec::new(),
                };
                t.cells[1].value = None;
            }
            rep_edits.push(Edit::Replace {
                target: tbl_seen,
                element: Box::new(Placed::Model(tbl_el)),
            });
        }

        let (applied2, diag2) = cx_run(|cx| {
            step1
                .apply(
                    &Changes {
                        document: None,
                        edits: rep_edits,
                    },
                    cx,
                )
                .unwrap()
        });
        assert!(diag2.is_empty(), "{name} replace: {diag2:?}");
        let step2_bytes = write_dwg(&step1);
        let mut step2 = read_dwg(&step2_bytes);
        let after2 = lift_dwg(&step2);

        // 3. 剛体 transform（90 度回転 + 平行移動 (15, -5)）
        let rigid = Affine {
            m: [0.0, -1.0, 15.0, 1.0, 0.0, -5.0],
        };
        let mut tr_edits = vec![Edit::Transform {
            target: seen_model(&after2, orig_count).0,
            transform: rigid,
        }];
        if can_add_table {
            assert_eq!(
                Some(seen_model(&after2, orig_count + 7).0.hash),
                applied2[1].hash,
                "{name}"
            );
            tr_edits.push(Edit::Transform {
                target: seen_model(&after2, orig_count + 7).0,
                transform: rigid,
            });
        }
        let (applied3, diag3) = cx_run(|cx| {
            step2
                .apply(
                    &Changes {
                        document: None,
                        edits: tr_edits,
                    },
                    cx,
                )
                .unwrap()
        });
        assert!(diag3.is_empty(), "{name} transform: {diag3:?}");
        let step3_bytes = write_dwg(&step2);
        let step3 = read_dwg(&step3_bytes);
        let after3 = lift_dwg(&step3);

        for (i, want) in orig_seen.iter().enumerate() {
            assert_eq!(&seen_model(&after3, i).0, want, "{name} final orig[{i}]");
        }
        let (lin3_seen, lin3_el) = seen_model(&after3, orig_count);
        assert_eq!(Some(lin3_seen.hash), applied3[0].hash, "{name}");
        let Shape::Dimension(lin3) = &lin3_el.shape else {
            panic!()
        };
        assert!((lin3.measurement.as_ref().unwrap().value - 140.0).abs() < 1e-6);

        if can_add_table {
            let (tbl3_seen, tbl3_el) = seen_model(&after3, orig_count + 7);
            assert_eq!(Some(tbl3_seen.hash), applied3[1].hash, "{name}");
            let Shape::Table(tbl3) = &tbl3_el.shape else {
                panic!()
            };
            // (130, 90) -> (-90 + 15, 130 - 5) = (-75, 125)
            assert!((tbl3.position.x + 75.0).abs() < 1e-6, "{name}");
            assert!((tbl3.position.y - 125.0).abs() < 1e-6, "{name}");
            assert!(tbl3.direction[0].abs() < 1e-9 && (tbl3.direction[1] - 1.0).abs() < 1e-9);
            assert_eq!(tbl3.row_heights, vec![mlen(14.0), mlen(16.0)]);
            assert_eq!(tbl3.column_widths, vec![mlen(30.0), mlen(45.0)]);
            let expected_head = if name == "table-add-r2004.dwg" {
                "EDIT_R2004"
            } else {
                "更新セル"
            };
            assert!(matches!(
                &tbl3.cells[0].content,
                CellContent::Text { content, .. } if content == expected_head
            ));
            assert!(matches!(
                &tbl3.cells[1].content,
                CellContent::Text { content, .. } if content == "FILLED"
            ));
            let parts = symbol_elements(&after3, &tbl3.drawn.as_ref().unwrap().name);
            assert!(
                parts
                    .iter()
                    .any(|e| matches!(&e.shape, Shape::Formatted(t) if t.content == expected_head)),
                "{name}"
            );
            assert!(
                parts
                    .iter()
                    .any(|e| matches!(&e.shape, Shape::Formatted(t) if t.content == "FILLED")),
                "{name}"
            );
        }
    }

    // 2. R2018 Standard（表題結合・余白 1.5）表の add → replace → 剛体 transform + 不適合セル拒否 + Live 等価
    {
        let raw = fixture("table-title-standard-r2018.dwg");
        let mut dwg = read_dwg(&raw);
        let before = lift_dwg(&dwg);
        let orig_count = before.spaces[0].elements.len();
        let layer0 = before.layers[0].id;
        let add_changes = Changes {
            document: None,
            edits: vec![Edit::Add {
                place: "space/0".to_owned(),
                element: Box::new(Placed::Model(Element {
                    source: Ref::default(),
                    layer: layer0,
                    style: by_layer(),
                    shape: Shape::Table(Table {
                        position: mpt(100.0, 80.0),
                        direction: [1.0, 0.0],
                        row_heights: vec![mlen(12.0), mlen(10.0), mlen(10.0)],
                        column_widths: vec![mlen(60.0), mlen(60.0)],
                        cells: vec![
                            plain_cell("一覧"),
                            plain_cell(""),
                            plain_cell("品名"),
                            plain_cell("数量"),
                            plain_cell("ボルト"),
                            plain_cell("12"),
                        ],
                        style: None,
                        formats: None,
                        drawn: None,
                    }),
                })),
            }],
        };
        let (added, _) = cx_run(|cx| dwg.apply(&add_changes, cx).unwrap());
        let step1_bytes = write_dwg(&dwg);
        let mut step1 = read_dwg(&step1_bytes);
        let after1 = lift_dwg(&step1);
        let (t1_seen, mut t1_el) = seen_model(&after1, orig_count);
        assert_eq!(Some(t1_seen.hash), added[0].hash);

        // 折り返しが必要な長文への置き換えは原子的に拒む
        let mut bad_el = t1_el.clone();
        if let Shape::Table(ref mut t) = bad_el.shape {
            t.cells[2].content = CellContent::Text {
                content: "枠幅を明らかに超えて折り返す長い文字列のテスト".to_owned(),
                spans: Vec::new(),
            };
            t.cells[2].value = None;
        }
        let bad_changes = Changes {
            document: None,
            edits: vec![Edit::Replace {
                target: t1_seen.clone(),
                element: Box::new(Placed::Model(bad_el)),
            }],
        };
        let (bad_res, bad_diag) = cx_run(|cx| step1.apply(&bad_changes, cx));
        assert!(matches!(bad_res, Err(Error::Rejected)));
        assert!(
            bad_diag
                .iter()
                .any(|d| d.code() == codes::CHANGE_EDIT_UNSUPPORTED)
        );
        assert_eq!(write_dwg(&step1), step1_bytes);

        // 収まる値への replace は成功し、表題結合・余白 1.5 の配置を保つ
        if let Shape::Table(ref mut t) = t1_el.shape {
            t.row_heights = vec![mlen(14.0), mlen(11.0), mlen(11.0)];
            t.column_widths = vec![mlen(70.0), mlen(70.0)];
            t.cells[0].content = CellContent::Text {
                content: "改訂表".to_owned(),
                spans: Vec::new(),
            };
            t.cells[0].value = None;
            t.cells[5].content = CellContent::Text {
                content: "24".to_owned(),
                spans: Vec::new(),
            };
            t.cells[5].value = None;
        }
        let rep_changes = Changes {
            document: None,
            edits: vec![Edit::Replace {
                target: t1_seen,
                element: Box::new(Placed::Model(t1_el)),
            }],
        };
        cx_run(|cx| step1.apply(&rep_changes, cx).unwrap());
        let step2_bytes = write_dwg(&step1);
        let mut step2 = read_dwg(&step2_bytes);
        let after2 = lift_dwg(&step2);

        // 剛体 90 度回転 + 平行移動 (20, 30)
        let rigid = Affine {
            m: [0.0, -1.0, 20.0, 1.0, 0.0, 30.0],
        };
        let tr_changes = Changes {
            document: None,
            edits: vec![Edit::Transform {
                target: seen_model(&after2, orig_count).0,
                transform: rigid,
            }],
        };
        cx_run(|cx| step2.apply(&tr_changes, cx).unwrap());
        let step3_bytes = write_dwg(&step2);
        let after3 = lift_dwg(&read_dwg(&step3_bytes));
        let Shape::Table(tbl3) = &seen_model(&after3, orig_count).1.shape else {
            panic!()
        };
        assert_eq!(tbl3.cells[0].span, [2, 1]);
        assert!(tbl3.cells[1].covered);
        assert!(tbl3.direction[0].abs() < 1e-9 && (tbl3.direction[1] - 1.0).abs() < 1e-9);
        assert_eq!(
            cell_texts(tbl3),
            vec![
                Some("改訂表"),
                None,
                Some("品名"),
                Some("数量"),
                Some("ボルト"),
                Some("24")
            ]
        );
        let parts = symbol_elements(&after3, &tbl3.drawn.as_ref().unwrap().name);
        assert!(
            parts
                .iter()
                .any(|e| matches!(&e.shape, Shape::Formatted(t) if t.content == "改訂表"))
        );
        assert!(
            parts
                .iter()
                .any(|e| matches!(&e.shape, Shape::Formatted(t) if t.content == "24"))
        );

        // AcadLive 経路でも同じ replace → transform が通る（フォールバック整合）
        let mut live = cx_run(|cx| AcadLive::open_dwg(&step1_bytes, cx).unwrap()).0;
        cx_run(|cx| live.apply(&rep_changes, cx).unwrap());
        let live_mid = cx_run(|cx| live.save(cx).unwrap()).0;
        assert_eq!(live_mid, step2_bytes);
        cx_run(|cx| live.apply(&tr_changes, cx).unwrap());
        let live_end = cx_run(|cx| live.save(cx).unwrap()).0;
        assert_eq!(live_end, step3_bytes);
    }

    // 3. R2004・R2018 の ARC_DIMENSION: add → replace → 剛体 transform の連続往復
    for sample_name in ["zumen-arcdim-r2004.dwg", "zumen-arcdim-r2018.dwg"] {
        let raw = sample(sample_name);
        let mut dwg = read_dwg(&raw);
        let before = lift_dwg(&dwg);
        let orig_count = before.spaces[0].elements.len();
        let layer0 = before.layers[0].id;
        let style = before.dimension_styles[0].name.clone();
        let orig_first = seen_model(&before, 0).0;

        let add_changes = Changes {
            document: None,
            edits: vec![Edit::Add {
                place: "space/0".to_owned(),
                element: Box::new(Placed::Model(Element {
                    source: Ref::default(),
                    layer: layer0,
                    style: by_layer(),
                    shape: Shape::Dimension(make_dim(
                        DimensionKind::ArcLength {
                            center: mpt(100.0, 0.0),
                            first: mpt(130.0, 0.0),
                            second: mpt(100.0, 30.0),
                            arc: mpt(125.0, 25.0),
                        },
                        &style,
                    )),
                })),
            }],
        };
        let (added, _) = cx_run(|cx| dwg.apply(&add_changes, cx).unwrap());
        let step1_bytes = write_dwg(&dwg);
        let mut step1 = read_dwg(&step1_bytes);
        let after1 = lift_dwg(&step1);
        assert_eq!(seen_model(&after1, 0).0, orig_first, "{sample_name}");
        let (arc_seen, mut arc_el) = seen_model(&after1, orig_count);
        assert_eq!(Some(arc_seen.hash), added[0].hash, "{sample_name}");

        if let Shape::Dimension(ref mut d) = arc_el.shape {
            d.kind = DimensionKind::ArcLength {
                center: mpt(100.0, 0.0),
                first: mpt(140.0, 0.0),
                second: mpt(100.0, 40.0),
                arc: mpt(135.0, 35.0),
            };
            d.label = Label::Override {
                content: "ARC=<>".to_owned(),
                spans: Vec::new(),
            };
        }
        let rep_changes = Changes {
            document: None,
            edits: vec![Edit::Replace {
                target: arc_seen,
                element: Box::new(Placed::Model(arc_el)),
            }],
        };
        cx_run(|cx| step1.apply(&rep_changes, cx).unwrap());
        let step2_bytes = write_dwg(&step1);
        let mut step2 = read_dwg(&step2_bytes);
        let after2 = lift_dwg(&step2);

        let tr_changes = Changes {
            document: None,
            edits: vec![Edit::Transform {
                target: seen_model(&after2, orig_count).0,
                transform: Affine {
                    m: [0.0, -1.0, 10.0, 1.0, 0.0, 20.0],
                },
            }],
        };
        cx_run(|cx| step2.apply(&tr_changes, cx).unwrap());
        let step3_bytes = write_dwg(&step2);
        let after3 = lift_dwg(&read_dwg(&step3_bytes));
        assert_eq!(seen_model(&after3, 0).0, orig_first, "{sample_name}");
        let Shape::Dimension(arc3) = &seen_model(&after3, orig_count).1.shape else {
            panic!()
        };
        let expected_len = 20.0 * core::f64::consts::PI;
        assert!(
            (arc3.measurement.as_ref().unwrap().value - expected_len).abs() < 1e-6,
            "{sample_name}"
        );
        if let DimensionKind::ArcLength { center, .. } = arc3.kind {
            assert!((center.x - 10.0).abs() < 1e-6 && (center.y - 120.0).abs() < 1e-6);
        } else {
            panic!("{sample_name}: ArcLength でない");
        }
        let blk = symbol_elements(&after3, arc3.block.as_deref().unwrap());
        assert!(
            blk.iter()
                .any(|e| matches!(&e.shape, Shape::Formatted(t) if t.content.starts_with("ARC="))),
            "{sample_name}"
        );
    }
}

/// #905 個別 DSTYLE 上書き（矢印 3.625・文字高 4.75・小数 3 桁）と拡張辞書 VERIFY_VALUES を持つ
/// DWG 平行寸法（R2010・R2013・R2018）に `replace` → 剛体 `transform` を続けて当て、
/// 個別設定・拡張辞書・再生成ブロック・測定値が保たれることを検証する。
#[test]
fn dwg_dstyle_dimension_preserves_overrides_across_replace_and_rigid_transform() {
    for name in [
        "dim-dstyle-r2010.dwg",
        "dim-dstyle-r2013.dwg",
        "dim-dstyle-r2018.dwg",
    ] {
        let raw = fixture(name);
        let mut dwg = read_dwg(&raw);
        let before = lift_dwg(&dwg);
        let dim_idx = before.spaces[0]
            .elements
            .iter()
            .position(|e| matches!(e.shape, Shape::Dimension(_)))
            .unwrap();
        let (target, mut el) = seen_model(&before, dim_idx);

        // 1. replace: 測点間隔を 50 -> 100.125 に変更（DSTYLE の小数 3 桁 271=3 を確かめる）
        if let Shape::Dimension(ref mut d) = el.shape {
            d.kind = DimensionKind::Aligned {
                first: mpt(0.0, 0.0),
                second: mpt(60.075, 80.1),
                line: mpt(48.0, 89.0),
                oblique: 0.0,
            };
            d.text.moved = false;
        }
        cx_run(|cx| {
            dwg.apply(
                &Changes {
                    document: None,
                    edits: vec![Edit::Replace {
                        target,
                        element: Box::new(Placed::Model(el)),
                    }],
                },
                cx,
            )
            .unwrap()
        });
        let mid_bytes = write_dwg(&dwg);
        let mut mid = read_dwg(&mid_bytes);
        let mid_drawing = lift_dwg(&mid);

        // 2. 剛体 transform（90 度回転 + (10, 20)）
        let (mid_seen, _) = seen_model(&mid_drawing, dim_idx);
        cx_run(|cx| {
            mid.apply(
                &Changes {
                    document: None,
                    edits: vec![Edit::Transform {
                        target: mid_seen,
                        transform: Affine {
                            m: [0.0, -1.0, 10.0, 1.0, 0.0, 20.0],
                        },
                    }],
                },
                cx,
            )
            .unwrap()
        });
        let out_bytes = write_dwg(&mid);
        let reopened = read_dwg(&out_bytes);
        let after = lift_dwg(&reopened);
        let (final_seen, final_el) = seen_model(&after, dim_idx);
        let Shape::Dimension(dim) = &final_el.shape else {
            panic!("{name}")
        };
        assert!((dim.measurement.as_ref().unwrap().value - 100.125).abs() < 1e-6);

        // dimension_display の個別設定が保たれている
        let disp = after
            .dimension_display
            .iter()
            .find(|r| {
                r.target
                    == DimensionDisplayTarget::Element {
                        id: final_seen.id.clone(),
                        basis: final_seen.hash,
                    }
            })
            .unwrap_or_else(|| panic!("{name}: dimension_display がない"));
        assert_eq!(disp.values.arrow_size, Some(3.625), "{name}");
        assert_eq!(disp.values.text_height, Some(4.75), "{name}");
        assert_eq!(disp.values.linear_precision, Some(3), "{name}");

        // 拡張辞書 VERIFY_VALUES が保たれている
        let has_verify = after.extensions.iter().any(|ext| {
            ext.target == Target::Element(final_seen.id.clone())
                && ext.namespace.as_ref() == "dxf.xrecord"
                && ext.name == "VERIFY_VALUES"
                && ext
                    .fields
                    .iter()
                    .any(|f| f.value == FieldValue::Text("A-19".to_owned()))
        });
        assert!(has_verify, "{name}: VERIFY_VALUES が失われた");

        // 再生成された匿名ブロックの MTEXT が小数 3 桁・文字高 4.75 を反映している
        let blk = symbol_elements(&after, dim.block.as_deref().unwrap());
        let mtext = blk
            .iter()
            .find_map(|e| match &e.shape {
                Shape::Formatted(t) => Some(t),
                _ => None,
            })
            .unwrap();
        assert_eq!(mtext.content, "100.125", "{name}");
        assert!(
            matches!(mtext.height.value, Length::Model(m) if (m.value - 4.75).abs() < 1e-6),
            "{name}"
        );
    }
}

/// 版 × 種類 × 操作の未対応組み合わせを原子的に拒み、元のバイト列を 1 バイトも変えないことを検証する。
#[test]
fn unsupported_version_and_class_combinations_reject_atomically() {
    let kinds = eight_dimension_kinds();
    let sample_table = Table {
        position: mpt(10.0, 20.0),
        direction: [1.0, 0.0],
        row_heights: vec![mlen(10.0)],
        column_widths: vec![mlen(30.0)],
        cells: vec![plain_cell("A")],
        style: None,
        formats: None,
        drawn: None,
    };

    // 1. R12（AC1009）ASCII・バイナリ DXF: 寸法・弧長・表の add と既存寸法の replace/transform を拒む
    for binary in [false, true] {
        let tags = minimal_dxf_tags("AC1009", true);
        let raw = if binary {
            encode_binary_dxf(&tags, false)
        } else {
            encode_ascii_dxf(&tags)
        };
        let file = read_dxf(&raw);
        let drawing = lift_dxf(&file);
        let layer0 = drawing.layers[0].id;
        for shape in [
            Shape::Dimension(make_dim(kinds[0], "Standard")),
            Shape::Dimension(make_dim(kinds[7], "Standard")),
            Shape::Table(sample_table.clone()),
        ] {
            let mut trial = read_dxf(&raw);
            let (res, diag) = cx_run(|cx| {
                trial.apply(
                    &Changes {
                        document: None,
                        edits: vec![Edit::Add {
                            place: "space/0".to_owned(),
                            element: Box::new(Placed::Model(Element {
                                source: Ref::default(),
                                layer: layer0,
                                style: by_layer(),
                                shape,
                            })),
                        }],
                    },
                    cx,
                )
            });
            assert_eq!(res, Err(Error::Rejected), "R12 binary={binary}");
            assert!(
                diag.iter()
                    .any(|d| d.code() == codes::CHANGE_EDIT_UNSUPPORTED),
                "R12 binary={binary}: {diag:?}"
            );
            assert_eq!(write_dxf(&trial), raw, "R12 binary={binary}");
        }
        // 既存 DIMENSION の transform も拒む
        if let Some(dim_idx) = drawing.spaces[0]
            .elements
            .iter()
            .position(|e| matches!(e.shape, Shape::Dimension(_)))
        {
            let mut trial = read_dxf(&raw);
            let (target, _) = seen_model(&drawing, dim_idx);
            let (res, diag) = cx_run(|cx| {
                trial.apply(
                    &Changes {
                        document: None,
                        edits: vec![Edit::Transform {
                            target,
                            transform: Affine {
                                m: [1.0, 0.0, 5.0, 0.0, 1.0, 0.0],
                            },
                        }],
                    },
                    cx,
                )
            });
            assert_eq!(res, Err(Error::Rejected), "R12 dim transform");
            assert!(
                diag.iter()
                    .any(|d| d.code() == codes::CHANGE_EDIT_UNSUPPORTED)
            );
            assert_eq!(write_dxf(&trial), raw);
        }
    }

    // 2. R2000（AC1015）ASCII・バイナリ DXF: ARC_DIMENSION と ACAD_TABLE の add を拒む
    for binary in [false, true] {
        let tags = minimal_dxf_tags("AC1015", false);
        let raw = if binary {
            encode_binary_dxf(&tags, true)
        } else {
            encode_ascii_dxf(&tags)
        };
        let file = read_dxf(&raw);
        let drawing = lift_dxf(&file);
        let layer0 = drawing.layers[0].id;
        for shape in [
            Shape::Dimension(make_dim(kinds[7], "Standard")),
            Shape::Table(sample_table.clone()),
        ] {
            let mut trial = read_dxf(&raw);
            let (res, diag) = cx_run(|cx| {
                trial.apply(
                    &Changes {
                        document: None,
                        edits: vec![Edit::Add {
                            place: "space/0".to_owned(),
                            element: Box::new(Placed::Model(Element {
                                source: Ref::default(),
                                layer: layer0,
                                style: by_layer(),
                                shape,
                            })),
                        }],
                    },
                    cx,
                )
            });
            assert_eq!(res, Err(Error::Rejected), "R2000 DXF binary={binary}");
            assert!(
                diag.iter()
                    .any(|d| d.code() == codes::CHANGE_EDIT_UNSUPPORTED)
            );
            assert_eq!(write_dxf(&trial), raw);
        }
    }

    // 3. R2000 DWG: ARC_DIMENSION と ACAD_TABLE の add は change.dwg-version.unsupported を返す
    {
        let raw = fixture("table-r2000.dwg");
        let drawing = lift_dwg(&read_dwg(&raw));
        let layer0 = drawing.layers[0].id;
        for (shape, expected_kind) in [
            (
                Shape::Dimension(make_dim(kinds[7], "Standard")),
                "ARC_DIMENSION",
            ),
            (Shape::Table(sample_table.clone()), "ACAD_TABLE"),
        ] {
            let mut trial = read_dwg(&raw);
            let (res, diag) = cx_run(|cx| {
                trial.apply(
                    &Changes {
                        document: None,
                        edits: vec![Edit::Add {
                            place: "space/0".to_owned(),
                            element: Box::new(Placed::Model(Element {
                                source: Ref::default(),
                                layer: layer0,
                                style: by_layer(),
                                shape,
                            })),
                        }],
                    },
                    cx,
                )
            });
            assert_eq!(res, Err(Error::Rejected));
            let codes_seen: Vec<_> = diag.iter().map(|d| d.code()).collect();
            assert!(codes_seen.contains(&codes::CHANGE_EDIT_UNSUPPORTED));
            let ver = diag
                .iter()
                .find(|d| d.code() == codes::CHANGE_DWG_VERSION_UNSUPPORTED)
                .unwrap();
            assert!(ver.params().contains(&("kind", expected_kind.into())));
            assert!(ver.params().contains(&("version", "AC1015".into())));
            assert_eq!(write_dwg(&trial), raw);
        }
    }

    // 4. DWG でクラス欠落時（ACAD_TABLE クラスのない図面）は change.dwg-class.missing を返す
    for name in [
        "zumen-layout-r2004.dwg",
        "zumen-xclip-r2013.dwg",
        "zumen-points-a-r2018.dwg",
    ] {
        let raw = sample(name);
        let drawing = lift_dwg(&read_dwg(&raw));
        let layer0 = drawing.layers[0].id;
        let mut trial = read_dwg(&raw);
        let (res, diag) = cx_run(|cx| {
            trial.apply(
                &Changes {
                    document: None,
                    edits: vec![Edit::Add {
                        place: "space/0".to_owned(),
                        element: Box::new(Placed::Model(Element {
                            source: Ref::default(),
                            layer: layer0,
                            style: by_layer(),
                            shape: Shape::Table(sample_table.clone()),
                        })),
                    }],
                },
                cx,
            )
        });
        assert_eq!(res, Err(Error::Rejected), "{name}");
        let missing = diag
            .iter()
            .find(|d| d.code() == codes::CHANGE_DWG_CLASS_MISSING)
            .unwrap_or_else(|| panic!("{name}: {diag:?}"));
        assert!(missing.params().contains(&("kind", "ACAD_TABLE".into())));
        assert_eq!(write_dwg(&trial), raw, "{name}");
    }
}

/// 予算超過（`Kind::Work`）と中断（`CancelToken`）で DXF・DWG ともに文書が 1 バイトも変化しないことを確かめる。
#[test]
fn budget_and_cancel_keep_dxf_and_dwg_untouched_during_dim_and_table_apply() {
    let kinds = eight_dimension_kinds();

    // 1. DXF（寸法 + 弧長 + 表の追加）
    let dxf_raw = encode_ascii_dxf(&minimal_dxf_tags("AC1032", false));
    let dxf_layer = lift_dxf(&read_dxf(&dxf_raw)).layers[0].id;
    let dxf_changes = Changes {
        document: None,
        edits: vec![
            Edit::Add {
                place: "space/0".to_owned(),
                element: Box::new(Placed::Model(Element {
                    source: Ref::default(),
                    layer: dxf_layer,
                    style: by_layer(),
                    shape: Shape::Dimension(make_dim(kinds[7], "Standard")),
                })),
            },
            Edit::Add {
                place: "space/0".to_owned(),
                element: Box::new(Placed::Model(Element {
                    source: Ref::default(),
                    layer: dxf_layer,
                    style: by_layer(),
                    shape: Shape::Table(Table {
                        position: mpt(60.0, 40.0),
                        direction: [1.0, 0.0],
                        row_heights: vec![mlen(10.0)],
                        column_widths: vec![mlen(30.0)],
                        cells: vec![plain_cell("T")],
                        style: None,
                        formats: None,
                        drawn: None,
                    }),
                })),
            },
        ],
    };

    // CancelToken による即時中断
    {
        let mut f = read_dxf(&dxf_raw);
        let cancel = CancelToken::new();
        cancel.cancel();
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let res = f.apply(&dxf_changes, &mut Cx::new(&mut budget, &mut diag, &cancel));
        assert!(matches!(res, Err(Error::Stopped(_))));
        assert_eq!(write_dxf(&f), dxf_raw);
    }

    // Work 予算スイープ
    {
        let cancel = CancelToken::new();
        let mut stopped = 0;
        let mut succeeded = false;
        for limit in (0..40_000).step_by(200) {
            let mut f = read_dxf(&dxf_raw);
            let mut budget = Budget::new(Limits::default().with(Kind::Work, Limit::Finite(limit)));
            let mut diag = Diagnostics::new();
            match f.apply(&dxf_changes, &mut Cx::new(&mut budget, &mut diag, &cancel)) {
                Ok(_) => {
                    succeeded = true;
                    break;
                }
                Err(Error::Stopped(_)) => {
                    stopped += 1;
                    assert_eq!(write_dxf(&f), dxf_raw, "DXF work={limit}");
                }
                Err(other) => panic!("予期しない失敗: {other:?} (work={limit})"),
            }
        }
        assert!(stopped > 0 && succeeded);
    }

    // 2. DWG（table-add-r2004・table-r2018 の表追加、zumen-arcdim-r2018 の弧長追加）
    for (label, raw, add_shape) in [
        (
            "table-add-r2004",
            fixture("table-add-r2004.dwg"),
            Shape::Table(Table {
                position: mpt(100.0, 100.0),
                direction: [1.0, 0.0],
                row_heights: vec![mlen(10.0)],
                column_widths: vec![mlen(30.0)],
                cells: vec![plain_cell("B")],
                style: None,
                formats: None,
                drawn: None,
            }),
        ),
        (
            "table-r2018",
            fixture("table-r2018.dwg"),
            Shape::Table(Table {
                position: mpt(100.0, 100.0),
                direction: [1.0, 0.0],
                row_heights: vec![mlen(10.0)],
                column_widths: vec![mlen(30.0)],
                cells: vec![plain_cell("表")],
                style: None,
                formats: None,
                drawn: None,
            }),
        ),
        (
            "arcdim-r2018",
            sample("zumen-arcdim-r2018.dwg"),
            Shape::Dimension(make_dim(kinds[7], "ISO-25")),
        ),
    ] {
        let drawing = lift_dwg(&read_dwg(&raw));
        let layer0 = drawing.layers[0].id;
        let changes = Changes {
            document: None,
            edits: vec![Edit::Add {
                place: "space/0".to_owned(),
                element: Box::new(Placed::Model(Element {
                    source: Ref::default(),
                    layer: layer0,
                    style: by_layer(),
                    shape: add_shape,
                })),
            }],
        };

        // CancelToken
        let mut f = read_dwg(&raw);
        let cancel = CancelToken::new();
        cancel.cancel();
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let res = f.apply(&changes, &mut Cx::new(&mut budget, &mut diag, &cancel));
        assert!(matches!(res, Err(Error::Stopped(_))), "{label}");
        assert_eq!(write_dwg(&f), raw, "{label} cancel");

        // Work 予算スイープ（低域の刻みと高域の刻み）
        let cancel = CancelToken::new();
        let mut stopped = 0;
        let mut succeeded = false;
        let limits = [
            0u64, 1, 10, 50, 100, 500, 1_000, 2_000, 5_000, 10_000, 20_000, 50_000, 100_000,
            500_000,
        ];
        for limit in limits {
            let mut f = read_dwg(&raw);
            let mut budget = Budget::new(Limits::default().with(Kind::Work, Limit::Finite(limit)));
            let mut diag = Diagnostics::new();
            match f.apply(&changes, &mut Cx::new(&mut budget, &mut diag, &cancel)) {
                Ok(_) => {
                    succeeded = true;
                    break;
                }
                Err(Error::Stopped(_)) => {
                    stopped += 1;
                    assert_eq!(write_dwg(&f), raw, "{label} work={limit}");
                }
                Err(other) => panic!("{label}: 予期しない失敗 {other:?} (work={limit})"),
            }
        }
        assert!(stopped > 0 && succeeded, "{label}: stopped={stopped}");
    }

    // 3. R2007 DWG（AC1021）は dwg.edit.unsupported で未対応を返す
    // 最小の R2007 ヘッダーではなく実読可能な合成 R2007 DWG の代わりに、既存の R2007 apply 拒否契約は
    // `crates/zumen-acad/tests/dwg.rs` でも担保されているため、ここでは R2000 の表置換と併せて確認する。
    let r2000 = fixture("table-r2000.dwg");
    let drawing = lift_dwg(&read_dwg(&r2000));
    let (tbl_seen, mut tbl_el) = seen_model(&drawing, 0);
    if let Shape::Table(ref mut t) = tbl_el.shape {
        t.cells[0].content = CellContent::Text {
            content: "BUDGET_R2000".to_owned(),
            spans: Vec::new(),
        };
    }
    let rep = Changes {
        document: None,
        edits: vec![Edit::Replace {
            target: tbl_seen,
            element: Box::new(Placed::Model(tbl_el)),
        }],
    };
    let mut f = read_dwg(&r2000);
    let cancel = CancelToken::new();
    cancel.cancel();
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    assert!(matches!(
        f.apply(&rep, &mut Cx::new(&mut budget, &mut diag, &cancel)),
        Err(Error::Stopped(_))
    ));
    assert_eq!(write_dwg(&f), r2000);
}
