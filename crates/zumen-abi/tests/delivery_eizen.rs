//! 営繕工事・建築設計業務等電子納品要領（令和 3 年改定）プロファイルの公開 ABI 検証（#954）。
//! 合成の正常成果品・欠落違反成果品での `delivery_check`、管理 XML 書き戻しと内容規則照合の
//! `delivery_apply`、予算停止・中断後のセッション再利用、繰り返し実行の決定性を確かめる。
#![cfg(feature = "drawing")]
#![allow(clippy::unwrap_used, clippy::panic)] // 固定した合成入力と応答の照合だけに使う。

use zumen_abi1::{Session, Status};
use zumen_base::CancelToken;
use zumen_json::Value;

const CONST_PROFILE: &[u8] =
    include_bytes!("../../../profiles/mlit-delivery-eizen-const/2021-03/profile.json");
const DESIGN_PROFILE: &[u8] =
    include_bytes!("../../../profiles/mlit-delivery-eizen-design/2021-03/profile.json");

/// `DRAW_B04.DTD`・`REP_B04.DTD` の付属資料 1 に基づく自作の編集内容照合規則。
const EDIT_RULES: &str = r#"{
  "format": "0.1",
  "id": "eizen-edit-synthetic",
  "edition": "2021-03",
  "revision": 1,
  "license": "CC-BY-4.0",
  "sources": {},
  "rules": [
    {
      "id": "drawing-root",
      "check": "delivery-edit-content",
      "level": "error",
      "source": { "basis": "chosen" },
      "doctype": "DRAW_B04.DTD",
      "element": "drawingdata",
      "text": "whitespace",
      "children": { "ソフトウェア情報": 1, "図面情報": "unbounded" }
    },
    {
      "id": "drawing-file",
      "check": "delivery-edit-content",
      "level": "error",
      "source": { "basis": "chosen" },
      "doctype": "DRAW_B04.DTD",
      "element": "図面ファイル名",
      "text": "any"
    },
    {
      "id": "drawing-flag",
      "check": "delivery-edit-content",
      "level": "error",
      "source": { "basis": "chosen" },
      "doctype": "DRAW_B04.DTD",
      "element": "電子成果品の有無",
      "text": "any"
    },
    {
      "id": "drawing-other",
      "check": "delivery-edit-content",
      "level": "error",
      "source": { "basis": "chosen" },
      "doctype": "DRAW_B04.DTD",
      "element": "その他",
      "text": "whitespace",
      "children": { "受注者説明文": 1, "予備": "unbounded" }
    },
    {
      "id": "report-root",
      "check": "delivery-edit-content",
      "level": "error",
      "source": { "basis": "chosen" },
      "doctype": "REP_B04.DTD",
      "element": "reportdata",
      "text": "whitespace",
      "children": { "ソフトウェア情報": 1, "資料情報": "unbounded" }
    },
    {
      "id": "report-category",
      "check": "delivery-edit-content",
      "level": "error",
      "source": { "basis": "chosen" },
      "doctype": "REP_B04.DTD",
      "element": "資料大分類",
      "text": "any"
    }
  ]
}"#;

const CONST_INDEX_OK: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE constdata SYSTEM "IDXC_B04.DTD">
<constdata DTD_version="04">
  <基礎情報>
    <メディア番号>1</メディア番号>
    <メディア総枚数>1</メディア総枚数>
    <メディア種別>CD-R</メディア種別>
    <メディアフォーマット>JOLIET</メディアフォーマット>
  </基礎情報>
  <工事情報>
    <工事名称>庁舎改修工事</工事名称>
  </工事情報>
</constdata>
"#;

const DRAWINGF_OK: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE drawingdata SYSTEM "DRAW_B04.DTD">
<drawingdata DTD_version="04">
  <ソフトウェア情報>
    <ソフトウェア名>synthetic</ソフトウェア名>
  </ソフトウェア情報>
  <図面情報>
    <図面名称>1階平面図</図面名称>
    <電子成果品の有無>1</電子成果品の有無>
    <図面ファイル名>DRAW001.P21</図面ファイル名>
    <図面オリジナルファイル情報>
      <図面オリジナルファイル名>DR001_01.DWG</図面オリジナルファイル名>
      <図面オリジナルファイル作成ソフトウェア名>CAD 1.0</図面オリジナルファイル作成ソフトウェア名>
    </図面オリジナルファイル情報>
    <その他/>
  </図面情報>
</drawingdata>
"#;

