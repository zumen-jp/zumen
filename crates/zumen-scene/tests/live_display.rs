//! 常駐 2D 表示バッファー（ZLDP 版 2・`LiveDisplay`）の寸法・ハッチング・実字形・64 行ブロック差分・
//! `zumen-scene` との幾何・範囲・ID 選択整合・予算と中断の原子性の検査（#952）。

use std::path::Path;

use zumen_acad::Dxf;
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits, Ref, Stop, codes};
use zumen_drawing::{
    Arrowhead, Axes, Boundary, Color, ColorCode, ColorSystem, Dimension, DimensionKind,
    DimensionStyle, DimensionText, Drawing2D, Element, Fill, Flow, Font, FontKind, Format,
    FormattedText, Hatch, HatchLoop, Height, HeightMeaning, Horizontal, Inherit, Islands, Label,
    Layer, LayerId, Length, LineSpacing, ModelLength, ModelPoint, ModelSpace, Origin, Pattern,
    PatternLine, PatternOrigin, Piece, Placement, Rotation, Scaled, Shape, SpaceId, Span, Style,
    Text, TextStyle, TextStyleDefinition, Unit, Vertex, Vertical,
};
use zumen_live::display::{GlyphShape, NO_OWNER};
use zumen_live::display_wire::{COLUMNS_V2, Packet, encode_glyph_shapes, parse_glyph_shapes};
use zumen_scene::live_display::{LiveDisplay, triangulate_rings};
use zumen_scene::{Chunking, FontSet, Options, Palette, build_with};
use zumen_sdk::{Lift, testkit};
use zumen_text::font::Font as Face;
use zumen_text::layout::Reference;
use zumen_text::shx::ShxFont;

const MODEL: SpaceId = SpaceId(0);
const LAYER0: LayerId = LayerId(0);

