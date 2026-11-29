//! IDS の仕様を、建物モデルの要素ごとに照合する（決定 0217）。
//!
//! facet の結果は、満たす・満たさない・確かめられないの 3 つにする。建物モデルが持たない値（呼び手が
//! [`Lookup::missing`] で示す）に掛かる facet と、決められない値の比べ方は、確かめられないとする。

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use zumen_base::{Diagnostic, Kind, Ref, Severity, codes};
use zumen_building::{
    Building, ElementRef, Literal, Measured, Opening, ParentKind, Property, QuantityKind, Unit,
};
use zumen_sdk::{Cx, Error, Stop};

use crate::{Cardinality, Constraint, Facet, Ids, Relation, Restriction, Specification, Value};

/// 建物モデルの作り手が持たない値
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missing {
    /// 分類（`classification` のコンポーネントを作っていない）
    Classification,
    /// 材料の分類（`Category`）と、層・断面・構成要素の組の名前
    MaterialNames,
    /// 単一の値でないプロパティ（列挙・範囲・並び・表・複合）
    PropertyKinds,
}

/// コンポーネントにない属性の値
#[derive(Clone, Debug, PartialEq)]
pub enum AttributeValue {
    /// `$` か `*`
    Null,
    /// 値
    Literal(Literal),
    /// 単位を持つ量。単位が解けなければ `unit` は `None`
    Measured(Measured),
    /// ほかのインスタンスへの参照
    Reference,
}

/// 照合の入力の、建物モデルのほかの値。建物モデルだけで照合するなら、[`Building`] を渡す
pub trait Lookup {
    /// 建物モデルが持たない値か
    fn missing(&self, _what: Missing) -> bool {
        false
    }

    /// 要素のすべての明示の属性の名前と値。属性の並びを知らなければ `None`。そのときは、コンポーネントにある属性
    /// （`GlobalId`・`Name`・`Description`・`Tag`・`LongName`・`PredefinedType`）だけを確かめる。
    ///
    /// 照合は、要素と属性の facet ごとに呼ぶ。引く手間は `cx` の予算の work で数え、超えたら止める（#672）
    fn attributes(
        &self,
        _building: &Building,
        _element: ElementRef,
        _cx: &mut Cx,
    ) -> Result<Option<Vec<(String, AttributeValue)>>, Stop> {
        Ok(None)
    }
}

/// 建物モデルだけで照合する
impl Lookup for Building {}

/// 仕様ごとの結果
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// 指摘なし
    Passed,
    /// 指摘がある
    Failed,
    /// 確かめられなかった項目があり、ほかに指摘がない
    Unknown,
}

/// 仕様ごとの数
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecificationSummary {
    /// 仕様の名前
    pub name: String,
    /// 識別子
    pub identifier: Option<String>,
    /// 結果
    pub status: Status,
    /// 適用の条件に合った要素の数
    pub applicable: u64,
    /// 要件を満たさない要素の数
    pub failed: u64,
    /// 適用か要件を確かめられなかった要素の数
    pub unsupported: u64,
}

/// 指摘。診断は、要素の ID を場所に持つ
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// 仕様の名前
    pub specification: String,
    /// 重さ。必須の要件と禁じる要件は error、任意の要件は warning、確かめられないものは info
    pub level: Severity,
    /// 診断
    pub diagnostic: Diagnostic,
}

/// 照合の結果
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    /// 仕様ごとの数。書いた順
    pub specifications: Vec<SpecificationSummary>,
    /// 指摘。仕様の順に、要素の順
    pub findings: Vec<Finding>,
}

/// 3 つの値
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tri {
    Yes,
    No,
    Unknown,
}

impl Tri {
    fn of(value: bool) -> Self {
        if value { Self::Yes } else { Self::No }
    }

    fn not(self) -> Self {
        match self {
            Self::Yes => Self::No,
            Self::No => Self::Yes,
            Self::Unknown => Self::Unknown,
        }
    }

    fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::No, _) | (_, Self::No) => Self::No,
            (Self::Unknown, _) | (_, Self::Unknown) => Self::Unknown,
            _ => Self::Yes,
        }
    }

    fn or(self, other: Self) -> Self {
        match (self, other) {
            (Self::Yes, _) | (_, Self::Yes) => Self::Yes,
            (Self::Unknown, _) | (_, Self::Unknown) => Self::Unknown,
            _ => Self::No,
        }
    }

    fn from(value: Option<bool>) -> Self {
        value.map_or(Self::Unknown, Self::of)
    }
}

/// facet が指す値のありさま
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    /// 値がない
    Absent,
    /// 値があり、合うか
    Present(Tri),
    /// 値があるかを決められない
    Unknown,
}

impl State {
    fn result(self, cardinality: Cardinality) -> Tri {
        match (self, cardinality) {
            (Self::Unknown, _) => Tri::Unknown,
            (Self::Absent, Cardinality::Required) => Tri::No,
            (Self::Absent, _) => Tri::Yes,
            (Self::Present(tri), Cardinality::Prohibited) => tri.not(),
            (Self::Present(tri), _) => tri,
        }
    }
}

