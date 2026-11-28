//! IDS の読み取りと照合（決定 0217）。IDS と建物モデルは、テストの中で書いた小さなものだけを使う。

use zumen_base::{Budget, CancelToken, Code, Cx, Diagnostics, Kind, Limits, Severity, Stop, codes};
use zumen_building::{
    Building, Class, Classification, ClassificationReference, Document, ElementRef, Identity,
    Literal, Material, MaterialKind, MaterialPart, Measured, Membership, Opening, Parent,
    ParentKind, Properties, Property, PropertySet, Quantities, Quantity, QuantityKind, QuantitySet,
    TypeOf, TypedValue, Unit,
};
use zumen_ids::{AttributeValue, Ids, Lookup, Missing, Report, Status, check};
use zumen_sdk::Error;

fn with<T>(f: impl FnOnce(&mut Cx) -> T) -> (T, Diagnostics) {
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let result = f(&mut Cx::new(&mut budget, &mut diag, &cancel));
    (result, diag)
}

#[test]
fn shift_jis_invalid_element_names_are_decoded_in_diagnostics() {
    let mut src = b"<?xml version='1.0' encoding='Shift_JIS'?><".to_vec();
    src.extend_from_slice(&[0x83, 0x5b, 0x81, 0x5b]); // ゼー
    src.extend_from_slice(b"/>");
    let (result, diag) = with(|cx| Ids::read(&src, cx));
    assert!(matches!(result, Err(Error::Invalid)));
    let diagnostic = diag.iter().next().unwrap();
    assert_eq!(diagnostic.code(), codes::IDS_FILE_INVALID);
    assert!(diagnostic.params().iter().any(|(key, value)| {
        *key == "near" && value == &zumen_base::Value::Text("ゼー".into())
    }));

    let text = ids(&spec("x", &entity("IFCWALL"),
        "<@/><attribute><name><simpleValue>Name</simpleValue></name><value><xs:restriction base='xs:string'><xs:# value='2'/></xs:restriction></value></attribute>"))
        .replace("テスト", "test").replace("UTF-8", "Shift_JIS");
    let src: Vec<_> = text
        .bytes()
        .flat_map(|byte| match byte {
            b'@' => vec![0x83, 0x5b, 0x81, 0x5b], // ゼー
            b'#' => vec![0x83, 0x5d],             // ゾ
            _ => vec![byte],
        })
        .collect();
    let (result, diag) = with(|cx| Ids::read(&src, cx));
    assert!(result.is_ok(), "{diag:?}");
    for (code, kind) in [
        (codes::IDS_FACET_UNSUPPORTED, "ゼー"),
        (codes::IDS_RESTRICTION_UNSUPPORTED, "ゾ"),
    ] {
        assert!(diag.iter().any(|d| d.code() == code
            && d.params().iter().any(|(key, value)| {
                *key == "kind" && value == &zumen_base::Value::Text(kind.into())
            })));
    }
}

fn ids(specifications: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <ids xmlns=\"http://standards.buildingsmart.org/IDS\" \
         xmlns:xs=\"http://www.w3.org/2001/XMLSchema\">\
         <info><title>テスト</title></info><specifications>{specifications}</specifications></ids>"
    )
}

/// 必須の仕様
fn spec(name: &str, applicability: &str, requirements: &str) -> String {
    format!(
        "<specification name=\"{name}\" ifcVersion=\"IFC4\">\
         <applicability maxOccurs=\"unbounded\">{applicability}</applicability>\
         <requirements>{requirements}</requirements></specification>"
    )
}

fn entity(name: &str) -> String {
    format!("<entity><name><simpleValue>{name}</simpleValue></name></entity>")
}

fn simple(text: &str) -> String {
    format!("<simpleValue>{text}</simpleValue>")
}

fn class(name: &str, predefined: Option<&str>) -> Class {
    Class {
        name: name.to_owned(),
        predefined: predefined.map(str::to_owned),
        user_defined: None,
        original: name.to_owned(),
    }
}

fn millimetre() -> Unit {
    Unit {
        kind: "LENGTHUNIT".to_owned(),
        prefix: Some("MILLI".to_owned()),
        name: "METRE".to_owned(),
        scale: None,
    }
}

