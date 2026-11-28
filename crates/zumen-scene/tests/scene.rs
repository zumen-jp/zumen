//! テストの中で作った小さな DXF から、シーンのバッファーを作って確かめる（決定 0172・0178）。

use zumen_acad::Dxf;
use zumen_base::{Budget, CancelToken, Code, Cx, Diagnostics, Kind, Limit, Limits, Stop, codes};
use zumen_drawing::{
    Color, ColorSystem, Dimension, DimensionKind, DimensionText, Drawing2D, Fill, Format, Hatch,
    HatchLoop, Height, HeightMeaning, Inherit, Islands, Label, Length, LineType,
    LineTypeDefinition, LineTypeId, ModelLength, ModelPoint, Origin, PatternBasis, Piece, Scaled,
    Shape, SpaceId, Span, Vertex,
};
use zumen_scene::layout::{self, SECTIONS};
use zumen_scene::{Chunking, FontSet, Options, Palette, Scene, build, build_with};
use zumen_sdk::{Lift, testkit};
use zumen_text::font::Font as Face;
use zumen_text::layout::Reference;
use zumen_text::shx::ShxFont;

const MODEL: SpaceId = SpaceId(0);

/// 図形のタグの組から、ENTITIES だけの DXF を作る
#[cfg(test)]
fn dxf(entities: &[(i16, &str)]) -> Vec<u8> {
    let mut tags = vec![(0, "SECTION"), (2, "ENTITIES")];
    tags.extend_from_slice(entities);
    tags.extend_from_slice(&[(0, "ENDSEC"), (0, "EOF")]);
    tags.iter()
        .map(|(code, value)| format!("{code:>3}\n{value}\n"))
        .collect::<String>()
        .into_bytes()
}

#[cfg(test)]
fn lift(entities: &[(i16, &str)]) -> Drawing2D {
    let file = testkit::read::<Dxf>(&dxf(entities)).0.unwrap();
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    file.lift(&mut Cx::new(&mut budget, &mut diag, &CancelToken::new()))
        .unwrap()
}

#[cfg(test)]
fn options() -> Options {
    Options {
        origin: Origin::Space(MODEL),
        tolerance: Some(0.01),
        print: false,
        region: None,
        palette: Palette::default(),
        chunking: Chunking::PROVISIONAL,
    }
}

#[cfg(test)]
fn scene_with(
    drawing: &Drawing2D,
    options: &Options,
    limits: Limits,
) -> (Result<Scene, Stop>, Vec<Code>) {
    let mut budget = Budget::new(limits);
    let mut diag = Diagnostics::new();
    let result = build(
        drawing,
        options,
        &mut Cx::new(&mut budget, &mut diag, &CancelToken::new()),
    )
    .map_err(|(stop, _)| stop);
    (result, diag.iter().map(|d| d.code()).collect())
}

#[cfg(test)]
fn made(drawing: &Drawing2D, options: &Options) -> (Scene, Vec<Code>) {
    let (result, codes) = scene_with(drawing, options, Limits::default());
    (result.unwrap(), codes)
}

/// ヘッダーを読んだバッファー
#[cfg(test)]
struct Read<'a>(&'a [u8]);

#[cfg(test)]
impl Read<'_> {
    fn u32_at(&self, at: usize) -> u32 {
        u32::from_le_bytes(self.0[at..at + 4].try_into().unwrap())
    }

    fn section(&self, index: usize) -> &[u8] {
        let start = self.u32_at(16 + 8 * index) as usize;
        let len = self.u32_at(20 + 8 * index) as usize;
        assert_eq!(
            start % 8,
            0,
            "{} は 8 バイトの境界に置く",
            SECTIONS[index].name
        );
        &self.0[start..start + len]
    }

    fn u8s(&self, index: usize) -> Vec<u8> {
        self.section(index).to_vec()
    }

    fn u32s(&self, index: usize) -> Vec<u32> {
        self.section(index)
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_le_bytes(*b))
            .collect()
    }

    fn f32s(&self, index: usize) -> Vec<f32> {
        self.section(index)
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect()
    }

    fn f64s(&self, index: usize) -> Vec<f64> {
        self.section(index)
            .as_chunks::<8>()
            .0
            .iter()
            .map(|b| f64::from_le_bytes(*b))
            .collect()
    }

    fn string(&self, [start, len]: [u32; 2]) -> String {
        let strings = self.section(layout::STRINGS);
        String::from_utf8(strings[start as usize..(start + len) as usize].to_vec()).unwrap()
    }
}

const SHAPES: &[(i16, &str)] = &[
    (0, "LINE"),
    (5, "A1"),
    (8, "0"),
    (62, "1"),
    (10, "0"),
    (20, "0"),
    (11, "10"),
    (21, "0"),
    (0, "CIRCLE"),
    (5, "A2"),
    (8, "0"),
    (10, "100"),
    (20, "100"),
    (40, "5"),
    (0, "TEXT"),
    (5, "A3"),
    (8, "0"),
    (10, "1"),
    (20, "2"),
    (40, "2.5"),
    (1, "ABC"),
    (0, "POINT"),
    (5, "A4"),
    (8, "0"),
    (10, "3"),
    (20, "4"),
];

#[test]
fn writes_the_header_and_sections_by_the_schema() {
    let drawing = lift(SHAPES);
    let (scene, found) = made(&drawing, &options());
    let read = Read(&scene.bytes);
    assert_eq!(&scene.bytes[0..4], b"ZMSC");
    assert_eq!(
        u16::from_le_bytes([scene.bytes[4], scene.bytes[5]]),
        layout::MAJOR
    );
    assert_eq!(read.u32_at(8), 1, "塊の数");
    assert_eq!(read.u32_at(12) as usize, SECTIONS.len());
    assert_eq!(scene.bytes.len() % 8, 0);
    assert_eq!(scene.counts.lines, 2);
    assert_eq!(scene.counts.texts, 1);
    assert_eq!(scene.counts.points, 1);
    assert_eq!(scene.tolerance, 0.01);
    assert_eq!(found, vec![codes::SCENE_CURVE_APPROXIMATED]);
    // 文字は内容と高さと単位を持つ
    let strings = read.u32s(layout::TEXT_STRINGS);
    assert_eq!(read.string([strings[0], strings[1]]), "ABC");
    assert_eq!(read.f32s(layout::TEXT_HEIGHTS), vec![2.5]);
    // 描く単位は、要素の ID と色を引く
    let units = read.u32s(layout::LINE_UNITS);
    let entity = read.u32s(layout::UNIT_ENTITIES)[units[0] as usize] as usize;
    let ids = read.u32s(layout::ENTITY_IDS);
    assert_eq!(
        read.string([ids[2 * entity], ids[2 * entity + 1]]),
        "space/0/hA1"
    );
    let color = read.u32s(layout::UNIT_COLORS)[units[0] as usize] as usize;
    assert_eq!(
        read.u8s(layout::COLOR_SYSTEMS)[color],
        layout::color_system::ACI
    );
    assert_eq!(read.u32s(layout::COLOR_CODES)[color], 1);
    // 色の表がなければ、未解決のフラグを立てる
    assert_eq!(
        read.u8s(layout::COLOR_FLAGS)[color],
        layout::color_flag::UNRESOLVED
    );
}

#[test]
fn circles_stay_within_the_tolerance_around_the_chunk_origin() {
    let drawing = lift(SHAPES);
    let (scene, _) = made(&drawing, &options());
    let read = Read(&scene.bytes);
    let origin = read.f64s(layout::CHUNK_ORIGINS);
    let starts = read.u32s(layout::LINE_VERTICES);
    let xy = read.f32s(layout::LINE_XY);
    // 2 本目の線が円。原点からの相対の座標を戻して、中心からの距離を確かめる
    let circle: Vec<[f64; 2]> = xy[starts[1] as usize * 2..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| [origin[0] + f64::from(p[0]), origin[1] + f64::from(p[1])])
        .collect();
    assert!(circle.len() > 8);
    assert_eq!(circle.first(), circle.last());
    for p in &circle {
        let r = libm_hypot(p[0] - 100.0, p[1] - 100.0);
        assert!((r - 5.0).abs() < 1e-4, "{r}");
    }
    for w in circle.windows(2) {
        let mid = [(w[0][0] + w[1][0]) / 2.0, (w[0][1] + w[1][1]) / 2.0];
        assert!(5.0 - libm_hypot(mid[0] - 100.0, mid[1] - 100.0) <= 0.01 + 1e-4);
    }
    // 範囲は、描くものの点と文字の基点を囲む
    let [x0, y0, x1, y1] = scene.extent.unwrap();
    assert!(x0 <= 0.0 && y0 <= 0.0 && x1 >= 104.99 && y1 >= 104.99);
}

#[cfg(test)]
fn libm_hypot(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

#[test]
fn splits_chunks_and_filters_them_by_region() {
    let drawing = lift(SHAPES);
    let mut options = options();
    options.chunking = Chunking {
        items: 1,
        span: 65536.0,
    };
    let (scene, _) = made(&drawing, &options);
    assert_eq!(scene.counts.chunks, 4);
    let read = Read(&scene.bytes);
    assert_eq!(read.u32s(layout::CHUNK_LINES), vec![0, 1, 2, 2]);
    assert_eq!(read.u32s(layout::CHUNK_TEXTS), vec![0, 0, 0, 1]);
    // 範囲に重なる塊だけを返す。円の塊だけが重なる
    options.region = Some([90.0, 90.0, 110.0, 110.0]);
    let (scene, _) = made(&drawing, &options);
    assert_eq!(scene.counts.chunks, 1);
    assert_eq!(scene.counts.lines, 1);
    let origin = Read(&scene.bytes).f64s(layout::CHUNK_ORIGINS);
    assert!((origin[0] - 95.0).abs() < 0.02 && (origin[1] - 95.0).abs() < 0.02);
    // 塊の範囲が許容差の倍率を超えるなら、数が上限に届かなくても分ける
    options.region = None;
    options.chunking = Chunking {
        items: 4096,
        span: 50.0 / 0.01,
    };
    let (scene, _) = made(&drawing, &options);
    // 線・円・文字と点の 3 つ。描く順を保つので、離れた円の後の文字は、線の塊に戻らない
    assert_eq!(scene.counts.chunks, 3);
}

#[test]
fn looks_up_colors_in_the_palette() {
    let drawing = lift(SHAPES);
    let mut options = options();
    options.palette.insert(ColorSystem::Aci, 1, [255, 0, 0]);
    let (scene, _) = made(&drawing, &options);
    let read = Read(&scene.bytes);
    let unit = read.u32s(layout::LINE_UNITS)[0] as usize;
    let color = read.u32s(layout::UNIT_COLORS)[unit] as usize;
    assert_eq!(
        read.u8s(layout::COLOR_RGBA)[color * 4..color * 4 + 4],
        [255, 0, 0, 255]
    );
    assert_eq!(read.u8s(layout::COLOR_FLAGS)[color], 0);
}

#[test]
fn expands_line_types_into_dashes() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.line_types.push(LineType {
        id: LineTypeId(90),
        name: "DASHED".to_string(),
        definition: Some(LineTypeDefinition {
            description: String::new(),
            pattern: vec![2.0, -1.0],
            basis: PatternBasis::Element,
            marks: Vec::new(),
        }),
        source: drawing.spaces[0].elements[0].source.clone(),
    });
    drawing.spaces[0].elements[0].style.line_type = Inherit::Own(LineTypeId(90));
    let (scene, _) = made(&drawing, &options());
    // 長さ 10 の線に周期 3 を当て、両端に長さ 1.5 の線を置く。
    assert_eq!(scene.counts.lines, 4);
    let xy = Read(&scene.bytes).f32s(layout::LINE_XY);
    assert_eq!(
        xy,
        vec![
            0.0, 0.0, 1.5, 0.0, 2.5, 0.0, 4.5, 0.0, 5.5, 0.0, 7.5, 0.0, 8.5, 0.0, 10.0, 0.0
        ]
    );
}

