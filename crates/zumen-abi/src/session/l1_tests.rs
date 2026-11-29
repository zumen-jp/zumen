//! L1 共通 API（`l1_records`・`l1_record`・`l1_apply`）の単体・統合テスト（#942）。
//!
//! 5 形式（DXF ASCII/バイナリ・DWG・JWW・SXF SFC/P21/SFZ・IFC SPF/ifcZIP）について、
//! 一覧取得・ページング・絞り込み・文字コード変換なしの生バイト取得・未知レコードを含むバイト保持・
//! L2 および常駐文書エンジンとの再同期・異常系（古いハッシュ・範囲外・予算超過・中断）の完全ロールバックを検証する。
#![allow(clippy::unwrap_used, clippy::panic, clippy::expect_used)] // テスト専用の検証コード。

use super::*;
use zumen_json::Value;

fn call(session: &mut Session, request: &str) -> (Status, Value) {
    call_with_cancel(session, request, &CancelToken::new())
}

fn call_with_cancel(session: &mut Session, request: &str, cancel: &CancelToken) -> (Status, Value) {
    let reply = session.call(request.as_bytes(), cancel);
    let value = zumen_json::parse(&reply.response).unwrap();
    (reply.status, value)
}

fn text(value: &Value, pointer: &str) -> String {
    match value.pointer(pointer) {
        Some(Value::String(s)) => s.clone(),
        other => panic!("{pointer}: {other:?}\nfull={value:?}"),
    }
}

fn uint(value: &Value, pointer: &str) -> u64 {
    match value.pointer(pointer) {
        Some(Value::Number(n)) => n.to_safe_integer().unwrap() as u64,
        other => panic!("{pointer}: {other:?}\nfull={value:?}"),
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

fn hex_decode(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| {
            let s = std::str::from_utf8(c).unwrap();
            u8::from_str_radix(s, 16).unwrap()
        })
        .collect()
}

fn as_str(value: &Value) -> Option<&str> {
    match value {
        Value::String(s) => Some(s.as_str()),
        _ => None,
    }
}

fn array<'a>(value: &'a Value, pointer: &str) -> &'a [Value] {
    match value.pointer(pointer) {
        Some(Value::Array(items)) => items,
        other => panic!("{pointer}: {other:?}\nfull={value:?}"),
    }
}

fn float(value: &Value, pointer: &str) -> f64 {
    match value.pointer(pointer) {
        Some(Value::Number(n)) => n.as_str().parse::<f64>().unwrap(),
        other => panic!("{pointer}: {other:?}\nfull={value:?}"),
    }
}

fn find_record(records: &Value, kind: &str) -> (u64, String) {
    let items = array(records, "/result/items");
    for item in items {
        if item.pointer("/kind").and_then(as_str) == Some(kind) {
            let rec = uint(item, "/record");
            let hash = text(item, "/hash");
            return (rec, hash);
        }
    }
    panic!("record kind {kind} not found in {records:?}");
}

#[cfg(feature = "drawing")]
fn build_binary_dxf(records: &[&[(i16, &[u8])]]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"AutoCAD Binary DXF\r\n\x1a\x00");
    for record in records {
        for &(code, value) in *record {
            out.extend_from_slice(&code.to_le_bytes());
            match code {
                10..=59 | 110..=149 | 210..=239 | 1010..=1059 => {
                    let v: f64 = std::str::from_utf8(value).unwrap().parse().unwrap();
                    out.extend_from_slice(&v.to_le_bytes());
                }
                60..=79 | 170..=179 | 270..=289 | 370..=389 | 400..=409 | 1060..=1070 => {
                    let v: i16 = std::str::from_utf8(value).unwrap().parse().unwrap();
                    out.extend_from_slice(&v.to_le_bytes());
                }
                90..=99 | 420..=429 | 440..=459 | 1071 => {
                    let v: i32 = std::str::from_utf8(value).unwrap().parse().unwrap();
                    out.extend_from_slice(&v.to_le_bytes());
                }
                _ => {
                    out.extend_from_slice(value);
                    out.push(0);
                }
            }
        }
    }
    out
}