const MAINT_OK: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE maintdata SYSTEM "MNT_B04.DTD">
<maintdata DTD_version="04">
  <資料情報>
    <資料大分類>保全に関する資料</資料大分類>
    <資料名称>利用に関する説明書</資料名称>
    <資料ファイル名>MAINT001.PDF</資料ファイル名>
    <資料オリジナルファイル情報>
      <資料オリジナルファイル名>MN001_01.DOCX</資料オリジナルファイル名>
      <資料オリジナルファイル作成ソフトウェア名>APP 1.0</資料オリジナルファイル作成ソフトウェア名>
    </資料オリジナルファイル情報>
  </資料情報>
</maintdata>
"#;

const DESIGN_INDEX_OK: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE gyomudata SYSTEM "IDXD_B04.DTD">
<gyomudata DTD_version="04">
  <基礎情報>
    <メディア番号>1</メディア番号>
    <メディア総枚数>1</メディア総枚数>
    <メディア種別>CD-R</メディア種別>
    <メディアフォーマット>JOLIET</メディアフォーマット>
  </基礎情報>
  <業務情報>
    <業務名称>庁舎実施設計業務</業務名称>
  </業務情報>
</gyomudata>
"#;

const REPORT_OK: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE reportdata SYSTEM "REP_B04.DTD">
<reportdata DTD_version="04">
  <ソフトウェア情報>
    <ソフトウェア名>synthetic</ソフトウェア名>
  </ソフトウェア情報>
  <資料情報>
    <資料大分類>実施設計</資料大分類>
    <資料名称>積算数量調書</資料名称>
    <資料ファイル名>REPOR001.PDF</資料ファイル名>
    <資料オリジナルファイル情報>
      <資料オリジナルファイル名>RE001_01.XLSX</資料オリジナルファイル名>
      <資料オリジナルファイル作成ソフトウェア名>APP 1.0</資料オリジナルファイル作成ソフトウェア名>
    </資料オリジナルファイル情報>
  </資料情報>
</reportdata>
"#;

fn call_ok(session: &mut Session, request: &str) -> (Vec<u8>, Value) {
    let reply = session.call(request.as_bytes(), &CancelToken::new());
    assert_eq!(
        reply.status,
        Status::Ok,
        "{}",
        String::from_utf8_lossy(&reply.response)
    );
    let parsed = zumen_json::parse(&reply.response).unwrap();
    (reply.response, parsed)
}

fn text<'a>(value: &'a Value, pointer: &str) -> &'a str {
    let Some(Value::String(s)) = value.pointer(pointer) else {
        panic!("{pointer}: {value:?}");
    };
    s
}

fn u64_at(value: &Value, pointer: &str) -> u64 {
    let Some(Value::Number(n)) = value.pointer(pointer) else {
        panic!("{pointer}: {value:?}");
    };
    u64::try_from(n.to_safe_integer().unwrap()).unwrap()
}

fn const_entries() -> Vec<(&'static str, &'static [u8])> {
    vec![
        ("INDEX_C.XML", CONST_INDEX_OK.as_bytes()),
        ("IDXC_B04.DTD", b"<!-- synthetic -->"),
        ("DRAWINGF/DRAWINGF.XML", DRAWINGF_OK.as_bytes()),
        ("DRAWINGF/DRAW_B04.DTD", b"<!-- synthetic -->"),
        ("DRAWINGF/DRAW001.P21", b"ISO-10303-21;"),
        ("DRAWINGF/LAYERL_S.PDF", b"%PDF"),
        ("DRAWINGF/ORG/DR001_01.DWG", b"AC1032"),
        ("DRAWINGF/ORG/LAYERL_O.XLSX", b"PK"),
        ("MAINT/MAINT.XML", MAINT_OK.as_bytes()),
        ("MAINT/MNT_B04.DTD", b"<!-- synthetic -->"),
        ("MAINT/MAINT001.PDF", b"%PDF"),
        ("MAINT/ORG/MN001_01.DOCX", b"PK"),
    ]
}

fn design_entries() -> Vec<(&'static str, &'static [u8])> {
    vec![
        ("INDEX_D.XML", DESIGN_INDEX_OK.as_bytes()),
        ("IDXD_B04.DTD", b"<!-- synthetic -->"),
        ("DRAWING/DRAWING.XML", DRAWINGF_OK.as_bytes()),
        ("DRAWING/DRAW_B04.DTD", b"<!-- synthetic -->"),
        ("DRAWING/DRAW001.P21", b"ISO-10303-21;"),
        ("DRAWING/LAYERL_S.PDF", b"%PDF"),
        ("DRAWING/ORG/DR001_01.DWG", b"AC1032"),
        ("DRAWING/ORG/LAYERL_O.XLSX", b"PK"),
        ("REPORT/REPORT.XML", REPORT_OK.as_bytes()),
        ("REPORT/REP_B04.DTD", b"<!-- synthetic -->"),
        ("REPORT/REPOR001.PDF", b"%PDF"),
        ("REPORT/ORG/RE001_01.XLSX", b"PK"),
    ]
}

