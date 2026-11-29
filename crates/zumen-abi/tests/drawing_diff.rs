//! `drawing_diff` op の ABI 統合テスト（DXF・DWG・JWW・SXF 同形式・異形式、ページング、診断、予算・中断の原子性、#944）。
#![cfg(feature = "drawing")]
#![allow(clippy::unwrap_used, clippy::panic)]

use std::borrow::Cow;
use std::path::Path;

use zumen_abi1::{Session, Status};
use zumen_base::{Budget, CancelToken, Cx, Diagnostics};
use zumen_drawing::{
    Axes, Color, ColorCode, ColorSystem, Drawing2D, Element, Inherit, Layer, LayerId, Length,
    LineWeight, ModelPoint, ModelSpace, PaperLength, Resource, Shape, SpaceId, Style, Underlay,
    UnderlayFrame, UnderlayKind, Unit, binary,
};
use zumen_json::Value;

fn call(session: &mut Session, request: &str) -> (Status, Value) {
    let reply = session.call(request.as_bytes(), &CancelToken::new());
    (reply.status, zumen_json::parse(&reply.response).unwrap())
}

fn str_at<'a>(value: &'a Value, pointer: &str) -> &'a str {
    match value.pointer(pointer) {
        Some(Value::String(text)) => text.as_str(),
        other => panic!("{pointer}: expected string, got {other:?} in {value:?}"),
    }
}

fn u64_at(value: &Value, pointer: &str) -> u64 {
    let v = value
        .pointer(pointer)
        .unwrap_or_else(|| panic!("{pointer}: missing in {value:?}"));
    zumen_json::uint(v, 0, u64::MAX).unwrap()
}

fn f64_at(value: &Value, pointer: &str) -> f64 {
    let v = value
        .pointer(pointer)
        .unwrap_or_else(|| panic!("{pointer}: missing in {value:?}"));
    zumen_json::number(v).unwrap()
}

fn array_at<'a>(value: &'a Value, pointer: &str) -> &'a [Value] {
    match value.pointer(pointer) {
        Some(Value::Array(items)) => items,
        other => panic!("{pointer}: expected array, got {other:?} in {value:?}"),
    }
}

fn change_list(item: &Value) -> Vec<&str> {
    array_at(item, "/changes")
        .iter()
        .map(|v| match v {
            Value::String(s) => s.as_str(),
            other => panic!("expected string change, got {other:?}"),
        })
        .collect()
}

fn dxf_doc(insunits: u32, entities: &str) -> String {
    format!(
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n{insunits}\n9\n$HANDSEED\n5\n200\n0\nENDSEC\n\
         0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLAYER\n70\n3\n\
         0\nLAYER\n5\n10\n2\n0\n70\n0\n62\n7\n6\nContinuous\n\
         0\nLAYER\n5\n11\n2\nWALL\n70\n0\n62\n1\n6\nContinuous\n\
         0\nLAYER\n5\n12\n2\nNOTE\n70\n0\n62\n3\n6\nContinuous\n\
         0\nENDTAB\n0\nENDSEC\n\
         0\nSECTION\n2\nENTITIES\n{entities}0\nENDSEC\n0\nEOF\n"
    )
}

