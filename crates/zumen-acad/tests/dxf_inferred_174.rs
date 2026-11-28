//! #174 DXF の「推定した扱い」を AutoCAD 2027 Core Console で校正した結果の回帰テスト。
//!
//! 1. `IMAGE` の切り抜き境界（14・24 の画素座標）と反転フラグ（290）。
//! 2. `PDFUNDERLAY` の切り抜き境界（11・21 の内容座標、非等方尺度・回転・2 点矩形・多角形）と
//!    反転フラグ（280 ビット 16）。
//! 3. `VIEWPORT` の注視点（17・27・37）が非零のときのビュー中心（`17 + 12`, `27 + 22`）と
//!    非有限検査・3D 視点/ねじれの拒否。
//! 4. `LAYOUT` の印刷単位が省略・画素（72 = 2）のときの `$INSUNITS` フォールバック、および
//!    `Dxf::write_as` の R12（`AC1009`）変換での未知ヘッダー変数・`DIMSTYLE`（5・140〜147・170〜178）・
//!    図形の後続版グループ・コード（90・140・170・280・290・370・420）の扱い。
#![cfg(feature = "drawing")]

use zumen_acad::{Dxf, DxfFile};
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, codes};
use zumen_drawing::{Drawing2D, Shape, UnderlayFrame, UnderlayKind};
use zumen_sdk::{Codec, Lift};

fn build_dxf(tags: &[(i16, &str)]) -> Vec<u8> {
    let mut out = String::new();
    for (code, value) in tags {
        out.push_str(&format!("{code}\n{value}\n"));
    }
    out.into_bytes()
}

#[cfg(test)]
fn lift_dxf(src: &[u8]) -> (Drawing2D, Diagnostics) {
    let mut diag = Diagnostics::new();
    let mut budget = Budget::default();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let file = Dxf::read(src, &mut cx).unwrap();
    let drawing = file.lift(&mut cx).unwrap();
    (drawing, diag)
}

