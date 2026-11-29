//! 建物モデルから ST-Bridge 2.0.2 の新しい文書を作る。XML Schema の StbModel の順で出力する。
mod member;
mod xml;

use crate::{Stb, StbFile};
use std::collections::{BTreeMap, BTreeSet};
use xml::Xml;
use zumen_base::{Cx, Diagnostic, Kind, codes};
use zumen_building::{Building, ElementRef, Grid, Id, Literal, PropertySet, SpatialKind, Unit};
use zumen_sdk::{
    Codec, Error, Lower, Lowered,
    conversion::{ConversionFidelity as Fidelity, Report},
};

fn millimetres(unit: &Unit) -> Option<f64> {
    let scale = zumen_building::evaluation::length_scale(unit).ok()? * 1000.0;
    (scale.is_finite() && scale > 0.0).then_some(scale)
}

fn property<'a>(set: Option<&'a PropertySet>, key: &str) -> Option<&'a str> {
    let property = set?.properties.iter().find(|p| p.name == key)?;
    match &property.value.as_ref()?.value {
        Literal::Text(text) => Some(text),
        _ => None,
    }
}

fn sets(building: &Building, at: ElementRef) -> &[PropertySet] {
    building
        .components
        .properties
        .get(at)
        .map_or(&[], |p| p.sets.as_slice())
}

fn set<'a>(sets: &'a [PropertySet], name: &str) -> Option<&'a PropertySet> {
    sets.iter().find(|s| s.name == name)
}

fn name(building: &Building, at: ElementRef) -> &str {
    building
        .components
        .identity
        .get(at)
        .and_then(|i| i.name.as_deref())
        .unwrap_or("")
}

fn guid(building: &Building, at: ElementRef) -> Option<String> {
    match building.id(at)? {
        Id::Global(id) => Some(format!("{:032x}", u128::from_be_bytes(id.to_uuid()))),
        _ => None,
    }
}

/// 正の整数 ID を種類ごとに保つ。ID のない要素には未使用の番号を振る。
#[derive(Default)]
struct Ids {
    used: BTreeSet<u64>,
    next: u64,
}

impl Ids {
    fn assign(&mut self, source: Option<&str>, cx: &mut Cx) -> Result<u64, Error> {
        cx.check(Kind::DecodedBytes, 64)?;
        if let Some(id) = source.and_then(|s| s.parse::<u64>().ok())
            && id != 0
            && self.used.insert(id)
        {
            return Ok(id);
        }
        loop {
            cx.check(Kind::Work, 1)?;
            self.next = self.next.checked_add(1).ok_or(Error::Invalid)?;
            if self.used.insert(self.next) {
                return Ok(self.next);
            }
        }
    }
}

