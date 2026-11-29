//! プラグインを、Rust で束ねる形と、「コアとプラグイン」の CLI を `process` の形で使う形で呼ぶ（#399・#946）。
//! 読んだ図面を図面モデルのバイナリで別のセッションに渡す形と、SDK のテストキット（往復・ID・予算と中断の原子性）
//! も確かめる（決定 0017・0247）。wasm の別のモジュールの形は、`tests/wasm.mjs` で確かめる。

use zumen_abi1::{Session, Status};
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Ref, codes as base_codes};
use zumen_drawing::{
    Affine, Axes, Changes, Drawing2D, Edit, Element, Hash, Inherit, Layer, LayerId, Length,
    ModelPoint, ModelSpace, PaperPoint, Placed, Seen, Shape, Sheet, SheetId, SheetItem, SpaceId,
    Style, Unit, id,
};
use zumen_json::Value;
use zumen_plugin_template::{Lines, PLUGINS, codes};
use zumen_sdk::conversion::ConversionFidelity;
use zumen_sdk::{Apply, Codec, Lift, testkit};

const SAMPLE: &[u8] = b"ZUMEN-LINES 1\n0 0 1000 0\n\n1000 0 1000 x\n1000 0 1000 500\n";
const CLEAN: &[u8] = b"ZUMEN-LINES 1\n0 0 1000 0\n1000 0 1000 500\n";

/// `tests/wasm.mjs` と同じ合成 DXF（layer 0 の線分・layer WALL の線分・未対応の円）
const DXF_SAMPLE: &[u8] = concat!(
    "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n",
    "0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLAYER\n",
    "0\nLAYER\n5\n10\n2\n0\n70\n0\n62\n7\n6\nCONTINUOUS\n",
    "0\nLAYER\n5\n11\n2\nWALL\n70\n0\n62\n1\n6\nCONTINUOUS\n",
    "0\nENDTAB\n0\nENDSEC\n",
    "0\nSECTION\n2\nENTITIES\n",
    "0\nLINE\n5\nA1\n8\n0\n10\n0\n20\n0\n11\n1000\n21\n0\n",
    "0\nLINE\n5\nA2\n8\nWALL\n10\n1000\n20\n0\n11\n1000\n21\n500\n",
    "0\nCIRCLE\n5\nA3\n8\n0\n10\n500\n20\n250\n40\n50\n",
    "0\nENDSEC\n0\nEOF\n",
)
.as_bytes();

#[derive(Clone, Debug, PartialEq, Eq)]
struct StepOutput {
    label: &'static str,
    status: Status,
    response: Vec<u8>,
    blob: Option<Vec<u8>>,
}

#[cfg(test)]
fn call(session: &mut Session, request: &str) -> (Status, String) {
    let reply = session.call(request.as_bytes(), &CancelToken::new());
    (reply.status, String::from_utf8(reply.response).unwrap())
}

#[cfg(test)]
fn call_with_cancel(
    session: &mut Session,
    request: &str,
    cancel: &CancelToken,
) -> (Status, String) {
    let reply = session.call(request.as_bytes(), cancel);
    (reply.status, String::from_utf8(reply.response).unwrap())
}

#[cfg(test)]
fn parse_json(text: &str) -> Value {
    zumen_json::parse(text.as_bytes()).unwrap()
}

#[cfg(test)]
fn json_str<'a>(value: &'a Value, pointer: &str) -> &'a str {
    let Some(Value::String(text)) = value.pointer(pointer) else {
        panic!("文字列がない: {pointer}");
    };
    text.as_str()
}

#[cfg(test)]
fn json_u64(value: &Value, pointer: &str) -> u64 {
    let Some(Value::Number(num)) = value.pointer(pointer) else {
        panic!("数値がない: {pointer}");
    };
    num.as_str().parse::<u64>().unwrap()
}