#[test]
fn layout_viewports_scale_line_types_in_model_or_paper_units_before_clipping() {
    use zumen_drawing::{
        Affine, PaperLength, PaperPoint, Sheet, SheetId, SheetItem, View, ViewLineTypes,
    };

    let id = SheetId(0);
    let mut drawing = lift(&SHAPES[..9]);
    let element = &mut drawing.spaces[0].elements[0];
    element.shape = Shape::Line {
        start: at(0.0, 0.0),
        end: at(5000.0, 0.0),
    };
    drawing.line_types.push(LineType {
        id: LineTypeId(90),
        name: "Dash".to_string(),
        source: element.source.clone(),
        definition: Some(LineTypeDefinition {
            description: String::new(),
            pattern: vec![150.0, -50.0],
            basis: PatternBasis::Element,
            marks: Vec::new(),
        }),
    });
    element.style.line_type = Inherit::Own(LineTypeId(90));
    let view = |scale, unit| View {
        space: MODEL,
        sheet: id,
        transform: Affine {
            m: [scale, 0.0, 0.0, 0.0, scale, 0.0],
        },
        clip: [(0.5, -1.0), (40.0, -1.0), (40.0, 1.0), (0.5, 1.0)]
            .map(|(x, y)| PaperPoint { sheet: id, x, y })
            .to_vec(),
        hidden_layers: Vec::new(),
        paper_unit: Some(PaperLength(unit)),
        source: Default::default(),
    };
    drawing.sheets = vec![Sheet {
        id,
        name: None,
        size: None,
        source: Default::default(),
        elements: Vec::new(),
        views: vec![view(0.02, 1.0), view(0.01, 1.0), view(0.02, 25.4)],
        order: vec![SheetItem::View(0), SheetItem::View(1), SheetItem::View(2)],
    }];
    let strokes = |drawing: &Drawing2D, view| {
        let (scene, codes) = made(
            drawing,
            &Options {
                origin: Origin::View { sheet: id, view },
                print: true,
                ..options()
            },
        );
        assert!(codes.is_empty(), "{codes:?}");
        let read = Read(&scene.bytes);
        assert!(!read.u32s(layout::UNIT_CLIPS).is_empty());
        assert_eq!(read.f64s(layout::CLIP_XY)[0], 0.5);
        read.f32s(layout::LINE_XY)
            .as_chunks::<4>()
            .0
            .iter()
            .map(|xy| (xy[2] - xy[0]).abs())
            .collect::<Vec<_>>()
    };
    for mode in [ViewLineTypes::DefaultPaper, ViewLineTypes::Paper] {
        drawing.view_line_types = Some(mode);
        assert_eq!(strokes(&drawing, 0), [100.0]);
        assert_eq!(strokes(&drawing, 1), [50.0]);
    }
    drawing.view_line_types = Some(ViewLineTypes::Model);
    for (i, edge, interior) in [(0, 1.5, 3.0), (1, 0.75, 1.5)] {
        let lengths = strokes(&drawing, i);
        assert_eq!(lengths.len(), 26);
        assert_eq!(lengths[0], edge);
        assert_eq!(lengths[25], edge);
        assert!(lengths[1..25].iter().all(|length| *length == interior));
    }
    drawing.view_line_types = Some(ViewLineTypes::Paper);
    drawing.line_type_scale = Some(0.02);
    drawing.spaces[0].elements[0].style.line_type_scale = 2.0;
    for (i, edge, count) in [(0, 5.0, 13), (1, 4.0, 7)] {
        let lengths = strokes(&drawing, i);
        assert_eq!(lengths.len(), count);
        assert_eq!(lengths[0], edge);
        assert_eq!(lengths[count - 1], edge);
        assert!(lengths[1..count - 1].iter().all(|length| *length == 6.0));
    }
    // 用紙の 1 単位が 25.4 mm の場合、同じ線種の 1 周は紙面で 203.2 mm。
    assert_eq!(strokes(&drawing, 2), [100.0]);
}

