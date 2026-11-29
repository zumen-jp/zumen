//! 合成の線形から平面図・縦断図・横断図の図面モデルを作り、シーンに描く（決定 0231）。

use zumen_base::{
    Budget, CancelToken, Code, Cx, Diagnostics, Kind, Limit, Limits, Ref, Stop, Value, codes,
};
use zumen_civil::{
    Alignment, CivilModel, CrossSection, CrossSectionLine, Horizontal, HorizontalKind, SurfaceRole,
    Tin, TransitionCurve, Vertical, VerticalKind,
};
use zumen_civil_drawing::{Options, drawing};
use zumen_crs::MapPoint;
use zumen_drawing::{Drawing2D, Edge, Length, Origin, Shape, SheetId, SpaceId};
use zumen_scene::{Chunking, Palette, build};

/// 北へ 100 m の直線、半径 200 m へ右に曲がるクロソイド 50 m、円弧 40 m、直線へ戻るブロス曲線 30 m
fn alignment() -> Alignment {
    let parts: [(f64, HorizontalKind, [f64; 2], Option<zumen_geom2d::Ramp>); 4] = [
        (100.0, HorizontalKind::Line, [0.0, 0.0], None),
        (
            50.0,
            HorizontalKind::Transition {
                start_radius: None,
                end_radius: Some(200.0),
                curve: TransitionCurve::Clothoid,
            },
            [0.0, 1.0 / 200.0],
            Some(zumen_geom2d::Ramp::Clothoid),
        ),
        (
            40.0,
            HorizontalKind::Arc { radius: 200.0 },
            [1.0 / 200.0; 2],
            None,
        ),
        (
            30.0,
            HorizontalKind::Transition {
                start_radius: Some(200.0),
                end_radius: None,
                curve: TransitionCurve::Bloss,
            },
            [1.0 / 200.0, 0.0],
            Some(zumen_geom2d::Ramp::Bloss),
        ),
    ];
    let (mut point, mut direction) = ([0.0, 0.0], 0.0);
    let mut horizontal = Vec::new();
    for (length, kind, curvatures, ramp) in parts {
        horizontal.push(Horizontal {
            start: MapPoint {
                northing: point[0],
                easting: point[1],
            },
            direction,
            length,
            kind,
            source: Ref::default(),
        });
        (point, direction) =
            zumen_geom2d::along(point, direction, curvatures, length, ramp, length);
    }
    let segment =
        |start_distance: f64, start_height: f64, start_gradient: f64, length: f64, kind| Vertical {
            start_distance,
            start_height,
            start_gradient,
            length,
            kind,
            source: Ref::default(),
        };
    let section = |distance: f64, ground: f64| CrossSection {
        distance,
        name: None,
        profile: None,
        lines: vec![
            CrossSectionLine {
                point_codes: Vec::new(),
                name: None,
                role: SurfaceRole::Existing,
                description: None,
                side: None,
                height_reference: zumen_civil::CrossSectionHeight::Elevation,
                source: Ref::default(),
                points: vec![[-10.0, ground - 0.5], [10.0, ground + 0.5]],
            },
            CrossSectionLine {
                point_codes: Vec::new(),
                name: None,
                role: SurfaceRole::Design,
                description: None,
                side: None,
                height_reference: zumen_civil::CrossSectionHeight::Elevation,
                source: Ref::default(),
                points: vec![
                    [-3.5, ground + 0.93],
                    [0.0, ground + 1.0],
                    [3.5, ground + 0.93],
                ],
            },
        ],
        source: Ref::default(),
    };
    Alignment {
        id: "本線".to_string(),
        horizontal,
        vertical: vec![
            segment(0.0, 50.0, 0.02, 100.0, VerticalKind::ConstantGradient),
            segment(
                100.0,
                52.0,
                0.02,
                40.0,
                VerticalKind::Parabola {
                    end_gradient: -0.01,
                },
            ),
            segment(140.0, 52.4, -0.01, 80.0, VerticalKind::ConstantGradient),
        ],
        cross_sections: vec![section(20.0, 49.0), section(120.0, 51.0)],
        ..Alignment::default()
    }
}