/// 建物モデルを IDS で照合する。`source` は、建物モデルが持たない値と、コンポーネントにない属性を引く
pub fn check(
    building: &Building,
    ids: &Ids,
    source: &dyn Lookup,
    cx: &mut Cx,
) -> Result<Report, Error> {
    let schema = building.document.header.schemas.first().cloned();
    let checker = Checker {
        building,
        source,
        schema: schema.as_deref().unwrap_or("").to_ascii_uppercase(),
    };
    let mut report = Report::default();
    for spec in &ids.specifications {
        checker.specification(spec, &mut report, cx)?;
    }
    Ok(report)
}

/// 照合の手間を、作業の予算に数える。超えたら止まる
fn spend(cx: &mut Cx, amount: u64) -> Result<(), Error> {
    cx.check(Kind::Work, amount).map_err(|stop| {
        cx.report(stop.to_diagnostic());
        Error::Stopped(stop)
    })
}

/// 文字列を読む手間。16 バイトで 1 と数える
fn read_work(bytes: usize) -> u64 {
    1 + bytes as u64 / 16
}

struct Checker<'a> {
    building: &'a Building,
    source: &'a dyn Lookup,
    schema: String,
}

/// 要件の 1 つの、要素での結果
struct Outcome {
    facet: &'static str,
    result: Tri,
    cardinality: Cardinality,
}