fn push_root(session: &mut Session, root: &str, entries: &[(&str, &[u8])]) {
    for (name, bytes) in entries {
        session
            .push(format!("{root}{name}").as_bytes(), bytes)
            .unwrap();
    }
}

#[test]
fn eizen_const_and_design_root_and_zip_produce_identical_abi_responses() {
    for (id, profile, entries) in [
        ("mlit-delivery-eizen-const", CONST_PROFILE, const_entries()),
        (
            "mlit-delivery-eizen-design",
            DESIGN_PROFILE,
            design_entries(),
        ),
    ] {
        let mut session = Session::new(b"").unwrap();
        session.push(b"profile.json", profile).unwrap();
        push_root(&mut session, "pkg/", &entries);
        let zip = zumen_zip::write(&entries).unwrap();
        session.push(b"pkg.zip", &zip).unwrap();

        let root_req = format!(
            r#"{{"v":1,"op":"delivery_check","root":"pkg/","profiles":["profile.json"],"profile":{{"id":"{id}","edition":"2021-03"}}}}"#
        );
        let zip_req = format!(
            r#"{{"v":1,"op":"delivery_check","archive":"pkg.zip","profiles":["profile.json"],"profile":{{"id":"{id}","edition":"2021-03"}}}}"#
        );
        let (root_raw, root_json) = call_ok(&mut session, &root_req);
        let (zip_raw, _) = call_ok(&mut session, &zip_req);
        assert_eq!(root_raw, zip_raw, "{id}: root と zip の応答が一致しない");
        assert_eq!(text(&root_json, "/result/chain/0/id"), id);
        assert_eq!(text(&root_json, "/result/chain/0/edition"), "2021-03");
        assert_eq!(u64_at(&root_json, "/result/total"), 0);
        assert_eq!(
            root_json.pointer("/diagnostics"),
            Some(&Value::Array(vec![]))
        );

        // 別セッションで同じ要求を流してもバイト列が完全に一致する。
        let mut again = Session::new(b"").unwrap();
        again.push(b"profile.json", profile).unwrap();
        push_root(&mut again, "pkg/", &entries);
        let (again_raw, _) = call_ok(&mut again, &root_req);
        assert_eq!(again_raw, root_raw);
    }
}

