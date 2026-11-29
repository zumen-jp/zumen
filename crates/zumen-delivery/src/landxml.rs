//! J-LandXML Ver.1.8 §4-3 と、国土交通省 運用ガイドライン §5.4 表5-2 の納品検査。
//! 座標は文字列のまま調べ、浮動小数の丸めで余分な桁を見落とさない。

use zumen_base::{Cx, Diagnostic, Kind, Ref, Stop, codes};
use zumen_landxml::{CoordinateKind, NAMESPACE as NS};
use zumen_sdk::{Error, Signature};
use zumen_xml::{Document, Element, Node};

pub(crate) fn inspect(
    name: &str,
    bytes: &[u8],
    findings: &mut Vec<Diagnostic>,
    cx: &mut Cx<'_>,
) -> Result<bool, Stop> {
    cx.check(Kind::Work, bytes.len() as u64)?;
    let signature = Signature::XmlRoot {
        name: b"LandXML",
        namespace: None,
    };
    if !signature.matches(bytes) {
        return Ok(false);
    }
    let doc = match zumen_xml::read(bytes, cx) {
        Ok(doc) => doc,
        Err(Error::Stopped(stop)) => return Err(stop),
        Err(_) => {
            issue(name, "XML", Ref::default(), findings, cx)?;
            return Ok(true);
        }
    };
    let Some(root) = doc.element(doc.root()) else {
        return Ok(false);
    };
    if !doc.is_checked(root.name(), NS, b"LandXML", cx)? {
        issue(name, "LandXML/xmlns", place(root), findings, cx)?;
        return Ok(true);
    }
    let mut review = Review {
        doc: &doc,
        name,
        findings,
        cx,
    };
    review.attributes(root, &[b"date", b"time"])?;
    if review.attr(root, b"version")?.as_deref() != Some("1.2") {
        review.report(root, "LandXML/@version")?;
    }
    let mut projects = 0;
    let mut applications = 0;
    let mut systems = 0;
    let mut units = 0;
    for node in root.children() {
        review.cx.check(Kind::Work, 1)?;
        let Node::Element(i) = node else { continue };
        let Some(element) = doc.element(*i) else {
            continue;
        };
        if doc.is_checked(element.name(), NS, b"Project", review.cx)? {
            projects += 1;
            review.attributes(element, &[b"name"])?;
            review.project(element)?;
        } else if doc.is_checked(element.name(), NS, b"Application", review.cx)? {
            applications += 1;
            review.attributes(element, &[b"name", b"version"])?;
        } else if doc.is_checked(element.name(), NS, b"CoordinateSystem", review.cx)? {
            systems += 1;
        } else if doc.is_checked(element.name(), NS, b"Units", review.cx)? {
            units += 1;
            let mut metrics = 0;
            for child in element.children() {
                review.cx.check(Kind::Work, 1)?;
                if let Node::Element(i) = child
                    && let Some(metric) = doc.element(*i)
                    && doc.is_checked(metric.name(), NS, b"Metric", review.cx)?
                {
                    metrics += 1;
                    // 交換標準 1.8 §4-3-7 の記入値。土地の座標をメートルで引き渡す。
                    for (key, expected) in [
                        (&b"areaUnit"[..], "squareMeter"),
                        (b"linearUnit", "meter"),
                        (b"volumeUnit", "cubicMeter"),
                        (b"temperatureUnit", "celsius"),
                        (b"pressureUnit", "HPA"),
                    ] {
                        if review.attr(metric, key)?.as_deref() != Some(expected) {
                            review.report(
                                metric,
                                &format!("Metric/@{}", String::from_utf8_lossy(key)),
                            )?;
                        }
                    }
                }
            }
            if metrics != 1 {
                review.report(element, "Units/Metric")?;
            }
        }
    }
    if units != 1 {
        review.report(root, "Units")?;
    }
    if systems != 1 {
        review.report(root, "CoordinateSystem")?;
    }
    if projects != 1 {
        review.report(root, "Project")?;
    }
    if applications != 1 {
        review.report(root, "Application")?;
    }
    for element in doc.elements() {
        review.cx.check(Kind::Work, 1)?;
        let local = doc.parsed_local_name(element.name());
        review.domain_attributes(element)?;
        let Some(kind) = CoordinateKind::at(&doc, element, review.cx)? else {
            continue;
        };
        match kind {
            CoordinateKind::Tin => review.attributes(element, &[b"id"])?,
            CoordinateKind::CrossSection => review.attributes(element, &[b"code"])?,
            CoordinateKind::Pvi => {}
        }
        let digits = kind.places();
        let mut value = String::new();
        let mut nested = false;
        for node in element.children() {
            review.cx.check(Kind::Work, 1)?;
            let (range, cdata) = match node {
                Node::Text(range) => (range, false),
                Node::CData(range) => (range, true),
                Node::Element(_) => {
                    nested = true;
                    break;
                }
            };
            let len = range.len() as u64;
            review.cx.check(Kind::Work, len)?;
            review.cx.check(Kind::DecodedBytes, len.saturating_mul(6))?;
            value.push_str(&if cdata {
                doc.cdata(range.clone())
            } else {
                doc.text(range.clone())
            });
        }
        let mut values = value.split_ascii_whitespace();
        if nested
            || !digits
                .iter()
                .all(|&d| values.next().is_some_and(|v| decimal(v, d)))
            || values.next().is_some()
        {
            review.report(element, std::str::from_utf8(local).unwrap_or("coordinates"))?;
        }
    }
    Ok(true)
}