impl Checker<'_> {
    fn specification(
        &self,
        spec: &Specification,
        report: &mut Report,
        cx: &mut Cx,
    ) -> Result<(), Error> {
        if !self.schema.is_empty()
            && !spec.versions.iter().any(|v| {
                v.eq_ignore_ascii_case(&self.schema)
                    || self.schema.starts_with(&v.to_ascii_uppercase())
            })
        {
            cx.report(
                Diagnostic::new(codes::IDS_VERSION_MIXED)
                    .with("specification", spec.name.as_str())
                    .with("schema", self.schema.as_str()),
            );
        }
        let prohibited = spec.occurs.max == Some(0);
        let required = spec.occurs.min > 0;
        let mut summary = SpecificationSummary {
            name: spec.name.clone(),
            identifier: spec.identifier.clone(),
            status: Status::Passed,
            applicable: 0,
            failed: 0,
            unsupported: 0,
        };
        let mut applicable_unknown = false;
        for (index, _) in self.building.elements().iter().enumerate() {
            let element = ElementRef(index as u32);
            spend(cx, 1)?;
            if self.building.components.class.get(element).is_none() {
                continue;
            }
            let mut applies = Tri::Yes;
            for facet in &spec.applicability {
                applies = applies.and(
                    self.facet(facet, element, cx)?
                        .0
                        .result(Cardinality::Required),
                );
                if applies == Tri::No {
                    break;
                }
            }
            match applies {
                Tri::No => continue,
                Tri::Unknown => {
                    applicable_unknown = true;
                    summary.unsupported += 1;
                    self.find(
                        report,
                        spec,
                        Severity::Info,
                        Diagnostic::new(codes::IDS_APPLICABILITY_UNSUPPORTED)
                            .with("specification", spec.name.as_str()),
                        element,
                        cx,
                    )?;
                    continue;
                }
                Tri::Yes => {}
            }
            summary.applicable += 1;
            if prohibited {
                summary.failed += 1;
                self.find(
                    report,
                    spec,
                    Severity::Error,
                    Diagnostic::new(codes::IDS_APPLICABILITY_EXISTS)
                        .with("specification", spec.name.as_str()),
                    element,
                    cx,
                )?;
                continue;
            }
            let mut failed = false;
            let mut unknown = false;
            for facet in &spec.requirements {
                let (state, name) = self.facet(facet, element, cx)?;
                let outcome = Outcome {
                    facet: name,
                    result: state.result(facet.cardinality()),
                    cardinality: facet.cardinality(),
                };
                match outcome.result {
                    Tri::Yes => {}
                    Tri::No => {
                        failed = true;
                        let level = match outcome.cardinality {
                            Cardinality::Optional => Severity::Warning,
                            _ => Severity::Error,
                        };
                        self.find(
                            report,
                            spec,
                            level,
                            Diagnostic::new(codes::IDS_REQUIREMENT_INVALID)
                                .with("specification", spec.name.as_str())
                                .with("facet", outcome.facet)
                                .with("cardinality", outcome.cardinality.name()),
                            element,
                            cx,
                        )?;
                    }
                    Tri::Unknown => {
                        unknown = true;
                        self.find(
                            report,
                            spec,
                            Severity::Info,
                            Diagnostic::new(codes::IDS_REQUIREMENT_UNSUPPORTED)
                                .with("specification", spec.name.as_str())
                                .with("facet", outcome.facet),
                            element,
                            cx,
                        )?;
                    }
                }
            }
            if failed {
                summary.failed += 1;
            } else if unknown {
                summary.unsupported += 1;
            }
        }
        if required && summary.applicable == 0 && !applicable_unknown {
            summary.failed += 1;
            report.findings.push(Finding {
                specification: spec.name.clone(),
                level: Severity::Error,
                diagnostic: Diagnostic::new(codes::IDS_APPLICABILITY_MISSING)
                    .with("specification", spec.name.as_str())
                    .at(Ref::at_bytes(spec.span.start as u64, spec.span.end as u64)),
            });
        }
        summary.status = if summary.failed > 0 {
            Status::Failed
        } else if summary.unsupported > 0 {
            Status::Unknown
        } else {
            Status::Passed
        };
        report.specifications.push(summary);
        Ok(())
    }

    /// 指摘を足す。指摘ごとに仕様の名前を写す手間を数える（#732）
    fn find(
        &self,
        report: &mut Report,
        spec: &Specification,
        level: Severity,
        diagnostic: Diagnostic,
        element: ElementRef,
        cx: &mut Cx,
    ) -> Result<(), Error> {
        spend(cx, 2 * read_work(spec.name.len()))?;
        let place = match self.building.id(element) {
            Some(id) => Ref::default().with_id(id.to_string()),
            None => Ref::default(),
        };
        report.findings.push(Finding {
            specification: spec.name.clone(),
            level,
            diagnostic: diagnostic.at(place),
        });
        Ok(())
    }

    /// facet の値のありさまと、facet の名前
    fn facet(
        &self,
        facet: &Facet,
        element: ElementRef,
        cx: &mut Cx,
    ) -> Result<(State, &'static str), Error> {
        spend(cx, 1)?;
        Ok(match facet {
            Facet::Entity { name, predefined } => (
                State::Present(self.entity(name, predefined.as_ref(), element, cx)?),
                "entity",
            ),
            Facet::Attribute { name, value, .. } => (
                self.attribute(name, value.as_ref(), element, cx)?,
                "attribute",
            ),
            Facet::Classification { value, system, .. } => (
                self.classification(value.as_ref(), system.as_ref(), element, cx)?,
                "classification",
            ),
            Facet::Property {
                set,
                name,
                data_type,
                value,
                ..
            } => (
                self.property(set, name, data_type.as_deref(), value.as_ref(), element, cx)?,
                "property",
            ),
            Facet::Material { value, .. } => {
                (self.material(value.as_ref(), element, cx)?, "material")
            }
            Facet::PartOf {
                entity, relation, ..
            } => (self.part_of(entity, *relation, element, cx)?, "partOf"),
            Facet::Unsupported { .. } => (State::Unknown, "unsupported"),
        })
    }

    // entity

    fn entity(
        &self,
        name: &Value,
        predefined: Option<&Value>,
        element: ElementRef,
        cx: &mut Cx,
    ) -> Result<Tri, Error> {
        let Some(class) = self.building.components.class.get(element) else {
            return Ok(Tri::No);
        };
        spend(cx, read_work(class.original.len()))?;
        let class_name = class.original.to_ascii_uppercase();
        let named = text_matches(name, &class_name, cx)?;
        // IFC2X3 の総称のクラスは、型と組んで IFC4 のクラスに当たる。その対応の表は持たない
        let named = if named == Tri::No
            && self.schema.starts_with("IFC2X3")
            && is_generic_2x3(&class.original)
        {
            Tri::Unknown
        } else {
            named
        };
        let Some(predefined) = predefined else {
            return Ok(named);
        };
        let (effective, literal) = self.predefined(element);
        let typed = match (effective, literal) {
            (None, None) => Tri::No,
            (effective, literal) => {
                let by_effective = match effective {
                    Some(effective) => text_matches(predefined, effective, cx)?,
                    None => Tri::No,
                };
                let by_literal = match literal {
                    Some("USERDEFINED") => text_matches(predefined, "USERDEFINED", cx)?,
                    _ => Tri::No,
                };
                by_effective.or(by_literal)
            }
        };
        Ok(named.and(typed))
    }

    /// 型が決める種類を先に、型が未定義（`None` または `NOTDEFINED`）なら要素の種類を使う。
    /// `(実効の種類, 元の列挙値)` を返す（`USERDEFINED` または `PredefinedType` なしの `ObjectType` なら
    /// 元の列挙値も `"USERDEFINED"` として扱う）。
    fn predefined(&self, element: ElementRef) -> (Option<&str>, Option<&str>) {
        let pair = |target: ElementRef| -> Option<(Option<&str>, Option<&str>)> {
            let class = self.building.components.class.get(target)?;
            match class.predefined.as_deref() {
                Some("USERDEFINED") => Some((class.user_defined.as_deref(), Some("USERDEFINED"))),
                Some(other) => Some((Some(other), Some(other))),
                None => class
                    .user_defined
                    .as_deref()
                    .map(|ud| (Some(ud), Some("USERDEFINED"))),
            }
        };
        let from_type = self
            .building
            .components
            .r#type
            .get(element)
            .and_then(|t| pair(t.target));
        let from_element = pair(element);
        match (from_type, from_element) {
            (Some((_, Some("NOTDEFINED"))), Some(elem)) => elem,
            (Some(ty), _) => ty,
            (None, Some(elem)) => elem,
            (None, None) => (None, None),
        }
    }

    // attribute

    fn attribute(
        &self,
        name: &Value,
        value: Option<&Value>,
        element: ElementRef,
        cx: &mut Cx,
    ) -> Result<State, Error> {
        let stopped = |cx: &mut Cx, stop: Stop| {
            cx.report(stop.to_diagnostic());
            Error::Stopped(stop)
        };
        let found = self
            .source
            .attributes(self.building, element, cx)
            .map_err(|stop| stopped(cx, stop))?;
        let list = match found {
            Some(list) => {
                // 返った属性ごとに、名前と値を比べる手間を 1 つ数える（#672）
                cx.check(Kind::Work, list.len() as u64)
                    .map_err(|stop| stopped(cx, stop))?;
                list
            }
            None => {
                let Value::Simple(simple) = name else {
                    return Ok(State::Unknown);
                };
                match self.known_attribute(simple, element, cx)? {
                    Some(found) => {
                        spend(cx, read_work(simple.len()))?;
                        vec![(simple.clone(), found)]
                    }
                    None => return Ok(State::Unknown),
                }
            }
        };
        // 名前の合う属性のすべてが、値を持って決まりに合う
        let mut state = State::Absent;
        let mut absent = false;
        for (attribute, found) in &list {
            let named = text_matches(name, attribute, cx)?;
            if named == Tri::No {
                continue;
            }
            let this = match found {
                AttributeValue::Null => State::Absent,
                // 参照と並びの値は、値の決まりに合わない
                AttributeValue::Reference => State::Present(Tri::of(value.is_none())),
                AttributeValue::Literal(Literal::List(_)) if value.is_some() => {
                    State::Present(Tri::No)
                }
                AttributeValue::Literal(literal) => literal_state(value, literal, Some(1.0), cx)?,
                AttributeValue::Measured(measured) => {
                    let scale = measured.unit.as_ref().and_then(si_factor);
                    literal_state(value, &Literal::Real(measured.value), scale, cx)?
                }
            };
            if named == Tri::Unknown {
                state = combine(state, State::Unknown);
            } else if this == State::Absent {
                absent = true;
            } else {
                state = combine(state, this);
            }
        }
        Ok(match state {
            State::Present(_) if absent => State::Present(Tri::No),
            state => state,
        })
    }

    /// コンポーネントにある属性。コンポーネントにない名前なら `None`。写す文字を読む手間を、写す前に数える（#732）
    fn known_attribute(
        &self,
        name: &str,
        element: ElementRef,
        cx: &mut Cx,
    ) -> Result<Option<AttributeValue>, Error> {
        let components = &self.building.components;
        let identity = components.identity.get(element);
        let (text, enumeration) = match name {
            "GlobalId" => (
                self.building
                    .element(element)
                    .and_then(|e| e.source().global_id.as_ref()),
                false,
            ),
            "Name" => (identity.and_then(|i| i.name.as_ref()), false),
            "Description" => (identity.and_then(|i| i.description.as_ref()), false),
            "Tag" => (identity.and_then(|i| i.tag.as_ref()), false),
            "LongName" => (identity.and_then(|i| i.long_name.as_ref()), false),
            "PredefinedType" => (
                components
                    .class
                    .get(element)
                    .and_then(|c| c.predefined.as_ref()),
                true,
            ),
            _ => return Ok(None),
        };
        spend(cx, read_work(text.map_or(0, String::len)))?;
        Ok(Some(match text {
            Some(text) if enumeration => {
                AttributeValue::Literal(Literal::Enumeration(text.clone()))
            }
            Some(text) => AttributeValue::Literal(Literal::Text(text.clone())),
            None => AttributeValue::Null,
        }))
    }

    // classification

    fn classification(
        &self,
        value: Option<&Value>,
        system: Option<&Value>,
        element: ElementRef,
        cx: &mut Cx,
    ) -> Result<State, Error> {
        if self.source.missing(Missing::Classification) {
            return Ok(State::Unknown);
        }
        let components = &self.building.components;
        let own = components.classification.get(element);
        let inherited = components
            .r#type
            .get(element)
            .and_then(|t| components.classification.get(t.target));
        // 参照ごとに、体系の名前を読む手間を数える（#732）
        let count = [own, inherited]
            .into_iter()
            .flatten()
            .flat_map(|c| &c.references)
            .map(|r| read_work(r.system.as_deref().map_or(0, str::len)))
            .fold(0, u64::saturating_add);
        spend(cx, count)?;
        // 要素の参照が、同じ体系の型の参照に代わる
        let mut references: Vec<_> = own
            .map(|c| c.references.iter().collect())
            .unwrap_or_default();
        let own_systems: BTreeSet<Option<&str>> =
            references.iter().map(|r| r.system.as_deref()).collect();
        if let Some(inherited) = inherited {
            for reference in &inherited.references {
                if !own_systems.contains(&reference.system.as_deref()) {
                    references.push(reference);
                }
            }
        }
        if references.is_empty() {
            return Ok(State::Absent);
        }
        let mut any = Tri::No;
        for reference in references {
            let by_system = match (system, reference.system.as_deref()) {
                (None, _) => Tri::Yes,
                (Some(_), None) => Tri::No,
                (Some(system), Some(name)) => text_matches(system, name, cx)?,
            };
            // 上位の参照のコードは持たないので、合わなければ決められない
            let by_value = match (value, reference.code.as_deref()) {
                (None, _) => Tri::Yes,
                (Some(_), None) => Tri::Unknown,
                (Some(value), Some(code)) => match text_matches(value, code, cx)? {
                    Tri::No => Tri::Unknown,
                    other => other,
                },
            };
            any = any.or(by_system.and(by_value));
        }
        Ok(State::Present(any))
    }

    // property

    fn property(
        &self,
        set: &Value,
        name: &Value,
        data_type: Option<&str>,
        value: Option<&Value>,
        element: ElementRef,
        cx: &mut Cx,
    ) -> Result<State, Error> {
        let components = &self.building.components;
        let type_of = components.r#type.get(element).map(|t| t.target);
        let owners = [(Some(element), false), (type_of, true)];
        // セットと項目ごとに、名前を読む手間（表で引くときに比べる手間）を数える（#732）
        let mut count = 0u64;
        for owner in owners.iter().filter_map(|(owner, _)| *owner) {
            if let Some(properties) = components.properties.get(owner) {
                for pset in &properties.sets {
                    count = pset
                        .properties
                        .iter()
                        .map(|p| read_work(p.name.len()))
                        .fold(
                            count.saturating_add(read_work(pset.name.len())),
                            u64::saturating_add,
                        );
                }
            }
            if let Some(quantities) = components.quantities.get(owner) {
                for qset in &quantities.sets {
                    count = qset
                        .quantities
                        .iter()
                        .map(|q| read_work(q.name.len()))
                        .fold(
                            count.saturating_add(read_work(qset.name.len())),
                            u64::saturating_add,
                        );
                }
            }
        }
        spend(cx, count)?;
        // セットの名前ごとに、プロパティの名前で要素の値が型の値に代わる
        let mut sets = Sets::default();
        for (owner, from_type) in owners {
            let Some(owner) = owner else { continue };
            if let Some(properties) = components.properties.get(owner) {
                for pset in &properties.sets {
                    let Some(group) = sets.group(&pset.name) else {
                        continue;
                    };
                    for property in &pset.properties {
                        group.add(Item::Property(property), from_type);
                    }
                }
            }
            if let Some(quantities) = components.quantities.get(owner) {
                for qset in &quantities.sets {
                    let Some(group) = sets.group(&qset.name) else {
                        continue;
                    };
                    for quantity in &qset.quantities {
                        group.add(
                            Item::Quantity(&quantity.name, quantity.kind, &quantity.value),
                            from_type,
                        );
                    }
                }
            }
        }
        let dropped = self.source.missing(Missing::PropertyKinds);
        let mut state = State::Absent;
        let mut set_matched = false;
        let mut any_found = false;
        let mut missing_in_matched_set = false;
        for group in &sets.groups {
            let set_named = text_matches(set, group.name, cx)?;
            if set_named == Tri::No {
                continue;
            }
            set_matched = true;
            let mut found = false;
            for item in &group.items {
                let named = text_matches(name, item.name(), cx)?;
                if named == Tri::No {
                    continue;
                }
                found = true;
                any_found = true;
                let this = item.state(data_type, value, cx)?;
                state = combine(
                    state,
                    if named == Tri::Unknown || set_named == Tri::Unknown {
                        State::Unknown
                    } else {
                        this
                    },
                );
            }
            if !found {
                // セットはあるが、プロパティがない
                if dropped {
                    state = combine(state, State::Unknown);
                } else {
                    missing_in_matched_set = true;
                }
            }
        }
        if !set_matched && dropped {
            // 単一の値でないプロパティだけのセットは、建物モデルにない
            return Ok(State::Unknown);
        }
        if any_found && missing_in_matched_set {
            // 複数の一致セットのうち一部にプロパティがない
            state = combine(state, State::Present(Tri::No));
        }
        Ok(state)
    }

    // material

    fn material(
        &self,
        value: Option<&Value>,
        element: ElementRef,
        cx: &mut Cx,
    ) -> Result<State, Error> {
        let components = &self.building.components;
        let material = components.material.get(element).or_else(|| {
            components
                .r#type
                .get(element)
                .and_then(|t| components.material.get(t.target))
        });
        let Some(material) = material else {
            return Ok(State::Absent);
        };
        let Some(value) = value else {
            return Ok(State::Present(Tri::Yes));
        };
        // 部分ごとに 1 つ数える（#732）
        spend(cx, material.parts.len() as u64)?;
        let mut any = Tri::No;
        for part in &material.parts {
            if let Some(name) = &part.name {
                any = any.or(text_matches(value, name, cx)?);
            }
            let named = part
                .material
                .and_then(|m| components.identity.get(m))
                .and_then(|i| i.name.as_deref());
            if let Some(name) = named {
                any = any.or(text_matches(value, name, cx)?);
            }
        }
        if any == Tri::No && self.source.missing(Missing::MaterialNames) {
            any = Tri::Unknown;
        }
        Ok(State::Present(any))
    }

    // partOf

    fn part_of(
        &self,
        entity: &Facet,
        relation: Option<Relation>,
        element: ElementRef,
        cx: &mut Cx,
    ) -> Result<State, Error> {
        let Facet::Entity { name, predefined } = entity else {
            return Ok(State::Unknown);
        };
        let components = &self.building.components;
        let mut seen = BTreeSet::from([element]);
        let mut queue = VecDeque::from([element]);
        let mut any = Tri::No;
        while let Some(part) = queue.pop_front() {
            spend(cx, 1)?;
            let mut wholes = Vec::new();
            if let Some(membership) = components.parent.get(part).and_then(|p| p.of.as_ref()) {
                let kind = match membership.kind {
                    ParentKind::Aggregates => Some(Relation::Aggregates),
                    ParentKind::Nests => Some(Relation::Nests),
                    ParentKind::Contained => Some(Relation::ContainedInSpatialStructure),
                    _ => None,
                };
                if let Some(kind) = kind
                    && relation.is_none_or(|r| r == kind)
                {
                    wholes.push(membership.target);
                }
            }
            if relation.is_none_or(|r| r == Relation::AssignsToGroup)
                && let Some(group) = components.group.get(part)
            {
                wholes.extend(group.groups.iter().copied());
            }
            if relation.is_none_or(|r| r == Relation::VoidsFills)
                && let Some(Opening::Voids(host) | Opening::Fills(host)) =
                    components.opening.get(part)
            {
                wholes.push(*host);
            }
            // 全体ごとに 1 つ数える（#732）
            spend(cx, wholes.len() as u64)?;
            for whole in wholes {
                if seen.insert(whole) {
                    any = any.or(self.entity(name, predefined.as_ref(), whole, cx)?);
                    queue.push_back(whole);
                }
            }
        }
        Ok(State::Present(any))
    }
}