fn surface() -> Tin {
    let at = |northing: f64, easting: f64| MapPoint { northing, easting };
    Tin {
        id: "計画面".to_string(),
        name: None,
        role: SurfaceRole::Design,
        points: vec![
            (at(0.0, -20.0), 50.0),
            (at(0.0, 20.0), 50.0),
            (at(60.0, 20.0), 51.0),
            (at(60.0, -20.0), 51.0),
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3], [0, 2, 9]],
        boundaries: Vec::new(),
        breaklines: Vec::new(),
        source: Ref::default(),
    }
}

#[test]
fn relative_cross_section_heights_are_evaluated_or_diagnosed() {
    for matched in [true, false] {
        let mut line = alignment();
        line.vertical_name = Some("design".into());
        let section = &mut line.cross_sections[0];
        section.profile = Some(if matched { "design" } else { "missing" }.into());
        section.lines.truncate(1);
        let cross = &mut section.lines[0];
        cross.role = SurfaceRole::Design;
        cross.height_reference = zumen_civil::CrossSectionHeight::FormationOffset;
        cross.points = vec![[-2.0, -0.5], [3.0, 0.75]];
        cross.source = Ref::at_bytes(100, 200);
        let mut diag = Diagnostics::new();
        let out = drawing(
            &CivilModel::default(),
            &line,
            &Options::default(),
            &mut Cx::new(&mut Budget::default(), &mut diag, &CancelToken::new()),
        )
        .unwrap();
        let section = out.spaces.iter().find(|s| s.id == SpaceId(2)).unwrap();
        let polys: Vec<_> = section
            .elements
            .iter()
            .filter_map(|element| match &element.shape {
                Shape::Polyline(poly) => Some(
                    poly.vertices
                        .iter()
                        .map(|v| [v.point.x, v.point.y])
                        .collect::<Vec<_>>(),
                ),
                _ => None,
            })
            .collect();
        if matched {
            // 追加距離 20 m の計画高は 50 + 0.02 × 20 = 50.4 m。
            assert_eq!(polys, [vec![[-2.0, 49.9], [3.0, 51.15]]]);
        } else {
            assert!(polys.is_empty());
            assert!(diag.iter().any(
                |d| d.code() == codes::CIVIL_CROSS_SECTION_HEIGHT_UNSUPPORTED
                    && d.places().contains(&Ref::at_bytes(100, 200))
            ));
        }
    }
}

#[cfg(test)]
fn make() -> (Drawing2D, Vec<Code>) {
    let model = CivilModel {
        alignments: vec![alignment()],
        surfaces: vec![surface()],
        ..CivilModel::default()
    };
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let out = drawing(&model, &model.alignments[0], &Options::default(), &mut cx).unwrap();
    (out, diag.iter().map(|d| d.code()).collect())
}

fn near(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6
}

#[test]
fn makes_a_plan_a_profile_and_cross_sections() {
    let (out, codes) = make();
    assert_eq!(out.spaces.len(), 4);
    let names: Vec<_> = out
        .sheets
        .iter()
        .map(|sheet| sheet.name.clone().unwrap())
        .collect();
    assert_eq!(
        names,
        ["平面図", "縦断図", "横断図 20.000", "横断図 120.000"]
    );
    // ブロス曲線は折れ線にし、範囲の外の点の三角形は除いて知らせる
    assert_eq!(
        codes,
        [
            codes::CIVIL_CURVE_APPROXIMATED,
            codes::CIVIL_TRIANGLE_INVALID
        ]
    );
    // 縦断図のビューは、横 1/1000・縦 1/100
    let m = out.sheets[1].views[0].transform.m;
    assert!((m[0] - 1.0).abs() < 1e-12 && (m[4] - 10.0).abs() < 1e-12);
    assert!((out.sheets[0].views[0].transform.m[0] - 1.0).abs() < 1e-12);
}

