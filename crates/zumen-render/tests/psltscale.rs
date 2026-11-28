//! issue #931 の再現条件（A3 横 420×297 mm、1:50・1:100 の 2 ビューポート、実線 150・空き 50）を
//! 自作 R2013 ASCII DXF から図面モデル・用紙シーン・SVG・254 dpi PNG まで通して検証する。
#![allow(clippy::indexing_slicing, clippy::unwrap_used)]

mod fixtures;

use fixtures::pixels;
use zumen_acad::{AcadLive, Dxf};
use zumen_base::{Budget, CancelToken, Cx, Diagnostics};
use zumen_drawing::{Origin, Palette, SheetId, SpaceId, ViewLineTypes};
use zumen_scene::{Chunking, Options as SceneOptions};
use zumen_sdk::{Codec, Lift};

/// A3 横 420×297 mm に幅 128 mm の 2 ビューポート（1:50・1:100）を並べた自作 R2013 ASCII DXF。
fn a3_dxf(psltscale: Option<i32>, ltscale: f64, model_entities: &str) -> Vec<u8> {
    let pslt = psltscale.map_or(String::new(), |v| format!("9\n$PSLTSCALE\n70\n{v}\n"));
    format!(
        "0\nSECTION\n2\nHEADER\n\
         9\n$ACADVER\n1\nAC1027\n\
         9\n$INSUNITS\n70\n4\n\
         9\n$LTSCALE\n40\n{ltscale:?}\n\
         {pslt}\
         9\n$PLIMMIN\n10\n0.0\n20\n0.0\n\
         9\n$PLIMMAX\n10\n420.0\n20\n297.0\n\
         9\n$HANDSEED\n5\nFFFF\n\
         0\nENDSEC\n\
         0\nSECTION\n2\nTABLES\n\
         0\nTABLE\n2\nLTYPE\n5\n5\n330\n0\n100\nAcDbSymbolTable\n70\n4\n\
         0\nLTYPE\n5\n14\n330\n5\n100\nAcDbSymbolTableRecord\n100\nAcDbLinetypeTableRecord\n\
         2\nByBlock\n70\n0\n3\n\n72\n65\n73\n0\n40\n0.0\n\
         0\nLTYPE\n5\n15\n330\n5\n100\nAcDbSymbolTableRecord\n100\nAcDbLinetypeTableRecord\n\
         2\nByLayer\n70\n0\n3\n\n72\n65\n73\n0\n40\n0.0\n\
         0\nLTYPE\n5\n16\n330\n5\n100\nAcDbSymbolTableRecord\n100\nAcDbLinetypeTableRecord\n\
         2\nContinuous\n70\n0\n3\nSolid\n72\n65\n73\n0\n40\n0.0\n\
         0\nLTYPE\n5\n17\n330\n5\n100\nAcDbSymbolTableRecord\n100\nAcDbLinetypeTableRecord\n\
         2\nDASH150\n70\n0\n3\nDash 150 Gap 50\n72\n65\n73\n2\n40\n200.0\n\
         49\n150.0\n74\n0\n49\n-50.0\n74\n0\n\
         0\nENDTAB\n\
         0\nTABLE\n2\nLAYER\n5\n2\n330\n0\n100\nAcDbSymbolTable\n70\n1\n\
         0\nLAYER\n5\n10\n330\n2\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n\
         2\n0\n70\n0\n62\n7\n6\nContinuous\n370\n-3\n\
         0\nENDTAB\n\
         0\nTABLE\n2\nBLOCK_RECORD\n5\n1\n330\n0\n100\nAcDbSymbolTable\n70\n3\n\
         0\nBLOCK_RECORD\n5\n1F\n330\n1\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n*Model_Space\n340\n22\n\
         0\nBLOCK_RECORD\n5\n1B\n330\n1\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n*Paper_Space\n340\n1E\n\
         0\nBLOCK_RECORD\n5\n200\n330\n1\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\nB2\n\
         0\nENDTAB\n\
         0\nENDSEC\n\
         0\nSECTION\n2\nBLOCKS\n\
         0\nBLOCK\n5\n20\n330\n1F\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\n*Model_Space\n70\n0\n10\n0.0\n20\n0.0\n30\n0.0\n3\n*Model_Space\n1\n\n\
         0\nENDBLK\n5\n21\n330\n1F\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n\
         0\nBLOCK\n5\n1C\n330\n1B\n100\nAcDbEntity\n67\n1\n8\n0\n100\nAcDbBlockBegin\n2\n*Paper_Space\n70\n0\n10\n0.0\n20\n0.0\n30\n0.0\n3\n*Paper_Space\n1\n\n\
         0\nENDBLK\n5\n1D\n330\n1B\n100\nAcDbEntity\n67\n1\n8\n0\n100\nAcDbBlockEnd\n\
         0\nBLOCK\n5\n210\n330\n200\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\nB2\n70\n0\n10\n0.0\n20\n0.0\n30\n0.0\n3\nB2\n1\n\n\
         0\nLINE\n5\n211\n330\n200\n100\nAcDbEntity\n8\n0\n6\nDASH150\n62\n1\n100\nAcDbLine\n\
         10\n0.0\n20\n0.0\n30\n0.0\n11\n2500.0\n21\n0.0\n31\n0.0\n\
         0\nENDBLK\n5\n212\n330\n200\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n\
         0\nENDSEC\n\
         0\nSECTION\n2\nENTITIES\n\
         0\nVIEWPORT\n5\n50\n330\n1B\n100\nAcDbEntity\n67\n1\n8\n0\n100\nAcDbViewport\n\
         10\n210.0\n20\n148.5\n30\n0.0\n40\n420.0\n41\n297.0\n68\n1\n69\n1\n\
         12\n210.0\n22\n148.5\n16\n0.0\n26\n0.0\n36\n1.0\n17\n0.0\n27\n0.0\n37\n0.0\n45\n297.0\n\
         0\nVIEWPORT\n5\n51\n330\n1B\n100\nAcDbEntity\n67\n1\n8\n0\n100\nAcDbViewport\n\
         10\n90.0\n20\n150.0\n30\n0.0\n40\n128.0\n41\n120.0\n68\n2\n69\n2\n\
         12\n2500.0\n22\n0.0\n16\n0.0\n26\n0.0\n36\n1.0\n17\n0.0\n27\n0.0\n37\n0.0\n45\n6000.0\n\
         0\nVIEWPORT\n5\n52\n330\n1B\n100\nAcDbEntity\n67\n1\n8\n0\n100\nAcDbViewport\n\
         10\n290.0\n20\n150.0\n30\n0.0\n40\n128.0\n41\n120.0\n68\n3\n69\n3\n\
         12\n2500.0\n22\n0.0\n16\n0.0\n26\n0.0\n36\n1.0\n17\n0.0\n27\n0.0\n37\n0.0\n45\n12000.0\n\
         {model_entities}\
         0\nENDSEC\n\
         0\nSECTION\n2\nOBJECTS\n\
         0\nDICTIONARY\n5\nC\n330\n0\n100\nAcDbDictionary\n281\n1\n3\nACAD_LAYOUT\n350\n1A\n\
         0\nDICTIONARY\n5\n1A\n330\nC\n100\nAcDbDictionary\n281\n1\n3\nModel\n350\n22\n3\nLayout1\n350\n1E\n\
         0\nLAYOUT\n5\n22\n330\n1A\n100\nAcDbPlotSettings\n44\n420.0\n45\n297.0\n142\n1.0\n143\n1.0\n70\n1024\n72\n1\n147\n1.0\n\
         100\nAcDbLayout\n1\nModel\n70\n1\n71\n0\n10\n0.0\n20\n0.0\n11\n420.0\n21\n297.0\n330\n1F\n\
         0\nLAYOUT\n5\n1E\n330\n1A\n100\nAcDbPlotSettings\n44\n420.0\n45\n297.0\n142\n1.0\n143\n1.0\n70\n0\n72\n1\n147\n1.0\n\
         100\nAcDbLayout\n1\nLayout1\n70\n1\n71\n1\n10\n0.0\n20\n0.0\n11\n420.0\n21\n297.0\n330\n1B\n\
         0\nENDSEC\n\
         0\nEOF\n"
    )
    .into_bytes()
}

