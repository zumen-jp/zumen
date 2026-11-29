//! 表示差分のバイト列（ZLDP v1/v2・ZLGS 字形定義）・寸法・ハッチング・実字形展開の
//! 範囲・予算停止と、同じ入力の再現を確かめる。

#![no_main]

use libfuzzer_sys::fuzz_target;
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits, Ref};
use zumen_drawing::{
    Arrowhead, Axes, Boundary, Dimension, DimensionKind, DimensionStyle, DimensionText, Drawing2D,
    Edge, Element, Fill, Format, Hatch, HatchLoop, Height, HeightMeaning, Horizontal, Inherit,
    Islands, Label, Layer, LayerId, Length, ModelLength, ModelPoint, ModelSpace, Pattern,
    PatternLine, PatternOrigin, Piece, Placement, Scaled, Shape, SpaceId, Span, Style, Text, Unit,
    Vertex, Vertical,
};
use zumen_live::display_wire::{
    Error, Packet, encode, encode_glyph_shapes, encode_v2, parse_glyph_shapes,
};
use zumen_live::{Display, GlyphShape};
use zumen_scene::FontSet;
use zumen_scene::live_display::LiveDisplay;

fn inspect(data: &[u8], cx: &mut Cx<'_>) -> Result<u64, Error> {
    let packet = Packet::parse(data, cx)?;
    let mut checksum = u64::from(packet.version())
        .wrapping_mul(31)
        .wrapping_add(u64::from(packet.full()));
    for column in packet.columns_v2() {
        checksum = checksum.wrapping_add(u64::from(column.rows()));
        for block in column.blocks() {
            cx.check(Kind::Work, block.bytes.len() as u64)?;
            for byte in block.bytes {
                checksum = checksum.wrapping_mul(257).wrapping_add(u64::from(*byte));
            }
        }
    }
    Ok(checksum)
}

fn inspect_glyph_shapes(data: &[u8], cx: &mut Cx<'_>) -> Result<u64, Error> {
    let (start, shapes) = parse_glyph_shapes(data, cx)?;
    let mut checksum = u64::from(start).wrapping_mul(131);
    for shape in &shapes {
        checksum = checksum
            .wrapping_mul(257)
            .wrapping_add(shape.contours.len() as u64)
            .wrapping_add(shape.triangles.len() as u64);
    }
    Ok(checksum)
}

fn fuzzed_f64(data: &[u8], offset: usize, fallback: f64) -> f64 {
    let Some(bytes) = data.get(offset..offset + 4) else {
        return fallback;
    };
    let raw = i16::from_le_bytes([bytes[0], bytes[1]]);
    let frac = f64::from(bytes[2]) / 256.0;
    f64::from(raw) * 0.25 + frac
}