#[test]
fn the_clothoid_becomes_the_origin_form_and_meets_the_arc() {
    let (out, _) = make();
    let plan = &out.spaces[0];
    let edges: Vec<_> = plan
        .elements
        .iter()
        .filter_map(|element| match &element.shape {
            Shape::Curve(edge) => Some(edge),
            _ => None,
        })
        .collect();
    let Edge::Clothoid {
        origin,
        parameter,
        angle,
        counterclockwise,
        start,
        end,
    } = edges[0]
    else {
        panic!("{:?}", edges[0]);
    };
    let length = |value: &Length| match value {
        Length::Model(length) => length.value,
        Length::Paper(_) => f64::NAN,
    };
    let points = zumen_geom2d::clothoid(
        [origin.x, origin.y],
        length(parameter),
        *angle,
        *counterclockwise,
        length(start),
        length(end),
        1e-4,
    );
    // 右へ曲がるので時計回り。A² = 50 × 200
    assert!(!counterclockwise);
    assert!((length(parameter) - 100.0).abs() < 1e-9);
    // 区間の初め（北へ 100 m）から、円弧の初めへ着く
    let arc = &alignment().horizontal[2];
    assert!(near(points[0], [0.0, 100.0]));
    assert!(near(
        *points.last().unwrap(),
        [arc.start.easting, arc.start.northing]
    ));
    let Edge::Arc {
        center,
        radius,
        counterclockwise,
        ..
    } = edges[1]
    else {
        panic!("{:?}", edges[1]);
    };
    assert!(!counterclockwise);
    assert!((length(radius) - 200.0).abs() < 1e-9);
    let gap = libm::hypot(center.x - arc.start.easting, center.y - arc.start.northing);
    assert!((gap - 200.0).abs() < 1e-9);
}

#[test]
fn every_sheet_draws_in_the_scene() {
    let (out, _) = make();
    for sheet in &out.sheets {
        let options = zumen_scene::Options {
            origin: Origin::Sheet(sheet.id),
            tolerance: Some(0.01),
            print: false,
            region: None,
            palette: Palette::default(),
            chunking: Chunking::PROVISIONAL,
        };
        let mut budget = Budget::new(Limits::default());
        let mut diag = Diagnostics::new();
        let scene = build(
            &out,
            &options,
            &mut Cx::new(&mut budget, &mut diag, &CancelToken::new()),
        )
        .map_err(|(stop, _)| stop)
        .unwrap();
        assert!(scene.counts.lines > 0, "{:?}", sheet.name);
        assert!(scene.counts.texts > 0, "{:?}", sheet.name);
    }
    // 平面図の空間には、TIN の 2 つの三角形と測点（No.0〜No.11）の線と文字がある
    let plan = &out.spaces[0];
    let texts = plan
        .elements
        .iter()
        .filter(|e| matches!(e.shape, Shape::Text(_)))
        .count();
    assert_eq!(texts, 12);
    assert_eq!(out.sheets[1].id, SheetId(1));
    assert_eq!(out.spaces[1].id, SpaceId(1));
}

#[test]
fn vertical_arcs_and_clothoids_are_drawn_at_the_computed_heights() {
    let mut line = alignment();
    line.cross_sections.clear();
    let arc = Vertical {
        start_distance: 0.0,
        start_height: 50.0,
        start_gradient: 0.03,
        length: 100.0,
        kind: VerticalKind::CircularArc { radius: 2000.0 },
        source: Ref::default(),
    };
    // クロソイドは、円弧の終わりの高さと勾配から続ける
    let (height, gradient) = zumen_civil::elevation(0, &arc, 100.0).unwrap();
    line.vertical = vec![
        arc,
        Vertical {
            start_distance: 100.0,
            start_height: height,
            start_gradient: gradient,
            length: 60.0,
            kind: VerticalKind::Clothoid {
                start_radius: Some(-3000.0),
                end_radius: None,
            },
            source: Ref::default(),
        },
    ];
    let model = CivilModel {
        alignments: vec![line],
        ..CivilModel::default()
    };
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    {
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        let out = drawing(&model, &model.alignments[0], &Options::default(), &mut cx).unwrap();
        let profile = &out.spaces[1];
        let curves: Vec<_> = profile
            .elements
            .iter()
            .filter_map(|e| match &e.shape {
                Shape::Polyline(polyline) => Some(polyline),
                _ => None,
            })
            .collect();
        assert_eq!(curves.len(), 2);
        for polyline in curves {
            assert!(polyline.vertices.len() > 2);
            for vertex in &polyline.vertices {
                let found = zumen_civil::place(&model.alignments[0], vertex.point.x, &mut cx)
                    .unwrap()
                    .height
                    .unwrap();
                assert!((found - vertex.point.y).abs() < 1e-9, "{vertex:?} {found}");
            }
        }
    }
    let codes: Vec<Code> = diag.iter().map(|d| d.code()).collect();
    assert!(
        !codes.contains(&codes::CIVIL_CURVE_UNSUPPORTED),
        "{codes:?}"
    );
}

