//! 表形式（Arrow C Stream Interface・Arrow IPC・TSV）の単体テスト（#938）。

use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits, codes};
use zumen_json::Value;

use super::{
    BoolBuilder, Column, ColumnData, Float64Builder, Table, UInt8Builder, UInt16Builder,
    UInt64Builder, Utf8Builder, bit_is_set, ipc, tsv,
};
use crate::{Session, Status};

const DXF_SAMPLE: &[u8] = b"0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n\
0\nENDSEC\n0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLTYPE\n70\n1\n\
0\nLTYPE\n2\nDASHED\n70\n0\n3\nDashed __ __\n72\n65\n73\n2\n40\n15.0\n49\n10.0\n49\n-5.0\n\
0\nENDTAB\n0\nTABLE\n2\nLAYER\n70\n2\n\
0\nLAYER\n2\n0\n70\n0\n62\n7\n6\nCONTINUOUS\n\
0\nLAYER\n2\nWALL\n70\n0\n62\n1\n6\nDASHED\n\
0\nENDTAB\n0\nTABLE\n2\nSTYLE\n70\n1\n\
0\nSTYLE\n2\nSTANDARD\n70\n0\n40\n2.5\n41\n1.0\n50\n0.0\n71\n0\n42\n2.5\n3\ntxt.shx\n4\n\n\
0\nENDTAB\n0\nTABLE\n2\nDIMSTYLE\n70\n1\n\
0\nDIMSTYLE\n2\nSTANDARD\n70\n0\n40\n1.0\n41\n2.5\n\
0\nENDTAB\n0\nENDSEC\n\
0\nSECTION\n2\nBLOCKS\n0\nBLOCK\n8\n0\n2\nSYM1\n70\n0\n10\n1.0\n20\n2.0\n\
0\nLINE\n8\n0\n10\n0.0\n20\n0.0\n11\n5.0\n21\n0.0\n\
0\nENDBLK\n8\n0\n0\nENDSEC\n\
0\nSECTION\n2\nENTITIES\n\
0\nLINE\n5\n10\n8\nWALL\n10\n1.5\n20\n2.0\n11\n100.0\n21\n50.0\n\
0\nTEXT\n5\n11\n8\n0\n10\n-3.0\n20\n4.0\n40\n2.5\n1\nA\\B\tC\n\
0\nLINE\n5\n12\n8\n0\n67\n1\n10\n10.0\n20\n10.0\n11\n410.0\n21\n287.0\n\
0\nENDSEC\n0\nEOF\n";

#[cfg(feature = "bim")]
const IFC_SAMPLE: &[u8] = b"ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n\
FILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n\
#1=IFCPROJECT('0000000000000000000001',$,'Project',$,$,$,$,$,#10);\n\
#10=IFCUNITASSIGNMENT((#11));\n\
#11=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n\
#20=IFCLOCALPLACEMENT($,#21);\n\
#21=IFCAXIS2PLACEMENT3D(#22,$,$);\n\
#22=IFCCARTESIANPOINT((0.,0.,3000.));\n\
#34=IFCBUILDINGSTOREY('0000000000000000000034',$,'1F',$,$,#20,$,$,.ELEMENT.,3000.);\n\
#40=IFCRELAGGREGATES('0000000000000000000040',$,$,$,#1,(#34));\n\
#60=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000060',$,$,$,(#80),#34);\n\
#61=IFCRELDEFINESBYPROPERTIES('0000000000000000000061',$,$,$,(#80),#62);\n\
#62=IFCPROPERTYSET('0000000000000000000062',$,'Pset_DoorCommon',$,(#63));\n\
#63=IFCPROPERTYSINGLEVALUE('IsExternal',$,IFCBOOLEAN(.T.),$);\n\
#80=IFCDOOR('0000000000000000000080',$,'Door',$,$,$,$,'D-1',2100.,900.,.DOOR.,$,$);\n\
ENDSEC;\nEND-ISO-10303-21;\n";

#[cfg(feature = "pointcloud")]
const PLY_SAMPLE: &[u8] = b"ply\nformat ascii 1.0\nelement vertex 3\n\
property float x\nproperty float y\nproperty float z\n\
property uchar red\nproperty uchar green\nproperty uchar blue\n\
end_header\n1000 2000 1.25 255 0 128\n1001 2002 2.5 0 255 0\n1002 2004 -0.5 10 20 30\n";

#[cfg(feature = "pointcloud")]
const LANDXML_SURFACE: &[u8] = b"<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<LandXML xmlns=\"http://www.landxml.org/schema/LandXML-1.2\" version=\"1.2\">\n\
<CoordinateSystem horizontalDatum=\"JGD2011\" verticalDatum=\"T.P\" horizontalCoordinateSystemName=\"9(X,Y)\"/>\n\
<Surfaces><Surface name=\"Plan\" desc=\"FinishedGrade\"><Definition surfType=\"TIN\">\
<Pnts><P id=\"1\">0 0 0</P><P id=\"2\">0 20 0</P><P id=\"3\">20 20 0</P><P id=\"4\">20 0 0</P></Pnts>\
<Faces><F>1 2 3</F><F>1 3 4</F></Faces></Definition></Surface></Surfaces>\n</LandXML>\n";

#[cfg(feature = "pointcloud")]
const XYZ_DEVIATION: &[u8] = b"1 1 0\n2 2 0.075\n3 3 -0.15\n30 30 0\n";

#[cfg(feature = "pointcloud")]
const EARTHWORK_PROFILE: &[u8] = br#"{
  "edition": "2026-03",
  "format": "0.1",
  "id": "mlit-earthwork",
  "license": "CC-BY-4.0",
  "revision": 1,
  "rules": [
    {
      "check": "surface-elevation",
      "density": 1,
      "each": { "max": 150, "min": -150 },
      "exclude": 0.05,
      "id": "road-excavation-flat",
      "level": "error",
      "mean": { "max": 50, "min": -50 },
      "part": "flat",
      "slope": { "min": 20 },
      "source": { "basis": "chosen", "document": "main", "item": "I-6", "section": "1-2-4-2" },
      "work": "road-excavation"
    }
  ],
  "sources": {
    "main": {
      "checked": "2026-11-01",
      "publisher": "MLIT",
      "title": "Earthwork",
      "url": "https://example.invalid/earthwork",
      "version": "2026-03"
    }
  },
  "title": "Earthwork"
}"#;

