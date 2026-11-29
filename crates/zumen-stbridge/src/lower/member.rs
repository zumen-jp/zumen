//! 部材から節点と断面を決め、版 2.0.2 の部材・断面の順で並べる。
use super::*;
use zumen_building::{AreaProfileKind, GeometryDefinition, GeometryLinks, ProfileExtrusion};
use zumen_sdk::conversion::note;

pub(super) fn kind(b: &Building, at: ElementRef) -> Option<&'static str> {
    let class = b.components.class.get(at)?;
    match class.name.as_str() {
        "IfcColumn" if !matches!(class.original.as_str(), "StbPost" | "StbFoundationColumn") => {
            Some("StbColumn")
        }
        "IfcBeam" => Some(
            if class.original == "StbBeam" || class.predefined.as_deref() == Some("JOIST") {
                "StbBeam"
            } else {
                "StbGirder"
            },
        ),
        "IfcMember" if class.predefined.as_deref() == Some("BRACE") => Some("StbBrace"),
        "IfcSlab" => Some("StbSlab"),
        "IfcWall" | "IfcWallStandardCase" => Some("StbWall"),
        _ => None,
    }
}

fn extrusion(b: &Building, at: ElementRef) -> Option<(&ProfileExtrusion, f64)> {
    let data = b.geometry(at)?.data();
    let node = |r: zumen_building::GeometryRef| data.nodes.get(r.0 as usize);
    let GeometryLinks::Definition(reps) = &node(data.root?)?.links else {
        return None;
    };
    let mut solids = reps.iter().filter_map(|r| {
        let GeometryLinks::Representation {
            identifier, items, ..
        } = &node(*r)?.links
        else {
            return None;
        };
        (identifier.as_deref() == Some("Body")).then_some(items.as_slice())
    });
    let [item] = solids.next()? else { return None };
    if solids.next().is_some() {
        return None;
    }
    let GeometryDefinition::Extrusion {
        definition,
        length_unit,
        ..
    } = &node(*item)?.definition
    else {
        return None;
    };
    Some((definition, millimetres(length_unit.as_ref()?)?))
}

struct Section<'a> {
    name: &'static str,
    material: &'static str,
    figure: Xml,
    properties: Option<&'a PropertySet>,
    steel: Option<(&'static str, &'a str, String)>,
}

fn steel<'a>(
    all: &'a [PropertySet],
    cx: &mut Cx,
) -> Result<Option<(&'static str, &'a str, String)>, Error> {
    for (kind, keys) in [
        (
            "StbSecRoll-H",
            &["name", "type", "A", "B", "t1", "t2", "r"][..],
        ),
        ("StbSecBuild-H", &["name", "A", "B", "t1", "t2"][..]),
        ("StbSecRoll-BOX", &["name", "type", "A", "B", "t", "r"][..]),
        ("StbSecBuild-BOX", &["name", "A", "B", "t1", "t2"][..]),
        ("StbSecPipe", &["name", "D", "t"][..]),
    ] {
        let Some(s) = set(all, kind) else { continue };
        let Some(name) = property(Some(s), "name") else {
            return Ok(None);
        };
        let mut attrs = Vec::new();
        for &k in keys {
            let Some(v) = property(Some(s), k) else {
                return Ok(None);
            };
            let ok = match k {
                "name" => !v.is_empty(),
                "type" if kind == "StbSecRoll-H" => matches!(v, "H" | "SH"),
                "type" => matches!(v, "BCP" | "BCR" | "STKR" | "ELSE"),
                _ => v
                    .parse::<f64>()
                    .is_ok_and(|n| n.is_finite() && (n > 0.0 || (k == "r" && n == 0.0))),
            };
            if !ok {
                return Ok(None);
            }
            attrs.push((k, v));
        }
        let mut xml = Xml::default();
        xml.tag(kind, &attrs, true, cx)?;
        return Ok(Some((kind, name, xml.0)));
    }
    Ok(None)
}