#[test]
fn viewport_line_types_handle_scaled_blocks_polylines_dots_and_collapse() {
    use zumen_drawing::{
        Affine, Axes, Element, ModelPoint, ModelSpace, PaperLength, PaperPoint, Polyline, Sheet,
        SheetId, SheetItem, SpaceId, Style, Symbol, SymbolDefinition, SymbolKey, Vertex, View,
        ViewLineTypes,
    };

    let sheet = SheetId(0);
    let block_space = SpaceId(10);
    let mut drawing = lift(&SHAPES[..9]);
    drawing.line_types.push(LineType {
        id: LineTypeId(90),
        name: "DASH150".to_string(),
        source: Default::default(),
        definition: Some(LineTypeDefinition {
            description: String::new(),
            pattern: vec![150.0, -50.0],
            basis: PatternBasis::Element,
            marks: Vec::new(),
        }),
    });
    drawing.line_types.push(LineType {
        id: LineTypeId(91),
        name: "DOT50".to_string(),
        source: Default::default(),
        definition: Some(LineTypeDefinition {
            description: String::new(),
            pattern: vec![0.0, -50.0],
            basis: PatternBasis::Element,
            marks: Vec::new(),
        }),
    });
    let base_layer = drawing.spaces[0].elements[0].layer;
    let base_style = drawing.spaces[0].elements[0].style;
    let dash_style = |scale| Style {
        line_type: Inherit::Own(LineTypeId(90)),
        line_type_scale: scale,
        ..base_style
    };
    let key = SymbolKey {
        namespace: "acad".into(),
        name: "B2".to_string(),
    };
    drawing.symbols.push(SymbolDefinition {
        key: key.clone(),
        base: None,
        space: ModelSpace {
            id: block_space,
            unit: drawing.spaces[0].unit,
            axes: Axes::EastNorth,
            elements: vec![Element {
                shape: Shape::Line {
                    start: ModelPoint {
                        space: block_space,
                        x: 0.0,
                        y: 0.0,
                    },
                    end: ModelPoint {
                        space: block_space,
                        x: 2500.0,
                        y: 0.0,
                    },
                },
                layer: drawing.spaces[0].elements[0].layer,
                style: dash_style(1.0),
                source: Default::default(),
            }],
            order: vec![0],
        },
        attributes: Vec::new(),
        anonymous: false,
        external: None,
        source: Default::default(),
    });
    // 長さ 2500 mm の線を 2 倍（5000 mm）で配置したブロック（直接の 5000 mm の線と一致する）
    drawing.spaces[0].elements = vec![Element {
        shape: Shape::Symbol(Symbol {
            key,
            position: at(0.0, 0.0),
            scale: [2.0, 2.0],
            rotation: 0.0,
            grid: None,
            attributes: Vec::new(),
            clip: None,
        }),
        layer: drawing.spaces[0].elements[0].layer,
        style: dash_style(2.0),
        source: Default::default(),
    }];
    drawing.spaces[0].order = vec![0];
    let make_view = |scale| View {
        space: MODEL,
        sheet,
        transform: Affine {
            m: [scale, 0.0, 0.0, 0.0, scale, 0.0],
        },
        clip: [(0.0, -10.0), (128.0, -10.0), (128.0, 10.0), (0.0, 10.0)]
            .map(|(x, y)| PaperPoint { sheet, x, y })
            .to_vec(),
        hidden_layers: Vec::new(),
        paper_unit: Some(PaperLength(1.0)),
        source: Default::default(),
    };
    drawing.sheets = vec![Sheet {
        id: sheet,
        name: None,
        size: None,
        source: Default::default(),
        elements: Vec::new(),
        views: vec![make_view(0.02), make_view(0.01)],
        order: vec![SheetItem::View(0), SheetItem::View(1)],
    }];
    let line_lengths = |drawing: &Drawing2D, origin| {
        let (scene, codes) = made(
            drawing,
            &Options {
                origin,
                tolerance: None,
                print: true,
                ..options()
            },
        );
        assert!(codes.is_empty(), "{codes:?}");
        Read(&scene.bytes)
            .f32s(layout::LINE_XY)
            .as_chunks::<4>()
            .0
            .iter()
            .map(|xy| (xy[2] - xy[0]).abs())
            .collect::<Vec<_>>()
    };

    // ブロックの尺度（2.0）と INSERT の 48（2.0）は内部要素の線種を拡大しない（AutoCAD 2027 照合）。
    drawing.view_line_types = Some(ViewLineTypes::Paper);
    drawing.line_type_scale = Some(0.02);
    let vp50 = line_lengths(&drawing, Origin::View { sheet, view: 0 });
    assert_eq!(vp50.len(), 26);
    assert_eq!(vp50[0], 1.5);
    assert_eq!(vp50[1], 3.0);
    assert_eq!(vp50[25], 1.5);
    let vp100 = line_lengths(&drawing, Origin::View { sheet, view: 1 });
    assert_eq!(vp100.len(), 13);
    assert_eq!(vp100[0], 2.5);
    assert_eq!(vp100[1], 3.0);
    assert_eq!(vp100[12], 2.5);

    drawing.view_line_types = Some(ViewLineTypes::Model);
    drawing.line_type_scale = Some(1.0);
    let vp50_m = line_lengths(&drawing, Origin::View { sheet, view: 0 });
    assert_eq!(vp50_m.len(), 26);
    assert_eq!(vp50_m[0], 1.5);
    let vp100_m = line_lengths(&drawing, Origin::View { sheet, view: 1 });
    assert_eq!(vp100_m.len(), 26);
    assert_eq!(vp100_m[0], 0.75);
    // モデル空間自体は PSLTSCALE=0/1 で変わらない。
    let model_m = line_lengths(&drawing, Origin::Space(MODEL));
    drawing.view_line_types = Some(ViewLineTypes::Paper);
    assert_eq!(line_lengths(&drawing, Origin::Space(MODEL)), model_m);
    assert_eq!(model_m.len(), 26);
    assert_eq!(model_m[0], 75.0);

    // 1 周が許容差（0.02 mm）以下になると詰まって実線になる。
    drawing.view_line_types = Some(ViewLineTypes::Paper);
    drawing.line_type_scale = Some(0.0001); // 200 * 0.0001 = 0.02 mm <= PAPER_TOLERANCE
    assert_eq!(
        line_lengths(&drawing, Origin::View { sheet, view: 0 }),
        [100.0]
    );

    // 折れ線の line_type_generation (PLINEGEN=0 vs 1): 1500+1500 mm（1:50 で 30+30 mm）。
    let make_poly = |line_type_generation| Element {
        shape: Shape::Polyline(Polyline {
            vertices: [(0.0, 0.0), (1500.0, 0.0), (3000.0, 0.0)]
                .map(|(x, y)| Vertex {
                    point: at(x, y),
                    bulge: 0.0,
                })
                .to_vec(),
            closed: false,
            width: None,
            vertex_widths: Vec::new(),
            line_type_generation,
        }),
        layer: base_layer,
        style: dash_style(1.0),
        source: Default::default(),
    };
    drawing.view_line_types = Some(ViewLineTypes::Model);
    drawing.line_type_scale = Some(1.0);
    drawing.spaces[0].elements = vec![make_poly(false)];
    let g0 = line_lengths(&drawing, Origin::View { sheet, view: 0 });
    assert_eq!(g0.len(), 16); // 各区間 8 本（両端 2.5 mm、内部 3.0 mm）
    assert_eq!(g0[0], 2.5);
    assert_eq!(g0[7], 2.5);
    assert_eq!(g0[8], 2.5);
    assert_eq!(g0[15], 2.5);

    drawing.spaces[0].elements = vec![make_poly(true)];
    let g1 = line_lengths(&drawing, Origin::View { sheet, view: 0 });
    assert_eq!(g1.len(), 16); // 通し 60 mm（両端 1.5 mm、内部 3.0 mm）
    assert_eq!(g1[0], 1.5);
    assert_eq!(g1[15], 1.5);

    // 点線種（[0, -50]）: 220 mm（1:50 で 4.4 mm、1 周 1.0 mm）は両端に点を置き 5 点になる。
    drawing.spaces[0].elements = vec![Element {
        shape: Shape::Line {
            start: at(0.0, 0.0),
            end: at(220.0, 0.0),
        },
        layer: base_layer,
        style: Style {
            line_type: Inherit::Own(LineTypeId(91)),
            line_type_scale: 1.0,
            ..dash_style(1.0)
        },
        source: Default::default(),
    }];
    let dots = line_lengths(&drawing, Origin::View { sheet, view: 0 });
    assert_eq!(dots, [0.0, 0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn fills_solid_hatches_and_reports_what_it_does_not_draw() {
    let mut drawing = lift(&SHAPES[..9]);
    let mut hatch = drawing.spaces[0].elements[0].clone();
    let at = |x: f64, y: f64| Vertex {
        point: ModelPoint { space: MODEL, x, y },
        bulge: 0.0,
    };
    hatch.shape = Shape::Hatch(Hatch {
        loops: vec![HatchLoop {
            boundary: zumen_drawing::Boundary::Polyline {
                vertices: vec![at(0.0, 0.0), at(4.0, 0.0), at(4.0, 4.0)],
                closed: true,
            },
            external: true,
            outermost: true,
            derived: false,
            text_box: false,
            sources: Vec::new(),
        }],
        islands: Islands::Nested,
        fill: Fill::Solid,
        associative: false,
        seeds: Vec::new(),
    });
    let space = &mut drawing.spaces[0];
    space.elements.push(hatch);
    space.order.push(1);
    let (scene, found) = made(&drawing, &options());
    assert_eq!(scene.counts.faces, 1);
    let read = Read(&scene.bytes);
    assert_eq!(read.u32s(layout::RING_VERTICES), vec![0]);
    assert_eq!(read.f32s(layout::FACE_XY).len(), 6);
    assert!(found.is_empty(), "{found:?}");
}

/// 線分の要素を写して、形を変えて空間の後ろに足す
#[cfg(test)]
fn push(drawing: &mut Drawing2D, shape: Shape<ModelPoint>) {
    let mut element = drawing.spaces[0].elements[0].clone();
    element.shape = shape;
    let space = &mut drawing.spaces[0];
    space.elements.push(element);
    space.order.push(space.elements.len() - 1);
}

#[cfg(test)]
fn at(x: f64, y: f64) -> ModelPoint {
    ModelPoint { space: MODEL, x, y }
}

#[cfg(test)]
fn square(x0: f64, y0: f64, x1: f64, y1: f64, outermost: bool) -> HatchLoop<ModelPoint> {
    let v = |x: f64, y: f64| Vertex {
        point: at(x, y),
        bulge: 0.0,
    };
    HatchLoop {
        boundary: zumen_drawing::Boundary::Polyline {
            vertices: vec![v(x0, y0), v(x1, y0), v(x1, y1), v(x0, y1)],
            closed: true,
        },
        external: outermost,
        outermost,
        derived: false,
        text_box: false,
        sources: Vec::new(),
    }
}

#[cfg(test)]
fn model(value: f64) -> Length {
    Length::Model(ModelLength {
        space: MODEL,
        value,
    })
}

#[test]
fn draws_hatch_pattern_lines_inside_the_rings() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.spaces[0].order.clear();
    let pattern = |offset: f64, dashes: Vec<f64>| {
        Fill::Pattern(zumen_drawing::Pattern {
            name: "ANSI31".to_string(),
            origin: zumen_drawing::PatternOrigin::Predefined,
            angle: 0.0,
            scale: 1.0,
            double: false,
            lines: vec![zumen_drawing::PatternLine {
                angle: 0.0,
                base: [0.0, 0.5],
                offset: [0.0, offset],
                dashes,
            }],
        })
    };
    let hatch = |fill| {
        Shape::Hatch(Hatch {
            loops: vec![
                square(0.0, 0.0, 10.0, 10.0, true),
                square(4.0, 4.0, 6.0, 6.0, false),
            ],
            islands: Islands::Nested,
            fill,
            associative: false,
            seeds: Vec::new(),
        })
    };
    push(&mut drawing, hatch(pattern(1.0, Vec::new())));
    let (scene, found) = made(&drawing, &options());
    // y = 0.5〜9.5 の 10 本。穴を通る 4.5 と 5.5 の 2 本は 2 つに切れる
    assert_eq!(scene.counts.lines, 12);
    assert_eq!(scene.counts.faces, 0);
    assert!(found.is_empty(), "{found:?}");
    // 線と間の列も当てる
    drawing.spaces[0].order.clear();
    push(&mut drawing, hatch(pattern(1.0, vec![3.0, -2.0])));
    let (dashed, _) = made(&drawing, &options());
    assert!(dashed.counts.lines > 12);
    // 間隔が許容差以下なら塗る
    drawing.spaces[0].order.clear();
    push(&mut drawing, hatch(pattern(0.001, Vec::new())));
    let (filled, found) = made(&drawing, &options());
    assert_eq!((filled.counts.faces, filled.counts.lines), (1, 0));
    assert_eq!(found, vec![codes::SCENE_HATCH_PATTERN_APPROXIMATED]);
    // 線の番号が 1 を足しても変わらないほど大きくても、番号の範囲（1e17〜1e17 + 16）の数だけ引いて止まる
    drawing.spaces[0].order.clear();
    let mut far = pattern(1.0, Vec::new());
    if let Fill::Pattern(pattern) = &mut far {
        pattern.lines[0].base = [0.0, -1e17];
    }
    push(&mut drawing, hatch(far));
    let (far, _) = made(&drawing, &options());
    assert!(far.counts.lines <= 17 * 2, "{}", far.counts.lines);
}

#[test]
fn hatch_row_budget_does_not_saturate_at_the_pointer_width() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.spaces[0].order.clear();
    let hatch = |height| {
        Shape::Hatch(Hatch {
            loops: vec![square(0.0, 0.0, 10.0, height, true)],
            islands: Islands::Nested,
            fill: Fill::Pattern(zumen_drawing::Pattern {
                name: "ANSI31".to_string(),
                origin: zumen_drawing::PatternOrigin::Predefined,
                angle: 0.0,
                scale: 1.0,
                double: false,
                lines: vec![zumen_drawing::PatternLine {
                    angle: 0.0,
                    base: [0.0, 0.5],
                    offset: [0.0, 1.0],
                    dashes: Vec::new(),
                }],
            }),
            associative: false,
            seeds: Vec::new(),
        })
    };
    push(&mut drawing, hatch(1e12));
    let limits = Limits::default().with(Kind::Segments, Limit::Finite(5_000_000_000));
    let (result, _) = scene_with(&drawing, &options(), limits);
    assert!(matches!(result, Err(Stop::Exceeded(e)) if e.kind == Kind::Segments));

    drawing.spaces[0].order.clear();
    push(&mut drawing, hatch(100.0));
    let limits = Limits::default().with(Kind::Work, Limit::Finite(10));
    let (result, _) = scene_with(&drawing, &options(), limits);
    assert!(matches!(result, Err(Stop::Exceeded(e)) if e.kind == Kind::Work));
}

#[test]
fn outer_islands_keep_only_the_first_ring_inside() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.spaces[0].order.clear();
    let loops = vec![
        square(0.0, 0.0, 10.0, 10.0, true),
        square(2.0, 2.0, 8.0, 8.0, false),
        square(4.0, 4.0, 6.0, 6.0, false),
    ];
    for islands in [Islands::Nested, Islands::Outer] {
        push(
            &mut drawing,
            Shape::Hatch(Hatch {
                loops: loops.clone(),
                islands,
                fill: Fill::Solid,
                associative: false,
                seeds: Vec::new(),
            }),
        );
    }
    let (scene, _) = made(&drawing, &options());
    // 入れ子は 3 つの輪、外側だけなら 3 つ目の輪を落とす
    assert_eq!(Read(&scene.bytes).u32s(layout::FACE_RINGS), vec![0, 3]);
    assert_eq!(scene.counts.faces, 2);
    assert_eq!(Read(&scene.bytes).u32s(layout::RING_VERTICES).len(), 5);
}

#[test]
fn splines_with_only_fit_points_pass_through_them() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.spaces[0].order.clear();
    let fit = vec![at(0.0, 0.0), at(5.0, 5.0), at(10.0, 0.0)];
    push(
        &mut drawing,
        Shape::Curve(zumen_drawing::Edge::Spline(zumen_drawing::Spline {
            degree: 3,
            knots: Vec::new(),
            control: Vec::new(),
            weights: Vec::new(),
            fit,
            start_tangent: None,
            end_tangent: None,
            closed: false,
            periodic: false,
            fit_tolerance: Some(0.0),
            knot_parameterization: None,
        })),
    );
    let (scene, found) = made(&drawing, &options());
    assert_eq!(found, vec![codes::SCENE_CURVE_APPROXIMATED]);
    let xy = Read(&scene.bytes).f32s(layout::LINE_XY);
    // 折れ線ではなく曲線にする。点は 3 つより多く、頂上は (5, 5) を通る
    assert!(xy.len() > 6);
    let origin = Read(&scene.bytes).f64s(layout::CHUNK_ORIGINS);
    let top = xy
        .chunks(2)
        .map(|p| f64::from(p[1]) + origin[1])
        .fold(f64::MIN, f64::max);
    assert!((top - 5.0).abs() < 0.02, "{top}");
}