#[test]
fn eizen_const_and_design_violations_report_expected_rules_via_abi() {
    let mut session = Session::new(b"").unwrap();
    session.push(b"const.json", CONST_PROFILE).unwrap();
    session.push(b"design.json", DESIGN_PROFILE).unwrap();

    // 営繕工事の違反パッケージ（DTD 欠落・誤った DTD・ハイフン名・リンク欠落・資料大分類違反・全角英字）。
    let bad_const_index = CONST_INDEX_OK
        .replace("IDXC_B04.DTD", "INDE_C09.DTD")
        .replace("庁舎改修工事", "庁舎Ａ工事");
    let bad_maint = MAINT_OK
        .replace("保全に関する資料", "施工計画書")
        .replace("MN001_01.DOCX", "MISSING.DOCX");
    session
        .push(b"bad_c/INDEX_C.XML", bad_const_index.as_bytes())
        .unwrap();
    session
        .push(b"bad_c/MAINT/MAINT.XML", bad_maint.as_bytes())
        .unwrap();
    session
        .push(b"bad_c/MAINT/MNT_B04.DTD", b"<!-- synthetic -->")
        .unwrap();
    session.push(b"bad_c/MAINT/MAINT001.PDF", b"%PDF").unwrap();
    session.push(b"bad_c/MAINT/BAD-01.PDF", b"%PDF").unwrap();

    let (_, const_res) = call_ok(
        &mut session,
        r#"{"v":1,"op":"delivery_check","root":"bad_c/","profiles":["const.json"],"profile":{"id":"mlit-delivery-eizen-const","edition":"2021-03"}}"#,
    );
    let Some(Value::Array(const_findings)) = const_res.pointer("/result/findings") else {
        panic!("{const_res:?}");
    };
    let const_pairs: Vec<(&str, &str)> = const_findings
        .iter()
        .map(|f| (text(f, "/rule"), text(f, "/diagnostic/code")))
        .collect();
    for expected in [
        ("name", "profile.delivery-name.invalid"),
        ("index", "profile.delivery-required.invalid"),
        ("link", "profile.delivery-link.invalid"),
        ("unreferenced", "profile.delivery-unreferenced.invalid"),
        ("characters", "profile.delivery-characters.invalid"),
        ("doctype-index", "profile.delivery-doctype.invalid"),
        ("category-maint", "profile.delivery-standard.invalid"),
    ] {
        assert!(
            const_pairs.contains(&expected),
            "{expected:?} not in {const_pairs:?}"
        );
    }

    // 建築設計業務等の違反パッケージ（DTD 欠落・誤った DTD・電子成果品の有無違反・表 4-4 外の資料大分類）。
    let bad_drawing = DRAWINGF_OK.replace("DRAW_B04.DTD", "DRAW04.DTD").replace(
        "<電子成果品の有無>1</電子成果品の有無>",
        "<電子成果品の有無>9</電子成果品の有無>",
    );
    let bad_report = REPORT_OK.replace("実施設計", "独自協議分類");
    session
        .push(b"bad_d/INDEX_D.XML", DESIGN_INDEX_OK.as_bytes())
        .unwrap();
    session
        .push(b"bad_d/DRAWING/DRAWING.XML", bad_drawing.as_bytes())
        .unwrap();
    session
        .push(b"bad_d/DRAWING/DRAW_B04.DTD", b"<!-- synthetic -->")
        .unwrap();
    session
        .push(b"bad_d/DRAWING/DRAW001.P21", b"ISO-10303-21;")
        .unwrap();
    session
        .push(b"bad_d/DRAWING/ORG/DR001_01.DWG", b"AC1032")
        .unwrap();
    session
        .push(b"bad_d/REPORT/REPORT.XML", bad_report.as_bytes())
        .unwrap();
    session.push(b"bad_d/REPORT/REPOR001.PDF", b"%PDF").unwrap();
    session
        .push(b"bad_d/REPORT/ORG/RE001_01.XLSX", b"PK")
        .unwrap();

    let (_, design_res) = call_ok(
        &mut session,
        r#"{"v":1,"op":"delivery_check","root":"bad_d/","profiles":["design.json"],"profile":{"id":"mlit-delivery-eizen-design","edition":"2021-03"}}"#,
    );
    let Some(Value::Array(design_findings)) = design_res.pointer("/result/findings") else {
        panic!("{design_res:?}");
    };
    let design_pairs: Vec<(&str, &str, &str)> = design_findings
        .iter()
        .map(|f| {
            (
                text(f, "/rule"),
                text(f, "/diagnostic/code"),
                text(f, "/diagnostic/severity"),
            )
        })
        .collect();
    for expected in [
        ("index", "profile.delivery-required.invalid", "error"),
        ("report", "profile.delivery-required.invalid", "error"),
        (
            "doctype-drawing",
            "profile.delivery-doctype.invalid",
            "error",
        ),
        (
            "drawing-electronic-flag",
            "profile.delivery-standard.invalid",
            "error",
        ),
        (
            "category-report",
            "profile.delivery-standard.invalid",
            "warning",
        ),
    ] {
        assert!(
            design_pairs.contains(&expected),
            "{expected:?} not in {design_pairs:?}"
        );
    }
}