fn build_fuzzed_drawing(data: &[u8]) -> Drawing2D {
    let space = SpaceId(0);
    let pt = |x: f64, y: f64| ModelPoint { space, x, y };
    let len = |v: f64| Length::Model(ModelLength { space, value: v });
    let style = Style {
        color: Inherit::Layer,
        line_type: Inherit::Layer,
        line_type_scale: 1.0,
        line_weight: Some(Inherit::Layer),
        transparency: Inherit::Layer,
    };
    let x0 = fuzzed_f64(data, 0, 0.0);
    let y0 = fuzzed_f64(data, 4, 0.0);
    let w = fuzzed_f64(data, 8, 20.0).abs().clamp(1.0, 200.0);
    let h = fuzzed_f64(data, 12, 12.0).abs().clamp(1.0, 200.0);
    let flags = data.first().copied().unwrap_or(0);

    let dim_style = if flags & 1 == 0 { "ISO" } else { "TICK" };
    let label_text = format!("{w:.1}");
    let dim = Element {
        source: Ref::default(),
        layer: LayerId(0),
        style,
        shape: Shape::Dimension(Dimension {
            kind: DimensionKind::Linear {
                first: pt(x0, y0),
                second: pt(x0 + w, y0),
                line: pt(x0, y0 + h),
                rotation: 0.0,
                oblique: 0.0,
            },
            measurement: None,
            label: Label::Override {
                content: label_text.clone(),
                spans: vec![Span {
                    format: Format {
                        height: Some(Scaled::Value(len(2.5))),
                        ..Format::default()
                    },
                    piece: Piece::Text(label_text),
                }],
            },
            text: DimensionText {
                position: Some(pt(x0 + w * 0.5, y0 + h + 1.5)),
                moved: false,
                rotation: Some(0.0),
                attachment: None,
            },
            style: dim_style.to_owned(),
            block: None,
        }),
    };

    let outer = HatchLoop {
        boundary: Boundary::Polyline {
            vertices: vec![
                Vertex {
                    point: pt(x0, y0),
                    bulge: 0.0,
                },
                Vertex {
                    point: pt(x0 + w, y0),
                    bulge: 0.0,
                },
                Vertex {
                    point: pt(x0 + w, y0 + h),
                    bulge: 0.0,
                },
                Vertex {
                    point: pt(x0, y0 + h),
                    bulge: 0.0,
                },
            ],
            closed: true,
        },
        external: true,
        outermost: true,
        derived: false,
        text_box: false,
        sources: Vec::new(),
    };
    let hole = HatchLoop {
        boundary: Boundary::Edges(vec![
            Edge::Line {
                start: pt(x0 + w * 0.25, y0 + h * 0.25),
                end: pt(x0 + w * 0.75, y0 + h * 0.25),
            },
            Edge::Line {
                start: pt(x0 + w * 0.75, y0 + h * 0.25),
                end: pt(x0 + w * 0.75, y0 + h * 0.75),
            },
            Edge::Line {
                start: pt(x0 + w * 0.75, y0 + h * 0.75),
                end: pt(x0 + w * 0.25, y0 + h * 0.75),
            },
            Edge::Line {
                start: pt(x0 + w * 0.25, y0 + h * 0.75),
                end: pt(x0 + w * 0.25, y0 + h * 0.25),
            },
        ]),
        external: false,
        outermost: false,
        derived: false,
        text_box: false,
        sources: Vec::new(),
    };
    let hatch = Element {
        source: Ref::default(),
        layer: LayerId(0),
        style,
        shape: Shape::Hatch(Hatch {
            loops: if flags & 2 == 0 {
                vec![outer, hole]
            } else {
                vec![outer]
            },
            fill: if flags & 4 == 0 {
                Fill::Solid
            } else {
                Fill::Pattern(Pattern {
                    name: "ANSI31".to_owned(),
                    origin: PatternOrigin::Predefined,
                    lines: vec![PatternLine {
                        angle: 45.0,
                        base: [x0, y0],
                        offset: [0.0, 3.0],
                        dashes: vec![4.0, -2.0],
                    }],
                    angle: 0.0,
                    scale: 1.0,
                    double: (flags & 8) != 0,
                })
            },
            islands: if flags & 16 == 0 {
                Islands::Nested
            } else {
                Islands::Outer
            },
            associative: false,
            seeds: Vec::new(),
        }),
    };

    let text = Element {
        source: Ref::default(),
        layer: LayerId(0),
        style,
        shape: Shape::Text(Text {
            content: format!("FZ-{flags:02X}"),
            height: Height {
                value: len(3.0),
                meaning: HeightMeaning::CapHeight,
            },
            placement: Placement::Anchor {
                point: pt(x0, y0 - 4.0),
                horizontal: Horizontal::Left,
                vertical: Vertical::Baseline,
            },
            rotation: 0.0,
            width_factor: 1.0,
            oblique: 0.0,
            backward: false,
            upside_down: false,
            style: "STANDARD".to_owned(),
        }),
    };

    let mut drawing = Drawing2D::default();
    drawing.layers.push(Layer {
        id: LayerId(0),
        name: "0".to_owned(),
        state: None,
        style: None,
        follows_placement: false,
        description: None,
        source: Ref::default(),
    });
    drawing.dimension_styles.push(DimensionStyle {
        name: "ISO".to_owned(),
        size: 2.5,
        tick: None,
        scale: 1.0,
        ends: [Arrowhead::Default, Arrowhead::Default],
        leader: Arrowhead::Default,
        source: Ref::default(),
    });
    drawing.dimension_styles.push(DimensionStyle {
        name: "TICK".to_owned(),
        size: 2.5,
        tick: Some(2.0),
        scale: 1.0,
        ends: [Arrowhead::Default, Arrowhead::Default],
        leader: Arrowhead::Default,
        source: Ref::default(),
    });
    drawing.spaces.push(ModelSpace {
        id: space,
        unit: Unit::Millimeter,
        axes: Axes::EastNorth,
        elements: vec![dim, hatch, text],
        order: vec![0, 1, 2],
    });
    drawing
}