#[test]
fn chord_fit_spline_matches_the_curve_measured_in_autocad() {
    let drawing = lift(&[
        (0, "SPLINE"),
        (5, "A1"),
        (8, "0"),
        (70, "1056"),
        (71, "3"),
        (72, "0"),
        (73, "0"),
        (74, "4"),
        (44, "0.0000000001"),
        (11, "0"),
        (21, "0"),
        (31, "0"),
        (11, "5"),
        (21, "2"),
        (31, "0"),
        (11, "8"),
        (21, "5"),
        (31, "0"),
        (11, "15"),
        (21, "2"),
        (31, "0"),
    ]);
    let (scene, codes) = made(
        &drawing,
        &Options {
            tolerance: Some(0.001),
            ..options()
        },
    );
    assert!(codes.contains(&codes::SCENE_CURVE_APPROXIMATED));
    assert!(codes.contains(&codes::SCENE_FIT_TOLERANCE_APPROXIMATED));
    // 同じ 4 点の R2013・R2018 の DWG を AutoCAD 2027 で開き、媒介変数の全域を
    // 4096 等分した曲線上の点のうち、Y が最大の点と比べる（#343）。
    let max_y = scene.extent.unwrap()[3];
    assert!((max_y - 5.263642799417).abs() < 0.001, "{max_y}");
}

/// シーンを作るのに使った予算の量
#[cfg(test)]
fn used_by(drawing: &Drawing2D, kind: Kind) -> u64 {
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let built = build(
        drawing,
        &options(),
        &mut Cx::new(&mut budget, &mut diag, &CancelToken::new()),
    );
    assert!(built.is_ok());
    budget.used(kind)
}

/// `degree` 次のスプライン。ノットは両端を締めて等間隔にする。制御点がなければ、ノットも持たない
#[cfg(test)]
fn spline(degree: u32, control: &[[f64; 2]], fit: Vec<ModelPoint>) -> Shape<ModelPoint> {
    let (n, d) = (control.len(), degree as usize);
    let knots: Vec<f64> = if n > d {
        (0..n + d + 1)
            .map(|i| i.saturating_sub(d).min(n - d) as f64)
            .collect()
    } else {
        Vec::new()
    };
    Shape::Curve(zumen_drawing::Edge::Spline(zumen_drawing::Spline {
        degree,
        knots,
        control: control.iter().map(|&[x, y]| at(x, y)).collect(),
        weights: Vec::new(),
        fit,
        start_tangent: None,
        end_tangent: None,
        closed: false,
        periodic: false,
        fit_tolerance: None,
        knot_parameterization: None,
    }))
}

/// 点を通る 3 次のスプラインを、弦の長さでノットを取って折れ線にする手間
#[cfg(test)]
fn fitted_work(points: &[[f64; 2]], tolerance: f64) -> u64 {
    let (knots, control) =
        zumen_geom2d::interpolate(points, None, None, zumen_geom2d::Spacing::Chord, false).unwrap();
    let (found, work) = zumen_geom2d::spline_with_work(3, &knots, &control, &[], tolerance);
    assert!(found.is_some() && work > 0);
    work
}

/// クロソイドとスプラインを折れ線にする手間は、作る点の数によらず予算に数える。区間が原点から離れた
/// クロソイドは、原点から区間の初めまで刻んで積む手間も数える。フィット点で決まるスプラインと、引出線の曲線も
/// 数える（#753・#756）
#[test]
fn curves_count_the_work_of_making_their_points() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.spaces[0].order.clear();
    let tolerance = options().tolerance.unwrap();
    let mut before = used_by(&drawing, Kind::Work);
    let mut grows = |drawing: &mut Drawing2D, shape, work: u64| {
        push(drawing, shape);
        let after = used_by(drawing, Kind::Work);
        assert!(after - before >= work, "{before} {after} {work}");
        before = after;
    };
    // A 50 の 35 m から 50 m まで。区間の刻みだけなら、点の数より 1 少ない刻みごとに 9 回
    let clothoid = zumen_geom2d::clothoid_work(50.0, 35.0, 50.0, tolerance);
    let made = zumen_geom2d::clothoid([0.0, 0.0], 50.0, 0.0, true, 35.0, 50.0, tolerance);
    assert!(clothoid > (made.len() as u64 - 1) * 9 + 1, "{clothoid}");
    grows(
        &mut drawing,
        Shape::Curve(zumen_drawing::Edge::Clothoid {
            origin: at(0.0, 0.0),
            parameter: model(50.0),
            angle: 0.0,
            counterclockwise: true,
            start: model(35.0),
            end: model(50.0),
        }),
        clothoid,
    );
    // 200 の制御点を持つ 3 次のスプライン
    let control: Vec<[f64; 2]> = (0..200).map(|i| [f64::from(i), f64::from(i % 7)]).collect();
    let Shape::Curve(zumen_drawing::Edge::Spline(made)) = spline(3, &control, Vec::new()) else {
        panic!("スプラインを作れなかった")
    };
    let (points, work) = zumen_geom2d::spline_with_work(3, &made.knots, &control, &[], tolerance);
    assert!(points.is_some() && work > 0);
    grows(&mut drawing, spline(3, &control, Vec::new()), work);
    // フィット点だけで決まるスプラインと、点を通る曲線の引出線
    let fit: Vec<[f64; 2]> = (0..50).map(|i| [f64::from(i), f64::from(i % 5)]).collect();
    let work = fitted_work(&fit, tolerance);
    let points: Vec<ModelPoint> = fit.iter().map(|&[x, y]| at(x, y)).collect();
    grows(&mut drawing, spline(3, &[], points.clone()), work);
    grows(
        &mut drawing,
        Shape::Leader(zumen_drawing::Leader {
            path: points,
            spline: true,
            arrow: Some(false),
            annotation: None,
            style: "STANDARD".to_string(),
        }),
        work,
    );
}

/// 原点から遠い短いクロソイド（A 1 の 1000 m から 1000.0001 m）と、次数 32 で 200 の制御点を持ち、座標が
/// 1e6 ずつ振れるスプラインは、作る点が少なくても、折れ線にする作業が大きい。許す誤差 1e-9 と作業量の上限
/// 2^20 では、折れ線を作り切る前に、作業量で止まる（#762・#753・#756）
#[test]
fn far_clothoids_and_high_degree_splines_stop_at_the_work_limit() {
    let mut base = lift(&SHAPES[..9]);
    base.spaces[0].order.clear();
    let options = Options {
        tolerance: Some(1e-9),
        ..options()
    };
    let used = {
        let mut budget = Budget::new(Limits::default());
        let mut diag = Diagnostics::new();
        build(
            &base,
            &options,
            &mut Cx::new(&mut budget, &mut diag, &CancelToken::new()),
        )
        .unwrap();
        budget.used(Kind::Work)
    };
    let control: Vec<[f64; 2]> = (0..200)
        .map(|i| {
            let x = f64::from(i) * 1e6;
            [x, if i % 2 == 0 { 1e6 } else { -1e6 }]
        })
        .collect();
    let clothoid = Shape::Curve(zumen_drawing::Edge::Clothoid {
        origin: at(0.0, 0.0),
        parameter: model(1.0),
        angle: 0.0,
        counterclockwise: true,
        start: model(1000.0),
        end: model(1000.0001),
    });
    for shape in [
        clothoid,
        spline(zumen_geom2d::MAX_DEGREE, &control, Vec::new()),
    ] {
        let mut drawing = base.clone();
        push(&mut drawing, shape);
        let limits = Limits::default().with(Kind::Work, Limit::Finite(used + (1 << 20)));
        let (result, _) = scene_with(&drawing, &options, limits);
        assert!(
            matches!(result, Err(Stop::Exceeded(ref e)) if e.kind == Kind::Work),
            "{:?}",
            result.err()
        );
    }
}

/// 膨らみを持つ折れ線の点は、作る前に予算の `segments` に数える。線は描くときにも同じ数を数えるので、
/// 2 回分を数える。ハッチングの輪は、作る前の 1 回だけ数える（#756）
#[test]
fn bulged_polylines_count_their_points_before_they_are_made() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.spaces[0].order.clear();
    let tolerance = options().tolerance.unwrap();
    let base = used_by(&drawing, Kind::Segments);
    // 半径 50 の円を、膨らみを持つ 2 つの区間で描く
    let circle = vec![
        Vertex {
            point: at(0.0, 0.0),
            bulge: 1.0,
        },
        Vertex {
            point: at(100.0, 0.0),
            bulge: 1.0,
        },
    ];
    let vertices: Vec<([f64; 2], f64)> = circle
        .iter()
        .map(|v| ([v.point.x, v.point.y], v.bulge))
        .collect();
    let points = zumen_geom2d::polyline_points(&vertices, true, tolerance);
    assert!(points > 100, "{points}");
    let limits = |extra: u64| Limits::default().with(Kind::Segments, Limit::Finite(base + extra));
    let stops = |drawing: &Drawing2D, extra: u64| {
        let (result, _) = scene_with(drawing, &options(), limits(extra));
        match result {
            Ok(_) => false,
            Err(Stop::Exceeded(e)) => e.kind == Kind::Segments,
            Err(stop) => panic!("{stop:?}"),
        }
    };
    let mut line = drawing.clone();
    push(
        &mut line,
        Shape::Polyline(zumen_drawing::Polyline {
            vertices: circle.clone(),
            closed: true,
            width: None,
            vertex_widths: Vec::new(),
            line_type_generation: false,
        }),
    );
    assert!(!stops(&line, 2 * points));
    assert!(stops(&line, points + points / 2));
    let mut hatch = drawing.clone();
    push(
        &mut hatch,
        Shape::Hatch(Hatch {
            loops: vec![HatchLoop {
                boundary: zumen_drawing::Boundary::Polyline {
                    vertices: circle,
                    closed: true,
                },
                external: true,
                outermost: true,
                derived: false,
                text_box: false,
                sources: Vec::new(),
            }],
            islands: Islands::Nested,
            fill: Fill::Solid,
            associative: false,
            seeds: Vec::new(),
        }),
    );
    assert!(!stops(&hatch, points));
    assert!(stops(&hatch, points / 2));
}