fn dxf_line(
    handle: Option<&str>,
    layer: &str,
    color: u32,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> String {
    let h = handle.map_or_else(String::new, |h| format!("5\n{h}\n"));
    format!(
        "0\nLINE\n{h}8\n{layer}\n62\n{color}\n10\n{x1}\n20\n{y1}\n30\n0.0\n11\n{x2}\n21\n{y2}\n31\n0.0\n"
    )
}

fn dxf_text(
    handle: Option<&str>,
    layer: &str,
    color: u32,
    x: f64,
    y: f64,
    height: f64,
    text: &str,
) -> String {
    let h = handle.map_or_else(String::new, |h| format!("5\n{h}\n"));
    format!(
        "0\nTEXT\n{h}8\n{layer}\n62\n{color}\n10\n{x}\n20\n{y}\n30\n0.0\n40\n{height}\n1\n{text}\n"
    )
}

#[test]
fn dxf_same_format_diff_classifies_id_matches_and_verifies_entities_hashes() {
    let before = dxf_doc(
        4,
        &[
            dxf_line(Some("30"), "0", 7, 0.0, 0.0, 100.0, 0.0), // unchanged
            dxf_line(Some("31"), "0", 7, 0.0, 20.0, 100.0, 20.0), // removed
            dxf_line(Some("32"), "0", 7, 0.0, 40.0, 100.0, 40.0), // moved
            dxf_text(Some("33"), "NOTE", 3, 10.0, 60.0, 3.0, "OLD"), // text changed
            dxf_line(Some("34"), "0", 7, 0.0, 80.0, 100.0, 80.0), // color + layer changed
        ]
        .concat(),
    );
    let after = dxf_doc(
        4,
        &[
            dxf_line(Some("30"), "0", 7, 0.0, 0.0, 100.0, 0.0),
            dxf_line(Some("32"), "0", 7, 50.0, 40.0, 150.0, 40.0),
            dxf_text(Some("33"), "NOTE", 3, 10.0, 60.0, 3.0, "NEW"),
            dxf_line(Some("34"), "WALL", 1, 0.0, 80.0, 100.0, 80.0),
            dxf_line(Some("35"), "WALL", 2, 0.0, 120.0, 80.0, 120.0), // added
        ]
        .concat(),
    );

    let mut session = Session::new(b"").unwrap();
    session.push(b"before.dxf", before.as_bytes()).unwrap();
    session.push(b"after.dxf", after.as_bytes()).unwrap();
    assert_eq!(
        call(&mut session, r#"{"v":1,"op":"open","input":"before.dxf"}"#).0,
        Status::Ok
    );
    assert_eq!(
        call(&mut session, r#"{"v":1,"op":"open","input":"after.dxf"}"#).0,
        Status::Ok
    );

    // entities のハッシュ・出所と一致することを検証する
    let (_, ents_before) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"before.dxf","fields":["id","kind","layer","hash","source","bbox"]}"#,
    );
    let (_, ents_after) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"after.dxf","fields":["id","kind","layer","hash","source","bbox"]}"#,
    );

    let (status, resp) = call(
        &mut session,
        r#"{"v":1,"op":"drawing_diff","before":"before.dxf","after":"after.dxf","include_unchanged":true}"#,
    );
    assert_eq!(status, Status::Ok, "{resp:?}");
    assert!(array_at(&resp, "/diagnostics").is_empty());
    assert_eq!(u64_at(&resp, "/result/summary/before_elements"), 5);
    assert_eq!(u64_at(&resp, "/result/summary/after_elements"), 5);
    assert_eq!(u64_at(&resp, "/result/summary/unchanged"), 1);
    assert_eq!(u64_at(&resp, "/result/summary/removed"), 1);
    assert_eq!(u64_at(&resp, "/result/summary/added"), 1);
    assert_eq!(u64_at(&resp, "/result/summary/modified"), 3);
    assert_eq!(u64_at(&resp, "/result/summary/geometry_changed"), 1);
    assert_eq!(u64_at(&resp, "/result/summary/text_changed"), 1);
    assert_eq!(u64_at(&resp, "/result/summary/style_changed"), 1);
    assert_eq!(u64_at(&resp, "/result/summary/matched_by_id"), 4);
    assert_eq!(u64_at(&resp, "/result/summary/matched_inferred"), 0);

    let items = array_at(&resp, "/result/items");
    assert_eq!(items.len(), 6);
    assert_eq!(str_at(&items[0], "/status"), "unchanged");
    assert_eq!(str_at(&items[0], "/match_kind"), "id");
    assert_eq!(
        str_at(&items[0], "/before/hash"),
        str_at(&ents_before, "/result/items/0/hash")
    );
    assert_eq!(
        str_at(&items[0], "/before/source/handle"),
        str_at(&ents_before, "/result/items/0/source/handle")
    );
    assert_eq!(str_at(&items[1], "/status"), "removed");
    assert_eq!(str_at(&items[1], "/before/id"), "space/0/h31");
    assert_eq!(change_list(&items[2]), vec!["geometry_changed"]);
    assert_eq!(f64_at(&items[2], "/displacement"), 50.0);
    assert_eq!(change_list(&items[3]), vec!["text_changed"]);
    assert_eq!(change_list(&items[4]), vec!["style_changed"]);
    assert_eq!(str_at(&items[5], "/status"), "added");
    assert_eq!(str_at(&items[5], "/after/id"), "space/0/h35");
    assert_eq!(
        str_at(&items[5], "/after/hash"),
        str_at(&ents_after, "/result/items/4/hash")
    );

    // ページング（cursor / limit）で全件一致することを確認
    let mut collected = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let req = match &cursor {
            None => r#"{"v":1,"op":"drawing_diff","before":"before.dxf","after":"after.dxf","include_unchanged":true,"limit":2}"#.to_owned(),
            Some(c) => format!(
                r#"{{"v":1,"op":"drawing_diff","before":"before.dxf","after":"after.dxf","include_unchanged":true,"cursor":"{c}","limit":2}}"#
            ),
        };
        let (st, page) = call(&mut session, &req);
        assert_eq!(st, Status::Ok, "{page:?}");
        assert_eq!(u64_at(&page, "/result/total"), 6);
        collected.extend(array_at(&page, "/result/items").iter().cloned());
        match page.pointer("/result/next_cursor") {
            Some(Value::String(next)) => cursor = Some(next.clone()),
            None => break,
            other => panic!("unexpected next_cursor: {other:?}"),
        }
    }
    assert_eq!(collected, items);
}

