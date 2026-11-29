//! HATCH 楕円弧（72 = 3）・円弧（72 = 2）境界の L2 リフト・書き戻しの回帰テスト。
//!
//! AutoCAD 2027 Core Console の実測（`AREA`・`DWG To PDF.pc3`・R2000/R2004/R2018 DWG）に合わせ、
//! 楕円弧の長軸極角 ↔ 離心角の換算と、時計回り（73 = 0）の 360° 反転規約を
//! DXF・合成 R2000 DWG・`lower_to_dxf`・`Edit::Add` の各経路で決定的に検証する。
//! 環境変数 `ZUMEN_HATCH_L2_VERIFY_DIR` を指定して `#[ignore]` テストを実行すると、
//! `xtask/verify/hatch_elliptic/verify.py` の往復検証用ファイルも生成する。
#![cfg(feature = "drawing")]

use std::f64::consts::PI;
use std::path::PathBuf;
use zumen_acad::{
    AcadDb, Data, Dwg, DwgFile, Dxf, DxfFile, Object, Origin, Section, Value, lift_drawing,
    lower_to_dxf,
};
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Key, Ref, codes};
use zumen_drawing::{
    Boundary, Changes, Drawing2D, Edge, Edit, Element, Fill, Hatch, HatchLoop, Inherit, Islands,
    LayerId, Length, ModelLength, ModelPoint, Placed, Shape, SpaceId, Style, id,
};
use zumen_sdk::{Apply, Codec, Lift};

const MODEL: SpaceId = SpaceId(0);
const ELLIPSE_A: f64 = 20.0;
const ELLIPSE_RATIO: f64 = 0.4;
const ELLIPSE_ROT_DEG: f64 = 25.0;
const ARC_R: f64 = 15.0;

#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    handle: &'static str,
    kind: u8, // 2 = Arc, 3 = Elliptic
    center: [f64; 2],
    major: [f64; 2], // Arc は [radius, 0.0]
    ratio: f64,
    start_dxf: f64,
    end_dxf: f64,
    ccw: bool,
    full: bool,
    autocad_area: f64,
    /// 弦を持つ部分弧のとき、弧の中点が局所座標でどちら側にあるべきか（`[sign_x, sign_y]`、`0` は不問）
    local_mid_sign: [i8; 2],
}

fn rotated_major(a: f64, rot_deg: f64) -> [f64; 2] {
    let rad = rot_deg * (PI / 180.0);
    [a * libm::cos(rad), a * libm::sin(rad)]
}

fn polar_deg_to_param_deg(polar_deg: f64, ratio: f64) -> f64 {
    if ratio == 1.0 {
        return polar_deg;
    }
    let rem = polar_deg.rem_euclid(180.0);
    if rem == 0.0 || rem == 90.0 {
        return polar_deg;
    }
    let rad = rem * (PI / 180.0);
    let s = libm::sin(rad);
    let c = libm::cos(rad);
    polar_deg + libm::atan2((1.0 - ratio) * s * c, ratio * c * c + s * s) * (180.0 / PI)
}

fn ellipse_point_param(center: [f64; 2], major: [f64; 2], ratio: f64, param_deg: f64) -> [f64; 2] {
    let v = [-major[1] * ratio, major[0] * ratio];
    let t = param_deg * (PI / 180.0);
    let (c, s) = (libm::cos(t), libm::sin(t));
    [
        center[0] + major[0] * c + v[0] * s,
        center[1] + major[1] * c + v[1] * s,
    ]
}

fn circle_point(center: [f64; 2], radius: f64, deg: f64) -> [f64; 2] {
    let a = deg * (PI / 180.0);
    [
        center[0] + radius * libm::cos(a),
        center[1] + radius * libm::sin(a),
    ]
}

fn case_endpoints(c: &Case) -> ([f64; 2], [f64; 2]) {
    let ps = if c.ccw {
        c.start_dxf
    } else {
        360.0 - c.start_dxf
    };
    let pe = if c.ccw { c.end_dxf } else { 360.0 - c.end_dxf };
    if c.kind == 3 {
        let ts = polar_deg_to_param_deg(ps, c.ratio);
        let te = polar_deg_to_param_deg(pe, c.ratio);
        (
            ellipse_point_param(c.center, c.major, c.ratio, ts),
            ellipse_point_param(c.center, c.major, c.ratio, te),
        )
    } else {
        let r = libm::hypot(c.major[0], c.major[1]);
        (circle_point(c.center, r, ps), circle_point(c.center, r, pe))
    }
}