/// 次数が上限を超えるスプラインは、制御点で描かず、そのことを知らせる。フィット点があれば、点を通る曲線で
/// 描く（#756）
#[test]
fn splines_above_the_degree_limit_say_so() {
    let degree = zumen_geom2d::MAX_DEGREE + 1;
    let control: Vec<[f64; 2]> = (0..=degree)
        .map(|i| [f64::from(i), f64::from(i % 2)])
        .collect();
    for fit in [Vec::new(), vec![at(0.0, 0.0), at(5.0, 5.0), at(10.0, 0.0)]] {
        let mut drawing = lift(&SHAPES[..9]);
        drawing.spaces[0].order.clear();
        let fitted = !fit.is_empty();
        push(&mut drawing, spline(degree, &control, fit));
        let (_, found) = made(&drawing, &options());
        assert!(
            found.contains(&codes::SCENE_SPLINE_DEGREE_APPROXIMATED),
            "{found:?}"
        );
        // 点を結ぶ折れ線にしても、フィット点だけで決まるスプラインの知らせは返さない
        assert!(
            !found.contains(&codes::SCENE_SPLINE_APPROXIMATED),
            "{found:?}"
        );
        assert_eq!(found.contains(&codes::SCENE_CURVE_APPROXIMATED), fitted);
    }
}

#[test]
fn dimensions_without_parts_draw_lines_and_their_value() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.spaces[0].order.clear();
    let span = Span {
        piece: Piece::Text("10".to_string()),
        format: Format {
            height: Some(Scaled::Value(model(2.5))),
            ..Format::default()
        },
    };
    push(
        &mut drawing,
        Shape::Dimension(Dimension {
            kind: DimensionKind::Linear {
                first: at(0.0, 0.0),
                second: at(10.0, 0.0),
                line: at(0.0, 5.0),
                rotation: 0.0,
                oblique: 0.0,
            },
            measurement: None,
            label: Label::Override {
                content: "10".to_string(),
                spans: vec![span],
            },
            text: DimensionText {
                position: None,
                moved: false,
                rotation: None,
                attachment: None,
            },
            style: String::new(),
            block: None,
        }),
    );
    let (scene, found) = made(&drawing, &options());
    // 2 本の補助線と寸法線
    assert_eq!(scene.counts.lines, 3);
    assert_eq!(scene.counts.texts, 1);
    assert_eq!(found, vec![codes::SCENE_DIMENSION_APPROXIMATED]);
    let read = Read(&scene.bytes);
    let kinds = read.u8s(layout::ENTITY_KINDS);
    assert_eq!(kinds, vec![layout::entity_kind::DIMENSION]);
}

#[test]
fn negative_dimension_factor_uses_the_owner_even_through_a_view() {
    use zumen_drawing::{
        Affine, DimensionDisplayRecord, DimensionDisplayTarget, DimensionDisplayValues, Element,
        PaperPoint, Sheet, SheetId, SheetItem, View,
    };
    fn dimension<P>(point: impl Fn(f64, f64) -> P, angular: bool) -> Shape<P> {
        let kind = if angular {
            DimensionKind::Angular {
                vertex: point(0.0, 0.0),
                first: point(12.0, 0.0),
                second: point(0.0, 12.0),
                arc: point(6.0, 6.0),
            }
        } else {
            DimensionKind::Linear {
                first: point(0.0, 0.0),
                second: point(12.0, 0.0),
                line: point(0.0, 6.0),
                rotation: 0.0,
                oblique: 0.0,
            }
        };
        Shape::Dimension(Dimension {
            kind,
            measurement: None,
            label: Label::Measurement,
            text: DimensionText {
                position: None,
                moved: false,
                rotation: None,
                attachment: None,
            },
            style: "test".into(),
            block: None,
        })
    }
    let mut drawing = lift(&SHAPES[..9]);
    let model = &mut drawing.spaces[0].elements[0];
    model.shape = dimension(at, false);
    drawing.dimension_display.push(DimensionDisplayRecord {
        target: DimensionDisplayTarget::Style("test".to_owned()),
        values: DimensionDisplayValues {
            text_height: Some(0.25),
            linear_factor: Some(-10.0),
            ..Default::default()
        },
    });
    let id = SheetId(0);
    let on_sheet = |angular| Element {
        layer: model.layer,
        style: model.style,
        source: Default::default(),
        shape: dimension(|x, y| PaperPoint { sheet: id, x, y }, angular),
    };
    let view = View {
        space: MODEL,
        sheet: id,
        transform: Affine {
            m: [2.0, 0.0, 40.0, 0.0, 2.0, 40.0],
        },
        clip: Vec::new(),
        hidden_layers: Vec::new(),
        paper_unit: None,
        source: Default::default(),
    };
    drawing.sheets = vec![Sheet {
        id,
        name: None,
        size: None,
        source: Default::default(),
        elements: vec![on_sheet(false), on_sheet(true)],
        views: vec![view],
        order: vec![
            SheetItem::Element(0),
            SheetItem::Element(1),
            SheetItem::View(0),
        ],
    }];
    let labels = |origin| {
        let (scene, _) = made(
            &drawing,
            &Options {
                origin,
                ..options()
            },
        );
        let read = Read(&scene.bytes);
        read.u32s(layout::TEXT_STRINGS)
            .as_chunks::<2>()
            .0
            .iter()
            .map(|s| read.string(*s))
            .collect::<Vec<_>>()
    };
    assert_eq!(labels(Origin::Space(MODEL)), ["12"]);
    assert_eq!(labels(Origin::View { sheet: id, view: 0 }), ["12"]);
    assert_eq!(labels(Origin::Sheet(id)), ["120", "90°", "12"]);
}

#[test]
fn dimension_display_recreates_the_measured_lines_and_text_without_a_block() {
    use zumen_drawing::{
        DimensionDisplayRecord, DimensionDisplayTarget, DimensionDisplayValues, Hash,
    };
    let mut drawing = lift(&SHAPES[..9]);
    let element = &mut drawing.spaces[0].elements[0];
    element.shape = Shape::Dimension(Dimension {
        kind: DimensionKind::Linear {
            first: at(0.0, 0.0),
            second: at(12.0, 0.0),
            line: at(0.0, 6.0),
            rotation: 0.0,
            oblique: 0.0,
        },
        measurement: None,
        label: Label::Measurement,
        text: DimensionText {
            position: Some(at(6.0, 6.225)),
            moved: false,
            rotation: None,
            attachment: None,
        },
        style: "test".to_owned(),
        block: None,
    });
    drawing.dimension_display = vec![
        DimensionDisplayRecord {
            target: DimensionDisplayTarget::Style("TEST".to_owned()),
            values: DimensionDisplayValues {
                extension_offset: Some(0.35),
                extension_beyond: Some(0.4),
                text_height: Some(0.125),
                text_gap: Some(0.05),
                text_vertical_placement: Some(1),
                linear_precision: Some(2),
                linear_factor: Some(10.0),
                ..Default::default()
            },
        },
        DimensionDisplayRecord {
            target: DimensionDisplayTarget::Element {
                id: "space/0/hA1".to_owned(),
                basis: Hash::element(element),
            },
            values: DimensionDisplayValues {
                scale: Some(2.0),
                tick_size: Some(0.25),
                linear_factor: Some(100.0),
                linear_precision: Some(0),
                ..Default::default()
            },
        },
    ];
    let (scene, codes) = made(&drawing, &options());
    assert_eq!(codes, vec![codes::SCENE_DIMENSION_APPROXIMATED]);
    assert_eq!((scene.counts.lines, scene.counts.texts), (5, 1));
    let read = Read(&scene.bytes);
    let origin = read.f64s(layout::CHUNK_ORIGINS);
    let xy = read.f32s(layout::LINE_XY);
    let points: Vec<_> = xy
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| [origin[0] + f64::from(p[0]), origin[1] + f64::from(p[1])])
        .collect();
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs().max((a[1] - b[1]).abs()) < 1e-5;
    for [a, b] in [
        [[0.0, 0.7], [0.0, 6.8]],
        [[12.0, 0.7], [12.0, 6.8]],
        [[0.0, 6.0], [12.0, 6.0]],
        [[-0.5, 5.5], [0.5, 6.5]],
        [[11.5, 5.5], [12.5, 6.5]],
    ] {
        assert!(
            points
                .as_chunks::<2>()
                .0
                .iter()
                .any(|s| (near(s[0], a) && near(s[1], b)) || (near(s[0], b) && near(s[1], a)))
        );
    }
    assert_eq!(
        read.string(read.u32s(layout::TEXT_STRINGS).try_into().unwrap()),
        "1200"
    );
    assert_eq!(read.f32s(layout::TEXT_HEIGHTS), [0.25]);
    let text_at = |scene: &Scene| {
        let read = Read(&scene.bytes);
        let origin = read.f64s(layout::CHUNK_ORIGINS);
        let xy = read.f32s(layout::TEXT_XY);
        [origin[0] + f64::from(xy[0]), origin[1] + f64::from(xy[1])]
    };
    assert!(near(text_at(&scene), [6.0, 6.225]));
    // 保存された文字の中央は以前の高さ 0.25 の位置。自動配置は新しい高さを使う。
    drawing.dimension_display[0].values.text_height = Some(0.375);
    let (taller, _) = made(&drawing, &options());
    assert!(near(text_at(&taller), [6.0, 6.475]));
    let element = &mut drawing.spaces[0].elements[0];
    if let Shape::Dimension(dim) = &mut element.shape {
        dim.text.moved = true;
    }
    if let DimensionDisplayTarget::Element { basis, .. } = &mut drawing.dimension_display[1].target
    {
        *basis = Hash::element(element);
    }
    let (moved, _) = made(&drawing, &options());
    assert!(near(text_at(&moved), [6.0, 6.225]));

    let local = &mut drawing.dimension_display[1].values;
    local.suppress_first_extension = Some(true);
    local.tick_size = Some(0.0);
    let (revised, _) = made(&drawing, &options());
    assert_eq!((revised.counts.lines, revised.counts.texts), (2, 1));

    // 表示設定を持たない旧モデルの目盛りは、従来どおり斜線の全長として描く。
    drawing.dimension_display.clear();
    drawing
        .dimension_styles
        .push(zumen_drawing::DimensionStyle {
            name: "test".into(),
            ends: [
                zumen_drawing::Arrowhead::Default,
                zumen_drawing::Arrowhead::Default,
            ],
            leader: zumen_drawing::Arrowhead::Default,
            size: 0.0,
            tick: Some(0.5),
            scale: 1.0,
            source: zumen_base::Ref::default(),
        });
    let (legacy, _) = made(&drawing, &options());
    assert_eq!((legacy.counts.lines, legacy.counts.texts), (5, 0));
    let xy = Read(&legacy.bytes).f32s(layout::LINE_XY);
    for [ax, ay, bx, by] in xy[12..].as_chunks::<4>().0 {
        assert!((libm::hypotf(bx - ax, by - ay) - 0.5).abs() < 1e-5);
    }
}