fn run(data: &[u8], limits: Limits) -> Vec<Vec<u8>> {
    let mut budget = Budget::new(limits);
    let mut diagnostics = Diagnostics::new();
    let cancel = CancelToken::new();
    let result = inspect(data, &mut Cx::new(&mut budget, &mut diagnostics, &cancel));
    let mut record = vec![
        format!(
            "{result:?} {:?}",
            Kind::ALL
                .iter()
                .map(|&k| budget.used(k))
                .collect::<Vec<_>>()
        )
        .into_bytes(),
    ];

    let mut gs_budget = Budget::new(limits);
    let mut gs_diag = Diagnostics::new();
    let gs_result = inspect_glyph_shapes(data, &mut Cx::new(&mut gs_budget, &mut gs_diag, &cancel));
    record.push(
        format!(
            "{gs_result:?} {:?}",
            Kind::ALL
                .iter()
                .map(|&k| gs_budget.used(k))
                .collect::<Vec<_>>()
        )
        .into_bytes(),
    );

    // 最大 256 行の合成。線分・三角形・実字形と字形定義に任意の f32 ビット列を詰めて v1/v2・ZLGS を検証する。
    let mut display = Display::default();
    for (i, chunk) in data.as_chunks::<4>().0.iter().take(256).enumerate() {
        let bits = u32::from_le_bytes(*chunk);
        let f = f32::from_bits(bits);
        display.segments.push([f; 8]);
        display.segment_owner.push(i as u32);
        display.segment_style.push([bits, !bits]);
        if i % 4 == 0 {
            display.triangles.push([f; 12]);
            display.triangle_owner.push(i as u32);
            display.triangle_style.push([bits, !bits]);
        }
        if i % 8 == 0 {
            let mut shape = GlyphShape {
                contours: vec![vec![[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]]],
                triangles: vec![[0.0, 0.0, 1.0, 0.0, 0.5, 1.0]],
                closed: (bits & 1) == 0,
                bounds: None,
            };
            shape.compute_bounds();
            let shape_id = display.push_glyph_shape(shape);
            display.glyphs.push([f; 8]);
            display.glyph_ref.push(shape_id);
            display.glyph_owner.push(i as u32);
            display.glyph_style.push([bits, !bits]);
        }
    }
    display.clear_dirty();
    if let Some(&first) = data.first() {
        let idx = usize::from(first);
        display.dirty.segments.mark_one(idx);
        display.dirty.triangles.mark_one(idx / 4);
        display.dirty.glyphs.mark_one(idx / 8);
    }
    for full in [false, true] {
        for v2 in [false, true] {
            let mut budget = Budget::new(limits);
            let mut diagnostics = Diagnostics::new();
            let result = if v2 {
                encode_v2(
                    &display,
                    full,
                    &mut Cx::new(&mut budget, &mut diagnostics, &cancel),
                )
            } else {
                encode(
                    &display,
                    full,
                    &mut Cx::new(&mut budget, &mut diagnostics, &cancel),
                )
            };
            match result {
                Ok(bytes) => {
                    let mut read_budget = Budget::new(zumen_sdk::testkit::fuzz_call_limits());
                    let mut cx = Cx::new(&mut read_budget, &mut diagnostics, &cancel);
                    assert!(inspect(&bytes, &mut cx).is_ok());
                    record.push(bytes);
                }
                Err(error) => record.push(format!("{error:?}").into_bytes()),
            }
            record.push(
                format!(
                    "{:?}",
                    Kind::ALL
                        .iter()
                        .map(|&k| budget.used(k))
                        .collect::<Vec<_>>()
                )
                .into_bytes(),
            );
        }
        let mut g_budget = Budget::new(limits);
        let mut g_diag = Diagnostics::new();
        let since = if full {
            0
        } else {
            display.dirty.glyph_shapes_since
        };
        let g_result = encode_glyph_shapes(
            &display,
            since,
            &mut Cx::new(&mut g_budget, &mut g_diag, &cancel),
        );
        match g_result {
            Ok(bytes) => {
                let mut read_budget = Budget::new(zumen_sdk::testkit::fuzz_call_limits());
                let mut cx = Cx::new(&mut read_budget, &mut g_diag, &cancel);
                assert!(inspect_glyph_shapes(&bytes, &mut cx).is_ok());
                record.push(bytes);
            }
            Err(error) => record.push(format!("{error:?}").into_bytes()),
        }
    }

    // 寸法・ハッチング・文字の LiveDisplay 展開と ZLDP v2 出力・選択の再現性を確認する。
    let drawing = build_fuzzed_drawing(data);
    let fonts = FontSet::default();
    let options = zumen_scene::Options {
        origin: zumen_drawing::Origin::Space(SpaceId(0)),
        tolerance: Some(0.1),
        print: false,
        region: None,
        palette: zumen_scene::Palette::default(),
        chunking: zumen_scene::Chunking::DEFAULT,
    };
    let mut ld_budget = Budget::new(limits);
    let mut ld_diag = Diagnostics::new();
    let built = LiveDisplay::build(
        &drawing,
        &options,
        &fonts,
        &mut Cx::new(&mut ld_budget, &mut ld_diag, &cancel),
    );
    match built {
        Ok(live_display) => {
            let mut enc_budget = Budget::new(limits);
            let mut enc_diag = Diagnostics::new();
            let pkt = live_display
                .encode_packet_v2(true, &mut Cx::new(&mut enc_budget, &mut enc_diag, &cancel));
            match pkt {
                Ok(bytes) => record.push(bytes),
                Err(err) => record.push(format!("{err:?}").into_bytes()),
            }
            let mut sel_budget = Budget::new(limits);
            let mut sel_diag = Diagnostics::new();
            let sel = live_display.select_point(
                [0.0, 0.0],
                2.0,
                &mut Cx::new(&mut sel_budget, &mut sel_diag, &cancel),
            );
            record.push(format!("{sel:?}").into_bytes());
        }
        Err(err) => record.push(format!("ld:{err:?}").into_bytes()),
    }
    record
}

fuzz_target!(|data: &[u8]| {
    let result = zumen_sdk::testkit::survives_calls(|limits| {
        let limits = limits
            .with(Kind::DecodedBytes, Limit::Finite(4 << 20))
            .with(Kind::Work, Limit::Finite(1 << 18));
        let mut record = run(data, limits);
        let small = u64::from(data.first().copied().unwrap_or(0));
        for kind in [
            Kind::InputBytes,
            Kind::DecodedBytes,
            Kind::Records,
            Kind::Work,
        ] {
            record.extend(run(data, limits.with(kind, Limit::Finite(small))));
        }
        record
    });
    assert!(result.is_ok(), "同じ入力と予算で表示差分の結果が変わる");
});