/// プロパティか数量
enum Item<'a> {
    Property(&'a Property),
    Quantity(&'a str, QuantityKind, &'a Measured),
}

impl<'a> Item<'a> {
    fn name(&self) -> &'a str {
        match self {
            Self::Property(property) => &property.name,
            Self::Quantity(name, ..) => name,
        }
    }

    fn state(
        &self,
        data_type: Option<&str>,
        value: Option<&Value>,
        cx: &mut Cx,
    ) -> Result<State, Error> {
        match self {
            Self::Property(property) => {
                let Some(typed) = &property.value else {
                    return Ok(State::Absent);
                };
                let type_name = typed.type_name.as_deref().map(str::to_ascii_uppercase);
                if let Some(data_type) = data_type
                    && type_name.as_deref() != Some(data_type)
                {
                    return Ok(State::Present(Tri::No));
                }
                let scale = match (&typed.value, type_name.as_deref()) {
                    (Literal::Real(_) | Literal::Integer(_), Some(name)) if needs_unit(name) => {
                        property.unit.as_ref().and_then(si_factor)
                    }
                    _ => Some(1.0),
                };
                literal_state(value, &typed.value, scale, cx)
            }
            Self::Quantity(_, kind, measured) => {
                if let Some(data_type) = data_type
                    && quantity_type(*kind) != data_type
                {
                    return Ok(State::Present(Tri::No));
                }
                let scale = match kind {
                    QuantityKind::Count => Some(1.0),
                    _ => measured.unit.as_ref().and_then(si_factor),
                };
                literal_state(value, &Literal::Real(measured.value), scale, cx)
            }
        }
    }
}