/// 壁 i1・扉 i2・階 i3・材料 i4・壁の型 i5・開口 i6・敷地 i7
fn building() -> Option<Building> {
    let mut document = Document::default();
    document.header.schemas = vec!["IFC4".to_owned()];
    let mut building = Building::new(document);
    let (refs, _) = with(|cx| {
        (1..=7)
            .map(|n| building.push(None, n, cx))
            .collect::<Option<Vec<ElementRef>>>()
    });
    let [wall, door, storey, concrete, wall_type, opening, site] = refs?.try_into().ok()?;
    let c = &mut building.components;
    c.class.insert(wall, class("IfcWall", Some("SOLIDWALL")));
    c.class.insert(door, class("IfcDoor", None));
    c.class.insert(storey, class("IfcBuildingStorey", None));
    c.class.insert(concrete, class("IfcMaterial", None));
    c.class
        .insert(wall_type, class("IfcWallType", Some("SHEAR")));
    c.class.insert(opening, class("IfcOpeningElement", None));
    c.class.insert(site, class("IfcSite", None));
    c.identity.insert(
        wall,
        Identity {
            name: Some("W1".to_owned()),
            ..Identity::default()
        },
    );
    c.identity.insert(
        concrete,
        Identity {
            name: Some("Concrete".to_owned()),
            ..Identity::default()
        },
    );
    let property = |name: &str, type_name: &str, value: Literal| Property {
        name: name.to_owned(),
        value: Some(TypedValue {
            type_name: Some(type_name.to_owned()),
            value,
        }),
        unit: None,
    };
    c.properties.insert(
        wall,
        Properties {
            sets: vec![PropertySet {
                name: "Pset_WallCommon".to_owned(),
                properties: vec![
                    property("IsExternal", "IfcBoolean", Literal::Boolean(true)),
                    property("FireRating", "IfcLabel", Literal::Text("F30".to_owned())),
                    property("Reference", "IfcIdentifier", Literal::Text(String::new())),
                ],
            }],
        },
    );
    c.properties.insert(
        wall_type,
        Properties {
            sets: vec![PropertySet {
                name: "Pset_WallCommon".to_owned(),
                properties: vec![
                    property("IsExternal", "IfcBoolean", Literal::Boolean(false)),
                    property("LoadBearing", "IfcBoolean", Literal::Boolean(false)),
                ],
            }],
        },
    );
    c.quantities.insert(
        wall,
        Quantities {
            sets: vec![QuantitySet {
                name: "Qto_WallBaseQuantities".to_owned(),
                method: None,
                quantities: vec![Quantity {
                    name: "Length".to_owned(),
                    kind: QuantityKind::Length,
                    value: Measured {
                        value: 2500.0,
                        unit: Some(millimetre()),
                    },
                    formula: None,
                }],
            }],
        },
    );
    c.material.insert(
        wall,
        Material {
            kind: MaterialKind::Single,
            parts: vec![MaterialPart {
                material: Some(concrete),
                name: None,
                thickness: None,
            }],
            direction: None,
            offset: None,
        },
    );
    c.classification.insert(
        wall,
        Classification {
            references: vec![ClassificationReference {
                system: Some("Uniclass".to_owned()),
                edition: None,
                code: Some("EF_25_10".to_owned()),
                name: None,
            }],
        },
    );
    c.parent.insert(
        wall,
        Parent {
            of: Some(Membership {
                target: storey,
                kind: ParentKind::Contained,
                order: None,
            }),
            referenced_in: Vec::new(),
        },
    );
    c.r#type.insert(wall, TypeOf { target: wall_type });
    c.opening.insert(opening, Opening::Voids(wall));
    c.opening.insert(door, Opening::Fills(opening));
    Some(building)
}

fn read(text: &str) -> (Result<Ids, Error>, Diagnostics) {
    with(|cx| Ids::read(text.as_bytes(), cx))
}

fn run(specifications: &str, lookup: Option<&dyn Lookup>) -> Result<Report, Error> {
    let model = building().ok_or(Error::Invalid)?;
    let parsed = read(&ids(specifications)).0?;
    let lookup = lookup.unwrap_or(&model);
    with(|cx| check(&model, &parsed, lookup, cx)).0
}

fn statuses(report: &Report) -> Vec<(&str, Status)> {
    report
        .specifications
        .iter()
        .map(|s| (s.name.as_str(), s.status))
        .collect()
}

fn findings(report: &Report) -> Vec<(Code, Severity, Option<&str>)> {
    report
        .findings
        .iter()
        .map(|f| {
            (
                f.diagnostic.code(),
                f.level,
                f.diagnostic.places().first().and_then(|p| p.id()),
            )
        })
        .collect()
}

/// 分類・材料の名前・単一の値でないプロパティを持たない作り手
struct Lifted;

impl Lookup for Lifted {
    fn missing(&self, _what: Missing) -> bool {
        true
    }
}

#[test]
fn reads_specifications() {
    let (parsed, diag) = read(&ids(&spec("壁", &entity("IFCWALL"), "")));
    let parsed = parsed.unwrap();
    assert_eq!(parsed.title(), Some("テスト"));
    assert_eq!(parsed.specifications().len(), 1);
    assert_eq!(parsed.specifications()[0].name(), "壁");
    assert_eq!(parsed.specifications()[0].versions(), ["IFC4"]);
    assert!(diag.is_empty());
}