/// 測点の番号が 2^53 を超えて 1 を足しても変わらない線形でも、測点を数える繰り返しが終わる（#486）
#[test]
fn huge_station_numbers_end() {
    let mut line = alignment();
    line.stations.start = 1e18;
    let model = CivilModel {
        alignments: vec![line],
        ..CivilModel::default()
    };
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let out = drawing(&model, &model.alignments[0], &Options::default(), &mut cx).unwrap();
    // 同じ番号に丸まった測点を、繰り返し描かない
    let texts: Vec<&str> = out.spaces[0]
        .elements
        .iter()
        .filter_map(|e| match &e.shape {
            Shape::Text(text) => Some(text.content.as_str()),
            _ => None,
        })
        .collect();
    assert!(!texts.is_empty());
    let mut unique = texts.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(texts.len(), unique.len(), "{texts:?}");
    // 飛ばした番号と、丸まりうる番号で描いた測点を、平面図で 1 回だけ、線形の出所を付けて知らせる（#713）
    let found = approximated(&diag);
    assert_eq!(found.len(), 1, "{found:?}");
    let (count, skipped, rounded, places) = found.first().cloned().unwrap();
    assert_eq!(count, 1);
    assert!(skipped > 0 && rounded > 0, "{found:?}");
    assert_eq!(places, vec![model.alignments[0].source.clone()]);
}

/// 測点の番号の診断の（件数・飛ばした数・丸まりうる数・場所）
fn approximated(diag: &Diagnostics) -> Vec<(u64, u64, u64, Vec<Ref>)> {
    let uint = |d: &zumen_base::Diagnostic, name: &str| match d.param(name) {
        Some(Value::UInt(n)) => *n,
        // 値がなければ 0 にして、0 より大きいことの確かめで落とす
        _ => 0,
    };
    diag.iter()
        .filter(|d| d.code() == codes::CIVIL_STATION_APPROXIMATED)
        .map(|d| {
            (
                d.count(),
                uint(d, "skipped"),
                uint(d, "rounded"),
                d.places().to_vec(),
            )
        })
        .collect()
}

/// 間隔 1 m で、測点の値を `start` から始めた線形を描いたときの、測点の番号の診断
fn approximated_from(start: f64) -> Vec<(u64, u64, u64, Vec<Ref>)> {
    let mut line = alignment();
    line.stations.start = start;
    let model = CivilModel {
        alignments: vec![line],
        ..CivilModel::default()
    };
    let mut options = Options::default();
    options.notation.pitch = 1.0;
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let drawn = model
        .alignments
        .first()
        .map(|line| drawing(&model, line, &options, &mut cx).is_ok());
    assert_eq!(drawn, Some(true));
    approximated(&diag)
}

/// 番号が 2^53 ちょうどまでなら知らせず、2^53 を超えれば知らせる。負の番号も同じ（#713）
#[test]
fn station_numbers_are_reported_beyond_2_pow_53() {
    const EXACT: f64 = 9_007_199_254_740_992.0;
    let length = libm::ceil(zumen_civil::length(&alignment()));
    // 終わりの番号が 2^53 以下
    assert!(approximated_from(EXACT - length).is_empty());
    // 終わりの番号が 2^53 を超える
    let found = approximated_from(EXACT - 50.0);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found.iter().all(|f| f.1 > 0 && f.2 > 0), "{found:?}");
    // 始まりの番号が -2^53 より小さい
    let found = approximated_from(-EXACT - 100.0);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found.iter().all(|f| f.1 > 0 && f.2 > 0), "{found:?}");
}