/// セットの名前ごとの項目。名前で引く表を持ち、項目の数の二乗の手間にしない（#732）
#[derive(Default)]
struct Sets<'a> {
    /// 初めて現れた順
    groups: Vec<Group<'a>>,
    index: BTreeMap<&'a str, usize>,
}

/// 1 つのセットの名前の項目
struct Group<'a> {
    name: &'a str,
    items: Vec<Item<'a>>,
    /// 足した項目の名前
    names: BTreeSet<&'a str>,
}

impl<'a> Sets<'a> {
    /// セットの名前の項目の列。なければ足す
    fn group(&mut self, name: &'a str) -> Option<&mut Group<'a>> {
        let at = *self.index.entry(name).or_insert_with(|| {
            self.groups.push(Group {
                name,
                items: Vec::new(),
                names: BTreeSet::new(),
            });
            self.groups.len() - 1
        });
        self.groups.get_mut(at)
    }
}

impl<'a> Group<'a> {
    /// 項目を足す。型の項目は、同じ名前の項目がすでにあれば足さない
    fn add(&mut self, item: Item<'a>, from_type: bool) {
        let fresh = self.names.insert(item.name());
        if fresh || !from_type {
            self.items.push(item);
        }
    }
}

fn quantity_type(kind: QuantityKind) -> &'static str {
    match kind {
        QuantityKind::Length => "IFCLENGTHMEASURE",
        QuantityKind::Area => "IFCAREAMEASURE",
        QuantityKind::Volume => "IFCVOLUMEMEASURE",
        QuantityKind::Count => "IFCCOUNTMEASURE",
        QuantityKind::Weight => "IFCMASSMEASURE",
        QuantityKind::Time => "IFCTIMEMEASURE",
        _ => "",
    }
}