#[test]
fn utf16_specifications_keep_names_and_apply_their_requirements() {
    let source = ids(&spec(
        "壁の名前",
        &entity("IFCWALL"),
        "<attribute><name><simpleValue>Name</simpleValue></name><value><simpleValue>W1</simpleValue></value></attribute>",
    )).replace("encoding=\"UTF-8\"", "encoding=\"UTF-16\"");
    for little in [true, false] {
        let mut src = if little {
            vec![0xff, 0xfe]
        } else {
            vec![0xfe, 0xff]
        };
        for unit in source.encode_utf16() {
            src.extend(if little {
                unit.to_le_bytes()
            } else {
                unit.to_be_bytes()
            });
        }
        let (parsed, diag) = with(|cx| Ids::read(&src, cx));
        assert!(diag.is_empty(), "{diag:?}");
        let parsed = parsed.unwrap();
        assert_eq!(parsed.title(), Some("テスト"));
        assert_eq!(parsed.specifications()[0].name(), "壁の名前");
        assert_eq!(parsed.specifications()[0].versions(), ["IFC4"]);
        let model = building().unwrap();
        let (report, diag) = with(|cx| check(&model, &parsed, &model, cx));
        assert!(diag.is_empty(), "{diag:?}");
        let report = report.unwrap();
        assert_eq!(statuses(&report), [("壁の名前", Status::Passed)]);
        assert_eq!(report.specifications[0].applicable, 1);
        assert!(report.findings.is_empty());
    }
}

#[test]
fn entity_and_predefined_type() {
    let typed = |predefined: &str| {
        format!(
            "<entity><name>{}</name><predefinedType>{}</predefinedType></entity>",
            simple("IFCWALL"),
            simple(predefined)
        )
    };
    let report = run(
        &[
            spec("壁", &entity("IFCWALL"), ""),
            // 型の種類が要素の種類に勝つ
            spec("型の種類", &typed("SHEAR"), ""),
            spec("要素の種類", &typed("SOLIDWALL"), ""),
            spec("梁", &entity("IFCBEAM"), ""),
        ]
        .concat(),
        None,
    )
    .unwrap();
    assert_eq!(
        statuses(&report),
        [
            ("壁", Status::Passed),
            ("型の種類", Status::Passed),
            ("要素の種類", Status::Failed),
            ("梁", Status::Failed),
        ]
    );
    assert_eq!(report.specifications[0].applicable, 1);
    assert!(
        findings(&report)
            .iter()
            .all(|f| f.0 == codes::IDS_APPLICABILITY_MISSING && f.1 == Severity::Error)
    );
}

#[test]
fn attribute_facet() {
    let attribute = |name: &str, value: Option<&str>, cardinality: &str| {
        let value = value.map_or(String::new(), |v| format!("<value>{}</value>", simple(v)));
        format!(
            "<attribute cardinality=\"{cardinality}\"><name>{}</name>{value}</attribute>",
            simple(name)
        )
    };
    let wall = entity("IFCWALL");
    let report = run(
        &[
            spec("名前", &wall, &attribute("Name", Some("W1"), "required")),
            spec(
                "違う名前",
                &wall,
                &attribute("Name", Some("W2"), "required"),
            ),
            spec(
                "説明なし",
                &wall,
                &attribute("Description", None, "required"),
            ),
            spec(
                "任意の説明",
                &wall,
                &attribute("Description", None, "optional"),
            ),
            spec("禁じた名前", &wall, &attribute("Name", None, "prohibited")),
            // コンポーネントにない属性は、EXPRESS がなければ確かめられない
            spec("高さ", &wall, &attribute("OverallHeight", None, "required")),
        ]
        .concat(),
        None,
    )
    .unwrap();
    assert_eq!(
        statuses(&report),
        [
            ("名前", Status::Passed),
            ("違う名前", Status::Failed),
            ("説明なし", Status::Failed),
            ("任意の説明", Status::Passed),
            ("禁じた名前", Status::Failed),
            ("高さ", Status::Unknown),
        ]
    );
    assert_eq!(
        findings(&report),
        [
            (codes::IDS_REQUIREMENT_INVALID, Severity::Error, Some("i1")),
            (codes::IDS_REQUIREMENT_INVALID, Severity::Error, Some("i1")),
            (codes::IDS_REQUIREMENT_INVALID, Severity::Error, Some("i1")),
            (
                codes::IDS_REQUIREMENT_UNSUPPORTED,
                Severity::Info,
                Some("i1")
            ),
        ]
    );
}