/// `tests/scene.rs` と同じ最小合成 TrueType フォント（.notdef・`H`・`g`・空白・`I`）
const TEST_TTF_HEX: &[&str] = &[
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
fn test_ttf_bytes() -> Vec<u8> {
    let hex: String = TEST_TTF_HEX.concat();
    hex.as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn test_shx_bytes() -> Vec<u8> {
    let bc: &[u8] = &[0x01, 0xa4, 0xac, 0x60, 0x02, 0x20, 0x00];
    let mut out = b"AutoCAD-86 shapes 1.0\r\n\x1a".to_vec();
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&255u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    let info = [b's', b'h', b'x', 0, 10, 2, 2];
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(info.len() as u16).to_le_bytes());
    out.extend_from_slice(&(u16::from(b'L')).to_le_bytes());
    out.extend_from_slice(&((1 + bc.len()) as u16).to_le_bytes());
    out.extend_from_slice(&info);
    out.push(0);
    out.extend_from_slice(bc);
    out
}

fn pt(x: f64, y: f64) -> ModelPoint {
    ModelPoint { space: MODEL, x, y }
}

fn mlen(value: f64) -> Length {
    Length::Model(ModelLength {
        space: MODEL,
        value,
    })
}

fn base_options() -> Options {
    Options {
        origin: Origin::Space(MODEL),
        tolerance: Some(0.05),
        print: false,
        region: None,
        palette: Palette::default(),
        chunking: Chunking::DEFAULT,
    }
}

fn base_drawing() -> Drawing2D {
    let mut drawing = Drawing2D::default();
    drawing.layers.push(Layer {
        id: LAYER0,
        name: "0".into(),
        description: None,
        state: None,
        style: None,
        follows_placement: false,
        source: Ref::default(),
    });
    drawing.dimension_styles.push(DimensionStyle {
        name: "ISO".into(),
        size: 3.0,
        tick: None,
        scale: 1.0,
        ends: [Arrowhead::Default, Arrowhead::Default],
        leader: Arrowhead::Default,
        source: Ref::default(),
    });
    drawing.dimension_styles.push(DimensionStyle {
        name: "TICK".into(),
        size: 3.0,
        tick: Some(2.5),
        scale: 1.0,
        ends: [Arrowhead::Default, Arrowhead::Default],
        leader: Arrowhead::Default,
        source: Ref::default(),
    });
    drawing.spaces.push(ModelSpace {
        id: MODEL,
        unit: Unit::Millimeter,
        axes: Axes::EastNorth,
        elements: Vec::new(),
        order: Vec::new(),
    });
    drawing
}

#[cfg(test)]
fn push_element(drawing: &mut Drawing2D, shape: Shape<ModelPoint>, color: Inherit<Color>) {
    let idx = drawing.spaces[0].elements.len();
    drawing.spaces[0].elements.push(make_element(shape, color));
    drawing.spaces[0].order.push(idx);
}

fn make_element(shape: Shape<ModelPoint>, color: Inherit<Color>) -> Element<ModelPoint> {
    Element {
        layer: LAYER0,
        style: Style {
            color,
            line_type: Inherit::Layer,
            line_type_scale: 1.0,
            line_weight: Some(Inherit::Layer),
            transparency: Inherit::Layer,
        },
        shape,
        source: Ref::default(),
    }
}

fn dim_text_default() -> DimensionText<ModelPoint> {
    DimensionText {
        position: None,
        moved: false,
        rotation: None,
        attachment: None,
    }
}

fn make_linear_dim(
    x0: f64,
    x1: f64,
    y_line: f64,
    style_name: &str,
    text_override: &str,
) -> Shape<ModelPoint> {
    Shape::Dimension(Dimension {
        kind: DimensionKind::Linear {
            first: pt(x0, 0.0),
            second: pt(x1, 0.0),
            line: pt(x1, y_line),
            rotation: 0.0,
            oblique: 0.0,
        },
        measurement: None,
        label: Label::Override {
            content: text_override.into(),
            spans: vec![Span {
                format: Format {
                    height: Some(Scaled::Value(mlen(5.0))),
                    ..Format::default()
                },
                piece: Piece::Text(text_override.into()),
            }],
        },
        text: dim_text_default(),
        style: style_name.into(),
        block: None,
    })
}

fn make_angular_dim(cx: f64, cy: f64) -> Shape<ModelPoint> {
    Shape::Dimension(Dimension {
        kind: DimensionKind::Angular {
            vertex: pt(cx, cy),
            first: pt(cx + 20.0, cy),
            second: pt(cx, cy + 20.0),
            arc: pt(cx + 15.0, cy + 15.0),
        },
        measurement: None,
        label: Label::Override {
            content: "H".into(),
            spans: vec![Span {
                format: Format {
                    height: Some(Scaled::Value(mlen(4.0))),
                    ..Format::default()
                },
                piece: Piece::Text("H".into()),
            }],
        },
        text: dim_text_default(),
        style: "ISO".into(),
        block: None,
    })
}

fn rect_loop(x0: f64, y0: f64, x1: f64, y1: f64, outermost: bool) -> HatchLoop<ModelPoint> {
    HatchLoop {
        boundary: Boundary::Polyline {
            vertices: vec![
                Vertex {
                    point: pt(x0, y0),
                    bulge: 0.0,
                },
                Vertex {
                    point: pt(x1, y0),
                    bulge: 0.0,
                },
                Vertex {
                    point: pt(x1, y1),
                    bulge: 0.0,
                },
                Vertex {
                    point: pt(x0, y1),
                    bulge: 0.0,
                },
            ],
            closed: true,
        },
        external: outermost,
        outermost,
        derived: false,
        text_box: false,
        sources: Vec::new(),
    }
}

fn make_solid_hatch_with_hole(ox: f64, oy: f64, islands: Islands) -> Shape<ModelPoint> {
    Shape::Hatch(Hatch {
        loops: vec![
            rect_loop(ox, oy, ox + 40.0, oy + 40.0, true),
            rect_loop(ox + 10.0, oy + 10.0, ox + 30.0, oy + 30.0, false),
        ],
        fill: Fill::Solid,
        islands,
        associative: false,
        seeds: Vec::new(),
    })
}

fn make_pattern_hatch(ox: f64, oy: f64, spacing: f64) -> Shape<ModelPoint> {
    Shape::Hatch(Hatch {
        loops: vec![rect_loop(ox, oy, ox + 20.0, oy + 20.0, true)],
        fill: Fill::Pattern(Pattern {
            name: "ANSI31".into(),
            origin: PatternOrigin::Predefined,
            lines: vec![PatternLine {
                angle: 45.0,
                base: [ox, oy],
                offset: [0.0, spacing],
                dashes: vec![4.0, -2.0],
            }],
            angle: 0.0,
            scale: 1.0,
            double: false,
        }),
        islands: Islands::Nested,
        associative: false,
        seeds: Vec::new(),
    })
}

fn make_text(x: f64, y: f64, content: &str, style: &str) -> Shape<ModelPoint> {
    Shape::Text(Text {
        content: content.into(),
        height: Height {
            value: mlen(7.0),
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
        style: style.into(),
    })
}

struct WireMirrorV2 {
    columns: [Vec<u8>; COLUMNS_V2],
    glyph_shapes: Vec<GlyphShape>,
}

#[cfg(test)]
impl WireMirrorV2 {
    fn new() -> Self {
        Self {
            columns: std::array::from_fn(|_| Vec::new()),
            glyph_shapes: Vec::new(),
        }
    }

    fn apply_packet(&mut self, bytes: &[u8]) {
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        let packet = Packet::parse(bytes, &mut cx).unwrap();
        assert_eq!(packet.version(), 2);
        for (dst, col) in self.columns.iter_mut().zip(packet.columns_v2()) {
            dst.resize((col.rows() * col.stride()) as usize, 0);
            for block in col.blocks() {
                let start = (block.start * col.stride()) as usize;
                if let Some(target) = dst.get_mut(start..start + block.bytes.len()) {
                    target.copy_from_slice(block.bytes);
                }
            }
        }
    }

    fn apply_glyph_shapes(&mut self, bytes: &[u8]) {
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        let (start, shapes) = parse_glyph_shapes(bytes, &mut cx).unwrap();
        assert_eq!(start as usize, self.glyph_shapes.len());
        self.glyph_shapes.extend(shapes);
    }
}

#[test]
fn dimensions_expand_with_lines_arrows_ticks_and_glyph_or_fallback_text() {
    let mut drawing = base_drawing();
    push_element(
        &mut drawing,
        make_linear_dim(0.0, 100.0, 20.0, "ISO", "Hg"),
        Inherit::Own(Color {
            rgb: Some([255, 0, 0]),
            code: None,
        }),
    );
    push_element(
        &mut drawing,
        make_linear_dim(0.0, 50.0, 40.0, "TICK", "I"),
        Inherit::Layer,
    );
    push_element(&mut drawing, make_angular_dim(200.0, 0.0), Inherit::Layer);

    let ttf = test_ttf_bytes();
    let mut fonts = FontSet::default();
    fonts.add(None, Face::parse(&ttf, 0).unwrap());

    let mut b1 = Budget::default();
    let mut d1 = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx1 = Cx::new(&mut b1, &mut d1, &cancel);
    let live_with_font = LiveDisplay::build(&drawing, &base_options(), &fonts, &mut cx1).unwrap();

    // 行 0: 直線寸法（補助線 2 + 寸法線 1 = 線分 3、矢印三角形 2、実字形 2 ("H", "g")）
    assert_eq!(
        live_with_font.display().slot_counts_all(0),
        [3, 0, 0, 0, 2, 2]
    );
    // 行 1: 目盛り寸法（補助線 2 + 寸法線 1 + 目盛り 2 = 線分 5、矢印なし、実字形 1 ("I")）
    assert_eq!(
        live_with_font.display().slot_counts_all(1),
        [5, 0, 0, 0, 0, 1]
    );
    // 行 2: 角度寸法（既定オフセット 0 では補助線 0、寸法円弧 1、矢印三角形 2、実字形 1 ("H")）
    assert_eq!(
        live_with_font.display().slot_counts_all(2),
        [0, 1, 0, 0, 2, 1]
    );
    // フォントなしは文字矩形枠へフォールバックする
    let mut b2 = Budget::default();
    let mut d2 = Diagnostics::new();
    let mut cx2 = Cx::new(&mut b2, &mut d2, &cancel);
    let live_no_font =
        LiveDisplay::build(&drawing, &base_options(), &FontSet::default(), &mut cx2).unwrap();
    assert_eq!(
        live_no_font.display().slot_counts_all(0),
        [3, 0, 1, 0, 2, 0]
    );
    assert_eq!(
        live_no_font.display().slot_counts_all(1),
        [5, 0, 1, 0, 0, 0]
    );
    assert_eq!(
        live_no_font.display().slot_counts_all(2),
        [0, 1, 1, 0, 2, 0]
    );

    // zumen-scene との範囲・出所 ID の整合を確かめる
    let mut b3 = Budget::default();
    let mut d3 = Diagnostics::new();
    let mut cx3 = Cx::new(&mut b3, &mut d3, &cancel);
    let scene = build_with(&drawing, &base_options(), &fonts, &mut cx3).unwrap();
    let live_ext = live_with_font.bounds().unwrap();
    let scene_ext = scene.extent.unwrap();
    assert!(live_ext[0] >= scene_ext[0] - 20.0 && live_ext[2] <= scene_ext[2] + 20.0);
    assert!(live_ext[1] >= scene_ext[1] - 20.0 && live_ext[3] <= scene_ext[3] + 20.0);

    // 点選択で寸法線・補助線交点・矢印・角度寸法円弧それぞれが元の要素 ID を返す
    let mut b4 = Budget::default();
    let mut d4 = Diagnostics::new();
    let mut cx4 = Cx::new(&mut b4, &mut d4, &cancel);
    let hit0 = live_with_font
        .select_point([75.0, 20.0], 0.5, &mut cx4)
        .unwrap();
    assert_eq!(hit0, vec![(0, "space/0/e0")]);
    // 寸法 0 の寸法線と寸法 1 の右補助線の交点 (50, 20) では両方を選ぶ
    let hit_both = live_with_font
        .select_point([50.0, 20.0], 0.5, &mut cx4)
        .unwrap();
    assert_eq!(hit_both, vec![(0, "space/0/e0"), (1, "space/0/e1")]);
    let hit1 = live_with_font
        .select_point([25.0, 40.0], 0.5, &mut cx4)
        .unwrap();
    assert_eq!(hit1, vec![(1, "space/0/e1")]);
    let hit2 = live_with_font
        .select_point([200.0 + 15.0, 15.0], 0.5, &mut cx4)
        .unwrap();
    assert_eq!(hit2, vec![(2, "space/0/e2")]);
}

#[test]
fn hatches_expand_solid_holes_islands_and_patterns_matching_scene() {
    let mut drawing = base_drawing();
    // 行 0: 穴付き塗りつぶし（Islands::Nested → 穴が空く）
    push_element(
        &mut drawing,
        make_solid_hatch_with_hole(0.0, 0.0, Islands::Nested),
        Inherit::Layer,
    );
    // 行 1: 穴無視の塗りつぶし（Islands::Ignore → 中央も塗る）
    push_element(
        &mut drawing,
        make_solid_hatch_with_hole(100.0, 0.0, Islands::Ignore),
        Inherit::Layer,
    );
    // 行 2: 模様線ハッチング
    push_element(
        &mut drawing,
        make_pattern_hatch(200.0, 0.0, 4.0),
        Inherit::Layer,
    );
    // 行 3: 許容差以下の密な模様線 → 塗りつぶし三角形へフォールバック（zumen-scene と一致）
    push_element(
        &mut drawing,
        make_pattern_hatch(300.0, 0.0, 0.01),
        Inherit::Layer,
    );

    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let live = LiveDisplay::build(&drawing, &base_options(), &FontSet::default(), &mut cx).unwrap();

    // 行 0・1・3 は三角形、行 2 は模様線分
    assert!(live.display().slot_counts_all(0)[4] >= 4);
    assert_eq!(live.display().slot_counts_all(1)[4], 2);
    assert!(live.display().slot_counts_all(2)[0] >= 4);
    assert_eq!(live.display().slot_counts_all(2)[4], 0);
    assert_eq!(live.display().slot_counts_all(3)[4], 2);

    // 穴付きハッチングの枠上は当たり、穴の中央 (20, 20) は外れる
    assert_eq!(
        live.select_point([5.0, 5.0], 0.1, &mut cx).unwrap(),
        vec![(0, "space/0/e0")]
    );
    assert!(
        live.select_point([20.0, 20.0], 0.1, &mut cx)
            .unwrap()
            .is_empty()
    );
    // Islands::Ignore の中央 (120, 20) は当たる
    assert_eq!(
        live.select_point([120.0, 20.0], 0.1, &mut cx).unwrap(),
        vec![(1, "space/0/e1")]
    );
    // 密な模様のフォールバック塗りつぶしも内部で当たる
    assert_eq!(
        live.select_point([310.0, 10.0], 0.1, &mut cx).unwrap(),
        vec![(3, "space/0/e3")]
    );

    // zumen-scene と全体の範囲が一致する
    let mut sb = Budget::default();
    let mut sd = Diagnostics::new();
    let mut scx = Cx::new(&mut sb, &mut sd, &cancel);
    let scene = build_with(&drawing, &base_options(), &FontSet::default(), &mut scx).unwrap();
    let live_ext = live.bounds().unwrap();
    let scene_ext = scene.extent.unwrap();
    for i in 0..4 {
        assert!(
            (live_ext[i] - scene_ext[i]).abs() < 1e-4,
            "extent[{i}]: live={} scene={}",
            live_ext[i],
            scene_ext[i]
        );
    }

    // 2 つの独立した外周それぞれに穴がある複雑な多角形の三角形分割も壊れない
    let two_donuts = vec![
        vec![[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]],
        vec![[5.0, 5.0], [15.0, 5.0], [15.0, 15.0], [5.0, 15.0]],
        vec![[50.0, 0.0], [70.0, 0.0], [70.0, 20.0], [50.0, 20.0]],
        vec![[55.0, 5.0], [65.0, 5.0], [65.0, 15.0], [55.0, 15.0]],
    ];
    let tris = triangulate_rings(&two_donuts, &mut cx).unwrap();
    assert!(tris.len() >= 16);
}

#[test]
fn real_font_glyphs_cover_opentype_shx_formatted_and_fallback() {
    let mut drawing = base_drawing();
    drawing.text_styles.push(TextStyle {
        name: "SHX_STYLE".into(),
        definition: Some(TextStyleDefinition {
            font: Some(Font {
                name: "simplex.shx".into(),
                kind: FontKind::Shape,
            }),
            big_font: None,
            height: None,
            width: 1.0,
            oblique: 0.0,
            vertical: false,
            backward: false,
            upside_down: false,
        }),
        source: Ref::default(),
    });
    // 行 0: OpenType 既定フォントで展開する 1 行文字（同じ文字 'H' の繰り返しで字形を共有）
    push_element(
        &mut drawing,
        make_text(0.0, 0.0, "HHgI", ""),
        Inherit::Layer,
    );
    // 行 1: SHX 筆画フォントで展開する 1 行文字
    push_element(
        &mut drawing,
        make_text(100.0, 0.0, "LL", "SHX_STYLE"),
        Inherit::Layer,
    );
    // 行 2: 書式付き文字（色付き区間）
    push_element(
        &mut drawing,
        Shape::Formatted(FormattedText {
            content: "Hg".into(),
            point: pt(0.0, 30.0),
            height: Height {
                value: mlen(7.0),
                meaning: HeightMeaning::CapHeight,
            },
            width: None,
            frame_height: None,
            rotation: Rotation::Angle(0.0),
            horizontal: Horizontal::Left,
            vertical: Vertical::Top,
            flow: Flow::LeftToRight,
            line_spacing: LineSpacing {
                factor: 1.0,
                exact: false,
            },
            background: None,
            style: String::new(),
            spans: vec![Span {
                format: Format {
                    color: Some(Inherit::Own(Color {
                        rgb: Some([0, 128, 255]),
                        code: None,
                    })),
                    ..Format::default()
                },
                piece: Piece::Text("Hg".into()),
            }],
        }),
        Inherit::Layer,
    );

    let ttf = test_ttf_bytes();
    let shx_raw = test_shx_bytes();
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let shx_face = ShxFont::parse(&shx_raw, &mut cx).unwrap();
    let mut fonts = FontSet::default();
    fonts.add(None, Face::parse(&ttf, 0).unwrap());
    fonts.add(Some("simplex.shx"), shx_face);
    fonts.declare("dxf.TEXT.40", Reference::CapHeight);

    let live = LiveDisplay::build(&drawing, &base_options(), &fonts, &mut cx).unwrap();
    // 行 0: 4 字形 (H, H, g, I)、テキスト枠 0
    assert_eq!(live.display().slot_counts_all(0), [0, 0, 0, 0, 0, 4]);
    // 行 1: SHX 2 字形 ('L', 'L')
    assert_eq!(live.display().slot_counts_all(1), [0, 0, 0, 0, 0, 2]);
    // 行 2: FormattedText 2 字形 (H, g)
    assert_eq!(live.display().slot_counts_all(2), [0, 0, 0, 0, 0, 2]);
    // H・g・I の 3 OpenType 字形 + SHX 'L' の 1 字形 = 計 4 共有字形のみ（重複なし）
    assert_eq!(live.display().glyph_shapes.len(), 4);
    // OpenType 字形は閉輪郭＋塗りつぶし三角形、SHX 字形は開筆画＋三角形なし
    assert!(live.display().glyph_shapes[0].closed);
    assert!(!live.display().glyph_shapes[0].triangles.is_empty());
    assert!(!live.display().glyph_shapes[3].closed);
    assert!(live.display().glyph_shapes[3].triangles.is_empty());
    // 実字形のみの行は 16 バイトの Slot に収まり mixed_slots を使わない
    assert!(!live.display().slots.get(0).unwrap().is_mixed());
    assert!(!live.display().slots.get(1).unwrap().is_mixed());

    // フォントなし時は矩形枠へフォールバックする
    let live_fallback =
        LiveDisplay::build(&drawing, &base_options(), &FontSet::default(), &mut cx).unwrap();
    assert_eq!(
        live_fallback.display().slot_counts_all(0),
        [0, 0, 1, 0, 0, 0]
    );
    assert_eq!(
        live_fallback.display().slot_counts_all(1),
        [0, 0, 1, 0, 0, 0]
    );
    assert_eq!(
        live_fallback.display().slot_counts_all(2),
        [0, 0, 1, 0, 0, 0]
    );
    assert!(live_fallback.display().glyph_shapes.is_empty());
}

#[test]
fn sixty_four_block_delta_matches_full_rebuild_across_add_replace_move_restyle_delete() {
    let mut drawing = base_drawing();
    // 64 行ブロックを複数またぐ 160 要素の混在図面（線分・寸法・塗りハッチ・模様ハッチ・実字形文字）
    for i in 0..160usize {
        let ox = (i as f64) * 60.0;
        let shape = match i % 5 {
            0 => Shape::Line {
                start: pt(ox, 0.0),
                end: pt(ox + 20.0, 10.0),
            },
            1 => make_linear_dim(ox, ox + 30.0, 15.0, "ISO", "H"),
            2 => make_solid_hatch_with_hole(ox, 0.0, Islands::Nested),
            3 => make_pattern_hatch(ox, 0.0, 5.0),
            _ => make_text(ox, 0.0, "Hg", ""),
        };
        push_element(&mut drawing, shape, Inherit::Layer);
    }

    let ttf = test_ttf_bytes();
    let mut fonts = FontSet::default();
    fonts.add(None, Face::parse(&ttf, 0).unwrap());

    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);

    let mut live = LiveDisplay::build(&drawing, &base_options(), &fonts, &mut cx).unwrap();
    let mut mirror = WireMirrorV2::new();
    let init_pkt = live.encode_packet_v2(true, &mut cx).unwrap();
    let init_shapes = encode_glyph_shapes(live.display(), 0, &mut cx).unwrap();
    mirror.apply_packet(&init_pkt);
    mirror.apply_glyph_shapes(&init_shapes);
    live.display_mut().clear_dirty();

    let assert_delta_sync = |live: &mut LiveDisplay, mirror: &mut WireMirrorV2, cx: &mut Cx<'_>| {
        let delta_pkt = live.encode_packet_v2(false, cx).unwrap();
        let full_pkt = live.encode_packet_v2(true, cx).unwrap();
        assert!(delta_pkt.len() < full_pkt.len(), "差分が全量より小さいこと");
        let delta_shapes = live.encode_dirty_glyph_shapes(cx).unwrap();
        mirror.apply_packet(&delta_pkt);
        mirror.apply_glyph_shapes(&delta_shapes);

        let mut expected = WireMirrorV2::new();
        expected.apply_packet(&full_pkt);
        expected.apply_glyph_shapes(&encode_glyph_shapes(live.display(), 0, cx).unwrap());
        assert_eq!(mirror.columns, expected.columns);
        assert_eq!(mirror.glyph_shapes, expected.glyph_shapes);
        live.display_mut().clear_dirty();
    };

    // 1) 寸法の移動・文字変更（同ブロック内更新 + 新字形 'I' の増分同期）
    let moved_dim = make_element(
        make_linear_dim(66.0 * 60.0 + 5.0, 66.0 * 60.0 + 45.0, 22.0, "ISO", "HI"),
        Inherit::Own(Color {
            rgb: Some([10, 200, 30]),
            code: None,
        }),
    );
    drawing.spaces[0].elements[66] = moved_dim.clone();
    live.update_model_element(66, &drawing, &moved_dim, "space/0/e66", &fonts, &mut cx)
        .unwrap();
    assert_delta_sync(&mut live, &mut mirror, &mut cx);

    // 2) ハッチングのスタイル変更（塗りつぶし → 模様線への置換で三角形→線分へスロット移行）
    let replaced_hatch = make_element(
        make_pattern_hatch(72.0 * 60.0, 5.0, 4.0),
        Inherit::Own(Color {
            rgb: None,
            code: Some(ColorCode {
                system: ColorSystem::Aci,
                value: 3,
            }),
        }),
    );
    drawing.spaces[0].elements[72] = replaced_hatch.clone();
    live.update_model_element(
        72,
        &drawing,
        &replaced_hatch,
        "space/0/e72",
        &fonts,
        &mut cx,
    )
    .unwrap();
    assert_delta_sync(&mut live, &mut mirror, &mut cx);

    // 3) 実字形文字のスタイル変更（同プリミティブ数なのでスロット移動なし・dead 不変）
    let dead_before = live.display().dead;
    let restyled_text = make_element(
        make_text(74.0 * 60.0, 2.0, "gH", ""),
        Inherit::Own(Color {
            rgb: Some([255, 128, 0]),
            code: None,
        }),
    );
    drawing.spaces[0].elements[74] = restyled_text.clone();
    live.update_model_element(74, &drawing, &restyled_text, "space/0/e74", &fonts, &mut cx)
        .unwrap();
    assert_eq!(live.display().dead, dead_before);
    assert_delta_sync(&mut live, &mut mirror, &mut cx);

    // 4) 要素の追加（ハッチング）
    let added = make_element(
        make_solid_hatch_with_hole(9900.0, 0.0, Islands::Nested),
        Inherit::Layer,
    );
    let added_idx = drawing.spaces[0].elements.len();
    drawing.spaces[0].elements.push(added.clone());
    drawing.spaces[0].order.push(added_idx);
    let added_row = live
        .push_model_element(&drawing, &added, "space/0/e160", &fonts, &mut cx)
        .unwrap();
    assert_eq!(added_row, 160);
    assert_delta_sync(&mut live, &mut mirror, &mut cx);

    // 5) 削除（非表示）と復元
    live.remove_row(72);
    assert_eq!(live.display().segment_owner.slice_to_vec(0, 1)[0], 0);
    assert!(!live.is_alive(72));
    assert_delta_sync(&mut live, &mut mirror, &mut cx);
    live.restore_row(72);
    assert!(live.is_alive(72));
    assert_delta_sync(&mut live, &mut mirror, &mut cx);

    // 全量再構築と生存行の値・スタイル・囲む箱が完全一致する
    let rebuilt = LiveDisplay::build(&drawing, &base_options(), &fonts, &mut cx).unwrap();
    assert_eq!(live.row_count(), rebuilt.row_count());
    for row in 0..live.row_count() as u32 {
        assert_eq!(live.id_of_row(row), rebuilt.id_of_row(row));
        assert_eq!(live.row_bounds(row), rebuilt.row_bounds(row));
        assert_eq!(
            live.display().row_styles_all(row),
            rebuilt.display().row_styles_all(row)
        );
        let a = live.display().row(row);
        let b = rebuilt.display().row(row);
        assert_eq!(a.segments, b.segments, "row {row} segments");
        assert_eq!(a.arcs, b.arcs, "row {row} arcs");
        assert_eq!(a.texts, b.texts, "row {row} texts");
        assert_eq!(a.triangles, b.triangles, "row {row} triangles");
        assert_eq!(a.glyphs.len(), b.glyphs.len(), "row {row} glyphs len");
        for ((ta, sa), (tb, sb)) in a.glyphs.iter().zip(&b.glyphs) {
            assert_eq!(ta, tb, "row {row} glyph transform");
            assert_eq!(
                live.display().glyph_shapes[*sa as usize],
                rebuilt.display().glyph_shapes[*sb as usize],
                "row {row} glyph shape"
            );
        }
    }
    let _ = NO_OWNER;
}