fn section<'a>(
    all: &'a [PropertySet],
    kind: &str,
    geometry: Option<(&ProfileExtrusion, f64)>,
    material: Option<&str>,
    cx: &mut Cx,
) -> Result<Option<Section<'a>>, Error> {
    let mut body = Xml::default();
    let mut steel_row = None;
    let (element, material) = match (material, kind) {
        (Some("S"), "StbColumn" | "StbGirder" | "StbBeam" | "StbBrace") => {
            let (element, holder, leaf, alternative) = match kind {
                "StbColumn" => (
                    "StbSecColumn_S",
                    "StbSecSteelFigureColumn_S",
                    "StbSecSteelColumn_S_Same",
                    "StbSecSteelColumn_S_Same",
                ),
                "StbBrace" => (
                    "StbSecBrace_S",
                    "StbSecSteelFigureBrace_S",
                    "StbSecSteelBrace_S_Same",
                    "StbSecSteelBrace_S_Same",
                ),
                _ => (
                    "StbSecBeam_S",
                    "StbSecSteelFigureBeam_S",
                    "StbSecSteelBeam_S_Straight",
                    "StbSecSteelBeamStraight",
                ),
            };
            let Some(row) = steel(all, cx)? else {
                return Ok(None);
            };
            let specification = set(all, leaf).or_else(|| set(all, alternative));
            let Some(grade) = property(specification, "strength_main") else {
                return Ok(None);
            };
            if property(specification, "shape") != Some(row.1) {
                return Ok(None);
            }
            body.tag(holder, &[], false, cx)?;
            let mut attrs = vec![("shape", row.1), ("strength_main", grade)];
            if let Some(v) = property(specification, "strength_web") {
                attrs.push(("strength_web", v));
            }
            body.tag(leaf, &attrs, true, cx)?;
            body.close(holder, cx)?;
            steel_row = Some(row);
            (element, "S")
        }
        (Some("RC"), _) => {
            let Some((shape, scale)) = geometry else {
                return Ok(None);
            };
            let (element, holder, leaf, dimensions) = match (kind, &shape.profile.kind) {
                ("StbColumn", AreaProfileKind::Rectangle { x_dim, y_dim }) => (
                    "StbSecColumn_RC",
                    "StbSecFigureColumn_RC",
                    "StbSecColumn_RC_Rect",
                    vec![("width_X", *x_dim), ("width_Y", *y_dim)],
                ),
                ("StbColumn", AreaProfileKind::Circle { radius }) => (
                    "StbSecColumn_RC",
                    "StbSecFigureColumn_RC",
                    "StbSecColumn_RC_Circle",
                    vec![("D", radius * 2.0)],
                ),
                ("StbGirder" | "StbBeam", AreaProfileKind::Rectangle { x_dim, y_dim }) => (
                    "StbSecBeam_RC",
                    "StbSecFigureBeam_RC",
                    "StbSecBeam_RC_Straight",
                    vec![("width", *x_dim), ("depth", *y_dim)],
                ),
                ("StbWall", _) => (
                    "StbSecWall_RC",
                    "StbSecFigureWall_RC",
                    "StbSecWall_RC_Straight",
                    vec![("t", shape.depth)],
                ),
                ("StbSlab", _) => (
                    "StbSecSlab_RC",
                    "StbSecFigureSlab_RC",
                    "StbSecSlab_RC_Straight",
                    vec![("depth", shape.depth)],
                ),
                _ => return Ok(None),
            };
            let dimensions: Vec<_> = dimensions
                .into_iter()
                .map(|(k, v)| (k, v * scale))
                .collect();
            if dimensions.iter().any(|(_, v)| !v.is_finite() || *v <= 0.0) {
                return Ok(None);
            }
            let values: Vec<_> = dimensions
                .into_iter()
                .map(|(k, v)| (k, v.to_string()))
                .collect();
            let attrs: Vec<_> = values.iter().map(|(k, v)| (*k, v.as_str())).collect();
            body.tag(holder, &[], false, cx)?;
            body.tag(leaf, &attrs, true, cx)?;
            body.close(holder, cx)?;
            (element, "RC")
        }
        (None | Some("UNDEFINED"), "StbColumn" | "StbBeam" | "StbGirder") => {
            ("StbSecUndefined", "UNDEFINED")
        }
        _ => return Ok(None),
    };
    Ok(Some(Section {
        name: element,
        material,
        figure: body,
        properties: set(all, element),
        steel: steel_row,
    }))
}