fn default_cx<T>(f: impl FnOnce(&mut Cx<'_>) -> T) -> T {
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    f(&mut cx)
}

fn new_session() -> Session {
    Session::new(&[]).unwrap()
}

fn call_json(session: &mut Session, req: &str) -> (Status, Value) {
    let reply = session.call(req.as_bytes(), &CancelToken::new());
    let value = zumen_json::parse(&reply.response).unwrap();
    (reply.status, value)
}

fn as_str(value: &Value) -> Option<&str> {
    match value {
        Value::String(s) => Some(s.as_str()),
        _ => None,
    }
}

fn as_num(value: &Value) -> &str {
    match value {
        Value::Number(n) => n.as_str(),
        other => panic!("expected number, got {other:?}"),
    }
}

fn ptr_str<'a>(value: &'a Value, pointer: &str) -> Option<&'a str> {
    value.pointer(pointer).and_then(as_str)
}

fn ptr_num<'a>(value: &'a Value, pointer: &str) -> &'a str {
    as_num(value.pointer(pointer).unwrap())
}

/// `ZumenRuntime.bas` と同じ規則で TSV を 2 次元のセル配列へ戻す
fn parse_tsv(bytes: &[u8]) -> Vec<Vec<String>> {
    let text = std::str::from_utf8(bytes).expect("TSV must be valid UTF-8");
    assert!(text.ends_with('\n'), "TSV must end with LF");
    let body = text.strip_suffix('\n').unwrap();
    body.split('\n')
        .map(|line| {
            line.split('\t')
                .map(|cell| {
                    let mut out = String::new();
                    let mut chars = cell.chars();
                    while let Some(ch) = chars.next() {
                        if ch == '\\' {
                            match chars.next() {
                                Some('\\') => out.push('\\'),
                                Some('t') => out.push('\t'),
                                Some('n') => out.push('\n'),
                                Some('r') => out.push('\r'),
                                other => panic!("unexpected TSV escape: {other:?}"),
                            }
                        } else {
                            out.push(ch);
                        }
                    }
                    out
                })
                .collect()
        })
        .collect()
}

fn cell_str(table: &Table, col: usize, row: usize) -> Option<String> {
    let column = &table.columns[col];
    if !column.data.is_valid(row) {
        return None;
    }
    Some(match &column.data {
        ColumnData::Utf8 { offsets, data, .. } => {
            let start = offsets[row] as usize;
            let end = offsets[row + 1] as usize;
            std::str::from_utf8(&data[start..end]).unwrap().to_string()
        }
        ColumnData::Bool { values, .. } => bit_is_set(values, row).to_string(),
        ColumnData::UInt64 { values, .. } => values[row].to_string(),
        ColumnData::UInt16 { values, .. } => values[row].to_string(),
        ColumnData::UInt8 { values, .. } => values[row].to_string(),
        ColumnData::Float64 { values, .. } => zumen_json::float_text(values[row]).unwrap(),
    })
}

fn col_index(table: &Table, name: &str) -> usize {
    table
        .columns
        .iter()
        .position(|c| c.name == name)
        .unwrap_or_else(|| panic!("missing column {name}"))
}

fn build_mixed_table(rows: usize) -> Table {
    default_cx(|cx| {
        let mut s = Utf8Builder::new("text", true);
        let mut b = BoolBuilder::new("flag", true);
        let mut u64_col = UInt64Builder::new("id", false);
        let mut u16_col = UInt16Builder::new("intensity", false);
        let mut u8_col = UInt8Builder::new("cls", false);
        let mut f64_col = Float64Builder::new("val", true);

        for i in 0..rows {
            if i == 0 || i == 7 || i == 8 || i == rows.saturating_sub(1) {
                s.push_opt(None, cx).unwrap();
                b.push_opt(None, cx).unwrap();
                f64_col.push_opt(None, cx).unwrap();
            } else {
                let sample = match i % 4 {
                    0 => String::new(),
                    1 => format!("壁\t通り芯\\{i}\n改行\r復帰"),
                    2 => format!("plain-{i}"),
                    _ => "日本語テスト".to_string(),
                };
                s.push(&sample, cx).unwrap();
                b.push(i % 2 == 1, cx).unwrap();
                let float_val = if i == 1 {
                    -0.0
                } else {
                    (i as f64) * 0.25 - 1.5
                };
                f64_col.push(float_val, cx).unwrap();
            }
            u64_col.push(i as u64 * 10 + 1, cx).unwrap();
            u16_col.push((i as u16).saturating_mul(1000), cx).unwrap();
            u8_col.push((i % 251) as u8, cx).unwrap();
        }

        // すべて null の列も混ぜてビットマップ境界を確かめる
        let all_null_u64 = Column {
            name: "all_null".to_string(),
            nullable: true,
            data: ColumnData::UInt64 {
                validity: (rows > 0).then(|| vec![0_u8; rows.div_ceil(8)]),
                values: vec![0_u64; rows],
                null_count: rows,
            },
        };

        Table {
            rows,
            columns: vec![
                s.finish(),
                b.finish(),
                u64_col.finish(),
                u16_col.finish(),
                u8_col.finish(),
                f64_col.finish(),
                all_null_u64,
            ],
        }
    })
}