#[cfg(feature = "drawing")]
#[test]
fn l1_dxf_ascii_paging_raw_bytes_unknown_preservation_and_live_sync() {
    // Shift_JIS 文字列（"日本" = 93 FA 96 7B）、未知の ACAD_PROXY_ENTITY、XDATA、EOF 後の末尾を含む DXF
    let mut dxf = Vec::new();
    dxf.extend_from_slice(
        b"0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n\
          0\nSECTION\n2\nENTITIES\n\
          0\nLINE\n5\n2F\n8\n0\n10\n0.0\n20\n0.0\n11\n10.0\n21\n0.0\n\
          0\nTEXT\n5\n30\n8\n0\n10\n1.0\n20\n2.0\n40\n2.5\n1\n",
    );
    let sjis_nihon = [0x93u8, 0xFA, 0x96, 0x7B];
    dxf.extend_from_slice(&sjis_nihon);
    let unknown_proxy = b"0\nACAD_PROXY_ENTITY\n5\n99\n8\n0\n90\n498\n91\n500\n310\nDEADBEEF\n1001\nCUSTOM_APP\n1000\nkeep_exact_xdata\n";
    dxf.extend_from_slice(b"\n");
    dxf.extend_from_slice(unknown_proxy);
    dxf.extend_from_slice(
        b"0\nLINE\n5\n31\n8\n0\n10\n0.0\n20\n5.0\n11\n5.0\n21\n5.0\n\
          0\nENDSEC\n0\nEOF\n;trailing-comment\n",
    );

    let mut session = Session::new(b"").unwrap();
    session.push(b"a.dxf", &dxf).unwrap();
    let (status, _) = call(&mut session, r#"{"v":1,"op":"open","input":"a.dxf"}"#);
    assert_eq!(status, Status::Ok);

    // 1. ページングと絞り込み
    let (status, page1) = call(
        &mut session,
        r#"{"v":1,"op":"l1_records","doc":"a.dxf","offset":0,"limit":3}"#,
    );
    assert_eq!(status, Status::Ok, "{page1:?}");
    assert_eq!(array(&page1, "/result/items").len(), 3);
    let total = uint(&page1, "/result/total");
    assert!(total >= 8);
    assert_eq!(uint(&page1, "/result/next_offset"), 3);

    let (status, filtered) = call(
        &mut session,
        r#"{"v":1,"op":"l1_records","doc":"a.dxf","section":"entities","kinds":["acad_proxy_entity"]}"#,
    );
    assert_eq!(status, Status::Ok, "{filtered:?}");
    assert_eq!(uint(&filtered, "/result/total"), 1);
    let proxy_rec = uint(&filtered, "/result/items/0/record");
    assert_eq!(text(&filtered, "/result/items/0/key/handle"), "99");

    let (status, by_handle) = call(
        &mut session,
        r#"{"v":1,"op":"l1_records","doc":"a.dxf","handle":"30"}"#,
    );
    assert_eq!(status, Status::Ok, "{by_handle:?}");
    assert_eq!(uint(&by_handle, "/result/total"), 1);
    let text_rec = uint(&by_handle, "/result/items/0/record");

    // 2. Shift_JIS の生バイト列（文字コード変換なし）を確かめる
    let (status, text_detail) = call(
        &mut session,
        &format!(r#"{{"v":1,"op":"l1_record","doc":"a.dxf","record":{text_rec}}}"#),
    );
    assert_eq!(status, Status::Ok, "{text_detail:?}");
    assert_eq!(
        text_detail.pointer("/result/data/binary"),
        Some(&Value::Bool(false))
    );
    let tags = array(&text_detail, "/result/data/tags");
    let code1 = tags
        .iter()
        .find(|t| uint(t, "/code") == 1)
        .expect("code 1 tag");
    assert_eq!(text(code1, "/value_hex"), "93fa967b");
    assert_eq!(code1.pointer("/value_text"), None);

    // 未知レコードの原本バイトを確認
    let (status, proxy_detail) = call(
        &mut session,
        &format!(r#"{{"v":1,"op":"l1_record","doc":"a.dxf","record":{proxy_rec}}}"#),
    );
    assert_eq!(status, Status::Ok, "{proxy_detail:?}");
    let proxy_raw_before = hex_decode(&text(&proxy_detail, "/result/raw_bytes"));
    assert_eq!(proxy_raw_before.as_slice(), unknown_proxy);

    // 3. 先に L2 apply を動かして常駐文書エンジン（AcadLive）を有効化する
    let (status, ents) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a.dxf","fields":["id","hash"]}"#,
    );
    assert_eq!(status, Status::Ok);
    let h2f_hash = text(&ents, "/result/items/0/hash");
    let (status, live_applied) = call(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"apply","doc":"a.dxf","edits":[{{"kind":"restyle","id":"space/0/h2F","hash":"{h2f_hash}","color":{{"aci":1}}}}]}}"#
        ),
    );
    assert_eq!(status, Status::Ok, "{live_applied:?}");
    let doc_hash_after_live = text(&live_applied, "/result/hash");

    // 4. L1 で LINE(2F) を置換・LINE(31) を削除・新 LINE(50) を挿入
    let (status, all_after_live) = call(
        &mut session,
        r#"{"v":1,"op":"l1_records","doc":"a.dxf","section":"ENTITIES"}"#,
    );
    assert_eq!(status, Status::Ok);
    assert_eq!(text(&all_after_live, "/result/hash"), doc_hash_after_live);
    let items = array(&all_after_live, "/result/items");
    let rec_2f = items
        .iter()
        .find(|i| i.pointer("/key/handle").and_then(as_str) == Some("2F"))
        .unwrap();
    let rec_31 = items
        .iter()
        .find(|i| i.pointer("/key/handle").and_then(as_str) == Some("31"))
        .unwrap();
    let rec_2f_idx = uint(rec_2f, "/record");
    let rec_2f_hash = text(rec_2f, "/hash");
    let rec_31_idx = uint(rec_31, "/record");
    let rec_31_hash = text(rec_31, "/hash");

    let (status, l1_res) = call(
        &mut session,
        &format!(
            r#"{{
              "v": 1,
              "op": "l1_apply",
              "doc": "a.dxf",
              "hash": "{doc_hash_after_live}",
              "edits": [
                {{
                  "kind": "replace",
                  "record": {rec_2f_idx},
                  "hash": "{rec_2f_hash}",
                  "dxf_tags": [
                    {{"code": 0, "value_text": "LINE"}},
                    {{"code": 5, "value_text": "2F"}},
                    {{"code": 8, "value_text": "0"}},
                    {{"code": 10, "value_text": "0.0"}},
                    {{"code": 20, "value_text": "0.0"}},
                    {{"code": 11, "value_text": "42.0"}},
                    {{"code": 21, "value_text": "0.0"}}
                  ]
                }},
                {{
                  "kind": "remove",
                  "record": {rec_31_idx},
                  "hash": "{rec_31_hash}"
                }},
                {{
                  "kind": "insert",
                  "before": {rec_31_idx},
                  "dxf_tags": [
                    {{"code": 0, "value_text": "LINE"}},
                    {{"code": 5, "value_text": "50"}},
                    {{"code": 8, "value_text": "0"}},
                    {{"code": 10, "value_text": "1.0"}},
                    {{"code": 20, "value_text": "1.0"}},
                    {{"code": 11, "value_text": "2.0"}},
                    {{"code": 21, "value_text": "2.0"}}
                  ]
                }}
              ]
            }}"#
        ),
    );
    assert_eq!(status, Status::Ok, "{l1_res:?}");
    assert_eq!(uint(&l1_res, "/result/applied"), 3);
    assert_eq!(
        l1_res.pointer("/result/records_shifted"),
        Some(&Value::Bool(true))
    );
    let written = session.take(0).expect("file blob");

    // 未知レコード（ACAD_PROXY_ENTITY + XDATA）と Shift_JIS TEXT と EOF 後の末尾が 1 バイトも変わっていない
    assert!(
        written
            .windows(unknown_proxy.len())
            .any(|w| w == unknown_proxy),
        "unknown ACAD_PROXY_ENTITY + XDATA bytes were altered"
    );
    assert!(written.windows(sjis_nihon.len()).any(|w| w == sjis_nihon));
    assert!(written.ends_with(b";trailing-comment\n"));

    // 5. L2 読み取りと続く L2 編集が直ちに新しい文書状態を反映する
    let (status, ents_after) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a.dxf","fields":["id","kind","geometry","hash"]}"#,
    );
    assert_eq!(status, Status::Ok, "{ents_after:?}");
    let ents_items = array(&ents_after, "/result/items");
    let line_2f = ents_items
        .iter()
        .find(|i| text(i, "/id") == "space/0/h2F")
        .expect("updated h2F");
    assert_eq!(float(line_2f, "/geometry/end/0"), 42.0);
    assert!(ents_items.iter().any(|i| text(i, "/id") == "space/0/h50"));
    assert!(!ents_items.iter().any(|i| text(i, "/id") == "space/0/h31"));

    // 続く L2 apply も L1 編集後の新しいハッシュで成功する
    let new_2f_hash = text(line_2f, "/hash");
    let (status, follow_apply) = call(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"apply","doc":"a.dxf","edits":[{{"kind":"restyle","id":"space/0/h2F","hash":"{new_2f_hash}","color":{{"aci":3}}}}]}}"#
        ),
    );
    assert_eq!(status, Status::Ok, "{follow_apply:?}");
}

#[cfg(feature = "drawing")]
#[test]
fn l1_dxf_binary_preserves_unknown_bytes_and_updates_l2() {
    let bin = build_binary_dxf(&[
        &[
            (0, b"SECTION"),
            (2, b"HEADER"),
            (9, b"$ACADVER"),
            (1, b"AC1015"),
        ],
        &[(0, b"ENDSEC")],
        &[(0, b"SECTION"), (2, b"ENTITIES")],
        &[
            (0, b"LINE"),
            (5, b"2F"),
            (8, b"0"),
            (10, b"0.0"),
            (20, b"0.0"),
            (11, b"10.0"),
            (21, b"0.0"),
        ],
        &[
            (0, b"ACAD_PROXY_ENTITY"),
            (5, b"99"),
            (8, b"0"),
            (90, b"498"),
            (1001, b"MYAPP"),
            (1000, b"bin_xdata"),
        ],
        &[(0, b"ENDSEC")],
        &[(0, b"EOF")],
    ]);

    let mut session = Session::new(b"").unwrap();
    session.push(b"bin.dxf", &bin).unwrap();
    let (status, _) = call(&mut session, r#"{"v":1,"op":"open","input":"bin.dxf"}"#);
    assert_eq!(status, Status::Ok);

    let (status, list) = call(&mut session, r#"{"v":1,"op":"l1_records","doc":"bin.dxf"}"#);
    assert_eq!(status, Status::Ok, "{list:?}");
    let doc_hash = text(&list, "/result/hash");
    let (line_rec, line_hash) = find_record(&list, "LINE");
    let (proxy_rec, _) = find_record(&list, "ACAD_PROXY_ENTITY");

    let (status, line_detail) = call(
        &mut session,
        &format!(r#"{{"v":1,"op":"l1_record","doc":"bin.dxf","record":{line_rec}}}"#),
    );
    assert_eq!(status, Status::Ok);
    assert_eq!(
        line_detail.pointer("/result/data/binary"),
        Some(&Value::Bool(true))
    );
    assert_eq!(line_detail.pointer("/result/data/tags/0/bytes"), None);

    let (status, proxy_detail) = call(
        &mut session,
        &format!(r#"{{"v":1,"op":"l1_record","doc":"bin.dxf","record":{proxy_rec}}}"#),
    );
    assert_eq!(status, Status::Ok);
    let proxy_raw = hex_decode(&text(&proxy_detail, "/result/raw_bytes"));

    let (status, applied) = call(
        &mut session,
        &format!(
            r#"{{
              "v": 1,
              "op": "l1_apply",
              "doc": "bin.dxf",
              "hash": "{doc_hash}",
              "edits": [{{
                "kind": "replace",
                "record": {line_rec},
                "hash": "{line_hash}",
                "dxf_tags": [
                  {{"code": 0, "value_text": "LINE"}},
                  {{"code": 5, "value_text": "2F"}},
                  {{"code": 8, "value_text": "0"}},
                  {{"code": 10, "value_text": "0.0"}},
                  {{"code": 20, "value_text": "0.0"}},
                  {{"code": 11, "value_text": "99.0"}},
                  {{"code": 21, "value_text": "0.0"}}
                ]
              }}]
            }}"#
        ),
    );
    assert_eq!(status, Status::Ok, "{applied:?}");
    let written = session.take(0).unwrap();
    assert!(written.starts_with(b"AutoCAD Binary DXF\r\n\x1a\x00"));
    assert!(
        written.windows(proxy_raw.len()).any(|w| w == proxy_raw),
        "binary DXF unknown record bytes changed"
    );

    let (status, ents) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"bin.dxf","fields":["geometry"]}"#,
    );
    assert_eq!(status, Status::Ok);
    assert_eq!(float(&ents, "/result/items/0/geometry/end/0"), 99.0);
}

