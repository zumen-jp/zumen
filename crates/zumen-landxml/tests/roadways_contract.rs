//! J-LandXML Ver.1.8 4-3-44〜47（`Roadways` / `Roadway` / `Speeds` / `DesignSpeed`）の
//! 構造化読み取り・線形参照解決・未対応子要素診断・全予算境界と中断を確かめる（#953）。
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "固定入力と既知値の検査"
)]

use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits, Stop};
#[cfg(test)]
use zumen_base::{Value, codes};
use zumen_civil::CivilModel;
use zumen_landxml::LandXml;
use zumen_sdk::{Codec, Error, Lift};

const INPUT: &str = r#"<LandXML xmlns="http://www.landxml.org/schema/LandXML-1.2" version="1.2">
  <CoordinateSystem horizontalDatum="JGD2024" verticalDatum="T.P." horizontalCoordinateSystemName="9(X,Y)"/>
  <Alignments>
    <Alignment name="main-road" staStart="1000" length="200">
      <CoordGeom><Line><Start>0 0</Start><End>200 0</End></Line></CoordGeom>
    </Alignment>
    <Alignment name="ramp-a" staStart="0" length="50">
      <CoordGeom><Line><Start>200 0</Start><End>250 10</End></Line></CoordGeom>
    </Alignment>
  </Alignments>
  <Roadways name="道路構成">
    <Roadway name="設計条件" alignmentRefs="main-road ramp-a" staStart="1000" staEnd="1200" desc="本線とランプ">
      <Speeds>
        <DesignSpeed staStart="1000" staEnd="1120" speed="60" desc="一般区間"/>
        <DesignSpeed staStart="1120" staEnd="1200" speed="40"/>
      </Speeds>
    </Roadway>
    <Roadway name="ランプ単独" alignmentRefs="ramp-a">
      <Speeds>
        <DesignSpeed speed="30"/>
      </Speeds>
    </Roadway>
  </Roadways>
</LandXML>
"#;

fn run(
    src: &str,
    limits: Limits,
    read_first: bool,
    cancel: bool,
) -> (Result<CivilModel, Error>, Diagnostics, Budget) {
    let mut budget = Budget::new(limits);
    let mut diagnostics = Diagnostics::new();
    let token = CancelToken::new();
    if cancel {
        token.cancel();
    }
    let file = if read_first {
        LandXml::read(
            src.as_bytes(),
            &mut Cx::new(
                &mut Budget::default(),
                &mut Diagnostics::new(),
                &CancelToken::new(),
            ),
        )
    } else {
        LandXml::read(
            src.as_bytes(),
            &mut Cx::new(&mut budget, &mut diagnostics, &token),
        )
    };
    let result =
        file.and_then(|file| file.lift(&mut Cx::new(&mut budget, &mut diagnostics, &token)));
    (result, diagnostics, budget)
}

fn verify_values(model: &CivilModel) {
    assert_eq!(model.roadways.len(), 2);
    let first = &model.roadways[0];
    assert_eq!(first.name.as_deref(), Some("設計条件"));
    assert_eq!(first.description.as_deref(), Some("本線とランプ"));
    assert_eq!(first.alignment_refs, ["main-road", "ramp-a"]);
    assert_eq!(first.start_station, Some(1000.0));
    assert_eq!(first.end_station, Some(1200.0));
    assert_eq!(first.design_speeds.len(), 2);
    assert_eq!(
        (
            first.design_speeds[0].start_station,
            first.design_speeds[0].end_station,
            first.design_speeds[0].speed,
            first.design_speeds[0].description.as_deref(),
        ),
        (Some(1000.0), Some(1120.0), 60.0, Some("一般区間"))
    );
    assert_eq!(
        (
            first.design_speeds[1].start_station,
            first.design_speeds[1].end_station,
            first.design_speeds[1].speed,
            first.design_speeds[1].description.as_deref(),
        ),
        (Some(1120.0), Some(1200.0), 40.0, None)
    );

    let second = &model.roadways[1];
    assert_eq!(second.name.as_deref(), Some("ランプ単独"));
    assert_eq!(second.description, None);
    assert_eq!(second.alignment_refs, ["ramp-a"]);
    assert_eq!(second.start_station, None);
    assert_eq!(second.end_station, None);
    assert_eq!(second.design_speeds.len(), 1);
    assert_eq!(second.design_speeds[0].speed, 30.0);
    assert_eq!(second.design_speeds[0].start_station, None);
    assert_eq!(second.design_speeds[0].end_station, None);

    for (source, fragment) in [
        (&first.source, "<Roadway name=\"設計条件\""),
        (
            &first.design_speeds[0].source,
            "<DesignSpeed staStart=\"1000\"",
        ),
        (&second.source, "<Roadway name=\"ランプ単独\""),
        (&second.design_speeds[0].source, "<DesignSpeed speed=\"30\""),
    ] {
        let range = source.bytes().unwrap();
        assert!(
            INPUT
                .get(range.start as usize..range.end as usize)
                .unwrap()
                .starts_with(fragment),
            "{fragment} not at {range:?}"
        );
    }
}