#[test]
fn property_facet_with_type_and_units() {
    let property = |set: &str, name: &str, data_type: &str, value: Option<&str>| {
        let value = value.map_or(String::new(), |v| format!("<value>{v}</value>"));
        format!(
            "<property dataType=\"{data_type}\"><propertySet>{}</propertySet>\
             <baseName>{}</baseName>{value}</property>",
            simple(set),
            simple(name)
        )
    };
    let wall = entity("IFCWALL");
    let report = run(
        &[
            // 要素の値が型の値に代わる
            spec("外壁", &wall, &property("Pset_WallCommon", "IsExternal", "IFCBOOLEAN", Some(&simple("true")))),
            // 型から受け継ぐ
            spec("耐力", &wall, &property("Pset_WallCommon", "LoadBearing", "IFCBOOLEAN", Some(&simple("false")))),
            spec("型の違い", &wall, &property("Pset_WallCommon", "FireRating", "IFCTEXT", None)),
            spec("ないもの", &wall, &property("Pset_WallCommon", "Combustible", "IFCBOOLEAN", None)),
            // 空の文字は値がないのでなく、合わない
            spec("空の参照", &wall, &property("Pset_WallCommon", "Reference", "IFCIDENTIFIER", None)),
            // 2500 mm は 2.5 m
            spec("長さ", &wall, &property("Qto_WallBaseQuantities", "Length", "IFCLENGTHMEASURE", Some(&simple("2.5")))),
            spec("長さの範囲", &wall, &property("Qto_WallBaseQuantities", "Length", "IFCLENGTHMEASURE",
                Some("<xs:restriction base=\"xs:double\"><xs:minInclusive value=\"2\"/><xs:maxExclusive value=\"2.5\"/></xs:restriction>"))),
            spec("耐火の式", &wall, &property("Pset_WallCommon", "FireRating", "IFCLABEL",
                Some("<xs:restriction base=\"xs:string\"><xs:pattern value=\"F[0-9]+\"/></xs:restriction>"))),
        ]
        .concat(),
        None,
    )
    .unwrap();
    assert_eq!(
        statuses(&report),
        [
            ("外壁", Status::Passed),
            ("耐力", Status::Passed),
            ("型の違い", Status::Failed),
            ("ないもの", Status::Failed),
            ("空の参照", Status::Failed),
            ("長さ", Status::Passed),
            ("長さの範囲", Status::Failed),
            ("耐火の式", Status::Passed),
        ]
    );
    // 単一の値でないプロパティを持たない作り手では、ないプロパティは確かめられない
    let report = run(
        &spec(
            "ないもの",
            &wall,
            &property("Pset_WallCommon", "Combustible", "IFCBOOLEAN", None),
        ),
        Some(&Lifted),
    )
    .unwrap();
    assert_eq!(statuses(&report), [("ないもの", Status::Unknown)]);
}

#[test]
fn material_classification_and_part_of() {
    let wall = entity("IFCWALL");
    let material = |value: &str| format!("<material><value>{}</value></material>", simple(value));
    let classification = |system: &str, value: &str| {
        format!(
            "<classification><value>{}</value><system>{}</system></classification>",
            simple(value),
            simple(system)
        )
    };
    let part_of = |entity_name: &str, relation: &str| {
        format!(
            "<partOf relation=\"{relation}\">{}</partOf>",
            entity(entity_name)
        )
    };
    let report = run(
        &[
            spec("コンクリート", &wall, &material("Concrete")),
            spec("鋼", &wall, &material("Steel")),
            spec("分類", &wall, &classification("Uniclass", "EF_25_10")),
            spec(
                "ほかの体系",
                &wall,
                &classification("OmniClass", "EF_25_10"),
            ),
            spec(
                "階",
                &wall,
                &part_of("IFCBUILDINGSTOREY", "IFCRELCONTAINEDINSPATIALSTRUCTURE"),
            ),
            spec(
                "敷地",
                &wall,
                &part_of("IFCSITE", "IFCRELCONTAINEDINSPATIALSTRUCTURE"),
            ),
            // 扉は開口を埋め、開口は壁にあく
            spec(
                "扉の壁",
                &entity("IFCDOOR"),
                &part_of("IFCWALL", "IFCRELVOIDSELEMENT IFCRELFILLSELEMENT"),
            ),
            spec(
                "扉の階",
                &entity("IFCDOOR"),
                &part_of("IFCWALL", "IFCRELAGGREGATES"),
            ),
        ]
        .concat(),
        None,
    )
    .unwrap();
    assert_eq!(
        statuses(&report),
        [
            ("コンクリート", Status::Passed),
            ("鋼", Status::Failed),
            ("分類", Status::Passed),
            ("ほかの体系", Status::Failed),
            ("階", Status::Passed),
            ("敷地", Status::Failed),
            ("扉の壁", Status::Passed),
            ("扉の階", Status::Failed),
        ]
    );
    // 分類と材料の名前を持たない作り手では、見つからなければ確かめられない
    let report = run(
        &[
            spec("鋼", &wall, &material("Steel")),
            spec(
                "ほかの体系",
                &wall,
                &classification("OmniClass", "EF_25_10"),
            ),
        ]
        .concat(),
        Some(&Lifted),
    )
    .unwrap();
    assert_eq!(
        statuses(&report),
        [("鋼", Status::Unknown), ("ほかの体系", Status::Unknown)]
    );
}

#[test]
fn specification_occurrence() {
    let occurs = |name: &str, min: u32, max: &str, applicability: &str| {
        format!(
            "<specification name=\"{name}\" ifcVersion=\"IFC4\">\
             <applicability minOccurs=\"{min}\" maxOccurs=\"{max}\">{applicability}</applicability>\
             </specification>"
        )
    };
    let report = run(
        &[
            occurs("任意の梁", 0, "unbounded", &entity("IFCBEAM")),
            occurs("禁じた梁", 0, "0", &entity("IFCBEAM")),
            occurs("禁じた壁", 0, "0", &entity("IFCWALL")),
        ]
        .concat(),
        None,
    )
    .unwrap();
    assert_eq!(
        statuses(&report),
        [
            ("任意の梁", Status::Passed),
            ("禁じた梁", Status::Passed),
            ("禁じた壁", Status::Failed),
        ]
    );
    assert_eq!(
        findings(&report),
        [(codes::IDS_APPLICABILITY_EXISTS, Severity::Error, Some("i1"))]
    );
}