#[cfg(feature = "drawing")]
#[test]
fn l1_dwg_reads_edits_preserves_other_objects_and_syncs_live() {
    let fixtures: &[(&str, &[u8])] = &[
        (
            "r2000.dwg",
            include_bytes!("../../../../samples/dwg/zumen-layout-r2000.dwg"),
        ),
        (
            "r2004.dwg",
            include_bytes!("../../../../samples/dwg/zumen-layout-r2004.dwg"),
        ),
        (
            "r2018.dwg",
            include_bytes!("../../../../samples/dwg/zumen-layout-r2018.dwg"),
        ),
    ];

    for &(name, dwg_bytes) in fixtures {
        let mut session = Session::new(b"").unwrap();
        session.push(name.as_bytes(), dwg_bytes).unwrap();
        assert_eq!(
            call(
                &mut session,
                &format!(r#"{{"v":1,"op":"open","input":"{name}"}}"#)
            )
            .0,
            Status::Ok
        );

        // 先に L2 でモデル空間の CIRCLE を見つけ、apply で AcadLive を起動する
        let (status, ents) = call(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"entities","doc":"{name}","place":"space/0","fields":["id","kind","hash","source"]}}"#
            ),
        );
        assert_eq!(status, Status::Ok, "{name}: {ents:?}");
        let circle_ent = array(&ents, "/result/items")
            .iter()
            .find(|i| text(i, "/kind") == "circle")
            .unwrap_or_else(|| panic!("{name}: no circle entity in {ents:?}"));
        let circle_id = text(circle_ent, "/id");
        let circle_ent_hash = text(circle_ent, "/hash");
        let circle_handle = text(circle_ent, "/source/handle");

        let (status, live_res) = call(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"apply","doc":"{name}","edits":[{{"kind":"restyle","id":"{circle_id}","hash":"{circle_ent_hash}","color":{{"aci":2}}}}]}}"#
            ),
        );
        assert_eq!(status, Status::Ok, "{name}: {live_res:?}");

        // 全 L1 レコードを取得し、非対象レコードすべての原本バイト列（MS..CRC）を記録する
        let (status, all_list) = call(
            &mut session,
            &format!(r#"{{"v":1,"op":"l1_records","doc":"{name}","limit":10000}}"#),
        );
        assert_eq!(status, Status::Ok, "{name}: {all_list:?}");
        let all_items = array(&all_list, "/result/items");
        assert!(all_items.len() >= 10, "{name}: too few DWG records");

        let target_item = all_items
            .iter()
            .find(|i| i.pointer("/key/handle").and_then(as_str) == Some(circle_handle.as_str()))
            .unwrap_or_else(|| panic!("{name}: handle {circle_handle} not found"));
        let target_rec = uint(target_item, "/record");
        let target_l1_hash = text(target_item, "/hash");

        let mut other_hashes_before: Vec<(String, u64, String)> = Vec::new();
        let mut sampled_raw_before: Vec<(String, String)> = Vec::new();
        let mut clone_obj_hex = String::new();
        for item in all_items {
            let rec = uint(item, "/record");
            if rec == target_rec {
                continue;
            }
            let handle = text(item, "/key/handle");
            let size = uint(item, "/size");
            let hash = text(item, "/hash");
            other_hashes_before.push((handle.clone(), size, hash));

            let kind = item.pointer("/kind").and_then(as_str).unwrap_or("");
            let want_sample = (clone_obj_hex.is_empty() && kind == "XRECORD")
                || (sampled_raw_before.len() < 5
                    && matches!(
                        kind,
                        "XRECORD" | "LWPOLYLINE" | "DICTIONARY" | "LAYOUT" | "LAYER"
                    ));
            if want_sample {
                let (st, detail) = call(
                    &mut session,
                    &format!(r#"{{"v":1,"op":"l1_record","doc":"{name}","record":{rec}}}"#),
                );
                assert_eq!(st, Status::Ok, "{name}: record {rec}: {detail:?}");
                if clone_obj_hex.is_empty() && kind == "XRECORD" {
                    clone_obj_hex = text(&detail, "/result/data/object_data_hex");
                }
                sampled_raw_before.push((handle, text(&detail, "/result/raw_bytes")));
            }
        }
        if clone_obj_hex.is_empty() {
            let other_rec = all_items
                .iter()
                .map(|i| uint(i, "/record"))
                .find(|&r| r != target_rec)
                .unwrap();
            let (st, detail) = call(
                &mut session,
                &format!(r#"{{"v":1,"op":"l1_record","doc":"{name}","record":{other_rec}}}"#),
            );
            assert_eq!(st, Status::Ok);
            clone_obj_hex = text(&detail, "/result/data/object_data_hex");
        }

        // CIRCLE レコードのタグを読んで半径（コード 40）を 77.5 に書き換え、さらに body_hex で未知オブジェクトを挿入
        let (status, target_detail) = call(
            &mut session,
            &format!(r#"{{"v":1,"op":"l1_record","doc":"{name}","record":{target_rec}}}"#),
        );
        assert_eq!(status, Status::Ok, "{name}: {target_detail:?}");
        let doc_hash = text(&target_detail, "/result/hash");
        let mut writer = zumen_json::Writer::new();
        writer.begin_array();
        for tag in array(&target_detail, "/result/data/tags") {
            let code = match tag.pointer("/code") {
                Some(Value::Number(n)) => n.to_safe_integer().unwrap(),
                other => panic!("code: {other:?}"),
            };
            writer.begin_object();
            writer.key("code");
            writer.int(code);
            if code == 40 {
                writer.key("value_text");
                writer.string("77.5");
            } else {
                writer.key("value_hex");
                writer.string(&text(tag, "/value_hex"));
            }
            writer.end_object();
        }
        writer.end_array();
        let tags_json = String::from_utf8(writer.into_bytes()).unwrap();

        let (status, l1_res) = call(
            &mut session,
            &format!(
                r#"{{
                  "v": 1,
                  "op": "l1_apply",
                  "doc": "{name}",
                  "hash": "{doc_hash}",
                  "edits": [
                    {{
                      "kind": "replace",
                      "record": {target_rec},
                      "hash": "{target_l1_hash}",
                      "dxf_tags": {tags_json}
                    }},
                    {{
                      "kind": "insert",
                      "handle": "FFE0",
                      "body_hex": "{clone_obj_hex}"
                    }}
                  ]
                }}"#
            ),
        );
        assert_eq!(status, Status::Ok, "{name}: {l1_res:?}");
        assert_eq!(uint(&l1_res, "/result/applied"), 2);
        let written_dwg = session.take(0).unwrap();

        // L2 が直ちに半径 77.5 を反映し、続く L2 apply も成功する
        let (status, ents_after) = call(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"entities","doc":"{name}","ids":["{circle_id}"],"fields":["kind","geometry","hash"]}}"#
            ),
        );
        assert_eq!(status, Status::Ok, "{name}: {ents_after:?}");
        assert_eq!(float(&ents_after, "/result/items/0/geometry/radius"), 77.5);
        let new_ent_hash = text(&ents_after, "/result/items/0/hash");
        let (status, follow_l2) = call(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"apply","doc":"{name}","edits":[{{"kind":"restyle","id":"{circle_id}","hash":"{new_ent_hash}","color":{{"aci":3}}}}]}}"#
            ),
        );
        assert_eq!(status, Status::Ok, "{name}: {follow_l2:?}");

        // 書き戻した DWG を開き直して、非対象レコードすべての原本バイト（MS..CRC）が 1 バイトも変わっていないことを確認
        let mut check_session = Session::new(b"").unwrap();
        check_session.push(b"out.dwg", &written_dwg).unwrap();
        assert_eq!(
            call(
                &mut check_session,
                r#"{"v":1,"op":"open","input":"out.dwg"}"#
            )
            .0,
            Status::Ok
        );
        let (status, out_list) = call(
            &mut check_session,
            r#"{"v":1,"op":"l1_records","doc":"out.dwg","limit":10000}"#,
        );
        assert_eq!(status, Status::Ok);
        let out_items = array(&out_list, "/result/items");
        assert!(
            out_items
                .iter()
                .any(|i| i.pointer("/key/handle").and_then(as_str) == Some("FFE0")),
            "{name}: inserted handle FFE0 missing"
        );
        for (handle, size_before, hash_before) in &other_hashes_before {
            let found = out_items
                .iter()
                .find(|i| i.pointer("/key/handle").and_then(as_str) == Some(handle.as_str()))
                .unwrap_or_else(|| panic!("{name}: handle {handle} disappeared"));
            assert_eq!(
                uint(found, "/size"),
                *size_before,
                "{name}: non-target DWG object handle {handle} size changed"
            );
            assert_eq!(
                text(found, "/hash"),
                *hash_before,
                "{name}: non-target DWG object handle {handle} hash changed"
            );
        }
        for (handle, raw_before) in &sampled_raw_before {
            let found = out_items
                .iter()
                .find(|i| i.pointer("/key/handle").and_then(as_str) == Some(handle.as_str()))
                .unwrap();
            let rec = uint(found, "/record");
            let (st, detail) = call(
                &mut check_session,
                &format!(r#"{{"v":1,"op":"l1_record","doc":"out.dwg","record":{rec}}}"#),
            );
            assert_eq!(st, Status::Ok);
            assert_eq!(
                text(&detail, "/result/raw_bytes"),
                *raw_before,
                "{name}: non-target DWG object handle {handle} raw bytes changed"
            );
        }
    }
}