#[test]
fn dimensions_with_parts_draw_their_block() {
    let text = [
        (0, "SECTION"),
        (2, "BLOCKS"),
        (0, "BLOCK"),
        (2, "*D1"),
        (70, "1"),
        (10, "0"),
        (20, "0"),
        (0, "LINE"),
        (8, "0"),
        (10, "0"),
        (20, "5"),
        (11, "10"),
        (21, "5"),
        (0, "ENDBLK"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "ENTITIES"),
        (0, "DIMENSION"),
        (5, "D0"),
        (8, "0"),
        (2, "*D1"),
        (10, "0"),
        (20, "5"),
        (11, "5"),
        (21, "6"),
        (70, "32"),
        (13, "0"),
        (23, "0"),
        (14, "10"),
        (24, "0"),
        (50, "0"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ]
    .iter()
    .map(|(code, value)| format!("{code:>3}\n{value}\n"))
    .collect::<String>();
    let file = testkit::read::<Dxf>(text.as_bytes()).0.unwrap();
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let drawing = file
        .lift(&mut Cx::new(&mut budget, &mut diag, &CancelToken::new()))
        .unwrap();
    let model = drawing
        .spaces
        .iter()
        .find(|s| !s.elements.is_empty())
        .unwrap()
        .id;
    let mut options = options();
    options.origin = Origin::Space(model);
    let (scene, found) = made(&drawing, &options);
    assert_eq!(scene.counts.lines, 1);
    assert!(found.is_empty(), "{found:?}");
    let read = Read(&scene.bytes);
    // 部品の線は、部品の要素として返し、道筋に寸法を持つ
    assert_eq!(
        read.u8s(layout::ENTITY_KINDS),
        vec![layout::entity_kind::LINE]
    );
    assert_eq!(read.u32s(layout::STEP_IDS).len(), 2);
}

#[test]
fn leaders_draw_their_path_and_arrowhead() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.spaces[0].order.clear();
    drawing
        .dimension_styles
        .push(zumen_drawing::DimensionStyle {
            name: "STANDARD".to_string(),
            ends: [
                zumen_drawing::Arrowhead::Default,
                zumen_drawing::Arrowhead::Default,
            ],
            leader: zumen_drawing::Arrowhead::Default,
            size: 2.0,
            tick: None,
            scale: 1.0,
            source: drawing.spaces[0].elements[0].source.clone(),
        });
    push(
        &mut drawing,
        Shape::Leader(zumen_drawing::Leader {
            path: vec![at(0.0, 0.0), at(10.0, 0.0), at(15.0, 5.0)],
            spline: false,
            arrow: None,
            annotation: None,
            style: "STANDARD".to_string(),
        }),
    );
    let (scene, found) = made(&drawing, &options());
    assert_eq!((scene.counts.lines, scene.counts.faces), (1, 1));
    assert!(found.is_empty(), "{found:?}");
    // 矢印の先は経路の始まりで、長さは寸法スタイルの大きさ
    let xy = Read(&scene.bytes).f32s(layout::FACE_XY);
    let origin = Read(&scene.bytes).f64s(layout::CHUNK_ORIGINS);
    let xs: Vec<f64> = xy.chunks(2).map(|p| f64::from(p[0]) + origin[0]).collect();
    assert!(
        (xs[0] - 0.0).abs() < 1e-6 && (xs[1] - 2.0).abs() < 1e-6,
        "{xs:?}"
    );
    // 寸法スタイルがなければ、端部記号を描かない
    if let Shape::Leader(leader) = &mut drawing.spaces[0].elements[1].shape {
        leader.style = "NONE".to_string();
    }
    let (_, found) = made(&drawing, &options());
    assert_eq!(found, vec![codes::SCENE_ARROWHEAD_DROPPED]);
}

#[test]
fn tables_without_parts_draw_cells() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.spaces[0].order.clear();
    let cell = |text: &str| zumen_drawing::Cell {
        content: zumen_drawing::CellContent::Text {
            content: text.to_string(),
            spans: vec![Span {
                piece: Piece::Text(text.to_string()),
                format: Format::default(),
            }],
        },
        span: [1, 1],
        covered: false,
        value: None,
        rotation: 0.0,
        format: zumen_drawing::CellFormat {
            text_height: Some(model(1.0)),
            ..zumen_drawing::CellFormat::default()
        },
    };
    let mut wide = cell("A");
    wide.span = [2, 1];
    let mut covered = cell("");
    covered.covered = true;
    push(
        &mut drawing,
        Shape::Table(zumen_drawing::Table {
            position: at(0.0, 10.0),
            direction: [1.0, 0.0],
            row_heights: vec![model(5.0), model(5.0)],
            column_widths: vec![model(10.0), model(10.0)],
            cells: vec![wide, covered, cell("B"), cell("C")],
            style: None,
            formats: None,
            drawn: None,
        }),
    );
    let (scene, found) = made(&drawing, &options());
    // 外の右と下の 2 本と、覆われないセルごとに上と左の 2 本
    assert_eq!(scene.counts.lines, 2 + 3 * 2);
    assert_eq!(scene.counts.texts, 3);
    assert_eq!(found, vec![codes::SCENE_TABLE_APPROXIMATED]);

    // 結合の数がいちばん大きくても、表の端までにする。32 ビットの usize では、足すとあふれていた
    let Some(Shape::Table(table)) = drawing.spaces[0]
        .elements
        .last_mut()
        .map(|element| &mut element.shape)
    else {
        panic!("表の要素")
    };
    table.cells[3].span = [u32::MAX, u32::MAX];
    let (scene, _) = made(&drawing, &options());
    assert_eq!(scene.counts.lines, 2 + 3 * 2);
}

#[test]
fn regions_filter_items_inside_the_chunks() {
    let drawing = lift(SHAPES);
    let mut options = options();
    // 1 つの塊の中で、範囲に重なる描くものだけを残す。円と点は落とす。文字は字数と高さで大きめに囲むので残す
    options.region = Some([4.0, -1.0, 6.0, 1.0]);
    let (scene, _) = made(&drawing, &options);
    assert_eq!(scene.counts.chunks, 1);
    assert_eq!(scene.counts.lines, 1);
    assert_eq!(scene.counts.texts, 1);
    assert_eq!(scene.counts.points, 0);
    // 要素ごとの表も、残る描くものが引く行だけにする
    let read = Read(&scene.bytes);
    assert_eq!(
        read.u8s(layout::ENTITY_KINDS),
        vec![layout::entity_kind::LINE, layout::entity_kind::TEXT]
    );
    assert_eq!(read.u32s(layout::UNIT_ENTITIES), vec![0, 1]);
    let ids = read.u32s(layout::ENTITY_IDS);
    let full = made(&drawing, &self::options()).0;
    let all = Read(&full.bytes).u32s(layout::ENTITY_IDS);
    assert_eq!(
        read.string([ids[0], ids[1]]),
        Read(&full.bytes).string([all[0], all[1]])
    );
    assert!(read.u8s(layout::STRINGS).len() < Read(&full.bytes).u8s(layout::STRINGS).len());
}

#[test]
fn formatted_spans_keep_their_color_and_height_meaning() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.spaces[0].order.clear();
    let red = Color {
        rgb: Some([255, 0, 0]),
        code: None,
    };
    push(
        &mut drawing,
        Shape::Formatted(zumen_drawing::FormattedText {
            content: String::new(),
            spans: vec![
                Span {
                    piece: Piece::Text("a".to_string()),
                    format: Format::default(),
                },
                Span {
                    piece: Piece::Text("b".to_string()),
                    format: Format {
                        color: Some(Inherit::Own(red)),
                        ..Format::default()
                    },
                },
            ],
            height: Height {
                value: model(2.0),
                meaning: HeightMeaning::Em,
            },
            point: at(0.0, 0.0),
            horizontal: zumen_drawing::Horizontal::Left,
            vertical: zumen_drawing::Vertical::Top,
            rotation: zumen_drawing::Rotation::Angle(0.0),
            width: None,
            frame_height: None,
            flow: zumen_drawing::Flow::LeftToRight,
            line_spacing: zumen_drawing::LineSpacing {
                factor: 1.0,
                exact: false,
            },
            background: None,
            style: String::new(),
        }),
    );
    let (scene, _) = made(&drawing, &options());
    let read = Read(&scene.bytes);
    let units = read.u32s(layout::TEXT_UNITS);
    assert_ne!(units[0], units[1]);
    let colors = read.u32s(layout::UNIT_COLORS);
    let second = colors[units[1] as usize] as usize;
    assert_eq!(
        read.u8s(layout::COLOR_RGBA)[second * 4..second * 4 + 4],
        [255, 0, 0, 255]
    );
    // 同じ要素の単位
    let entities = read.u32s(layout::UNIT_ENTITIES);
    assert_eq!(entities[units[0] as usize], entities[units[1] as usize]);
    let flags = read.u8s(layout::TEXT_FLAGS);
    assert!(flags.iter().all(|f| f & layout::text_flag::HEIGHT_EM != 0));
}

#[test]
fn underlays_clip_and_include_dwf() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.spaces[0].order.clear();
    let resource = zumen_drawing::Resource {
        path: "a.dwf".to_string(),
        definition: drawing.spaces[0].elements[0].source.clone(),
    };
    push(
        &mut drawing,
        Shape::Underlay(zumen_drawing::Underlay {
            kind: zumen_drawing::UnderlayKind::Dwf,
            resource: resource.clone(),
            page: None,
            frame: zumen_drawing::UnderlayFrame::Scaled {
                origin: at(10.0, 0.0),
                scale: [model(2.0), model(2.0)],
                rotation: 0.0,
            },
            clip: Some(zumen_drawing::Clip {
                vertices: vec![[0.0, 0.0], [1.0, 1.0]],
                inverted: false,
            }),
            visible: true,
        }),
    );
    // 画素の格子の切り抜きは、左上の画素の中心を原点とし、下へ進む
    push(
        &mut drawing,
        Shape::Underlay(zumen_drawing::Underlay {
            kind: zumen_drawing::UnderlayKind::Image,
            resource,
            page: None,
            frame: zumen_drawing::UnderlayFrame::Pixels {
                size: [10.0, 10.0],
                origin: at(0.0, 0.0),
                right: at(10.0, 0.0),
                top: at(0.0, 10.0),
            },
            clip: Some(zumen_drawing::Clip {
                vertices: vec![[-0.5, -0.5], [4.5, 4.5]],
                inverted: false,
            }),
            visible: true,
        }),
    );
    let (scene, found) = made(&drawing, &options());
    assert!(found.is_empty(), "{found:?}");
    let read = Read(&scene.bytes);
    assert_eq!(
        read.u8s(layout::IMAGE_KINDS),
        vec![layout::image_kind::DWF, layout::image_kind::IMAGE]
    );
    let clip = read.f64s(layout::CLIP_XY);
    assert_eq!(&clip[..4], &[10.0, 0.0, 12.0, 0.0]);
    // 左上の 5×5 画素は、(0, 5)〜(5, 10)
    assert_eq!(&clip[8..12], &[0.0, 10.0, 5.0, 10.0]);
    assert_eq!(&clip[12..14], &[5.0, 5.0]);
}

