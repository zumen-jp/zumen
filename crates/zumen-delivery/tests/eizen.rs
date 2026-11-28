//! テストの中で作った合成の成果品を、営繕工事電子納品要領・建築設計業務等電子納品要領（令和 3 年改定）の
//! プロファイルと照らす（#954）。要領の本文・DTD・XML 記入例は写さず、最小の入力をテストの中で組む。
#![allow(clippy::unwrap_used)] // 固定した合成入力の照合だけに使う。

use zumen_base::{
    Budget, CancelToken, Code, Cx, Diagnostic, Diagnostics, Kind, Limit, Limits, Severity, Stop,
    Value, codes,
};
use zumen_delivery::{Report, check, read, read_zip};

const CONST_PROFILE: &[u8] =
    include_bytes!("../../../profiles/mlit-delivery-eizen-const/2021-03/profile.json");
const DESIGN_PROFILE: &[u8] =
    include_bytes!("../../../profiles/mlit-delivery-eizen-design/2021-03/profile.json");

fn sjis(text: &str) -> Vec<u8> {
    let (bytes, _, malformed) = encoding_rs::SHIFT_JIS.encode(text);
    assert!(!malformed, "Shift_JIS にできない文字: {text}");
    bytes.into_owned()
}

fn with_cx<T>(f: impl FnOnce(&mut Cx<'_>) -> T) -> (T, Vec<Code>) {
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let out = {
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        f(&mut cx)
    };
    (out, diag.iter().map(|d| d.code()).collect())
}

fn run(profile: &[u8], id: &str, files: &[(&str, &[u8])]) -> Report {
    let (report, diag) = with_cx(|cx| {
        let package = read(files, cx).unwrap();
        let (_, values) =
            zumen_profile::rules(&[("profile.json", profile)], id, "2021-03", cx).unwrap();
        check(&package, &values, cx).unwrap()
    });
    assert!(diag.is_empty(), "{diag:?}");
    report
}

fn name(diagnostic: &Diagnostic) -> Option<&str> {
    match diagnostic.param("name")? {
        Value::Text(text) => Some(text),
        _ => None,
    }
}

fn found(report: &Report) -> Vec<(String, Code, Severity)> {
    report
        .findings
        .iter()
        .map(|finding| {
            (
                finding.rule.clone(),
                finding.diagnostic.code(),
                finding.level,
            )
        })
        .collect()
}

fn const_index(doctype: &str, extra: &str) -> Vec<u8> {
    let xml = format!(
        r#"<?xml version="1.0" encoding="Shift_JIS"?>
<!DOCTYPE constdata SYSTEM "{doctype}">
<constdata DTD_version="04">
  <基礎情報>
    <メディア番号>1</メディア番号>
    <メディア総枚数>1</メディア総枚数>
    <メディア種別>CD-R</メディア種別>
    <メディアフォーマット>JOLIET</メディアフォーマット>
  </基礎情報>
  <工事情報>
    <工事名称>庁舎改修工事{extra}</工事名称>
  </工事情報>
</constdata>
"#
    );
    sjis(&xml)
}

fn drawing_xml(doctype: &str, flag: &str, file: &str, original: &str) -> Vec<u8> {
    let xml = format!(
        r#"<?xml version="1.0" encoding="Shift_JIS"?>
<!DOCTYPE drawingdata SYSTEM "{doctype}">
<drawingdata DTD_version="04">
  <図面情報>
    <図面名称>1階平面図</図面名称>
    <電子成果品の有無>{flag}</電子成果品の有無>
    <図面ファイル名>{file}</図面ファイル名>
    <図面オリジナルファイル情報>
      <図面オリジナルファイル名>{original}</図面オリジナルファイル名>
      <図面オリジナルファイル作成ソフトウェア名>CAD 1.0</図面オリジナルファイル作成ソフトウェア名>
    </図面オリジナルファイル情報>
  </図面情報>
</drawingdata>
"#
    );
    sjis(&xml)
}

fn doc_xml(
    root: &str,
    doctype: &str,
    category: Option<&str>,
    file: &str,
    original: &str,
) -> Vec<u8> {
    let category_tag = category.map_or_else(String::new, |value| {
        format!("<資料大分類>{value}</資料大分類>")
    });
    let xml = format!(
        r#"<?xml version="1.0" encoding="Shift_JIS"?>
<!DOCTYPE {root} SYSTEM "{doctype}">
<{root} DTD_version="04">
  <資料情報>
    {category_tag}
    <資料名称>確認用資料</資料名称>
    <資料ファイル名>{file}</資料ファイル名>
    <資料オリジナルファイル情報>
      <資料オリジナルファイル名>{original}</資料オリジナルファイル名>
      <資料オリジナルファイル作成ソフトウェア名>APP 1.0</資料オリジナルファイル作成ソフトウェア名>
    </資料オリジナルファイル情報>
  </資料情報>
</{root}>
"#
    );
    sjis(&xml)
}

#[test]
fn eizen_const_conforming_package_has_no_findings_and_matches_zip() {
    let index = const_index("IDXC_B04.DTD", "");
    let drawing = drawing_xml("DRAW_B04.DTD", "1", "DRAW001.P21", "DR001_01.DWG");
    let maint = doc_xml(
        "maintdata",
        "MNT_B04.DTD",
        Some("保全に関する資料"),
        "MAINT001.PDF",
        "MN001_01.DOCX",
    );
    let plan = doc_xml(
        "plandata",
        "PLAN_B04.DTD",
        Some("施工計画書"),
        "PLAN0001.PDF",
        "PL001_01.XLSX",
    );
    let schedule = doc_xml(
        "scheduledata",
        "SCHD_B04.DTD",
        Some("工程表"),
        "SCHD0001.PDF",
        "SC001_01.XLSX",
    );
    let meet = doc_xml(
        "meetdata",
        "MEET_B04.DTD",
        Some("打合せ簿"),
        "MEET0001.PDF",
        "MT001_01.DOCX",
    );
    let material = doc_xml(
        "materialdata",
        "MTRL_B04.DTD",
        Some("機材関係資料"),
        "MTRL0001.PDF",
        "MR001_01.DOCX",
    );
    let process = doc_xml(
        "processdata",
        "PROC_B04.DTD",
        Some("施工関係資料"),
        "PROC0001.PDF",
        "PR001_01.DOCX",
    );
    let inspect = doc_xml(
        "inspectdata",
        "INSP_B04.DTD",
        Some("検査関係資料"),
        "INSP0001.PDF",
        "IN001_01.DOCX",
    );
    let salvage = doc_xml(
        "salvagedata",
        "SLVG_B04.DTD",
        Some("発生材関係資料"),
        "SLVG0001.PDF",
        "SL001_01.DOCX",
    );
    let othrs = doc_xml(
        "othrsdata",
        "OTHR_B04.DTD",
        Some("その他資料"),
        "OTHR0001.PDF",
        "OT001_01.DOCX",
    );

    let files: Vec<(&str, &[u8])> = vec![
        ("INDEX_C.XML", &index),
        ("IDXC_B04.DTD", b"<!-- synthetic -->"),
        ("INDEX_C.XSL", b"<xsl/>"),
        ("DRAWINGF/DRAWINGF.XML", &drawing),
        ("DRAWINGF/DRAW_B04.DTD", b"<!-- synthetic -->"),
        ("DRAWINGF/DRAWINGF.XSL", b"<xsl/>"),
        ("DRAWINGF/DRAW001.P21", b"ISO-10303-21;"),
        ("DRAWINGF/LAYERL_S.PDF", b"%PDF"),
        ("DRAWINGF/ORG/DR001_01.DWG", b"AC1032"),
        ("DRAWINGF/ORG/LAYERL_O.XLSX", b"PK"),
        ("MAINT/MAINT.XML", &maint),
        ("MAINT/MNT_B04.DTD", b"<!-- synthetic -->"),
        ("MAINT/MAINT001.PDF", b"%PDF"),
        ("MAINT/ORG/MN001_01.DOCX", b"PK"),
        ("PLAN/PLAN.XML", &plan),
        ("PLAN/PLAN_B04.DTD", b"<!-- synthetic -->"),
        ("PLAN/PLAN0001.PDF", b"%PDF"),
        ("PLAN/ORG/PL001_01.XLSX", b"PK"),
        ("SCHEDULE/SCHEDULE.XML", &schedule),
        ("SCHEDULE/SCHD_B04.DTD", b"<!-- synthetic -->"),
        ("SCHEDULE/SCHD0001.PDF", b"%PDF"),
        ("SCHEDULE/ORG/SC001_01.XLSX", b"PK"),
        ("MEET/MEET.XML", &meet),
        ("MEET/MEET_B04.DTD", b"<!-- synthetic -->"),
        ("MEET/MEET0001.PDF", b"%PDF"),
        ("MEET/ORG/MT001_01.DOCX", b"PK"),
        ("MATERIAL/MATERIAL.XML", &material),
        ("MATERIAL/MTRL_B04.DTD", b"<!-- synthetic -->"),
        ("MATERIAL/MTRL0001.PDF", b"%PDF"),
        ("MATERIAL/ORG/MR001_01.DOCX", b"PK"),
        ("PROCESS/PROCESS.XML", &process),
        ("PROCESS/PROC_B04.DTD", b"<!-- synthetic -->"),
        ("PROCESS/PROC0001.PDF", b"%PDF"),
        ("PROCESS/ORG/PR001_01.DOCX", b"PK"),
        ("INSPECT/INSPECT.XML", &inspect),
        ("INSPECT/INSP_B04.DTD", b"<!-- synthetic -->"),
        ("INSPECT/INSP0001.PDF", b"%PDF"),
        ("INSPECT/ORG/IN001_01.DOCX", b"PK"),
        ("SALVAGE/SALVAGE.XML", &salvage),
        ("SALVAGE/SLVG_B04.DTD", b"<!-- synthetic -->"),
        ("SALVAGE/SLVG0001.PDF", b"%PDF"),
        ("SALVAGE/ORG/SL001_01.DOCX", b"PK"),
        ("OTHRS/OTHRS.XML", &othrs),
        ("OTHRS/OTHR_B04.DTD", b"<!-- synthetic -->"),
        ("OTHRS/OTHR0001.PDF", b"%PDF"),
        ("OTHRS/ORG/OT001_01.DOCX", b"PK"),
        // ICON・BORING は別要領のため、名前・階層規則の除外対象。
        ("ICON/SUB/nested-model.ifc", b"ISO-10303-21;"),
        ("BORING/SUB/bed-01.xml", b"<bed/>"),
    ];

    let report = run(CONST_PROFILE, "mlit-delivery-eizen-const", &files);
    assert_eq!(found(&report), []);
    assert_eq!(report.rules.len(), 38);
    assert!(
        report
            .rules
            .iter()
            .all(|rule| rule.findings == 0 && rule.unsupported == 0)
    );

    let zip = zumen_zip::write(&files).unwrap();
    let (zip_report, diag) = with_cx(|cx| {
        let package = read_zip(&zip, cx).unwrap();
        let (_, values) = zumen_profile::rules(
            &[("profile.json", CONST_PROFILE)],
            "mlit-delivery-eizen-const",
            "2021-03",
            cx,
        )
        .unwrap();
        check(&package, &values, cx).unwrap()
    });
    assert!(diag.is_empty(), "{diag:?}");
    assert_eq!(zip_report.rules, report.rules);
    assert_eq!(zip_report.findings, report.findings);
}

#[test]
fn eizen_const_detects_missing_dtd_bad_names_links_categories_and_characters() {
    // 禁止文字（全角英字・丸付き数字）を含む UTF-8 の工事管理ファイルと誤った DTD 名。
    let index = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE constdata SYSTEM "INDE_C09.DTD">
<constdata DTD_version="04"><工事情報><工事名称>庁舎Ａ①</工事名称></工事情報></constdata>
"#;
    let drawing = drawing_xml("DRAW04.DTD", "2", "MISSING.P21", "DR_MISS.DWG");
    let maint = doc_xml(
        "maintdata",
        "MNT_B03.DTD",
        Some("施工計画書"),
        "MAINT001.PDF",
        "MN001_01.DOCX",
    );
    let plan = doc_xml(
        "plandata",
        "PLAN_B04.DTD",
        None,
        "PLAN0001.PDF",
        "PL001_01.XLSX",
    );

    let report = run(
        CONST_PROFILE,
        "mlit-delivery-eizen-const",
        &[
            ("INDEX_C.XML", index.as_bytes()),
            // IDXC_B04.DTD は意図的に欠落
            ("DRAWINGF/DRAWINGF.XML", &drawing),
            ("DRAWINGF/DRAW_B04.DTD", b"<!-- synthetic -->"),
            ("DRAWINGF/EXTRA.P21", b"ISO-10303-21;"),
            ("MAINT/MAINT.XML", &maint),
            ("MAINT/MNT_B04.DTD", b"<!-- synthetic -->"),
            ("MAINT/MAINT001.PDF", b"%PDF"),
            ("MAINT/ORG/MN001_01.DOCX", b"PK"),
            ("MAINT/BAD-01.PDF", b"%PDF"),
            ("PLAN/PLAN.XML", &plan),
            ("PLAN/PLAN_B04.DTD", b"<!-- synthetic -->"),
            ("PLAN/PLAN0001.PDF", b"%PDF"),
            ("PLAN/ORG/PL001_01.XLSX", b"PK"),
            ("PLAN/SUB/DEEP01.PDF", b"%PDF"),
            ("PLAN/ORG/SUB/DEEP02.XLSX", b"PK"),
            ("MEET/M0000001.PDF", b"%PDF"),
        ],
    );

    let findings = found(&report);
    let expected = [
        (
            "name",
            codes::PROFILE_DELIVERY_NAME_INVALID,
            Severity::Warning,
        ),
        (
            "depth",
            codes::PROFILE_DELIVERY_NAME_INVALID,
            Severity::Warning,
        ),
        (
            "depth-org",
            codes::PROFILE_DELIVERY_NAME_INVALID,
            Severity::Warning,
        ),
        (
            "index",
            codes::PROFILE_DELIVERY_REQUIRED_INVALID,
            Severity::Error,
        ),
        (
            "meet",
            codes::PROFILE_DELIVERY_REQUIRED_INVALID,
            Severity::Error,
        ),
        (
            "link",
            codes::PROFILE_DELIVERY_LINK_INVALID,
            Severity::Error,
        ),
        (
            "unreferenced",
            codes::PROFILE_DELIVERY_UNREFERENCED_INVALID,
            Severity::Warning,
        ),
        (
            "characters",
            codes::PROFILE_DELIVERY_CHARACTERS_INVALID,
            Severity::Warning,
        ),
        (
            "doctype-index",
            codes::PROFILE_DELIVERY_DOCTYPE_INVALID,
            Severity::Error,
        ),
        (
            "doctype-drawingf",
            codes::PROFILE_DELIVERY_DOCTYPE_INVALID,
            Severity::Error,
        ),
        (
            "doctype-maint",
            codes::PROFILE_DELIVERY_DOCTYPE_INVALID,
            Severity::Error,
        ),
        (
            "drawingf-electronic-flag",
            codes::PROFILE_DELIVERY_STANDARD_INVALID,
            Severity::Error,
        ),
        (
            "category-maint",
            codes::PROFILE_DELIVERY_STANDARD_INVALID,
            Severity::Error,
        ),
        (
            "category-plan",
            codes::PROFILE_DELIVERY_STANDARD_UNSUPPORTED,
            Severity::Info,
        ),
    ];
    for item in expected {
        assert!(
            findings
                .iter()
                .any(|entry| entry.0 == item.0 && entry.1 == item.1 && entry.2 == item.2),
            "期待する指摘がない: {item:?} / 実際: {findings:?}"
        );
    }

    // ハイフンを含む名前（営繕要領 §7 で不可）と深さ違反が正しく対象を特定する。
    let bad_names: Vec<&str> = report
        .findings
        .iter()
        .filter(|finding| finding.rule == "name")
        .filter_map(|finding| name(&finding.diagnostic))
        .collect();
    assert_eq!(bad_names, ["MAINT/BAD-01.PDF"]);

    let bad_depth: Vec<&str> = report
        .findings
        .iter()
        .filter(|finding| finding.rule == "depth" || finding.rule == "depth-org")
        .filter_map(|finding| name(&finding.diagnostic))
        .collect();
    assert_eq!(
        bad_depth,
        ["PLAN/SUB/DEEP01.PDF", "PLAN/ORG/SUB/DEEP02.XLSX"]
    );

    // 欠落した必須ファイルに IDXC_B04.DTD と MEET/MEET.XML・MEET/MEET_B04.DTD が含まれる。
    let missing_required: Vec<&str> = report
        .findings
        .iter()
        .filter(|finding| finding.diagnostic.code() == codes::PROFILE_DELIVERY_REQUIRED_INVALID)
        .filter_map(|finding| name(&finding.diagnostic))
        .collect();
    assert_eq!(
        missing_required,
        ["IDXC_B04.DTD", "MEET/MEET.XML", "MEET/MEET_B04.DTD"]
    );
}

#[test]
fn eizen_design_conforming_and_violating_packages_are_checked() {
    let index = sjis(
        r#"<?xml version="1.0" encoding="Shift_JIS"?>
<!DOCTYPE gyomudata SYSTEM "IDXD_B04.DTD">
<gyomudata DTD_version="04">
  <業務情報><業務名称>庁舎基本設計業務</業務名称></業務情報>
</gyomudata>
"#,
    );
    let drawing = drawing_xml("DRAW_B04.DTD", "1", "DRAW001.P21", "DR001_01.DWG");
    let report_xml = doc_xml(
        "reportdata",
        "REP_B04.DTD",
        Some("実施設計"),
        "REPOR001.PDF",
        "RE001_01.XLSX",
    );

    let ok = run(
        DESIGN_PROFILE,
        "mlit-delivery-eizen-design",
        &[
            ("INDEX_D.XML", &index),
            ("IDXD_B04.DTD", b"<!-- synthetic -->"),
            ("DRAWING/DRAWING.XML", &drawing),
            ("DRAWING/DRAW_B04.DTD", b"<!-- synthetic -->"),
            ("DRAWING/DRAWING.XSL", b"<xsl/>"),
            ("DRAWING/DRAW001.P21", b"ISO-10303-21;"),
            ("DRAWING/LAYERL_S.PDF", b"%PDF"),
            ("DRAWING/ORG/DR001_01.DWG", b"AC1032"),
            ("DRAWING/ORG/LAYERL_O.XLSX", b"PK"),
            ("REPORT/REPORT.XML", &report_xml),
            ("REPORT/REP_B04.DTD", b"<!-- synthetic -->"),
            ("REPORT/REPOR001.PDF", b"%PDF"),
            ("REPORT/ORG/RE001_01.XLSX", b"PK"),
            ("ICON/BIM/model-01.ifc", b"ISO-10303-21;"),
            ("BORING/SUB/bed-01.xml", b"<bed/>"),
        ],
    );
    assert_eq!(found(&ok), []);
    assert_eq!(ok.rules.len(), 14);
    assert!(
        ok.rules
            .iter()
            .all(|rule| rule.findings == 0 && rule.unsupported == 0)
    );

    let bad_index = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE gyomudata SYSTEM "INDE_D08.DTD">
<gyomudata DTD_version="04"><業務情報><業務名称>設計業務１</業務名称></業務情報></gyomudata>
"#;
    let bad_drawing = sjis(
        r#"<?xml version="1.0" encoding="Shift_JIS"?>
<!DOCTYPE drawingdata SYSTEM "DRAW04.DTD">
<drawingdata DTD_version="04">
  <図面情報>
    <図面名称>配置図</図面名称>
    <図面ファイル名>DRAW999.P21</図面ファイル名>
  </図面情報>
</drawingdata>
"#,
    );
    let bad_report = doc_xml(
        "reportdata",
        "REP05.DTD",
        Some("独自協議分類"),
        "REPOR001.PDF",
        "MISSING.XLSX",
    );

    let bad = run(
        DESIGN_PROFILE,
        "mlit-delivery-eizen-design",
        &[
            ("INDEX_D.XML", bad_index.as_bytes()),
            ("DRAWING/DRAWING.XML", &bad_drawing),
            ("DRAWING/DRAW_B04.DTD", b"<!-- synthetic -->"),
            ("REPORT/REPORT.XML", &bad_report),
            ("REPORT/REPOR001.PDF", b"%PDF"),
            ("REPORT/EXTRA.PDF", b"%PDF"),
            ("REPORT/ORG/sub/bad.xlsx", b"PK"),
        ],
    );
    let findings = found(&bad);
    let expected = [
        (
            "name",
            codes::PROFILE_DELIVERY_NAME_INVALID,
            Severity::Warning,
        ),
        (
            "depth-org",
            codes::PROFILE_DELIVERY_NAME_INVALID,
            Severity::Warning,
        ),
        (
            "index",
            codes::PROFILE_DELIVERY_REQUIRED_INVALID,
            Severity::Error,
        ),
        (
            "report",
            codes::PROFILE_DELIVERY_REQUIRED_INVALID,
            Severity::Error,
        ),
        (
            "link",
            codes::PROFILE_DELIVERY_LINK_INVALID,
            Severity::Error,
        ),
        (
            "unreferenced",
            codes::PROFILE_DELIVERY_UNREFERENCED_INVALID,
            Severity::Warning,
        ),
        (
            "characters",
            codes::PROFILE_DELIVERY_CHARACTERS_INVALID,
            Severity::Warning,
        ),
        (
            "doctype-index",
            codes::PROFILE_DELIVERY_DOCTYPE_INVALID,
            Severity::Error,
        ),
        (
            "doctype-drawing",
            codes::PROFILE_DELIVERY_DOCTYPE_INVALID,
            Severity::Error,
        ),
        (
            "doctype-report",
            codes::PROFILE_DELIVERY_DOCTYPE_INVALID,
            Severity::Error,
        ),
        (
            "drawing-electronic-flag",
            codes::PROFILE_DELIVERY_STANDARD_UNSUPPORTED,
            Severity::Info,
        ),
        (
            "category-report",
            codes::PROFILE_DELIVERY_STANDARD_INVALID,
            Severity::Warning,
        ),
    ];
    for item in expected {
        assert!(
            findings
                .iter()
                .any(|entry| entry.0 == item.0 && entry.1 == item.1 && entry.2 == item.2),
            "期待する指摘がない: {item:?} / 実際: {findings:?}"
        );
    }
}

#[test]
fn eizen_check_stops_cleanly_on_work_budget_and_cancellation() {
    let index = const_index("IDXC_B04.DTD", "");
    let files: [(&str, &[u8]); 2] = [
        ("INDEX_C.XML", &index),
        ("IDXC_B04.DTD", b"<!-- synthetic -->"),
    ];
    let ((package, values), diag) = with_cx(|cx| {
        let package = read(&files, cx).unwrap();
        let (_, values) = zumen_profile::rules(
            &[("profile.json", CONST_PROFILE)],
            "mlit-delivery-eizen-const",
            "2021-03",
            cx,
        )
        .unwrap();
        (package, values)
    });
    assert!(diag.is_empty(), "{diag:?}");

    let mut tight = Budget::new(Limits::default().with(Kind::Work, Limit::Finite(1)));
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let stop = check(
        &package,
        &values,
        &mut Cx::new(&mut tight, &mut diag, &cancel),
    )
    .unwrap_err();
    assert!(
        matches!(stop, Stop::Exceeded(ref e) if e.kind == Kind::Work),
        "{stop:?}"
    );
    assert!(diag.is_empty());

    let mut default_budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancelled = CancelToken::new();
    cancelled.cancel();
    let stop = check(
        &package,
        &values,
        &mut Cx::new(&mut default_budget, &mut diag, &cancelled),
    )
    .unwrap_err();
    assert!(matches!(stop, Stop::Cancelled), "{stop:?}");
    assert!(diag.is_empty());
}