#[test]
fn eizen_delivery_apply_validates_content_rules_and_passes_recheck() {
    let mut session = Session::new(b"").unwrap();
    session.push(b"const.json", CONST_PROFILE).unwrap();
    session.push(b"edit.json", EDIT_RULES.as_bytes()).unwrap();
    push_root(&mut session, "pkg/", &const_entries());
    // 追加する 2 枚目の図面ファイルを成果品に置いておく。
    session
        .push(b"pkg/DRAWINGF/DRAW002.P21", b"ISO-10303-21;")
        .unwrap();

    // 正常編集: 図面ファイル名の更新 + 図面情報の追加。内容規則すべて matched。
    let apply_ok = r#"{
      "v": 1,
      "op": "delivery_apply",
      "input": "pkg/DRAWINGF/DRAWINGF.XML",
      "edits": [
        {
          "kind": "set_text",
          "path": [{"name": "図面情報"}, {"name": "図面ファイル名"}],
          "value": "DRAW001.P21"
        },
        {
          "kind": "append",
          "path": [],
          "child": {
            "name": "図面情報",
            "children": [
              {"name": "図面名称", "value": "2階平面図"},
              {"name": "電子成果品の有無", "value": "1"},
              {"name": "図面ファイル名", "value": "DRAW002.P21"}
            ]
          }
        }
      ],
      "profiles": ["edit.json"],
      "profile": {"id": "eizen-edit-synthetic", "edition": "2021-03"}
    }"#;
    let (_, applied) = call_ok(&mut session, apply_ok);
    assert_eq!(u64_at(&applied, "/result/applied"), 2);
    assert_eq!(
        text(&applied, "/result/validation/checks/0/status"),
        "matched"
    );
    assert_eq!(
        text(&applied, "/result/validation/checks/1/status"),
        "matched"
    );
    let updated_xml = session.take(0).unwrap();

    // 違反編集: 子要素専用の「その他」へ文字を入れ、1 回限りの「ソフトウェア情報」を 2 つ目追加する。
    let apply_violated = r#"{
      "v": 1,
      "op": "delivery_apply",
      "input": "pkg/DRAWINGF/DRAWINGF.XML",
      "edits": [
        {
          "kind": "set_text",
          "path": [{"name": "図面情報"}, {"name": "その他"}],
          "value": "不正な文字"
        },
        {
          "kind": "append",
          "path": [],
          "child": {
            "name": "ソフトウェア情報",
            "children": [{"name": "ソフトウェア名", "value": "dup"}]
          }
        }
      ],
      "profiles": ["edit.json"],
      "profile": {"id": "eizen-edit-synthetic", "edition": "2021-03"}
    }"#;
    let (_, violated) = call_ok(&mut session, apply_violated);
    assert_eq!(
        text(&violated, "/result/validation/checks/0/status"),
        "violated"
    );
    assert_eq!(
        text(&violated, "/result/validation/checks/0/reason"),
        "text"
    );
    assert_eq!(
        text(&violated, "/result/validation/checks/1/status"),
        "violated"
    );
    assert_eq!(
        text(&violated, "/result/validation/checks/1/reason"),
        "child_count"
    );
    let _ = session.take(0).unwrap();

    // 正常編集した XML を差し替えて delivery_check を再実行すると指摘 0 件になる。
    call_ok(
        &mut session,
        r#"{"v":1,"op":"close","inputs":["pkg/DRAWINGF/DRAWINGF.XML"]}"#,
    );
    session
        .push(b"pkg/DRAWINGF/DRAWINGF.XML", &updated_xml)
        .unwrap();
    let (_, recheck) = call_ok(
        &mut session,
        r#"{"v":1,"op":"delivery_check","root":"pkg/","profiles":["const.json"],"profile":{"id":"mlit-delivery-eizen-const","edition":"2021-03"}}"#,
    );
    assert_eq!(u64_at(&recheck, "/result/total"), 0);
    assert_eq!(recheck.pointer("/diagnostics"), Some(&Value::Array(vec![])));
}

#[test]
fn eizen_budget_limits_and_cancellation_fail_cleanly_and_keep_session_reusable() {
    let mut session = Session::new(b"").unwrap();
    session.push(b"const.json", CONST_PROFILE).unwrap();
    push_root(&mut session, "pkg/", &const_entries());

    // 予算超過（work = 1, records = 1, elements = 1）では失敗し、blob も残さない。
    for (field, code) in [
        ("work", "budget.work.exceeded"),
        ("records", "budget.records.exceeded"),
        ("elements", "budget.elements.exceeded"),
    ] {
        let req = format!(
            r#"{{"v":1,"op":"delivery_check","root":"pkg/","profiles":["const.json"],"profile":{{"id":"mlit-delivery-eizen-const","edition":"2021-03"}},"budget":{{"{field}":1}}}}"#
        );
        let reply = session.call(req.as_bytes(), &CancelToken::new());
        assert_eq!(reply.status, Status::Failed, "{field}");
        let parsed = zumen_json::parse(&reply.response).unwrap();
        let Some(Value::Array(diags)) = parsed.pointer("/diagnostics") else {
            panic!("{parsed:?}");
        };
        assert!(
            diags.iter().any(|d| text(d, "/code") == code),
            "{field}: {parsed:?}"
        );
        assert!(session.take(0).is_none());
    }

    // 中断合図でも安全に停止し、その後の通常呼び出しが成功する。
    let cancel = CancelToken::new();
    cancel.cancel();
    let normal_req = r#"{"v":1,"op":"delivery_check","root":"pkg/","profiles":["const.json"],"profile":{"id":"mlit-delivery-eizen-const","edition":"2021-03"}}"#;
    let reply = session.call(normal_req.as_bytes(), &cancel);
    assert_eq!(reply.status, Status::Failed);
    let parsed = zumen_json::parse(&reply.response).unwrap();
    assert_eq!(
        text(&parsed, "/diagnostics/0/code"),
        "call.request.cancelled"
    );

    let (_, ok) = call_ok(&mut session, normal_req);
    assert_eq!(u64_at(&ok, "/result/total"), 0);
}