impl Plan {
    fn section(&mut self, section: Section, label: &str, cx: &mut Cx) -> Result<u64, Error> {
        let name = property(section.properties, "name").unwrap_or(label);
        let strength = property(section.properties, "strength_concrete").unwrap_or("");
        cx.check(
            Kind::DecodedBytes,
            (name.len() as u64)
                .saturating_add(strength.len() as u64)
                .saturating_add(256),
        )?;
        let source_id = property(section.properties, "id").unwrap_or("");
        let key = (
            section.name,
            name.to_owned(),
            strength.to_owned(),
            section.figure.0,
            source_id.to_owned(),
        );
        if let Some(id) = self.section_ids.get(&key) {
            return Ok(*id);
        }
        let id = self
            .ids
            .entry(section.name)
            .or_default()
            .assign(Some(source_id), cx)?;
        if let Some((kind, name, xml)) = section.steel {
            self.steels.entry((kind, name.to_owned())).or_insert(xml);
        }
        let id_text = id.to_string();
        let mut attrs = vec![("id", id_text.as_str()), ("name", name)];
        if !strength.is_empty() && section.material == "RC" {
            attrs.push(("strength_concrete", strength))
        }
        let xml = self.sections.entry(section.name).or_default();
        let empty = key.3.is_empty();
        xml.tag(section.name, &attrs, empty, cx)?;
        if !empty {
            xml.raw(&key.3, cx)?;
            xml.close(section.name, cx)?;
        }
        self.section_ids.insert(key, id);
        Ok(id)
    }
}

struct MemberLine {
    points: [[f64; 3]; 2],
    rotation: f64,
}

/// IFC の直交する単一押し出し。矩形梁では、ST-Bridge の材軸が上端を通る。
fn line_ends(
    b: &Building,
    at: ElementRef,
    shape: &ProfileExtrusion,
    units: (f64, f64),
    top: bool,
    cx: &mut Cx,
) -> Result<Option<MemberLine>, Error> {
    use zumen_geom3d::{Transform, add, cross, dot, normalize, scale};
    let Some(world) = b.world_placement(at, cx)? else {
        return Ok(None);
    };
    let (document, solid) = units;
    let Some([0.0, 0.0, sign]) = normalize(shape.direction) else {
        return Ok(None);
    };
    if sign != 1.0 || !shape.depth.is_finite() || shape.depth <= 0.0 {
        return Ok(None);
    }
    let local = if let Some(p) = &shape.position {
        let Some(t) = Transform::from_axes(
            scale(p.location, solid / document),
            p.axis,
            p.reference_direction,
        ) else {
            return Ok(None);
        };
        t
    } else {
        Transform::IDENTITY
    };
    let transform = local.then(&Transform(world.0));
    let position = shape.profile.position.as_ref();
    let [x, y] = position.map_or([0.0; 2], |p| p.location);
    let [rx, ry] = position
        .and_then(|p| p.reference_direction)
        .unwrap_or([1.0, 0.0]);
    let Some(profile_x) = normalize([rx, ry, 0.0]) else {
        return Ok(None);
    };
    let rise = match (&shape.profile.kind, top) {
        (AreaProfileKind::Rectangle { y_dim, .. }, true) => y_dim / 2.0,
        _ => 0.0,
    };
    let origin = add([x, y, 0.0], scale([-profile_x[1], profile_x[0], 0.0], rise));
    let points = [origin, add(origin, [0.0, 0.0, shape.depth])]
        .map(|p| scale(transform.point(scale(p, solid / document)), document));
    let Some(z) = normalize(transform.column(2)) else {
        return Ok(None);
    };
    let Some(actual_x) = normalize(transform.vector(profile_x)) else {
        return Ok(None);
    };
    let base_x = if z[2].abs() > 1.0 - 1e-9 {
        [1.0, 0.0, 0.0]
    } else {
        let Some(x) = normalize(cross([0.0, 0.0, 1.0], z)) else {
            return Ok(None);
        };
        x
    };
    let base_y = cross(z, base_x);
    let rotation = libm::atan2(dot(actual_x, base_y), dot(actual_x, base_x))
        .to_degrees()
        .rem_euclid(360.0);
    Ok(
        (rotation.is_finite() && points.iter().flatten().all(|v| v.is_finite()))
            .then_some(MemberLine { points, rotation }),
    )
}