#[cfg(test)]
fn json_u32(value: &Value, pointer: &str) -> u32 {
    u32::try_from(json_u64(value, pointer)).unwrap()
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

fn model_line(x1: f64, y1: f64, x2: f64, y2: f64) -> Placed {
    let space = SpaceId(0);
    Placed::Model(Element {
        source: Ref::default(),
        layer: LayerId(0),
        style: default_style(),
        shape: Shape::Line {
            start: ModelPoint {
                space,
                x: x1,
                y: y1,
            },
            end: ModelPoint {
                space,
                x: x2,
                y: y2,
            },
        },
    })
}

fn drawing_ids_from_bytes(src: &[u8]) -> Result<Vec<String>, String> {
    let (file, _) = testkit::read::<Lines>(src);
    let file = file.map_err(|e| format!("読めない: {e:?}"))?;
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let drawing = file
        .lift(&mut Cx::new(&mut budget, &mut diag, &cancel))
        .map_err(|e| format!("lift できない: {e:?}"))?;
    let mut out = Vec::new();
    for space in &drawing.spaces {
        let place = id::space(space.id);
        let mut namer = id::Namer::new(&place);
        for (index, element) in space.elements.iter().enumerate() {
            out.push(namer.next(index, element));
        }
    }
    Ok(out)
}

fn same_drawing(before: &Drawing2D, after: &Drawing2D) -> Result<(), String> {
    if before.spaces.len() != after.spaces.len() {
        return Err("空間の数が違う".to_string());
    }
    for (a, b) in before.spaces.iter().zip(&after.spaces) {
        if a.unit != b.unit || a.elements.len() != b.elements.len() {
            return Err("空間の単位または要素数が違う".to_string());
        }
        for (ea, eb) in a.elements.iter().zip(&b.elements) {
            if ea.shape != eb.shape {
                return Err(format!("要素の形が違う: {:?} != {:?}", ea.shape, eb.shape));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
fn sample_element_hash(index: usize) -> Hash {
    let (file, _) = testkit::read::<Lines>(SAMPLE);
    let file = file.unwrap();
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let drawing = file
        .lift(&mut Cx::new(&mut budget, &mut diag, &cancel))
        .unwrap();
    Hash::element(&drawing.spaces[0].elements[index])
}

/// 読み取り・編集・変換・予算停止・中断をひと通り試し、各手順の応答と blob を返す
#[cfg(test)]
fn run_workflow(session: &mut Session) -> Vec<StepOutput> {
    let mut log = Vec::new();
    let mut record =
        |label: &'static str, status: Status, response: &str, blob: Option<Vec<u8>>| {
            log.push(StepOutput {
                label,
                status,
                response: response.as_bytes().to_vec(),
                blob,
            });
        };

    // 1. capabilities: write = true かつ既存 op を持つ
    let (status, capabilities) = call(session, r#"{"v": 1, "op": "capabilities"}"#);
    assert_eq!(status, Status::Ok, "{capabilities}");
    let caps = parse_json(&capabilities);
    let Some(Value::Array(formats)) = caps.pointer("/result/formats") else {
        panic!("formats がない: {capabilities}");
    };
    assert!(
        formats.iter().any(|format| {
            format.pointer("/id") == Some(&Value::String("zumen_lines".to_string()))
                && format.pointer("/family") == Some(&Value::String("zumen_lines".to_string()))
                && format.pointer("/read") == Some(&Value::Bool(true))
                && format.pointer("/write") == Some(&Value::Bool(true))
        }),
        "{capabilities}"
    );
    record("capabilities", status, &capabilities, None);

    // 2. open + entities（不正な行の警告を保ちつつ 2 本の線分を読む）
    session.push(b"a.txt", SAMPLE).unwrap();
    let (status, open) = call(session, r#"{"v": 1, "op": "open", "input": "a.txt"}"#);
    assert_eq!(status, Status::Ok, "{open}");
    let open_json = parse_json(&open);
    assert_eq!(json_str(&open_json, "/result/format"), "zumen_lines");
    assert!(open.contains(codes::LINE_INVALID.name()), "{open}");
    record("open", status, &open, None);

    let (status, drawing_info) = call(session, r#"{"v": 1, "op": "drawing", "doc": "a.txt"}"#);
    assert_eq!(status, Status::Ok, "{drawing_info}");
    let original_doc_hash = json_str(&parse_json(&drawing_info), "/result/hash").to_string();

    let (status, entities) = call(
        session,
        r#"{"v": 1, "op": "entities", "doc": "a.txt", "fields": ["hash", "geometry"]}"#,
    );
    assert_eq!(status, Status::Ok, "{entities}");
    let ent_json = parse_json(&entities);
    assert_eq!(json_str(&ent_json, "/result/items/0/id"), "space/0/r0");
    assert_eq!(json_str(&ent_json, "/result/items/1/id"), "space/0/r1");
    let hash0 = json_str(&ent_json, "/result/items/0/hash").to_string();
    let hash1 = json_str(&ent_json, "/result/items/1/hash").to_string();
    record("entities_before", status, &entities, None);

    // 3. apply（replace + transform + copy + add、空行・不正行を保ち ids_shifted は立たない）
    let apply_req = format!(
        r#"{{"v": 1, "op": "apply", "doc": "a.txt", "hash": "{original_doc_hash}", "edits": [
            {{"kind": "replace", "id": "space/0/r0", "hash": "{hash0}", "geometry": {{"shape": "line", "start": [0, 0], "end": [2000, 0]}}}},
            {{"kind": "transform", "id": "space/0/r1", "hash": "{hash1}", "matrix": [1, 0, 100, 0, 1, 200]}},
            {{"kind": "add", "place": "space/0", "geometry": {{"shape": "line", "start": [0, 500], "end": [500, 500]}}}}
        ]}}"#
    );
    let (status, apply_resp) = call(session, &apply_req);
    assert_eq!(status, Status::Ok, "{apply_resp}");
    let apply_json = parse_json(&apply_resp);
    assert_eq!(apply_json.pointer("/result/ids_shifted"), None);
    let blob_index = json_u32(&apply_json, "/blobs/0/id");
    let edited_bytes = session.take(blob_index).unwrap();
    assert_eq!(
        edited_bytes,
        b"ZUMEN-LINES 1\n0 0 2000 0\n\n1000 0 1000 x\n1100 200 1100 700\n0 500 500 500\n"
    );
    let hash0_after = json_str(&apply_json, "/result/applied/0/hash").to_string();
    let hash2_after = json_str(&apply_json, "/result/applied/2/hash").to_string();
    record("apply_edit", status, &apply_resp, Some(edited_bytes));

    // 4. apply（copy）
    let copy_req = format!(
        r#"{{"v": 1, "op": "apply", "doc": "a.txt", "edits": [
            {{"kind": "copy", "id": "space/0/r2", "hash": "{hash2_after}", "matrix": [1, 0, 0, 0, 1, 100]}}
        ]}}"#
    );
    let (status, copy_resp) = call(session, &copy_req);
    assert_eq!(status, Status::Ok, "{copy_resp}");
    let copy_json = parse_json(&copy_resp);
    assert_eq!(copy_json.pointer("/result/ids_shifted"), None);
    assert_eq!(json_str(&copy_json, "/result/applied/0/id"), "space/0/r3");
    let copy_blob = session.take(json_u32(&copy_json, "/blobs/0/id")).unwrap();
    assert_eq!(
        copy_blob,
        b"ZUMEN-LINES 1\n0 0 2000 0\n\n1000 0 1000 x\n1100 200 1100 700\n0 500 500 500\n0 600 500 600\n"
    );
    record("apply_copy", status, &copy_resp, Some(copy_blob));

    // 5. apply（remove で先頭を消すと後続 ID がずれるため ids_shifted = true）
    let remove_req = format!(
        r#"{{"v": 1, "op": "apply", "doc": "a.txt", "edits": [
            {{"kind": "remove", "id": "space/0/r0", "hash": "{hash0_after}"}}
        ]}}"#
    );
    let (status, remove_resp) = call(session, &remove_req);
    assert_eq!(status, Status::Ok, "{remove_resp}");
    let remove_json = parse_json(&remove_resp);
    assert_eq!(
        remove_json.pointer("/result/ids_shifted"),
        Some(&Value::Bool(true))
    );
    let remove_blob = session.take(json_u32(&remove_json, "/blobs/0/id")).unwrap();
    assert_eq!(
        remove_blob,
        b"ZUMEN-LINES 1\n\n1000 0 1000 x\n1100 200 1100 700\n0 500 500 500\n0 600 500 600\n"
    );
    record("apply_remove", status, &remove_resp, Some(remove_blob));

    // 6. apply の失敗・予算停止・中断で文書を汚さないこと
    let (status, before_fail) = call(
        session,
        r#"{"v": 1, "op": "entities", "doc": "a.txt", "fields": ["hash", "geometry"]}"#,
    );
    assert_eq!(status, Status::Ok, "{before_fail}");
    let before_json = parse_json(&before_fail);
    let cur_hash0 = json_str(&before_json, "/result/items/0/hash").to_string();

    // 古い要素ハッシュ
    let stale_req = format!(
        r#"{{"v": 1, "op": "apply", "doc": "a.txt", "edits": [{{"kind": "remove", "id": "space/0/r0", "hash": "{hash0}"}}]}}"#
    );
    let (status, stale_resp) = call(session, &stale_req);
    assert_eq!(status, Status::Failed, "{stale_resp}");
    assert!(stale_resp.contains("change.element.stale"), "{stale_resp}");
    record("apply_stale", status, &stale_resp, None);

    // 古い文書ハッシュ
    let stale_doc_req = format!(
        r#"{{"v": 1, "op": "apply", "doc": "a.txt", "hash": "{original_doc_hash}", "edits": [{{"kind": "remove", "id": "space/0/r0", "hash": "{cur_hash0}"}}]}}"#
    );
    let (status, stale_doc_resp) = call(session, &stale_doc_req);
    assert_eq!(status, Status::Failed, "{stale_doc_resp}");
    assert!(
        stale_doc_resp.contains("change.document.stale"),
        "{stale_doc_resp}"
    );
    record("apply_stale_doc", status, &stale_doc_resp, None);

    // 未対応の編集（restyle）
    let restyle_req = format!(
        r#"{{"v": 1, "op": "apply", "doc": "a.txt", "edits": [{{"kind": "restyle", "id": "space/0/r0", "hash": "{cur_hash0}", "layer": "0"}}]}}"#
    );
    let (status, restyle_resp) = call(session, &restyle_req);
    assert_eq!(status, Status::Failed, "{restyle_resp}");
    assert!(
        restyle_resp.contains("change.edit.unsupported"),
        "{restyle_resp}"
    );
    record("apply_unsupported", status, &restyle_resp, None);

    // 予算超過（work: 1）
    let budget_req = format!(
        r#"{{"v": 1, "op": "apply", "doc": "a.txt", "budget": {{"work": 1}}, "edits": [{{"kind": "remove", "id": "space/0/r0", "hash": "{cur_hash0}"}}]}}"#
    );
    let (status, budget_resp) = call(session, &budget_req);
    assert_eq!(status, Status::Failed, "{budget_resp}");
    assert!(
        budget_resp.contains("budget.work.exceeded"),
        "{budget_resp}"
    );
    record("apply_budget", status, &budget_resp, None);

    // いずれの失敗・停止後も文書が変わっていない
    let (status, after_fail) = call(
        session,
        r#"{"v": 1, "op": "entities", "doc": "a.txt", "fields": ["hash", "geometry"]}"#,
    );
    assert_eq!(status, Status::Ok);
    assert_eq!(after_fail, before_fail);

    // 7. DXF を開いて convert_estimate（limit 0 / 1 / 100）と convert を照合する
    session.push(b"source.dxf", DXF_SAMPLE).unwrap();
    let (status, open_dxf) = call(session, r#"{"v": 1, "op": "open", "input": "source.dxf"}"#);
    assert_eq!(status, Status::Ok, "{open_dxf}");

    let (status, est0) = call(
        session,
        r#"{"v": 1, "op": "convert_estimate", "doc": "source.dxf", "format": "zumen_lines", "to": "from_dxf.txt", "limit": 0}"#,
    );
    assert_eq!(status, Status::Ok, "{est0}");
    let (status, est1) = call(
        session,
        r#"{"v": 1, "op": "convert_estimate", "doc": "source.dxf", "format": "zumen_lines", "to": "from_dxf.txt", "limit": 1}"#,
    );
    assert_eq!(status, Status::Ok, "{est1}");
    let (status, est100) = call(
        session,
        r#"{"v": 1, "op": "convert_estimate", "doc": "source.dxf", "format": "zumen_lines", "to": "from_dxf.txt", "limit": 100}"#,
    );
    assert_eq!(status, Status::Ok, "{est100}");
    let est0_json = parse_json(&est0);
    let est1_json = parse_json(&est1);
    let est100_json = parse_json(&est100);
    // limit に依らずハッシュ・要素数・集計・診断は一致する
    for other in [&est1_json, &est100_json] {
        assert_eq!(
            est0_json.pointer("/result/estimate/hash"),
            other.pointer("/result/estimate/hash")
        );
        assert_eq!(
            est0_json.pointer("/result/estimate/elements"),
            other.pointer("/result/estimate/elements")
        );
        assert_eq!(
            est0_json.pointer("/result/estimate/counts"),
            other.pointer("/result/estimate/counts")
        );
        assert_eq!(
            est0_json.pointer("/diagnostics"),
            other.pointer("/diagnostics")
        );
    }
    assert_eq!(json_u64(&est100_json, "/result/estimate/elements"), 2);
    assert_eq!(json_u64(&est100_json, "/result/estimate/total"), 3);
    assert_eq!(
        est0_json.pointer("/result/estimate/truncated"),
        Some(&Value::Bool(true))
    );
    assert_eq!(
        est100_json.pointer("/result/estimate/truncated"),
        Some(&Value::Bool(false))
    );
    assert!(est100.contains("convert.item.drawn"), "{est100}");
    assert!(est100.contains("convert.element.unsupported"), "{est100}");
    record("convert_estimate_dxf", status, &est100, None);

    // 見積もりでは文書が登録されない
    let (missing_status, missing_resp) = call(
        session,
        r#"{"v": 1, "op": "entities", "doc": "from_dxf.txt"}"#,
    );
    assert_eq!(missing_status, Status::Failed, "{missing_resp}");
    assert!(
        missing_resp.contains("call.document.missing"),
        "{missing_resp}"
    );

    // 実変換（見積もりとハッシュ・要素数・診断が完全一致する）
    let (status, conv) = call(
        session,
        r#"{"v": 1, "op": "convert", "doc": "source.dxf", "format": "zumen_lines", "to": "from_dxf.txt"}"#,
    );
    assert_eq!(status, Status::Ok, "{conv}");
    let conv_json = parse_json(&conv);
    assert_eq!(
        conv_json.pointer("/result/hash"),
        est100_json.pointer("/result/estimate/hash")
    );
    assert_eq!(
        conv_json.pointer("/result/elements"),
        est100_json.pointer("/result/estimate/elements")
    );
    assert_eq!(
        conv_json.pointer("/diagnostics"),
        est100_json.pointer("/diagnostics")
    );
    let conv_blob = session.take(json_u32(&conv_json, "/blobs/0/id")).unwrap();
    assert_eq!(conv_blob, CLEAN);
    record("convert_dxf", status, &conv, Some(conv_blob));

    // 変換直後の文書もそのまま entities・apply で使える
    let (status, conv_entities) = call(
        session,
        r#"{"v": 1, "op": "entities", "doc": "from_dxf.txt", "fields": ["hash"]}"#,
    );
    assert_eq!(status, Status::Ok, "{conv_entities}");
    let conv_ent_json = parse_json(&conv_entities);
    assert_eq!(json_u64(&conv_ent_json, "/result/total"), 2);

    // 8. convert の予算停止では新しい文書・blob を残さない
    let (status, conv_budget) = call(
        session,
        r#"{"v": 1, "op": "convert", "doc": "source.dxf", "format": "zumen_lines", "to": "stopped.txt", "budget": {"work": 1}}"#,
    );
    assert_eq!(status, Status::Failed, "{conv_budget}");
    assert!(
        conv_budget.contains("budget.work.exceeded"),
        "{conv_budget}"
    );
    record("convert_budget", status, &conv_budget, None);

    let (st, resp) = call(
        session,
        r#"{"v": 1, "op": "entities", "doc": "stopped.txt"}"#,
    );
    assert_eq!(st, Status::Failed, "{resp}");
    assert!(resp.contains("call.document.missing"), "{resp}");

    // 9. zumen_lines 自身からの convert（正規化出力）
    let (status, conv_self) = call(
        session,
        r#"{"v": 1, "op": "convert", "doc": "from_dxf.txt", "format": "zumen_lines", "to": "copy.txt"}"#,
    );
    assert_eq!(status, Status::Ok, "{conv_self}");
    let self_json = parse_json(&conv_self);
    let self_blob = session.take(json_u32(&self_json, "/blobs/0/id")).unwrap();
    assert_eq!(self_blob, CLEAN);
    record("convert_self", status, &conv_self, Some(self_blob));

    log
}