/// 単位を持つ量の型か。比や数は単位を持たない
fn needs_unit(type_name: &str) -> bool {
    type_name.ends_with("MEASURE")
        && !matches!(
            type_name,
            "IFCRATIOMEASURE"
                | "IFCPOSITIVERATIOMEASURE"
                | "IFCNORMALISEDRATIOMEASURE"
                | "IFCCOUNTMEASURE"
                | "IFCNUMERICMEASURE"
                | "IFCCONTEXTDEPENDENTMEASURE"
                | "IFCDESCRIPTIVEMEASURE"
        )
}

/// 文書の単位の値を SI の単位の値にする倍率。温度のように倍率で移せない単位は `None`
fn si_factor(unit: &Unit) -> Option<f64> {
    if let Some(scale) = unit.scale {
        return Some(scale);
    }
    let name = unit.name.as_str();
    if matches!(name, "DEGREE_CELSIUS") {
        return None;
    }
    let power = if name.starts_with("SQUARE_") {
        2
    } else if name.starts_with("CUBIC_") {
        3
    } else {
        1
    };
    let prefix = match unit.prefix.as_deref() {
        None => 1.0,
        Some("EXA") => 1e18,
        Some("PETA") => 1e15,
        Some("TERA") => 1e12,
        Some("GIGA") => 1e9,
        Some("MEGA") => 1e6,
        Some("KILO") => 1e3,
        Some("HECTO") => 1e2,
        Some("DECA") => 1e1,
        Some("DECI") => 1e-1,
        Some("CENTI") => 1e-2,
        Some("MILLI") => 1e-3,
        Some("MICRO") => 1e-6,
        Some("NANO") => 1e-9,
        Some("PICO") => 1e-12,
        Some("FEMTO") => 1e-15,
        Some("ATTO") => 1e-18,
        Some(_) => return None,
    };
    let mut factor = 1.0;
    for _ in 0..power {
        factor *= prefix;
    }
    // 質量の SI の単位はキログラム
    if name == "GRAM" {
        factor *= 1e-3;
    }
    Some(factor)
}