#[test]
fn public_dxf_samples_match_scene_extent_and_source_ids() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let ttf = test_ttf_bytes();
    let mut fonts = FontSet::default();
    fonts.add(None, Face::parse(&ttf, 0).unwrap());

    for rel in [
        "samples/dxf/ezdxf-ascii-r12.dxf",
        "samples/dxf/ezdxf-mtext-columns-r2018.dxf",
        "samples/dxf/text_alignments.dxf",
    ] {
        let bytes = std::fs::read(root.join(rel)).unwrap();
        let file = testkit::read::<Dxf>(&bytes).0.unwrap();
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        let drawing = file.lift(&mut cx).unwrap();
        let opts = Options {
            origin: Origin::Space(drawing.spaces[0].id),
            tolerance: None,
            print: false,
            region: None,
            palette: Palette::default(),
            chunking: Chunking::DEFAULT,
        };
        let scene = build_with(&drawing, &opts, &fonts, &mut cx).unwrap();
        let live = LiveDisplay::build(&drawing, &opts, &fonts, &mut cx).unwrap();
        if scene.counts.lines + scene.counts.faces + scene.counts.texts > 0 {
            assert!(live.row_count() > 0, "{rel}");
        }
        if let (Some(se), Some(le)) = (scene.extent, live.bounds()) {
            assert!(
                le[0].is_finite() && le[1].is_finite() && le[2].is_finite() && le[3].is_finite()
            );
            assert!(
                le[2] >= se[0] && le[0] <= se[2],
                "{rel}: live={le:?} scene={se:?}"
            );
            assert!(
                le[3] >= se[1] && le[1] <= se[3],
                "{rel}: live={le:?} scene={se:?}"
            );
        }
        for row in 0..live.row_count() as u32 {
            assert!(live.id_of_row(row).is_some_and(|id| !id.is_empty()));
        }
    }
}