#[test]
fn the_codec_reads_lifts_applies_and_lowers() {
    let (file, diagnostics) = testkit::read::<Lines>(SAMPLE);
    let file = file.unwrap();
    assert_eq!(file.lines.len(), 2);
    assert_eq!(
        diagnostics.iter().map(|d| d.code()).collect::<Vec<_>>(),
        [codes::LINE_INVALID]
    );
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let drawing = file
        .lift(&mut Cx::new(&mut budget, &mut diag, &cancel))
        .unwrap();
    let Shape::Line { end, .. } = &drawing.spaces[0].elements[1].shape else {
        panic!("線分でない");
    };
    assert_eq!((end.x, end.y), (1000.0, 500.0));
    // 1 行目が違えば読まない
    let (file, diagnostics) = testkit::read::<Lines>(b"ZUMEN-LINES 2\n");
    assert!(file.is_err());
    assert_eq!(diagnostics[0].code(), codes::FILE_INVALID);
    assert!(!Lines::SIGNATURES[0].matches(b"ZUMEN-LINES 2\n"));

    // 単位換算（m → mm）・未対応形・用紙空間の棄却を Lower で確かめる
    let space = SpaceId(0);
    let mixed = {
        let mut drawing_out = Drawing2D::new();
        drawing_out.spaces = vec![ModelSpace {
            id: space,
            unit: Unit::Meter,
            axes: Axes::EastNorth,
            order: vec![0, 1],
            elements: vec![
                Element {
                    source: Ref::at_record(0),
                    layer: LayerId(0),
                    style: default_style(),
                    shape: Shape::Line {
                        start: ModelPoint {
                            space,
                            x: 0.0,
                            y: 0.0,
                        },
                        end: ModelPoint {
                            space,
                            x: 1.5,
                            y: 2.0,
                        },
                    },
                },
                Element {
                    source: Ref::at_record(1),
                    layer: LayerId(0),
                    style: default_style(),
                    shape: Shape::Circle {
                        center: ModelPoint {
                            space,
                            x: 1.0,
                            y: 1.0,
                        },
                        radius: Length::Model(zumen_drawing::ModelLength { space, value: 0.5 }),
                    },
                },
            ],
        }];
        drawing_out.sheets = vec![Sheet {
            id: SheetId(0),
            name: None,
            source: Ref::default(),
            size: None,
            order: vec![SheetItem::Element(0)],
            elements: vec![Element {
                source: Ref::at_record(2),
                layer: LayerId(0),
                style: default_style(),
                shape: Shape::Line {
                    start: PaperPoint {
                        sheet: SheetId(0),
                        x: 0.0,
                        y: 0.0,
                    },
                    end: PaperPoint {
                        sheet: SheetId(0),
                        x: 10.0,
                        y: 0.0,
                    },
                },
            }],
            views: vec![],
        }];
        drawing_out.layers = vec![Layer {
            id: LayerId(0),
            name: "0".to_string(),
            state: None,
            style: None,
            follows_placement: false,
            source: Ref::default(),
            description: None,
        }];
        drawing_out
    };
    let (lowered, diags) = testkit::lower::<Lines, Drawing2D>(&mixed, 100);
    let lowered = lowered.unwrap();
    assert_eq!(lowered.bytes, b"ZUMEN-LINES 1\n0 0 1500 2000\n");
    assert_eq!(lowered.elements, 1);
    assert_eq!(lowered.report.total, 3);
    assert_eq!(
        lowered.report.details[0].fidelity,
        ConversionFidelity::Equivalent
    );
    assert_eq!(lowered.report.details[0].source.id(), Some("space/0/r0"));
    assert_eq!(
        lowered.report.details[1].fidelity,
        ConversionFidelity::Dropped
    );
    assert_eq!(lowered.report.details[1].source.id(), Some("space/0/r1"));
    assert_eq!(
        lowered.report.details[2].fidelity,
        ConversionFidelity::Dropped
    );
    assert_eq!(lowered.report.details[2].source.id(), Some("sheet/0/r2"));
    assert_eq!(
        diags.iter().map(|d| d.code()).collect::<Vec<_>>(),
        [
            base_codes::CONVERT_ELEMENT_UNSUPPORTED,
            base_codes::CONVERT_ELEMENT_UNSUPPORTED
        ]
    );
}