fn decimal(value: &str, places: usize) -> bool {
    let unsigned = value.strip_prefix(['-', '+']).unwrap_or(value);
    let (integer, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    (!integer.is_empty() || !fraction.is_empty())
        && integer.bytes().all(|b| b.is_ascii_digit())
        && fraction.bytes().all(|b| b.is_ascii_digit())
        && fraction.trim_end_matches('0').len() <= places
        && value.parse::<f64>().is_ok_and(f64::is_finite)
}

fn place(element: &Element) -> Ref {
    Ref::at_bytes(element.span().start as u64, element.span().end as u64)
}

fn issue(
    name: &str,
    field: &str,
    at: Ref,
    findings: &mut Vec<Diagnostic>,
    cx: &mut Cx<'_>,
) -> Result<(), Stop> {
    cx.check(
        Kind::DecodedBytes,
        (name.len() as u64)
            .saturating_mul(2)
            .saturating_add(field.len() as u64)
            .saturating_add(256),
    )?;
    findings.push(
        Diagnostic::new(codes::PROFILE_DELIVERY_JLANDXML_INVALID)
            .with("name", name)
            .with("field", field)
            .at(at.with_id(name)),
    );
    Ok(())
}

struct Review<'a, 'b, 'c> {
    doc: &'a Document,
    name: &'a str,
    findings: &'b mut Vec<Diagnostic>,
    cx: &'b mut Cx<'c>,
}

impl Review<'_, '_, '_> {
    fn report(&mut self, element: &Element, field: &str) -> Result<(), Stop> {
        issue(self.name, field, place(element), self.findings, self.cx)
    }
    fn attr(&mut self, element: &Element, name: &[u8]) -> Result<Option<String>, Stop> {
        self.doc.plain_attribute_value(element, name, self.cx)
    }
    fn attributes(&mut self, element: &Element, names: &[&[u8]]) -> Result<(), Stop> {
        for &name in names {
            if self
                .attr(element, name)?
                .is_none_or(|v| v.trim().is_empty())
            {
                let field = format!(
                    "{}/@{}",
                    self.doc.local_name_text(element.name()),
                    String::from_utf8_lossy(name)
                );
                self.report(element, &field)?;
            }
        }
        Ok(())
    }
    fn domain_attributes(&mut self, element: &Element) -> Result<(), Stop> {
        let (path, names): (&[&[u8]], &[&[u8]]) = match self.doc.parsed_local_name(element.name()) {
            b"Alignment" => (
                &[b"Alignment", b"Alignments", b"LandXML"],
                &[b"name", b"length", b"staStart"],
            ),
            b"ProfAlign" => (
                &[
                    b"ProfAlign",
                    b"Profile",
                    b"Alignment",
                    b"Alignments",
                    b"LandXML",
                ],
                &[b"name"],
            ),
            b"CrossSect" => (
                &[
                    b"CrossSect",
                    b"CrossSects",
                    b"Alignment",
                    b"Alignments",
                    b"LandXML",
                ],
                &[b"sta"],
            ),
            b"Surface" => (&[b"Surface", b"Surfaces", b"LandXML"], &[b"name"]),
            b"Definition" => (
                &[b"Definition", b"Surface", b"Surfaces", b"LandXML"],
                &[b"surfType"],
            ),
            _ => return Ok(()),
        };
        if self.doc.has_path(element, NS, path, self.cx)? {
            self.attributes(element, names)?;
        }
        Ok(())
    }

    fn project(&mut self, project: &Element) -> Result<(), Stop> {
        let mut criterion = 0;
        let mut phase = 0;
        for child in project.children() {
            self.cx.check(Kind::Work, 1)?;
            let Node::Element(i) = child else { continue };
            let Some(feature) = self.doc.element(*i) else {
                continue;
            };
            if !self
                .doc
                .is_checked(feature.name(), NS, b"Feature", self.cx)?
                || self.attr(feature, b"name")?.is_some()
            {
                continue;
            }
            for child in feature.children() {
                self.cx.check(Kind::Work, 1)?;
                let Node::Element(i) = child else { continue };
                let Some(prop) = self.doc.element(*i) else {
                    continue;
                };
                if self.doc.is_checked(prop.name(), NS, b"Property", self.cx)? {
                    match self.attr(prop, b"label")?.as_deref() {
                        Some("applicationCriterion") => {
                            criterion += 1;
                            if self.attr(prop, b"value")?.as_deref() != Some("MlitLandXmlVer.1.8") {
                                self.report(prop, "applicationCriterion")?;
                            }
                        }
                        Some("projectPhase") => {
                            phase += 1;
                            if self
                                .attr(prop, b"value")?
                                .is_none_or(|v| v.trim().is_empty())
                            {
                                self.report(prop, "projectPhase")?;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        if phase != 1 {
            self.report(project, "projectPhase")?;
        }
        if criterion != 1 {
            self.report(project, "applicationCriterion")?;
        }
        Ok(())
    }
}
