//! 公開 entities で、形の値で表せない壊れた要素の geometry を黙って省かず、種類と元のレコードを診断する（#884・#943）。
//! 幅のある LWPOLYLINE など Drawing2D の正当な図形は geometry として返す。
#![cfg(feature = "drawing")]
#![allow(clippy::unwrap_used, clippy::panic)] // 合成入力と期待する応答を読むテスト。

use zumen_abi1::{Session, Status};
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Key, Ref};
use zumen_drawing::{
    Axes, Drawing2D, Element, LayerId, Length, ModelLength, ModelPoint, ModelSpace, PaperLength,
    Shape, SpaceId, Style, Unit, binary,
};
use zumen_json::Value;

/// 線分 1 本と、一定幅を持つ LWPOLYLINE 1 本の DXF（どちらも geometry を返せる）
const WEIGHTED_POLYLINE_DXF: &str = "0\nSECTION\n2\nENTITIES\n\
0\nLINE\n5\n10\n8\n0\n10\n0\n20\n0\n11\n10\n21\n5\n\
0\nLWPOLYLINE\n5\n11\n8\n0\n90\n2\n70\n0\n43\n0.5\n10\n0\n20\n0\n10\n4\n20\n3\n\
0\nENDSEC\n0\nEOF\n";

fn call(session: &mut Session, request: &str) -> (Status, Value) {
    let reply = session.call(request.as_bytes(), &CancelToken::new());
    (reply.status, zumen_json::parse(&reply.response).unwrap())
}

fn entities(session: &mut Session, fields: &str) -> Value {
    let (status, result) = call(
        session,
        &format!(r#"{{"v":1,"op":"entities","doc":"a","fields":{fields}}}"#),
    );
    assert_eq!(status, Status::Ok, "{result:?}");
    result
}

/// この試験の診断（図面の単位などの、読みの診断を除く）
fn diagnostics(result: &Value) -> Vec<&Value> {
    let Some(Value::Array(items)) = result.pointer("/diagnostics") else {
        panic!("diagnostics: {result:?}");
    };
    let code = Value::String("drawing.entity-geometry.unsupported".to_owned());
    items
        .iter()
        .filter(|item| item.pointer("/code") == Some(&code))
        .collect()
}

#[test]
fn weighted_polyline_returns_geometry_with_width() {
    let mut session = Session::new(b"").unwrap();
    session
        .push(b"a", WEIGHTED_POLYLINE_DXF.as_bytes())
        .unwrap();
    let opened = call(&mut session, r#"{"v":1,"op":"open","input":"a"}"#);
    assert_eq!(opened.0, Status::Ok, "{opened:?}");

    let result = entities(&mut session, r#"["id","kind","geometry"]"#);
    let Some(Value::Array(items)) = result.pointer("/result/items") else {
        panic!("items: {result:?}");
    };
    assert_eq!(items.len(), 2, "{result:?}");
    assert!(items[0].pointer("/geometry").is_some(), "{result:?}");
    assert_eq!(
        items[1].pointer("/geometry/shape"),
        Some(&Value::String("polyline".to_owned()))
    );
    assert_eq!(
        items[1].pointer("/geometry/width"),
        Some(&zumen_json::parse(b"0.5").unwrap())
    );
    assert!(diagnostics(&result).is_empty(), "{result:?}");
}

#[test]
fn omitted_geometry_is_reported_with_kind_and_record() {
    // モデル空間の円に用紙の長さ（PaperLength）の半径を置いた不整合な要素は geometry を省き診断する
    let point = |x, y| ModelPoint {
        space: SpaceId(0),
        x,
        y,
    };
    let drawing = {
        let mut drawing_out = Drawing2D::new();
        drawing_out.spaces = vec![ModelSpace {
            id: SpaceId(0),
            unit: Unit::Millimeter,
            axes: Axes::EastNorth,
            elements: vec![
                Element {
                    source: Ref::at_record(10).with_key(Key::Handle(0x10)),
                    layer: LayerId(0),
                    style: Style::BLOCK,
                    shape: Shape::Line {
                        start: point(0.0, 0.0),
                        end: point(10.0, 5.0),
                    },
                },
                Element {
                    source: Ref::at_record(11).with_key(Key::Handle(0x11)),
                    layer: LayerId(0),
                    style: Style::BLOCK,
                    shape: Shape::Circle {
                        center: point(0.0, 0.0),
                        radius: Length::Paper(PaperLength(5.0)),
                    },
                },
                Element {
                    source: Ref::at_record(12).with_key(Key::Handle(0x12)),
                    layer: LayerId(0),
                    style: Style::BLOCK,
                    shape: Shape::Circle {
                        center: point(1.0, 2.0),
                        radius: Length::Model(ModelLength {
                            space: SpaceId(0),
                            value: 3.0,
                        }),
                    },
                },
            ],
            order: vec![0, 1, 2],
        }];
        drawing_out
    };
    let source = binary::Source {
        format: "test-omitted-geometry".into(),
        family: "test".into(),
        hash: zumen_drawing::Hash([0x31; 16]),
    };
    let bytes = binary::write(
        &source,
        &drawing,
        &mut Cx::new(
            &mut Budget::default(),
            &mut Diagnostics::new(),
            &CancelToken::new(),
        ),
    )
    .unwrap();
    let mut session = Session::new(b"").unwrap();
    session.push(b"a", &bytes).unwrap();
    let opened = call(&mut session, r#"{"v":1,"op":"open","input":"a"}"#);
    assert_eq!(opened.0, Status::Ok, "{opened:?}");

    let result = entities(&mut session, r#"["id","kind","geometry"]"#);
    let Some(Value::Array(items)) = result.pointer("/result/items") else {
        panic!("items: {result:?}");
    };
    assert_eq!(items.len(), 3, "{result:?}");
    assert!(items[0].pointer("/geometry").is_some(), "{result:?}");
    assert!(items[1].pointer("/geometry").is_none(), "{result:?}");
    assert!(items[2].pointer("/geometry").is_some(), "{result:?}");
    let found = diagnostics(&result);
    assert_eq!(found.len(), 1, "{result:?}");
    assert_eq!(
        found[0].pointer("/severity"),
        Some(&Value::String("warning".to_owned()))
    );
    assert_eq!(
        found[0].pointer("/params/kind"),
        Some(&Value::String("circle".to_owned()))
    );
    assert_eq!(
        found[0].pointer("/at/0/record"),
        Some(&zumen_json::parse(b"11").unwrap())
    );

    // geometry を求めなければ、診断も出さない
    let plain = entities(&mut session, r#"["id","kind"]"#);
    assert!(diagnostics(&plain).is_empty(), "{plain:?}");
}
