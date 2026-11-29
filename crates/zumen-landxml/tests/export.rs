//! 新規文書の参照、書けない区間、予算と中断を検査する。
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits};
use zumen_civil::{HorizontalKind, TransitionCurve};
use zumen_landxml::{
    LandXml,
    export::{Project, write},
};
use zumen_sdk::{Codec, Error, Lift, conversion::ConversionFidelity};

fn metadata() -> Project<'static> {
    Project {
        name: "工区 & A",
        phase: "詳細",
        date: "2024-02-29",
        time: "01:02:03Z",
    }
}

#[test]
fn publishes_profile_cross_references_and_keeps_source_coordinates() {
    let mut b = Budget::default();
    let mut d = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut b, &mut d, &cancel);
    let model = LandXml::read(include_bytes!("fixtures/domain_values.xml"), &mut cx)
        .unwrap()
        .lift(&mut cx)
        .unwrap();
    let p = write(&model, &metadata(), 100, &mut cx).unwrap();
    let reopened = LandXml::read(&p.bytes, &mut cx)
        .unwrap()
        .lift(&mut cx)
        .unwrap();
    let a = &reopened.alignments[0];
    let s = &a.cross_sections[0];
    assert_eq!(s.profile.as_deref(), Some("design-a"));
    assert_eq!(a.vertical_name.as_deref(), s.profile.as_deref());
    assert_eq!(
        model.point_sets[0].points[0].class,
        reopened.point_sets[0].points[0].class
    );
    assert_eq!(model.point_sets[0].points[1].height, None);
    assert_eq!(reopened.point_sets[0].points[1].height, None);
    assert!(String::from_utf8(p.bytes).unwrap().contains("工区 &amp; A"));
    assert!(
        p.report
            .counts
            .iter()
            .any(|c| c.kind == "cant" && c.fidelity == ConversionFidelity::Dropped)
    );
    let source = &model.alignments[0];
    let design = s
        .lines
        .iter()
        .find(|l| l.name.as_deref() == Some("road-surface"))
        .unwrap();
    assert_eq!(design.points, source.cross_sections[0].lines[0].points);
    assert_eq!(
        source.cross_sections[0].lines[0].height_reference,
        design.height_reference
    );
    assert_eq!(
        source.ground_profiles[0].points,
        a.ground_profiles[0].points
    );
}

#[test]
fn unrepresentable_alignment_is_omitted_as_a_whole() {
    let mut b = Budget::default();
    let mut d = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut b, &mut d, &cancel);
    let mut model = LandXml::read(include_bytes!("fixtures/domain_values.xml"), &mut cx)
        .unwrap()
        .lift(&mut cx)
        .unwrap();
    let mut segment = model.alignments[0].horizontal[0].clone();
    segment.kind = HorizontalKind::Transition {
        start_radius: None,
        end_radius: Some(20.0),
        curve: TransitionCurve::Other("unspecified".into()),
    };
    model.alignments[0].horizontal.push(segment);
    let out = write(&model, &metadata(), 0, &mut cx).unwrap();
    assert!(out.report.truncated);
    assert!(
        out.report
            .counts
            .iter()
            .any(|r| r.kind == "alignment" && r.count == 1 && r.output_elements == 0)
    );
    let reopened = LandXml::read(&out.bytes, &mut cx)
        .unwrap()
        .lift(&mut cx)
        .unwrap();
    assert!(reopened.alignments.is_empty());
    assert_eq!(reopened.point_sets.len(), 1);
}

#[test]
fn writer_stops_without_partial_output_and_rejects_impossible_metadata() {
    let mut b = Budget::new(Limits::default().with(Kind::DecodedBytes, Limit::Finite(5)));
    let mut d = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut b, &mut d, &cancel);
    assert!(matches!(
        write(&Default::default(), &metadata(), 0, &mut cx),
        Err(Error::Stopped(_))
    ));
    cancel.cancel();
    assert!(matches!(
        write(&Default::default(), &metadata(), 0, &mut cx),
        Err(Error::Stopped(_))
    ));
    let mut options = metadata();
    options.date = "2023-02-29";
    assert_eq!(options.invalid_field(), Some("date"));
    options.date = "2000-02-29";
    options.time = "01:02:60";
    assert_eq!(options.invalid_field(), Some("time"));
    options.phase = "制\u{1}御";
    assert_eq!(options.invalid_field(), Some("project_phase"));
}

#[test]
fn existing_point_codes_connect_sections_and_new_codes_never_alias() {
    let source = include_str!("fixtures/domain_values.xml").replace(
        "<CrossSectPnt>3 0.75",
        "<CrossSectPnt code=\"zumen-1\">3 0.75",
    );
    let mut b = Budget::default();
    let mut d = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut b, &mut d, &cancel);
    let mut model = LandXml::read(source.as_bytes(), &mut cx)
        .unwrap()
        .lift(&mut cx)
        .unwrap();
    let mut next = model.alignments[0].cross_sections[0].clone();
    next.distance += 5.0;
    model.alignments[0].cross_sections.push(next);
    let out = write(&model, &metadata(), 100, &mut cx).unwrap();
    let xml = std::str::from_utf8(&out.bytes).unwrap();
    assert!(xml.contains("pressureUnit=\"HPA\""));
    assert_eq!(xml.matches("code=\"zumen-1\"").count(), 2);
    assert_eq!(xml.matches("code=\"zumen-2\"").count(), 1);
    assert_eq!(xml.matches("code=\"zumen-3\"").count(), 1);
    assert!(
        out.report
            .counts
            .iter()
            .any(|r| r.kind == "cross_section_point_code"
                && r.fidelity == ConversionFidelity::Approximated
                && r.count == 2)
    );
    let reopened = LandXml::read(&out.bytes, &mut cx)
        .unwrap()
        .lift(&mut cx)
        .unwrap();
    for (i, s) in reopened.alignments[0].cross_sections.iter().enumerate() {
        let line = s
            .lines
            .iter()
            .find(|l| l.role == zumen_civil::SurfaceRole::Design)
            .unwrap();
        assert_eq!(
            line.point_codes,
            vec![
                Some(format!("zumen-{}", i + 2)),
                Some("zumen-1".to_string())
            ]
        );
    }
}