#[test]
fn ipc_and_tsv_roundtrip_mixed_types_and_empty() {
    for rows in [0, 1, 13] {
        let table = build_mixed_table(rows);
        let ipc_a = default_cx(|cx| ipc::encode(&table, cx)).unwrap();
        let ipc_b = default_cx(|cx| ipc::encode(&table, cx)).unwrap();
        assert_eq!(ipc_a, ipc_b, "Arrow IPC must be deterministic");

        let decoded = ipc::decode(&ipc_a).expect("Arrow IPC must decode cleanly");
        assert_eq!(decoded.rows, table.rows);
        assert_eq!(decoded.columns.len(), table.columns.len());
        for (a, b) in table.columns.iter().zip(&decoded.columns) {
            assert_eq!(a.name, b.name);
            assert_eq!(a.nullable, b.nullable);
            assert_eq!(a.data.data_type(), b.data.data_type());
            assert_eq!(a.data.null_count(), b.data.null_count());
        }
        for row in 0..rows {
            for col in 0..table.columns.len() {
                assert_eq!(cell_str(&table, col, row), cell_str(&decoded, col, row));
            }
        }
        // -0.0 は +0.0 へ正規化される
        if rows > 1 {
            if let ColumnData::Float64 { values, .. } = &decoded.columns[5].data {
                assert_eq!(values[1].to_bits(), 0.0_f64.to_bits());
            } else {
                panic!("expected Float64 column");
            }
        }

        let tsv_bytes = default_cx(|cx| tsv::encode(&table, cx)).unwrap();
        let parsed = parse_tsv(&tsv_bytes);
        assert_eq!(parsed.len(), rows + 1);
        assert_eq!(
            parsed[0],
            vec!["text", "flag", "id", "intensity", "cls", "val", "all_null"]
        );
        for row in 0..rows {
            for (col, actual) in parsed[row + 1].iter().enumerate() {
                let expected = cell_str(&table, col, row).unwrap_or_default();
                assert_eq!(actual, &expected);
            }
        }
    }
}

#[test]
fn ipc_decode_rejects_malformed_inputs() {
    let table = build_mixed_table(3);
    let valid = default_cx(|cx| ipc::encode(&table, cx)).unwrap();
    assert!(ipc::decode(&[]).is_none());
    assert!(ipc::decode(&valid[..4]).is_none());
    assert!(ipc::decode(&valid[..valid.len() - 4]).is_none());
    let mut bad_magic = valid.clone();
    bad_magic[0] = 0;
    assert!(ipc::decode(&bad_magic).is_none());
    let mut trailing = valid;
    trailing.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert!(ipc::decode(&trailing).is_none());
}

#[cfg(not(target_family = "wasm"))]
#[allow(unsafe_code)]
fn read_c_stream(
    mut stream: crate::ffi::ArrowArrayStream,
) -> (Vec<(String, String, i64)>, Option<usize>) {
    use crate::ffi::{ArrowArray, ArrowSchema};
    use core::ffi::CStr;

    let get_schema = stream.get_schema.expect("get_schema must be set");
    let get_next = stream.get_next.expect("get_next must be set");
    let get_last_error = stream.get_last_error.expect("get_last_error must be set");

    let mut schema: ArrowSchema = unsafe { core::mem::zeroed() };
    let rc = unsafe { get_schema(&mut stream, &mut schema) };
    assert_eq!(rc, 0);
    assert!(schema.release.is_some());
    assert_eq!(
        unsafe { CStr::from_ptr(schema.format) }.to_str().unwrap(),
        "+s"
    );

    let mut fields = Vec::with_capacity(schema.n_children as usize);
    for i in 0..(schema.n_children as usize) {
        let child = unsafe { &*(*schema.children.add(i)) };
        let name = unsafe { CStr::from_ptr(child.name) }
            .to_str()
            .unwrap()
            .to_string();
        let fmt = unsafe { CStr::from_ptr(child.format) }
            .to_str()
            .unwrap()
            .to_string();
        fields.push((name, fmt, child.flags));
    }
    let release_schema = schema.release.unwrap();
    unsafe { release_schema(&mut schema) };
    // 冪等な release を確かめる
    assert!(schema.release.is_none());
    unsafe { release_schema(&mut schema) };

    let mut batch: ArrowArray = unsafe { core::mem::zeroed() };
    let rc = unsafe { get_next(&mut stream, &mut batch) };
    assert_eq!(rc, 0);
    let rows = if batch.release.is_some() {
        assert_eq!(batch.n_children as usize, fields.len());
        let len = batch.length as usize;
        let release_array = batch.release.unwrap();
        unsafe { release_array(&mut batch) };
        assert!(batch.release.is_none());
        unsafe { release_array(&mut batch) };

        // 2 回目は終端（release == None）
        let mut eos: ArrowArray = unsafe { core::mem::zeroed() };
        assert_eq!(unsafe { get_next(&mut stream, &mut eos) }, 0);
        assert!(eos.release.is_none());
        Some(len)
    } else {
        None
    };

    assert!(unsafe { get_last_error(&mut stream) }.is_null());
    let release_stream = stream.release.unwrap();
    unsafe { release_stream(&mut stream) };
    assert!(stream.release.is_none());
    unsafe { release_stream(&mut stream) };

    (fields, rows)
}