/// 測点の番号の範囲が 2^64 を超える不連続でも、件数が桁あふれせず、予算で止まる（#486）
#[test]
fn station_ranges_beyond_u64_stop_at_the_budget() {
    let mut line = alignment();
    line.stations.breaks.push(zumen_civil::StationBreak {
        distance: 100.0,
        back: 100.0,
        ahead: 4e20,
        source: Ref::default(),
    });
    let model = CivilModel {
        alignments: vec![line],
        ..CivilModel::default()
    };
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let stop = drawing(&model, &model.alignments[0], &Options::default(), &mut cx).unwrap_err();
    assert!(
        matches!(stop, Stop::Exceeded(ref e) if e.kind == Kind::Elements),
        "{stop:?}"
    );
}

/// 線形 `line` の図面を作り、結果と、使った作業・要素の予算を返す
fn draw_line(line: Alignment, limits: Limits) -> (Result<Drawing2D, Stop>, u64, u64) {
    let model = CivilModel {
        alignments: vec![line.clone()],
        ..CivilModel::default()
    };
    let mut budget = Budget::new(limits);
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let out = {
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        drawing(&model, &line, &Options::default(), &mut cx)
    };
    (out, budget.used(Kind::Work), budget.used(Kind::Elements))
}

/// 線形に不連続を置いて図面を作り、結果と、使った作業・要素の予算を返す
fn draw_with_breaks(breaks: &[(f64, f64)], limits: Limits) -> (Result<Drawing2D, Stop>, u64, u64) {
    let mut line = alignment();
    for &(distance, ahead) in breaks {
        let back = line.stations.value(distance);
        line.stations.breaks.push(zumen_civil::StationBreak {
            distance,
            back,
            ahead,
            source: Ref::default(),
        });
    }
    draw_line(line, limits)
}

/// 不連続の多い線形では、番号ごとに不連続をたどる作業を予算に数え、上限で止まる（#560）
#[test]
fn many_station_breaks_count_their_work() {
    let (plain, few, _) = draw_with_breaks(&[], Limits::default());
    plain.unwrap();
    // 値の変わらない不連続を 1000 個置く。測点の番号（0〜11）ごとに、1000 回ずつ多くたどる
    let breaks: Vec<(f64, f64)> = (0..1000)
        .map(|i| {
            let distance = 0.1 * f64::from(i);
            (distance, distance)
        })
        .collect();
    let (many_result, many, _) = draw_with_breaks(&breaks, Limits::default());
    many_result.unwrap();
    assert!(many >= few + 12 * 1000, "{few} {many}");
    let limits = Limits::default().with(Kind::Work, Limit::Finite(few + 1000));
    let (stopped, _, _) = draw_with_breaks(&breaks, limits);
    assert!(
        matches!(stopped, Err(Stop::Exceeded(ref e)) if e.kind == Kind::Work),
        "{stopped:?}"
    );
}

/// 値の戻る不連続を重ねた線形では、同じ番号の 2 つ目からの測点も要素の予算に数える（#560）
#[test]
fn repeated_station_numbers_count_as_elements() {
    // 1 m ごとに値を 0 に戻すので、番号 0 の測点が 200 ほどの所に現れる
    let breaks: Vec<(f64, f64)> = (1..=200).map(|i| (f64::from(i), 0.0)).collect();
    let (out, _, elements) = draw_with_breaks(&breaks, Limits::default());
    let out = out.unwrap();
    let stations = out.spaces[0]
        .elements
        .iter()
        .filter(|e| matches!(&e.shape, Shape::Text(text) if text.content.starts_with("No.")))
        .count();
    assert!(stations > 200, "{stations}");
    // 描いた測点は、どれも要素の予算に数えてある。測点ごとに、積んだ所（平面図と縦断図で 2 つ）と、平面図の線と
    // 文字の 2 つと、縦断図の欄の線と文字の 4 つを数える
    assert!(elements >= 8 * stations as u64, "{elements} {stations}");
    let limits = Limits::default().with(Kind::Elements, Limit::Finite(100));
    let (stopped, _, _) = draw_with_breaks(&breaks, limits);
    assert!(
        matches!(stopped, Err(Stop::Exceeded(ref e)) if e.kind == Kind::Elements),
        "{stopped:?}"
    );
}