/// 三角形に分けられない塗り（点が分ける上限を超える）は、黙って落とさず scene.fill.dropped で示す。
/// 分けられる塗りには付けない
#[test]
fn untriangulable_fill_is_reported_as_dropped() {
    let mut drawing = base_drawing();
    push_element(
        &mut drawing,
        make_solid_hatch_with_hole(0.0, 0.0, Islands::Nested),
        Inherit::Layer,
    );
    // 下の辺に点を並べ、70,002 点の輪にする
    let mut vertices: Vec<Vertex<ModelPoint>> = (0..70_000)
        .map(|i| Vertex {
            point: pt(100.0 + f64::from(i) * 0.001, 0.0),
            bulge: 0.0,
        })
        .collect();
    vertices.push(Vertex {
        point: pt(170.0, 10.0),
        bulge: 0.0,
    });
    vertices.push(Vertex {
        point: pt(100.0, 10.0),
        bulge: 0.0,
    });
    let mut ring = rect_loop(0.0, 0.0, 1.0, 1.0, true);
    ring.boundary = Boundary::Polyline {
        vertices,
        closed: true,
    };
    push_element(
        &mut drawing,
        Shape::Hatch(Hatch {
            loops: vec![ring],
            fill: Fill::Solid,
            islands: Islands::Nested,
            associative: false,
            seeds: Vec::new(),
        }),
        Inherit::Layer,
    );

    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let live = LiveDisplay::build(&drawing, &base_options(), &FontSet::default(), &mut cx).unwrap();
    assert!(live.display().slot_counts_all(0)[4] >= 4);
    assert_eq!(live.display().slot_counts_all(1)[4], 0);
    let dropped = diag
        .iter()
        .filter(|d| d.code() == codes::SCENE_FILL_DROPPED)
        .count();
    assert_eq!(dropped, 1);
}