/// IFC2X3 で、型と組んで IFC4 のクラスに当たる総称のクラス
fn is_generic_2x3(class: &str) -> bool {
    [
        "IfcFlow",
        "IfcDistribution",
        "IfcEnergyConversionDevice",
        "IfcFurnishingElement",
    ]
    .iter()
    .any(|prefix| class.starts_with(prefix))
}

/// 2 つのありさまを、すべて満たす向きにまとめる
fn combine(a: State, b: State) -> State {
    match (a, b) {
        (State::Present(Tri::No), _) | (_, State::Present(Tri::No)) => State::Present(Tri::No),
        (State::Unknown, _) | (_, State::Unknown) => State::Unknown,
        (State::Absent, other) | (other, State::Absent) => other,
        (State::Present(x), State::Present(y)) => State::Present(x.and(y)),
    }
}

/// 値の決まりと、建物モデルの値。`scale` は SI の単位への倍率で、決められなければ `None`
fn literal_state(
    value: Option<&Value>,
    literal: &Literal,
    scale: Option<f64>,
    cx: &mut Cx,
) -> Result<State, Error> {
    match literal {
        Literal::Logical(None) => return Ok(State::Absent),
        Literal::Text(text) if text.is_empty() => return Ok(State::Present(Tri::No)),
        Literal::List(items) if items.is_empty() => return Ok(State::Present(Tri::No)),
        _ => {}
    }
    let Some(value) = value else {
        return Ok(State::Present(Tri::Yes));
    };
    Ok(State::Present(match literal {
        Literal::List(items) => {
            // 並びの項目ごとに 1 つ数える（#732）
            spend(cx, items.len() as u64)?;
            let bounds = matches!(value, Value::Restriction(r) if r.constraints.iter().any(Constraint::is_bound));
            let mut result = if bounds { Tri::Yes } else { Tri::No };
            for item in items {
                let this = match literal_state(Some(value), item, scale, cx)? {
                    State::Present(tri) => tri,
                    State::Absent => Tri::No,
                    State::Unknown => Tri::Unknown,
                };
                result = if bounds {
                    result.and(this)
                } else {
                    result.or(this)
                };
            }
            result
        }
        Literal::Text(text) | Literal::Enumeration(text) => text_matches(value, text, cx)?,
        Literal::Boolean(b) | Literal::Logical(Some(b)) => boolean_matches(value, *b, cx)?,
        Literal::Integer(i) => match scale {
            Some(1.0) => integer_matches(value, *i, cx)?,
            Some(scale) => number_matches(value, *i as f64 * scale, cx)?,
            None => Tri::Unknown,
        },
        Literal::Real(x) => match scale {
            Some(scale) => number_matches(value, x * scale, cx)?,
            None => Tri::Unknown,
        },
        Literal::Element(_) | Literal::Logical(None) => Tri::No,
        _ => Tri::Unknown,
    }))
}

/// 値の決まりを、`chars` 文字の文字列に当てる手間。値の文字を読む手間（[`read_work`]）と、制約ごとの 1 と、
/// 式の照合の手間（[`pattern::Pattern::work`](crate::pattern::Pattern::work)）の和（#732）。数の値のように
/// 式を当てないなら、`chars` を `None` にする
fn value_work(value: &Value, chars: Option<u64>) -> u64 {
    match value {
        Value::Simple(simple) => read_work(simple.len()),
        Value::Restriction(r) => r
            .constraints
            .iter()
            .map(|constraint| match constraint {
                Constraint::Enumeration(e) => read_work(e.len()),
                Constraint::Pattern(p) => chars.map_or(1, |chars| p.work(chars)),
                _ => 1,
            })
            .fold(1, u64::saturating_add),
    }
}

impl Constraint {
    fn is_bound(&self) -> bool {
        matches!(
            self,
            Self::MinInclusive(_)
                | Self::MaxInclusive(_)
                | Self::MinExclusive(_)
                | Self::MaxExclusive(_)
        )
    }
}

impl Cardinality {
    fn name(self) -> &'static str {
        match self {
            Self::Required => "required",
            Self::Optional => "optional",
            Self::Prohibited => "prohibited",
        }
    }
}