/// 区間の多い線形では、測点ごとに区間を初めからたどって所を求める作業を予算に数え、上限で止まる（#560）
#[test]
fn many_segments_count_the_work_of_placing_stations() {
    let (plain, few, _) = draw_line(alignment(), Limits::default());
    plain.unwrap();
    // 初めの直線 100 m を、0.125 m の直線 800 個に替える。長さの和は変わらず、平面図の測点（0〜11 番）ごとに、
    // 区間を 2 × 799 回多くたどる
    let mut line = alignment();
    line.horizontal.remove(0);
    let pieces = (0..800).map(|i| Horizontal {
        start: MapPoint {
            northing: 0.125 * f64::from(i),
            easting: 0.0,
        },
        direction: 0.0,
        length: 0.125,
        kind: HorizontalKind::Line,
        source: Ref::default(),
    });
    line.horizontal.splice(0..0, pieces);
    let (many_result, many, _) = draw_line(line.clone(), Limits::default());
    many_result.unwrap();
    assert!(many >= few + 12 * 2 * 799, "{few} {many}");
    let limits = Limits::default().with(Kind::Work, Limit::Finite(few + 1000));
    let (stopped, _, _) = draw_line(line, limits);
    assert!(
        matches!(stopped, Err(Stop::Exceeded(ref e)) if e.kind == Kind::Work),
        "{stopped:?}"
    );
}

/// 横断の多い線形では、縦断図の欄の測点ごとに地盤線をたどる作業を予算に数え、上限で止まる（#560）
#[test]
fn many_ground_points_count_the_work_of_the_profile_band() {
    let (plain, few, _) = draw_line(alignment(), Limits::default());
    plain.unwrap();
    // 横断を 1000 個足す。地盤線の点が 1000 増え、縦断図の欄の測点（0〜11 番）ごとに、1000 回多くたどる。
    // 平面図の測点は、地盤線をたどらない
    let mut line = alignment();
    let template = line.cross_sections[0].clone();
    line.cross_sections.extend((0..1000).map(|i| CrossSection {
        distance: 0.2 * f64::from(i),
        ..template.clone()
    }));
    let (many_result, many, _) = draw_line(line.clone(), Limits::default());
    many_result.unwrap();
    assert!(many >= few + 12 * 1000, "{few} {many}");
    let limits = Limits::default().with(Kind::Work, Limit::Finite(few + 1000));
    let (stopped, _, _) = draw_line(line, limits);
    assert!(
        matches!(stopped, Err(Stop::Exceeded(ref e)) if e.kind == Kind::Work),
        "{stopped:?}"
    );
}

/// 縦断線形の区間の多い線形では、平面図と縦断図の欄の測点ごとに、縦断線形の区間をたどる作業を予算に数え、上限で
/// 止まる（#727、PR #714 の 3 回目の確かめの指摘 2）
#[test]
fn many_vertical_segments_count_the_work_of_placing_stations() {
    let (plain, few, _) = draw_line(alignment(), Limits::default());
    plain.unwrap();
    // 初めの 2 % の勾配 100 m を、0.125 m の勾配 800 個に替える。平面図の測点（0〜11 番）と縦断図の欄の測点
    // （0〜11 番）ごとに、799 回多くたどる
    let mut line = alignment();
    line.vertical.remove(0);
    let pieces = (0..800).map(|i| {
        let start = 0.125 * f64::from(i);
        Vertical {
            start_distance: start,
            start_height: 50.0 + 0.02 * start,
            start_gradient: 0.02,
            length: 0.125,
            kind: VerticalKind::ConstantGradient,
            source: Ref::default(),
        }
    });
    line.vertical.splice(0..0, pieces);
    let (many_result, many, _) = draw_line(line.clone(), Limits::default());
    many_result.unwrap();
    assert!(many >= few + (12 + 12) * 799, "{few} {many}");
    let limits = Limits::default().with(Kind::Work, Limit::Finite(few + 1000));
    let (stopped, _, _) = draw_line(line, limits);
    assert!(
        matches!(stopped, Err(Stop::Exceeded(ref e)) if e.kind == Kind::Work),
        "{stopped:?}"
    );
}

