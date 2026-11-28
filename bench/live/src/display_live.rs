//! 寸法・ハッチング・実字形を含む 2D 常駐表示バッファー（ZLDP v2・`LiveDisplay`）の
//! 生成時間・64 行ブロック差分時間・メモリ・GPU 転送バイト数の実測（#952）。

use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

use zumen_acad::Dxf;
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits, Ref};
use zumen_drawing::{
    Arrowhead, Axes, Boundary, Dimension, DimensionKind, DimensionStyle, DimensionText, Drawing2D,
    Edge, Element, Fill, Font, FontKind, Format, Hatch, HatchLoop, Height, HeightMeaning,
    Horizontal, Inherit, Islands, Label, Layer, LayerId, Length, ModelLength, ModelPoint,
    ModelSpace, Origin, Pattern, PatternLine, PatternOrigin, Piece, Placement, Scaled, Shape,
    SpaceId, Span, Style, Text, TextStyle, TextStyleDefinition, Unit, Vertex, Vertical,
};
use zumen_live::display_wire::{Packet, encode_glyph_shapes};
use zumen_scene::live_display::LiveDisplay;
use zumen_scene::{Chunking, FontSet, Options, Palette};
use zumen_sdk::{Codec, Lift};
use zumen_text::font::Font as Face;
use zumen_text::layout::Reference;
use zumen_text::shx::ShxFont;

const MODEL: SpaceId = SpaceId(0);
const LAYER0: LayerId = LayerId(0);

/// 最小合成 TrueType フォント（.notdef・`H`・`g`・空白・`I`）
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