#[test]
fn optional_requirement_fails_as_warning() {
    let report = run(
        &spec(
            "任意の名前",
            &entity("IFCWALL"),
            &format!(
                "<attribute cardinality=\"optional\"><name>{}</name><value>{}</value></attribute>",
                simple("Name"),
                simple("W2")
            ),
        ),
        None,
    )
    .unwrap();
    assert_eq!(
        findings(&report),
        [(
            codes::IDS_REQUIREMENT_INVALID,
            Severity::Warning,
            Some("i1")
        )]
    );
}

#[test]
fn applicability_that_cannot_be_checked() {
    let report = run(
        &spec(
            "分類した壁",
            &[
                entity("IFCWALL"),
                "<classification><system><simpleValue>X</simpleValue></system></classification>"
                    .to_owned(),
            ]
            .concat(),
            "",
        ),
        Some(&Lifted),
    )
    .unwrap();
    assert_eq!(statuses(&report), [("分類した壁", Status::Unknown)]);
    assert_eq!(
        findings(&report),
        [(
            codes::IDS_APPLICABILITY_UNSUPPORTED,
            Severity::Info,
            Some("i1")
        )]
    );
}

#[test]
fn rejects_unreadable_ids() {
    for text in [
        // IDS の名前空間でない
        "<ids xmlns=\"urn:other\"><specifications/></ids>".to_owned(),
        // 仕様の名前がない
        ids("<specification ifcVersion=\"IFC4\"><applicability/></specification>"),
        // 値の決まりに型がない
        ids(&spec(
            "型なし",
            &entity("IFCWALL"),
            "<property><propertySet><simpleValue>P</simpleValue></propertySet>\
             <baseName><simpleValue>B</simpleValue></baseName>\
             <value><simpleValue>1</simpleValue></value></property>",
        )),
        // 禁じる仕様に要件がある
        ids(&format!(
            "<specification name=\"x\" ifcVersion=\"IFC4\"><applicability minOccurs=\"0\" maxOccurs=\"0\">{}</applicability>\
             <requirements>{}</requirements></specification>",
            entity("IFCWALL"),
            entity("IFCWALL")
        )),
    ] {
        let (result, diag) = read(&text);
        assert_eq!(result, Err(Error::Invalid), "{text}");
        assert!(
            diag.iter().any(|d| d.code() == codes::IDS_FILE_INVALID),
            "{text}"
        );
    }
}

#[test]
fn reports_unknown_facets_and_restrictions() {
    let text = ids(&spec(
        "知らないもの",
        &entity("IFCWALL"),
        &[
            "<color><value><simpleValue>red</simpleValue></value></color>",
            "<attribute><name><simpleValue>Name</simpleValue></name><value>\
             <xs:restriction base=\"xs:string\"><xs:annotation/><xs:totalDigits value=\"2\"/></xs:restriction>\
             </value></attribute>",
        ]
        .concat(),
    ));
    let (parsed, diag) = read(&text);
    assert!(parsed.is_ok());
    let found: Vec<_> = diag.iter().map(|d| d.code()).collect();
    assert_eq!(
        found,
        [
            codes::IDS_FACET_UNSUPPORTED,
            codes::IDS_RESTRICTION_UNSUPPORTED
        ]
    );
    let report = run(
        &spec(
            "知らないもの",
            &entity("IFCWALL"),
            "<color><value><simpleValue>red</simpleValue></value></color>",
        ),
        None,
    )
    .unwrap();
    assert_eq!(statuses(&report), [("知らないもの", Status::Unknown)]);
}

#[test]
fn stops_on_budget() {
    let model = building().unwrap();
    let parsed = read(&ids(&spec("壁", &entity("IFCWALL"), ""))).0.unwrap();
    let mut budget =
        Budget::new(Limits::default().with(zumen_base::Kind::Work, zumen_base::Limit::Finite(1)));
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let result = check(
        &model,
        &parsed,
        &model,
        &mut Cx::new(&mut budget, &mut diag, &cancel),
    );
    assert!(matches!(result, Err(Error::Stopped(_))));
}

/// 要素ごとに、値のない属性を決まった数だけ返す作り手
struct Wide(usize);

impl Lookup for Wide {
    fn attributes(
        &self,
        _building: &Building,
        _element: ElementRef,
        _cx: &mut Cx,
    ) -> Result<Option<Vec<(String, AttributeValue)>>, Stop> {
        Ok(Some(
            (0..self.0)
                .map(|i| (format!("A{i}"), AttributeValue::Null))
                .collect(),
        ))
    }
}