#[cfg(not(target_family = "wasm"))]
#[test]
#[allow(unsafe_code)]
fn ffi_take_arrow_lifecycle_and_errors() {
    use crate::ffi::{
        ArrowArrayStream, Buf, zm_call, zm_free, zm_push, zm_session_close, zm_session_new,
        zm_take, zm_take_arrow,
    };

    let empty_buf = || Buf {
        ptr: core::ptr::null_mut(),
        len: 0,
    };
    let ok = Status::Ok as i32;
    let invalid = Status::Invalid as i32;

    // NULL 引数は ZM_INVALID
    let mut dummy = ArrowArrayStream::empty();
    assert_eq!(
        unsafe { zm_take_arrow(core::ptr::null_mut(), 0, &mut dummy) },
        invalid
    );

    let mut session = core::ptr::null_mut();
    assert_eq!(
        unsafe { zm_session_new(core::ptr::null(), 0, &mut session) },
        ok
    );
    assert_eq!(
        unsafe { zm_take_arrow(session, 0, core::ptr::null_mut()) },
        invalid
    );
    assert_eq!(unsafe { zm_take_arrow(session, 0, &mut dummy) }, invalid);

    let name = b"a.dxf";
    assert_eq!(
        unsafe {
            zm_push(
                session,
                name.as_ptr(),
                name.len(),
                DXF_SAMPLE.as_ptr(),
                DXF_SAMPLE.len(),
            )
        },
        ok
    );
    let mut reply = empty_buf();
    let open_req = br#"{"v":1,"op":"open","input":"a.dxf"}"#;
    assert_eq!(
        unsafe { zm_call(session, open_req.as_ptr(), open_req.len(), &mut reply) },
        ok
    );
    unsafe { zm_free(&mut reply) };

    // TSV blob に対する zm_take_arrow は ZM_INVALID で、blob を消費しない
    let tsv_req = br#"{"v":1,"op":"entities","doc":"a.dxf","format":"tsv"}"#;
    let mut reply = empty_buf();
    assert_eq!(
        unsafe { zm_call(session, tsv_req.as_ptr(), tsv_req.len(), &mut reply) },
        ok
    );
    unsafe { zm_free(&mut reply) };
    assert_eq!(unsafe { zm_take_arrow(session, 0, &mut dummy) }, invalid);
    let mut tsv_buf = empty_buf();
    assert_eq!(unsafe { zm_take(session, 0, &mut tsv_buf) }, ok);
    assert!(tsv_buf.len > 0);
    unsafe { zm_free(&mut tsv_buf) };

    // 0 行の Arrow ストリーム
    let empty_req = br#"{"v":1,"op":"entities","doc":"a.dxf","offset":99,"format":"arrow"}"#;
    let mut reply = empty_buf();
    assert_eq!(
        unsafe { zm_call(session, empty_req.as_ptr(), empty_req.len(), &mut reply) },
        ok
    );
    unsafe { zm_free(&mut reply) };
    let mut empty_stream = ArrowArrayStream::empty();
    assert_eq!(unsafe { zm_take_arrow(session, 0, &mut empty_stream) }, ok);
    let (fields, rows) = read_c_stream(empty_stream);
    assert_eq!(fields[0].0, "id");
    assert_eq!(rows, None);

    // Arrow blob を取り出したあとにセッションを閉じても、ストリームを安全に読み終えられる
    let arrow_req =
        br#"{"v":1,"op":"entities","doc":"a.dxf","fields":["kind","layer","bbox"],"format":"arrow"}"#;
    let mut reply = empty_buf();
    assert_eq!(
        unsafe { zm_call(session, arrow_req.as_ptr(), arrow_req.len(), &mut reply) },
        ok
    );
    unsafe { zm_free(&mut reply) };

    let mut stream = ArrowArrayStream::empty();
    assert_eq!(unsafe { zm_take_arrow(session, 0, &mut stream) }, ok);
    // 2 回目の take_arrow と zm_take はどちらも ZM_INVALID
    assert_eq!(unsafe { zm_take_arrow(session, 0, &mut dummy) }, invalid);
    let mut took = empty_buf();
    assert_eq!(unsafe { zm_take(session, 0, &mut took) }, invalid);

    unsafe { zm_session_close(session) };

    // セッション終了後も独立した寿命で読み取れる
    let (fields, rows) = read_c_stream(stream);
    assert_eq!(rows, Some(3));
    let names: Vec<&str> = fields.iter().map(|(n, _, _)| n.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "id",
            "kind",
            "layer",
            "bbox_min_x",
            "bbox_min_y",
            "bbox_max_x",
            "bbox_max_y"
        ]
    );
    let fmts: Vec<&str> = fields.iter().map(|(_, f, _)| f.as_str()).collect();
    assert_eq!(fmts, vec!["u", "u", "u", "g", "g", "g", "g"]);
}