#[test]
fn line_type_text_marks_are_placed_along_the_line() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.line_types.push(LineType {
        id: LineTypeId(90),
        name: "GAS".to_string(),
        definition: Some(LineTypeDefinition {
            description: String::new(),
            pattern: vec![3.0, -2.0],
            basis: PatternBasis::Element,
            marks: vec![
                zumen_drawing::LineTypeMark {
                    index: 1,
                    content: zumen_drawing::MarkContent::Text {
                        content: "G".to_string(),
                        style: None,
                    },
                    scale: 0.5,
                    rotation: 0.0,
                    rotation_basis: zumen_drawing::MarkRotation::Relative,
                    offset: [0.5, -0.25],
                },
                zumen_drawing::LineTypeMark {
                    index: 0,
                    content: zumen_drawing::MarkContent::Shape {
                        font: None,
                        number: 1,
                    },
                    scale: 1.0,
                    rotation: 0.0,
                    rotation_basis: zumen_drawing::MarkRotation::Relative,
                    offset: [0.0, 0.0],
                },
            ],
        }),
        source: drawing.spaces[0].elements[0].source.clone(),
    });
    drawing.spaces[0].elements[0].style.line_type = Inherit::Own(LineTypeId(90));
    let (scene, found) = made(&drawing, &options());
    // 長さ 10 の線に、間の始まり 1.5 と 6.5 で 2 つの文字
    assert_eq!(scene.counts.texts, 2);
    assert_eq!(found, vec![codes::SCENE_LINE_TYPE_SHAPE_DROPPED]);
    let read = Read(&scene.bytes);
    let origin = read.f64s(layout::CHUNK_ORIGINS);
    let xy = read.f32s(layout::TEXT_XY);
    assert!((f64::from(xy[0]) + origin[0] - 2.0).abs() < 1e-6);
    assert!((f64::from(xy[1]) + origin[1] + 0.25).abs() < 1e-6);
    assert_eq!(read.f32s(layout::TEXT_HEIGHTS)[0], 0.5);
}

#[test]
fn counts_vertices_against_the_segment_budget() {
    let drawing = lift(SHAPES);
    let mut limits = Limits::default();
    limits.set(Kind::Segments, Limit::Finite(5));
    let (result, _) = scene_with(&drawing, &options(), limits);
    assert!(matches!(result, Err(Stop::Exceeded(_))));
}

#[test]
fn same_drawing_gives_the_same_bytes() {
    let drawing = lift(SHAPES);
    let mut options = options();
    options.tolerance = None;
    let (a, _) = made(&drawing, &options);
    let (b, _) = made(&drawing, &options);
    assert_eq!(a.bytes, b.bytes);
    // 空間からの既定の許容差は、範囲の対角線の 1/50000
    assert!(a.tolerance > 0.0 && a.tolerance < 0.01);
}

/// テストの中で組み立てた TrueType のフォント（zumen-text の font のテストの `outlined` と同じバイト列）。
/// em 1000・大文字の高さ 700。字形は .notdef（四角）・`H`（2 つの長方形）・`g`（2 次曲線の菱形）・空白・
/// `I`（`H` と `g` を並べた複合の字形）
const FONT: &[&str] = &[
    "0001000000080000000000004f532f32000000000000008c00000060636d617000000000000000ec0000004c676c7966",
    "00000000000001380000007c6865616400000000000001b4000000366868656100000000000001ec00000024686d7478",
    "0000000000000210000000106c6f63610000000000000220000000186d61787000000000000002380000000600040000",
    "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
    "000000000000000000000000000000000320ff380000000000000000000000000000000002bc00000000000000000001",
    "0003000a0000000c000c0000000000400000000000000004000000200000002000000003000000480000004800000001",
    "00000049000000490000000400000067000000670000000200010032000001c202bc0003000033211121320190fe7002",
    "bc00000000020000000002bc02d0000300070000313311230133112364640258646402d0fd3002d00001001eff2e0208",
    "01e00003000004120a010113f5f5f5d201590159fea70000ffff0000000002bc02d0002b0001000a0014200000020002",
    "fb0300000001000000000000000000005f0f3cf5000003e8000000000000000000000000000000000000000000000000",
    "000000000000000100000000000100000384ff0600000000000000000000000000000000000000000000000000000004",
    "01f4000002bc00000226000000fa0000000000000000001c0000004000000060000000600000007c0000500000050000",
];

#[cfg(test)]
fn font_bytes() -> Vec<u8> {
    let hex: String = FONT.concat();
    hex.as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

#[cfg(test)]
fn with_fonts(drawing: &Drawing2D, fonts: &FontSet<'_>) -> (Scene, Vec<Code>) {
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let scene = build_with(
        drawing,
        &options(),
        fonts,
        &mut Cx::new(&mut budget, &mut diag, &CancelToken::new()),
    )
    .map_err(|(stop, _)| stop)
    .unwrap();
    (scene, diag.iter().map(|d| d.code()).collect())
}

const GLYPH_TEXT: &[(i16, &str)] = &[
    (0, "TEXT"),
    (5, "B1"),
    (8, "0"),
    (10, "1"),
    (20, "2"),
    (40, "7"),
    (1, "HgIQ"),
];

#[test]
fn texts_are_placed_with_the_glyphs_of_the_fonts() {
    let drawing = lift(GLYPH_TEXT);
    let data = font_bytes();
    let mut fonts = FontSet::default();
    assert!(fonts.add(None, Face::parse(&data, 0).unwrap()));
    assert!(!fonts.add(None, Face::parse(&data, 0).unwrap()));
    fonts.declare("dxf.TEXT.40", Reference::CapHeight);
    let (scene, found) = with_fonts(&drawing, &fonts);
    // 文字スタイルのフォントの名前がないので既定のフォントで置き、Q はフォントにない
    assert!(found.contains(&codes::SCENE_FONT_ASSUMED));
    assert!(found.contains(&codes::SCENE_GLYPH_MISSING));
    assert!(!found.contains(&codes::SCENE_TEXT_HEIGHT_ASSUMED));
    assert_eq!(scene.counts.glyphs, 4);
    let read = Read(&scene.bytes);
    assert_eq!(read.u32s(layout::TEXT_GLYPHS), vec![0]);
    // H・g・I・.notdef の 4 つの形
    assert_eq!(read.u32s(layout::GLYPH_SHAPES), vec![0, 1, 2, 3]);
    let axes = read.f32s(layout::GLYPH_AXES);
    assert_eq!(axes[..4], [0.01, 0.0, 0.0, 0.01]);
    let origin = read.f64s(layout::CHUNK_ORIGINS);
    let xy = read.f32s(layout::GLYPH_XY);
    assert!((f64::from(xy[0]) + origin[0] - 1.0).abs() < 1e-6);
    assert!((f64::from(xy[1]) + origin[1] - 2.0).abs() < 1e-6);
    // g の送りの始まりは H の送り 700 の後
    assert!((f64::from(xy[2]) + origin[0] - 8.0).abs() < 1e-5);
    // H は 4 点の輪が 2 つ、I は H の 2 つと g の 1 つ、.notdef は 1 つ
    let rings = read.u32s(layout::SHAPE_RINGS);
    assert_eq!(rings, vec![0, 2, 3, 6]);
    let vertices = read.u32s(layout::OUTLINE_VERTICES);
    assert_eq!(vertices[..3], [0, 4, 8]);
    assert_eq!(read.f32s(layout::OUTLINE_XY)[..4], [0.0, 0.0, 100.0, 0.0]);
    // 高さは大文字の高さのまま
    assert_eq!(read.f32s(layout::TEXT_HEIGHTS), vec![7.0]);

    // 決めなければ、TEXT の高さは A の字形の上に当たる（決定 0246）。A がないので大文字の高さで置く
    let mut fonts = FontSet::default();
    fonts.add(None, Face::parse(&data, 0).unwrap());
    let (scene, found) = with_fonts(&drawing, &fonts);
    assert!(!found.contains(&codes::SCENE_TEXT_HEIGHT_ASSUMED));
    assert_eq!(Read(&scene.bytes).f32s(layout::GLYPH_AXES)[..4], axes[..4]);
}

#[test]
fn heights_are_converted_to_cap_heights_with_the_font() {
    let mut drawing = lift(GLYPH_TEXT);
    drawing.spaces[0].order.clear();
    let stack = Span {
        piece: Piece::Stack {
            upper: "H".to_string(),
            lower: "gg".to_string(),
            kind: zumen_drawing::StackKind::Horizontal,
        },
        format: Format::default(),
    };
    push(
        &mut drawing,
        Shape::Formatted(zumen_drawing::FormattedText {
            content: String::new(),
            spans: vec![
                Span {
                    piece: Piece::Text("H".to_string()),
                    format: Format::default(),
                },
                stack,
            ],
            height: Height {
                value: model(10.0),
                meaning: HeightMeaning::Em,
            },
            point: at(0.0, 0.0),
            horizontal: zumen_drawing::Horizontal::Left,
            vertical: zumen_drawing::Vertical::Top,
            rotation: zumen_drawing::Rotation::Angle(0.0),
            width: None,
            frame_height: None,
            flow: zumen_drawing::Flow::LeftToRight,
            line_spacing: zumen_drawing::LineSpacing {
                factor: 1.0,
                exact: false,
            },
            background: None,
            style: String::new(),
        }),
    );
    let data = font_bytes();
    let mut fonts = FontSet::default();
    fonts.add(None, Face::parse(&data, 0).unwrap());
    let (scene, _) = with_fonts(&drawing, &fonts);
    let read = Read(&scene.bytes);
    // em 10 は大文字の高さ 7。高さの意味のフラグは外す
    assert_eq!(read.f32s(layout::TEXT_HEIGHTS), vec![7.0, 7.0, 7.0]);
    assert!(
        read.u8s(layout::TEXT_FLAGS)
            .iter()
            .all(|f| f & (layout::text_flag::HEIGHT_EM | layout::text_flag::HEIGHT_FRAME) == 0)
    );
    // 本文の H、重ねた上の H、下の g と g
    assert_eq!(read.u32s(layout::TEXT_GLYPHS), vec![0, 1, 2]);
    assert_eq!(scene.counts.glyphs, 4);
    // 重ねた文字の線
    assert_eq!(scene.counts.lines, 1);
}

#[test]
fn texts_without_a_matching_font_keep_only_their_strings() {
    let drawing = lift(GLYPH_TEXT);
    let data = font_bytes();
    let mut fonts = FontSet::default();
    fonts.add(Some("romans.shx"), Face::parse(&data, 0).unwrap());
    let (scene, found) = with_fonts(&drawing, &fonts);
    assert!(found.contains(&codes::SCENE_FONT_MISSING));
    assert_eq!(scene.counts.glyphs, 0);
    let read = Read(&scene.bytes);
    assert_eq!(read.u32s(layout::TEXT_GLYPHS), vec![0]);
    assert!(read.section(layout::SHAPE_RINGS).is_empty());
    // フォントを渡さなければ、字形の診断も返さない
    let (_, found) = with_fonts(&drawing, &FontSet::default());
    assert!(!found.contains(&codes::SCENE_FONT_MISSING));
}

#[test]
fn line_type_text_marks_use_the_glyphs() {
    let mut drawing = lift(&SHAPES[..9]);
    drawing.line_types.push(LineType {
        id: LineTypeId(90),
        name: "GAS".to_string(),
        definition: Some(LineTypeDefinition {
            description: String::new(),
            pattern: vec![3.0, -2.0],
            basis: PatternBasis::Element,
            marks: vec![zumen_drawing::LineTypeMark {
                index: 1,
                content: zumen_drawing::MarkContent::Text {
                    content: "H".to_string(),
                    style: None,
                },
                scale: 0.7,
                rotation: 0.0,
                rotation_basis: zumen_drawing::MarkRotation::Relative,
                offset: [0.0, 0.0],
            }],
        }),
        source: drawing.spaces[0].elements[0].source.clone(),
    });
    drawing.spaces[0].elements[0].style.line_type = Inherit::Own(LineTypeId(90));
    let data = font_bytes();
    let mut fonts = FontSet::default();
    fonts.add(None, Face::parse(&data, 0).unwrap());
    let (scene, found) = with_fonts(&drawing, &fonts);
    // 線種の文字の高さは TEXT の高さと同じ意味とみなし、決めた意味を使う
    assert!(!found.contains(&codes::SCENE_TEXT_HEIGHT_ASSUMED));
    assert_eq!(scene.counts.texts, 2);
    assert_eq!(scene.counts.glyphs, 2);
    let read = Read(&scene.bytes);
    // 2 つの文字が同じ形を引く
    assert_eq!(read.u32s(layout::GLYPH_SHAPES), vec![0, 0]);
    assert_eq!(read.f32s(layout::GLYPH_AXES)[..4], [0.001, 0.0, 0.0, 0.001]);
}

#[cfg(test)]
fn clipped_grid(cells: u32, layer_count: u32) -> Drawing2D {
    use zumen_drawing::{Clip, Grid, LayerId, Symbol, SymbolDefinition, SymbolKey};
    let mut drawing = lift(&SHAPES[..9]);
    let base = drawing.layers[0].clone();
    drawing.layers = (0..layer_count)
        .map(|id| {
            let mut layer = base.clone();
            layer.id = LayerId(id);
            layer
        })
        .collect();
    let mut space = drawing.spaces[0].clone();
    space.id = SpaceId(1);
    space.elements[0].layer = LayerId(layer_count - 1);
    if let Shape::Line { start, end } = &mut space.elements[0].shape {
        start.space = space.id;
        end.space = space.id;
    }
    space.elements.push(space.elements[0].clone());
    space.order = vec![0, 1];
    let key = SymbolKey {
        namespace: "test".into(),
        name: "clipped".into(),
    };
    drawing.symbols.push(SymbolDefinition {
        key: key.clone(),
        space,
        base: None,
        attributes: Vec::new(),
        anonymous: false,
        external: None,
        source: Default::default(),
    });
    drawing.spaces[0].elements[0].shape = Shape::Symbol(Symbol {
        key,
        position: at(0.0, 0.0),
        scale: [1.0, 1.0],
        rotation: 0.0,
        grid: Some(Grid {
            columns: cells,
            rows: 1,
            column_spacing: model(10.0),
            row_spacing: model(10.0),
        }),
        attributes: Vec::new(),
        clip: Some(Clip {
            vertices: vec![[0.0, 0.0], [1.0, 1.0]],
            inverted: false,
        }),
    });
    drawing
}

#[test]
fn clipped_grids_reuse_equal_clips_and_keep_distinct_placements_in_order() {
    let drawing = clipped_grid(2048, 4096);
    let (scene, found) = made(&drawing, &options());
    assert!(found.is_empty());
    let read = Read(&scene.bytes);
    let units = read.u32s(layout::UNIT_CLIPS);
    assert_eq!(units, (0..2048).flat_map(|n| [n, n]).collect::<Vec<_>>());
    assert_eq!(read.f64s(layout::CLIP_XY).len(), 2048 * 8);
    assert_eq!(
        read.u32s(layout::STEP_CELLS),
        (0..2048).flat_map(|n| [n, 0, n, 0]).collect::<Vec<_>>()
    );
    let stopped = scene_with(
        &drawing,
        &options(),
        Limits::default().with(Kind::DecodedBytes, Limit::Finite(4096)),
    )
    .0;
    assert!(matches!(stopped, Err(Stop::Exceeded(e)) if e.kind == Kind::DecodedBytes));
}

#[test]
#[ignore = "配置・切り抜き・レイヤの数を増やして release で測る"]
// 計測用のテストだけが時計を読み、所要時間を表示する。
#[allow(clippy::disallowed_methods, clippy::print_stderr)]
fn measure_indexed_clipped_grids_and_layers() {
    for n in [5_000, 10_000, 20_000] {
        let drawing = clipped_grid(n, n);
        let start = std::time::Instant::now();
        let (scene, found) = made(&drawing, &options());
        assert!(found.is_empty());
        assert_eq!(scene.counts.lines, u64::from(n * 2));
        eprintln!(
            "{n} cells/layers: {:?}, {} bytes",
            start.elapsed(),
            scene.bytes.len()
        );
    }
}

fn build_test_shx_shapes(shapes: &[(u16, &[u8])]) -> Vec<u8> {
    let mut out = b"AutoCAD-86 shapes 1.0\r\n\x1a".to_vec();
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&255u16.to_le_bytes());
    out.extend_from_slice(&((shapes.len() + 1) as u16).to_le_bytes());
    let info = [b's', b'h', b'x', 0, 10, 2, 2];
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(info.len() as u16).to_le_bytes());
    for &(code, bc) in shapes {
        out.extend_from_slice(&code.to_le_bytes());
        out.extend_from_slice(&((1 + bc.len()) as u16).to_le_bytes());
    }
    out.extend_from_slice(&info);
    for &(_, bc) in shapes {
        out.push(0);
        out.extend_from_slice(bc);
    }
    out
}