fn cases() -> Vec<Case> {
    let rot = rotated_major(ELLIPSE_A, ELLIPSE_ROT_DEG);
    let unrot = [ELLIPSE_A, 0.0];
    vec![
        Case {
            name: "rot25_ccw_30_150",
            handle: "301",
            kind: 3,
            center: [30.0, 30.0],
            major: rot,
            ratio: ELLIPSE_RATIO,
            start_dxf: 30.0,
            end_dxf: 150.0,
            ccw: true,
            full: false,
            autocad_area: 22.0430846329,
            local_mid_sign: [0, 1],
        },
        Case {
            name: "rot25_ccw_300_60",
            handle: "302",
            kind: 3,
            center: [80.0, 30.0],
            major: rot,
            ratio: ELLIPSE_RATIO,
            start_dxf: 300.0,
            end_dxf: 60.0,
            ccw: true,
            full: false,
            autocad_area: 179.9341296138,
            local_mid_sign: [1, 0],
        },
        Case {
            name: "rot25_ccw_300_420",
            handle: "303",
            kind: 3,
            center: [130.0, 30.0],
            major: rot,
            ratio: ELLIPSE_RATIO,
            start_dxf: 300.0,
            end_dxf: 420.0,
            ccw: true,
            full: false,
            autocad_area: 179.9341296138,
            local_mid_sign: [1, 0],
        },
        Case {
            name: "rot25_ccw_neg60_60",
            handle: "30B",
            kind: 3,
            center: [180.0, 130.0],
            major: rot,
            ratio: ELLIPSE_RATIO,
            start_dxf: -60.0,
            end_dxf: 60.0,
            ccw: true,
            full: false,
            autocad_area: 179.9341296138,
            local_mid_sign: [1, 0],
        },
        Case {
            name: "rot25_cw_20_110",
            handle: "304",
            kind: 3,
            center: [180.0, 30.0],
            major: rot,
            ratio: ELLIPSE_RATIO,
            start_dxf: 20.0,
            end_dxf: 110.0,
            ccw: false,
            full: false,
            autocad_area: 11.8576066667,
            local_mid_sign: [1, -1],
        },
        Case {
            name: "rot25_cw_300_60",
            handle: "305",
            kind: 3,
            center: [30.0, 80.0],
            major: rot,
            ratio: ELLIPSE_RATIO,
            start_dxf: 300.0,
            end_dxf: 60.0,
            ccw: false,
            full: false,
            autocad_area: 179.9341296138,
            local_mid_sign: [1, 0],
        },
        Case {
            name: "unrot_cw_110_20",
            handle: "306",
            kind: 3,
            center: [80.0, 80.0],
            major: unrot,
            ratio: ELLIPSE_RATIO,
            start_dxf: 110.0,
            end_dxf: 20.0,
            ccw: false,
            full: false,
            autocad_area: 490.7972179077,
            local_mid_sign: [-1, 1],
        },
        Case {
            name: "unrot_cw_neg30_60",
            handle: "307",
            kind: 3,
            center: [130.0, 80.0],
            major: unrot,
            ratio: ELLIPSE_RATIO,
            start_dxf: -30.0,
            end_dxf: 60.0,
            ccw: false,
            full: false,
            autocad_area: 125.5109767634,
            local_mid_sign: [1, 0],
        },
        Case {
            name: "rot25_full_ccw",
            handle: "308",
            kind: 3,
            center: [180.0, 80.0],
            major: rot,
            ratio: ELLIPSE_RATIO,
            start_dxf: 0.0,
            end_dxf: 360.0,
            ccw: true,
            full: true,
            autocad_area: PI * ELLIPSE_A * (ELLIPSE_A * ELLIPSE_RATIO),
            local_mid_sign: [0, 0],
        },
        Case {
            name: "rot25_full_cw",
            handle: "309",
            kind: 3,
            center: [30.0, 130.0],
            major: rot,
            ratio: ELLIPSE_RATIO,
            start_dxf: 0.0,
            end_dxf: 360.0,
            ccw: false,
            full: true,
            autocad_area: PI * ELLIPSE_A * (ELLIPSE_A * ELLIPSE_RATIO),
            local_mid_sign: [0, 0],
        },
        Case {
            name: "full_cw_360_0",
            handle: "30C",
            kind: 3,
            center: [130.0, 130.0],
            major: rot,
            ratio: ELLIPSE_RATIO,
            start_dxf: 360.0,
            end_dxf: 0.0,
            ccw: false,
            full: true,
            autocad_area: PI * ELLIPSE_A * (ELLIPSE_A * ELLIPSE_RATIO),
            local_mid_sign: [0, 0],
        },
        Case {
            name: "full_ccw_30_390",
            handle: "30D",
            kind: 3,
            center: [230.0, 130.0],
            major: rot,
            ratio: ELLIPSE_RATIO,
            start_dxf: 30.0,
            end_dxf: 390.0,
            ccw: true,
            full: true,
            autocad_area: PI * ELLIPSE_A * (ELLIPSE_A * ELLIPSE_RATIO),
            local_mid_sign: [0, 0],
        },
        Case {
            name: "arc_cw_20_110",
            handle: "30A",
            kind: 2,
            center: [80.0, 130.0],
            major: [ARC_R, 0.0],
            ratio: 1.0,
            start_dxf: 20.0,
            end_dxf: 110.0,
            ccw: false,
            full: false,
            autocad_area: 64.2145867644,
            local_mid_sign: [1, -1],
        },
    ]
}

fn dxf_for_cases(list: &[Case]) -> Vec<u8> {
    let mut tags: Vec<(i16, String)> = vec![
        (0, "SECTION".into()),
        (2, "HEADER".into()),
        (9, "$ACADVER".into()),
        (1, "AC1024".into()),
        (9, "$INSUNITS".into()),
        (70, "4".into()),
        (0, "ENDSEC".into()),
        (0, "SECTION".into()),
        (2, "ENTITIES".into()),
    ];
    for c in list {
        tags.extend([
            (0, "HATCH".into()),
            (5, c.handle.into()),
            (8, "0".into()),
            (10, "0.0".into()),
            (20, "0.0".into()),
            (30, "0.0".into()),
            (2, "SOLID".into()),
            (70, "1".into()),
            (71, "0".into()),
            (91, "1".into()),
            (92, "1".into()),
            (93, if c.full { "1" } else { "2" }.into()),
        ]);
        if c.kind == 3 {
            tags.extend([
                (72, "3".into()),
                (10, format!("{:.15}", c.center[0])),
                (20, format!("{:.15}", c.center[1])),
                (11, format!("{:.15}", c.major[0])),
                (21, format!("{:.15}", c.major[1])),
                (40, format!("{:.15}", c.ratio)),
                (50, format!("{:.15}", c.start_dxf)),
                (51, format!("{:.15}", c.end_dxf)),
                (73, if c.ccw { "1" } else { "0" }.into()),
            ]);
        } else {
            tags.extend([
                (72, "2".into()),
                (10, format!("{:.15}", c.center[0])),
                (20, format!("{:.15}", c.center[1])),
                (40, format!("{:.15}", libm::hypot(c.major[0], c.major[1]))),
                (50, format!("{:.15}", c.start_dxf)),
                (51, format!("{:.15}", c.end_dxf)),
                (73, if c.ccw { "1" } else { "0" }.into()),
            ]);
        }
        if !c.full {
            let (p0, p1) = case_endpoints(c);
            tags.extend([
                (72, "1".into()),
                (10, format!("{:.15}", p1[0])),
                (20, format!("{:.15}", p1[1])),
                (11, format!("{:.15}", p0[0])),
                (21, format!("{:.15}", p0[1])),
            ]);
        }
        tags.extend([
            (97, "0".into()),
            (75, "0".into()),
            (76, "1".into()),
            (98, "1".into()),
            (10, format!("{:.15}", c.center[0])),
            (20, format!("{:.15}", c.center[1])),
        ]);
    }
    tags.extend([(0, "ENDSEC".into()), (0, "EOF".into())]);
    tags.iter()
        .map(|(code, val)| format!("{code:>3}\n{val}\n"))
        .collect::<String>()
        .into_bytes()
}

#[cfg(test)]
fn lift_dxf(bytes: &[u8]) -> (Drawing2D, Diagnostics) {
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let file = Dxf::read(bytes, &mut cx).unwrap();
    let drawing = file.lift(&mut cx).unwrap();
    (drawing, diag)
}

#[cfg(test)]
fn poly_area(pts: &[[f64; 2]]) -> f64 {
    let mut sum = 0.0;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    (0.5 * sum).abs()
}

#[cfg(test)]
fn sample_hatch_loop(edges: &[Edge<ModelPoint>], tol: f64) -> Vec<[f64; 2]> {
    let mut pts = Vec::new();
    for edge in edges {
        match edge {
            Edge::Elliptic {
                center,
                major,
                ratio,
                start,
                end,
                counterclockwise,
            } => {
                let sweep = zumen_geom2d::sweep(*start, *end, *counterclockwise);
                zumen_geom2d::ellipse(
                    [center.x, center.y],
                    [major.x, major.y],
                    *ratio,
                    *start,
                    sweep,
                    tol,
                    &mut pts,
                );
            }
            Edge::Arc {
                center,
                radius,
                start,
                end,
                counterclockwise,
            } => {
                let r = match radius {
                    Length::Model(m) => m.value,
                    Length::Paper(p) => p.0,
                };
                let sweep = zumen_geom2d::sweep(*start, *end, *counterclockwise);
                zumen_geom2d::arc([center.x, center.y], r, *start, sweep, tol, &mut pts);
            }
            Edge::Line { start, end } => {
                if pts.is_empty() {
                    pts.push([start.x, start.y]);
                }
                pts.push([end.x, end.y]);
            }
            _ => panic!("unexpected edge: {edge:?}"),
        }
    }
    pts
}