/// 曲率の大きい緩和曲線は、折れ線にする点と区間の終わりの点を求める手間を予算に数え、上限で止まる（#727）
#[test]
fn steep_transitions_count_the_work_of_their_points() {
    let (plain, few, _) = draw_line(alignment(), Limits::default());
    plain.unwrap();
    // 終わりのブロス曲線（30 m）の初めの半径を 200 m から 1 m にする。向きの式を積む刻みが 3,000 になる
    let mut line = alignment();
    let last = line.horizontal.len() - 1;
    line.horizontal[last].kind = HorizontalKind::Transition {
        start_radius: Some(1.0),
        end_radius: None,
        curve: TransitionCurve::Bloss,
    };
    let (steep, many, _) = draw_line(line.clone(), Limits::default());
    steep.unwrap();
    // 折れ線の点（50 個ほど）ごとに、3,000 刻みを積む
    assert!(many >= few + 50 * 3_000, "{few} {many}");
    let limits = Limits::default().with(Kind::Work, Limit::Finite(few + 10_000));
    let (stopped, _, _) = draw_line(line, limits);
    assert!(
        matches!(stopped, Err(Stop::Exceeded(ref e)) if e.kind == Kind::Work),
        "{stopped:?}"
    );
}

/// 縦断図で、曲率の大きい縦断のクロソイドを点にするときも、点ごとの高さを求める手間（向きの式を積む刻み）を予算に
/// 数え、上限で止まる（#727、PR #751 の 1 回目の確かめの軽微 2）
#[test]
fn steep_vertical_clothoids_count_the_work_of_their_points() {
    let (plain, few, _) = draw_line(alignment(), Limits::default());
    plain.unwrap();
    // 初めの 2 % の勾配 100 m を、半径が無限から 50 m（下に凸）へ変わるクロソイドに替える。勾配の角が 1 ラジアン
    // 変わるので、高さを 1 つ求めるたびに、向きの式を 100 刻みずつ 129 回積む。点は 20 より多い
    let mut line = alignment();
    line.vertical[0].kind = VerticalKind::Clothoid {
        start_radius: None,
        end_radius: Some(-50.0),
    };
    let (steep, many, _) = draw_line(line.clone(), Limits::default());
    steep.unwrap();
    assert!(many >= few + 20 * 129 * 100, "{few} {many}");
    let limits = Limits::default().with(Kind::Work, Limit::Finite(few + 10_000));
    let (stopped, _, _) = draw_line(line, limits);
    assert!(
        matches!(stopped, Err(Stop::Exceeded(ref e)) if e.kind == Kind::Work),
        "{stopped:?}"
    );
}

/// 横断勾配・カント区間（`alignment.cant`）を図面化しない間は、区間ごとの出所で `civil.value.dropped` を報告する（#912）
#[test]
fn cant_segments_are_diagnosed_as_dropped_values() {
    use zumen_civil::{Cant, CantKind};

    let mut line = alignment();
    line.cant = vec![
        Cant {
            start_distance: 0.0,
            length: 50.0,
            kind: CantKind::Superelevation {
                start: [-2.0, 2.0],
                end: [-4.0, 4.0],
            },
            transition: None,
            source: Ref::at_bytes(10, 20),
        },
        Cant {
            start_distance: 50.0,
            length: 40.0,
            kind: CantKind::Rail {
                start: [0.0, 105.0],
                end: [0.0, 105.0],
                gauge: Some(1067.0),
            },
            transition: Some("CONSTANTCANT".into()),
            source: Ref::at_bytes(30, 40),
        },
    ];
    let mut diag = Diagnostics::new();
    drawing(
        &CivilModel::default(),
        &line,
        &Options::default(),
        &mut Cx::new(&mut Budget::default(), &mut diag, &CancelToken::new()),
    )
    .unwrap();
    let dropped: Vec<_> = diag
        .iter()
        .filter(|d| d.code() == codes::CIVIL_VALUE_DROPPED)
        .collect();
    assert_eq!(dropped.len(), 1);
    assert_eq!(dropped[0].count(), 2);
    assert_eq!(dropped[0].param("kind"), Some(&"cant".into()));
    assert_eq!(dropped[0].param("target"), Some(&"civil_drawing".into()));
    assert_eq!(
        dropped[0].places(),
        [Ref::at_bytes(10, 20), Ref::at_bytes(30, 40)]
    );
}