#[cfg(test)]
fn read_dxf(src: &[u8]) -> DxfFile {
    let mut diag = Diagnostics::new();
    let mut budget = Budget::default();
    let cancel = CancelToken::new();
    Dxf::read(src, &mut Cx::new(&mut budget, &mut diag, &cancel)).unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn image_clip_vertices_and_inverted_flag_match_autocad_calibration() {
    // 8×8 画素、25° 回転、1 画素 = 5 mm、通常矩形 (71=1, 290=0) と反転多角形 (71=2, 290=1)
    let ang = 25.0_f64.to_radians();
    let (sin_a, cos_a) = (libm::sin(ang), libm::cos(ang));
    let ux = format!("{:.12}", 5.0 * cos_a);
    let uy = format!("{:.12}", 5.0 * sin_a);
    let vx = format!("{:.12}", -5.0 * sin_a);
    let vy = format!("{:.12}", 5.0 * cos_a);
    let src = build_dxf(&[
        (0, "SECTION"),
        (2, "HEADER"),
        (9, "$ACADVER"),
        (1, "AC1024"),
        (9, "$INSUNITS"),
        (70, "4"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "ENTITIES"),
        // 矩形切り抜き・通常 (290=0)
        (0, "IMAGE"),
        (5, "300"),
        (8, "0"),
        (10, "20.0"),
        (20, "20.0"),
        (30, "0.0"),
        (11, &ux),
        (21, &uy),
        (31, "0.0"),
        (12, &vx),
        (22, &vy),
        (32, "0.0"),
        (13, "8.0"),
        (23, "8.0"),
        (340, "403"),
        (70, "7"),
        (280, "1"),
        (71, "1"),
        (91, "2"),
        (14, "0.5"),
        (24, "0.5"),
        (14, "4.5"),
        (24, "5.5"),
        (290, "0"),
        // 多角形切り抜き・反転 (290=1)
        (0, "IMAGE"),
        (5, "301"),
        (8, "0"),
        (10, "20.0"),
        (20, "20.0"),
        (30, "0.0"),
        (11, &ux),
        (21, &uy),
        (31, "0.0"),
        (12, &vx),
        (22, &vy),
        (32, "0.0"),
        (13, "8.0"),
        (23, "8.0"),
        (340, "403"),
        (70, "7"),
        (280, "1"),
        (71, "2"),
        (91, "5"),
        (14, "0.5"),
        (24, "0.5"),
        (14, "6.5"),
        (24, "1.5"),
        (14, "5.5"),
        (24, "6.5"),
        (14, "1.5"),
        (24, "5.5"),
        (14, "0.5"),
        (24, "0.5"),
        (290, "1"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "OBJECTS"),
        (0, "IMAGEDEF"),
        (5, "403"),
        (1, "quad.png"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ]);

    let (drawing, diag) = lift_dxf(&src);
    assert!(diag.is_empty(), "{diag:?}");
    let elems = &drawing.spaces[0].elements;
    assert_eq!(elems.len(), 2);

    let Shape::Underlay(u0) = &elems[0].shape else {
        panic!("expected underlay")
    };
    assert_eq!(u0.kind, UnderlayKind::Image);
    assert!(u0.visible);
    let c0 = u0.clip.as_ref().unwrap();
    assert!(!c0.inverted);
    assert_eq!(c0.vertices, vec![[0.5, 0.5], [4.5, 5.5]]);
    let UnderlayFrame::Pixels {
        size,
        origin,
        right,
        top,
    } = &u0.frame
    else {
        panic!("expected Pixels frame")
    };
    assert_eq!(*size, [8.0, 8.0]);
    assert!(close(origin.x, 20.0) && close(origin.y, 20.0));
    assert!(close(right.x, 20.0 + 40.0 * cos_a));
    assert!(close(top.y, 20.0 + 40.0 * cos_a));

    let Shape::Underlay(u1) = &elems[1].shape else {
        panic!("expected underlay")
    };
    let c1 = u1.clip.as_ref().unwrap();
    assert!(c1.inverted);
    assert_eq!(c1.vertices.len(), 5);
    assert_eq!(c1.vertices[1], [6.5, 1.5]);
}

#[test]
fn pdfunderlay_clip_vertices_nonuniform_scale_and_inverted_bit16() {
    let src = build_dxf(&[
        (0, "SECTION"),
        (2, "HEADER"),
        (9, "$ACADVER"),
        (1, "AC1024"),
        (9, "$INSUNITS"),
        (70, "4"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "ENTITIES"),
        // 5 頂点多角形・通常 (280 = 2 | 1 = 3)
        (0, "PDFUNDERLAY"),
        (5, "300"),
        (8, "0"),
        (340, "404"),
        (10, "100.0"),
        (20, "20.0"),
        (30, "0.0"),
        (41, "30.0"),
        (42, "30.0"),
        (43, "30.0"),
        (50, "15.0"),
        (280, "3"),
        (11, "0.25"),
        (21, "0.15"),
        (11, "1.65"),
        (21, "0.20"),
        (11, "1.50"),
        (21, "0.85"),
        (11, "0.40"),
        (21, "0.80"),
        (11, "0.15"),
        (21, "0.50"),
        // 2 頂点矩形・非等方尺度 (41=35, 42=20)・反転 (280 = 2 | 1 | 16 = 19)
        (0, "PDFUNDERLAY"),
        (5, "301"),
        (8, "0"),
        (340, "404"),
        (10, "50.0"),
        (20, "30.0"),
        (30, "0.0"),
        (41, "35.0"),
        (42, "20.0"),
        (43, "1.0"),
        (50, "20.0"),
        (280, "19"),
        (11, "0.3"),
        (21, "0.2"),
        (11, "1.4"),
        (21, "0.8"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "OBJECTS"),
        (0, "PDFDEFINITION"),
        (5, "404"),
        (1, "grid.pdf"),
        (2, "1"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ]);

    let (drawing, diag) = lift_dxf(&src);
    assert!(diag.is_empty(), "{diag:?}");
    let elems = &drawing.spaces[0].elements;
    assert_eq!(elems.len(), 2);

    let Shape::Underlay(p0) = &elems[0].shape else {
        panic!("expected pdf underlay")
    };
    assert_eq!(p0.kind, UnderlayKind::Pdf);
    assert_eq!(p0.page.as_deref(), Some("1"));
    let c0 = p0.clip.as_ref().unwrap();
    assert!(!c0.inverted);
    assert_eq!(c0.vertices.len(), 5);

    let Shape::Underlay(p1) = &elems[1].shape else {
        panic!("expected pdf underlay")
    };
    let c1 = p1.clip.as_ref().unwrap();
    assert!(c1.inverted);
    assert_eq!(c1.vertices, vec![[0.3, 0.2], [1.4, 0.8]]);
    let UnderlayFrame::Scaled {
        origin,
        scale,
        rotation,
    } = &p1.frame
    else {
        panic!("expected Scaled frame")
    };
    assert!(close(origin.x, 50.0) && close(origin.y, 30.0));
    assert!(close(*rotation, 20.0));
    assert_eq!(scale.len(), 2);
}

#[test]
fn viewport_adds_target_xy_to_view_center_and_ignores_finite_target_z() {
    // AutoCAD 2027 印刷実測（VP2〜VP7）と完全一致する 6 ビューポートを検証する
    let src = build_dxf(&[
        (0, "SECTION"),
        (2, "HEADER"),
        (9, "$ACADVER"),
        (1, "AC1024"),
        (9, "$INSUNITS"),
        (70, "4"),
        (9, "$PLIMMIN"),
        (10, "0.0"),
        (20, "0.0"),
        (9, "$PLIMMAX"),
        (10, "240.0"),
        (20, "160.0"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "ENTITIES"),
        // VP2: 対照 target=(0,0,0), center=(100,50), scale=0.5, paper=(40,40)
        (0, "VIEWPORT"),
        (5, "392"),
        (8, "0"),
        (67, "1"),
        (69, "2"),
        (10, "40.0"),
        (20, "40.0"),
        (40, "50.0"),
        (41, "50.0"),
        (12, "100.0"),
        (22, "50.0"),
        (16, "0.0"),
        (26, "0.0"),
        (36, "1.0"),
        (17, "0.0"),
        (27, "0.0"),
        (37, "0.0"),
        (45, "100.0"),
        (51, "0.0"),
        // VP3: target=(100,50,0), center=(0,0), scale=0.5, paper=(110,40) -> (100,50) が中心
        (0, "VIEWPORT"),
        (5, "393"),
        (8, "0"),
        (67, "1"),
        (69, "3"),
        (10, "110.0"),
        (20, "40.0"),
        (40, "50.0"),
        (41, "50.0"),
        (12, "0.0"),
        (22, "0.0"),
        (16, "0.0"),
        (26, "0.0"),
        (36, "1.0"),
        (17, "100.0"),
        (27, "50.0"),
        (37, "0.0"),
        (45, "100.0"),
        (51, "0.0"),
        // VP4: target=(100,50,0), center=(+30,+40), scale=0.5, paper=(180,40) -> (130,90) が中心
        (0, "VIEWPORT"),
        (5, "394"),
        (8, "0"),
        (67, "1"),
        (69, "4"),
        (10, "180.0"),
        (20, "40.0"),
        (40, "50.0"),
        (41, "50.0"),
        (12, "30.0"),
        (22, "40.0"),
        (16, "0.0"),
        (26, "0.0"),
        (36, "1.0"),
        (17, "100.0"),
        (27, "50.0"),
        (37, "0.0"),
        (45, "100.0"),
        (51, "0.0"),
        // VP5: target=(100,50,0), center=(-20,+15), scale=0.5, paper=(40,110) -> (80,65) が中心
        (0, "VIEWPORT"),
        (5, "395"),
        (8, "0"),
        (67, "1"),
        (69, "5"),
        (10, "40.0"),
        (20, "110.0"),
        (40, "50.0"),
        (41, "50.0"),
        (12, "-20.0"),
        (22, "15.0"),
        (16, "0.0"),
        (26, "0.0"),
        (36, "1.0"),
        (17, "100.0"),
        (27, "50.0"),
        (37, "0.0"),
        (45, "100.0"),
        (51, "0.0"),
        // VP6: target=(100,50,25), center=(+30,+40), scale=0.5, paper=(110,110) -> Z 無影響で (130,90) が中心
        (0, "VIEWPORT"),
        (5, "396"),
        (8, "0"),
        (67, "1"),
        (69, "6"),
        (10, "110.0"),
        (20, "110.0"),
        (40, "50.0"),
        (41, "50.0"),
        (12, "30.0"),
        (22, "40.0"),
        (16, "0.0"),
        (26, "0.0"),
        (36, "1.0"),
        (17, "100.0"),
        (27, "50.0"),
        (37, "25.0"),
        (45, "100.0"),
        (51, "0.0"),
        // VP7: target=(100,50,0), center=(+30,+40), scale=1.0, paper=(180,110) -> (130,90) が中心
        (0, "VIEWPORT"),
        (5, "397"),
        (8, "0"),
        (67, "1"),
        (69, "7"),
        (10, "180.0"),
        (20, "110.0"),
        (40, "50.0"),
        (41, "50.0"),
        (12, "30.0"),
        (22, "40.0"),
        (16, "0.0"),
        (26, "0.0"),
        (36, "1.0"),
        (17, "100.0"),
        (27, "50.0"),
        (37, "0.0"),
        (45, "50.0"),
        (51, "0.0"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ]);

    let (drawing, diag) = lift_dxf(&src);
    assert!(diag.is_empty(), "{diag:?}");
    assert_eq!(drawing.sheets.len(), 1);
    let views = &drawing.sheets[0].views;
    assert_eq!(views.len(), 6);

    // 各ビューポートで期待中心モデル点が用紙中心へ写り、基準点 (100,50) が期待の用紙座標へ写ることを確かめる
    let checks = [
        (0, (100.0, 50.0), (40.0, 40.0), (40.0, 40.0)),
        (1, (100.0, 50.0), (110.0, 40.0), (110.0, 40.0)),
        (2, (130.0, 90.0), (180.0, 40.0), (165.0, 20.0)),
        (3, (80.0, 65.0), (40.0, 110.0), (50.0, 102.5)),
        (4, (130.0, 90.0), (110.0, 110.0), (95.0, 90.0)),
        (5, (130.0, 90.0), (180.0, 110.0), (150.0, 70.0)),
    ];
    for (idx, (cx, cy), (px, py), (rx, ry)) in checks {
        let t = views[idx].transform;
        let (ox, oy) = t.apply(cx, cy);
        assert!(
            close(ox, px) && close(oy, py),
            "vp[{idx}] center: ({ox}, {oy}) != ({px}, {py})"
        );
        let (mx, my) = t.apply(100.0, 50.0);
        assert!(
            close(mx, rx) && close(my, ry),
            "vp[{idx}] model(100,50): ({mx}, {my}) != ({rx}, {ry})"
        );
    }
}

#[test]
fn viewport_non_finite_target_or_center_sum_is_invalid() {
    let src = build_dxf(&[
        (0, "SECTION"),
        (2, "HEADER"),
        (9, "$INSUNITS"),
        (70, "4"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "ENTITIES"),
        // 12 + 17 が非有限になる
        (0, "VIEWPORT"),
        (5, "392"),
        (8, "0"),
        (67, "1"),
        (69, "2"),
        (10, "40.0"),
        (20, "40.0"),
        (40, "50.0"),
        (41, "50.0"),
        (12, "1e308"),
        (22, "0.0"),
        (17, "1e308"),
        (27, "0.0"),
        (37, "0.0"),
        (45, "50.0"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ]);
    let (drawing, diag) = lift_dxf(&src);
    assert!(drawing.sheets.is_empty());
    let codes_found: Vec<_> = diag.iter().map(|d| d.code()).collect();
    assert_eq!(codes_found, [codes::DXF_LIFT_INVALID]);
}

#[test]
fn layout_pixel_and_missing_plot_units_fall_back_to_insunits() {
    // 画素単位 (72=2) と印刷設定省略 (72 なし) の 2 レイアウトがどちらも $INSUNITS=1 (25.4 mm) へフォールバックする
    let src = build_dxf(&[
        (0, "SECTION"),
        (2, "HEADER"),
        (9, "$ACADVER"),
        (1, "AC1024"),
        (9, "$INSUNITS"),
        (70, "1"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "TABLES"),
        (0, "TABLE"),
        (2, "BLOCK_RECORD"),
        (0, "BLOCK_RECORD"),
        (5, "1F"),
        (2, "*Model_Space"),
        (0, "BLOCK_RECORD"),
        (5, "1B"),
        (2, "*Paper_Space"),
        (0, "BLOCK_RECORD"),
        (5, "2B"),
        (2, "*Paper_Space0"),
        (0, "ENDTAB"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "BLOCKS"),
        (0, "BLOCK"),
        (5, "2C"),
        (330, "2B"),
        (2, "*Paper_Space0"),
        (10, "0.0"),
        (20, "0.0"),
        (0, "LINE"),
        (5, "31"),
        (330, "2B"),
        (67, "1"),
        (8, "0"),
        (10, "0.0"),
        (20, "0.0"),
        (11, "2.0"),
        (21, "0.0"),
        (0, "ENDBLK"),
        (5, "2D"),
        (330, "2B"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "ENTITIES"),
        (0, "LINE"),
        (5, "30"),
        (330, "1B"),
        (67, "1"),
        (8, "0"),
        (10, "0.0"),
        (20, "0.0"),
        (11, "1.0"),
        (21, "0.0"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "OBJECTS"),
        // 72=2（画素単位）
        (0, "LAYOUT"),
        (5, "1E"),
        (330, "1A"),
        (100, "AcDbPlotSettings"),
        (1, ""),
        (142, "1.0"),
        (143, "1.0"),
        (70, "688"),
        (72, "2"),
        (147, "1.0"),
        (100, "AcDbLayout"),
        (1, "PixelLayout"),
        (71, "1"),
        (10, "0.0"),
        (20, "0.0"),
        (11, "10.0"),
        (21, "8.0"),
        (330, "1B"),
        // 印刷設定の 72/142/143/147 を省略
        (0, "LAYOUT"),
        (5, "2E"),
        (330, "1A"),
        (100, "AcDbPlotSettings"),
        (1, ""),
        (100, "AcDbLayout"),
        (1, "NoPlotUnits"),
        (71, "2"),
        (10, "0.0"),
        (20, "0.0"),
        (11, "10.0"),
        (21, "8.0"),
        (330, "2B"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ]);

    let (drawing, diag) = lift_dxf(&src);
    assert!(diag.is_empty(), "{diag:?}");
    assert_eq!(drawing.sheets.len(), 2);
    // PixelLayout (sheet 0): 1 単位 -> 25.4 mm
    let Shape::Line { end, .. } = &drawing.sheets[0].elements[0].shape else {
        panic!("expected line")
    };
    assert!(close(end.x, 25.4));
    // NoPlotUnits (sheet 1): 2 単位 -> 50.8 mm、用紙サイズは 10×8 インチ = 254×203.2 mm
    let Shape::Line { end, .. } = &drawing.sheets[1].elements[0].shape else {
        panic!("expected line")
    };
    assert!(close(end.x, 50.8));
    let [w, h] = drawing.sheets[1].size.unwrap();
    assert!(close(w.0, 254.0) && close(h.0, 203.2));
}

#[test]
fn r12_write_as_preserves_dimstyle_codes_and_unknown_r12_header_vars() {
    let src = build_dxf(&[
        (0, "SECTION"),
        (2, "HEADER"),
        (9, "$ACADVER"),
        (1, "AC1032"),
        (9, "$ZUMENFOO"),
        (70, "42"),
        (9, "$ZUMENPOST"),
        (280, "1"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "TABLES"),
        (0, "TABLE"),
        (2, "DIMSTYLE"),
        (5, "A"),
        (330, "0"),
        (100, "AcDbSymbolTable"),
        (70, "1"),
        (100, "AcDbDimStyleTable"),
        (71, "0"),
        (0, "DIMSTYLE"),
        (105, "2A"),
        (330, "A"),
        (100, "AcDbSymbolTableRecord"),
        (100, "AcDbDimStyleTableRecord"),
        (2, "Standard"),
        (70, "0"),
        (5, ""),
        (40, "1.0"),
        (140, "2.5"),
        (147, "0.625"),
        (173, "0"),
        (178, "7"),
        (271, "2"),
        (340, "11"),
        (0, "ENDTAB"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "ENTITIES"),
        (0, "LINE"),
        (5, "30"),
        (330, "1F"),
        (100, "AcDbEntity"),
        (8, "0"),
        (370, "25"),
        (140, "9.0"),
        (100, "AcDbLine"),
        (10, "0.0"),
        (20, "0.0"),
        (11, "10.0"),
        (21, "0.0"),
        (999, "comment"),
        (1001, "ZUMENAPP"),
        (1000, "hello"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ]);

    let file = read_dxf(&src);
    let mut out = Vec::new();
    let mut diag = Diagnostics::new();
    let mut budget = Budget::default();
    let cancel = CancelToken::new();
    Dxf::write_as(
        &file,
        b"AC1009",
        &mut out,
        &mut Cx::new(&mut budget, &mut diag, &cancel),
    )
    .unwrap();
    let text = String::from_utf8(out).unwrap();
    // 未知ヘッダー変数のうち R12 範囲 ($ZUMENFOO 70) は残り、範囲外 ($ZUMENPOST 280) は落ちる
    assert!(text.contains("$ZUMENFOO\n70\n42\n"), "{text}");
    assert!(!text.contains("$ZUMENPOST"), "{text}");
    // DIMSTYLE の 5 (DIMBLK)・140・147・173・178 は保ち、後続版の 271・340 と 105 は除く
    assert!(text.contains("5\n\n"), "DIMSTYLE code 5 missing:\n{text}");
    assert!(text.contains("140\n2.5\n"), "{text}");
    assert!(text.contains("147\n0.625\n"), "{text}");
    assert!(text.contains("173\n0\n"), "{text}");
    assert!(text.contains("178\n7\n"), "{text}");
    assert!(!text.contains("271\n2\n"), "{text}");
    assert!(!text.contains("340\n11\n"), "{text}");
    assert!(!text.contains("105\n2A\n"), "{text}");
    // LINE の 999・1001/1000 は保ち、LINE 上の 370・140 は落とす（AutoCAD 2027 は LINE の 140 を拒否する）
    assert!(text.contains("999\ncomment\n"), "{text}");
    assert!(text.contains("1001\nZUMENAPP\n"), "{text}");
    assert!(!text.contains("370\n25\n"), "{text}");
    assert!(!text.contains("140\n9.0\n"), "{text}");

    let dropped: Vec<_> = diag
        .iter()
        .map(|d| {
            let ps: Vec<String> = d.params().iter().map(|(_, v)| format!("{v:?}")).collect();
            (d.code(), ps.join(" "))
        })
        .collect();
    assert!(
        dropped.contains(&(
            codes::DXF_HEADER_VARIABLE_DROPPED,
            r#"Text("$ZUMENPOST")"#.to_owned()
        )),
        "{dropped:?}"
    );
    assert!(
        dropped.contains(&(
            codes::DXF_GROUP_CODE_DROPPED,
            r#"Text("DIMSTYLE") Int(271)"#.to_owned()
        )),
        "{dropped:?}"
    );
    assert!(
        dropped.contains(&(
            codes::DXF_GROUP_CODE_DROPPED,
            r#"Text("LINE") Int(140)"#.to_owned()
        )),
        "{dropped:?}"
    );
    assert!(
        dropped.contains(&(
            codes::DXF_GROUP_CODE_DROPPED,
            r#"Text("LINE") Int(370)"#.to_owned()
        )),
        "{dropped:?}"
    );
}