#[test]
fn the_codec_keeps_the_sdk_contracts() {
    // 読み取り契約
    testkit::stops_at_same_place::<Lines>(SAMPLE).unwrap();
    testkit::deterministic::<Lines>(SAMPLE).unwrap();
    testkit::records_in_order::<Lines>(SAMPLE).unwrap();
    for end in 0..SAMPLE.len() {
        testkit::survives::<Lines>(&SAMPLE[..end]).unwrap();
        testkit::survives_lift::<Lines, Drawing2D>(&SAMPLE[..end]).unwrap();
    }

    // L1 往復（空行・不正行を含む入力と整った入力）
    testkit::roundtrip::<Lines>(SAMPLE).unwrap();
    testkit::roundtrip::<Lines>(CLEAN).unwrap();

    // L2 往復（lift → lower → lift の等価とバイト一致）
    testkit::lower_roundtrip::<Lines, Drawing2D>(CLEAN, 100, same_drawing).unwrap();
    let (file, _) = testkit::read::<Lines>(SAMPLE);
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let sample_drawing = file
        .unwrap()
        .lift(&mut Cx::new(&mut budget, &mut diag, &cancel))
        .unwrap();
    testkit::lower_model_roundtrip::<Lines, Drawing2D>(&sample_drawing, 100, same_drawing).unwrap();

    // ID 契約（往復での安定保持と、編集後の ID 規則）
    testkit::ids_preserved_by_roundtrip::<Lines>(SAMPLE, drawing_ids_from_bytes).unwrap();

    let hash0 = sample_element_hash(0);
    let hash1 = sample_element_hash(1);

    let replace_and_add = Changes {
        edits: vec![
            Edit::Replace {
                target: Seen {
                    id: "space/0/r0".to_string(),
                    hash: hash0,
                },
                element: Box::new(model_line(0.0, 0.0, 2000.0, 0.0)),
            },
            Edit::Add {
                place: "space/0".to_string(),
                element: Box::new(model_line(0.0, 500.0, 500.0, 500.0)),
            },
        ],
        document: None,
    };
    let edited = testkit::ids_after_edit::<Lines, Changes>(
        SAMPLE,
        &replace_and_add,
        "space/0/r0\nspace/0/r1\nspace/0/r2\n",
        drawing_ids_from_bytes,
    )
    .unwrap();
    assert_eq!(edited.applied.len(), 2);
    assert_eq!(edited.applied[0].id.as_deref(), Some("space/0/r0"));
    assert_eq!(edited.applied[1].id.as_deref(), Some("space/0/r2"));

    let remove_first = Changes {
        edits: vec![Edit::Remove {
            target: Seen {
                id: "space/0/r0".to_string(),
                hash: hash0,
            },
        }],
        document: None,
    };
    let removed = testkit::ids_after_edit::<Lines, Changes>(
        SAMPLE,
        &remove_first,
        "space/0/r0\n",
        drawing_ids_from_bytes,
    )
    .unwrap();
    assert_eq!(removed.applied.len(), 1);
    assert_eq!(removed.applied[0].id, None);

    // 未編集レコードの原本保持と、失敗時の無変更
    let replace_only = Changes {
        edits: vec![Edit::Replace {
            target: Seen {
                id: "space/0/r0".to_string(),
                hash: hash0,
            },
            element: Box::new(model_line(0.0, 0.0, 2000.0, 0.0)),
        }],
        document: None,
    };
    testkit::edit_keeps_untouched_records::<Lines>(SAMPLE, |file, cx| {
        file.apply(&replace_only, cx).map(|_| ())
    })
    .unwrap();

    let stale_changes = Changes {
        edits: vec![Edit::Transform {
            target: Seen {
                id: "space/0/r0".to_string(),
                hash: hash1,
            },
            transform: Affine::translation(10.0, 20.0),
        }],
        document: None,
    };
    testkit::failed_edit_changes_nothing::<Lines>(SAMPLE, |file, cx| {
        file.apply(&stale_changes, cx).map(|_| ())
    })
    .unwrap();

    // 書き戻し予算・中断の原子性（apply・lower）
    testkit::apply_atomic::<Lines, Changes>(SAMPLE, &replace_and_add).unwrap();
    testkit::lower_atomic::<Lines, Drawing2D>(&sample_drawing, 100).unwrap();
    testkit::survives_lower::<Lines, Drawing2D>(SAMPLE, 100).unwrap();
}