fn assert_near(actual: f64, expected: f64, tol: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{label}: actual={actual}, expected={expected}, diff={}",
        (actual - expected).abs()
    );
}

#[test]
fn dxf_hatch_elliptic_and_arc_lift_matches_autocad_2027_geometry() {
    let list = cases();
    let dxf = dxf_for_cases(&list);
    let (drawing, diag) = lift_dxf(&dxf);
    assert!(diag.is_empty(), "unexpected diagnostics: {diag:?}");

    let elements = &drawing.spaces[0].elements;
    assert_eq!(elements.len(), list.len());

    for (c, el) in list.iter().zip(elements) {
        let Shape::Hatch(hatch) = &el.shape else {
            panic!("{}: expected Hatch", c.name);
        };
        let Boundary::Edges(edges) = &hatch.loops[0].boundary else {
            panic!("{}: expected edge boundary", c.name);
        };
        let pts = sample_hatch_loop(edges, 1e-5);
        let area = poly_area(&pts);
        assert_near(area, c.autocad_area, 0.02, &format!("{} area", c.name));

        if !c.full {
            let (exp_start, exp_end) = case_endpoints(c);
            let mut curve_pts = Vec::new();
            sample_hatch_loop(&edges[..1], 1e-5)
                .into_iter()
                .for_each(|p| curve_pts.push(p));
            let first = curve_pts.first().copied().unwrap();
            let last = curve_pts.last().copied().unwrap();
            assert_near(
                libm::hypot(first[0] - exp_start[0], first[1] - exp_start[1]),
                0.0,
                1e-10,
                &format!("{} start endpoint", c.name),
            );
            assert_near(
                libm::hypot(last[0] - exp_end[0], last[1] - exp_end[1]),
                0.0,
                1e-10,
                &format!("{} end endpoint", c.name),
            );
            // 弧の中点が局所座標の期待側にあることを確かめる（CW の鏡像反転を直接検証）
            let mid = curve_pts[curve_pts.len() / 2];
            let dx = mid[0] - c.center[0];
            let dy = mid[1] - c.center[1];
            let a = libm::hypot(c.major[0], c.major[1]);
            let ux = c.major[0] / a;
            let uy = c.major[1] / a;
            let local_x = dx * ux + dy * uy;
            let local_y = -dx * uy + dy * ux;
            if c.local_mid_sign[0] != 0 {
                assert!(
                    local_x * f64::from(c.local_mid_sign[0]) > 0.0,
                    "{}: local_x={local_x} expected sign {}",
                    c.name,
                    c.local_mid_sign[0]
                );
            }
            if c.local_mid_sign[1] != 0 {
                assert!(
                    local_y * f64::from(c.local_mid_sign[1]) > 0.0,
                    "{}: local_y={local_y} expected sign {}",
                    c.name,
                    c.local_mid_sign[1]
                );
            }
        }
    }
}

#[test]
fn cardinal_and_circle_angles_are_preserved_bit_for_bit() {
    let cardinal_angles: &[(f64, f64)] = &[
        (-180.0, 0.0),
        (-90.0, 90.0),
        (0.0, 180.0),
        (90.0, 270.0),
        (0.0, 360.0),
        (360.0, 0.0),
        (180.0, 450.0),
    ];
    let mut list = Vec::new();
    for (idx, &(s, e)) in cardinal_angles.iter().enumerate() {
        let full = (e - s).abs() == 360.0;
        list.push(Case {
            name: "cardinal_ccw",
            handle: Box::leak(format!("{:X}", 0x400 + idx * 2).into_boxed_str()),
            kind: 3,
            center: [0.0, 0.0],
            major: [20.0, 0.0],
            ratio: 0.4,
            start_dxf: s,
            end_dxf: e,
            ccw: true,
            full,
            autocad_area: 0.0,
            local_mid_sign: [0, 0],
        });
        list.push(Case {
            name: "circle_ccw",
            handle: Box::leak(format!("{:X}", 0x401 + idx * 2).into_boxed_str()),
            kind: 3,
            center: [0.0, 0.0],
            major: [20.0, 0.0],
            ratio: 1.0,
            start_dxf: s + 17.5,
            end_dxf: e + 17.5,
            ccw: true,
            full,
            autocad_area: 0.0,
            local_mid_sign: [0, 0],
        });
    }
    let dxf = dxf_for_cases(&list);
    let (drawing, diag) = lift_dxf(&dxf);
    assert!(diag.is_empty(), "{diag:?}");
    for (c, el) in list.iter().zip(&drawing.spaces[0].elements) {
        let Shape::Hatch(hatch) = &el.shape else {
            panic!();
        };
        let Boundary::Edges(edges) = &hatch.loops[0].boundary else {
            panic!();
        };
        let Edge::Elliptic { start, end, .. } = edges[0] else {
            panic!();
        };
        assert_eq!(start, c.start_dxf, "exact start for {}", c.name);
        assert_eq!(end, c.end_dxf, "exact end for {}", c.name);
    }

    // 30°..390°（非軸角の全周）も差が厳密に 360.0 で保たれ、lower_to_dxf を通る
    let full_non_cardinal = vec![Case {
        name: "full_30_390",
        handle: "4F0",
        kind: 3,
        center: [0.0, 0.0],
        major: [20.0, 0.0],
        ratio: 0.4,
        start_dxf: 30.0,
        end_dxf: 390.0,
        ccw: true,
        full: true,
        autocad_area: 0.0,
        local_mid_sign: [0, 0],
    }];
    let (d2, diag2) = lift_dxf(&dxf_for_cases(&full_non_cardinal));
    assert!(diag2.is_empty(), "{diag2:?}");
    let Shape::Hatch(h) = &d2.spaces[0].elements[0].shape else {
        panic!();
    };
    let Boundary::Edges(edges) = &h.loops[0].boundary else {
        panic!();
    };
    let Edge::Elliptic { start, end, .. } = edges[0] else {
        panic!();
    };
    assert_eq!(end - start, 360.0);

    let mut budget = Budget::default();
    let mut ldiag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut ldiag, &cancel);
    let lowered = lower_to_dxf(&d2, &mut cx).unwrap();
    assert_eq!(lowered.elements, 1);
    assert!(ldiag.is_empty(), "{ldiag:?}");
}