#[derive(Default)]
struct Plan {
    nodes: Xml,
    ids: BTreeMap<&'static str, Ids>,
    node_ids: BTreeMap<(ElementRef, usize), u64>,
    story_nodes: BTreeMap<ElementRef, Vec<u64>>,
    axes: Xml,
    stories: Xml,
    members: BTreeMap<&'static str, Xml>,
    sections: BTreeMap<&'static str, Xml>,
    section_ids: BTreeMap<(&'static str, String, String, String, String), u64>,
    steels: BTreeMap<(&'static str, String), String>,
    wrote: BTreeSet<ElementRef>,
    count: u64,
}

impl Plan {
    fn node(
        &mut self,
        source: Option<&str>,
        p: [f64; 3],
        kind: &str,
        storey: Option<ElementRef>,
        cx: &mut Cx,
    ) -> Result<u64, Error> {
        let id = self.ids.entry("StbNode").or_default().assign(source, cx)?;
        let [x, y, z] = p.map(|v| v.to_string());
        self.nodes.tag(
            "StbNode",
            &[
                ("id", &id.to_string()),
                ("X", &x),
                ("Y", &y),
                ("Z", &z),
                ("kind", kind),
            ],
            true,
            cx,
        )?;
        if let Some(floor) = storey {
            cx.check(Kind::DecodedBytes, 64)?;
            self.story_nodes.entry(floor).or_default().push(id);
        }
        Ok(id)
    }

    fn nodes(
        &mut self,
        building: &Building,
        unit: Option<f64>,
        report: &mut Report,
        cx: &mut Cx,
    ) -> Result<(), Error> {
        for (owner, nodes) in building.components.structural_nodes.iter() {
            for (index, node) in nodes.iter().enumerate() {
                cx.check(Kind::Work, 1)?;
                let point = unit.map(|s| node.point.map(|p| p * s));
                let Some(point) = point.filter(|p| p.iter().all(|x| x.is_finite())) else {
                    return Err(Error::Invalid);
                };
                let kind = node
                    .kind
                    .as_deref()
                    .filter(|k| {
                        matches!(
                            *k,
                            "ON_GIRDER"
                                | "ON_BEAM"
                                | "ON_COLUMN"
                                | "ON_POST"
                                | "ON_GRID"
                                | "ON_CANTI"
                                | "ON_SLAB"
                        )
                    })
                    .unwrap_or("OTHER");
                let id = self.node(Some(&node.tag), point, kind, node.storey, cx)?;
                cx.check(Kind::DecodedBytes, 64)?;
                self.node_ids.insert((owner, index), id);
                let mut loss = Vec::new();
                if node.tag.parse::<u64>().ok() != Some(id) {
                    loss.push("id");
                }
                if node.kind.as_deref().is_some_and(|v| v != kind) {
                    loss.push("node_kind");
                }
                let fidelity = if loss.is_empty() {
                    Fidelity::Native
                } else {
                    Fidelity::Approximated
                };
                zumen_sdk::conversion::note(
                    report,
                    "stbridge",
                    "StbNode",
                    fidelity,
                    &building.place(owner),
                    0,
                    &loss,
                    cx,
                )?;
            }
        }
        Ok(())
    }

    fn axes(&mut self, b: &Building, unit: Option<f64>, cx: &mut Cx) -> Result<(), Error> {
        // 平行軸の組の原点・回転と、各軸の符号付きの離れは一体で書く。
        for (owner, grid) in b.components.grid.iter() {
            let Grid::Grid { axes } = grid else { continue };
            let Some(group) = set(sets(b, owner), "StbParallelAxes") else {
                if let Some(unit) = unit {
                    self.model_axes(b, owner, axes, unit, cx)?;
                }
                continue;
            };
            let finite = |key| {
                property(Some(group), key)?
                    .parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite())
            };
            let (Some(x), Some(y), Some(angle)) = (finite("X"), finite("Y"), finite("angle"))
            else {
                continue;
            };
            let mut children = Xml::default();
            let mut axis_ids = Ids::default();
            for (_, at) in axes {
                cx.check(Kind::Work, 1)?;
                let axis = set(sets(b, *at), "StbParallelAxis");
                let Some(distance) = property(axis, "distance")
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|v| v.is_finite())
                else {
                    continue;
                };
                let id = axis_ids.assign(property(axis, "id"), cx)?.to_string();
                children.tag(
                    "StbParallelAxis",
                    &[
                        ("id", &id),
                        ("name", name(b, *at)),
                        ("distance", &distance.to_string()),
                    ],
                    false,
                    cx,
                )?;
                if let Some((model, order)) = b.components.node_order.get(*at) {
                    cx.check(Kind::DecodedBytes, (order.len() as u64).saturating_mul(8))?;
                    let ids: Vec<_> = order
                        .iter()
                        .filter_map(|i| self.node_ids.get(&(*model, *i)).copied())
                        .collect();
                    node_list(&mut children, &ids, cx)?;
                }
                children.close("StbParallelAxis", cx)?;
                self.wrote.insert(*at);
            }
            if children.0.is_empty() {
                continue;
            }
            self.axes.tag(
                "StbParallelAxes",
                &[
                    ("group_name", name(b, owner)),
                    ("X", &x.to_string()),
                    ("Y", &y.to_string()),
                    ("angle", &angle.rem_euclid(360.0).to_string()),
                ],
                false,
                cx,
            )?;
            self.axes.raw(&children.0, cx)?;
            self.axes.close("StbParallelAxes", cx)?;
            self.wrote.insert(owner);
        }
        Ok(())
    }

