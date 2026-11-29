//! `entities` の `view` 指定（可視レイヤ・回転切り抜き・ページング・Arrow/TSV・異常系・予算停止）の合成入力。
#![cfg_attr(test, allow(dead_code))]

use zumen_base::{Key, Ref};
use zumen_drawing::*;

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

/// 5 レイヤ・7 要素・3 ビュー（縮小矩形・45 度回転ひし形・切り抜き空）を持つ合成図面。
pub fn fixture() -> (binary::Source, Drawing2D) {
    let paper = |x, y| PaperPoint {
        sheet: SheetId(0),
        x,
        y,
    };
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
        line_el(1, 0x1, 1, 0.0, 0.0, 10.0, 10.0),
        line_el(2, 0x2, 2, 5.0, 5.0, 6.0, 6.0),
        line_el(3, 0x3, 3, 5.0, 5.0, 6.0, 6.0),
        line_el(4, 0x4, 4, 5.0, 5.0, 6.0, 6.0),
        line_el(5, 0x5, 5, 19.0, 19.0, 19.5, 19.5),
        line_el(6, 0x6, 99, 20.0, 5.0, 25.0, 5.0),
        line_el(7, 0x7, 1, 50.0, 50.0, 60.0, 60.0),
    ];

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

    let view2 = View {
        sheet: SheetId(0),
        space: SpaceId(0),
        transform: Affine {
            m: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        },
        paper_unit: None,
        clip: Vec::new(),
        hidden_layers: Vec::new(),
        source: Ref::at_record(102).with_key(Key::Handle(0xA2)),
    };

    let drawing = {
        let mut drawing_out = Drawing2D::new();
        drawing_out.layers = layers;
        drawing_out.spaces = vec![ModelSpace {
            id: SpaceId(0),
            unit: Unit::Millimeter,
            axes: Axes::EastNorth,
            order: (0..elements.len()).collect(),
            elements,
        }];
        drawing_out.sheets = vec![Sheet {
            id: SheetId(0),
            name: Some("Layout1".into()),
            size: Some([PaperLength(297.0), PaperLength(210.0)]),
            elements: Vec::new(),
            views: vec![view0, view1, view2],
            order: vec![SheetItem::View(0), SheetItem::View(1), SheetItem::View(2)],
            source: Ref::at_record(50).with_key(Key::Handle(0x51)),
        }];
        drawing_out
    };

    (
        binary::Source {
            format: "test-entity-view".into(),
            family: "drawing".into(),
            hash: Hash([0x61; 16]),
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
    let result = include_str!("entity_view_case.json").replace("$HEX", &hex);
    let output = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../bindings/conformance/cases/entity_view.json");
    if std::env::args().nth(1).as_deref() == Some("--check") {
        if std::fs::read_to_string(output)
            .map_err(|e| e.to_string())?
            .replace("\r\n", "\n")
            != result.replace("\r\n", "\n")
        {
            return Err("ビュー指定の適合入力が古い".into());
        }
    } else {
        std::fs::write(output, result).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
fn main() {}