#[test]
fn lower_to_dxf_and_edit_add_roundtrip_preserve_polar_and_cw_angles() {
    let list = cases();
    let dxf = dxf_for_cases(&list);
    let (drawing, diag) = lift_dxf(&dxf);
    assert!(diag.is_empty(), "{diag:?}");

    let mut budget = Budget::default();
    let mut ldiag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut ldiag, &cancel);
    let lowered = lower_to_dxf(&drawing, &mut cx).unwrap();
    assert_eq!(lowered.elements, list.len() as u64);
    assert!(ldiag.is_empty(), "{ldiag:?}");

    // 書き出した DXF の L1 タグ（50・51・73）が元の極角・時計回り測りに戻っていることを確かめる
    let mut db_budget = Budget::default();
    let mut db_diag = Diagnostics::new();
    let db = lowered
        .file
        .objects(&mut Cx::new(&mut db_budget, &mut db_diag, &cancel))
        .unwrap();
    assert!(db_diag.is_empty(), "{db_diag:?}");
    let hatches: Vec<_> = db.objects().iter().filter(|o| o.kind == b"HATCH").collect();
    assert_eq!(hatches.len(), list.len());
    for (c, obj) in list.iter().zip(&hatches) {
        let Some(Data::Real(got_50)) = obj.first(50) else {
            panic!("{} missing 50", c.name);
        };
        let Some(Data::Real(got_51)) = obj.first(51) else {
            panic!("{} missing 51", c.name);
        };
        let Some(Data::Int(got_73)) = obj.first(73) else {
            panic!("{} missing 73", c.name);
        };
        assert_near(
            *got_50,
            c.start_dxf,
            1e-11,
            &format!("{} lowered 50", c.name),
        );
        assert_near(*got_51, c.end_dxf, 1e-11, &format!("{} lowered 51", c.name));
        assert_eq!(*got_73, i64::from(c.ccw), "{} lowered 73", c.name);
    }

    // 再リフトしても L2 幾何と面積が一致すること
    let (relifted, rdiag) = lift_dxf(&lowered.bytes);
    assert!(rdiag.is_empty(), "{rdiag:?}");
    assert_eq!(relifted.spaces[0].elements.len(), list.len());
    for (c, el) in list.iter().zip(&relifted.spaces[0].elements) {
        let Shape::Hatch(hatch) = &el.shape else {
            panic!();
        };
        let Boundary::Edges(edges) = &hatch.loops[0].boundary else {
            panic!();
        };
        let area = poly_area(&sample_hatch_loop(edges, 1e-5));
        assert_near(
            area,
            c.autocad_area,
            0.02,
            &format!("{} relifted area", c.name),
        );
    }

    // DXF への Edit::Add でも同じ結果になることを確かめる
    let mut dxf_file: DxfFile = {
        let mut b = Budget::default();
        let mut d = Diagnostics::new();
        Dxf::read(&lowered.bytes, &mut Cx::new(&mut b, &mut d, &cancel)).unwrap()
    };
    let added_el = make_l2_hatch_element(&list[4], 50.0); // rot25_cw_20_110 をずらして追加
    let changes = Changes {
        edits: vec![Edit::Add {
            place: id::space(MODEL),
            element: Box::new(Placed::Model(added_el)),
        }],
        document: None,
    };
    let mut ab = Budget::default();
    let mut ad = Diagnostics::new();
    let applied = dxf_file
        .apply(&changes, &mut Cx::new(&mut ab, &mut ad, &cancel))
        .unwrap();
    assert!(ad.is_empty(), "{ad:?}");
    assert!(applied[0].id.is_some());
    let mut out = Vec::new();
    Dxf::write(&dxf_file, &mut out, &mut Cx::new(&mut ab, &mut ad, &cancel)).unwrap();
    let (after_add, after_diag) = lift_dxf(&out);
    assert!(after_diag.is_empty(), "{after_diag:?}");
    let last = after_add.spaces[0].elements.last().unwrap();
    let Shape::Hatch(h) = &last.shape else {
        panic!();
    };
    let Boundary::Edges(edges) = &h.loops[0].boundary else {
        panic!();
    };
    assert_near(
        poly_area(&sample_hatch_loop(edges, 1e-5)),
        list[4].autocad_area,
        0.02,
        "DXF Edit::Add rot25_cw_20_110 area",
    );
}