/// 属性の facet は、作り手が返した属性ごとに、名前と値を比べる手間を 1 つ数える（#672）
#[test]
fn counts_each_attribute_the_lookup_returns() {
    let model = building().unwrap();
    let parsed = read(&ids(&spec(
        "属性",
        &entity("IFCWALL"),
        "<attribute><name><simpleValue>A0</simpleValue></name></attribute>",
    )))
    .0
    .unwrap();
    let work = |lookup: &Wide| {
        let mut budget = Budget::new(Limits::default());
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let report = check(
            &model,
            &parsed,
            lookup,
            &mut Cx::new(&mut budget, &mut diag, &cancel),
        )
        .unwrap();
        assert_eq!(statuses(&report), [("属性", Status::Failed)]);
        budget.used(Kind::Work)
    };
    // 壁は 1 つで、属性の facet も 1 つ。属性ごとに、比べる手間の 1 と、名前の文字を読む手間と値の決まりを当てる
    // 手間（どちらも 1。#732）を数える
    assert_eq!(work(&Wide(1000)) - work(&Wide(10)), 990 * 3);
}

/// 照合と読み取りに使った作業の予算
fn used_work(f: impl FnOnce(&mut Cx) -> Result<(), Error>) -> (Result<(), Error>, u64) {
    let mut budget = Budget::new(Limits::default());
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let result = f(&mut Cx::new(&mut budget, &mut diag, &cancel));
    (result, budget.used(Kind::Work))
}

/// 式（`xs:pattern`）の照合は、文字列の文字の数と式の大きさの積の手間を、照合の前に予算に数える（#732）
#[test]
fn counts_the_work_of_matching_patterns() {
    let parsed = read(&ids(&spec(
        "名前",
        &entity("IFCWALL"),
        "<attribute><name><simpleValue>Name</simpleValue></name><value>\
         <xs:restriction base=\"xs:string\"><xs:pattern value=\"W*\"/></xs:restriction>\
         </value></attribute>",
    )))
    .0
    .unwrap();
    let named = |length: usize| {
        let mut model = building().unwrap();
        let wall = ElementRef(0);
        model.components.identity.insert(
            wall,
            Identity {
                name: Some("W".repeat(length)),
                ..Identity::default()
            },
        );
        model
    };
    let work = |length: usize| {
        let model = named(length);
        let (result, used) = used_work(|cx| {
            let report = check(&model, &parsed, &model, cx)?;
            assert_eq!(statuses(&report), [("名前", Status::Passed)]);
            Ok(())
        });
        result.unwrap();
        used
    };
    // 式 `W*` は、合った・分かれ目・1 文字の 3 つの状態と、1 文字の集まりの手間 2 で、1 文字に 5 を数える
    let (few, many) = (work(10), work(10_010));
    assert!(many - few >= 10_000 * 5, "{few} {many}");
    let model = named(10_010);
    let mut budget =
        Budget::new(Limits::default().with(Kind::Work, zumen_base::Limit::Finite(few + 10_000)));
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let result = check(
        &model,
        &parsed,
        &model,
        &mut Cx::new(&mut budget, &mut diag, &cancel),
    );
    assert!(matches!(result, Err(Error::Stopped(_))), "{result:?}");
}

/// 式を読む手間（`{n,m}` を展開する回数）も、読み取りの予算に数える（#732）
#[test]
fn counts_the_work_of_reading_patterns() {
    let work = |count: usize| {
        let text = ids(&spec(
            "式",
            &entity("IFCWALL"),
            &format!(
                "<attribute><name><simpleValue>Name</simpleValue></name><value>\
                 <xs:restriction base=\"xs:string\"><xs:pattern value=\"(ab){{{count}}}\"/>\
                 </xs:restriction></value></attribute>"
            ),
        ));
        let (result, used) = used_work(|cx| Ids::read(text.as_bytes(), cx).map(|_| ()));
        result.unwrap();
        used
    };
    let (few, many) = (work(10), work(2_010));
    assert!(many - few >= 2_000 * 2, "{few} {many}");
}

/// プロパティの facet は、要素と型のセットと項目ごとに手間を数える（#732）
#[test]
fn counts_the_work_of_gathering_properties() {
    let parsed = read(&ids(&spec(
        "プロパティ",
        &entity("IFCWALL"),
        "<property><propertySet><simpleValue>Pset_Many</simpleValue></propertySet>\
         <baseName><simpleValue>P0</simpleValue></baseName></property>",
    )))
    .0
    .unwrap();
    let wide = |count: usize| {
        let mut model = building().unwrap();
        let set = || Properties {
            sets: vec![PropertySet {
                name: "Pset_Many".to_owned(),
                properties: (0..count)
                    .map(|i| Property {
                        name: format!("P{i}"),
                        value: Some(TypedValue {
                            type_name: Some("IfcLabel".to_owned()),
                            value: Literal::Text("x".to_owned()),
                        }),
                        unit: None,
                    })
                    .collect(),
            }],
        };
        // 壁 i1 と、壁の型 i5 に、同じ名前のプロパティを置く
        model.components.properties.insert(ElementRef(0), set());
        model.components.properties.insert(ElementRef(4), set());
        model
    };
    let work = |count: usize| {
        let model = wide(count);
        let (result, used) = used_work(|cx| check(&model, &parsed, &model, cx).map(|_| ()));
        result.unwrap();
        used
    };
    // 要素と型の項目ごとに 1 を数え、要素の項目ごとに名前を比べる
    let (few, many) = (work(10), work(2_010));
    assert!(many - few >= 2 * 2_000 + 2_000, "{few} {many}");
}