    /// 文書の単位と配置を適用した直線を、U/V/W と同じ向きごとに平行軸としてまとめる。
    fn model_axes(
        &mut self,
        b: &Building,
        owner: ElementRef,
        axes: &[(zumen_building::GridSet, ElementRef)],
        unit: f64,
        cx: &mut Cx,
    ) -> Result<(), Error> {
        use zumen_building::{Acquired, GridSet, Transform};
        let Some(Acquired::Value(grid)) = b.geometry(owner).and_then(|g| g.data().grid.as_ref())
        else {
            return Ok(());
        };
        let world = if b.components.placement.get(owner).is_none() {
            Transform::IDENTITY
        } else {
            let Some(t) = b.world_placement(owner, cx)? else {
                return Ok(());
            };
            t
        };
        let mut groups = BTreeMap::new();
        for (&(set, at), axis) in axes.iter().zip(&grid.axes) {
            cx.check(Kind::Work, 1)?;
            if axis.definition.set != set {
                continue;
            }
            let Some(factor) = axis.curve.length_unit.as_ref().and_then(millimetres) else {
                continue;
            };
            let Ok(pair) = axis.straight_line() else {
                continue;
            };
            let [mut a, mut c] =
                pair.map(|p| world.apply(p.map(|x| x * factor / unit)).map(|x| x * unit));
            if !axis.definition.same_sense {
                std::mem::swap(&mut a, &mut c);
            }
            if a == c || a[2] != c[2] {
                continue;
            }
            let angle = libm::atan2(c[1] - a[1], c[0] - a[0]);
            let distance = a[1] * libm::cos(angle) - a[0] * libm::sin(angle);
            let angle = angle.to_degrees().rem_euclid(360.0);
            if !angle.is_finite() || !distance.is_finite() {
                continue;
            }
            let group = match set {
                GridSet::U => "U",
                GridSet::V => "V",
                GridSet::W => "W",
            };
            let (children, ids) = groups
                .entry((group, angle.to_bits()))
                .or_insert_with(|| (Xml::default(), Ids::default()));
            let id = ids.assign(None, cx)?.to_string();
            let label = match b.components.grid.get(at) {
                Some(Grid::Axis { tag: Some(tag), .. }) => tag.as_str(),
                _ => name(b, at),
            };
            children.tag(
                "StbParallelAxis",
                &[
                    ("id", &id),
                    ("name", label),
                    ("distance", &distance.to_string()),
                ],
                true,
                cx,
            )?;
            self.wrote.insert(at);
        }
        for ((set, angle), (children, _)) in groups {
            let group_name = name(b, owner);
            let group = if group_name.is_empty() {
                set.to_owned()
            } else {
                format!("{group_name} {set}")
            };
            self.axes.tag(
                "StbParallelAxes",
                &[
                    ("group_name", &group),
                    ("X", "0"),
                    ("Y", "0"),
                    ("angle", &f64::from_bits(angle).to_string()),
                ],
                false,
                cx,
            )?;
            self.axes.raw(&children.0, cx)?;
            self.axes.close("StbParallelAxes", cx)?;
            self.wrote.insert(owner);
        }
        Ok(())
    }

    fn stories(&mut self, b: &Building, unit: Option<f64>, cx: &mut Cx) -> Result<(), Error> {
        for (at, space) in b.components.spatial.iter() {
            if space.kind != SpatialKind::Storey {
                continue;
            }
            let Some(height) = space.elevation.as_ref().and_then(|v| {
                let s = if let Some(u) = &v.unit {
                    millimetres(u)
                } else {
                    unit
                }?;
                let elevation = s * v.value;
                elevation.is_finite().then_some(elevation)
            }) else {
                continue;
            };
            let data = set(sets(b, at), "StbStory");
            let kind = property(data, "kind")
                .filter(|k| matches!(*k, "BASEMENT" | "ROOF" | "PENTHOUSE" | "ISOLATION"))
                .unwrap_or("GENERAL");
            let id = self
                .ids
                .entry("StbStory")
                .or_default()
                .assign(property(data, "id"), cx)?
                .to_string();
            let height = height.to_string();
            let guid = guid(b, at);
            let mut attrs = vec![
                ("id", id.as_str()),
                ("name", name(b, at)),
                ("height", &height),
                ("kind", kind),
            ];
            if let Some(id) = &guid {
                attrs.push(("guid", id))
            }
            self.stories.tag("StbStory", &attrs, false, cx)?;
            node_list(
                &mut self.stories,
                self.story_nodes.get(&at).map_or(&[], Vec::as_slice),
                cx,
            )?;
            self.stories.close("StbStory", cx)?;
            self.wrote.insert(at);
        }
        Ok(())
    }
}

fn node_list(xml: &mut Xml, ids: &[u64], cx: &mut Cx) -> Result<(), Error> {
    if ids.is_empty() {
        return Ok(());
    }
    xml.tag("StbNodeIdList", &[], false, cx)?;
    for id in ids {
        xml.tag("StbNodeId", &[("id", &id.to_string())], true, cx)?;
    }
    xml.close("StbNodeIdList", cx)
}