fn structure<'a>(
    b: &'a Building,
    at: ElementRef,
    meta: Option<&'a PropertySet>,
) -> Option<&'a str> {
    if let Some(material) = property(meta, "kind_structure") {
        return Some(material);
    }
    let m = b.components.material.get(at)?;
    if m.kind != zumen_building::MaterialKind::Single {
        return None;
    }
    let [part] = m.parts.as_slice() else {
        return None;
    };
    let name = name(b, part.material?).trim();
    (name.eq_ignore_ascii_case("RC")
        || name.eq_ignore_ascii_case("reinforced concrete")
        || name == "鉄筋コンクリート")
        .then_some("RC")
}

pub(super) fn write(
    b: &Building,
    unit: Option<f64>,
    plan: &mut Plan,
    report: &mut Report,
    cx: &mut Cx,
) -> Result<(), Error> {
    for (at, _) in b.components.class.iter() {
        cx.check(Kind::Work, 1)?;
        let Some(kind) = kind(b, at) else { continue };
        let written = write_one(b, at, kind, unit, plan, cx)?;
        let place = b.place(at);
        match written {
            Some(reasons) => {
                note(
                    report,
                    "stbridge",
                    kind,
                    if reasons.is_empty() {
                        Fidelity::Native
                    } else {
                        Fidelity::Approximated
                    },
                    &place,
                    1,
                    &reasons,
                    cx,
                )?;
                plan.count += 1;
            }
            None => note(
                report,
                "stbridge",
                kind,
                Fidelity::Dropped,
                &place,
                0,
                &[],
                cx,
            )?,
        }
    }
    Ok(())
}

fn write_one(
    b: &Building,
    at: ElementRef,
    kind: &'static str,
    unit: Option<f64>,
    plan: &mut Plan,
    cx: &mut Cx,
) -> Result<Option<Vec<&'static str>>, Error> {
    let all = sets(b, at);
    let geometry = extrusion(b, at);
    let meta = set(all, kind);
    let Some(section) = section(all, kind, geometry, structure(b, at, meta), cx)? else {
        return Ok(None);
    };
    let material = section.material;
    let mut inferred_rotation = None;
    let plate = matches!(kind, "StbWall" | "StbSlab");
    let wall_layout = property(meta, "kind_layout");
    if kind == "StbWall" && !matches!(wall_layout, Some("ON_GIRDER" | "ON_BEAM" | "ON_SLAB")) {
        return Ok(None);
    }
    let slab_kind = property(meta, "kind_slab");
    if kind == "StbSlab" && !matches!(slab_kind, Some("NORMAL" | "CANTI")) {
        return Ok(None);
    }
    let mut reasons = Vec::new();
    let ids = if let Some((owner, order)) = b.components.node_order.get(at) {
        cx.check(Kind::DecodedBytes, (order.len() as u64).saturating_mul(8))?;
        let ids: Option<Vec<_>> = order
            .iter()
            .map(|i| plan.node_ids.get(&(*owner, *i)).copied())
            .collect();
        let Some(ids) = ids else { return Ok(None) };
        if (plate && ids.len() < 3) || (!plate && ids.len() != 2) {
            return Ok(None);
        }
        ids
    } else {
        let Some(unit) = unit else { return Ok(None) };
        if plate {
            return Ok(None);
        }
        let Some((shape, scale)) = geometry else {
            return Ok(None);
        };
        let top = material == "RC" && matches!(kind, "StbGirder" | "StbBeam");
        let Some(line) = line_ends(b, at, shape, (unit, scale), top, cx)? else {
            return Ok(None);
        };
        let mut ids = Vec::new();
        inferred_rotation = Some(line.rotation);
        for point in line.points {
            ids.push(plan.node(None, point, "OTHER", None, cx)?);
        }
        reasons.push("node_connectivity");
        if material == "UNDEFINED" {
            reasons.push("section");
        }
        ids
    };
    let member_attributes = [
        "id",
        "name",
        "kind_structure",
        "id_section",
        "guid",
        "id_node_start",
        "id_node_end",
        "id_node_bottom",
        "id_node_top",
        "rotate",
        "isFoundation",
        "kind_slab",
        "kind_layout",
    ];
    if meta.is_some_and(|set| {
        set.properties
            .iter()
            .any(|p| !member_attributes.contains(&p.name.as_str()))
    }) || all.iter().any(|s| !s.name.starts_with("Stb"))
        || section.properties.is_some_and(|s| {
            s.properties
                .iter()
                .any(|p| !matches!(p.name.as_str(), "id" | "name" | "strength_concrete"))
        })
    {
        reasons.push("properties");
    }
    if b.components.material.get(at).is_some() {
        reasons.push("material");
    }
    if b.components.quantities.get(at).is_some() {
        reasons.push("quantities");
    }
    if b.components.connection.get(at).is_some() {
        reasons.push("connection");
    }
    let label = name(b, at);
    let section_id = plan.section(section, label, cx)?.to_string();
    let id = plan
        .ids
        .entry(kind)
        .or_default()
        .assign(property(meta, "id"), cx)?
        .to_string();
    let global = guid(b, at);
    let mut attrs = vec![
        ("id", id.as_str()),
        ("name", label),
        ("id_section", &section_id),
        ("kind_structure", material),
    ];
    if let Some(guid) = &global {
        attrs.push(("guid", guid));
    }
    let ends;
    if !plate {
        let [start, end] = ids.as_slice() else {
            return Err(Error::Invalid);
        };
        ends = [start.to_string(), end.to_string()];
        let keys = if kind == "StbColumn" {
            ["id_node_bottom", "id_node_top"]
        } else {
            ["id_node_start", "id_node_end"]
        };
        attrs.extend([(keys[0], ends[0].as_str()), (keys[1], ends[1].as_str())]);
    }
    if matches!(kind, "StbGirder" | "StbBeam" | "StbSlab") {
        let foundation = match property(meta, "isFoundation") {
            Some("true" | "1") => "true",
            Some("false" | "0") => "false",
            _ => {
                reasons.push("foundation");
                "false"
            }
        };
        attrs.push(("isFoundation", foundation));
    }
    if let Some(layout) = wall_layout.filter(|_| kind == "StbWall") {
        attrs.push(("kind_layout", layout));
    }
    if let Some(slab) = slab_kind.filter(|_| kind == "StbSlab") {
        attrs.push(("kind_slab", slab));
    }
    let rotate = property(meta, "rotate")
        .and_then(|x| x.parse::<f64>().ok())
        .filter(|r| r.is_finite())
        .or(inferred_rotation)
        .map(|r| r.rem_euclid(360.0).to_string());
    if !plate && let Some(r) = &rotate {
        attrs.push(("rotate", r));
    }
    let xml = plan.members.entry(kind).or_default();
    xml.tag(kind, &attrs, !plate, cx)?;
    if plate {
        xml.tag("StbNodeIdOrder", &[], false, cx)?;
        for id in ids {
            xml.raw(&id.to_string(), cx)?;
            xml.raw(" ", cx)?;
        }
        xml.close("StbNodeIdOrder", cx)?;
        xml.close(kind, cx)?;
    }
    Ok(Some(reasons))
}