fn build_test_bigfont(shapes: &[(u16, &[u8])]) -> Vec<u8> {
    let mut out = b"AutoCAD-86 bigfont 1.0\r\n\x1a".to_vec();
    out.extend_from_slice(&8u16.to_le_bytes());
    let count = (shapes.len() + 1) as u16;
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&0x81u16.to_le_bytes());
    out.extend_from_slice(&0x9fu16.to_le_bytes());
    out.extend_from_slice(&0xe0u16.to_le_bytes());
    out.extend_from_slice(&0xfcu16.to_le_bytes());
    let info = [b'b', b'f', 0, 20, 4, 0, 0];
    let mut data_off = (out.len() + usize::from(count) * 8) as u32;
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(info.len() as u16).to_le_bytes());
    out.extend_from_slice(&data_off.to_le_bytes());
    data_off += info.len() as u32;
    for &(code, bc) in shapes {
        let len = (3 + bc.len()) as u16;
        out.extend_from_slice(&code.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&data_off.to_le_bytes());
        data_off += u32::from(len);
    }
    out.extend_from_slice(&info);
    for &(code, bc) in shapes {
        let [hi, lo] = code.to_be_bytes();
        out.push(hi);
        out.push(lo);
        out.push(0);
        out.extend_from_slice(bc);
    }
    out
}

#[test]
fn lays_shx_and_bigfont_strokes_and_reports_diagnostics() {
    let raw_dxf = "  0\nSECTION\n  2\nHEADER\n  9\n$ACADVER\n  1\nAC1027\n  9\n$INSUNITS\n 70\n4\n  0\nENDSEC\n\
  0\nSECTION\n  2\nTABLES\n  0\nTABLE\n  2\nSTYLE\n 70\n1\n\
  0\nSTYLE\n  2\nJP\n 70\n0\n 40\n0.0\n 41\n1.0\n 50\n0.0\n 71\n0\n  3\nsimplex.shx\n  4\nbigfont.shx\n\
  0\nENDTAB\n  0\nENDSEC\n\
  0\nSECTION\n  2\nENTITIES\n\
  0\nTEXT\n  5\n10\n  8\n0\n  7\nJP\n 10\n0.0\n 20\n0.0\n 40\n5.0\n  1\nL図!?\n\
  0\nENDSEC\n  0\nEOF\n";
    let file = testkit::read::<Dxf>(raw_dxf.as_bytes()).0.unwrap();
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let drawing = file
        .lift(&mut Cx::new(&mut budget, &mut diag, &cancel))
        .unwrap();

    // 'L': 2 頂点の折れ線 1 本（3 点）、'!': 未対応命令 0x0F、'?': 未定義
    let primary_bytes = build_test_shx_shapes(&[
        (b'L'.into(), &[0x01, 0xa4, 0xac, 0x60, 0x02, 0x20, 0x00]),
        (b'!'.into(), &[0x0f, 0x00]),
    ]);
    // Shift_JIS '図' (0x907D): above = 20（主フォント above = 10 の 2 倍 → 1/2 に自動縮尺）
    let big_bytes = build_test_bigfont(&[(
        0x907d,
        &[
            0x01,
            0x08,
            0,
            20,
            0x08,
            20,
            0,
            0x08,
            0,
            (-20i8) as u8,
            0x08,
            (-20i8) as u8,
            0,
            0x02,
            0x08,
            24,
            0,
            0x00,
        ],
    )]);

    let mut parse_cx = Cx::new(&mut budget, &mut diag, &cancel);
    let primary_shx = ShxFont::parse(&primary_bytes, &mut parse_cx).unwrap();
    let big_shx = ShxFont::parse(&big_bytes, &mut parse_cx).unwrap();

    // 拡張子を除いた幹（"simplex" / "bigfont"）で登録しても、DXF の "simplex.shx" / "bigfont.shx" と一致する
    let mut fonts = FontSet::default();
    assert!(fonts.add(Some("simplex"), primary_shx));
    assert!(fonts.add(Some("bigfont"), big_shx));

    let mut scene_diag = Diagnostics::new();
    let scene = build_with(
        &drawing,
        &options(),
        &fonts,
        &mut Cx::new(&mut budget, &mut scene_diag, &cancel),
    )
    .unwrap();

    // 'L' と '図' のストロークがそれぞれ開いた折れ線としてシーンに出る
    assert_eq!(scene.counts.lines, 2);
    assert_eq!(scene.counts.texts, 1);

    let read = Read(&scene.bytes);
    let line_xy = read.f32s(layout::LINE_XY);
    // 'L' は height = 5.0（above = 10 → 0.5 倍）で高さ 5.0、'図' は bigfont above = 20 → 0.25 倍で同じ高さ 5.0
    let max_y = line_xy
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[_, y]| y)
        .fold(f32::NEG_INFINITY, f32::max);
    assert!((max_y - 5.0).abs() < 1e-4, "max_y = {max_y}");

    let codes_found: Vec<Code> = scene_diag.iter().map(|d| d.code()).collect();
    assert!(codes_found.contains(&codes::SCENE_GLYPH_MISSING));
    assert!(codes_found.contains(&codes::SCENE_SHX_OPCODE_UNSUPPORTED));
    assert!(!codes_found.contains(&codes::SCENE_FONT_ASSUMED));
    assert!(!codes_found.contains(&codes::SCENE_FONT_MISSING));
}