#[test]
fn hatch_cw_angle_overflow_and_non_finite_are_reported_without_panic() {
    // 1. 共有オブジェクト表に NaN / Inf の角度（50・51）が入ってもパニックせず dxf.lift.invalid で弾く
    for (edge_kind, s50, s51) in [
        (3i64, f64::NAN, 90.0),
        (3i64, 20.0, f64::INFINITY),
        (2i64, f64::NEG_INFINITY, 90.0),
        (2i64, 20.0, f64::NAN),
    ] {
        let mut values = vec![
            Value {
                code: 5,
                data: Data::Handle(0x501),
            },
            Value {
                code: 8,
                data: Data::Text(b"0".to_vec()),
            },
            Value {
                code: 10,
                data: Data::Real(0.0),
            },
            Value {
                code: 20,
                data: Data::Real(0.0),
            },
            Value {
                code: 30,
                data: Data::Real(0.0),
            },
            Value {
                code: 2,
                data: Data::Text(b"SOLID".to_vec()),
            },
            Value {
                code: 70,
                data: Data::Int(1),
            },
            Value {
                code: 71,
                data: Data::Int(0),
            },
            Value {
                code: 91,
                data: Data::Int(1),
            },
            Value {
                code: 92,
                data: Data::Int(1),
            },
            Value {
                code: 93,
                data: Data::Int(1),
            },
            Value {
                code: 72,
                data: Data::Int(edge_kind),
            },
            Value {
                code: 10,
                data: Data::Real(0.0),
            },
            Value {
                code: 20,
                data: Data::Real(0.0),
            },
        ];
        if edge_kind == 3 {
            values.extend([
                Value {
                    code: 11,
                    data: Data::Real(20.0),
                },
                Value {
                    code: 21,
                    data: Data::Real(0.0),
                },
                Value {
                    code: 40,
                    data: Data::Real(0.4),
                },
            ]);
        } else {
            values.push(Value {
                code: 40,
                data: Data::Real(15.0),
            });
        }
        values.extend([
            Value {
                code: 50,
                data: Data::Real(s50),
            },
            Value {
                code: 51,
                data: Data::Real(s51),
            },
            Value {
                code: 73,
                data: Data::Int(0),
            },
            Value {
                code: 97,
                data: Data::Int(0),
            },
            Value {
                code: 75,
                data: Data::Int(0),
            },
            Value {
                code: 76,
                data: Data::Int(1),
            },
            Value {
                code: 98,
                data: Data::Int(0),
            },
        ]);
        let mut db = AcadDb::default();
        db.push(Object {
            kind: b"HATCH".to_vec(),
            section: Section::Entities,
            values,
            origin: Origin::New,
        });
        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let drawing = lift_drawing(&db, &mut Cx::new(&mut budget, &mut diag, &cancel)).unwrap();
        assert!(drawing.spaces[0].elements.is_empty());
        assert!(
            diag.iter().any(|d| d.code() == codes::DXF_LIFT_INVALID),
            "edge={edge_kind} ({s50}, {s51}): expected dxf.lift.invalid, got {diag:?}"
        );
    }

    // 2. DXF で長軸の端加算（x + dx）が桁あふれする場合もパニックせず dxf.lift.invalid を返す
    let tags: &[(i16, &str)] = &[
        (0, "SECTION"),
        (2, "HEADER"),
        (9, "$INSUNITS"),
        (70, "4"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "ENTITIES"),
        (0, "HATCH"),
        (5, "502"),
        (8, "0"),
        (10, "0.0"),
        (20, "0.0"),
        (30, "0.0"),
        (2, "SOLID"),
        (70, "1"),
        (71, "0"),
        (91, "1"),
        (92, "1"),
        (93, "1"),
        (72, "3"),
        (10, "1e308"),
        (20, "0.0"),
        (11, "1e308"),
        (21, "0.0"),
        (40, "0.4"),
        (50, "0.0"),
        (51, "360.0"),
        (73, "0"),
        (97, "0"),
        (75, "0"),
        (76, "1"),
        (98, "0"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ];
    let bytes = tags
        .iter()
        .map(|(c, v)| format!("{c:>3}\n{v}\n"))
        .collect::<String>()
        .into_bytes();
    let (drawing, diag) = lift_dxf(&bytes);
    assert!(drawing.spaces[0].elements.is_empty());
    assert!(
        diag.iter().any(|d| d.code() == codes::DXF_LIFT_INVALID),
        "expected dxf.lift.invalid, got {diag:?}"
    );
}

// ── 合成 R2000 DWG での L2 リフト一致検証（外部ファイル不要）──

#[derive(Default)]
struct BitWriter {
    bits: Vec<bool>,
}

impl BitWriter {
    fn bits(&mut self, value: u64, n: u32) {
        for i in (0..n).rev() {
            self.bits.push((value >> i) & 1 == 1);
        }
    }
    fn bit(&mut self, value: bool) {
        self.bits.push(value);
    }
    fn bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.bits(u64::from(b), 8);
        }
    }
    fn rl(&mut self, value: u32) {
        self.bytes(&value.to_le_bytes());
    }
    fn rd(&mut self, value: f64) {
        self.bytes(&value.to_le_bytes());
    }
    fn bs(&mut self, value: u16) {
        match value {
            0 => self.bits(2, 2),
            256 => self.bits(3, 2),
            1..=255 => {
                self.bits(1, 2);
                self.bits(u64::from(value), 8);
            }
            _ => {
                self.bits(0, 2);
                self.bytes(&value.to_le_bytes());
            }
        }
    }
    fn bl(&mut self, value: i32) {
        if value == 0 {
            self.bits(2, 2);
        } else if (0..=255).contains(&value) {
            self.bits(1, 2);
            self.bits(value as u64, 8);
        } else {
            self.bits(0, 2);
            self.bytes(&value.to_le_bytes());
        }
    }
    fn bd(&mut self, value: f64) {
        if value.to_bits() == 1.0_f64.to_bits() {
            self.bits(1, 2);
        } else if value.to_bits() == 0.0_f64.to_bits() {
            self.bits(2, 2);
        } else {
            self.bits(0, 2);
            self.rd(value);
        }
    }
    fn handle(&mut self, code: u8, value: u64) {
        let bytes: Vec<u8> = value
            .to_be_bytes()
            .into_iter()
            .skip_while(|b| *b == 0)
            .collect();
        self.bits(u64::from(code), 4);
        self.bits(bytes.len() as u64, 4);
        self.bytes(&bytes);
    }
    fn text_ascii(&mut self, text: &[u8]) {
        self.bs(text.len() as u16 + 1);
        self.bytes(text);
        self.bytes(&[0]);
    }
    fn rd2(&mut self, x: f64, y: f64) {
        self.rd(x);
        self.rd(y);
    }
    fn bd3(&mut self, p: [f64; 3]) {
        for v in p {
            self.bd(v);
        }
    }
    fn patch_rl(&mut self, at: usize, value: u32) {
        let mut patch = BitWriter::default();
        patch.rl(value);
        self.bits.splice(at..at + 32, patch.bits);
    }
    fn finish(&self) -> Vec<u8> {
        self.bits
            .chunks(8)
            .map(|chunk| {
                chunk
                    .iter()
                    .enumerate()
                    .fold(0u8, |byte, (i, bit)| byte | (u8::from(*bit) << (7 - i)))
            })
            .collect()
    }
}

fn crc16(seed: u16, bytes: &[u8]) -> u16 {
    bytes.iter().fold(seed, |mut crc, &byte| {
        crc ^= u16::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xA001
            } else {
                crc >> 1
            };
        }
        crc
    })
}

fn modular_char(value: i64, signed: bool) -> Vec<u8> {
    let mut rest = value.unsigned_abs();
    let mut out = Vec::new();
    loop {
        let group = (rest & 0x7F) as u8;
        rest >>= 7;
        let last = rest == 0 && !(signed && group & 0x40 != 0);
        if last {
            out.push(if value < 0 { group | 0x40 } else { group });
            return out;
        }
        out.push(group | 0x80);
    }
}

fn r2000_object(
    type_code: u16,
    handle: u64,
    body: impl Fn(&mut BitWriter),
    handles: impl Fn(&mut BitWriter),
) -> Vec<u8> {
    let mut w = BitWriter::default();
    w.bs(type_code);
    let rl_at = w.bits.len();
    w.rl(0);
    w.handle(0, handle);
    w.bs(0);
    body(&mut w);
    let handles_at = w.bits.len();
    w.patch_rl(rl_at, handles_at as u32);
    handles(&mut w);
    let data = w.finish();
    let mut out = (data.len() as u16).to_le_bytes().to_vec();
    out.extend(&data);
    out.extend(crc16(0xC0C1, &out).to_le_bytes());
    out
}

fn r2000_entity_common(w: &mut BitWriter) {
    w.bit(false);
    w.bits(2, 2); // entmode = 2（モデル空間。所有者ハンドル 330 は不要）
    w.bl(0);
    w.bit(true);
    w.bs(256);
    w.bd(1.0);
    w.bits(0, 2);
    w.bits(0, 2);
    w.bs(0);
    w.bytes(&[0x1D]);
}