#[cfg(feature = "drawing")]
#[test]
fn l1_jww_preserves_unknown_trailer_and_syncs_live() {
    // 最小 DXF から JWW を作り、末尾に未知 Trailer バイトを付加する
    let dxf = b"0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n\
                0\nSECTION\n2\nENTITIES\n\
                0\nLINE\n5\n2F\n8\n0\n10\n0.0\n20\n0.0\n11\n10.0\n21\n0.0\n\
                0\nLINE\n5\n30\n8\n0\n10\n0.0\n20\n5.0\n11\n5.0\n21\n5.0\n\
                0\nENDSEC\n0\nEOF\n";
    let mut session = Session::new(b"").unwrap();
    session.push(b"src.dxf", dxf).unwrap();
    assert_eq!(
        call(&mut session, r#"{"v":1,"op":"open","input":"src.dxf"}"#).0,
        Status::Ok
    );
    assert_eq!(
        call(
            &mut session,
            r#"{"v":1,"op":"convert","doc":"src.dxf","format":"jww","to":"a.jww"}"#
        )
        .0,
        Status::Ok
    );
    let mut jww_bytes = session.take(0).unwrap();
    let unknown_trailer = b"\xDE\xAD\xBE\xEFUNKNOWN_JWW_TRAILER_942";
    jww_bytes.extend_from_slice(unknown_trailer);

    let mut session = Session::new(b"").unwrap();
    session.push(b"a.jww", &jww_bytes).unwrap();
    let (status, _) = call(&mut session, r#"{"v":1,"op":"open","input":"a.jww"}"#);
    assert_eq!(status, Status::Ok);

    // 先に L2 apply で JwwLive を起動する
    let (status, l2_before) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a.jww","fields":["id","hash"]}"#,
    );
    assert_eq!(status, Status::Ok, "{l2_before:?}");
    let jww_ent0_id = text(&l2_before, "/result/items/0/id");
    let jww_ent0_hash = text(&l2_before, "/result/items/0/hash");
    let (status, live_jww) = call(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"apply","doc":"a.jww","edits":[{{"kind":"restyle","id":"{jww_ent0_id}","hash":"{jww_ent0_hash}","color":{{"jww":3}}}}]}}"#
        ),
    );
    assert_eq!(status, Status::Ok, "{live_jww:?}");
    let doc_hash_after_live = text(&live_jww, "/result/hash");

    // L1 一覧に entities の CDataSen と trailer が現れ、JwwLive の最新ハッシュと一致する
    let (status, ents_list) = call(
        &mut session,
        r#"{"v":1,"op":"l1_records","doc":"a.jww","section":"entities"}"#,
    );
    assert_eq!(status, Status::Ok, "{ents_list:?}");
    assert_eq!(uint(&ents_list, "/result/total"), 2);
    let doc_hash = text(&ents_list, "/result/hash");
    assert_eq!(doc_hash, doc_hash_after_live);
    let sen0_rec = uint(&ents_list, "/result/items/0/record");
    let sen0_hash = text(&ents_list, "/result/items/0/hash");
    let sen1_rec = uint(&ents_list, "/result/items/1/record");
    let sen1_hash = text(&ents_list, "/result/items/1/hash");

    let (status, sen0_detail) = call(
        &mut session,
        &format!(r#"{{"v":1,"op":"l1_record","doc":"a.jww","record":{sen0_rec}}}"#),
    );
    assert_eq!(status, Status::Ok, "{sen0_detail:?}");
    assert_eq!(text(&sen0_detail, "/result/data/class_name"), "CDataSen");
    let mut body = hex_decode(&text(&sen0_detail, "/result/data/body_hex"));
    // CDataSen の本体末尾 32 バイトは (x1, y1, x2, y2) の 4 つの f64（LE）。x2 を 55.0 に書き換える
    let x2_off = body.len() - 16;
    if let Some(slot) = body.get_mut(x2_off..x2_off + 8) {
        slot.copy_from_slice(&55.0f64.to_le_bytes());
    }
    let new_body_hex = hex_encode(&body);

    let (status, sen1_detail) = call(
        &mut session,
        &format!(r#"{{"v":1,"op":"l1_record","doc":"a.jww","record":{sen1_rec}}}"#),
    );
    assert_eq!(status, Status::Ok);
    let sen1_body_before = hex_decode(&text(&sen1_detail, "/result/data/body_hex"));

    // 1 回目: replace のみ（バイトスプライス高速経路）で未知 trailer と非対象 sen1 が完全保持される
    let (status, res1) = call(
        &mut session,
        &format!(
            r#"{{
              "v": 1,
              "op": "l1_apply",
              "doc": "a.jww",
              "hash": "{doc_hash}",
              "edits": [{{
                "kind": "replace",
                "record": {sen0_rec},
                "hash": "{sen0_hash}",
                "body_hex": "{new_body_hex}"
              }}]
            }}"#
        ),
    );
    assert_eq!(status, Status::Ok, "{res1:?}");
    let written1 = session.take(0).unwrap();
    assert!(written1.ends_with(unknown_trailer));
    assert!(
        written1
            .windows(sen1_body_before.len())
            .any(|w| w == sen1_body_before)
    );

    // L2 が直ちに 55.0 を反映し、続く L2 apply も成功する
    let (status, l2_ents) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a.jww","fields":["id","geometry","hash"]}"#,
    );
    assert_eq!(status, Status::Ok);
    assert_eq!(float(&l2_ents, "/result/items/0/geometry/end/0"), 55.0);
    let after_l1_id = text(&l2_ents, "/result/items/0/id");
    let after_l1_hash = text(&l2_ents, "/result/items/0/hash");
    let (status, follow_jww) = call(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"apply","doc":"a.jww","edits":[{{"kind":"restyle","id":"{after_l1_id}","hash":"{after_l1_hash}","color":{{"jww":2}}}}]}}"#
        ),
    );
    assert_eq!(status, Status::Ok, "{follow_jww:?}");

    // 2 回目: insert + remove（CArchive 再構成経路）でも未知 trailer が完全保持される
    let doc_hash2 = text(&follow_jww, "/result/hash");
    let (status, res2) = call(
        &mut session,
        &format!(
            r#"{{
              "v": 1,
              "op": "l1_apply",
              "doc": "a.jww",
              "hash": "{doc_hash2}",
              "edits": [
                {{"kind": "remove", "record": {sen1_rec}, "hash": "{sen1_hash}"}},
                {{"kind": "insert", "class_name": "CDataSen", "body_hex": "{new_body_hex}"}}
              ]
            }}"#
        ),
    );
    assert_eq!(status, Status::Ok, "{res2:?}");
    let written2 = session.take(0).unwrap();
    assert!(written2.ends_with(unknown_trailer));
}