#[test]
fn dwg_same_format_diff_detects_add_remove_move_text_and_style_changes() {
    let dwg_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/dwg/zumen-layout-r2018.dwg");
    let dwg_bytes = std::fs::read(&dwg_path).unwrap();

    let mut session = Session::new(b"").unwrap();
    session.push(b"base.dwg", &dwg_bytes).unwrap();
    assert_eq!(
        call(
            &mut session,
            r#"{"v":1,"op":"open","input":"base.dwg","doc":"before.dwg"}"#
        )
        .0,
        Status::Ok
    );
    assert_eq!(
        call(
            &mut session,
            r#"{"v":1,"op":"open","input":"base.dwg","doc":"after.dwg"}"#
        )
        .0,
        Status::Ok
    );

    // before.dwg に基準要素（線分 3 本・文字 1 個）を追加して編集前ベースを作る
    let add_base = r#"{"v":1,"op":"apply","doc":"before.dwg","edits":[
        {"kind":"add","place":"space/0","layer":"0","color":{"aci":7},"geometry":{"shape":"line","start":[0,0],"end":[100,0]}},
        {"kind":"add","place":"space/0","layer":"0","color":{"aci":7},"geometry":{"shape":"line","start":[0,20],"end":[100,20]}},
        {"kind":"add","place":"space/0","layer":"0","color":{"aci":7},"geometry":{"shape":"line","start":[0,40],"end":[100,40]}},
        {"kind":"add","place":"space/0","layer":"0","color":{"aci":7},"geometry":{"shape":"text","content":"REV1","position":[10,60],"height":5,"rotation":0}}
    ]}"#;
    let (st, applied_before) = call(&mut session, add_base);
    assert_eq!(st, Status::Ok, "{applied_before:?}");
    let v1_bytes = session.take(0).unwrap();

    // v1_bytes を after.dwg として開き直し、削除・移動・色変更・文字変更・追加を当てる
    assert_eq!(
        call(&mut session, r#"{"v":1,"op":"close","docs":["after.dwg"]}"#).0,
        Status::Ok
    );
    session.push(b"v1.dwg", &v1_bytes).unwrap();
    assert_eq!(
        call(
            &mut session,
            r#"{"v":1,"op":"open","input":"v1.dwg","doc":"after.dwg"}"#
        )
        .0,
        Status::Ok
    );

    let id_remove = str_at(&applied_before, "/result/applied/0/id");
    let hash_remove = str_at(&applied_before, "/result/applied/0/hash");
    let id_move = str_at(&applied_before, "/result/applied/1/id");
    let hash_move = str_at(&applied_before, "/result/applied/1/hash");
    let id_restyle = str_at(&applied_before, "/result/applied/2/id");
    let hash_restyle = str_at(&applied_before, "/result/applied/2/hash");
    let id_text = str_at(&applied_before, "/result/applied/3/id");
    let hash_text = str_at(&applied_before, "/result/applied/3/hash");

    let edit_after = format!(
        r#"{{"v":1,"op":"apply","doc":"after.dwg","edits":[
            {{"kind":"remove","id":"{id_remove}","hash":"{hash_remove}"}},
            {{"kind":"transform","id":"{id_move}","hash":"{hash_move}","matrix":[1,0,15,0,1,0]}},
            {{"kind":"restyle","id":"{id_restyle}","hash":"{hash_restyle}","color":{{"aci":1}}}},
            {{"kind":"replace","id":"{id_text}","hash":"{hash_text}","geometry":{{"shape":"text","content":"REV2","position":[10,60],"height":5,"rotation":0}}}},
            {{"kind":"add","place":"space/0","layer":"0","color":{{"aci":3}},"geometry":{{"shape":"line","start":[0,100],"end":[50,100]}}}}
        ]}}"#
    );
    let (st, applied_after) = call(&mut session, &edit_after);
    assert_eq!(st, Status::Ok, "{applied_after:?}");

    let (st, diff_resp) = call(
        &mut session,
        r#"{"v":1,"op":"drawing_diff","before":"before.dwg","after":"after.dwg","before_place":"space/0","after_place":"space/0"}"#,
    );
    assert_eq!(st, Status::Ok, "{diff_resp:?}");
    assert_eq!(u64_at(&diff_resp, "/result/summary/removed"), 1);
    assert_eq!(u64_at(&diff_resp, "/result/summary/added"), 1);
    assert_eq!(u64_at(&diff_resp, "/result/summary/geometry_changed"), 1);
    assert_eq!(u64_at(&diff_resp, "/result/summary/text_changed"), 1);
    assert_eq!(u64_at(&diff_resp, "/result/summary/style_changed"), 1);
    assert_eq!(u64_at(&diff_resp, "/result/summary/matched_inferred"), 0);
}