#[test]
fn budget_boundaries_and_cancel_keep_live_display_atomic() {
    let mut drawing = base_drawing();
    push_element(
        &mut drawing,
        make_linear_dim(0.0, 100.0, 20.0, "ISO", "H"),
        Inherit::Layer,
    );
    let ttf = test_ttf_bytes();
    let mut fonts = FontSet::default();
    fonts.add(None, Face::parse(&ttf, 0).unwrap());

    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let mut live = LiveDisplay::build(&drawing, &base_options(), &fonts, &mut cx).unwrap();
    let snapshot_display = live.display().clone();
    let snapshot_rows = live.row_count();

    // 1) 中断トークンが立っていれば追加も更新も状態を変えない
    let cancelled = CancelToken::new();
    cancelled.cancel();
    let new_hatch = make_element(
        make_solid_hatch_with_hole(0.0, 50.0, Islands::Nested),
        Inherit::Layer,
    );
    let mut b = Budget::default();
    let mut d = Diagnostics::new();
    let mut cancel_cx = Cx::new(&mut b, &mut d, &cancelled);
    let err = live
        .push_model_element(&drawing, &new_hatch, "space/0/e1", &fonts, &mut cancel_cx)
        .unwrap_err();
    assert_eq!(err.0, Stop::Cancelled);
    assert_eq!(live.display(), &snapshot_display);
    assert_eq!(live.row_count(), snapshot_rows);

    // 2) 極小の Work / DecodedBytes / Segments 予算で止まっても状態と共有字形表が一切汚れない
    for kind in [Kind::Work, Kind::DecodedBytes, Kind::Segments] {
        let mut b = Budget::new(Limits::default().with(kind, Limit::Finite(1)));
        let mut d = Diagnostics::new();
        let mut tight_cx = Cx::new(&mut b, &mut d, &cancel);
        let res =
            live.push_model_element(&drawing, &new_hatch, "space/0/e1", &fonts, &mut tight_cx);
        assert!(matches!(res, Err((Stop::Exceeded(_), _))), "kind={kind:?}");
        assert_eq!(live.display(), &snapshot_display);
        assert_eq!(live.row_count(), snapshot_rows);
    }
}