fn line_entity(handle: &str, x0: f64, y0: f64, x1: f64, y1: f64, entity_scale: f64) -> String {
    format!(
        "0\nLINE\n5\n{handle}\n330\n1F\n100\nAcDbEntity\n8\n0\n6\nDASH150\n62\n1\n48\n{entity_scale:?}\n\
         100\nAcDbLine\n10\n{x0:?}\n20\n{y0:?}\n30\n0.0\n11\n{x1:?}\n21\n{y1:?}\n31\n0.0\n"
    )
}

fn build_sheet_scene(dxf_bytes: &[u8]) -> (Vec<u8>, Option<ViewLineTypes>) {
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let file = Dxf::read(dxf_bytes, &mut cx).unwrap();
    let drawing = file.lift(&mut cx).unwrap();
    assert!(cx.diag.is_empty(), "{:?}", cx.diag);
    let mode = drawing.view_line_types;

    // 文書エンジン（AcadLive）でも同じ図面モデルを得る。
    let live = AcadLive::open_dxf(dxf_bytes, &mut cx).unwrap();
    let live_drawing = live.drawing(&mut cx).unwrap();
    assert_eq!(live_drawing.view_line_types, drawing.view_line_types);
    assert_eq!(live_drawing.line_type_scale, drawing.line_type_scale);
    assert_eq!(live_drawing.sheets.len(), 1);
    assert_eq!(live_drawing.sheets[0].views.len(), 2);

    let scene = zumen_scene::build(
        &drawing,
        &SceneOptions {
            origin: Origin::Sheet(SheetId(0)),
            tolerance: None,
            print: true,
            region: None,
            palette: Palette::cad(),
            chunking: Chunking::DEFAULT,
        },
        &mut cx,
    )
    .unwrap();
    let live_scene = zumen_scene::build(
        &live_drawing,
        &SceneOptions {
            origin: Origin::Sheet(SheetId(0)),
            tolerance: None,
            print: true,
            region: None,
            palette: Palette::cad(),
            chunking: Chunking::DEFAULT,
        },
        &mut cx,
    )
    .unwrap();
    assert_eq!(scene.bytes, live_scene.bytes);
    (scene.bytes, mode)
}