#[test]
fn jww_same_format_and_cross_format_dxf_vs_jww_infer_matches_accurately() {
    let mut session = Session::new(b"").unwrap();
    // 基準 DXF（mm）を作成
    assert_eq!(
        call(
            &mut session,
            r#"{"v":1,"op":"create","format":"dxf","to":"base.dxf","unit":"millimeter"}"#
        )
        .0,
        Status::Ok
    );
    let (st, applied_dxf) = call(
        &mut session,
        r#"{"v":1,"op":"apply","doc":"base.dxf","edits":[
            {"kind":"add","place":"space/0","layer":"0","color":{"aci":1},"geometry":{"shape":"line","start":[0,0],"end":[100,0]}},
            {"kind":"add","place":"space/0","layer":"0","color":{"aci":1},"geometry":{"shape":"line","start":[0,30],"end":[100,30]}},
            {"kind":"add","place":"space/0","layer":"0","color":{"aci":1},"geometry":{"shape":"line","start":[0,60],"end":[100,60]}},
            {"kind":"add","place":"space/0","layer":"0","color":{"aci":1},"geometry":{"shape":"text","content":"JWW-A","position":[10,90],"height":5,"rotation":0}}
        ]}"#,
    );
    assert_eq!(st, Status::Ok, "{applied_dxf:?}");

    // JWW へ変換して before.jww / after.jww を作る
    assert_eq!(
        call(
            &mut session,
            r#"{"v":1,"op":"convert","doc":"base.dxf","format":"jww","to":"before.jww"}"#
        )
        .0,
        Status::Ok
    );
    let jww_bytes = session.take(0).unwrap();
    session.push(b"after_in.jww", &jww_bytes).unwrap();
    assert_eq!(
        call(
            &mut session,
            r#"{"v":1,"op":"open","input":"after_in.jww","doc":"after.jww"}"#
        )
        .0,
        Status::Ok
    );

    let (_, ents) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"after.jww","fields":["id","kind","layer","hash","geometry"]}"#,
    );
    let list = array_at(&ents, "/result/items");
    assert_eq!(list.len(), 4);
    let layer0 = str_at(&list[0], "/layer");
    let id0 = str_at(&list[0], "/id");
    let h0 = str_at(&list[0], "/hash");
    let id1 = str_at(&list[1], "/id");
    let h1 = str_at(&list[1], "/hash");
    let id2 = str_at(&list[2], "/id");
    let h2 = str_at(&list[2], "/hash");
    let id3 = str_at(&list[3], "/id");
    let h3 = str_at(&list[3], "/hash");

    // 1 本目を削除（レコード番号がずれる）、2 本目を 5mm 移動、3 本目を色変更、文字を書き換え、新線分を追加
    let edits = format!(
        r#"{{"v":1,"op":"apply","doc":"after.jww","edits":[
            {{"kind":"remove","id":"{id0}","hash":"{h0}"}},
            {{"kind":"transform","id":"{id1}","hash":"{h1}","matrix":[1,0,0,0,1,5]}},
            {{"kind":"restyle","id":"{id2}","hash":"{h2}","color":{{"jww":3}}}},
            {{"kind":"replace","id":"{id3}","hash":"{h3}","geometry":{{"shape":"text","content":"JWW-B","position":[10,90],"height":5,"rotation":0}}}},
            {{"kind":"add","place":"space/0","layer":"{layer0}","color":{{"jww":2}},"line_type":{{"id":"line-type/1"}},"geometry":{{"shape":"line","start":[0,200],"end":[80,200]}}}}
        ]}}"#
    );
    let (st, applied) = call(&mut session, &edits);
    assert_eq!(st, Status::Ok, "{applied:?}");

    // 同形式 JWW vs JWW（キーがないためすべて inferred で分類）
    let (st, jww_diff) = call(
        &mut session,
        r#"{"v":1,"op":"drawing_diff","before":"before.jww","after":"after.jww","match_tolerance":10.0}"#,
    );
    assert_eq!(st, Status::Ok, "{jww_diff:?}");
    assert!(
        array_at(&jww_diff, "/diagnostics").is_empty(),
        "{jww_diff:?}"
    );
    assert_eq!(u64_at(&jww_diff, "/result/summary/matched_by_id"), 0);
    assert_eq!(u64_at(&jww_diff, "/result/summary/matched_inferred"), 3);
    assert_eq!(u64_at(&jww_diff, "/result/summary/removed"), 1);
    assert_eq!(u64_at(&jww_diff, "/result/summary/added"), 1);
    assert_eq!(u64_at(&jww_diff, "/result/summary/geometry_changed"), 1);
    assert_eq!(u64_at(&jww_diff, "/result/summary/text_changed"), 1);
    assert_eq!(u64_at(&jww_diff, "/result/summary/style_changed"), 1);

    // 異形式 DXF（ハンドルあり） vs JWW（キーなし）
    let (st, cross) = call(
        &mut session,
        r#"{"v":1,"op":"drawing_diff","before":"base.dxf","after":"after.jww","before_place":"space/0","after_place":"space/0","match_tolerance":10.0}"#,
    );
    assert_eq!(st, Status::Ok, "{cross:?}");
    assert_eq!(u64_at(&cross, "/result/summary/matched_by_id"), 0);
    assert_eq!(u64_at(&cross, "/result/summary/matched_inferred"), 3);
    assert_eq!(u64_at(&cross, "/result/summary/removed"), 1);
    assert_eq!(u64_at(&cross, "/result/summary/added"), 1);
    assert_eq!(u64_at(&cross, "/result/summary/text_changed"), 1);
    assert!(u64_at(&cross, "/result/summary/geometry_changed") >= 1);
}