pub(super) fn finish(xml: &mut Xml, plan: &Plan, cx: &mut Cx) -> Result<(), Error> {
    let mut members = Xml::default();
    for (name, group) in [
        ("StbColumn", "StbColumns"),
        ("StbGirder", "StbGirders"),
        ("StbBeam", "StbBeams"),
        ("StbBrace", "StbBraces"),
        ("StbSlab", "StbSlabs"),
        ("StbWall", "StbWalls"),
    ] {
        if let Some(rows) = plan.members.get(name) {
            wrapper(&mut members, group, rows, cx)?;
        }
    }
    wrapper(xml, "StbMembers", &members, cx)?;
    let mut sections = Xml::default();
    for name in [
        "StbSecColumn_RC",
        "StbSecColumn_S",
        "StbSecBeam_RC",
        "StbSecBeam_S",
        "StbSecBrace_S",
        "StbSecSlab_RC",
        "StbSecWall_RC",
    ] {
        if let Some(rows) = plan.sections.get(name) {
            sections.raw(&rows.0, cx)?;
        }
    }
    let mut steel = Xml::default();
    for kind in [
        "StbSecRoll-H",
        "StbSecBuild-H",
        "StbSecRoll-BOX",
        "StbSecBuild-BOX",
        "StbSecPipe",
    ] {
        for ((name, _), row) in &plan.steels {
            cx.check(Kind::Work, 1)?;
            if *name == kind {
                steel.raw(row, cx)?;
            }
        }
    }
    wrapper(&mut sections, "StbSecSteel", &steel, cx)?;
    if let Some(rows) = plan.sections.get("StbSecUndefined") {
        sections.raw(&rows.0, cx)?;
    }
    wrapper(xml, "StbSections", &sections, cx)
}