#[test]
fn rust_and_process_cli_match_on_apply_and_convert() {
    zumen_abi1::install(PLUGINS);
    let mut rust_session = Session::new(b"").unwrap();
    let rust_outputs = run_workflow(&mut rust_session);

    let path = env!("CARGO_BIN_EXE_zumen-lines").replace('\\', "\\\\");
    let options = format!(r#"{{"v": 1, "engine": "process", "process_path": "{path}"}}"#);
    let mut process_session = Session::new(options.as_bytes()).unwrap();
    let process_outputs = run_workflow(&mut process_session);

    assert_eq!(rust_outputs.len(), process_outputs.len());
    for (rust_step, process_step) in rust_outputs.iter().zip(&process_outputs) {
        assert_eq!(
            rust_step, process_step,
            "Rust と process CLI で結果が食い違った: {}",
            rust_step.label
        );
    }

    // 事前キャンセルした CancelToken による中断原子性（Rust セッション）
    let cancelled = CancelToken::new();
    cancelled.cancel();
    let (status, before) = call(
        &mut rust_session,
        r#"{"v": 1, "op": "entities", "doc": "from_dxf.txt", "fields": ["hash", "geometry"]}"#,
    );
    assert_eq!(status, Status::Ok, "{before}");
    let hash0 = json_str(&parse_json(&before), "/result/items/0/hash").to_string();
    let (status, cancel_apply) = call_with_cancel(
        &mut rust_session,
        &format!(
            r#"{{"v": 1, "op": "apply", "doc": "from_dxf.txt", "edits": [{{"kind": "remove", "id": "space/0/r0", "hash": "{hash0}"}}]}}"#
        ),
        &cancelled,
    );
    assert_eq!(status, Status::Failed, "{cancel_apply}");
    assert!(
        cancel_apply.contains("call.request.cancelled"),
        "{cancel_apply}"
    );
    let (status, after) = call(
        &mut rust_session,
        r#"{"v": 1, "op": "entities", "doc": "from_dxf.txt", "fields": ["hash", "geometry"]}"#,
    );
    assert_eq!(status, Status::Ok);
    assert_eq!(after, before);

    let (status, cancel_conv) = call_with_cancel(
        &mut rust_session,
        r#"{"v": 1, "op": "convert", "doc": "source.dxf", "format": "zumen_lines", "to": "cancelled.txt"}"#,
        &cancelled,
    );
    assert_eq!(status, Status::Failed, "{cancel_conv}");
    assert!(
        cancel_conv.contains("call.request.cancelled"),
        "{cancel_conv}"
    );
    let (status, missing) = call(
        &mut rust_session,
        r#"{"v": 1, "op": "entities", "doc": "cancelled.txt"}"#,
    );
    assert_eq!(status, Status::Failed, "{missing}");
    assert!(missing.contains("call.document.missing"), "{missing}");
}

/// 読んだ図面を lift で図面モデルのバイナリにし、別のセッション（wasm では図面のモジュール）で開いても、同じ
/// 答えになる（決定 0247）。逆に、コアの図面から lift したバイナリを別セッションで開き、プラグイン形式へ
/// convert・convert_estimate した結果も直接変換と一致する（#946）
#[test]
fn the_lifted_drawing_answers_alike_in_another_session() {
    zumen_abi1::install(PLUGINS);
    let mut plugin = Session::new(b"").unwrap();
    plugin.push(b"a.txt", SAMPLE).unwrap();
    let (status, open) = call(&mut plugin, r#"{"v": 1, "op": "open", "input": "a.txt"}"#);
    assert_eq!(status, Status::Ok, "{open}");
    let (status, lift) = call(&mut plugin, r#"{"v": 1, "op": "lift", "doc": "a.txt"}"#);
    assert_eq!(status, Status::Ok, "{lift}");
    let bytes = plugin.take(0).unwrap();

    let mut drawing = Session::new(b"").unwrap();
    drawing.push(b"a.txt", &bytes).unwrap();
    let (status, reopened) = call(&mut drawing, r#"{"v": 1, "op": "open", "input": "a.txt"}"#);
    assert_eq!(status, Status::Ok, "{reopened}");
    assert!(reopened.contains(r#""format":"zumen_lines""#), "{reopened}");
    for request in [
        r#"{"v": 1, "op": "drawing", "doc": "a.txt"}"#,
        r#"{"v": 1, "op": "entities", "doc": "a.txt", "fields": ["id", "kind", "layer", "source", "bbox", "hash", "geometry"]}"#,
        r#"{"v": 1, "op": "scene", "doc": "a.txt", "from": "space/0"}"#,
    ] {
        assert_eq!(
            call(&mut drawing, request),
            call(&mut plugin, request),
            "{request}"
        );
        assert_eq!(drawing.take(0), plugin.take(0), "{request}");
    }

    // DXF → lift（ZMDR）→ 別セッションで convert_estimate・convert → 直接変換とバイト・診断一致
    let mut direct = Session::new(b"").unwrap();
    direct.push(b"source.dxf", DXF_SAMPLE).unwrap();
    let (status, _) = call(
        &mut direct,
        r#"{"v": 1, "op": "open", "input": "source.dxf"}"#,
    );
    assert_eq!(status, Status::Ok);
    let direct_est = call(
        &mut direct,
        r#"{"v": 1, "op": "convert_estimate", "doc": "source.dxf", "format": "zumen_lines", "to": "out.txt", "limit": 100}"#,
    );
    let direct_conv = call(
        &mut direct,
        r#"{"v": 1, "op": "convert", "doc": "source.dxf", "format": "zumen_lines", "to": "out.txt"}"#,
    );
    let direct_blob = direct.take(0).unwrap();

    let (status, _) = call(
        &mut direct,
        r#"{"v": 1, "op": "lift", "doc": "source.dxf"}"#,
    );
    assert_eq!(status, Status::Ok);
    let zmdr = direct.take(0).unwrap();

    let mut via_zmdr = Session::new(b"").unwrap();
    via_zmdr.push(b"source.dxf", &zmdr).unwrap();
    let (status, _) = call(
        &mut via_zmdr,
        r#"{"v": 1, "op": "open", "input": "source.dxf"}"#,
    );
    assert_eq!(status, Status::Ok);
    let zmdr_est = call(
        &mut via_zmdr,
        r#"{"v": 1, "op": "convert_estimate", "doc": "source.dxf", "format": "zumen_lines", "to": "out.txt", "limit": 100}"#,
    );
    let zmdr_conv = call(
        &mut via_zmdr,
        r#"{"v": 1, "op": "convert", "doc": "source.dxf", "format": "zumen_lines", "to": "out.txt"}"#,
    );
    let zmdr_blob = via_zmdr.take(0).unwrap();

    assert_eq!(zmdr_est, direct_est);
    assert_eq!(zmdr_conv, direct_conv);
    assert_eq!(zmdr_blob, direct_blob);
}