#[cfg(test)]
fn r2000_header_section(seed: u64) -> Vec<u8> {
    let space = "d9 r4 d10 h2 s1 h1 d18";
    let layout = format!(
        "d4 t4 l2 h1 b20 s7 s1 s19 d7 d1 d13 t1 l8 s1 S1 h5 d1 d9 r4 d10 h2 s1 h1 d18 {space} \
         t2 d9 b6 s3 d9 b1 s1 b4 s3 s11 b2 s4 b1 s1 h5 s2 h13 s2 t2 h3 l1 s1"
    );
    let mut w = BitWriter::default();
    for item in layout.split_whitespace() {
        let (kind, count) = item.split_at_checked(1).unwrap();
        let count: usize = count.parse().unwrap();
        for _ in 0..count {
            match kind {
                "b" => w.bit(false),
                "s" | "t" => w.bs(0),
                "l" => w.bl(0),
                "d" => w.bd(0.0),
                "r" => w.rd(0.0),
                "S" => w.handle(0, seed),
                _ => w.handle(5, 0),
            }
        }
    }
    w.bs(3);
    w.handle(5, 0);
    w.bs(0);
    w.bs(0);
    w.handle(5, 0);
    w.handle(5, 0);
    let data = w.finish();
    let mut out = vec![
        0xCF, 0x7B, 0x1F, 0x23, 0xFD, 0xDE, 0x38, 0xA9, 0x5F, 0x7C, 0x68, 0xB8, 0x4E, 0x6D, 0x33,
        0x5F,
    ];
    let mut sized = (data.len() as u32).to_le_bytes().to_vec();
    sized.extend(&data);
    out.extend(&sized);
    out.extend(crc16(0xC0C1, &sized).to_le_bytes());
    out.extend([
        0x30, 0x84, 0xE0, 0xDC, 0x02, 0x21, 0xC7, 0x56, 0xA0, 0x83, 0x97, 0x47, 0xB1, 0x92, 0xCC,
        0xA0,
    ]);
    out
}

#[cfg(test)]
fn build_r2000_dwg(classes: &[(u16, &[u8], u16)], objects: &[(u64, Vec<u8>)]) -> Vec<u8> {
    let mut classes_w = BitWriter::default();
    for &(number, dxf_name, item_class_id) in classes {
        classes_w.bs(number);
        classes_w.bs(0);
        classes_w.text_ascii(b"App");
        classes_w.text_ascii(b"Cpp");
        classes_w.text_ascii(dxf_name);
        classes_w.bit(false);
        classes_w.bs(item_class_id);
    }
    let classes_data = classes_w.finish();
    let mut classes_sec = vec![
        0x8D, 0xA1, 0xC4, 0xB8, 0xC4, 0xA9, 0xF8, 0xC5, 0xC0, 0xDC, 0xF4, 0x5F, 0xE7, 0xCF, 0xB6,
        0x8A,
    ];
    let mut sized = (classes_data.len() as u32).to_le_bytes().to_vec();
    sized.extend(&classes_data);
    classes_sec.extend(&sized);
    classes_sec.extend(crc16(0xC0C1, &sized).to_le_bytes());
    classes_sec.extend([
        0x72, 0x5E, 0x3B, 0x47, 0x3B, 0x56, 0x07, 0x3A, 0x3F, 0x23, 0x0B, 0xA0, 0x18, 0x30, 0x49,
        0x75,
    ]);

    let mut out = vec![0u8; 0x100];
    out[..6].copy_from_slice(b"AC1015");
    out[0x13] = 30;
    out[0x15..0x19].copy_from_slice(&3u32.to_le_bytes());

    let header_at = out.len() as u32;
    let header_sec = r2000_header_section(0x400);
    out.extend(&header_sec);

    let classes_at = out.len() as u32;
    out.extend(&classes_sec);

    let mut pairs = Vec::new();
    let (mut prev_h, mut prev_loc) = (0u64, 0i64);
    let mut sorted: Vec<(u64, &[u8])> = objects.iter().map(|(h, d)| (*h, d.as_slice())).collect();
    sorted.sort_by_key(|(h, _)| *h);
    for (h, data) in sorted {
        let loc = out.len() as i64;
        pairs.extend(modular_char((h - prev_h) as i64, false));
        pairs.extend(modular_char(loc - prev_loc, true));
        prev_h = h;
        prev_loc = loc;
        out.extend(data);
    }

    let map_at = out.len() as u32;
    let mut sec = ((pairs.len() + 2) as u16).to_be_bytes().to_vec();
    sec.extend(&pairs);
    sec.extend(crc16(0xC0C1, &sec).to_be_bytes());
    out.extend(&sec);
    let mut end_sec = vec![0x00, 0x02];
    end_sec.extend(crc16(0xC0C1, &end_sec).to_be_bytes());
    out.extend(&end_sec);
    let map_size = out.len() as u32 - map_at;

    let locators = [
        (0u8, header_at, header_sec.len() as u32),
        (1u8, classes_at, classes_sec.len() as u32),
        (2u8, map_at, map_size),
    ];
    for (idx, (num, at, size)) in locators.into_iter().enumerate() {
        let base = 0x19 + idx * 9;
        out[base] = num;
        out[base + 1..base + 5].copy_from_slice(&at.to_le_bytes());
        out[base + 5..base + 9].copy_from_slice(&size.to_le_bytes());
    }
    let crc_at = 0x19 + 3 * 9;
    let crc = crc16(0, &out[..crc_at]) ^ 0xA598;
    out[crc_at..crc_at + 2].copy_from_slice(&crc.to_le_bytes());
    out[crc_at + 2..crc_at + 18].copy_from_slice(&[
        0x95, 0xA0, 0x4E, 0x28, 0x99, 0x82, 0x1A, 0xE5, 0x5E, 0x41, 0xE0, 0x5F, 0x9D, 0x3A, 0x4D,
        0x00,
    ]);
    out
}