/// 名前の長さに比例する手間（プロパティの名前を表で引く、属性の値を写す、指摘に仕様の名前を写す）も数える（#732）
#[test]
fn counts_the_work_of_long_names() {
    let long = "N".repeat(160_000);
    let parsed = read(&ids(&format!(
        "{}{}",
        spec(
            "プロパティ",
            &entity("IFCWALL"),
            "<property><propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet>\
             <baseName><simpleValue>Missing</simpleValue></baseName></property>",
        ),
        spec(
            "属性",
            &entity("IFCWALL"),
            "<attribute><name><simpleValue>Name</simpleValue></name></attribute>",
        )
    )))
    .0
    .unwrap();
    let work = |name: &str| {
        let mut model = building().unwrap();
        let property = Property {
            name: name.to_owned(),
            value: None,
            unit: None,
        };
        // 壁 i1 と壁の型 i5 のセットに、長い名前のプロパティを足す。壁の名前も長くする
        for owner in [ElementRef(0), ElementRef(4)] {
            if let Some(properties) = model.components.properties.get(owner) {
                let mut properties = properties.clone();
                properties.sets[0].properties.push(property.clone());
                model.components.properties.insert(owner, properties);
            }
        }
        model.components.identity.insert(
            ElementRef(0),
            Identity {
                name: Some(name.to_owned()),
                ..Identity::default()
            },
        );
        let (result, used) = used_work(|cx| check(&model, &parsed, &model, cx).map(|_| ()));
        result.unwrap();
        used
    };
    // 2 つのプロパティの名前を表で引き、名前で比べる。壁の名前を写し、比べる
    let (short, long) = (work("N"), work(&long));
    assert!(long - short >= 4 * 10_000, "{short} {long}");

    // 指摘ごとに、仕様の名前を 2 回写す
    let named = |name: &str| {
        let parsed = read(&ids(&spec(
            name,
            &entity("IFCWALL"),
            "<attribute><name><simpleValue>Tag</simpleValue></name></attribute>",
        )))
        .0
        .unwrap();
        let model = building().unwrap();
        let (result, used) = used_work(|cx| {
            let report = check(&model, &parsed, &model, cx)?;
            assert_eq!(report.findings.len(), 1);
            Ok(())
        });
        result.unwrap();
        used
    };
    let (short, long) = (named("N"), named(&"N".repeat(160_000)));
    assert!(long - short >= 2 * 10_000, "{short} {long}");

    // 分類の体系の名前を、重ねないための表で引き、名前で比べる
    let parsed = read(&ids(&spec(
        "分類",
        &entity("IFCWALL"),
        "<classification><system><simpleValue>Other</simpleValue></system></classification>",
    )))
    .0
    .unwrap();
    let system = |name: &str| {
        let mut model = building().unwrap();
        model.components.classification.insert(
            ElementRef(0),
            Classification {
                references: vec![ClassificationReference {
                    system: Some(name.to_owned()),
                    edition: None,
                    code: None,
                    name: None,
                }],
            },
        );
        let (result, used) = used_work(|cx| check(&model, &parsed, &model, cx).map(|_| ()));
        result.unwrap();
        used
    };
    let (short, long) = (system("N"), system(&"N".repeat(160_000)));
    assert!(long - short >= 2 * 10_000, "{short} {long}");
}

