//! `specs/l1_transact.qnt` のトレースを 5 形式（DXF ASCII・DWG・JWW・SXF SFZ・IFC SPF）の
//! `Session`（`l1_records`・`l1_record`・`l1_apply` と L2 常駐同期）へリプレイする横断 MBT。

use std::collections::BTreeMap;
use std::sync::OnceLock;

use quint_connect::*;
use serde::Deserialize;
use zumen_abi1::{Session, Status};
use zumen_base::{Budget, CancelToken, Cx, Diagnostics};
use zumen_json::Value;

// ── JSON・16 進ヘルパー ──

fn call_with_cancel(session: &mut Session, req: &str, cancel: &CancelToken) -> (Status, Value) {
    let reply = session.call(req.as_bytes(), cancel);
    let val = zumen_json::parse(&reply.response).expect("セッション応答は常に有効な JSON");
    (reply.status, val)
}

fn call(session: &mut Session, req: &str) -> (Status, Value) {
    call_with_cancel(session, req, &CancelToken::new())
}

fn json_str(v: &Value, ptr: &str) -> String {
    match v.pointer(ptr) {
        Some(Value::String(s)) => s.clone(),
        other => panic!("{ptr} の文字列取得に失敗: {other:?}\nfull={v:?}"),
    }
}

fn json_u64(v: &Value, ptr: &str) -> u64 {
    match v.pointer(ptr) {
        Some(Value::Number(n)) => n.to_safe_integer().expect("safe integer") as u64,
        other => panic!("{ptr} の整数取得に失敗: {other:?}\nfull={v:?}"),
    }
}

fn json_bool(v: &Value, ptr: &str) -> bool {
    match v.pointer(ptr) {
        Some(Value::Bool(b)) => *b,
        other => panic!("{ptr} の真偽値取得に失敗: {other:?}\nfull={v:?}"),
    }
}

fn json_f64(v: &Value, ptr: &str) -> f64 {
    match v.pointer(ptr) {
        Some(Value::Number(n)) => n.as_str().parse::<f64>().expect("f64"),
        other => panic!("{ptr} の浮動小数取得に失敗: {other:?}\nfull={v:?}"),
    }
}

fn json_array<'a>(v: &'a Value, ptr: &str) -> &'a [Value] {
    match v.pointer(ptr) {
        Some(Value::Array(items)) => items,
        other => panic!("{ptr} の配列取得に失敗: {other:?}\nfull={v:?}"),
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
            let s = std::str::from_utf8(c).expect("utf8 hex");
            u8::from_str_radix(s, 16).expect("hex byte")
        })
        .collect()
}

fn diag_code(v: &Value) -> String {
    json_str(v, "/diagnostics/0/code")
}

// ── Quint 射影状態 ──

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct SlotSnap {
    alive: bool,
    val_num: i64,
    rec_ver: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct L1TransactState {
    doc_ver: i64,
    slots: Vec<SlotSnap>,
    live_active: bool,
    unknown_intact: bool,
    last_op: String,
    last_ok: bool,
    last_code: String,
    last_shifted: bool,
}

// ── 形式別アダプター ──

/// 各形式固有の L1 編集組み立て・L2 同期・未知原本バイト保持検査を抽象化するトレイト。
trait L1FormatAdapter: Default {
    /// 文書名（`open` / `l1_*` で使う名前）
    fn doc_name(&self) -> &'static str;

    /// 初期ファイル（slot 0: val=10、slot 1: val=20、および保護対象の未知レコードを含む）を構築し、
    /// `Session` に読み込んだ直後の初期バイト列を返す。
    fn init_session(&mut self, session: &mut Session) -> Vec<u8>;

    /// スロット番号（0..）に対応する現在の L1 レコード番号とレコードハッシュを返す。
    fn locate_slot(&self, session: &mut Session, slot: usize) -> (u64, String);

    /// 生きているスロットの実値（`val_num`）を L1 レコードから読み戻す。
    fn read_slot_value(&self, session: &mut Session, slot: usize) -> i64;

    /// 基準要素（slot 0）の値を L2 API（`entities` または `building_elements`）から読み戻す。
    fn read_anchor_l2_value(&self, session: &mut Session) -> i64;

    /// 既存スロットを `new_val` へ置換する L1 edit JSON オブジェクトを作る。
    fn build_replace_edit(
        &self,
        session: &mut Session,
        slot: usize,
        rec: u64,
        rec_hash: &str,
        new_val: i64,
    ) -> String;

    /// 新規スロット `new_slot` を `new_val` で挿入する L1 edit JSON オブジェクトを作る。
    fn build_insert_edit(&mut self, session: &mut Session, new_slot: usize, new_val: i64)
    -> String;

    /// 不正入力によるロールバック検査用の edit JSON オブジェクト（`l1.edit.invalid` となる 1 件）を作る。
    fn build_invalid_edit(&self, session: &mut Session) -> String;

    /// L2 API（`apply` または `building_apply`）で基準要素（slot 0）を編集して常駐文書エンジンを起動する。
    /// `val_num` は変えずスタイルや説明だけを更新し、書き戻しバイト列を返す。
    fn apply_l2_sync(&mut self, session: &mut Session, step_seq: u64) -> Vec<u8>;

    /// 書き戻したバイト列と `Session` 上の L1 レコードに、未知レコード・非対象原本が 1 バイトも変わらず残っているか検査する。
    fn verify_unknown_intact(&self, session: &mut Session, written: &[u8]) -> bool;

    /// 再オープン時に全非対象レコードの完全照合を追加で行う（既定は真）。
    fn verify_all_on_reopen(&self, _session: &mut Session) -> bool {
        true
    }

    /// 削除・挿入後にスロット追跡の内部状態が必要なら更新する（既定は何もしない）。
    fn on_slot_inserted(&mut self, _slot: usize) {}
    fn on_slot_removed(&mut self, _slot: usize) {}
}

// ── 1. DXF (ASCII) アダプター ──

const DXF_SJIS_NIHON: &[u8] = &[0x93, 0xFA, 0x96, 0x7B];
const DXF_UNKNOWN_PROXY: &[u8] =
    b"0\nACAD_PROXY_ENTITY\n5\n99\n8\n0\n90\n498\n91\n500\n310\nDEADBEEF\n1001\nCUSTOM_APP\n1000\nkeep_exact_xdata\n";
const DXF_TRAILING: &[u8] = b";trailing-mbt-comment\n";

#[derive(Default)]
struct DxfAsciiAdapter;

impl DxfAsciiAdapter {
    fn handle_for_slot(slot: usize) -> String {
        format!("{:X}", 0x30 + slot)
    }
}

impl L1FormatAdapter for DxfAsciiAdapter {
    fn doc_name(&self) -> &'static str {
        "mbt.dxf"
    }

    fn init_session(&mut self, session: &mut Session) -> Vec<u8> {
        let mut dxf = Vec::new();
        dxf.extend_from_slice(
            b"0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n9\n$HANDSEED\n5\n200\n0\nENDSEC\n\
              0\nSECTION\n2\nENTITIES\n\
              0\nLINE\n5\n30\n8\n0\n10\n0.0\n20\n0.0\n11\n10.0\n21\n0.0\n\
              0\nLINE\n5\n31\n8\n0\n10\n0.0\n20\n5.0\n11\n20.0\n21\n5.0\n\
              0\nTEXT\n5\n2A\n8\n0\n10\n1.0\n20\n2.0\n40\n2.5\n1\n",
        );
        dxf.extend_from_slice(DXF_SJIS_NIHON);
        dxf.push(b'\n');
        dxf.extend_from_slice(DXF_UNKNOWN_PROXY);
        dxf.extend_from_slice(b"0\nENDSEC\n0\nEOF\n");
        dxf.extend_from_slice(DXF_TRAILING);

        session.push(b"mbt.dxf", &dxf).expect("push dxf");
        let (st, res) = call(session, r#"{"v":1,"op":"open","input":"mbt.dxf"}"#);
        assert_eq!(st, Status::Ok, "dxf open 失敗: {res:?}");
        dxf
    }

    fn locate_slot(&self, session: &mut Session, slot: usize) -> (u64, String) {
        let handle = Self::handle_for_slot(slot);
        let (st, res) = call(
            session,
            &format!(r#"{{"v":1,"op":"l1_records","doc":"mbt.dxf","handle":"{handle}"}}"#),
        );
        assert_eq!(st, Status::Ok, "dxf locate 失敗: {res:?}");
        assert_eq!(json_u64(&res, "/result/total"), 1);
        (
            json_u64(&res, "/result/items/0/record"),
            json_str(&res, "/result/items/0/hash"),
        )
    }

    fn read_slot_value(&self, session: &mut Session, slot: usize) -> i64 {
        let (rec, _) = self.locate_slot(session, slot);
        let (st, detail) = call(
            session,
            &format!(r#"{{"v":1,"op":"l1_record","doc":"mbt.dxf","record":{rec}}}"#),
        );
        assert_eq!(st, Status::Ok, "dxf record 取得失敗: {detail:?}");
        for tag in json_array(&detail, "/result/data/tags") {
            if json_u64(tag, "/code") == 11 {
                let raw = hex_decode(&json_str(tag, "/value_hex"));
                let text = std::str::from_utf8(&raw).expect("ascii float").trim();
                return text.parse::<f64>().expect("f64").round() as i64;
            }
        }
        panic!("LINE の終点 X (code 11) が見つからない: {detail:?}");
    }

    fn read_anchor_l2_value(&self, session: &mut Session) -> i64 {
        let (st, res) = call(
            session,
            r#"{"v":1,"op":"entities","doc":"mbt.dxf","ids":["space/0/h30"],"fields":["geometry"]}"#,
        );
        assert_eq!(st, Status::Ok, "dxf entities 失敗: {res:?}");
        json_f64(&res, "/result/items/0/geometry/end/0").round() as i64
    }

    fn build_replace_edit(
        &self,
        _session: &mut Session,
        slot: usize,
        rec: u64,
        rec_hash: &str,
        new_val: i64,
    ) -> String {
        let handle = Self::handle_for_slot(slot);
        let y = (slot as i64) * 5;
        format!(
            r#"{{"kind":"replace","record":{rec},"hash":"{rec_hash}","dxf_tags":[
                {{"code":0,"value_text":"LINE"}},
                {{"code":5,"value_text":"{handle}"}},
                {{"code":8,"value_text":"0"}},
                {{"code":10,"value_text":"0.0"}},
                {{"code":20,"value_text":"{y}.0"}},
                {{"code":11,"value_text":"{new_val}.0"}},
                {{"code":21,"value_text":"{y}.0"}}
            ]}}"#
        )
    }

    fn build_insert_edit(
        &mut self,
        session: &mut Session,
        new_slot: usize,
        new_val: i64,
    ) -> String {
        // ENTITIES の直後の ENDSEC の手前に挿入する
        let (st, list) = call(
            session,
            r#"{"v":1,"op":"l1_records","doc":"mbt.dxf","section":"ENTITIES","kinds":["ENDSEC"]}"#,
        );
        assert_eq!(st, Status::Ok, "dxf ENDSEC 探索失敗: {list:?}");
        let endsec_rec = json_u64(&list, "/result/items/0/record");
        let handle = Self::handle_for_slot(new_slot);
        let y = (new_slot as i64) * 5;
        format!(
            r#"{{"kind":"insert","before":{endsec_rec},"dxf_tags":[
                {{"code":0,"value_text":"LINE"}},
                {{"code":5,"value_text":"{handle}"}},
                {{"code":8,"value_text":"0"}},
                {{"code":10,"value_text":"0.0"}},
                {{"code":20,"value_text":"{y}.0"}},
                {{"code":11,"value_text":"{new_val}.0"}},
                {{"code":21,"value_text":"{y}.0"}}
            ]}}"#
        )
    }

    fn build_invalid_edit(&self, session: &mut Session) -> String {
        let (st, list) = call(
            session,
            r#"{"v":1,"op":"l1_records","doc":"mbt.dxf","section":"ENTITIES","kinds":["ENDSEC"]}"#,
        );
        assert_eq!(st, Status::Ok);
        let endsec_rec = json_u64(&list, "/result/items/0/record");
        format!(
            r#"{{"kind":"insert","before":{endsec_rec},"raw_bytes_hex":"{}"}}"#,
            hex_encode(b"NOT_A_CODE\nLINE\n")
        )
    }

    fn apply_l2_sync(&mut self, session: &mut Session, step_seq: u64) -> Vec<u8> {
        let (st, ents) = call(
            session,
            r#"{"v":1,"op":"entities","doc":"mbt.dxf","ids":["space/0/h30"],"fields":["hash"]}"#,
        );
        assert_eq!(st, Status::Ok, "dxf entities 失敗: {ents:?}");
        let h = json_str(&ents, "/result/items/0/hash");
        let aci = (step_seq % 6) + 1;
        let (st, res) = call(
            session,
            &format!(
                r#"{{"v":1,"op":"apply","doc":"mbt.dxf","edits":[{{"kind":"restyle","id":"space/0/h30","hash":"{h}","color":{{"aci":{aci}}}}}]}}"#
            ),
        );
        assert_eq!(st, Status::Ok, "dxf L2 apply 失敗: {res:?}");
        session.take(0).expect("dxf L2 blob")
    }

    fn verify_unknown_intact(&self, _session: &mut Session, written: &[u8]) -> bool {
        written
            .windows(DXF_UNKNOWN_PROXY.len())
            .any(|w| w == DXF_UNKNOWN_PROXY)
            && written
                .windows(DXF_SJIS_NIHON.len())
                .any(|w| w == DXF_SJIS_NIHON)
            && written.ends_with(DXF_TRAILING)
    }
}