#[cfg(feature = "drawing")]
#[test]
fn l1_sxf_sfc_p21_and_sfz_preserve_unknown_records_and_sync_l2() {
    // 1. SFC（未知フィーチャ #999 + Shift_JIS レイヤ名 + コメント）
    let mut sfc = Vec::new();
    sfc.extend_from_slice(
        b"ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('ASSOCIATIVE_DRAUGHTING'));\nENDSEC;\nDATA;\n\
          /* keep-comment */\n\
          /*SXF3\n#10 = layer_feature(\\'",
    );
    let sjis_layer = [0x90u8, 0x7D, 0x96, 0xCA]; // "図面" in Shift_JIS
    sfc.extend_from_slice(&sjis_layer);
    sfc.extend_from_slice(b"\\','1')\nSXF3*/\n");
    let unknown_feature = b"/*SXF3\n#999 = custom_unknown_feature(\\'raw_keep\\',123)\nSXF3*/";
    sfc.extend_from_slice(unknown_feature);
    sfc.extend_from_slice(
        b"\n/*SXF3\n#50 = line_feature('1','1','1','1','0','0','10','0')\nSXF3*/\n\
          /*SXF3\n#60 = drawing_sheet_feature(\\'S\\','3','1','0','0')\nSXF3*/\n\
          ENDSEC;\nEND-ISO-10303-21;\n",
    );

    // SFZ（ZIP アーカイブに SAF 同梱）で開く
    let packed = zumen_zip::write(&[
        ("ATTR/A.SAF", b"keep-saf-exact".as_slice()),
        ("DRAW.SFC", sfc.as_slice()),
    ])
    .unwrap();
    let mut session = Session::new(b"").unwrap();
    session.push(b"a.sfz", &packed).unwrap();
    assert_eq!(
        call(&mut session, r#"{"v":1,"op":"open","input":"a.sfz"}"#).0,
        Status::Ok
    );

    // レイヤの Shift_JIS 生バイトが変換されずに返ることを確認
    let (status, layer_list) = call(
        &mut session,
        r#"{"v":1,"op":"l1_records","doc":"a.sfz","instance":"10"}"#,
    );
    assert_eq!(status, Status::Ok, "{layer_list:?}");
    let layer_rec = uint(&layer_list, "/result/items/0/record");
    let (status, layer_detail) = call(
        &mut session,
        &format!(r#"{{"v":1,"op":"l1_record","doc":"a.sfz","record":{layer_rec}}}"#),
    );
    assert_eq!(status, Status::Ok, "{layer_detail:?}");
    assert_eq!(text(&layer_detail, "/result/data/mode"), "sxf_sfc");
    assert_eq!(text(&layer_detail, "/result/data/sfc_marker"), "/*SXF3");
    assert_eq!(
        text(&layer_detail, "/result/data/parts/0/args/0/raw_hex"),
        "907d96ca"
    );
    assert_eq!(
        layer_detail.pointer("/result/data/parts/0/args/0/raw_text"),
        None
    );

    // 先に L2 apply で SxfLive を起動する
    let (status, sxf_l2_before) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a.sfz","fields":["id","hash"]}"#,
    );
    assert_eq!(status, Status::Ok, "{sxf_l2_before:?}");
    let sxf_ent_id = text(&sxf_l2_before, "/result/items/0/id");
    let sxf_ent_hash = text(&sxf_l2_before, "/result/items/0/hash");
    let (status, live_sxf) = call(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"apply","doc":"a.sfz","edits":[{{"kind":"restyle","id":"{sxf_ent_id}","hash":"{sxf_ent_hash}","color":{{"sxf":2}}}}]}}"#
        ),
    );
    assert_eq!(status, Status::Ok, "{live_sxf:?}");
    let doc_hash_after_live = text(&live_sxf, "/result/hash");

    // #50 の線分を step 構造で終点 X = 88 に置換し、#70 の線分を挿入
    let (status, line_list) = call(
        &mut session,
        r#"{"v":1,"op":"l1_records","doc":"a.sfz","instance":"50"}"#,
    );
    assert_eq!(status, Status::Ok);
    let doc_hash = text(&line_list, "/result/hash");
    assert_eq!(doc_hash, doc_hash_after_live);
    let line_rec = uint(&line_list, "/result/items/0/record");
    let line_hash = text(&line_list, "/result/items/0/hash");
    let (status, applied) = call(
        &mut session,
        &format!(
            r#"{{
              "v": 1,
              "op": "l1_apply",
              "doc": "a.sfz",
              "hash": "{doc_hash}",
              "edits": [
                {{
                  "kind": "replace",
                  "record": {line_rec},
                  "hash": "{line_hash}",
                  "step": {{
                    "instance": "50",
                    "sfc_marker": "/*SXF3",
                    "parts": [{{
                      "name": "line_feature",
                      "args": [
                        {{"kind": "text", "raw_text": "1"}},
                        {{"kind": "text", "raw_text": "1"}},
                        {{"kind": "text", "raw_text": "1"}},
                        {{"kind": "text", "raw_text": "1"}},
                        {{"kind": "text", "raw_text": "0"}},
                        {{"kind": "text", "raw_text": "0"}},
                        {{"kind": "text", "raw_text": "88"}},
                        {{"kind": "text", "raw_text": "0"}}
                      ]
                    }}]
                  }}
                }},
                {{
                  "kind": "insert",
                  "step": {{
                    "instance": "70",
                    "sfc_marker": "/*SXF3",
                    "parts": [{{
                      "name": "line_feature",
                      "args": [
                        {{"kind": "text", "raw_text": "1"}},
                        {{"kind": "text", "raw_text": "1"}},
                        {{"kind": "text", "raw_text": "1"}},
                        {{"kind": "text", "raw_text": "1"}},
                        {{"kind": "text", "raw_text": "0"}},
                        {{"kind": "text", "raw_text": "5"}},
                        {{"kind": "text", "raw_text": "20"}},
                        {{"kind": "text", "raw_text": "5"}}
                      ]
                    }}]
                  }}
                }}
              ]
            }}"#
        ),
    );
    assert_eq!(status, Status::Ok, "{applied:?}");
    let written_zip = session.take(0).unwrap();

    // SFZ アーカイブ内の SAF と未知フィーチャ #999・コメント・Shift_JIS レイヤが 1 バイトも変わっていない
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let archive = zumen_zip::read(&written_zip, &mut cx).unwrap();
    let saf_bytes = archive
        .extract(archive.find("ATTR/A.SAF").unwrap(), &mut cx)
        .unwrap();
    assert_eq!(saf_bytes, b"keep-saf-exact");
    let out_sfc = archive
        .extract(archive.find("DRAW.SFC").unwrap(), &mut cx)
        .unwrap();
    assert!(
        out_sfc
            .windows(unknown_feature.len())
            .any(|w| w == unknown_feature)
    );
    assert!(
        out_sfc
            .windows(b"/* keep-comment */".len())
            .any(|w| w == b"/* keep-comment */")
    );
    assert!(out_sfc.windows(sjis_layer.len()).any(|w| w == sjis_layer));

    // L2 が直ちに 88 と新規線分 #70 を反映し、続く L2 apply も成功する
    let (status, ents) = call(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a.sfz","fields":["id","geometry","hash"]}"#,
    );
    assert_eq!(status, Status::Ok, "{ents:?}");
    assert_eq!(uint(&ents, "/result/total"), 2);
    assert_eq!(float(&ents, "/result/items/0/geometry/end/0"), 88.0);
    let sxf_after_id = text(&ents, "/result/items/0/id");
    let sxf_after_hash = text(&ents, "/result/items/0/hash");
    let (status, follow_sxf) = call(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"apply","doc":"a.sfz","edits":[{{"kind":"restyle","id":"{sxf_after_id}","hash":"{sxf_after_hash}","color":{{"sxf":3}}}}]}}"#
        ),
    );
    assert_eq!(status, Status::Ok, "{follow_sxf:?}");

    // 2. SXF P21（convert で生成した P21 に対して L1 編集・未知エンティティ保持）
    let (status, conv) = call(
        &mut session,
        r#"{"v":1,"op":"convert","doc":"a.sfz","format":"sxf","to":"p.p21"}"#,
    );
    assert_eq!(status, Status::Ok, "{conv:?}");
    let mut p21 = session.take(0).unwrap();
    let unknown_p21 = b"#99999=CUSTOM_P21_UNKNOWN('keep_exact_p21',42);\n";
    let endsec_pos = p21
        .windows(b"ENDSEC;\nEND-ISO-10303-21;".len())
        .rposition(|w| w == b"ENDSEC;\nEND-ISO-10303-21;")
        .unwrap();
    p21.splice(endsec_pos..endsec_pos, unknown_p21.iter().copied());

    let mut p21_session = Session::new(b"").unwrap();
    p21_session.push(b"p.p21", &p21).unwrap();
    assert_eq!(
        call(&mut p21_session, r#"{"v":1,"op":"open","input":"p.p21"}"#).0,
        Status::Ok
    );
    let (status, p21_list) = call(
        &mut p21_session,
        r#"{"v":1,"op":"l1_records","doc":"p.p21","kinds":["CARTESIAN_POINT"]}"#,
    );
    assert_eq!(status, Status::Ok, "{p21_list:?}");
    let p21_doc_hash = text(&p21_list, "/result/hash");
    let pt_rec = uint(&p21_list, "/result/items/0/record");
    let pt_hash = text(&p21_list, "/result/items/0/hash");
    let pt_inst = text(&p21_list, "/result/items/0/key/instance");
    let (status, pt_detail) = call(
        &mut p21_session,
        &format!(r#"{{"v":1,"op":"l1_record","doc":"p.p21","record":{pt_rec}}}"#),
    );
    assert_eq!(status, Status::Ok);
    assert_eq!(text(&pt_detail, "/result/data/mode"), "sxf_p21");

    let (status, p21_applied) = call(
        &mut p21_session,
        &format!(
            r#"{{
              "v": 1,
              "op": "l1_apply",
              "doc": "p.p21",
              "hash": "{p21_doc_hash}",
              "edits": [{{
                "kind": "replace",
                "record": {pt_rec},
                "hash": "{pt_hash}",
                "step": {{
                  "instance": "{pt_inst}",
                  "parts": [{{
                    "name": "CARTESIAN_POINT",
                    "args": [
                      {{"kind": "text", "raw_text": "edited"}},
                      {{"kind": "list", "items": [
                        {{"kind": "number", "raw": "1.0"}},
                        {{"kind": "number", "raw": "2.0"}}
                      ]}}
                    ]
                  }}]
                }}
              }}]
            }}"#
        ),
    );
    assert_eq!(status, Status::Ok, "{p21_applied:?}");
    let written_p21 = p21_session.take(0).unwrap();
    assert!(
        written_p21
            .windows(unknown_p21.len())
            .any(|w| w == unknown_p21)
    );
}