/// 型の PredefinedType が NOTDEFINED なら要素の PredefinedType へフォールバックし、
/// 型の PredefinedType が USERDEFINED なら ElementType と literal "USERDEFINED" の両方に一致する（#956）。
#[test]
fn predefined_type_handles_type_notdefined_fallback_and_type_userdefined_literal() {
    let mut model = building().unwrap();
    let wall = ElementRef(0);
    let wall_type = ElementRef(4);

    // Case 1: 型が NOTDEFINED、要素が PARTITIONING -> 要素の PARTITIONING にフォールバックする
    model
        .components
        .class
        .insert(wall, class("IfcWall", Some("PARTITIONING")));
    model
        .components
        .class
        .insert(wall_type, class("IfcWallType", Some("NOTDEFINED")));
    let xml = ids(&[
        spec(
            "型NOTDEFINED→要素PARTITIONING",
            "<entity><name><simpleValue>IFCWALL</simpleValue></name><predefinedType><simpleValue>PARTITIONING</simpleValue></predefinedType></entity>",
            "<attribute><name><simpleValue>Name</simpleValue></name></attribute>",
        ),
        spec(
            "型NOTDEFINEDには一致しない",
            "<entity><name><simpleValue>IFCWALL</simpleValue></name><predefinedType><simpleValue>NOTDEFINED</simpleValue></predefinedType></entity>",
            "<attribute><name><simpleValue>Name</simpleValue></name></attribute>",
        ),
    ]
    .concat());
    let parsed = with(|cx| Ids::read(xml.as_bytes(), cx)).0.unwrap();
    let report = with(|cx| check(&model, &parsed, &model, cx)).0.unwrap();
    assert_eq!(report.specifications[0].applicable, 1);
    assert_eq!(report.specifications[0].status, Status::Passed);
    assert_eq!(report.specifications[1].applicable, 0);

    // Case 2: 型が USERDEFINED + ElementType="CustomWall"、要素が SOLIDWALL ->
    // CustomWall と USERDEFINED のどちらにも一致し、要素側の SOLIDWALL には一致しない
    model
        .components
        .class
        .insert(wall, class("IfcWall", Some("SOLIDWALL")));
    model.components.class.insert(
        wall_type,
        Class {
            name: "IfcWallType".to_owned(),
            predefined: Some("USERDEFINED".to_owned()),
            user_defined: Some("CustomWall".to_owned()),
            original: "IfcWallType".to_owned(),
        },
    );
    let xml = ids(&[
        spec(
            "型の独自名",
            "<entity><name><simpleValue>IFCWALL</simpleValue></name><predefinedType><simpleValue>CustomWall</simpleValue></predefinedType></entity>",
            "<attribute><name><simpleValue>Name</simpleValue></name></attribute>",
        ),
        spec(
            "型のUSERDEFINED文字",
            "<entity><name><simpleValue>IFCWALL</simpleValue></name><predefinedType><simpleValue>USERDEFINED</simpleValue></predefinedType></entity>",
            "<attribute><name><simpleValue>Name</simpleValue></name></attribute>",
        ),
        spec(
            "要素のSOLIDWALLは上書き",
            "<entity><name><simpleValue>IFCWALL</simpleValue></name><predefinedType><simpleValue>SOLIDWALL</simpleValue></predefinedType></entity>",
            "<attribute><name><simpleValue>Name</simpleValue></name></attribute>",
        ),
    ]
    .concat());
    let parsed = with(|cx| Ids::read(xml.as_bytes(), cx)).0.unwrap();
    let report = with(|cx| check(&model, &parsed, &model, cx)).0.unwrap();
    assert_eq!(report.specifications[0].applicable, 1);
    assert_eq!(report.specifications[0].status, Status::Passed);
    assert_eq!(report.specifications[1].applicable, 1);
    assert_eq!(report.specifications[1].status, Status::Passed);
    assert_eq!(report.specifications[2].applicable, 0);

    // Case 3: PredefinedType が None（IFC2X3 や IFC4 の `$`）で ObjectType があるときは
    // ObjectType と literal "USERDEFINED" の両方に一致する
    model.components.r#type.remove(wall);
    model.components.class.insert(
        wall,
        Class {
            name: "IfcWall".to_owned(),
            predefined: None,
            user_defined: Some("Partition".to_owned()),
            original: "IfcWall".to_owned(),
        },
    );
    let xml = ids(&[
        spec(
            "ObjectType一致",
            "<entity><name><simpleValue>IFCWALL</simpleValue></name><predefinedType><simpleValue>Partition</simpleValue></predefinedType></entity>",
            "<attribute><name><simpleValue>Name</simpleValue></name></attribute>",
        ),
        spec(
            "ObjectTypeでUSERDEFINED一致",
            "<entity><name><simpleValue>IFCWALL</simpleValue></name><predefinedType><simpleValue>USERDEFINED</simpleValue></predefinedType></entity>",
            "<attribute><name><simpleValue>Name</simpleValue></name></attribute>",
        ),
    ]
    .concat());
    let parsed = with(|cx| Ids::read(xml.as_bytes(), cx)).0.unwrap();
    let report = with(|cx| check(&model, &parsed, &model, cx)).0.unwrap();
    assert_eq!(report.specifications[0].applicable, 1);
    assert_eq!(report.specifications[0].status, Status::Passed);
    assert_eq!(report.specifications[1].applicable, 1);
    assert_eq!(report.specifications[1].status, Status::Passed);
}

/// 対象のプロパティセットが存在しても求めるプロパティが無いとき、optional は合格・required は不合格になる（#956）。
#[test]
fn optional_property_absent_in_existing_pset_passes() {
    let model = building().unwrap();
    let wall = entity("IFCWALL");
    let xml = ids(&[
        spec(
            "任意プロパティ不在",
            &wall,
            "<property cardinality=\"optional\" dataType=\"IFCLABEL\">\
             <propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet>\
             <baseName><simpleValue>AcousticRating</simpleValue></baseName>\
             <value><simpleValue>Rw50</simpleValue></value></property>",
        ),
        spec(
            "必須プロパティ不在",
            &wall,
            "<property cardinality=\"required\" dataType=\"IFCLABEL\">\
             <propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet>\
             <baseName><simpleValue>AcousticRating</simpleValue></baseName>\
             <value><simpleValue>Rw50</simpleValue></value></property>",
        ),
    ]
    .concat());
    let parsed = with(|cx| Ids::read(xml.as_bytes(), cx)).0.unwrap();
    let report = with(|cx| check(&model, &parsed, &model, cx)).0.unwrap();
    assert_eq!(
        statuses(&report),
        [
            ("任意プロパティ不在", Status::Passed),
            ("必須プロパティ不在", Status::Failed),
        ]
    );
}