// ── 2. DWG (R2018) アダプター ──

const SAMPLE_DWG_R2018: &[u8] = include_bytes!("../../../samples/dwg/zumen-layout-r2018.dwg");

struct DwgInitFixture {
    anchor_id: String,
    anchor_handle: String,
    circle_templates: BTreeMap<i64, String>,
    init_bytes: Vec<u8>,
    protected_hashes: Vec<(String, u64, String)>,
    protected_raws: Vec<(String, String)>,
}

fn dwg_init_fixture() -> &'static DwgInitFixture {
    static FIXTURE: OnceLock<DwgInitFixture> = OnceLock::new();
    FIXTURE.get_or_init(|| {
        let mut scratch = Session::new(b"").expect("scratch session");
        scratch.push(b"t.dwg", SAMPLE_DWG_R2018).expect("push dwg");
        assert_eq!(
            call(&mut scratch, r#"{"v":1,"op":"open","input":"t.dwg"}"#).0,
            Status::Ok
        );
        let (st, ents) = call(
            &mut scratch,
            r#"{"v":1,"op":"entities","doc":"t.dwg","place":"space/0","fields":["id","kind","source"]}"#,
        );
        assert_eq!(st, Status::Ok);
        let circle = json_array(&ents, "/result/items")
            .iter()
            .find(|i| json_str(i, "/kind") == "circle")
            .expect("zumen-layout-r2000.dwg に CIRCLE がある");
        let anchor_id = json_str(circle, "/id");
        let anchor_handle = json_str(circle, "/source/handle");

        let mut circle_templates = BTreeMap::new();
        for val in [10i64, 20, 30, 40] {
            let (st, list) = call(
                &mut scratch,
                &format!(
                    r#"{{"v":1,"op":"l1_records","doc":"t.dwg","handle":"{anchor_handle}"}}"#
                ),
            );
            assert_eq!(st, Status::Ok);
            let doc_hash = json_str(&list, "/result/hash");
            let rec = json_u64(&list, "/result/items/0/record");
            let rec_hash = json_str(&list, "/result/items/0/hash");
            let (st, detail) = call(
                &mut scratch,
                &format!(r#"{{"v":1,"op":"l1_record","doc":"t.dwg","record":{rec}}}"#),
            );
            assert_eq!(st, Status::Ok);
            let tags_json = DwgR2018Adapter::build_circle_tags_json(&detail, val);
            let (st, applied) = call(
                &mut scratch,
                &format!(
                    r#"{{"v":1,"op":"l1_apply","doc":"t.dwg","hash":"{doc_hash}","edits":[{{"kind":"replace","record":{rec},"hash":"{rec_hash}","dxf_tags":{tags_json}}}]}}"#
                ),
            );
            assert_eq!(st, Status::Ok, "dwg template 生成失敗: {applied:?}");
            let _ = scratch.take(0);

            let (st, list2) = call(
                &mut scratch,
                &format!(
                    r#"{{"v":1,"op":"l1_records","doc":"t.dwg","handle":"{anchor_handle}"}}"#
                ),
            );
            assert_eq!(st, Status::Ok);
            let rec2 = json_u64(&list2, "/result/items/0/record");
            let (st, detail2) = call(
                &mut scratch,
                &format!(r#"{{"v":1,"op":"l1_record","doc":"t.dwg","record":{rec2}}}"#),
            );
            assert_eq!(st, Status::Ok);
            circle_templates.insert(val, json_str(&detail2, "/result/data/object_data_hex"));
        }

        let mut init_sess = Session::new(b"").expect("init dwg session");
        init_sess
            .push(b"mbt.dwg", SAMPLE_DWG_R2018)
            .expect("push dwg");
        assert_eq!(
            call(&mut init_sess, r#"{"v":1,"op":"open","input":"mbt.dwg"}"#).0,
            Status::Ok
        );
        let (st, list) = call(
            &mut init_sess,
            &format!(
                r#"{{"v":1,"op":"l1_records","doc":"mbt.dwg","handle":"{anchor_handle}"}}"#
            ),
        );
        assert_eq!(st, Status::Ok);
        let doc_hash = json_str(&list, "/result/hash");
        let rec = json_u64(&list, "/result/items/0/record");
        let rec_hash = json_str(&list, "/result/items/0/hash");
        let (st, detail) = call(
            &mut init_sess,
            &format!(r#"{{"v":1,"op":"l1_record","doc":"mbt.dwg","record":{rec}}}"#),
        );
        assert_eq!(st, Status::Ok);
        let tags10 = DwgR2018Adapter::build_circle_tags_json(&detail, 10);
        let body20 = circle_templates.get(&20).expect("template 20");
        let (st, init_applied) = call(
            &mut init_sess,
            &format!(
                r#"{{
                  "v":1,"op":"l1_apply","doc":"mbt.dwg","hash":"{doc_hash}",
                  "edits":[
                    {{"kind":"replace","record":{rec},"hash":"{rec_hash}","dxf_tags":{tags10}}},
                    {{"kind":"insert","handle":"FF01","body_hex":"{body20}"}}
                  ]
                }}"#
            ),
        );
        assert_eq!(st, Status::Ok, "dwg 初期構成失敗: {init_applied:?}");
        let init_bytes = init_sess.take(0).expect("dwg init blob");

        let (st, all) = call(
            &mut init_sess,
            r#"{"v":1,"op":"l1_records","doc":"mbt.dwg","limit":10000}"#,
        );
        assert_eq!(st, Status::Ok);
        let mut protected_hashes = Vec::new();
        let mut protected_raws = Vec::new();
        for item in json_array(&all, "/result/items") {
            let handle = json_str(item, "/key/handle");
            if handle == anchor_handle || handle == "FF01" {
                continue;
            }
            let size = json_u64(item, "/size");
            let hash = json_str(item, "/hash");
            protected_hashes.push((handle.clone(), size, hash));
            if protected_raws.len() < 4 {
                let rec = json_u64(item, "/record");
                let (st, d) = call(
                    &mut init_sess,
                    &format!(r#"{{"v":1,"op":"l1_record","doc":"mbt.dwg","record":{rec}}}"#),
                );
                assert_eq!(st, Status::Ok);
                protected_raws.push((handle, json_str(&d, "/result/raw_bytes")));
            }
        }
        assert!(
            protected_hashes.len() >= 10,
            "保護対象の非対象 DWG オブジェクトが存在する"
        );
        DwgInitFixture {
            anchor_id,
            anchor_handle,
            circle_templates,
            init_bytes,
            protected_hashes,
            protected_raws,
        }
    })
}

#[derive(Default)]
struct DwgR2018Adapter {
    slot_handles: Vec<String>,
}

impl DwgR2018Adapter {
    fn build_circle_tags_json(detail: &Value, new_radius: i64) -> String {
        let mut writer = zumen_json::Writer::new();
        writer.begin_array();
        for tag in json_array(detail, "/result/data/tags") {
            let code = json_u64(tag, "/code") as i64;
            writer.begin_object();
            writer.key("code");
            writer.int(code);
            if code == 40 {
                writer.key("value_text");
                writer.string(&format!("{new_radius}.0"));
            } else {
                writer.key("value_hex");
                writer.string(&json_str(tag, "/value_hex"));
            }
            writer.end_object();
        }
        writer.end_array();
        String::from_utf8(writer.into_bytes()).expect("utf8 json")
    }

    fn locate_handle(session: &mut Session, handle: &str) -> (u64, String) {
        let (st, res) = call(
            session,
            &format!(r#"{{"v":1,"op":"l1_records","doc":"mbt.dwg","handle":"{handle}"}}"#),
        );
        assert_eq!(st, Status::Ok, "dwg handle {handle} 探索失敗: {res:?}");
        assert_eq!(json_u64(&res, "/result/total"), 1);
        (
            json_u64(&res, "/result/items/0/record"),
            json_str(&res, "/result/items/0/hash"),
        )
    }
}

impl L1FormatAdapter for DwgR2018Adapter {
    fn doc_name(&self) -> &'static str {
        "mbt.dwg"
    }

    fn init_session(&mut self, session: &mut Session) -> Vec<u8> {
        let fx = dwg_init_fixture();
        session.push(b"mbt.dwg", &fx.init_bytes).expect("push dwg");
        assert_eq!(
            call(session, r#"{"v":1,"op":"open","input":"mbt.dwg"}"#).0,
            Status::Ok
        );
        self.slot_handles = vec![fx.anchor_handle.clone(), "FF01".to_owned()];
        fx.init_bytes.clone()
    }

    fn locate_slot(&self, session: &mut Session, slot: usize) -> (u64, String) {
        let handle = &self.slot_handles[slot];
        Self::locate_handle(session, handle)
    }

    fn read_slot_value(&self, session: &mut Session, slot: usize) -> i64 {
        let fx = dwg_init_fixture();
        let (rec, _) = self.locate_slot(session, slot);
        let (st, detail) = call(
            session,
            &format!(r#"{{"v":1,"op":"l1_record","doc":"mbt.dwg","record":{rec}}}"#),
        );
        assert_eq!(st, Status::Ok);
        if slot == 0 {
            for tag in json_array(&detail, "/result/data/tags") {
                if json_u64(tag, "/code") == 40 {
                    let raw = hex_decode(&json_str(tag, "/value_hex"));
                    let text = std::str::from_utf8(&raw).expect("ascii float").trim();
                    return text.parse::<f64>().expect("f64").round() as i64;
                }
            }
            panic!("DWG CIRCLE の半径 (code 40) が見つからない: {detail:?}");
        }
        let body = json_str(&detail, "/result/data/object_data_hex");
        for (&val, tmpl) in &fx.circle_templates {
            if *tmpl == body {
                return val;
            }
        }
        panic!("DWG slot {slot} の body がテンプレートに一致しない");
    }

    fn read_anchor_l2_value(&self, session: &mut Session) -> i64 {
        let fx = dwg_init_fixture();
        let (st, res) = call(
            session,
            &format!(
                r#"{{"v":1,"op":"entities","doc":"mbt.dwg","ids":["{}"],"fields":["geometry"]}}"#,
                fx.anchor_id
            ),
        );
        assert_eq!(st, Status::Ok, "dwg entities 失敗: {res:?}");
        json_f64(&res, "/result/items/0/geometry/radius").round() as i64
    }

    fn build_replace_edit(
        &self,
        session: &mut Session,
        slot: usize,
        rec: u64,
        rec_hash: &str,
        new_val: i64,
    ) -> String {
        let fx = dwg_init_fixture();
        if slot == 0 {
            let (st, detail) = call(
                session,
                &format!(r#"{{"v":1,"op":"l1_record","doc":"mbt.dwg","record":{rec}}}"#),
            );
            assert_eq!(st, Status::Ok);
            let tags_json = Self::build_circle_tags_json(&detail, new_val);
            format!(
                r#"{{"kind":"replace","record":{rec},"hash":"{rec_hash}","dxf_tags":{tags_json}}}"#
            )
        } else {
            let body = fx.circle_templates.get(&new_val).expect("template");
            format!(
                r#"{{"kind":"replace","record":{rec},"hash":"{rec_hash}","body_hex":"{body}"}}"#
            )
        }
    }

    fn build_insert_edit(
        &mut self,
        _session: &mut Session,
        new_slot: usize,
        new_val: i64,
    ) -> String {
        let fx = dwg_init_fixture();
        let handle = format!("FF{:02X}", new_slot);
        if self.slot_handles.len() == new_slot {
            self.slot_handles.push(handle.clone());
        } else {
            self.slot_handles[new_slot] = handle.clone();
        }
        let body = fx.circle_templates.get(&new_val).expect("template");
        format!(r#"{{"kind":"insert","handle":"{handle}","body_hex":"{body}"}}"#)
    }

    fn build_invalid_edit(&self, _session: &mut Session) -> String {
        let fx = dwg_init_fixture();
        let body = fx.circle_templates.get(&10).expect("template 10");
        format!(
            r#"{{"kind":"insert","handle":"{}","body_hex":"{body}"}}"#,
            fx.anchor_handle
        )
    }

    fn apply_l2_sync(&mut self, session: &mut Session, step_seq: u64) -> Vec<u8> {
        let fx = dwg_init_fixture();
        let (st, ents) = call(
            session,
            &format!(
                r#"{{"v":1,"op":"entities","doc":"mbt.dwg","ids":["{}"],"fields":["hash"]}}"#,
                fx.anchor_id
            ),
        );
        assert_eq!(st, Status::Ok, "dwg entities 失敗: {ents:?}");
        let h = json_str(&ents, "/result/items/0/hash");
        let aci = (step_seq % 6) + 1;
        let (st, res) = call(
            session,
            &format!(
                r#"{{"v":1,"op":"apply","doc":"mbt.dwg","edits":[{{"kind":"restyle","id":"{}","hash":"{h}","color":{{"aci":{aci}}}}}]}}"#,
                fx.anchor_id
            ),
        );
        assert_eq!(st, Status::Ok, "dwg L2 apply 失敗: {res:?}");
        session.take(0).expect("dwg L2 blob")
    }

    fn verify_unknown_intact(&self, session: &mut Session, _written: &[u8]) -> bool {
        let fx = dwg_init_fixture();
        // 毎ステップでは代表非対象オブジェクトの原本バイト（MS..CRC）が 1 バイトも変わらないことを確かめる
        for (handle, raw_before) in &fx.protected_raws {
            let (st, list) = call(
                session,
                &format!(r#"{{"v":1,"op":"l1_records","doc":"mbt.dwg","handle":"{handle}"}}"#),
            );
            if st != Status::Ok || json_u64(&list, "/result/total") != 1 {
                return false;
            }
            let rec = json_u64(&list, "/result/items/0/record");
            let (st, d) = call(
                session,
                &format!(r#"{{"v":1,"op":"l1_record","doc":"mbt.dwg","record":{rec}}}"#),
            );
            if st != Status::Ok || json_str(&d, "/result/raw_bytes") != *raw_before {
                return false;
            }
        }
        true
    }

    fn verify_all_on_reopen(&self, session: &mut Session) -> bool {
        let fx = dwg_init_fixture();
        let (st, all) = call(
            session,
            r#"{"v":1,"op":"l1_records","doc":"mbt.dwg","limit":10000}"#,
        );
        if st != Status::Ok {
            return false;
        }
        let items = json_array(&all, "/result/items");
        for (handle, size_before, hash_before) in &fx.protected_hashes {
            let Some(found) = items.iter().find(|i| {
                i.pointer("/key/handle").and_then(|v| match v {
                    Value::String(s) => Some(s.as_str()),
                    _ => None,
                }) == Some(handle.as_str())
            }) else {
                return false;
            };
            if json_u64(found, "/size") != *size_before || json_str(found, "/hash") != *hash_before
            {
                return false;
            }
        }
        true
    }
}

// ── 3. JWW アダプター ──

const JWW_UNKNOWN_TRAILER: &[u8] = b"\xDE\xAD\xBE\xEFUNKNOWN_JWW_TRAILER_MBT";

#[derive(Default)]
struct JwwAdapter {
    /// 各生きているスロットが JWW の entities 配列の何番目に並んでいるか（削除で詰まり、挿入で末尾に増える）
    alive_order: Vec<usize>,
    /// `CDataSen` の基準本体バイト列
    sen_body_template: Vec<u8>,
}

impl JwwAdapter {
    fn sen_body_with_x2(&self, x2: i64) -> String {
        let mut body = self.sen_body_template.clone();
        let x2_off = body.len() - 16;
        body[x2_off..x2_off + 8].copy_from_slice(&(x2 as f64).to_le_bytes());
        hex_encode(&body)
    }

    fn read_x2_from_body_hex(body_hex: &str) -> i64 {
        let body = hex_decode(body_hex);
        let x2_off = body.len() - 16;
        let x2 = f64::from_le_bytes(body[x2_off..x2_off + 8].try_into().expect("8 bytes"));
        x2.round() as i64
    }
}

impl L1FormatAdapter for JwwAdapter {
    fn doc_name(&self) -> &'static str {
        "mbt.jww"
    }

    fn init_session(&mut self, session: &mut Session) -> Vec<u8> {
        let dxf =
            b"0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n\
                    0\nSECTION\n2\nENTITIES\n\
                    0\nLINE\n5\n2F\n8\n0\n10\n0.0\n20\n0.0\n11\n10.0\n21\n0.0\n\
                    0\nLINE\n5\n30\n8\n0\n10\n0.0\n20\n5.0\n11\n20.0\n21\n5.0\n\
                    0\nENDSEC\n0\nEOF\n";
        let mut make = Session::new(b"").expect("make jww session");
        make.push(b"src.dxf", dxf).expect("push dxf");
        assert_eq!(
            call(&mut make, r#"{"v":1,"op":"open","input":"src.dxf"}"#).0,
            Status::Ok
        );
        assert_eq!(
            call(
                &mut make,
                r#"{"v":1,"op":"convert","doc":"src.dxf","format":"jww","to":"a.jww"}"#
            )
            .0,
            Status::Ok
        );
        let mut jww = make.take(0).expect("jww blob");
        jww.extend_from_slice(JWW_UNKNOWN_TRAILER);

        session.push(b"mbt.jww", &jww).expect("push jww");
        assert_eq!(
            call(session, r#"{"v":1,"op":"open","input":"mbt.jww"}"#).0,
            Status::Ok
        );

        let (st, list) = call(
            session,
            r#"{"v":1,"op":"l1_records","doc":"mbt.jww","section":"entities"}"#,
        );
        assert_eq!(st, Status::Ok);
        assert_eq!(json_u64(&list, "/result/total"), 2);
        let rec0 = json_u64(&list, "/result/items/0/record");
        let (st, detail) = call(
            session,
            &format!(r#"{{"v":1,"op":"l1_record","doc":"mbt.jww","record":{rec0}}}"#),
        );
        assert_eq!(st, Status::Ok);
        self.sen_body_template = hex_decode(&json_str(&detail, "/result/data/body_hex"));
        self.alive_order = vec![0, 1];
        jww
    }

    fn locate_slot(&self, session: &mut Session, slot: usize) -> (u64, String) {
        let pos = self
            .alive_order
            .iter()
            .position(|&s| s == slot)
            .expect("alive slot in JWW");
        let (st, list) = call(
            session,
            r#"{"v":1,"op":"l1_records","doc":"mbt.jww","section":"entities"}"#,
        );
        assert_eq!(st, Status::Ok);
        let items = json_array(&list, "/result/items");
        (
            json_u64(&items[pos], "/record"),
            json_str(&items[pos], "/hash"),
        )
    }

    fn read_slot_value(&self, session: &mut Session, slot: usize) -> i64 {
        let (rec, _) = self.locate_slot(session, slot);
        let (st, detail) = call(
            session,
            &format!(r#"{{"v":1,"op":"l1_record","doc":"mbt.jww","record":{rec}}}"#),
        );
        assert_eq!(st, Status::Ok);
        Self::read_x2_from_body_hex(&json_str(&detail, "/result/data/body_hex"))
    }

    fn read_anchor_l2_value(&self, session: &mut Session) -> i64 {
        let (st, ents) = call(
            session,
            r#"{"v":1,"op":"entities","doc":"mbt.jww","fields":["geometry"]}"#,
        );
        assert_eq!(st, Status::Ok);
        json_f64(&ents, "/result/items/0/geometry/end/0").round() as i64
    }

    fn build_replace_edit(
        &self,
        _session: &mut Session,
        _slot: usize,
        rec: u64,
        rec_hash: &str,
        new_val: i64,
    ) -> String {
        let body_hex = self.sen_body_with_x2(new_val);
        format!(
            r#"{{"kind":"replace","record":{rec},"hash":"{rec_hash}","body_hex":"{body_hex}"}}"#
        )
    }

    fn build_insert_edit(
        &mut self,
        _session: &mut Session,
        _new_slot: usize,
        new_val: i64,
    ) -> String {
        let body_hex = self.sen_body_with_x2(new_val);
        format!(r#"{{"kind":"insert","class_name":"CDataSen","body_hex":"{body_hex}"}}"#)
    }

    fn build_invalid_edit(&self, _session: &mut Session) -> String {
        let body_hex = self.sen_body_with_x2(10);
        format!(r#"{{"kind":"insert","class_name":"","body_hex":"{body_hex}"}}"#)
    }

    fn apply_l2_sync(&mut self, session: &mut Session, step_seq: u64) -> Vec<u8> {
        let (st, ents) = call(
            session,
            r#"{"v":1,"op":"entities","doc":"mbt.jww","fields":["id","hash"]}"#,
        );
        assert_eq!(st, Status::Ok);
        let id = json_str(&ents, "/result/items/0/id");
        let h = json_str(&ents, "/result/items/0/hash");
        let pen = (step_seq % 7) + 1;
        let (st, res) = call(
            session,
            &format!(
                r#"{{"v":1,"op":"apply","doc":"mbt.jww","edits":[{{"kind":"restyle","id":"{id}","hash":"{h}","color":{{"jww":{pen}}}}}]}}"#
            ),
        );
        assert_eq!(st, Status::Ok, "jww L2 apply 失敗: {res:?}");
        session.take(0).expect("jww L2 blob")
    }

    fn verify_unknown_intact(&self, _session: &mut Session, written: &[u8]) -> bool {
        written.ends_with(JWW_UNKNOWN_TRAILER)
    }

    fn on_slot_inserted(&mut self, slot: usize) {
        self.alive_order.push(slot);
    }

    fn on_slot_removed(&mut self, slot: usize) {
        self.alive_order.retain(|&s| s != slot);
    }
}

// ── 4. SXF (SFZ + SAF + SFC) アダプター ──

const SXF_SJIS_LAYER: &[u8] = &[0x90, 0x7D, 0x96, 0xCA]; // "図面" in Shift_JIS
const SXF_UNKNOWN_FEATURE: &[u8] =
    b"/*SXF3\n#999 = custom_unknown_feature(\\'raw_keep\\',123)\nSXF3*/";
const SXF_COMMENT: &[u8] = b"/* keep-sxf-mbt-comment */";
const SXF_SAF_BYTES: &[u8] = b"keep-saf-exact-mbt";

#[derive(Default)]
struct SxfSfzAdapter;

impl SxfSfzAdapter {
    fn instance_for_slot(slot: usize) -> u64 {
        50 + slot as u64
    }

    fn step_line_json(inst: u64, x2: i64, y: i64) -> String {
        format!(
            r#"{{
              "instance":"{inst}",
              "sfc_marker":"/*SXF3",
              "parts":[{{
                "name":"line_feature",
                "args":[
                  {{"kind":"text","raw_text":"1"}},
                  {{"kind":"text","raw_text":"1"}},
                  {{"kind":"text","raw_text":"1"}},
                  {{"kind":"text","raw_text":"1"}},
                  {{"kind":"text","raw_text":"0"}},
                  {{"kind":"text","raw_text":"{y}"}},
                  {{"kind":"text","raw_text":"{x2}"}},
                  {{"kind":"text","raw_text":"{y}"}}
                ]
              }}]
            }}"#
        )
    }
}

impl L1FormatAdapter for SxfSfzAdapter {
    fn doc_name(&self) -> &'static str {
        "mbt.sfz"
    }

    fn init_session(&mut self, session: &mut Session) -> Vec<u8> {
        let mut sfc = Vec::new();
        sfc.extend_from_slice(
            b"ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('ASSOCIATIVE_DRAUGHTING'));\nENDSEC;\nDATA;\n",
        );
        sfc.extend_from_slice(SXF_COMMENT);
        sfc.extend_from_slice(b"\n/*SXF3\n#10 = layer_feature(\\'");
        sfc.extend_from_slice(SXF_SJIS_LAYER);
        sfc.extend_from_slice(b"\\','1')\nSXF3*/\n");
        sfc.extend_from_slice(SXF_UNKNOWN_FEATURE);
        sfc.extend_from_slice(
            b"\n/*SXF3\n#50 = line_feature('1','1','1','1','0','0','10','0')\nSXF3*/\n\
              /*SXF3\n#51 = line_feature('1','1','1','1','0','5','20','5')\nSXF3*/\n\
              /*SXF3\n#60 = drawing_sheet_feature(\\'S\\','3','1','0','0')\nSXF3*/\n\
              ENDSEC;\nEND-ISO-10303-21;\n",
        );
        let sfz = zumen_zip::write(&[("ATTR/A.SAF", SXF_SAF_BYTES), ("DRAW.SFC", sfc.as_slice())])
            .expect("write sfz");

        session.push(b"mbt.sfz", &sfz).expect("push sfz");
        assert_eq!(
            call(session, r#"{"v":1,"op":"open","input":"mbt.sfz"}"#).0,
            Status::Ok
        );
        sfz
    }

    fn locate_slot(&self, session: &mut Session, slot: usize) -> (u64, String) {
        let inst = Self::instance_for_slot(slot);
        let (st, res) = call(
            session,
            &format!(r#"{{"v":1,"op":"l1_records","doc":"mbt.sfz","instance":"{inst}"}}"#),
        );
        assert_eq!(st, Status::Ok, "sxf locate 失敗: {res:?}");
        assert_eq!(json_u64(&res, "/result/total"), 1);
        (
            json_u64(&res, "/result/items/0/record"),
            json_str(&res, "/result/items/0/hash"),
        )
    }

    fn read_slot_value(&self, session: &mut Session, slot: usize) -> i64 {
        let (rec, _) = self.locate_slot(session, slot);
        let (st, detail) = call(
            session,
            &format!(r#"{{"v":1,"op":"l1_record","doc":"mbt.sfz","record":{rec}}}"#),
        );
        assert_eq!(st, Status::Ok);
        let x2_str = json_str(&detail, "/result/data/parts/0/args/6/raw_text");
        x2_str.parse::<f64>().expect("f64").round() as i64
    }

    fn read_anchor_l2_value(&self, session: &mut Session) -> i64 {
        let (st, ents) = call(
            session,
            r#"{"v":1,"op":"entities","doc":"mbt.sfz","fields":["id","geometry"]}"#,
        );
        assert_eq!(st, Status::Ok);
        let anchor = json_array(&ents, "/result/items")
            .iter()
            .find(|i| json_str(i, "/id").ends_with("/i50"))
            .expect("i50 line");
        json_f64(anchor, "/geometry/end/0").round() as i64
    }

    fn build_replace_edit(
        &self,
        _session: &mut Session,
        slot: usize,
        rec: u64,
        rec_hash: &str,
        new_val: i64,
    ) -> String {
        let inst = Self::instance_for_slot(slot);
        let step = Self::step_line_json(inst, new_val, (slot as i64) * 5);
        format!(r#"{{"kind":"replace","record":{rec},"hash":"{rec_hash}","step":{step}}}"#)
    }

    fn build_insert_edit(
        &mut self,
        _session: &mut Session,
        new_slot: usize,
        new_val: i64,
    ) -> String {
        let inst = Self::instance_for_slot(new_slot);
        let step = Self::step_line_json(inst, new_val, (new_slot as i64) * 5);
        format!(r#"{{"kind":"insert","step":{step}}}"#)
    }

    fn build_invalid_edit(&self, _session: &mut Session) -> String {
        // 空の生バイト列 -> empty_raw_bytes -> l1.edit.invalid
        r#"{"kind":"insert","raw_bytes_hex":""}"#.to_owned()
    }

    fn apply_l2_sync(&mut self, session: &mut Session, step_seq: u64) -> Vec<u8> {
        let (st, ents) = call(
            session,
            r#"{"v":1,"op":"entities","doc":"mbt.sfz","fields":["id","hash"]}"#,
        );
        assert_eq!(st, Status::Ok);
        let anchor = json_array(&ents, "/result/items")
            .iter()
            .find(|i| json_str(i, "/id").ends_with("/i50"))
            .expect("i50 line");
        let id = json_str(anchor, "/id");
        let h = json_str(anchor, "/hash");
        let color = (step_seq % 7) + 1;
        let (st, res) = call(
            session,
            &format!(
                r#"{{"v":1,"op":"apply","doc":"mbt.sfz","edits":[{{"kind":"restyle","id":"{id}","hash":"{h}","color":{{"sxf":{color}}}}}]}}"#
            ),
        );
        assert_eq!(st, Status::Ok, "sxf L2 apply 失敗: {res:?}");
        session.take(0).expect("sxf L2 blob")
    }

    fn verify_unknown_intact(&self, _session: &mut Session, written: &[u8]) -> bool {
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        let Ok(archive) = zumen_zip::read(written, &mut cx) else {
            return false;
        };
        let Some(saf_entry) = archive.find("ATTR/A.SAF") else {
            return false;
        };
        let Ok(saf) = archive.extract(saf_entry, &mut cx) else {
            return false;
        };
        if saf != SXF_SAF_BYTES {
            return false;
        }
        let Some(sfc_entry) = archive.find("DRAW.SFC") else {
            return false;
        };
        let Ok(sfc) = archive.extract(sfc_entry, &mut cx) else {
            return false;
        };
        sfc.windows(SXF_UNKNOWN_FEATURE.len())
            .any(|w| w == SXF_UNKNOWN_FEATURE)
            && sfc.windows(SXF_COMMENT.len()).any(|w| w == SXF_COMMENT)
            && sfc
                .windows(SXF_SJIS_LAYER.len())
                .any(|w| w == SXF_SJIS_LAYER)
    }
}

// ── 5. IFC (IFC4 SPF) アダプター ──

const IFC_UNKNOWN_ENTITY: &[u8] = b"#999=IFCCUSTOMUNKNOWN('keep_exact_ifc_mbt',42,(1.,2.));";
const IFC_COMMENT: &[u8] = b"/* keep-ifc-mbt-comment */";

#[derive(Default)]
struct IfcSpfAdapter;

impl IfcSpfAdapter {
    fn instance_for_slot(slot: usize) -> u64 {
        80 + slot as u64
    }

    fn guid_for_slot(slot: usize) -> String {
        format!("00000000000000000000{:02}", 80 + slot)
    }

    fn step_door_json(slot: usize, val_num: i64) -> String {
        let inst = Self::instance_for_slot(slot);
        let guid = Self::guid_for_slot(slot);
        format!(
            r#"{{
              "instance":"{inst}",
              "parts":[{{
                "name":"IFCDOOR",
                "args":[
                  {{"kind":"text","raw_text":"{guid}"}},
                  {{"kind":"null"}},
                  {{"kind":"text","raw_text":"Door-{slot}"}},
                  {{"kind":"null"}},
                  {{"kind":"null"}},
                  {{"kind":"null"}},
                  {{"kind":"null"}},
                  {{"kind":"text","raw_text":"D-{val_num}"}},
                  {{"kind":"number","raw":"2100."}},
                  {{"kind":"null"}},
                  {{"kind":"enum","value":"DOOR"}},
                  {{"kind":"null"}},
                  {{"kind":"null"}}
                ]
              }}]
            }}"#
        )
    }
}

impl L1FormatAdapter for IfcSpfAdapter {
    fn doc_name(&self) -> &'static str {
        "mbt.ifc"
    }

    fn init_session(&mut self, session: &mut Session) -> Vec<u8> {
        let ifc = format!(
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n\
             FILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n\
             {}\n\
             #1=IFCPROJECT('0000000000000000000001',$,'Project',$,$,$,$,$,#10);\n\
             #10=IFCUNITASSIGNMENT((#11));\n\
             #11=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n\
             #34=IFCBUILDINGSTOREY('0000000000000000000034',$,'1F',$,$,$,$,$,.ELEMENT.,0.);\n\
             #40=IFCRELAGGREGATES('0000000000000000000040',$,$,$,#1,(#34));\n\
             #60=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000060',$,$,$,(#80),#34);\n\
             #80=IFCDOOR('0000000000000000000080',$,'Door-0',$,$,$,$,'D-10',2100.,$,.DOOR.,$,$);\n\
             #81=IFCDOOR('0000000000000000000081',$,'Door-1',$,$,$,$,'D-20',2100.,$,.DOOR.,$,$);\n\
             {}\n\
             ENDSEC;\nEND-ISO-10303-21;\n",
            std::str::from_utf8(IFC_COMMENT).expect("utf8"),
            std::str::from_utf8(IFC_UNKNOWN_ENTITY).expect("utf8")
        );
        let bytes = ifc.into_bytes();
        session.push(b"mbt.ifc", &bytes).expect("push ifc");
        assert_eq!(
            call(session, r#"{"v":1,"op":"open","input":"mbt.ifc"}"#).0,
            Status::Ok
        );
        bytes
    }

    fn locate_slot(&self, session: &mut Session, slot: usize) -> (u64, String) {
        let inst = Self::instance_for_slot(slot);
        let (st, res) = call(
            session,
            &format!(r#"{{"v":1,"op":"l1_records","doc":"mbt.ifc","instance":"{inst}"}}"#),
        );
        assert_eq!(st, Status::Ok, "ifc locate 失敗: {res:?}");
        assert_eq!(json_u64(&res, "/result/total"), 1);
        (
            json_u64(&res, "/result/items/0/record"),
            json_str(&res, "/result/items/0/hash"),
        )
    }

    fn read_slot_value(&self, session: &mut Session, slot: usize) -> i64 {
        let (rec, _) = self.locate_slot(session, slot);
        let (st, detail) = call(
            session,
            &format!(r#"{{"v":1,"op":"l1_record","doc":"mbt.ifc","record":{rec}}}"#),
        );
        assert_eq!(st, Status::Ok);
        let tag = json_str(&detail, "/result/data/parts/0/args/7/raw_text");
        tag.strip_prefix("D-")
            .expect("D- prefix")
            .parse::<i64>()
            .expect("i64")
    }

    fn read_anchor_l2_value(&self, session: &mut Session) -> i64 {
        let (st, elems) = call(
            session,
            r#"{"v":1,"op":"building_elements","doc":"mbt.ifc","class":"ifcdoor"}"#,
        );
        assert_eq!(st, Status::Ok, "ifc building_elements 失敗: {elems:?}");
        let anchor = json_array(&elems, "/result/elements")
            .iter()
            .find(|e| json_str(e, "/id") == "0000000000000000000080")
            .expect("anchor IFCDOOR #80");
        let tag = json_str(anchor, "/identity/tag");
        tag.strip_prefix("D-")
            .expect("D- prefix")
            .parse::<i64>()
            .expect("i64")
    }

    fn build_replace_edit(
        &self,
        _session: &mut Session,
        slot: usize,
        rec: u64,
        rec_hash: &str,
        new_val: i64,
    ) -> String {
        let step = Self::step_door_json(slot, new_val);
        format!(r#"{{"kind":"replace","record":{rec},"hash":"{rec_hash}","step":{step}}}"#)
    }

    fn build_insert_edit(
        &mut self,
        _session: &mut Session,
        new_slot: usize,
        new_val: i64,
    ) -> String {
        let step = Self::step_door_json(new_slot, new_val);
        format!(r#"{{"kind":"insert","step":{step}}}"#)
    }

    fn build_invalid_edit(&self, _session: &mut Session) -> String {
        // インスタンス番号重複 (#80) -> duplicate_instance_id -> l1.edit.invalid
        let step = Self::step_door_json(0, 10);
        format!(r#"{{"kind":"insert","step":{step}}}"#)
    }

    fn apply_l2_sync(&mut self, session: &mut Session, step_seq: u64) -> Vec<u8> {
        let (st, elems) = call(
            session,
            r#"{"v":1,"op":"building_elements","doc":"mbt.ifc","class":"ifcdoor"}"#,
        );
        assert_eq!(st, Status::Ok);
        let anchor = json_array(&elems, "/result/elements")
            .iter()
            .find(|e| json_str(e, "/id") == "0000000000000000000080")
            .expect("anchor IFCDOOR #80");
        let h = json_str(anchor, "/hash");
        let (st, res) = call(
            session,
            &format!(
                r#"{{"v":1,"op":"building_apply","doc":"mbt.ifc","edits":[{{"kind":"attribute","id":"0000000000000000000080","hash":"{h}","attribute":"description","value":"via-live-{step_seq}"}}]}}"#
            ),
        );
        assert_eq!(st, Status::Ok, "ifc building_apply 失敗: {res:?}");
        session.take(0).expect("ifc L2 blob")
    }

    fn verify_unknown_intact(&self, _session: &mut Session, written: &[u8]) -> bool {
        written
            .windows(IFC_UNKNOWN_ENTITY.len())
            .any(|w| w == IFC_UNKNOWN_ENTITY)
            && written.windows(IFC_COMMENT.len()).any(|w| w == IFC_COMMENT)
    }
}

// ── 共通 MBT ドライバー ──

struct L1TransactDriver<F: L1FormatAdapter> {
    adapter: F,
    session: Session,
    written_bytes: Vec<u8>,
    doc_ver: i64,
    slots: Vec<SlotSnap>,
    live_active: bool,
    unknown_intact: bool,
    last_op: String,
    last_ok: bool,
    last_code: String,
    last_shifted: bool,
    step_seq: u64,
}

impl<F: L1FormatAdapter> Default for L1TransactDriver<F> {
    fn default() -> Self {
        Self {
            adapter: F::default(),
            session: Session::new(b"").expect("session"),
            written_bytes: Vec::new(),
            doc_ver: 0,
            slots: Vec::new(),
            live_active: false,
            unknown_intact: true,
            last_op: "init".to_owned(),
            last_ok: true,
            last_code: "ok".to_owned(),
            last_shifted: false,
            step_seq: 0,
        }
    }
}

impl<F: L1FormatAdapter> L1TransactDriver<F> {
    fn current_doc_hash_and_total(&mut self) -> (String, u64) {
        let name = self.adapter.doc_name();
        let (st, res) = call(
            &mut self.session,
            &format!(r#"{{"v":1,"op":"l1_records","doc":"{name}","limit":1}}"#),
        );
        assert_eq!(st, Status::Ok, "{name}: l1_records 失敗: {res:?}");
        (
            json_str(&res, "/result/hash"),
            json_u64(&res, "/result/total"),
        )
    }

    fn snapshot_alive_hashes(&mut self) -> Vec<(usize, u64, String)> {
        let mut out = Vec::new();
        for (i, slot) in self.slots.iter().enumerate() {
            if slot.alive {
                let (rec, h) = self.adapter.locate_slot(&mut self.session, i);
                out.push((i, rec, h));
            }
        }
        out
    }

    fn assert_invariants(&mut self) {
        self.unknown_intact = self
            .adapter
            .verify_unknown_intact(&mut self.session, &self.written_bytes);
        assert!(
            self.unknown_intact,
            "{}: 未知レコードまたは非対象原本バイトが変化した",
            self.adapter.doc_name()
        );
        for (i, slot) in self.slots.iter().enumerate() {
            if slot.alive {
                let actual = self.adapter.read_slot_value(&mut self.session, i);
                assert_eq!(
                    actual,
                    slot.val_num,
                    "{}: slot {i} の L1 値がモデルと不一致",
                    self.adapter.doc_name()
                );
            }
        }
        let anchor_l2 = self.adapter.read_anchor_l2_value(&mut self.session);
        assert_eq!(
            anchor_l2,
            self.slots[0].val_num,
            "{}: slot 0 の L2 値がモデルと不一致",
            self.adapter.doc_name()
        );
    }

    fn init(&mut self) {
        self.adapter = F::default();
        self.session = Session::new(b"").expect("session");
        self.written_bytes = self.adapter.init_session(&mut self.session);
        self.doc_ver = 0;
        self.slots = vec![
            SlotSnap {
                alive: true,
                val_num: 10,
                rec_ver: 0,
            },
            SlotSnap {
                alive: true,
                val_num: 20,
                rec_ver: 0,
            },
        ];
        self.live_active = false;
        self.unknown_intact = true;
        self.last_op = "init".to_owned();
        self.last_ok = true;
        self.last_code = "ok".to_owned();
        self.last_shifted = false;
        self.step_seq = 0;
        self.assert_invariants();
    }

    fn l1_replace(&mut self, idx: i64, new_val: i64) {
        let name = self.adapter.doc_name();
        let (doc_hash, total_before) = self.current_doc_hash_and_total();
        let idx_u = idx as usize;
        if idx_u < self.slots.len() && self.slots[idx_u].alive {
            let (rec, rec_hash) = self.adapter.locate_slot(&mut self.session, idx_u);
            let edit =
                self.adapter
                    .build_replace_edit(&mut self.session, idx_u, rec, &rec_hash, new_val);
            let (st, res) = call(
                &mut self.session,
                &format!(
                    r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{doc_hash}","edits":[{edit}]}}"#
                ),
            );
            assert_eq!(st, Status::Ok, "{name}: l1_replace 失敗: {res:?}");
            self.written_bytes = self.session.take(0).expect("l1_replace blob");
            self.doc_ver += 1;
            self.slots[idx_u].val_num = new_val;
            self.slots[idx_u].rec_ver += 1;
            self.live_active = false;
            self.last_op = "l1_replace".to_owned();
            self.last_ok = true;
            self.last_code = "ok".to_owned();
            self.last_shifted = json_bool(&res, "/result/records_shifted");
        } else {
            // 非生存スロットは範囲外番号の参照として拒否されることを確かめる
            let (st, res) = call(
                &mut self.session,
                &format!(
                    r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{doc_hash}","edits":[{{"kind":"remove","record":999999,"hash":"l1:00000000000000000000000000000000"}}]}}"#
                ),
            );
            assert_eq!(st, Status::Failed);
            assert_eq!(diag_code(&res), "l1.record.missing");
            assert!(self.session.take(0).is_none());
            let (after_hash, after_total) = self.current_doc_hash_and_total();
            assert_eq!(after_hash, doc_hash);
            assert_eq!(after_total, total_before);
            self.last_op = "l1_fail".to_owned();
            self.last_ok = false;
            self.last_code = "missing".to_owned();
            self.last_shifted = false;
        }
        self.assert_invariants();
    }

    fn l1_insert(&mut self, new_val: i64) {
        let name = self.adapter.doc_name();
        let (doc_hash, _) = self.current_doc_hash_and_total();
        let new_slot = self.slots.len();
        let edit = self
            .adapter
            .build_insert_edit(&mut self.session, new_slot, new_val);
        let (st, res) = call(
            &mut self.session,
            &format!(
                r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{doc_hash}","edits":[{edit}]}}"#
            ),
        );
        assert_eq!(st, Status::Ok, "{name}: l1_insert 失敗: {res:?}");
        self.written_bytes = self.session.take(0).expect("l1_insert blob");
        self.adapter.on_slot_inserted(new_slot);
        self.doc_ver += 1;
        self.slots.push(SlotSnap {
            alive: true,
            val_num: new_val,
            rec_ver: 0,
        });
        self.live_active = false;
        self.last_op = "l1_insert".to_owned();
        self.last_ok = true;
        self.last_code = "ok".to_owned();
        self.last_shifted = json_bool(&res, "/result/records_shifted");
        self.assert_invariants();
    }

    fn l1_remove(&mut self, idx: i64) {
        let name = self.adapter.doc_name();
        let idx_u = idx as usize;
        let (doc_hash, _) = self.current_doc_hash_and_total();
        let (rec, rec_hash) = self.adapter.locate_slot(&mut self.session, idx_u);
        let (st, res) = call(
            &mut self.session,
            &format!(
                r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{doc_hash}","edits":[{{"kind":"remove","record":{rec},"hash":"{rec_hash}"}}]}}"#
            ),
        );
        assert_eq!(st, Status::Ok, "{name}: l1_remove 失敗: {res:?}");
        self.written_bytes = self.session.take(0).expect("l1_remove blob");
        self.adapter.on_slot_removed(idx_u);
        self.doc_ver += 1;
        self.slots[idx_u].alive = false;
        self.live_active = false;
        self.last_op = "l1_remove".to_owned();
        self.last_ok = true;
        self.last_code = "ok".to_owned();
        self.last_shifted = json_bool(&res, "/result/records_shifted");
        self.assert_invariants();
    }

    fn l1_batch_replace_insert(&mut self, idx: i64, val1: i64, val2: i64) {
        let name = self.adapter.doc_name();
        let idx_u = idx as usize;
        let (doc_hash, _) = self.current_doc_hash_and_total();
        let (rec, rec_hash) = self.adapter.locate_slot(&mut self.session, idx_u);
        let edit1 = self
            .adapter
            .build_replace_edit(&mut self.session, idx_u, rec, &rec_hash, val1);
        let new_slot = self.slots.len();
        let edit2 = self
            .adapter
            .build_insert_edit(&mut self.session, new_slot, val2);
        let (st, res) = call(
            &mut self.session,
            &format!(
                r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{doc_hash}","edits":[{edit1},{edit2}]}}"#
            ),
        );
        assert_eq!(st, Status::Ok, "{name}: l1_batch 失敗: {res:?}");
        assert_eq!(json_u64(&res, "/result/applied"), 2);
        self.written_bytes = self.session.take(0).expect("l1_batch blob");
        self.adapter.on_slot_inserted(new_slot);
        self.doc_ver += 1;
        self.slots[idx_u].val_num = val1;
        self.slots[idx_u].rec_ver += 1;
        self.slots.push(SlotSnap {
            alive: true,
            val_num: val2,
            rec_ver: 0,
        });
        self.live_active = false;
        self.last_op = "l1_batch".to_owned();
        self.last_ok = true;
        self.last_code = "ok".to_owned();
        self.last_shifted = json_bool(&res, "/result/records_shifted");
        self.assert_invariants();
    }

    fn l1_fail_stale_doc(&mut self) {
        let name = self.adapter.doc_name();
        let (before_hash, before_total) = self.current_doc_hash_and_total();
        let before_slots = self.snapshot_alive_hashes();
        let (st, res) = call(
            &mut self.session,
            &format!(
                r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"v2:00000000000000000000000000000000","edits":[]}}"#
            ),
        );
        assert_eq!(st, Status::Failed);
        assert_eq!(diag_code(&res), "change.document.stale");
        assert!(self.session.take(0).is_none());
        assert_eq!(
            self.current_doc_hash_and_total(),
            (before_hash, before_total)
        );
        assert_eq!(self.snapshot_alive_hashes(), before_slots);
        self.last_op = "l1_fail".to_owned();
        self.last_ok = false;
        self.last_code = "doc_stale".to_owned();
        self.last_shifted = false;
        self.assert_invariants();
    }

    fn l1_fail_stale_record(&mut self, idx: i64) {
        let name = self.adapter.doc_name();
        let idx_u = idx as usize;
        let (before_hash, before_total) = self.current_doc_hash_and_total();
        let before_slots = self.snapshot_alive_hashes();
        let (rec, _) = self.adapter.locate_slot(&mut self.session, idx_u);
        let (st, res) = call(
            &mut self.session,
            &format!(
                r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{before_hash}","edits":[{{"kind":"remove","record":{rec},"hash":"l1:00000000000000000000000000000000"}}]}}"#
            ),
        );
        assert_eq!(st, Status::Failed);
        assert_eq!(diag_code(&res), "l1.record.stale");
        assert!(self.session.take(0).is_none());
        assert_eq!(
            self.current_doc_hash_and_total(),
            (before_hash, before_total)
        );
        assert_eq!(self.snapshot_alive_hashes(), before_slots);
        self.last_op = "l1_fail".to_owned();
        self.last_ok = false;
        self.last_code = "rec_stale".to_owned();
        self.last_shifted = false;
        self.assert_invariants();
    }

    fn l1_fail_dup_target(&mut self, idx: i64) {
        let name = self.adapter.doc_name();
        let idx_u = idx as usize;
        let (before_hash, before_total) = self.current_doc_hash_and_total();
        let before_slots = self.snapshot_alive_hashes();
        let (rec, rec_hash) = self.adapter.locate_slot(&mut self.session, idx_u);
        let edit1 = self
            .adapter
            .build_replace_edit(&mut self.session, idx_u, rec, &rec_hash, 30);
        let (st, res) = call(
            &mut self.session,
            &format!(
                r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{before_hash}","edits":[{edit1},{{"kind":"remove","record":{rec},"hash":"{rec_hash}"}}]}}"#
            ),
        );
        assert_eq!(
            st,
            Status::Failed,
            "{name}: dup_target が成功してしまった: {res:?}"
        );
        assert_eq!(diag_code(&res), "l1.edit.unsupported");
        assert!(self.session.take(0).is_none());
        assert_eq!(
            self.current_doc_hash_and_total(),
            (before_hash, before_total)
        );
        assert_eq!(self.snapshot_alive_hashes(), before_slots);
        self.last_op = "l1_fail".to_owned();
        self.last_ok = false;
        self.last_code = "dup_target".to_owned();
        self.last_shifted = false;
        self.assert_invariants();
    }

    fn l1_fail_rollback(&mut self, fail_mode: i64) {
        let name = self.adapter.doc_name();
        let (before_hash, before_total) = self.current_doc_hash_and_total();
        let before_slots = self.snapshot_alive_hashes();
        let (rec0, rec0_hash) = self.adapter.locate_slot(&mut self.session, 0);
        // 1 件目に妥当な変更を含め、部分適用が残らない完全ロールバックを確かめる
        let valid_edit =
            self.adapter
                .build_replace_edit(&mut self.session, 0, rec0, &rec0_hash, 40);

        let expected_code = match fail_mode {
            0 => {
                let bad_edit = self.adapter.build_invalid_edit(&mut self.session);
                let (st, res) = call(
                    &mut self.session,
                    &format!(
                        r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{before_hash}","edits":[{valid_edit},{bad_edit}]}}"#
                    ),
                );
                assert_eq!(st, Status::Failed, "{name}: invalid が成功した: {res:?}");
                assert_eq!(diag_code(&res), "l1.edit.invalid");
                "invalid"
            }
            1 => {
                let (st, res) = call(
                    &mut self.session,
                    &format!(
                        r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{before_hash}","budget":{{"work":1}},"edits":[{valid_edit}]}}"#
                    ),
                );
                assert_eq!(st, Status::Failed);
                assert_eq!(diag_code(&res), "budget.work.exceeded");
                "budget"
            }
            _ => {
                let cancel = CancelToken::new();
                cancel.cancel();
                let (st, res) = call_with_cancel(
                    &mut self.session,
                    &format!(
                        r#"{{"v":1,"op":"l1_apply","doc":"{name}","hash":"{before_hash}","edits":[{valid_edit}]}}"#
                    ),
                    &cancel,
                );
                assert_eq!(st, Status::Failed);
                assert_eq!(diag_code(&res), "call.request.cancelled");
                "cancelled"
            }
        };

        assert!(self.session.take(0).is_none());
        assert_eq!(
            self.current_doc_hash_and_total(),
            (before_hash, before_total)
        );
        assert_eq!(self.snapshot_alive_hashes(), before_slots);
        self.last_op = "l1_fail".to_owned();
        self.last_ok = false;
        self.last_code = expected_code.to_owned();
        self.last_shifted = false;
        self.assert_invariants();
    }

    fn l2_edit_sync(&mut self) {
        self.step_seq += 1;
        let blob = self.adapter.apply_l2_sync(&mut self.session, self.step_seq);
        self.written_bytes = blob;
        self.doc_ver += 1;
        self.slots[0].rec_ver += 1;
        self.live_active = true;
        self.last_op = "l2_sync".to_owned();
        self.last_ok = true;
        self.last_code = "ok".to_owned();
        self.last_shifted = false;
        self.assert_invariants();
    }

    fn reopen_verify(&mut self) {
        let name = self.adapter.doc_name();
        let (before_hash, before_total) = self.current_doc_hash_and_total();
        let mut fresh = Session::new(b"").expect("fresh session");
        fresh
            .push(name.as_bytes(), &self.written_bytes)
            .expect("push reopened");
        let (st, res) = call(
            &mut fresh,
            &format!(r#"{{"v":1,"op":"open","input":"{name}"}}"#),
        );
        assert_eq!(st, Status::Ok, "{name}: 再オープン失敗: {res:?}");
        self.session = fresh;
        let (after_hash, after_total) = self.current_doc_hash_and_total();
        assert_eq!(
            after_hash, before_hash,
            "{name}: 再オープンで文書ハッシュ不一致"
        );
        assert_eq!(
            after_total, before_total,
            "{name}: 再オープンでレコード総数不一致"
        );
        assert!(
            self.adapter.verify_all_on_reopen(&mut self.session),
            "{name}: 再オープン時の全非対象オブジェクト照合が不一致"
        );
        self.live_active = false;
        self.last_op = "reopen".to_owned();
        self.last_ok = true;
        self.last_code = "ok".to_owned();
        self.last_shifted = false;
        self.assert_invariants();
    }
}

impl<F: L1FormatAdapter> State<L1TransactDriver<F>> for L1TransactState {
    fn from_driver(driver: &L1TransactDriver<F>) -> Result<Self> {
        Ok(Self {
            doc_ver: driver.doc_ver,
            slots: driver.slots.clone(),
            live_active: driver.live_active,
            unknown_intact: driver.unknown_intact,
            last_op: driver.last_op.clone(),
            last_ok: driver.last_ok,
            last_code: driver.last_code.clone(),
            last_shifted: driver.last_shifted,
        })
    }
}

impl<F: L1FormatAdapter> Driver for L1TransactDriver<F> {
    type State = L1TransactState;

    fn step(&mut self, step: &Step) -> Result {
        switch!(step {
            init => self.init(),
            l1_replace(idx, new_val) => self.l1_replace(idx, new_val),
            l1_insert(new_val) => self.l1_insert(new_val),
            l1_remove(idx) => self.l1_remove(idx),
            l1_batch_replace_insert(idx, val1, val2) => self.l1_batch_replace_insert(idx, val1, val2),
            l1_fail_stale_doc => self.l1_fail_stale_doc(),
            l1_fail_stale_record(idx) => self.l1_fail_stale_record(idx),
            l1_fail_dup_target(idx) => self.l1_fail_dup_target(idx),
            l1_fail_rollback(fail_mode) => self.l1_fail_rollback(fail_mode),
            l2_edit_sync => self.l2_edit_sync(),
            reopen_verify => self.reopen_verify(),
        })
    }
}

// ── 5 形式横断のリプレイ MBT テスト ──

#[quint_run(
    spec = "../l1_transact.qnt",
    max_samples = 12,
    max_steps = 18,
    seed = "2026112901"
)]
fn mbt_l1_dxf_ascii() -> impl Driver {
    L1TransactDriver::<DxfAsciiAdapter>::default()
}

#[quint_run(
    spec = "../l1_transact.qnt",
    max_samples = 6,
    max_steps = 12,
    seed = "2026112902"
)]
fn mbt_l1_dwg_r2018() -> impl Driver {
    L1TransactDriver::<DwgR2018Adapter>::default()
}

#[quint_run(
    spec = "../l1_transact.qnt",
    max_samples = 12,
    max_steps = 18,
    seed = "2026112903"
)]
fn mbt_l1_jww() -> impl Driver {
    L1TransactDriver::<JwwAdapter>::default()
}

#[quint_run(
    spec = "../l1_transact.qnt",
    max_samples = 12,
    max_steps = 18,
    seed = "2026112904"
)]
fn mbt_l1_sxf_sfz() -> impl Driver {
    L1TransactDriver::<SxfSfzAdapter>::default()
}

#[quint_run(
    spec = "../l1_transact.qnt",
    max_samples = 12,
    max_steps = 18,
    seed = "2026112905"
)]
fn mbt_l1_ifc_spf() -> impl Driver {
    L1TransactDriver::<IfcSpfAdapter>::default()
}