#[cfg(feature = "bim")]
#[test]
fn l1_ifc_spf_and_ifczip_preserve_unknown_and_sync_building_live() {
    let unknown_ifc = b"#999=IFCCUSTOMUNKNOWN('keep_exact_ifc',42,(1.,2.));";
    let ifc = format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n\
         FILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n\
         /* keep-ifc-comment */\n\
         #1=IFCPROJECT('0000000000000000000001',$,'Project',$,$,$,$,$,#10);\n\
         #10=IFCUNITASSIGNMENT((#11));\n\
         #11=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n\
         #34=IFCBUILDINGSTOREY('0000000000000000000034',$,'1F',$,$,$,$,$,.ELEMENT.,0.);\n\
         #40=IFCRELAGGREGATES('0000000000000000000040',$,$,$,#1,(#34));\n\
         #60=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000060',$,$,$,(#80),#34);\n\
         #80=IFCDOOR('0000000000000000000080',$,'Door',$,$,$,$,'D-1',2100.,$,.DOOR.,$,$);\n\
         {}\n\
         ENDSEC;\nEND-ISO-10303-21;\n",
        std::str::from_utf8(unknown_ifc).unwrap()
    );

    for zipped in [false, true] {
        let mut session = Session::new(b"").unwrap();
        let (name, input) = if zipped {
            (
                "model.ifczip",
                zumen_zip::write(&[("model.ifc", ifc.as_bytes())]).unwrap(),
            )
        } else {
            ("model.ifc", ifc.as_bytes().to_vec())
        };
        session.push(name.as_bytes(), &input).unwrap();
        assert_eq!(
            call(
                &mut session,
                &format!(r#"{{"v":1,"op":"open","input":"{name}"}}"#)
            )
            .0,
            Status::Ok
        );

        // 先に building_apply で IfcLive を起動
        let (status, elems_before) = call(
            &mut session,
            &format!(r#"{{"v":1,"op":"building_elements","doc":"{name}","class":"ifcdoor"}}"#),
        );
        assert_eq!(status, Status::Ok);
        let door_hash = text(&elems_before, "/result/elements/0/hash");
        let (status, live_b) = call(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"building_apply","doc":"{name}","edits":[{{"kind":"attribute","id":"0000000000000000000080","hash":"{door_hash}","attribute":"description","value":"via-live"}}]}}"#
            ),
        );
        assert_eq!(status, Status::Ok, "{live_b:?}");
        let doc_hash = text(&live_b, "/result/hash");

        // L1 で #80 (IFCDOOR) を取得・置換 + 新規未知エンティティ #1000 を挿入
        let (status, door_list) = call(
            &mut session,
            &format!(r#"{{"v":1,"op":"l1_records","doc":"{name}","instance":"80"}}"#),
        );
        assert_eq!(status, Status::Ok, "{door_list:?}");
        assert_eq!(text(&door_list, "/result/hash"), doc_hash);
        let door_rec = uint(&door_list, "/result/items/0/record");
        let door_l1_hash = text(&door_list, "/result/items/0/hash");

        let (status, door_detail) = call(
            &mut session,
            &format!(r#"{{"v":1,"op":"l1_record","doc":"{name}","record":{door_rec}}}"#),
        );
        assert_eq!(status, Status::Ok);
        assert_eq!(text(&door_detail, "/result/data/mode"), "ifc");

        let (status, l1_res) = call(
            &mut session,
            &format!(
                r#"{{
                  "v": 1,
                  "op": "l1_apply",
                  "doc": "{name}",
                  "hash": "{doc_hash}",
                  "edits": [
                    {{
                      "kind": "replace",
                      "record": {door_rec},
                      "hash": "{door_l1_hash}",
                      "step": {{
                        "instance": "80",
                        "parts": [{{
                          "name": "IFCDOOR",
                          "args": [
                            {{"kind": "text", "raw_text": "0000000000000000000080"}},
                            {{"kind": "null"}},
                            {{"kind": "text", "raw_text": "Door-L1-Edited"}},
                            {{"kind": "text", "raw_text": "via-l1"}},
                            {{"kind": "null"}},
                            {{"kind": "null"}},
                            {{"kind": "null"}},
                            {{"kind": "text", "raw_text": "D-99"}},
                            {{"kind": "number", "raw": "2200."}},
                            {{"kind": "null"}},
                            {{"kind": "enum", "value": "DOOR"}},
                            {{"kind": "null"}},
                            {{"kind": "null"}}
                          ]
                        }}]
                      }}
                    }},
                    {{
                      "kind": "insert",
                      "step": {{
                        "instance": "1000",
                        "parts": [{{
                          "name": "IFCCUSTOMEXTRA",
                          "args": [{{"kind": "text", "raw_text": "added"}}]
                        }}]
                      }}
                    }}
                  ]
                }}"#
            ),
        );
        assert_eq!(status, Status::Ok, "{l1_res:?}");
        let written = session.take(0).unwrap();
        let written_spf = if zipped {
            let mut budget = Budget::default();
            let mut diag = Diagnostics::new();
            let cancel = CancelToken::new();
            let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
            let archive = zumen_zip::read(&written, &mut cx).unwrap();
            archive
                .extract(archive.find("model.ifc").unwrap(), &mut cx)
                .unwrap()
        } else {
            written
        };

        // 未知エンティティ #999 とコメントが 1 バイトも変わっていない
        assert!(
            written_spf
                .windows(unknown_ifc.len())
                .any(|w| w == unknown_ifc)
        );
        assert!(
            written_spf
                .windows(b"/* keep-ifc-comment */".len())
                .any(|w| w == b"/* keep-ifc-comment */")
        );

        // L2 building_elements と続く building_apply が直ちに L1 の変更を反映
        let (status, elems_after) = call(
            &mut session,
            &format!(r#"{{"v":1,"op":"building_elements","doc":"{name}","class":"ifcdoor"}}"#),
        );
        assert_eq!(status, Status::Ok, "{elems_after:?}");
        assert_eq!(
            text(&elems_after, "/result/elements/0/identity/name"),
            "Door-L1-Edited"
        );
        assert_eq!(
            text(&elems_after, "/result/elements/0/identity/tag"),
            "D-99"
        );
        let updated_elem_hash = text(&elems_after, "/result/elements/0/hash");
        let (status, follow_b) = call(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"building_apply","doc":"{name}","edits":[{{"kind":"attribute","id":"0000000000000000000080","hash":"{updated_elem_hash}","attribute":"name","value":"Door-After-L1"}}]}}"#
            ),
        );
        assert_eq!(status, Status::Ok, "{follow_b:?}");
    }
}