fn snapshot(
    result: &Result<CivilModel, Error>,
    diagnostics: &Diagnostics,
    budget: &Budget,
) -> String {
    let mut out = format!("{result:?}\n{diagnostics:?}\n");
    for &kind in Kind::ALL {
        out.push_str(&format!("{} {}\n", kind.name(), budget.used(kind)));
    }
    out.push_str(&format!("{:?}\n", budget.exceeded()));
    out
}

/// ネイティブと wasm32-wasip1 でビット列・出所・診断・全予算種別の境界停止を比較する記録。
pub fn verify_contracts() -> String {
    let mut out = String::new();
    for read_first in [false, true] {
        let (result, diagnostics, budget) = run(INPUT, Limits::default(), read_first, false);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        verify_values(result.as_ref().unwrap());
        let baseline = snapshot(&result, &diagnostics, &budget);
        out.push_str(&format!("read_first {read_first}\n{baseline}"));
        for &kind in Kind::ALL {
            let boundary = if kind == Kind::Depth {
                (0..64)
                    .find(|n| {
                        run(
                            INPUT,
                            Limits::default().with(kind, Limit::Finite(*n)),
                            read_first,
                            false,
                        )
                        .0
                        .is_ok()
                    })
                    .unwrap()
            } else {
                budget.used(kind)
            };
            if kind == Kind::Depth {
                assert!(
                    boundary > 0,
                    "expected Depth > 0 for read_first={read_first}"
                );
            }
            let (result, diagnostics, exact) = run(
                INPUT,
                Limits::default().with(kind, Limit::Finite(boundary)),
                read_first,
                false,
            );
            assert_eq!(snapshot(&result, &diagnostics, &exact), baseline);
            if boundary != 0 {
                let (result, diagnostics, below) = run(
                    INPUT,
                    Limits::default().with(kind, Limit::Finite(boundary - 1)),
                    read_first,
                    false,
                );
                assert!(
                    matches!(result, Err(Error::Stopped(Stop::Exceeded(ref e))) if e.kind == kind),
                    "read_first={read_first} kind={kind:?} boundary={boundary}: {result:?}"
                );
                if read_first {
                    assert!(
                        !diagnostics.is_empty(),
                        "expected stop diagnostic for {kind:?}"
                    );
                }
                out.push_str(&snapshot(&result, &diagnostics, &below));
            }
        }
        let (result, diagnostics, budget) = run(INPUT, Limits::default(), read_first, true);
        assert!(matches!(result, Err(Error::Stopped(Stop::Cancelled))));
        if read_first {
            assert!(!diagnostics.is_empty());
        }
        out.push_str(&snapshot(&result, &diagnostics, &budget));
    }
    out
}

#[test]
fn roadways_values_sources_and_budget_repeat() {
    assert_eq!(verify_contracts(), verify_contracts());
    zumen_sdk::testkit::roundtrip::<LandXml>(INPUT.as_bytes()).unwrap();
    zumen_sdk::testkit::deterministic::<LandXml>(INPUT.as_bytes()).unwrap();
    zumen_sdk::testkit::survives_lift::<LandXml, CivilModel>(INPUT.as_bytes()).unwrap();
}

#[test]
fn roadways_before_alignments_resolve_identically_and_map_to_alignment_ids() {
    let before = r#"<LandXML xmlns="http://www.landxml.org/schema/LandXML-1.2" version="1.2">
  <CoordinateSystem horizontalDatum="JGD2024" verticalDatum="T.P." horizontalCoordinateSystemName="9(X,Y)"/>
  <Roadways>
    <Roadway name="先に出る道路" alignmentRefs="shared"/>
  </Roadways>
  <Surfaces>
    <Surface name="shared" desc="ExistingGround">
      <Definition surfType="TIN">
        <Pnts><P id="1">0 0 0</P><P id="2">1 0 0</P><P id="3">0 1 0</P></Pnts>
        <Faces><F>1 2 3</F></Faces>
      </Definition>
    </Surface>
  </Surfaces>
  <Alignments>
    <Alignment name="shared" staStart="0" length="10">
      <CoordGeom><Line><Start>0 0</Start><End>10 0</End></Line></CoordGeom>
    </Alignment>
  </Alignments>
</LandXML>"#;
    let (model, diag, _) = run(before, Limits::default(), false, false);
    assert!(diag.is_empty(), "{diag:?}");
    let model = model.unwrap();
    assert_eq!(model.alignments[0].id, "alignment/0");
    assert_eq!(model.roadways[0].alignment_refs, ["alignment/0"]);
}