#[test]
fn entities_and_tables_match_json_across_arrow_and_tsv() {
    let mut session = new_session();
    session.push(b"a.dxf", DXF_SAMPLE).unwrap();
    let (status, _) = call_json(&mut session, r#"{"v":1,"op":"open","input":"a.dxf"}"#);
    assert_eq!(status, Status::Ok);

    // entities: 全フィールド + ページング
    let fields = r#"["kind","layer","source","bbox","hash","geometry","style","extensions"]"#;
    let (s_json, v_json) = call_json(
        &mut session,
        &format!(r#"{{"v":1,"op":"entities","doc":"a.dxf","fields":{fields},"limit":2}}"#),
    );
    assert_eq!(s_json, Status::Ok);
    let (s_arrow, v_arrow) = call_json(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"entities","doc":"a.dxf","fields":{fields},"limit":2,"format":"arrow"}}"#
        ),
    );
    assert_eq!(s_arrow, Status::Ok);
    assert_eq!(
        v_arrow.pointer("/result/items").unwrap(),
        &Value::Array(vec![])
    );
    assert_eq!(
        v_arrow.pointer("/result/total"),
        v_json.pointer("/result/total")
    );
    assert_eq!(
        v_arrow.pointer("/result/next_offset"),
        v_json.pointer("/result/next_offset")
    );
    assert_eq!(ptr_str(&v_arrow, "/blobs/0/kind"), Some("arrow"));
    let arrow_bytes = session.take(0).expect("arrow blob");
    let table = ipc::decode(&arrow_bytes).expect("valid arrow ipc");
    assert_eq!(table.rows, 2);

    let (s_tsv, v_tsv) = call_json(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"entities","doc":"a.dxf","fields":{fields},"limit":2,"format":"tsv"}}"#
        ),
    );
    assert_eq!(s_tsv, Status::Ok);
    assert_eq!(ptr_str(&v_tsv, "/blobs/0/kind"), Some("tsv"));
    let tsv_rows = parse_tsv(&session.take(0).expect("tsv blob"));
    assert_eq!(tsv_rows.len(), 3);

    let Value::Array(items) = v_json.pointer("/result/items").unwrap() else {
        panic!("expected items array");
    };
    for (row, item) in items.iter().enumerate() {
        assert_eq!(
            cell_str(&table, col_index(&table, "id"), row).as_deref(),
            ptr_str(item, "/id")
        );
        assert_eq!(
            cell_str(&table, col_index(&table, "kind"), row).as_deref(),
            ptr_str(item, "/kind")
        );
        assert_eq!(
            cell_str(&table, col_index(&table, "layer"), row).as_deref(),
            ptr_str(item, "/layer")
        );
        assert_eq!(
            cell_str(&table, col_index(&table, "source_handle"), row).as_deref(),
            ptr_str(item, "/source/handle")
        );
        // TSV もエスケープ解除後に一致する（TEXT の \ と \t を含む）
        for (col, actual) in tsv_rows[row + 1].iter().enumerate() {
            assert_eq!(actual, &cell_str(&table, col, row).unwrap_or_default());
        }
    }

    // tables: 5 つの表の blob を検証
    let (s_t_json, v_t_json) = call_json(&mut session, r#"{"v":1,"op":"tables","doc":"a.dxf"}"#);
    assert_eq!(s_t_json, Status::Ok);
    let (s_t_arrow, v_t_arrow) = call_json(
        &mut session,
        r#"{"v":1,"op":"tables","doc":"a.dxf","format":"arrow"}"#,
    );
    assert_eq!(s_t_arrow, Status::Ok);
    let keys = [
        "layers",
        "line_types",
        "dimension_styles",
        "text_styles",
        "symbols",
    ];
    let mut arrow_tables = Vec::new();
    for (idx, key) in keys.iter().enumerate() {
        assert_eq!(
            v_t_arrow.pointer(&format!("/result/{key}")),
            Some(&Value::Array(vec![]))
        );
        assert_eq!(
            ptr_num(&v_t_arrow, &format!("/result/table_blobs/{key}")),
            idx.to_string()
        );
        assert_eq!(
            ptr_str(&v_t_arrow, &format!("/blobs/{idx}/kind")),
            Some("arrow")
        );
        let bytes = session.take(idx as u32).expect("table arrow blob");
        let tbl = ipc::decode(&bytes).expect("decode table arrow");
        let Value::Array(expected_items) = v_t_json.pointer(&format!("/result/{key}")).unwrap()
        else {
            panic!();
        };
        assert_eq!(
            tbl.rows,
            expected_items.len(),
            "row count mismatch for {key}"
        );
        for (row, item) in expected_items.iter().enumerate() {
            assert_eq!(
                cell_str(&tbl, col_index(&tbl, "id"), row).as_deref(),
                ptr_str(item, "/id")
            );
            assert_eq!(
                cell_str(&tbl, col_index(&tbl, "name"), row).as_deref(),
                ptr_str(item, "/name")
            );
        }
        arrow_tables.push(tbl);
    }

    let (s_t_tsv, _) = call_json(
        &mut session,
        r#"{"v":1,"op":"tables","doc":"a.dxf","format":"tsv"}"#,
    );
    assert_eq!(s_t_tsv, Status::Ok);
    for (idx, tbl) in arrow_tables.iter().enumerate() {
        let parsed = parse_tsv(&session.take(idx as u32).expect("table tsv blob"));
        assert_eq!(parsed.len(), tbl.rows + 1);
        for row in 0..tbl.rows {
            for (col, actual) in parsed[row + 1].iter().enumerate() {
                assert_eq!(actual, &cell_str(tbl, col, row).unwrap_or_default());
            }
        }
    }
}

#[cfg(feature = "bim")]
#[test]
fn building_elements_matches_json_across_arrow_and_tsv() {
    let mut session = new_session();
    session.push(b"a.ifc", IFC_SAMPLE).unwrap();
    let (status, _) = call_json(&mut session, r#"{"v":1,"op":"open","input":"a.ifc"}"#);
    assert_eq!(status, Status::Ok);

    let comps = r#"["identity","class","spatial","parent","placement","properties","joinery"]"#;
    let (s_json, v_json) = call_json(
        &mut session,
        &format!(r#"{{"v":1,"op":"building_elements","doc":"a.ifc","components":{comps}}}"#),
    );
    assert_eq!(s_json, Status::Ok);
    let (s_arrow, v_arrow) = call_json(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"building_elements","doc":"a.ifc","components":{comps},"format":"arrow"}}"#
        ),
    );
    assert_eq!(s_arrow, Status::Ok);
    assert_eq!(
        v_arrow.pointer("/result/elements"),
        Some(&Value::Array(vec![]))
    );
    assert_eq!(
        v_arrow.pointer("/result/total"),
        v_json.pointer("/result/total")
    );
    assert_eq!(ptr_num(&v_arrow, "/result/blob"), "0");
    let table = ipc::decode(&session.take(0).unwrap()).unwrap();

    let (s_tsv, _) = call_json(
        &mut session,
        &format!(
            r#"{{"v":1,"op":"building_elements","doc":"a.ifc","components":{comps},"format":"tsv"}}"#
        ),
    );
    assert_eq!(s_tsv, Status::Ok);
    let tsv_rows = parse_tsv(&session.take(0).unwrap());

    let Value::Array(elements) = v_json.pointer("/result/elements").unwrap() else {
        panic!();
    };
    assert_eq!(table.rows, elements.len());
    assert_eq!(tsv_rows.len(), elements.len() + 1);
    for (row, el) in elements.iter().enumerate() {
        assert_eq!(
            cell_str(&table, col_index(&table, "id"), row).as_deref(),
            ptr_str(el, "/id")
        );
        assert_eq!(
            cell_str(&table, col_index(&table, "hash"), row).as_deref(),
            ptr_str(el, "/hash")
        );
        assert_eq!(
            cell_str(&table, col_index(&table, "identity_name"), row).as_deref(),
            ptr_str(el, "/identity/name")
        );
        assert_eq!(
            cell_str(&table, col_index(&table, "class_name"), row).as_deref(),
            ptr_str(el, "/class/name")
        );
        assert_eq!(
            cell_str(&table, col_index(&table, "parent_target"), row).as_deref(),
            ptr_str(el, "/parent/of/target")
        );
        for (col, actual) in tsv_rows[row + 1].iter().enumerate() {
            assert_eq!(actual, &cell_str(&table, col, row).unwrap_or_default());
        }
    }
}