#[cfg(feature = "drawing")]
#[test]
fn l1_apply_rolls_back_completely_on_errors_budget_and_cancel() {
    let dxf = b"0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
                0\nSECTION\n2\nENTITIES\n\
                0\nLINE\n5\n2F\n8\n0\n10\n0.0\n20\n0.0\n11\n10.0\n21\n0.0\n\
                0\nENDSEC\n0\nEOF\n";
    let mut session = Session::new(b"").unwrap();
    session.push(b"a.dxf", dxf).unwrap();
    assert_eq!(
        call(&mut session, r#"{"v":1,"op":"open","input":"a.dxf"}"#).0,
        Status::Ok
    );

    let (status, list) = call(&mut session, r#"{"v":1,"op":"l1_records","doc":"a.dxf"}"#);
    assert_eq!(status, Status::Ok);
    let orig_hash = text(&list, "/result/hash");
    let orig_total = uint(&list, "/result/total");
    let (line_rec, line_hash) = find_record(&list, "LINE");
    let (eof_rec, eof_hash) = find_record(&list, "EOF");

    // 0. handle と instance の同時指定は call.value.invalid
    let (status, res) = call(
        &mut session,
        r#"{"v":1,"op":"l1_records","doc":"a.dxf","handle":"2F","instance":"1"}"#,
    );
    assert_eq!(status, Status::Failed);
    assert_eq!(text(&res, "/diagnostics/0/code"), "call.value.invalid");

    // 1. 古い文書ハッシュ -> change.document.stale
    let (status, res) = call(
        &mut session,
        r#"{"v":1,"op":"l1_apply","doc":"a.dxf","hash":"v2:00000000000000000000000000000000","edits":[]}"#,
    );
    assert_eq!(status, Status::Failed);
    assert_eq!(text(&res, "/diagnostics/0/code"), "change.document.stale");
    assert!(session.take(0).is_none());

    // 2. 古いレコードハッシュ -> l1.record.stale
    let (status, res) = call(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"l1_apply","doc":"a.dxf","hash":"{orig_hash}","edits":[{{"kind":"remove","record":{line_rec},"hash":"l1:00000000000000000000000000000000"}}]}}"#
        ),
    );
    assert_eq!(status, Status::Failed);
    assert_eq!(text(&res, "/diagnostics/0/code"), "l1.record.stale");

    // 3. 範囲外のレコード参照 -> l1.record.missing（l1_record と l1_apply の両方）
    let (status, res) = call(
        &mut session,
        r#"{"v":1,"op":"l1_record","doc":"a.dxf","record":9999}"#,
    );
    assert_eq!(status, Status::Failed);
    assert_eq!(text(&res, "/diagnostics/0/code"), "l1.record.missing");

    let (status, res) = call(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"l1_apply","doc":"a.dxf","hash":"{orig_hash}","edits":[{{"kind":"remove","record":9999,"hash":"l1:00000000000000000000000000000000"}}]}}"#
        ),
    );
    assert_eq!(status, Status::Failed);
    assert_eq!(text(&res, "/diagnostics/0/code"), "l1.record.missing");

    // 4. 1 件目が妥当でも 2 件目が構造レコード削除（EOF）なら全体をロールバック
    let (status, res) = call(
        &mut session,
        &format!(
            r#"{{
              "v": 1,
              "op": "l1_apply",
              "doc": "a.dxf",
              "hash": "{orig_hash}",
              "edits": [
                {{"kind": "remove", "record": {line_rec}, "hash": "{line_hash}"}},
                {{"kind": "remove", "record": {eof_rec}, "hash": "{eof_hash}"}}
              ]
            }}"#
        ),
    );
    assert_eq!(status, Status::Failed);
    assert_eq!(text(&res, "/diagnostics/0/code"), "l1.edit.unsupported");
    assert!(session.take(0).is_none());

    // 5. 不正な生バイト列 -> l1.edit.invalid
    let (status, res) = call(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"l1_apply","doc":"a.dxf","hash":"{orig_hash}","edits":[{{"kind":"replace","record":{line_rec},"hash":"{line_hash}","raw_bytes_hex":"{}"}}]}}"#,
            hex_encode(b"NOT_A_CODE\nLINE\n")
        ),
    );
    assert_eq!(status, Status::Failed);
    assert_eq!(text(&res, "/diagnostics/0/code"), "l1.edit.invalid");

    // 6. 予算超過（work: 1）-> budget.work.exceeded で文書が変わらない
    let (status, res) = call(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"l1_apply","doc":"a.dxf","hash":"{orig_hash}","budget":{{"work":1}},"edits":[{{"kind":"remove","record":{line_rec},"hash":"{line_hash}"}}]}}"#
        ),
    );
    assert_eq!(status, Status::Failed);
    assert_eq!(text(&res, "/diagnostics/0/code"), "budget.work.exceeded");

    // 7. 中断（CancelToken）-> call.request.cancelled で文書が変わらない
    let cancelled = CancelToken::new();
    cancelled.cancel();
    let (status, res) = call_with_cancel(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"l1_apply","doc":"a.dxf","hash":"{orig_hash}","edits":[{{"kind":"remove","record":{line_rec},"hash":"{line_hash}"}}]}}"#
        ),
        &cancelled,
    );
    assert_eq!(status, Status::Failed);
    assert_eq!(text(&res, "/diagnostics/0/code"), "call.request.cancelled");

    // すべての失敗の後でも、文書ハッシュ・レコード数・LINE のハッシュが完全に元のまま
    let (status, after) = call(&mut session, r#"{"v":1,"op":"l1_records","doc":"a.dxf"}"#);
    assert_eq!(status, Status::Ok);
    assert_eq!(text(&after, "/result/hash"), orig_hash);
    assert_eq!(uint(&after, "/result/total"), orig_total);
    let (_, line_hash_after) = find_record(&after, "LINE");
    assert_eq!(line_hash_after, line_hash);
}