#[test]
fn sxf_same_format_and_cross_format_dxf_vs_sxf_diff_accurately() {
    let sfc_before = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('SCADEC level2 feature_mode'),'2;1');\nFILE_SCHEMA(('ASSOCIATIVE_DRAUGHTING'));\nENDSEC;\nDATA;\n\
        /*SXF3\n#10 = layer_feature(\\'L1\\','1')\nSXF3*/\n\
        /*SXF3\n#11 = layer_feature(\\'L2\\','1')\nSXF3*/\n\
        /*SXF3\n#20 = line_feature('1','1','1','1','0.0','0.0','100.0','0.0')\nSXF3*/\n\
        /*SXF3\n#21 = line_feature('1','1','1','1','0.0','20.0','100.0','20.0')\nSXF3*/\n\
        /*SXF3\n#22 = line_feature('1','1','1','1','0.0','40.0','100.0','40.0')\nSXF3*/\n\
        /*SXF3\n#23 = line_feature('1','1','1','1','0.0','60.0','100.0','60.0')\nSXF3*/\n\
        /*SXF3\n#24 = text_string_feature('1','1','1',\\'OLD\\','10.0','80.0','5.0','20.0','0.0','0.0','0.0','1','1')\nSXF3*/\n\
        /*SXF3\n#30 = drawing_sheet_feature(\\'S\\','3','1','0','0')\nSXF3*/\n\
        ENDSEC;\nEND-ISO-10303-21;\n";

    let sfc_after = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('SCADEC level2 feature_mode'),'2;1');\nFILE_SCHEMA(('ASSOCIATIVE_DRAUGHTING'));\nENDSEC;\nDATA;\n\
        /*SXF3\n#10 = layer_feature(\\'L1\\','1')\nSXF3*/\n\
        /*SXF3\n#11 = layer_feature(\\'L2\\','1')\nSXF3*/\n\
        /*SXF3\n#20 = line_feature('1','1','1','1','0.0','0.0','100.0','0.0')\nSXF3*/\n\
        /*SXF3\n#22 = line_feature('1','1','1','1','10.0','40.0','110.0','40.0')\nSXF3*/\n\
        /*SXF3\n#23 = line_feature('2','2','1','1','0.0','60.0','100.0','60.0')\nSXF3*/\n\
        /*SXF3\n#24 = text_string_feature('1','1','1',\\'NEW\\','10.0','80.0','5.0','20.0','0.0','0.0','0.0','1','1')\nSXF3*/\n\
        /*SXF3\n#25 = line_feature('2','3','1','1','0.0','120.0','80.0','120.0')\nSXF3*/\n\
        /*SXF3\n#30 = drawing_sheet_feature(\\'S\\','3','1','0','0')\nSXF3*/\n\
        ENDSEC;\nEND-ISO-10303-21;\n";

    let mut session = Session::new(b"").unwrap();
    session.push(b"before.sfc", sfc_before.as_bytes()).unwrap();
    session.push(b"after.sfc", sfc_after.as_bytes()).unwrap();
    assert_eq!(
        call(&mut session, r#"{"v":1,"op":"open","input":"before.sfc"}"#).0,
        Status::Ok
    );
    assert_eq!(
        call(&mut session, r#"{"v":1,"op":"open","input":"after.sfc"}"#).0,
        Status::Ok
    );

    // 同形式 SXF vs SXF（安定インスタンス番号による id 一致）
    let (st, sxf_diff) = call(
        &mut session,
        r#"{"v":1,"op":"drawing_diff","before":"before.sfc","after":"after.sfc","include_unchanged":true}"#,
    );
    assert_eq!(st, Status::Ok, "{sxf_diff:?}");
    assert_eq!(u64_at(&sxf_diff, "/result/summary/matched_by_id"), 4);
    assert_eq!(u64_at(&sxf_diff, "/result/summary/matched_inferred"), 0);
    assert_eq!(u64_at(&sxf_diff, "/result/summary/unchanged"), 1);
    assert_eq!(u64_at(&sxf_diff, "/result/summary/removed"), 1);
    assert_eq!(u64_at(&sxf_diff, "/result/summary/added"), 1);
    assert_eq!(u64_at(&sxf_diff, "/result/summary/geometry_changed"), 1);
    assert_eq!(u64_at(&sxf_diff, "/result/summary/text_changed"), 1);
    assert_eq!(u64_at(&sxf_diff, "/result/summary/style_changed"), 1);

    // 異形式 DXF（space/0, mm）vs SXF（sheet/0, mm）
    let dxf = dxf_doc(
        4,
        &[
            dxf_line(Some("40"), "L1", 7, 0.0, 0.0, 100.0, 0.0),
            dxf_line(Some("41"), "L1", 7, 0.0, 40.0, 100.0, 40.0),
            dxf_text(Some("42"), "L1", 7, 10.0, 80.0, 5.0, "OLD"),
        ]
        .concat(),
    );
    session.push(b"plan.dxf", dxf.as_bytes()).unwrap();
    assert_eq!(
        call(&mut session, r#"{"v":1,"op":"open","input":"plan.dxf"}"#).0,
        Status::Ok
    );

    let (st, cross) = call(
        &mut session,
        r#"{"v":1,"op":"drawing_diff","before":"plan.dxf","after":"after.sfc","before_place":"space/0","after_place":"sheet/0","match_tolerance":15.0}"#,
    );
    assert_eq!(st, Status::Ok, "{cross:?}");
    assert_eq!(str_at(&cross, "/result/places/0/before_place"), "space/0");
    assert_eq!(str_at(&cross, "/result/places/0/after_place"), "sheet/0");
    assert_eq!(str_at(&cross, "/result/places/0/unit"), "millimeter");
    assert_eq!(u64_at(&cross, "/result/summary/matched_by_id"), 0);
    assert_eq!(u64_at(&cross, "/result/summary/matched_inferred"), 3);
    assert_eq!(u64_at(&cross, "/result/summary/added"), 2);
    assert_eq!(u64_at(&cross, "/result/summary/text_changed"), 1);
}

#[test]
fn diagnostics_for_unit_mismatch_ambiguous_tolerance_and_unsupported_elements() {
    let mut session = Session::new(b"").unwrap();
    let mm = dxf_doc(4, &dxf_line(None, "0", 7, 0.0, 0.0, 100.0, 0.0));
    let meter = dxf_doc(6, &dxf_line(None, "0", 7, 0.0, 0.0, 100.0, 0.0));
    let ambig = dxf_doc(
        4,
        &[
            dxf_line(None, "0", 7, 0.0, 2.0, 100.0, 2.0),
            dxf_line(None, "0", 7, 0.0, -2.0, 100.0, -2.0),
        ]
        .concat(),
    );
    let far = dxf_doc(4, &dxf_line(None, "0", 7, 0.0, 30.0, 100.0, 30.0));

    for (name, text) in [
        ("mm.dxf", mm),
        ("m.dxf", meter),
        ("ambig.dxf", ambig),
        ("far.dxf", far),
    ] {
        session.push(name.as_bytes(), text.as_bytes()).unwrap();
        assert_eq!(
            call(
                &mut session,
                &format!(r#"{{"v":1,"op":"open","input":"{name}"}}"#)
            )
            .0,
            Status::Ok
        );
    }

    // 単位違い -> エラー診断（部分結果なし）
    let (st, resp) = call(
        &mut session,
        r#"{"v":1,"op":"drawing_diff","before":"mm.dxf","after":"m.dxf"}"#,
    );
    assert_eq!(st, Status::Failed);
    assert!(resp.pointer("/result").is_none());
    assert_eq!(
        str_at(&resp, "/diagnostics/0/code"),
        "drawing.diff-unit.mixed"
    );

    // 曖昧な複数候補 -> 警告診断
    let (st, resp) = call(
        &mut session,
        r#"{"v":1,"op":"drawing_diff","before":"mm.dxf","after":"ambig.dxf","match_tolerance":5.0}"#,
    );
    assert_eq!(st, Status::Ok);
    assert_eq!(
        str_at(&resp, "/diagnostics/0/code"),
        "drawing.diff-match.failed"
    );
    assert_eq!(str_at(&resp, "/diagnostics/0/params/reason"), "ambiguous");
    assert_eq!(u64_at(&resp, "/result/summary/matched_inferred"), 0);

    // 許容差超過 -> 警告診断
    let (st, resp) = call(
        &mut session,
        r#"{"v":1,"op":"drawing_diff","before":"mm.dxf","after":"far.dxf","match_tolerance":10.0}"#,
    );
    assert_eq!(st, Status::Ok);
    assert_eq!(
        str_at(&resp, "/diagnostics/0/code"),
        "drawing.diff-match.failed"
    );
    assert_eq!(
        str_at(&resp, "/diagnostics/0/params/reason"),
        "tolerance_exceeded"
    );

    // 未対応要素（外部アンダーレイ・用紙半径円）を含む ZMDR 図面
    let unsupported_drawing = {
        let mut drawing_out = Drawing2D::new();
        drawing_out.spaces = vec![ModelSpace {
            id: SpaceId(0),
            unit: Unit::Millimeter,
            axes: Axes::EastNorth,
            elements: vec![
                Element {
                    source: zumen_base::Ref::at_record(1),
                    layer: LayerId(0),
                    style: Style {
                        color: Inherit::Own(Color {
                            code: Some(ColorCode {
                                system: ColorSystem::Aci,
                                value: 7,
                            }),
                            rgb: None,
                        }),
                        line_type: Inherit::Layer,
                        line_type_scale: 1.0,
                        line_weight: Some(Inherit::Own(LineWeight::Default)),
                        transparency: Inherit::Layer,
                    },
                    shape: Shape::Underlay(Underlay {
                        kind: UnderlayKind::Pdf,
                        resource: Resource {
                            path: "sheet.pdf".to_owned(),
                            definition: zumen_base::Ref::default(),
                        },
                        page: Some("1".to_owned()),
                        frame: UnderlayFrame::Corners {
                            origin: ModelPoint {
                                space: SpaceId(0),
                                x: 0.0,
                                y: 0.0,
                            },
                            right: ModelPoint {
                                space: SpaceId(0),
                                x: 100.0,
                                y: 0.0,
                            },
                            top: ModelPoint {
                                space: SpaceId(0),
                                x: 0.0,
                                y: 100.0,
                            },
                        },
                        clip: None,
                        visible: true,
                    }),
                },
                Element {
                    source: zumen_base::Ref::at_record(2),
                    layer: LayerId(0),
                    style: Style::BLOCK,
                    shape: Shape::Circle {
                        center: ModelPoint {
                            space: SpaceId(0),
                            x: 0.0,
                            y: 0.0,
                        },
                        radius: Length::Paper(PaperLength(5.0)),
                    },
                },
            ],
            order: Vec::new(),
        }];
        drawing_out.layers = vec![Layer {
            id: LayerId(0),
            name: "0".to_owned(),
            state: None,
            style: None,
            follows_placement: false,
            description: None,
            source: zumen_base::Ref::default(),
        }];
        drawing_out
    };
    let mut b = Budget::default();
    let mut d = Diagnostics::new();
    let c = CancelToken::new();
    let zmdr = binary::write(
        &binary::Source {
            format: "dxf".to_owned(),
            family: "acad".to_owned(),
            hash: zumen_drawing::Hash::document(b"unsupported"),
        },
        &unsupported_drawing,
        &mut Cx::new(&mut b, &mut d, &c),
    )
    .unwrap();
    session.push(b"unsup.zmdr", &zmdr).unwrap();
    assert_eq!(
        call(&mut session, r#"{"v":1,"op":"open","input":"unsup.zmdr"}"#).0,
        Status::Ok
    );
    let (st, resp) = call(
        &mut session,
        r#"{"v":1,"op":"drawing_diff","before":"unsup.zmdr","after":"mm.dxf"}"#,
    );
    assert_eq!(st, Status::Ok, "{resp:?}");
    let diags = array_at(&resp, "/diagnostics");
    assert!(
        diags
            .iter()
            .any(|diag| str_at(diag, "/code") == "drawing.diff-element.unsupported"),
        "{diags:?}"
    );
}

#[test]
fn budget_stops_and_cancellation_are_atomic_and_leave_documents_reusable() {
    let mut lines_a = String::new();
    let mut lines_b = String::new();
    for i in 0..16 {
        let h = format!("{:X}", 0x40 + i);
        lines_a.push_str(&dxf_line(
            Some(&h),
            "0",
            7,
            0.0,
            i as f64 * 10.0,
            50.0,
            i as f64 * 10.0,
        ));
        lines_b.push_str(&dxf_line(
            Some(&h),
            "0",
            7,
            1.0,
            i as f64 * 10.0,
            51.0,
            i as f64 * 10.0,
        ));
    }
    let before = dxf_doc(4, &lines_a);
    let after = dxf_doc(4, &lines_b);

    let mut session = Session::new(b"").unwrap();
    session.push(b"a.dxf", before.as_bytes()).unwrap();
    session.push(b"b.dxf", after.as_bytes()).unwrap();
    assert_eq!(
        call(&mut session, r#"{"v":1,"op":"open","input":"a.dxf"}"#).0,
        Status::Ok
    );
    assert_eq!(
        call(&mut session, r#"{"v":1,"op":"open","input":"b.dxf"}"#).0,
        Status::Ok
    );

    // 先に完全な基準結果を取得する
    let (st_ok, baseline) = call(
        &mut session,
        r#"{"v":1,"op":"drawing_diff","before":"a.dxf","after":"b.dxf"}"#,
    );
    assert_eq!(st_ok, Status::Ok);
    assert_eq!(u64_at(&baseline, "/result/summary/modified"), 16);

    // work / decoded_bytes / elements の各予算で確実に止まり、部分結果を返さない
    for (budget_json, expected_code) in [
        (r#"{"work":5}"#, "budget.work.exceeded"),
        (r#"{"decoded_bytes":512}"#, "budget.decoded-bytes.exceeded"),
        (r#"{"elements":8}"#, "budget.elements.exceeded"),
    ] {
        let req = format!(
            r#"{{"v":1,"op":"drawing_diff","before":"a.dxf","after":"b.dxf","budget":{budget_json}}}"#
        );
        let (st, resp) = call(&mut session, &req);
        assert_eq!(st, Status::Failed, "{budget_json}: {resp:?}");
        assert!(resp.pointer("/result").is_none());
        assert!(array_at(&resp, "/blobs").is_empty());
        assert_eq!(str_at(&resp, "/diagnostics/0/code"), expected_code);
    }

    // 中断（zm_cancel 相当）で即座に失敗し、部分結果を残さない
    let cancel = CancelToken::new();
    cancel.cancel();
    let reply = session.call(
        br#"{"v":1,"op":"drawing_diff","before":"a.dxf","after":"b.dxf"}"#,
        &cancel,
    );
    assert_eq!(reply.status, Status::Failed);
    let parsed = zumen_json::parse(&reply.response).unwrap();
    assert!(parsed.pointer("/result").is_none());
    assert_eq!(
        str_at(&parsed, "/diagnostics/0/code"),
        "call.request.cancelled"
    );

    // 失敗後も同じ文書で完全に同じ結果が返る
    let (st_after, reused) = call(
        &mut session,
        r#"{"v":1,"op":"drawing_diff","before":"a.dxf","after":"b.dxf"}"#,
    );
    assert_eq!(st_after, Status::Ok);
    assert_eq!(reused, baseline);
    let _ = Cow::Borrowed("ok");
}