#[test]
fn synthetic_r2000_dwg_lifts_same_l2_elliptic_and_arc_hatches_as_dxf() {
    let list = cases();
    let layer = r2000_object(
        0x33,
        0x10,
        |w| {
            w.bl(0);
            w.text_ascii(b"0");
            w.bit(false);
            w.bs(0);
            w.bit(false);
            w.bs(0x03E0);
            w.bs(7);
        },
        |w| {
            w.handle(4, 2);
            w.handle(3, 0);
            w.handle(5, 0);
            w.handle(5, 0);
            w.handle(5, 0x16);
        },
    );
    let ltype = r2000_object(
        0x39,
        0x16,
        |w| {
            w.bl(0);
            w.text_ascii(b"Continuous");
            w.bit(false);
            w.bs(0);
            w.bit(false);
            w.text_ascii(b"Solid line");
            w.bd(0.0);
            w.bytes(&[65, 0]);
            for _ in 0..256 {
                w.bytes(&[0]);
            }
        },
        |w| {
            w.handle(4, 5);
            w.handle(3, 0);
            w.handle(5, 0);
        },
    );

    let mut objs = vec![(0x10, layer), (0x16, ltype)];
    for c in &list {
        let handle = u64::from_str_radix(c.handle, 16).unwrap();
        let hatch = r2000_object(
            500,
            handle,
            |w| {
                r2000_entity_common(w);
                w.bd(0.0);
                w.bd3([0.0, 0.0, 1.0]);
                w.text_ascii(b"SOLID");
                w.bit(true);
                w.bit(false);
                w.bl(1); // 1 path
                w.bl(1); // flags = external
                w.bl(if c.full { 1 } else { 2 });
                if c.kind == 3 {
                    // DWG バイナリは HATCH 楕円弧の始角・終角をラジアン離心角で持つ（73=0 では時計回り測り）
                    let t0 = polar_deg_to_param_deg(c.start_dxf, c.ratio) * (PI / 180.0);
                    let t1 = if (c.end_dxf - c.start_dxf).abs() == 360.0 {
                        t0 + (c.end_dxf - c.start_dxf) * (PI / 180.0)
                    } else {
                        polar_deg_to_param_deg(c.end_dxf, c.ratio) * (PI / 180.0)
                    };
                    w.bytes(&[3]);
                    w.rd2(c.center[0], c.center[1]);
                    w.rd2(c.major[0], c.major[1]);
                    w.bd(c.ratio);
                    w.bd(t0);
                    w.bd(t1);
                    w.bit(c.ccw);
                } else {
                    w.bytes(&[2]);
                    w.rd2(c.center[0], c.center[1]);
                    w.bd(libm::hypot(c.major[0], c.major[1]));
                    w.bd(c.start_dxf * (PI / 180.0));
                    w.bd(c.end_dxf * (PI / 180.0));
                    w.bit(c.ccw);
                }
                if !c.full {
                    let (p0, p1) = case_endpoints(c);
                    w.bytes(&[1]);
                    w.rd2(p1[0], p1[1]);
                    w.rd2(p0[0], p0[1]);
                }
                w.bl(0); // 0 sources
                w.bs(0); // style
                w.bs(1); // pattern type
                w.bl(1); // 1 seed
                w.rd2(c.center[0], c.center[1]);
            },
            |w| {
                w.handle(3, 0);
                w.handle(5, 0x10);
            },
        );
        objs.push((handle, hatch));
    }

    let dwg_bytes = build_r2000_dwg(&[(500, b"HATCH", 0x1F2)], &objs);
    let cancel = CancelToken::new();
    let mut db = Budget::default();
    let mut dd = Diagnostics::new();
    let dwg_file = Dwg::read(&dwg_bytes, &mut Cx::new(&mut db, &mut dd, &cancel)).unwrap();
    let dwg_drawing = dwg_file
        .lift(&mut Cx::new(&mut db, &mut dd, &cancel))
        .unwrap();
    assert!(
        !dd.iter()
            .any(|d| d.code() == codes::DWG_OBJECT_INVALID || d.code() == codes::DXF_LIFT_INVALID),
        "unexpected DWG diagnostics: {dd:?}"
    );

    let (dxf_drawing, dxf_diag) = lift_dxf(&dxf_for_cases(&list));
    assert!(dxf_diag.is_empty(), "{dxf_diag:?}");

    for c in &list {
        let handle = u64::from_str_radix(c.handle, 16).unwrap();
        let dxf_el = dxf_drawing.spaces[0]
            .elements
            .iter()
            .find(|e| e.source.key() == Some(Key::Handle(handle)))
            .expect(c.name);
        let dwg_el = dwg_drawing.spaces[0]
            .elements
            .iter()
            .find(|e| e.source.key() == Some(Key::Handle(handle)))
            .expect(c.name);
        let (Shape::Hatch(dh), Shape::Hatch(wh)) = (&dxf_el.shape, &dwg_el.shape) else {
            panic!("{}", c.name);
        };
        let (Boundary::Edges(de), Boundary::Edges(we)) =
            (&dh.loops[0].boundary, &wh.loops[0].boundary)
        else {
            panic!("{}", c.name);
        };
        match (&de[0], &we[0]) {
            (
                Edge::Elliptic {
                    ratio: dr,
                    start: ds,
                    end: de_,
                    counterclockwise: dc,
                    ..
                },
                Edge::Elliptic {
                    ratio: wr,
                    start: ws,
                    end: we_,
                    counterclockwise: wc,
                    ..
                },
            ) => {
                assert_eq!(dc, wc, "{}", c.name);
                assert_near(*wr, *dr, 1e-12, &format!("{} ratio", c.name));
                assert_near(*ws, *ds, 1e-11, &format!("{} start", c.name));
                assert_near(*we_, *de_, 1e-11, &format!("{} end", c.name));
            }
            (
                Edge::Arc {
                    start: ds,
                    end: de_,
                    counterclockwise: dc,
                    ..
                },
                Edge::Arc {
                    start: ws,
                    end: we_,
                    counterclockwise: wc,
                    ..
                },
            ) => {
                assert_eq!(dc, wc, "{}", c.name);
                assert_near(*ws, *ds, 1e-11, &format!("{} arc start", c.name));
                assert_near(*we_, *de_, 1e-11, &format!("{} arc end", c.name));
            }
            other => panic!("{}: mismatched edge pair: {other:?}", c.name),
        }
        assert_near(
            poly_area(&sample_hatch_loop(we, 1e-5)),
            c.autocad_area,
            0.02,
            &format!("{} DWG area", c.name),
        );
    }
}

fn make_l2_hatch_element(c: &Case, shift_y: f64) -> Element<ModelPoint> {
    let center = [c.center[0], c.center[1] + shift_y];
    let pt = |[x, y]: [f64; 2]| ModelPoint { space: MODEL, x, y };
    let ps = if c.ccw {
        c.start_dxf
    } else {
        360.0 - c.start_dxf
    };
    let pe = if c.ccw { c.end_dxf } else { 360.0 - c.end_dxf };
    let mut edges = Vec::new();
    if c.kind == 3 {
        let ts = polar_deg_to_param_deg(ps, c.ratio);
        let te = if (pe - ps).abs() == 360.0 {
            ts + (pe - ps)
        } else {
            polar_deg_to_param_deg(pe, c.ratio)
        };
        edges.push(Edge::Elliptic {
            center: pt(center),
            major: pt([center[0] + c.major[0], center[1] + c.major[1]]),
            ratio: c.ratio,
            start: ts,
            end: te,
            counterclockwise: c.ccw,
        });
        if !c.full {
            let p0 = ellipse_point_param(center, c.major, c.ratio, ts);
            let p1 = ellipse_point_param(center, c.major, c.ratio, te);
            edges.push(Edge::Line {
                start: pt(p1),
                end: pt(p0),
            });
        }
    } else {
        let r = libm::hypot(c.major[0], c.major[1]);
        edges.push(Edge::Arc {
            center: pt(center),
            radius: Length::Model(ModelLength {
                space: MODEL,
                value: r,
            }),
            start: ps,
            end: pe,
            counterclockwise: c.ccw,
        });
        if !c.full {
            let p0 = circle_point(center, r, ps);
            let p1 = circle_point(center, r, pe);
            edges.push(Edge::Line {
                start: pt(p1),
                end: pt(p0),
            });
        }
    }
    Element {
        shape: Shape::Hatch(Hatch {
            loops: vec![HatchLoop {
                boundary: Boundary::Edges(edges),
                external: true,
                outermost: false,
                derived: false,
                text_box: false,
                sources: Vec::new(),
            }],
            islands: Islands::Nested,
            fill: Fill::Solid,
            associative: false,
            seeds: vec![pt(center)],
        }),
        layer: LayerId(0),
        style: Style {
            color: Inherit::Layer,
            line_type: Inherit::Layer,
            line_type_scale: 1.0,
            line_weight: Some(Inherit::Layer),
            transparency: Inherit::Layer,
        },
        source: Ref::default(),
    }
}