#[cfg(all(feature = "drawing", feature = "bim"))]
#[test]
fn l1_apply_rolls_back_across_dwg_jww_sxf_and_ifc() {
    let dwg = include_bytes!("../../../../samples/dwg/zumen-layout-r2000.dwg").to_vec();
    let sfc = b"ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('ASSOCIATIVE_DRAUGHTING'));\nENDSEC;\nDATA;\n\
                /*SXF3\n#10 = layer_feature('L1','1')\nSXF3*/\n\
                /*SXF3\n#50 = line_feature('1','1','1','1','0','0','10','0')\nSXF3*/\n\
                /*SXF3\n#60 = drawing_sheet_feature('S','3','1','0','0')\nSXF3*/\n\
                ENDSEC;\nEND-ISO-10303-21;\n"
        .to_vec();
    let ifc = b"ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n\
                FILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n\
                #1=IFCPROJECT('0000000000000000000001',$,'Project',$,$,$,$,$,#10);\n\
                #10=IFCUNITASSIGNMENT((#11));\n\
                #11=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n\
                #80=IFCDOOR('0000000000000000000080',$,'Door',$,$,$,$,'D-1',2100.,$,.DOOR.,$,$);\n\
                ENDSEC;\nEND-ISO-10303-21;\n"
        .to_vec();
    // 最小 JWW を生成
    let dxf = b"0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n\
                0\nSECTION\n2\nENTITIES\n\
                0\nLINE\n5\n2F\n8\n0\n10\n0.0\n20\n0.0\n11\n10.0\n21\n0.0\n\
                0\nENDSEC\n0\nEOF\n";
    let mut make_jww = Session::new(b"").unwrap();
    make_jww.push(b"src.dxf", dxf).unwrap();
    assert_eq!(
        call(&mut make_jww, r#"{"v":1,"op":"open","input":"src.dxf"}"#).0,
        Status::Ok
    );
    assert_eq!(
        call(
            &mut make_jww,
            r#"{"v":1,"op":"convert","doc":"src.dxf","format":"jww","to":"a.jww"}"#
        )
        .0,
        Status::Ok
    );
    let jww = make_jww.take(0).unwrap();

    for (name, bytes, target_kind) in [
        ("r.dwg", dwg.as_slice(), "CIRCLE"),
        ("r.jww", jww.as_slice(), "CDataSen"),
        ("r.sfc", sfc.as_slice(), "line_feature"),
        ("r.ifc", ifc.as_slice(), "IFCDOOR"),
    ] {
        let mut session = Session::new(b"").unwrap();
        session.push(name.as_bytes(), bytes).unwrap();
        assert_eq!(
            call(
                &mut session,
                &format!(r#"{{"v":1,"op":"open","input":"{name}"}}"#)
            )
            .0,
            Status::Ok
        );
        let (st, list) = call(
            &mut session,
            &format!(r#"{{"v":1,"op":"l1_records","doc":"{name}","limit":10000}}"#),
        );
        assert_eq!(st, Status::Ok, "{name}: {list:?}");
        let orig_hash = text(&list, "/result/hash");
        let orig_total = uint(&list, "/result/total");
        let (rec, rec_hash) = find_record(&list, target_kind);

        // 古い文書ハッシュ
        let (st, res) = call(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"v2:00000000000000000000000000000000","edits":[]}}"#
            ),
        );
        assert_eq!(st, Status::Failed, "{name}");
        assert_eq!(text(&res, "/diagnostics/0/code"), "change.document.stale");

        // 古いレコードハッシュ
        let (st, res) = call(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{orig_hash}","edits":[{{"kind":"remove","record":{rec},"hash":"l1:00000000000000000000000000000000"}}]}}"#
            ),
        );
        assert_eq!(st, Status::Failed, "{name}");
        assert_eq!(text(&res, "/diagnostics/0/code"), "l1.record.stale");

        // 範囲外レコード
        let (st, res) = call(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{orig_hash}","edits":[{{"kind":"remove","record":999999,"hash":"l1:00000000000000000000000000000000"}}]}}"#
            ),
        );
        assert_eq!(st, Status::Failed, "{name}");
        assert_eq!(text(&res, "/diagnostics/0/code"), "l1.record.missing");

        // 予算超過（work: 1）
        let (st, res) = call(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{orig_hash}","budget":{{"work":1}},"edits":[{{"kind":"remove","record":{rec},"hash":"{rec_hash}"}}]}}"#
            ),
        );
        assert_eq!(st, Status::Failed, "{name}");
        assert_eq!(text(&res, "/diagnostics/0/code"), "budget.work.exceeded");

        // 中断（zm_cancel）
        let cancelled = CancelToken::new();
        cancelled.cancel();
        let (st, res) = call_with_cancel(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{orig_hash}","edits":[{{"kind":"remove","record":{rec},"hash":"{rec_hash}"}}]}}"#
            ),
            &cancelled,
        );
        assert_eq!(st, Status::Failed, "{name}");
        assert_eq!(text(&res, "/diagnostics/0/code"), "call.request.cancelled");

        // 文書が 1 バイトも変わっていない
        let (st, after) = call(
            &mut session,
            &format!(r#"{{"v":1,"op":"l1_records","doc":"{name}","limit":10000}}"#),
        );
        assert_eq!(st, Status::Ok);
        assert_eq!(text(&after, "/result/hash"), orig_hash, "{name}");
        assert_eq!(uint(&after, "/result/total"), orig_total, "{name}");
    }
}

/// 置き換え・挿入の中身に STEP の区切り（`ENDSEC;`・`DATA;`）を渡すと、レコードの数が合っても断る。断ったあとの
/// 文書は 1 バイトも変わらない。IFC で、ほかから指されたレコードを除くと、開くときと同じ `ifc.reference.missing` を
/// 返す（編集そのものは通す）
#[cfg(all(feature = "drawing", feature = "bim"))]
#[test]
fn l1_apply_keeps_step_sections_and_reports_dangling_ifc_references() {
    let sfc = b"ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('ASSOCIATIVE_DRAUGHTING'));\nENDSEC;\nDATA;\n\
                /*SXF3\n#10 = layer_feature('L1','1')\nSXF3*/\n\
                /*SXF3\n#50 = line_feature('1','1','1','1','0','0','10','0')\nSXF3*/\n\
                /*SXF3\n#60 = drawing_sheet_feature('S','3','1','0','0')\nSXF3*/\n\
                ENDSEC;\nEND-ISO-10303-21;\n"
        .to_vec();
    let ifc = b"ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n\
                FILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n\
                #1=IFCPROJECT('0000000000000000000001',$,'Project',$,$,$,$,$,#10);\n\
                #10=IFCUNITASSIGNMENT((#11));\n\
                #11=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n\
                #50=IFCCUSTOMUNKNOWN('x');\n\
                #80=IFCDOOR('0000000000000000000080',$,'Door',$,$,$,$,'D-1',2100.,$,.DOOR.,$,$);\n\
                ENDSEC;\nEND-ISO-10303-21;\n"
        .to_vec();
    for (name, bytes, target_kind) in [
        ("s.sfc", sfc.as_slice(), "line_feature"),
        ("s.ifc", ifc.as_slice(), "IFCCUSTOMUNKNOWN"),
    ] {
        let mut session = Session::new(b"").unwrap();
        session.push(name.as_bytes(), bytes).unwrap();
        let (st, _) = call(
            &mut session,
            &format!(r#"{{"v":1,"op":"open","input":"{name}"}}"#),
        );
        assert_eq!(st, Status::Ok);
        let records = format!(r#"{{"v":1,"op":"l1_records","doc":"{name}","limit":10000}}"#);
        let (_, list) = call(&mut session, &records);
        let hash = text(&list, "/result/hash");
        let (rec, rec_hash) = find_record(&list, target_kind);
        for edits in [
            format!(
                r#"{{"kind":"replace","record":{rec},"hash":"{rec_hash}","raw_bytes_hex":"{}"}}"#,
                hex_encode(b"ENDSEC;")
            ),
            format!(
                r#"{{"kind":"replace","record":{rec},"hash":"{rec_hash}","raw_bytes_hex":"{}"}}"#,
                hex_encode(b"DATA;")
            ),
            format!(
                r#"{{"kind":"insert","raw_bytes_hex":"{}"}},{{"kind":"insert","raw_bytes_hex":"{}"}}"#,
                hex_encode(b"ENDSEC;"),
                hex_encode(b"DATA;")
            ),
        ] {
            let (st, res) = call(
                &mut session,
                &format!(
                    r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{hash}","edits":[{edits}]}}"#
                ),
            );
            assert_eq!(st, Status::Failed, "{name}: {edits}: {res:?}");
            assert_eq!(text(&res, "/diagnostics/0/code"), "l1.edit.invalid");
            let (_, after) = call(&mut session, &records);
            assert_eq!(text(&after, "/result/hash"), hash, "{name}");
        }
    }

    // #10 は #1 が指す。除くと宙に浮く参照を示し、指されていない #50 を除いても示さない
    let mut session = Session::new(b"").unwrap();
    session.push(b"d.ifc", &ifc).unwrap();
    assert_eq!(
        call(&mut session, r#"{"v":1,"op":"open","input":"d.ifc"}"#).0,
        Status::Ok
    );
    let records = r#"{"v":1,"op":"l1_records","doc":"d.ifc","limit":10000}"#;
    let (_, list) = call(&mut session, records);
    let hash = text(&list, "/result/hash");
    let (rec, rec_hash) = find_record(&list, "IFCCUSTOMUNKNOWN");
    let (st, res) = call(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"l1_apply","doc":"d.ifc","hash":"{hash}","edits":[{{"kind":"remove","record":{rec},"hash":"{rec_hash}"}}]}}"#
        ),
    );
    assert_eq!(st, Status::Ok, "{res:?}");
    assert!(
        array(&res, "/diagnostics")
            .iter()
            .all(|d| d.pointer("/code").and_then(as_str) != Some("ifc.reference.missing")),
        "{res:?}"
    );
    let (_, list) = call(&mut session, records);
    let hash = text(&list, "/result/hash");
    let (rec, rec_hash) = find_record(&list, "IFCUNITASSIGNMENT");
    let (st, res) = call(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"l1_apply","doc":"d.ifc","hash":"{hash}","edits":[{{"kind":"remove","record":{rec},"hash":"{rec_hash}"}}]}}"#
        ),
    );
    assert_eq!(st, Status::Ok, "{res:?}");
    let missing: Vec<_> = array(&res, "/diagnostics")
        .iter()
        .filter(|d| d.pointer("/code").and_then(as_str) == Some("ifc.reference.missing"))
        .collect();
    assert_eq!(missing.len(), 1, "{res:?}");
    assert_eq!(uint(missing[0], "/params/id"), 10, "{res:?}");
}