fn wrapper(xml: &mut Xml, name: &'static str, content: &Xml, cx: &mut Cx) -> Result<(), Error> {
    if content.0.is_empty() {
        return Ok(());
    }
    xml.tag(name, &[], false, cx)?;
    xml.raw(&content.0, cx)?;
    xml.close(name, cx)
}

impl Lower<Building> for Stb {
    fn lower(model: &Building, limit: u64, cx: &mut Cx) -> Result<Lowered<StbFile>, Error> {
        let mut plan = Plan::default();
        let unit = model
            .document
            .units
            .iter()
            .find(|u| u.kind.eq_ignore_ascii_case("LENGTHUNIT"))
            .and_then(millimetres);
        let mut report = Report::new(limit);
        plan.nodes(model, unit, &mut report, cx)?;
        plan.axes(model, unit, cx)?;
        member::write(model, unit, &mut plan, &mut report, cx)?;
        plan.stories(model, unit, cx)?;
        // 建物全体・階と通り芯は部材数には含めない。階層や追加の意味値を落とした範囲も返す。
        for index in 0..model.elements().len() {
            cx.check(Kind::Work, 1)?;
            let at = ElementRef(u32::try_from(index).map_err(|_| Error::Invalid)?);
            if member::kind(model, at).is_some() {
                continue;
            }
            let class = model
                .components
                .class
                .get(at)
                .map_or("element", |c| c.name.as_str());
            let written = plan.wrote.contains(&at) || matches!(class, "IfcProject" | "IfcBuilding");
            let place = model.place(at);
            if !written {
                report.record(class, Fidelity::Dropped, &place, 0, cx)?;
                cx.report(
                    Diagnostic::new(codes::CONVERT_ELEMENT_UNSUPPORTED)
                        .with("format", "stbridge")
                        .with("kind", class)
                        .at(place),
                );
                continue;
            }
            let mut loss = Vec::new();
            for s in sets(model, at) {
                let kept: &[&str] = match s.name.as_str() {
                    "StbCommon" => &["project_name"],
                    "StbStory" => &["id", "name", "height", "kind", "guid"],
                    "StbParallelAxes" => &["group_name", "X", "Y", "angle"],
                    "StbParallelAxis" => &["id", "name", "distance"],
                    _ => &[],
                };
                if s.properties
                    .iter()
                    .any(|p| !kept.contains(&p.name.as_str()))
                {
                    loss.push("properties");
                    break;
                }
            }
            if matches!(class, "IfcProject" | "IfcBuilding") && guid(model, at).is_some() {
                loss.push("guid");
            }
            if class == "IfcGridAxis" && set(sets(model, at), "StbParallelAxis").is_none() {
                loss.push("grid_curve");
            }
            if model.components.quantities.get(at).is_some() {
                loss.push("quantities");
            }
            let fidelity = if loss.is_empty() {
                Fidelity::Native
            } else {
                Fidelity::Approximated
            };
            report.record_with_reasons(class, fidelity, &place, 0, &loss, cx)?;
            for reason in loss {
                cx.report(
                    Diagnostic::new(codes::CONVERT_ITEM_APPROXIMATED)
                        .with("format", "stbridge")
                        .with("kind", class)
                        .with("reason", reason)
                        .at(place.clone()),
                );
            }
        }
        let mut xml = Xml::default();
        xml.raw("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n", cx)?;
        xml.tag(
            "ST_BRIDGE",
            &[
                ("xmlns", "https://www.building-smart.or.jp/dl"),
                ("version", "2.0.2"),
            ],
            false,
            cx,
        )?;
        xml.tag(
            "StbCommon",
            &[
                (
                    "project_name",
                    model.document.project_name.as_deref().unwrap_or(""),
                ),
                ("app_name", "zumen"),
                ("app_version", env!("CARGO_PKG_VERSION")),
            ],
            true,
            cx,
        )?;
        xml.tag("StbModel", &[], false, cx)?;
        wrapper(&mut xml, "StbNodes", &plan.nodes, cx)?;
        wrapper(&mut xml, "StbAxes", &plan.axes, cx)?;
        wrapper(&mut xml, "StbStories", &plan.stories, cx)?;
        member::finish(&mut xml, &plan, cx)?;
        xml.close("StbModel", cx)?;
        xml.close("ST_BRIDGE", cx)?;
        let bytes = xml.0.into_bytes();
        let file = Stb::read(&bytes, cx)?;
        Ok(Lowered::new(file, bytes, plan.count, report.finish(cx)?))
    }
}