#[cfg(feature = "pointcloud")]
#[test]
fn pointcloud_and_deviation_match_json_across_arrow_and_tsv() {
    let mut session = new_session();
    session.push(b"a.ply", PLY_SAMPLE).unwrap();
    assert_eq!(
        call_json(&mut session, r#"{"v":1,"op":"open","input":"a.ply"}"#).0,
        Status::Ok
    );

    let (s_json, v_json) = call_json(
        &mut session,
        r#"{"v":1,"op":"pointcloud","doc":"a.ply","limit":3}"#,
    );
    assert_eq!(s_json, Status::Ok);
    let (s_arrow, v_arrow) = call_json(
        &mut session,
        r#"{"v":1,"op":"pointcloud","doc":"a.ply","limit":3,"format":"arrow"}"#,
    );
    assert_eq!(s_arrow, Status::Ok);
    assert_eq!(
        v_arrow.pointer("/result/selected/positions"),
        Some(&Value::Array(vec![]))
    );
    assert_eq!(
        v_arrow.pointer("/result/selected/truncated"),
        v_json.pointer("/result/selected/truncated")
    );
    let pc_table = ipc::decode(&session.take(0).unwrap()).unwrap();
    let Value::Array(positions) = v_json.pointer("/result/selected/positions").unwrap() else {
        panic!();
    };
    let Value::Array(colors) = v_json.pointer("/result/selected/color").unwrap() else {
        panic!();
    };
    assert_eq!(pc_table.rows, positions.len());
    for (row, (pos, rgb)) in positions.iter().zip(colors).enumerate() {
        assert_eq!(
            cell_str(&pc_table, col_index(&pc_table, "northing"), row).unwrap(),
            ptr_num(pos, "/0")
        );
        assert_eq!(
            cell_str(&pc_table, col_index(&pc_table, "easting"), row).unwrap(),
            ptr_num(pos, "/1")
        );
        assert_eq!(
            cell_str(&pc_table, col_index(&pc_table, "height"), row).unwrap(),
            ptr_num(pos, "/2")
        );
        assert_eq!(
            cell_str(&pc_table, col_index(&pc_table, "color_r"), row).unwrap(),
            ptr_num(rgb, "/0")
        );
        assert_eq!(
            cell_str(&pc_table, col_index(&pc_table, "color_g"), row).unwrap(),
            ptr_num(rgb, "/1")
        );
        assert_eq!(
            cell_str(&pc_table, col_index(&pc_table, "color_b"), row).unwrap(),
            ptr_num(rgb, "/2")
        );
    }

    // limit 省略時もスキーマ付きの 0 行表 blob を返す
    let (s_empty, v_empty) = call_json(
        &mut session,
        r#"{"v":1,"op":"pointcloud","doc":"a.ply","format":"tsv"}"#,
    );
    assert_eq!(s_empty, Status::Ok);
    assert!(v_empty.pointer("/result/selected").is_none());
    let empty_tsv = parse_tsv(&session.take(0).unwrap());
    assert_eq!(
        empty_tsv,
        vec![vec![
            "northing", "easting", "height", "color_r", "color_g", "color_b"
        ]]
    );

    // deviation: scene3d との併用を含む
    session.push(b"plan.xml", LANDXML_SURFACE).unwrap();
    session.push(b"d.xyz", XYZ_DEVIATION).unwrap();
    session.push(b"profile.json", EARTHWORK_PROFILE).unwrap();
    assert_eq!(
        call_json(&mut session, r#"{"v":1,"op":"open","input":"plan.xml"}"#).0,
        Status::Ok
    );
    assert_eq!(
        call_json(
            &mut session,
            r#"{"v":1,"op":"open","input":"d.xyz","format":"xyz"}"#
        )
        .0,
        Status::Ok
    );

    let base_dev = r#""v":1,"op":"deviation","doc":"d.xyz","surface":{"doc":"plan.xml","id":"Plan"},"profiles":["profile.json"],"profile":{"id":"mlit-earthwork","edition":"2026-03"},"work":"road-excavation","limit":10"#;
    let (sd_json, vd_json) = call_json(&mut session, &format!("{{{base_dev}}}"));
    assert_eq!(sd_json, Status::Ok);
    let (sd_arrow, vd_arrow) = call_json(
        &mut session,
        &format!(r#"{{{base_dev},"scene3d":{{}},"format":"arrow"}}"#),
    );
    assert_eq!(sd_arrow, Status::Ok);
    assert_eq!(
        vd_arrow.pointer("/result/differences"),
        Some(&Value::Array(vec![]))
    );
    assert_eq!(ptr_num(&vd_arrow, "/result/scene3d/blob"), "0");
    assert_eq!(ptr_num(&vd_arrow, "/result/blob"), "1");
    assert_eq!(ptr_str(&vd_arrow, "/blobs/0/kind"), Some("scene3d"));
    assert_eq!(ptr_str(&vd_arrow, "/blobs/1/kind"), Some("arrow"));
    let scene_bytes = session.take(0).expect("scene3d blob");
    assert!(scene_bytes.starts_with(b"ZMS3"));
    let dev_table = ipc::decode(&session.take(1).expect("deviation arrow blob")).unwrap();

    let (sd_tsv, _) = call_json(&mut session, &format!(r#"{{{base_dev},"format":"tsv"}}"#));
    assert_eq!(sd_tsv, Status::Ok);
    let dev_tsv = parse_tsv(&session.take(0).expect("deviation tsv blob"));

    let Value::Array(diffs) = vd_json.pointer("/result/differences").unwrap() else {
        panic!();
    };
    assert_eq!(dev_table.rows, diffs.len());
    assert_eq!(dev_tsv.len(), diffs.len() + 1);
    for (row, diff) in diffs.iter().enumerate() {
        assert_eq!(
            cell_str(&dev_table, col_index(&dev_table, "index"), row).unwrap(),
            ptr_num(diff, "/index")
        );
        assert_eq!(
            cell_str(&dev_table, col_index(&dev_table, "difference"), row).unwrap(),
            ptr_num(diff, "/difference")
        );
        assert_eq!(
            cell_str(&dev_table, col_index(&dev_table, "rule"), row).as_deref(),
            ptr_str(diff, "/rule")
        );
        for (col, actual) in dev_tsv[row + 1].iter().enumerate() {
            assert_eq!(actual, &cell_str(&dev_table, col, row).unwrap_or_default());
        }
    }
}

#[test]
fn budgets_and_cancellation_leave_no_partial_result_or_blobs() {
    let mut session = new_session();
    session.push(b"a.dxf", DXF_SAMPLE).unwrap();
    assert_eq!(
        call_json(&mut session, r#"{"v":1,"op":"open","input":"a.dxf"}"#).0,
        Status::Ok
    );

    // work・decoded_bytes・elements の各予算超過で部分結果と blob を返さない
    for format in ["arrow", "tsv"] {
        for (budget_json, expected_code) in [
            (r#"{"work":1}"#, codes::BUDGET_WORK_EXCEEDED.name()),
            (
                r#"{"decoded_bytes":16}"#,
                codes::BUDGET_DECODED_BYTES_EXCEEDED.name(),
            ),
            (r#"{"elements":1}"#, codes::BUDGET_ELEMENTS_EXCEEDED.name()),
        ] {
            let req = format!(
                r#"{{"v":1,"op":"entities","doc":"a.dxf","format":"{format}","budget":{budget_json}}}"#
            );
            let (status, value) = call_json(&mut session, &req);
            assert_eq!(status, Status::Failed, "req={req}");
            assert!(value.pointer("/result").is_none());
            assert!(
                value.pointer("/blobs").is_none()
                    || value.pointer("/blobs") == Some(&Value::Array(vec![]))
            );
            let codes_seen: Vec<&str> = match value.pointer("/diagnostics") {
                Some(Value::Array(arr)) => arr.iter().filter_map(|d| ptr_str(d, "/code")).collect(),
                _ => vec![],
            };
            assert!(
                codes_seen.contains(&expected_code),
                "expected {expected_code}, got {codes_seen:?} for req={req}"
            );
            assert!(session.take(0).is_none());
        }

        // tables の途中失敗で 1 つも blob を残さない（原子性）
        let (status, value) = call_json(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"tables","doc":"a.dxf","format":"{format}","budget":{{"decoded_bytes":128}}}}"#
            ),
        );
        assert_eq!(status, Status::Failed);
        assert!(value.pointer("/result").is_none());
        assert!(session.take(0).is_none());

        // 中断でも部分結果と blob を返さない
        let cancel = CancelToken::new();
        cancel.cancel();
        let reply = session.call(
            format!(r#"{{"v":1,"op":"entities","doc":"a.dxf","format":"{format}"}}"#).as_bytes(),
            &cancel,
        );
        assert_eq!(reply.status, Status::Failed);
        let value = zumen_json::parse(&reply.response).unwrap();
        assert!(value.pointer("/result").is_none());
        assert_eq!(
            ptr_str(&value, "/diagnostics/0/code"),
            Some(codes::CALL_REQUEST_CANCELLED.name())
        );
        assert!(session.take(0).is_none());
    }

    // 失敗・中断後もセッションを再利用できる
    let (status, value) = call_json(
        &mut session,
        r#"{"v":1,"op":"entities","doc":"a.dxf","format":"arrow"}"#,
    );
    assert_eq!(status, Status::Ok);
    assert_eq!(ptr_num(&value, "/result/total"), "3");
    assert!(session.take(0).is_some());
}

#[test]
fn tsv_and_ipc_encoders_respect_budget_directly() {
    let table = build_mixed_table(10);
    let mut budget = Budget::new(Limits::default().with(Kind::DecodedBytes, Limit::Finite(32)));
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    assert!(ipc::encode(&table, &mut cx).is_err());

    let mut budget = Budget::new(Limits::default().with(Kind::DecodedBytes, Limit::Finite(32)));
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    assert!(tsv::encode(&table, &mut cx).is_err());

    let mut budget = Budget::new(Limits::default().with(Kind::Work, Limit::Finite(2)));
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    assert!(tsv::encode(&table, &mut cx).is_err());
}

#[cfg(not(target_family = "wasm"))]
#[test]
#[allow(unsafe_code)]
fn c_stream_reads_all_column_buffers_and_handles_nulls_and_empty() {
    use core::ffi::CStr;
    use core::ptr;

    use super::c_stream::{ArrowArray, ArrowSchema, export_stream};

    // 1. 全型（Utf8 / Bool / UInt64 / UInt16 / UInt8 / Float64 / 全 null）の生バッファーをすべて実読取りする
    let table = build_mixed_table(10);
    let mut stream = export_stream(table);
    let get_schema = stream.get_schema.expect("get_schema");
    let get_next = stream.get_next.expect("get_next");
    let get_last_error = stream.get_last_error.expect("get_last_error");
    let release_stream = stream.release.expect("release");

    // NULL 引数の拒否
    let mut schema: ArrowSchema = unsafe { core::mem::zeroed() };
    let mut batch: ArrowArray = unsafe { core::mem::zeroed() };
    assert_ne!(unsafe { get_schema(ptr::null_mut(), &mut schema) }, 0);
    assert_ne!(unsafe { get_schema(&mut stream, ptr::null_mut()) }, 0);
    assert_ne!(unsafe { get_next(ptr::null_mut(), &mut batch) }, 0);
    assert_ne!(unsafe { get_next(&mut stream, ptr::null_mut()) }, 0);
    assert!(unsafe { get_last_error(ptr::null_mut()) }.is_null());
    unsafe { release_stream(ptr::null_mut()) };

    assert_eq!(unsafe { get_schema(&mut stream, &mut schema) }, 0);
    assert_eq!(schema.n_children, 7);
    for i in 0..7usize {
        let child = unsafe { &*(*schema.children.add(i)) };
        assert!(
            !unsafe { CStr::from_ptr(child.name) }
                .to_str()
                .unwrap()
                .is_empty()
        );
        assert!(
            !unsafe { CStr::from_ptr(child.format) }
                .to_str()
                .unwrap()
                .is_empty()
        );
    }

    assert_eq!(unsafe { get_next(&mut stream, &mut batch) }, 0);
    assert_eq!(batch.length, 10);
    assert_eq!(batch.n_buffers, 1);
    assert!(unsafe { *batch.buffers }.is_null());
    assert_eq!(batch.n_children, 7);

    // col 0: Utf8（validity + i32 offsets + u8 data）
    let c0 = unsafe { &*(*batch.children.add(0)) };
    assert_eq!(c0.n_buffers, 3);
    let validity0 = unsafe { core::slice::from_raw_parts((*c0.buffers.add(0)).cast::<u8>(), 2) };
    assert!(!bit_is_set(validity0, 0));
    assert!(bit_is_set(validity0, 1));
    let offsets = unsafe { core::slice::from_raw_parts((*c0.buffers.add(1)).cast::<i32>(), 11) };
    assert_eq!(offsets[0], 0);
    let total_bytes = offsets[10] as usize;
    let utf8_data =
        unsafe { core::slice::from_raw_parts((*c0.buffers.add(2)).cast::<u8>(), total_bytes) };
    let row1 = &utf8_data[offsets[1] as usize..offsets[2] as usize];
    assert!(core::str::from_utf8(row1).unwrap().contains("通り芯"));

    // col 1: Bool（validity + packed values）
    let c1 = unsafe { &*(*batch.children.add(1)) };
    assert_eq!(c1.n_buffers, 2);
    let vals1 = unsafe { core::slice::from_raw_parts((*c1.buffers.add(1)).cast::<u8>(), 2) };
    assert!(bit_is_set(vals1, 1));

    // col 2: UInt64（non-null）
    let c2 = unsafe { &*(*batch.children.add(2)) };
    assert!(unsafe { *c2.buffers.add(0) }.is_null());
    let vals2 = unsafe { core::slice::from_raw_parts((*c2.buffers.add(1)).cast::<u64>(), 10) };
    assert_eq!(vals2[0], 1);
    assert_eq!(vals2[9], 91);

    // col 3: UInt16（non-null）
    let c3 = unsafe { &*(*batch.children.add(3)) };
    assert!(unsafe { *c3.buffers.add(0) }.is_null());
    let vals3 = unsafe { core::slice::from_raw_parts((*c3.buffers.add(1)).cast::<u16>(), 10) };
    assert_eq!(vals3[2], 2000);

    // col 4: UInt8（non-null）
    let c4 = unsafe { &*(*batch.children.add(4)) };
    assert!(unsafe { *c4.buffers.add(0) }.is_null());
    let vals4 = unsafe { core::slice::from_raw_parts((*c4.buffers.add(1)).cast::<u8>(), 10) };
    assert_eq!(vals4[5], 5);

    // col 5: Float64（nullable）
    let c5 = unsafe { &*(*batch.children.add(5)) };
    assert!(!unsafe { *c5.buffers.add(0) }.is_null());
    let vals5 = unsafe { core::slice::from_raw_parts((*c5.buffers.add(1)).cast::<f64>(), 10) };
    assert_eq!(vals5[2], -1.0);

    // col 6: all_null UInt64
    let c6 = unsafe { &*(*batch.children.add(6)) };
    assert_eq!(c6.null_count, 10);
    let validity6 = unsafe { core::slice::from_raw_parts((*c6.buffers.add(0)).cast::<u8>(), 2) };
    assert_eq!(validity6, &[0, 0]);

    let rel_schema = schema.release.unwrap();
    let rel_batch = batch.release.unwrap();
    unsafe {
        rel_schema(&mut schema);
        rel_schema(&mut schema);
        rel_batch(&mut batch);
        rel_batch(&mut batch);
        release_stream(&mut stream);
        release_stream(&mut stream);
    }
    // 解放済みストリームへの呼び出しはエラーを返し、UB にならない
    assert_ne!(unsafe { get_schema(&mut stream, &mut schema) }, 0);
    assert_ne!(unsafe { get_next(&mut stream, &mut batch) }, 0);
    assert!(unsafe { get_last_error(&mut stream) }.is_null());

    // 2. 空データバッファー（空文字列だけの Utf8 列）が 64 バイト整列の番兵ポインターを返すこと
    let empty_text = default_cx(|cx| {
        let mut s = Utf8Builder::new("empty_col", false);
        s.push("", cx).unwrap();
        Table {
            rows: 1,
            columns: vec![s.finish()],
        }
    });
    let mut s2 = export_stream(empty_text);
    let mut b2: ArrowArray = unsafe { core::mem::zeroed() };
    assert_eq!(unsafe { (s2.get_next.unwrap())(&mut s2, &mut b2) }, 0);
    let col0 = unsafe { &*(*b2.children.add(0)) };
    let data_ptr = unsafe { *col0.buffers.add(2) };
    assert!(!data_ptr.is_null());
    assert_eq!(data_ptr.addr() % 64, 0);
    unsafe {
        (b2.release.unwrap())(&mut b2);
        (s2.release.unwrap())(&mut s2);
    }
}