impl Facet {
    fn cardinality(&self) -> Cardinality {
        match self {
            Self::Entity { .. } => Cardinality::Required,
            Self::Attribute { cardinality, .. }
            | Self::Classification { cardinality, .. }
            | Self::Property { cardinality, .. }
            | Self::Material { cardinality, .. }
            | Self::PartOf { cardinality, .. }
            | Self::Unsupported { cardinality, .. } => *cardinality,
        }
    }
}

/// 制約を、種類ごとにまとめて確かめる。列挙どうし・式どうしはどれか、種類の間はすべて
fn restriction(restriction: &Restriction, check: impl Fn(&Constraint) -> Tri) -> Tri {
    let mut enumeration: Option<Tri> = None;
    let mut pattern: Option<Tri> = None;
    let mut rest = Tri::Yes;
    for constraint in &restriction.constraints {
        let this = check(constraint);
        match constraint {
            Constraint::Enumeration(_) => {
                enumeration = Some(enumeration.map_or(this, |e| e.or(this)))
            }
            Constraint::Pattern(_) => pattern = Some(pattern.map_or(this, |p| p.or(this))),
            _ => rest = rest.and(this),
        }
    }
    rest.and(enumeration.unwrap_or(Tri::Yes))
        .and(pattern.unwrap_or(Tri::Yes))
}

/// 文字の値。大文字と小文字を区別する。照合の手間は、照合の前に予算に数える（#732）
fn text_matches(value: &Value, text: &str, cx: &mut Cx) -> Result<Tri, Error> {
    spend(cx, read_work(text.len()))?;
    let length = text.chars().count() as u64;
    spend(cx, value_work(value, Some(length)))?;
    Ok(match value {
        Value::Simple(simple) => Tri::of(simple == text),
        Value::Restriction(r) => restriction(r, |constraint| {
            match constraint {
                Constraint::Enumeration(e) => Tri::of(e == text),
                Constraint::Pattern(p) => Tri::from(p.matches(text)),
                Constraint::Length(n) => Tri::of(length == *n),
                Constraint::MinLength(n) => Tri::of(length >= *n),
                Constraint::MaxLength(n) => Tri::of(length <= *n),
                Constraint::Unsupported(_) => Tri::Unknown,
                // 文字に範囲は当てない
                _ => Tri::No,
            }
        }),
    })
}

fn boolean_matches(value: &Value, b: bool, cx: &mut Cx) -> Result<Tri, Error> {
    let text = if b { "true" } else { "false" };
    spend(cx, value_work(value, Some(text.len() as u64)))?;
    let parse = |s: &str| match s {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    };
    Ok(match value {
        Value::Simple(simple) => Tri::of(parse(simple) == Some(b)),
        Value::Restriction(r) => restriction(r, |constraint| match constraint {
            Constraint::Enumeration(e) => Tri::of(parse(e) == Some(b)),
            Constraint::Pattern(p) => Tri::from(p.matches(text)),
            Constraint::Unsupported(_) => Tri::Unknown,
            _ => Tri::No,
        }),
    })
}

/// 数の値。等しさは、IDS の値 v に対し `|v|·1e-6 + 1e-6` の幅の内側（端を含まない）。範囲は幅なしで比べる
fn number_matches(value: &Value, x: f64, cx: &mut Cx) -> Result<Tri, Error> {
    spend(cx, value_work(value, None))?;
    let equal = |text: &str| match parse_double(text) {
        Some(v) => {
            let width = v.abs() * 1e-6 + 1e-6;
            Tri::of(v - width < x && x < v + width)
        }
        None => Tri::No,
    };
    Ok(match value {
        Value::Simple(simple) => equal(simple),
        Value::Restriction(r) => restriction(r, |constraint| match constraint {
            Constraint::Enumeration(e) => equal(e),
            Constraint::MinInclusive(v) => Tri::of(x >= *v),
            Constraint::MaxInclusive(v) => Tri::of(x <= *v),
            Constraint::MinExclusive(v) => Tri::of(x > *v),
            Constraint::MaxExclusive(v) => Tri::of(x < *v),
            Constraint::Unsupported(_) => Tri::Unknown,
            // 数に式と長さは当てない
            _ => Tri::No,
        }),
    })
}

fn integer_matches(value: &Value, i: i64, cx: &mut Cx) -> Result<Tri, Error> {
    spend(cx, value_work(value, None))?;
    let equal = |text: &str| Tri::of(text.trim().parse::<i64>().ok() == Some(i));
    Ok(match value {
        Value::Simple(simple) => equal(simple),
        Value::Restriction(r) => restriction(r, |constraint| {
            let x = i as f64;
            match constraint {
                Constraint::Enumeration(e) => equal(e),
                Constraint::MinInclusive(v) => Tri::of(x >= *v),
                Constraint::MaxInclusive(v) => Tri::of(x <= *v),
                Constraint::MinExclusive(v) => Tri::of(x > *v),
                Constraint::MaxExclusive(v) => Tri::of(x < *v),
                Constraint::Unsupported(_) => Tri::Unknown,
                _ => Tri::No,
            }
        }),
    })
}

/// `xs:double` の字句。桁の区切りと小数点のコンマは受けない
fn parse_double(text: &str) -> Option<f64> {
    let text = text.trim();
    let ok = !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'));
    if !ok {
        return None;
    }
    text.parse::<f64>().ok().filter(|v| v.is_finite())
}