#[test]
fn missing_empty_and_ambiguous_alignment_refs_are_diagnosed_and_not_guessed() {
    // 未定義参照・空参照・属性省略
    let src = r#"<LandXML xmlns="http://www.landxml.org/schema/LandXML-1.2" version="1.2">
  <CoordinateSystem horizontalDatum="JGD2024" verticalDatum="T.P." horizontalCoordinateSystemName="9(X,Y)"/>
  <Alignments>
    <Alignment name="ok-road" staStart="0" length="10"/>
    <Alignment name="dup" staStart="0" length="10"/>
    <Alignment name="dup" staStart="0" length="20"/>
  </Alignments>
  <Roadways>
    <Roadway name="mixed" alignmentRefs="ok-road absent dup"/>
    <Roadway name="empty" alignmentRefs="   "/>
    <Roadway name="missing-attr"/>
  </Roadways>
</LandXML>"#;
    let (model, diag, _) = run(src, Limits::default(), false, false);
    let model = model.unwrap();
    assert_eq!(model.roadways.len(), 3);
    assert_eq!(model.roadways[0].alignment_refs, ["ok-road"]);
    assert!(model.roadways[1].alignment_refs.is_empty());
    assert!(model.roadways[2].alignment_refs.is_empty());
    let invalid: Vec<_> = diag
        .iter()
        .filter(|d| {
            d.code() == codes::LANDXML_VALUE_INVALID
                && d.params()
                    .iter()
                    .any(|(k, v)| *k == "field" && *v == Value::Text("alignmentRefs".into()))
        })
        .collect();
    assert_eq!(invalid.iter().map(|d| d.count()).sum::<u64>(), 4);
    assert!(invalid.iter().all(|d| !d.places().is_empty()));
}

#[test]
fn invalid_ranges_speeds_and_unsupported_children_are_diagnosed_with_sources() {
    let src = r#"<LandXML xmlns="http://www.landxml.org/schema/LandXML-1.2" version="1.2">
  <CoordinateSystem horizontalDatum="JGD2024" verticalDatum="T.P." horizontalCoordinateSystemName="9(X,Y)"/>
  <Alignments><Alignment name="a" staStart="0" length="100"/></Alignments>
  <Roadways>
    <Intersections/>
    <Roadway name="bad-range" alignmentRefs="a" staStart="200" staEnd="100">
      <Lanes/>
      <Speeds>
        <PostedSpeed speed="50"/>
        <DesignSpeed speed="0"/>
        <DesignSpeed speed="-40"/>
        <DesignSpeed speed="NaN"/>
        <DesignSpeed staStart="50" staEnd="10" speed="60"/>
        <DesignSpeed staStart="bad" speed="60"/>
        <DesignSpeed speed="80"><Feature name="extra"/></DesignSpeed>
      </Speeds>
    </Roadway>
    <Roadway name="bad-sta" alignmentRefs="a" staStart="bad" staEnd="Infinity"/>
  </Roadways>
</LandXML>"#;
    let (model, diag, _) = run(src, Limits::default(), false, false);
    let model = model.unwrap();
    assert_eq!(model.roadways.len(), 2);
    // 逆転範囲は保たず、不正な DesignSpeed も除かれる。有効な 80 km/h のみ保たれる
    assert_eq!(model.roadways[0].start_station, None);
    assert_eq!(model.roadways[0].end_station, None);
    assert_eq!(model.roadways[0].design_speeds.len(), 1);
    assert_eq!(model.roadways[0].design_speeds[0].speed, 80.0);
    assert_eq!(model.roadways[1].start_station, None);
    assert_eq!(model.roadways[1].end_station, None);

    for tag in ["Intersections", "Lanes", "PostedSpeed", "Feature"] {
        assert!(
            diag.iter().any(|d| {
                d.code() == codes::LANDXML_ELEMENT_UNSUPPORTED
                    && d.params()
                        .iter()
                        .any(|(k, v)| *k == "element" && *v == Value::Text(tag.into()))
                    && !d.places().is_empty()
            }),
            "expected unsupported diagnostic for {tag}: {diag:?}"
        );
    }
    assert!(
        diag.iter()
            .filter(|d| d.code() == codes::LANDXML_VALUE_INVALID)
            .map(|d| d.count())
            .sum::<u64>()
            >= 8,
        "{diag:?}"
    );
}

#[test]
fn small_mutations_on_roadways_are_bounded_and_repeatable() {
    for index in 0..64 {
        let mut bytes = INPUT.as_bytes().to_vec();
        let at = index * bytes.len() / 64;
        bytes[at] ^= 0x7f;
        zumen_sdk::testkit::survives_lift::<LandXml, CivilModel>(&bytes).unwrap();
    }
}