fn test_ttf_bytes() -> Result<Vec<u8>, String> {
    let hex: String = TEST_TTF_HEX.concat();
    let mut out = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().as_chunks::<2>().0 {
        let s = core::str::from_utf8(pair).map_err(|e| e.to_string())?;
        let byte = u8::from_str_radix(s, 16).map_err(|e| e.to_string())?;
        out.push(byte);
    }
    Ok(out)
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

fn bench_limits() -> Limits {
    Limits::default()
        .with(Kind::Work, Limit::Finite(1_000_000_000))
        .with(Kind::DecodedBytes, Limit::Finite(16_u64 << 30))
        .with(Kind::ModelBytes, Limit::Finite(16_u64 << 30))
        .with(Kind::InputBytes, Limit::Finite(4_u64 << 30))
        .with(Kind::Elements, Limit::Finite(16_000_000))
        .with(Kind::Segments, Limit::Finite(64_000_000))
        .with(Kind::Records, Limit::Finite(64_000_000))
}

fn build_fonts<'a>(ttf: &'a [u8], shx_bytes: &'a [u8]) -> Result<FontSet<'a>, String> {
    let mut budget = Budget::new(bench_limits());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let face = Face::parse(ttf, 0).map_err(|e| format!("ttf parse: {e:?}"))?;
    let shx = ShxFont::parse(shx_bytes, &mut cx).map_err(|e| format!("shx parse: {e:?}"))?;
    let mut fonts = FontSet::default();
    fonts.add(None, face);
    fonts.add(Some("BENCH_SHX.shx"), shx);
    fonts.declare("dxf.TEXT.40", Reference::CapHeight);
    Ok(fonts)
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

fn default_style() -> Style {
    Style {
        color: Inherit::Layer,
        line_type: Inherit::Layer,
        line_type_scale: 1.0,
        line_weight: Some(Inherit::Layer),
        transparency: Inherit::Layer,
    }
}

fn base_options(space: SpaceId) -> Options {
    Options {
        origin: Origin::Space(space),
        tolerance: Some(0.05),
        print: false,
        region: None,
        palette: Palette::default(),
        chunking: Chunking::DEFAULT,
    }
}

/// 現実的な CAD 比率（線分 55%・円弧 15%・実字形文字 15%・寸法 10%・ハッチング 5%）
/// または高密度混在（線分/円弧 25%・実字形文字 25%・寸法 25%・ハッチング 25%）の合成図面を生成する。
fn make_synthetic_drawing(count: usize, heavy: bool) -> Drawing2D {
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
        size: 2.5,
        tick: None,
        scale: 1.0,
        ends: [Arrowhead::Default, Arrowhead::Default],
        leader: Arrowhead::Default,
        source: Ref::default(),
    });
    drawing.dimension_styles.push(DimensionStyle {
        name: "TICK".into(),
        size: 2.5,
        tick: Some(2.0),
        scale: 1.0,
        ends: [Arrowhead::Default, Arrowhead::Default],
        leader: Arrowhead::Default,
        source: Ref::default(),
    });
    drawing.text_styles.push(TextStyle {
        name: "OTF".into(),
        definition: Some(TextStyleDefinition {
            font: None,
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
    drawing.text_styles.push(TextStyle {
        name: "SHX".into(),
        definition: Some(TextStyleDefinition {
            font: Some(Font {
                name: "BENCH_SHX.shx".into(),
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

    let mut elements = Vec::with_capacity(count);
    let mut order = Vec::with_capacity(count);
    let style = default_style();
    let cols = 1000usize;
    for i in 0..count {
        let gx = (i % cols) as f64 * 40.0;
        let gy = (i / cols) as f64 * 40.0;
        let bucket = i % 20;
        let shape = if heavy {
            match i % 4 {
                0 => {
                    if i % 8 == 0 {
                        Shape::Line {
                            start: pt(gx, gy),
                            end: pt(gx + 30.0, gy + 10.0),
                        }
                    } else {
                        Shape::Curve(Edge::Arc {
                            center: pt(gx + 15.0, gy + 15.0),
                            radius: mlen(10.0),
                            start: 0.0,
                            end: 180.0,
                            counterclockwise: true,
                        })
                    }
                }
                1 => make_text(gx, gy, i),
                2 => make_dimension(gx, gy, i),
                _ => make_hatch(gx, gy, i),
            }
        } else if bucket < 11 {
            // 55% 線分
            Shape::Line {
                start: pt(gx, gy),
                end: pt(gx + 30.0, gy + 12.0),
            }
        } else if bucket < 14 {
            // 15% 円弧
            Shape::Curve(Edge::Arc {
                center: pt(gx + 15.0, gy + 15.0),
                radius: mlen(10.0),
                start: 0.0,
                end: 150.0,
                counterclockwise: true,
            })
        } else if bucket < 17 {
            // 15% 実字形文字（TrueType + SHX）
            make_text(gx, gy, i)
        } else if bucket < 19 {
            // 10% 寸法（補助線・寸法線・矢印三角形/目盛り・実字形寸法文字）
            make_dimension(gx, gy, i)
        } else {
            // 5% ハッチング（塗りつぶし穴あき三角形 + パターン線分）
            make_hatch(gx, gy, i)
        };
        elements.push(Element {
            source: Ref::default().with_record(i as u64 + 1),
            layer: LAYER0,
            style,
            shape,
        });
        order.push(i);
    }

    drawing.spaces.push(ModelSpace {
        id: MODEL,
        unit: Unit::Millimeter,
        axes: Axes::EastNorth,
        elements,
        order,
    });
    drawing
}

fn make_text(gx: f64, gy: f64, i: usize) -> Shape<ModelPoint> {
    let shx = i.is_multiple_of(3);
    Shape::Text(Text {
        content: if shx { "LLL".into() } else { "HgI".into() },
        height: Height {
            value: mlen(3.5),
            meaning: HeightMeaning::CapHeight,
        },
        placement: Placement::Anchor {
            point: pt(gx + 2.0, gy + 4.0),
            horizontal: Horizontal::Left,
            vertical: Vertical::Baseline,
        },
        rotation: 0.0,
        width_factor: 1.0,
        oblique: 0.0,
        backward: false,
        upside_down: false,
        style: if shx { "SHX".into() } else { "OTF".into() },
    })
}

fn make_dimension(gx: f64, gy: f64, i: usize) -> Shape<ModelPoint> {
    make_dimension_in(MODEL, gx, gy, i)
}

fn make_dimension_in(space: SpaceId, gx: f64, gy: f64, i: usize) -> Shape<ModelPoint> {
    let pt_in = |x: f64, y: f64| ModelPoint { space, x, y };
    let len_in = |value: f64| Length::Model(ModelLength { space, value });
    let tick = i.is_multiple_of(5);
    Shape::Dimension(Dimension {
        kind: DimensionKind::Linear {
            first: pt_in(gx, gy),
            second: pt_in(gx + 30.0, gy),
            line: pt_in(gx, gy + 12.0),
            rotation: 0.0,
            oblique: 0.0,
        },
        measurement: None,
        label: Label::Override {
            content: "HgI".into(),
            spans: vec![Span {
                format: Format {
                    height: Some(Scaled::Value(len_in(2.5))),
                    ..Format::default()
                },
                piece: Piece::Text("HgI".into()),
            }],
        },
        text: DimensionText {
            position: None,
            moved: false,
            rotation: None,
            attachment: None,
        },
        style: if tick { "TICK".into() } else { "ISO".into() },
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

fn make_hatch(gx: f64, gy: f64, i: usize) -> Shape<ModelPoint> {
    let outer = rect_loop(gx, gy, gx + 24.0, gy + 18.0, true);
    if i.is_multiple_of(2) {
        let hole = rect_loop(gx + 6.0, gy + 4.0, gx + 18.0, gy + 14.0, false);
        Shape::Hatch(Hatch {
            loops: vec![outer, hole],
            fill: Fill::Solid,
            islands: Islands::Nested,
            associative: false,
            seeds: Vec::new(),
        })
    } else {
        Shape::Hatch(Hatch {
            loops: vec![outer],
            fill: Fill::Pattern(Pattern {
                name: "ANSI31".into(),
                origin: PatternOrigin::Predefined,
                lines: vec![PatternLine {
                    angle: 45.0,
                    base: [gx, gy],
                    offset: [0.0, 6.0],
                    dashes: vec![4.0, -2.0],
                }],
                angle: 0.0,
                scale: 1.0,
                double: false,
            }),
            islands: Islands::Outer,
            associative: false,
            seeds: Vec::new(),
        })
    }
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    values.get(mid).copied().unwrap_or(0.0)
}

fn verify_delta_mirror(
    full_before: &[u8],
    delta_bytes: &[u8],
    full_after: &[u8],
) -> Result<(), String> {
    let mut budget = Budget::new(bench_limits());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);

    let apply = |cols: &mut [Vec<u8>; 20], pkt: &Packet<'_>| {
        for col in pkt.columns_v2() {
            let idx = col.kind() as usize;
            let new_len = (col.rows() as usize).saturating_mul(col.stride() as usize);
            if let Some(buf) = cols.get_mut(idx) {
                if pkt.full() {
                    buf.clear();
                }
                buf.resize(new_len, 0);
                for block in col.blocks() {
                    let off = (block.start as usize).saturating_mul(col.stride() as usize);
                    let end = off.saturating_add(block.bytes.len());
                    if let Some(dst) = buf.get_mut(off..end) {
                        dst.copy_from_slice(block.bytes);
                    }
                }
            }
        }
    };

    let mut mirror: [Vec<u8>; 20] = core::array::from_fn(|_| Vec::new());
    let mut expected: [Vec<u8>; 20] = core::array::from_fn(|_| Vec::new());
    let p_before =
        Packet::parse(full_before, &mut cx).map_err(|e| format!("parse before: {e:?}"))?;
    let p_delta = Packet::parse(delta_bytes, &mut cx).map_err(|e| format!("parse delta: {e:?}"))?;
    let p_after = Packet::parse(full_after, &mut cx).map_err(|e| format!("parse after: {e:?}"))?;
    apply(&mut mirror, &p_before);
    apply(&mut mirror, &p_delta);
    apply(&mut expected, &p_after);
    if mirror != expected {
        return Err("64 行ブロック差分ミラーが全量 ZLDP v2 と一致しない".into());
    }
    Ok(())
}

struct RowSummary {
    name: String,
    elements: usize,
    build_ms: f64,
    delta_update_us: f64,
    delta_encode_us: f64,
    display_bytes: usize,
    live_bytes: usize,
    glyph_shapes: usize,
    glyph_shape_bytes: usize,
    segments: usize,
    arcs: usize,
    texts: usize,
    triangles: usize,
    glyphs: usize,
    full_v2_bytes: usize,
    delta_v2_bytes: usize,
    dirty_bytes: usize,
    zlgs_full_bytes: usize,
    zlgs_delta_bytes: usize,
}

fn measure_drawing(
    name: &str,
    drawing: &Drawing2D,
    fonts: &FontSet,
    runs: usize,
    verify_mirror: bool,
) -> Result<RowSummary, String> {
    let space = drawing
        .spaces
        .iter()
        .find(|sp| !sp.elements.is_empty())
        .ok_or_else(|| format!("{name}: モデル空間に要素がない"))?;
    let space_id = space.id;
    let options = base_options(space_id);
    let limits = bench_limits();
    let cancel = CancelToken::new();

    let mut build_times = Vec::with_capacity(runs);
    let mut live_opt = None;
    for _ in 0..runs {
        let mut budget = Budget::new(limits);
        let mut diag = Diagnostics::new();
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        #[allow(
            clippy::disallowed_methods,
            reason = "測定用の実行入口で経過時間を測る"
        )]
        let t0 = Instant::now();
        let live = LiveDisplay::build(drawing, &options, fonts, &mut cx)
            .map_err(|e| format!("{name} build: {e:?}"))?;
        build_times.push(t0.elapsed().as_secs_f64() * 1e3);
        live_opt = Some(live);
    }
    let mut live = live_opt.ok_or("runs must be > 0")?;

    let mut budget = Budget::new(limits);
    let mut diag = Diagnostics::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let full_before = live
        .encode_packet_v2(true, &mut cx)
        .map_err(|e| format!("{name} full v2: {e:?}"))?;
    let zlgs_full = encode_glyph_shapes(live.display(), 0, &mut cx)
        .map_err(|e| format!("{name} zlgs full: {e:?}"))?;
    live.display_mut().clear_dirty();

    // 編集対象行を選ぶ（可能なら寸法またはハッチング、なければ先頭行）
    let edit_idx = space
        .elements
        .iter()
        .position(|el| matches!(el.shape, Shape::Dimension(_) | Shape::Hatch(_)))
        .unwrap_or(0);
    let orig_elem = space.elements.get(edit_idx).ok_or("missing elem")?;
    let edit_id = live
        .id_of_row(edit_idx as u32)
        .unwrap_or("space/0/e0")
        .to_owned();

    let mut modified = orig_elem.clone();
    modified.shape = make_dimension_in(space_id, 123.0, 456.0, edit_idx + 1);

    let edit_trials = if live.row_count() >= 500_000 { 5 } else { 15 };
    let mut update_times = Vec::with_capacity(edit_trials);
    let mut encode_times = Vec::with_capacity(edit_trials);
    let mut delta_v2_bytes = 0usize;
    let mut dirty_bytes = 0usize;
    let mut zlgs_delta_bytes = 0usize;
    for trial in 0..edit_trials {
        let mut budget = Budget::new(limits);
        let mut diag = Diagnostics::new();
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        let next_el = if trial % 2 == 0 { &modified } else { orig_elem };
        #[allow(
            clippy::disallowed_methods,
            reason = "測定用の実行入口で経過時間を測る"
        )]
        let t0 = Instant::now();
        live.update_model_element(edit_idx as u32, drawing, next_el, &edit_id, fonts, &mut cx)
            .map_err(|e| format!("{name} update: {e:?}"))?;
        update_times.push(t0.elapsed().as_secs_f64() * 1e6);

        dirty_bytes = live.display().dirty_bytes();
        #[allow(
            clippy::disallowed_methods,
            reason = "測定用の実行入口で経過時間を測る"
        )]
        let t1 = Instant::now();
        let delta = live
            .encode_packet_v2(false, &mut cx)
            .map_err(|e| format!("{name} delta v2: {e:?}"))?;
        encode_times.push(t1.elapsed().as_secs_f64() * 1e6);
        let zlgs_delta = live
            .encode_dirty_glyph_shapes(&mut cx)
            .map_err(|e| format!("{name} zlgs delta: {e:?}"))?;
        delta_v2_bytes = delta.len();
        zlgs_delta_bytes = zlgs_delta.len();
        if trial == 0 && verify_mirror {
            let full_after = live
                .encode_packet_v2(true, &mut cx)
                .map_err(|e| format!("{name} full after: {e:?}"))?;
            verify_delta_mirror(&full_before, &delta, &full_after)?;
        }
        live.display_mut().clear_dirty();
    }

    let d = live.display();
    let glyph_shape_bytes: usize = d.glyph_shapes.iter().map(|g| g.bytes()).sum();
    Ok(RowSummary {
        name: name.to_owned(),
        elements: live.row_count(),
        build_ms: median(build_times),
        delta_update_us: median(update_times),
        delta_encode_us: median(encode_times),
        display_bytes: d.bytes(),
        live_bytes: live.bytes(),
        glyph_shapes: d.glyph_shapes.len(),
        glyph_shape_bytes,
        segments: d.segments.len(),
        arcs: d.arcs.len(),
        texts: d.texts.len(),
        triangles: d.triangles.len(),
        glyphs: d.glyphs.len(),
        full_v2_bytes: full_before.len(),
        delta_v2_bytes,
        dirty_bytes,
        zlgs_full_bytes: zlgs_full.len(),
        zlgs_delta_bytes,
    })
}

fn run_bench() -> Result<(), String> {
    let ttf = test_ttf_bytes()?;
    let shx = test_shx_bytes();
    let fonts = build_fonts(&ttf, &shx)?;
    println!(
        "case\telements\tbuild_ms\tdelta_update_us\tdelta_encode_us\tdisplay_mib\tlive_mib\tglyph_shapes\tglyph_shape_bytes\tsegments\tarcs\ttexts\ttriangles\tglyphs\tfull_v2_bytes\tdelta_v2_bytes\tdirty_bytes\tzlgs_full_bytes\tzlgs_delta_bytes"
    );

    let synthetic_cases: [(&str, usize, bool, usize, bool); 4] = [
        ("synth-mixed-10k", 10_000, false, 5, true),
        ("synth-mixed-100k", 100_000, false, 5, true),
        ("synth-heavy-100k", 100_000, true, 5, true),
        ("synth-mixed-1M", 1_000_000, false, 3, false),
    ];
    for (name, count, heavy, runs, verify) in synthetic_cases {
        let drawing = make_synthetic_drawing(count, heavy);
        let row = measure_drawing(name, &drawing, &fonts, runs, verify)?;
        print_row(&row);
        drop(drawing);
    }

    // 公開 DXF サンプル
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let samples = [
        "samples/dxf/text_alignments.dxf",
        "samples/dxf/ezdxf-mtext-columns-r2018.dxf",
        "samples/dxf/opendxfviewer-latin1.dxf",
        "samples/dwg/zumen-arcdim-r2018_ascii.dxf",
        "samples/dwg/zumen-minsert-r2018_ascii.dxf",
    ];
    for rel in samples {
        let path = repo_root.join(rel);
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        let mut budget = Budget::new(bench_limits());
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        let file = Dxf::read(&bytes, &mut cx).map_err(|e| format!("{rel} read: {e:?}"))?;
        let drawing = file
            .lift(&mut cx)
            .map_err(|e| format!("{rel} lift: {e:?}"))?;
        if !drawing.spaces.iter().any(|sp| !sp.elements.is_empty()) {
            continue;
        }
        let label = Path::new(rel)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(rel);
        let row = measure_drawing(label, &drawing, &fonts, 7, true)?;
        print_row(&row);
    }
    Ok(())
}

fn print_row(r: &RowSummary) {
    let mib = 1_048_576.0;
    println!(
        "{}\t{}\t{:.3}\t{:.2}\t{:.2}\t{:.3}\t{:.3}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        r.name,
        r.elements,
        r.build_ms,
        r.delta_update_us,
        r.delta_encode_us,
        r.display_bytes as f64 / mib,
        r.live_bytes as f64 / mib,
        r.glyph_shapes,
        r.glyph_shape_bytes,
        r.segments,
        r.arcs,
        r.texts,
        r.triangles,
        r.glyphs,
        r.full_v2_bytes,
        r.delta_v2_bytes,
        r.dirty_bytes,
        r.zlgs_full_bytes,
        r.zlgs_delta_bytes,
    );
}

fn run_hold(count: usize, heavy: bool) -> Result<(), String> {
    let ttf = test_ttf_bytes()?;
    let shx = test_shx_bytes();
    let fonts = build_fonts(&ttf, &shx)?;
    let options = base_options(MODEL);
    let drawing = make_synthetic_drawing(count, heavy);
    let mut budget = Budget::new(bench_limits());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let live = LiveDisplay::build(&drawing, &options, &fonts, &mut cx)
        .map_err(|e| format!("hold build: {e:?}"))?;
    drop(drawing);
    println!(
        "ready\t{}\t{}\t{}",
        live.row_count(),
        live.bytes(),
        live.display().bytes()
    );
    let _ = io::stdout().flush();
    let mut line = String::new();
    let _ = io::stdin().lock().read_line(&mut line);
    std::hint::black_box(&live);
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let res = match args.as_slice() {
        [] => run_bench(),
        [cmd, n] if cmd == "hold" || cmd == "hold-heavy" => match n.parse::<usize>() {
            Ok(count) => run_hold(count, cmd == "hold-heavy"),
            Err(e) => Err(format!("invalid count: {e}")),
        },
        _ => Err(
            "使い方: display-live | display-live hold <件数> | display-live hold-heavy <件数>"
                .into(),
        ),
    };
    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}