/// 254 dpi（10 px/mm）でビューポート帯を PNG 描画し、中央行の着墨区間（mm）と間（mm）を測る。
fn measure_png_runs(scene_bytes: &[u8], vp_center_x_mm: f64, y_mm: f64) -> (Vec<f64>, Vec<f64>) {
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let opts = zumen_render::Options {
        width: 1280,
        height: 40,
        region: [
            vp_center_x_mm - 64.0,
            y_mm - 2.0,
            vp_center_x_mm + 64.0,
            y_mm + 2.0,
        ],
        dpi: 254.0,
        background: [255, 255, 255, 255],
        foreground: [0, 0, 0, 255],
    };
    let png = zumen_render::png(scene_bytes, &opts, &mut cx).unwrap();
    assert!(diag.is_empty(), "{diag:?}");
    let (width, height, rgba) = pixels(&png);
    assert_eq!((width, height), (1280, 40));
    let row = 20;
    let mut runs = Vec::new();
    let mut start: Option<usize> = None;
    for x in 0..width {
        let base = (row * width + x) * 4;
        // 赤線（ACI 1 = #ff0000）の着墨を白背景（#ffffff）から判別する。
        let inked = rgba[base + 1] < 200 && rgba[base + 2] < 200;
        match (start, inked) {
            (None, true) => start = Some(x),
            (Some(s), false) => {
                runs.push((s, x));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        runs.push((s, width));
    }
    let lengths = runs.iter().map(|(s, e)| (e - s) as f64 / 10.0).collect();
    let gaps = runs
        .windows(2)
        .map(|w| (w[1].0 - w[0].1) as f64 / 10.0)
        .collect();
    (lengths, gaps)
}

/// A3 全体（4200×2970、254 dpi）を SVG に描き、指定したビューポートの clipPath 内の線分本数を数える。
fn count_svg_strokes_in_clip(scene_bytes: &[u8], clip_id: &str) -> usize {
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let opts = zumen_render::Options {
        width: 4200,
        height: 2970,
        region: [0.0, 0.0, 420.0, 297.0],
        dpi: 254.0,
        background: [255, 255, 255, 255],
        foreground: [0, 0, 0, 255],
    };
    let svg = zumen_render::svg(scene_bytes, &opts, &mut cx).unwrap();
    assert!(diag.is_empty(), "{diag:?}");
    let text = std::str::from_utf8(&svg).unwrap();
    assert!(text.contains(&format!("<clipPath id=\"{clip_id}\"")));
    let marker = format!("clip-path=\"url(#{clip_id})\"");
    text.lines()
        .filter(|line| line.contains(&marker) && line.contains("<path fill=\"none\""))
        .count()
}

fn assert_near(actual: f64, expected: f64, tol: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{label}: got {actual}, expected {expected} (tol {tol})"
    );
}

#[test]
fn issue_931_a3_two_viewports_svg_and_png_match_autocad() {
    let line5000 = line_entity("300", 0.0, 0.0, 5000.0, 0.0, 1.0);

    // 1. $PSLTSCALE = 1 および未指定、$LTSCALE = 1、要素倍率 1 -> 1:50 で 100 mm、1:100 で 50 mm の実線各 1 区間
    for (setting, expected_mode) in [
        (Some(1), ViewLineTypes::Paper),
        (None, ViewLineTypes::DefaultPaper),
    ] {
        let dxf = a3_dxf(setting, 1.0, &line5000);
        let (scene, mode) = build_sheet_scene(&dxf);
        assert_eq!(mode, Some(expected_mode));
        assert_eq!(count_svg_strokes_in_clip(&scene, "p0"), 1);
        assert_eq!(count_svg_strokes_in_clip(&scene, "p1"), 1);
        let (l50, g50) = measure_png_runs(&scene, 90.0, 150.0);
        let (l100, g100) = measure_png_runs(&scene, 290.0, 150.0);
        assert_eq!(l50.len(), 1);
        assert!(g50.is_empty());
        assert_near(l50[0], 100.0, 0.2, "ps1 1:50");
        assert_eq!(l100.len(), 1);
        assert!(g100.is_empty());
        assert_near(l100[0], 50.0, 0.2, "ps1 1:100");
    }

    // 2. $PSLTSCALE = 0、$LTSCALE = 1、要素倍率 1 -> 1:50・1:100 とも 26 区間（両端 1.5/0.75、内部 3/1.5、間 1/0.5 mm）
    let dxf_ps0 = a3_dxf(Some(0), 1.0, &line5000);
    let (scene_ps0, mode_ps0) = build_sheet_scene(&dxf_ps0);
    assert_eq!(mode_ps0, Some(ViewLineTypes::Model));
    assert_eq!(count_svg_strokes_in_clip(&scene_ps0, "p0"), 26);
    assert_eq!(count_svg_strokes_in_clip(&scene_ps0, "p1"), 26);
    let (l50, g50) = measure_png_runs(&scene_ps0, 90.0, 150.0);
    assert_eq!(l50.len(), 26);
    assert_near(l50[0], 1.5, 0.2, "ps0 1:50 start");
    assert_near(l50[25], 1.5, 0.2, "ps0 1:50 end");
    assert!(
        l50[1..25].iter().all(|&v| (v - 3.0).abs() <= 0.2),
        "{l50:?}"
    );
    assert!(g50.iter().all(|&v| (v - 1.0).abs() <= 0.2), "{g50:?}");

    let (l100, g100) = measure_png_runs(&scene_ps0, 290.0, 150.0);
    assert_eq!(l100.len(), 26);
    assert_near(l100[0], 0.75, 0.2, "ps0 1:100 start");
    assert_near(l100[25], 0.75, 0.2, "ps0 1:100 end");
    assert!(
        l100[1..25].iter().all(|&v| (v - 1.5).abs() <= 0.2),
        "{l100:?}"
    );
    assert!(g100.iter().all(|&v| (v - 0.5).abs() <= 0.2), "{g100:?}");

    // 3. $PSLTSCALE = 1、$LTSCALE = 0.02、要素倍率 2 -> 1:50 で 13 区間（端 5、中 6、間 2）、1:100 で 7 区間（端 4、中 6、間 2）
    let line5000_e2 = line_entity("300", 0.0, 0.0, 5000.0, 0.0, 2.0);
    let dxf_combo = a3_dxf(Some(1), 0.02, &line5000_e2);
    let (scene_combo, _) = build_sheet_scene(&dxf_combo);
    assert_eq!(count_svg_strokes_in_clip(&scene_combo, "p0"), 13);
    assert_eq!(count_svg_strokes_in_clip(&scene_combo, "p1"), 7);
    let (l50, g50) = measure_png_runs(&scene_combo, 90.0, 150.0);
    assert_eq!(l50.len(), 13);
    assert_near(l50[0], 5.0, 0.2, "combo 1:50 start");
    assert_near(l50[12], 5.0, 0.2, "combo 1:50 end");
    assert!(
        l50[1..12].iter().all(|&v| (v - 6.0).abs() <= 0.2),
        "{l50:?}"
    );
    assert!(g50.iter().all(|&v| (v - 2.0).abs() <= 0.2), "{g50:?}");

    let (l100, g100) = measure_png_runs(&scene_combo, 290.0, 150.0);
    assert_eq!(l100.len(), 7);
    assert_near(l100[0], 4.0, 0.2, "combo 1:100 start");
    assert_near(l100[6], 4.0, 0.2, "combo 1:100 end");
    assert!(
        l100[1..6].iter().all(|&v| (v - 6.0).abs() <= 0.2),
        "{l100:?}"
    );
    assert!(g100.iter().all(|&v| (v - 2.0).abs() <= 0.2), "{g100:?}");

    // 4. 切り抜き前の位相: 長さ 10,000 mm（-2500..7500）は 1:50 の幅 128 mm 窓で両端 39 mm・間 50 mm の 2 区間。
    let clip10000 = line_entity("301", -2500.0, 0.0, 7500.0, 0.0, 1.0);
    let dxf_clip = a3_dxf(Some(1), 1.0, &clip10000);
    let (scene_clip, _) = build_sheet_scene(&dxf_clip);
    let (l50, g50) = measure_png_runs(&scene_clip, 90.0, 150.0);
    assert_eq!(l50.len(), 2);
    assert_near(l50[0], 39.0, 0.2, "clip 1:50 left");
    assert_near(l50[1], 39.0, 0.2, "clip 1:50 right");
    assert_near(g50[0], 50.0, 0.2, "clip 1:50 gap");
    let (l100, g100) = measure_png_runs(&scene_clip, 290.0, 150.0);
    assert_eq!(l100.len(), 1);
    assert!(g100.is_empty());
    assert_near(l100[0], 100.0, 0.2, "clip 1:100");

    // 5. 2 倍配置のブロック（2500 mm × 2 = 5000 mm）は直接の 5000 mm の線と一致する。
    let insert_b2 = "0\nINSERT\n5\n302\n330\n1F\n100\nAcDbEntity\n8\n0\n\
                     100\nAcDbBlockReference\n2\nB2\n10\n0.0\n20\n0.0\n30\n0.0\n41\n2.0\n42\n2.0\n43\n1.0\n";
    let dxf_blk = a3_dxf(Some(1), 0.02, insert_b2);
    let (scene_blk, _) = build_sheet_scene(&dxf_blk);
    let (l50, g50) = measure_png_runs(&scene_blk, 90.0, 150.0);
    assert_eq!(l50.len(), 26);
    assert_near(l50[0], 1.5, 0.2, "blk 1:50 start");
    assert_near(l50[25], 1.5, 0.2, "blk 1:50 end");
    assert!(g50.iter().all(|&v| (v - 1.0).abs() <= 0.2), "{g50:?}");
    let (l100, g100) = measure_png_runs(&scene_blk, 290.0, 150.0);
    assert_eq!(l100.len(), 13);
    assert_near(l100[0], 2.5, 0.2, "blk 1:100 start");
    assert_near(l100[12], 2.5, 0.2, "blk 1:100 end");
    assert!(g100.iter().all(|&v| (v - 1.0).abs() <= 0.2), "{g100:?}");

    // 6. モデル空間自体は $PSLTSCALE=0/1 の違いを受けない。
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let m0 = Dxf::read(&a3_dxf(Some(0), 1.0, &line5000), &mut cx)
        .unwrap()
        .lift(&mut cx)
        .unwrap();
    let m1 = Dxf::read(&a3_dxf(Some(1), 1.0, &line5000), &mut cx)
        .unwrap()
        .lift(&mut cx)
        .unwrap();
    let opts = SceneOptions {
        origin: Origin::Space(SpaceId(0)),
        tolerance: None,
        print: true,
        region: None,
        palette: Palette::cad(),
        chunking: Chunking::DEFAULT,
    };
    let s0 = zumen_scene::build(&m0, &opts, &mut cx).unwrap();
    let s1 = zumen_scene::build(&m1, &opts, &mut cx).unwrap();
    assert_eq!(s0.bytes, s1.bytes);
    assert_eq!(s0.counts.lines, 26);
}