#[cfg(test)]
fn handle_of_id(element_id: &str) -> String {
    element_id
        .rsplit_once("/h")
        .map(|(_, h)| h.to_string())
        .unwrap_or_else(|| panic!("unexpected element id: {element_id}"))
}

#[cfg(test)]
fn extract_hatch_handles(db: &AcadDb) -> Vec<String> {
    db.objects()
        .iter()
        .filter(|o| o.kind == b"HATCH")
        .map(|o| match o.first(5) {
            Some(Data::Handle(h)) => format!("{h:X}"),
            other => panic!("HATCH missing handle: {other:?}"),
        })
        .collect()
}

/// `xtask/verify/hatch_elliptic/verify.py` の Phase 3 から呼ばれる往復出力生成ヘルパー。
///
/// `ZUMEN_HATCH_L2_VERIFY_DIR` 内の `seed.dxf` と `seed_{r2000,r2004,r2018}.dwg` を読み込み、
/// `lowered.dxf` と `added_{r2000,r2004,r2018}.dwg`、およびハンドル一覧 `roundtrip_manifest.json` を書き出す。
#[test]
#[ignore = "xtask/verify/hatch_elliptic/verify.py から ZUMEN_HATCH_L2_VERIFY_DIR 付きで実行する"]
#[allow(clippy::disallowed_methods)]
fn autocad_lower_roundtrip_helper() {
    let dir = PathBuf::from(
        std::env::var("ZUMEN_HATCH_L2_VERIFY_DIR").expect("ZUMEN_HATCH_L2_VERIFY_DIR must be set"),
    );
    let seed_names = [
        "rot25_ccw_30_150",
        "rot25_ccw_300_60",
        "rot25_ccw_300_420",
        "rot25_cw_20_110",
        "rot25_cw_300_60",
        "unrot_cw_110_20",
        "unrot_cw_neg30_60",
        "rot25_full_ccw",
        "rot25_full_cw",
        "arc_cw_20_110",
    ];
    let seed_dxf = std::fs::read(dir.join("seed.dxf")).expect("read seed.dxf");
    let (drawing, diag) = lift_dxf(&seed_dxf);
    assert!(diag.is_empty(), "seed.dxf lift diag: {diag:?}");

    let cancel = CancelToken::new();
    let mut lb = Budget::default();
    let mut ld = Diagnostics::new();
    let lowered = lower_to_dxf(&drawing, &mut Cx::new(&mut lb, &mut ld, &cancel)).unwrap();
    assert!(ld.is_empty(), "lower_to_dxf diag: {ld:?}");
    assert_eq!(lowered.elements, seed_names.len() as u64);
    std::fs::write(dir.join("lowered.dxf"), &lowered.bytes).expect("write lowered.dxf");
    let lowered_db = lowered
        .file
        .objects(&mut Cx::new(&mut lb, &mut ld, &cancel))
        .unwrap();
    let lowered_handles = extract_hatch_handles(&lowered_db);
    assert_eq!(lowered_handles.len(), seed_names.len());

    // DWG Edit::Add で新規追加する 7 ケース（CCW 部分・CCW 0° 跨ぎ・CW 非対称・CW 0° 跨ぎ・全周 CCW・全周 CW・円弧 CW）
    let all = cases();
    let pick = [
        "rot25_ccw_30_150",
        "rot25_ccw_300_60",
        "rot25_cw_20_110",
        "rot25_cw_300_60",
        "rot25_full_ccw",
        "rot25_full_cw",
        "arc_cw_20_110",
    ];
    let add_cases: Vec<Case> = pick
        .iter()
        .map(|name| *all.iter().find(|c| c.name == *name).unwrap())
        .collect();

    type AddedHandle = (String, String, f64);
    let mut dwg_entries: Vec<(String, Vec<AddedHandle>)> = Vec::new();
    for tag in ["r2000", "r2004", "r2018"] {
        let src = std::fs::read(dir.join(format!("seed_{tag}.dwg"))).expect("read seed dwg");
        let mut b = Budget::default();
        let mut d = Diagnostics::new();
        let mut dwg: DwgFile = Dwg::read(&src, &mut Cx::new(&mut b, &mut d, &cancel)).unwrap();
        let edits: Vec<Edit> = add_cases
            .iter()
            .map(|c| Edit::Add {
                place: id::space(MODEL),
                element: Box::new(Placed::Model(make_l2_hatch_element(c, 200.0))),
            })
            .collect();
        let applied = dwg
            .apply(
                &Changes {
                    edits,
                    document: None,
                },
                &mut Cx::new(&mut b, &mut d, &cancel),
            )
            .unwrap();
        assert!(d.is_empty(), "{tag} DwgFile::apply diag: {d:?}");
        let mut out = Vec::new();
        Dwg::write(&dwg, &mut out, &mut Cx::new(&mut b, &mut d, &cancel)).unwrap();
        assert!(d.is_empty(), "{tag} Dwg::write diag: {d:?}");
        std::fs::write(dir.join(format!("added_{tag}.dwg")), &out).expect("write added dwg");

        let handles: Vec<(String, String, f64)> = add_cases
            .iter()
            .zip(&applied)
            .map(|(c, a)| {
                let id_str = a.id.as_deref().expect("applied id");
                (c.name.to_string(), handle_of_id(id_str), c.autocad_area)
            })
            .collect();
        dwg_entries.push((tag.to_string(), handles));
    }

    let lowered_json: Vec<String> = seed_names
        .iter()
        .zip(&lowered_handles)
        .map(|(nm, h)| format!("{{\"name\": \"{nm}\", \"handle\": \"{h}\"}}"))
        .collect();
    let dwg_json: Vec<String> = dwg_entries
        .iter()
        .map(|(tag, list)| {
            let items: Vec<String> = list
                .iter()
                .map(|(nm, h, area)| {
                    format!(
                        "{{\"name\": \"{nm}\", \"handle\": \"{h}\", \"expected_area\": {area:.12}}}"
                    )
                })
                .collect();
            format!("\"{tag}\": [{}]", items.join(", "))
        })
        .collect();
    let manifest = format!(
        "{{\n  \"lowered_handles\": [{}],\n  \"added_dwg_handles\": {{{}}}\n}}\n",
        lowered_json.join(", "),
        dwg_json.join(", ")
    );
    std::fs::write(dir.join("roundtrip_manifest.json"), manifest).expect("write manifest");
}
