//! 各表形式 op（`entities`・`tables`・`building_elements`・`pointcloud`・`deviation`）の結果を
//! 列指向の [`Table`] へ組み立てる（決定 0012・#938）。
//!
//! 行順・値・型は JSON 応答と一致させ、ネストした構造体は `zumen_json::Writer` の決まった順の
//! コンパクトな JSON 文字列として保持する。各行の構築前に `elements`・`work`・`decoded_bytes` の予算と
//! 中断を確かめる。

use zumen_base::{Cx, Kind, Stop};
use zumen_json::{ToJson, Writer};

use super::{
    BoolBuilder, Column, Float64Builder, Table, UInt8Builder, UInt16Builder, UInt64Builder,
    Utf8Builder,
};

#[cfg(feature = "bim")]
use crate::messages::{BuildingComponent, BuildingElement};
use crate::messages::{Entity, EntityField, TablesResult};
#[cfg(feature = "drawing")]
use crate::messages::{ExtractedTable, ExtractedTitleBlock};

fn json_of(value: &impl ToJson) -> String {
    let mut writer = Writer::new();
    value.to_json(&mut writer);
    String::from_utf8(writer.into_bytes()).unwrap_or_default()
}

fn json_array_of<T: ToJson>(items: &[T]) -> String {
    let mut writer = Writer::new();
    writer.array(items, |out, item| item.to_json(out));
    String::from_utf8(writer.into_bytes()).unwrap_or_default()
}

fn json_strings(items: &[String]) -> String {
    let mut writer = Writer::new();
    writer.array(items, |out, item| out.string(item));
    String::from_utf8(writer.into_bytes()).unwrap_or_default()
}

fn json_floats(items: &[f64]) -> String {
    let mut writer = Writer::new();
    writer.array(items, |out, &item| out.float(item));
    String::from_utf8(writer.into_bytes()).unwrap_or_default()
}

/// `entities` の要素一覧を表にする。列の並びは `id` に続けてスキーマの `entity_field` の順
pub(crate) fn entities(
    fields: &[EntityField],
    items: &[Entity],
    cx: &mut Cx<'_>,
) -> Result<Table, Stop> {
    let has = |field| fields.contains(&field);
    let mut id_col = Utf8Builder::new("id", false);
    let mut kind_col = has(EntityField::Kind).then(|| Utf8Builder::new("kind", false));
    let mut layer_col = has(EntityField::Layer).then(|| Utf8Builder::new("layer", true));
    let mut source_cols = has(EntityField::Source).then(|| {
        (
            UInt64Builder::new("source_record", true),
            UInt64Builder::new("source_bytes_start", true),
            UInt64Builder::new("source_bytes_end", true),
            Utf8Builder::new("source_handle", true),
            Utf8Builder::new("source_instance", true),
        )
    });
    let mut bbox_cols = has(EntityField::Bbox).then(|| {
        (
            Float64Builder::new("bbox_min_x", true),
            Float64Builder::new("bbox_min_y", true),
            Float64Builder::new("bbox_max_x", true),
            Float64Builder::new("bbox_max_y", true),
        )
    });
    let mut hash_col = has(EntityField::Hash).then(|| Utf8Builder::new("hash", true));
    let mut geometry_col = has(EntityField::Geometry).then(|| Utf8Builder::new("geometry", true));
    let mut style_col = has(EntityField::Style).then(|| Utf8Builder::new("style", true));
    let mut extensions_col =
        has(EntityField::Extensions).then(|| Utf8Builder::new("extensions", true));

    for item in items {
        cx.check(Kind::Elements, 1)?;
        cx.check(Kind::Work, 1)?;
        id_col.push(&item.id, cx)?;
        if let Some(col) = &mut kind_col {
            col.push(item.kind.map_or("", |k| k.name()), cx)?;
        }
        if let Some(col) = &mut layer_col {
            col.push_opt(item.layer.as_deref(), cx)?;
        }
        if let Some((rec, start, end, handle, instance)) = &mut source_cols {
            let src = item.source.as_ref();
            rec.push_opt(src.and_then(|s| s.record), cx)?;
            start.push_opt(src.and_then(|s| s.bytes.as_ref()).map(|b| b.start), cx)?;
            end.push_opt(src.and_then(|s| s.bytes.as_ref()).map(|b| b.end), cx)?;
            handle.push_opt(src.and_then(|s| s.handle.as_deref()), cx)?;
            instance.push_opt(src.and_then(|s| s.instance.as_deref()), cx)?;
        }
        if let Some((min_x, min_y, max_x, max_y)) = &mut bbox_cols {
            let b = item.bbox.as_ref();
            min_x.push_opt(b.map(|e| e.min_x), cx)?;
            min_y.push_opt(b.map(|e| e.min_y), cx)?;
            max_x.push_opt(b.map(|e| e.max_x), cx)?;
            max_y.push_opt(b.map(|e| e.max_y), cx)?;
        }
        if let Some(col) = &mut hash_col {
            col.push_opt(item.hash.as_deref(), cx)?;
        }
        if let Some(col) = &mut geometry_col {
            let text = item.geometry.as_ref().map(json_of);
            col.push_opt(text.as_deref(), cx)?;
        }
        if let Some(col) = &mut style_col {
            let text = item.style.as_ref().map(json_of);
            col.push_opt(text.as_deref(), cx)?;
        }
        if let Some(col) = &mut extensions_col {
            let text = item.extensions.as_deref().map(json_array_of);
            col.push_opt(text.as_deref(), cx)?;
        }
    }

    let mut columns = Vec::new();
    columns.push(id_col.finish());
    if let Some(col) = kind_col {
        columns.push(col.finish());
    }
    if let Some(col) = layer_col {
        columns.push(col.finish());
    }
    if let Some((rec, start, end, handle, instance)) = source_cols {
        columns.push(rec.finish());
        columns.push(start.finish());
        columns.push(end.finish());
        columns.push(handle.finish());
        columns.push(instance.finish());
    }
    if let Some((min_x, min_y, max_x, max_y)) = bbox_cols {
        columns.push(min_x.finish());
        columns.push(min_y.finish());
        columns.push(max_x.finish());
        columns.push(max_y.finish());
    }
    if let Some(col) = hash_col {
        columns.push(col.finish());
    }
    if let Some(col) = geometry_col {
        columns.push(col.finish());
    }
    if let Some(col) = style_col {
        columns.push(col.finish());
    }
    if let Some(col) = extensions_col {
        columns.push(col.finish());
    }
    Ok(Table {
        rows: items.len(),
        columns,
    })
}

/// `tables` の 5 つの表（`layers`・`line_types`・`dimension_styles`・`text_styles`・`symbols`）を作る
pub(crate) fn tables(result: &TablesResult, cx: &mut Cx<'_>) -> Result<[Table; 5], Stop> {
    let layers = {
        let mut id = Utf8Builder::new("id", false);
        let mut name = Utf8Builder::new("name", false);
        let mut hash = Utf8Builder::new("hash", false);
        let mut defined = BoolBuilder::new("defined", false);
        let mut visible = BoolBuilder::new("visible", true);
        let mut printable = BoolBuilder::new("printable", true);
        let mut editable = BoolBuilder::new("editable", true);
        let mut frozen = BoolBuilder::new("frozen", true);
        let mut color = Utf8Builder::new("color", true);
        let mut line_type_id = Utf8Builder::new("line_type_id", true);
        let mut line_weight = Utf8Builder::new("line_weight", true);
        for item in &result.layers {
            cx.check(Kind::Elements, 1)?;
            cx.check(Kind::Work, 1)?;
            id.push(&item.id, cx)?;
            name.push(&item.name, cx)?;
            hash.push(&item.hash, cx)?;
            defined.push(item.defined, cx)?;
            visible.push_opt(item.visible, cx)?;
            printable.push_opt(item.printable, cx)?;
            editable.push_opt(item.editable, cx)?;
            frozen.push_opt(item.frozen, cx)?;
            let color_json = item.color.as_ref().map(json_of);
            color.push_opt(color_json.as_deref(), cx)?;
            line_type_id.push_opt(item.line_type_id.as_deref(), cx)?;
            let weight_json = item.line_weight.as_ref().map(json_of);
            line_weight.push_opt(weight_json.as_deref(), cx)?;
        }
        Table {
            rows: result.layers.len(),
            columns: vec![
                id.finish(),
                name.finish(),
                hash.finish(),
                defined.finish(),
                visible.finish(),
                printable.finish(),
                editable.finish(),
                frozen.finish(),
                color.finish(),
                line_type_id.finish(),
                line_weight.finish(),
            ],
        }
    };

    let line_types = {
        let mut id = Utf8Builder::new("id", false);
        let mut name = Utf8Builder::new("name", false);
        let mut hash = Utf8Builder::new("hash", false);
        let mut defined = BoolBuilder::new("defined", false);
        let mut description = Utf8Builder::new("description", true);
        let mut pattern = Utf8Builder::new("pattern", true);
        let mut paper = BoolBuilder::new("paper", true);
        let mut marked = BoolBuilder::new("marked", true);
        let mut marks = Utf8Builder::new("marks", true);
        for item in &result.line_types {
            cx.check(Kind::Elements, 1)?;
            cx.check(Kind::Work, 1)?;
            id.push(&item.id, cx)?;
            name.push(&item.name, cx)?;
            hash.push(&item.hash, cx)?;
            defined.push(item.defined, cx)?;
            description.push_opt(item.description.as_deref(), cx)?;
            let pattern_json = item.pattern.as_deref().map(json_floats);
            pattern.push_opt(pattern_json.as_deref(), cx)?;
            paper.push_opt(item.paper, cx)?;
            marked.push_opt(item.marked, cx)?;
            let marks_json = item.marks.as_deref().map(json_array_of);
            marks.push_opt(marks_json.as_deref(), cx)?;
        }
        Table {
            rows: result.line_types.len(),
            columns: vec![
                id.finish(),
                name.finish(),
                hash.finish(),
                defined.finish(),
                description.finish(),
                pattern.finish(),
                paper.finish(),
                marked.finish(),
                marks.finish(),
            ],
        }
    };

    let dimension_styles = {
        let mut id = Utf8Builder::new("id", false);
        let mut name = Utf8Builder::new("name", false);
        let mut hash = Utf8Builder::new("hash", false);
        let mut ends = Utf8Builder::new("ends", true);
        let mut leader = Utf8Builder::new("leader", true);
        let mut size = Float64Builder::new("size", true);
        let mut tick = Float64Builder::new("tick", true);
        let mut scale = Float64Builder::new("scale", true);
        for item in &result.dimension_styles {
            cx.check(Kind::Elements, 1)?;
            cx.check(Kind::Work, 1)?;
            id.push(&item.id, cx)?;
            name.push(&item.name, cx)?;
            hash.push(&item.hash, cx)?;
            let ends_json = item.ends.as_deref().map(json_strings);
            ends.push_opt(ends_json.as_deref(), cx)?;
            leader.push_opt(item.leader.as_deref(), cx)?;
            size.push_opt(item.size, cx)?;
            tick.push_opt(item.tick, cx)?;
            scale.push_opt(item.scale, cx)?;
        }
        Table {
            rows: result.dimension_styles.len(),
            columns: vec![
                id.finish(),
                name.finish(),
                hash.finish(),
                ends.finish(),
                leader.finish(),
                size.finish(),
                tick.finish(),
                scale.finish(),
            ],
        }
    };

    let text_styles = {
        let mut id = Utf8Builder::new("id", false);
        let mut name = Utf8Builder::new("name", false);
        let mut hash = Utf8Builder::new("hash", false);
        let mut defined = BoolBuilder::new("defined", false);
        let mut font = Utf8Builder::new("font", true);
        let mut big_font = Utf8Builder::new("big_font", true);
        let mut height = Float64Builder::new("height", true);
        let mut width = Float64Builder::new("width", true);
        let mut oblique = Float64Builder::new("oblique", true);
        let mut backward = BoolBuilder::new("backward", true);
        let mut upside_down = BoolBuilder::new("upside_down", true);
        let mut vertical = BoolBuilder::new("vertical", true);
        for item in &result.text_styles {
            cx.check(Kind::Elements, 1)?;
            cx.check(Kind::Work, 1)?;
            id.push(&item.id, cx)?;
            name.push(&item.name, cx)?;
            hash.push(&item.hash, cx)?;
            defined.push(item.defined, cx)?;
            let font_json = item.font.as_ref().map(json_of);
            font.push_opt(font_json.as_deref(), cx)?;
            let big_font_json = item.big_font.as_ref().map(json_of);
            big_font.push_opt(big_font_json.as_deref(), cx)?;
            height.push_opt(item.height, cx)?;
            width.push_opt(item.width, cx)?;
            oblique.push_opt(item.oblique, cx)?;
            backward.push_opt(item.backward, cx)?;
            upside_down.push_opt(item.upside_down, cx)?;
            vertical.push_opt(item.vertical, cx)?;
        }
        Table {
            rows: result.text_styles.len(),
            columns: vec![
                id.finish(),
                name.finish(),
                hash.finish(),
                defined.finish(),
                font.finish(),
                big_font.finish(),
                height.finish(),
                width.finish(),
                oblique.finish(),
                backward.finish(),
                upside_down.finish(),
                vertical.finish(),
            ],
        }
    };

    let symbols = {
        let mut id = Utf8Builder::new("id", false);
        let mut namespace = Utf8Builder::new("namespace", false);
        let mut name = Utf8Builder::new("name", false);
        let mut base_x = Float64Builder::new("base_x", true);
        let mut base_y = Float64Builder::new("base_y", true);
        let mut attributes = Utf8Builder::new("attributes", false);
        let mut anonymous = BoolBuilder::new("anonymous", false);
        let mut external = Utf8Builder::new("external", true);
        let mut source_record = UInt64Builder::new("source_record", true);
        let mut source_bytes_start = UInt64Builder::new("source_bytes_start", true);
        let mut source_bytes_end = UInt64Builder::new("source_bytes_end", true);
        let mut source_handle = Utf8Builder::new("source_handle", true);
        let mut source_instance = Utf8Builder::new("source_instance", true);
        for item in &result.symbols {
            cx.check(Kind::Elements, 1)?;
            cx.check(Kind::Work, 1)?;
            id.push(&item.id, cx)?;
            namespace.push(&item.namespace, cx)?;
            name.push(&item.name, cx)?;
            base_x.push_opt(item.base.as_ref().map(|p| p.x), cx)?;
            base_y.push_opt(item.base.as_ref().map(|p| p.y), cx)?;
            let attrs_json = json_array_of(&item.attributes);
            attributes.push(&attrs_json, cx)?;
            anonymous.push(item.anonymous, cx)?;
            external.push_opt(item.external.as_deref(), cx)?;
            source_record.push_opt(item.source.record, cx)?;
            source_bytes_start.push_opt(item.source.bytes.as_ref().map(|b| b.start), cx)?;
            source_bytes_end.push_opt(item.source.bytes.as_ref().map(|b| b.end), cx)?;
            source_handle.push_opt(item.source.handle.as_deref(), cx)?;
            source_instance.push_opt(item.source.instance.as_deref(), cx)?;
        }
        Table {
            rows: result.symbols.len(),
            columns: vec![
                id.finish(),
                namespace.finish(),
                name.finish(),
                base_x.finish(),
                base_y.finish(),
                attributes.finish(),
                anonymous.finish(),
                external.finish(),
                source_record.finish(),
                source_bytes_start.finish(),
                source_bytes_end.finish(),
                source_handle.finish(),
                source_instance.finish(),
            ],
        }
    };

    Ok([layers, line_types, dimension_styles, text_styles, symbols])
}

/// `building_elements` の要素一覧を表にする。列の並びは `id`・`hash` に続けてスキーマの `building_component` の順
#[cfg(feature = "bim")]
pub(crate) fn building_elements(
    components: &[BuildingComponent],
    elements: &[BuildingElement],
    cx: &mut Cx<'_>,
) -> Result<Table, Stop> {
    let has = |c| components.contains(&c);
    let mut id_col = Utf8Builder::new("id", false);
    let mut hash_col = Utf8Builder::new("hash", false);
    let mut identity_cols = has(BuildingComponent::Identity).then(|| {
        (
            Utf8Builder::new("identity_name", true),
            Utf8Builder::new("identity_description", true),
            Utf8Builder::new("identity_tag", true),
            Utf8Builder::new("identity_long_name", true),
        )
    });
    let mut class_cols = has(BuildingComponent::Class).then(|| {
        (
            Utf8Builder::new("class_name", true),
            Utf8Builder::new("class_predefined", true),
            Utf8Builder::new("class_user_defined", true),
            Utf8Builder::new("class_original", true),
        )
    });
    let mut classification_col =
        has(BuildingComponent::Classification).then(|| Utf8Builder::new("classification", true));
    let mut spatial_cols = has(BuildingComponent::Spatial).then(|| {
        (
            Utf8Builder::new("spatial_kind", true),
            Utf8Builder::new("spatial_elevation", true),
            Utf8Builder::new("spatial_ref_elevation", true),
        )
    });
    let mut parent_cols = has(BuildingComponent::Parent).then(|| {
        (
            Utf8Builder::new("parent_target", true),
            Utf8Builder::new("parent_kind", true),
            UInt64Builder::new("parent_order", true),
            Utf8Builder::new("parent_referenced_in", true),
        )
    });
    let mut placement_col =
        has(BuildingComponent::Placement).then(|| Utf8Builder::new("placement", true));
    let mut type_of_col = has(BuildingComponent::TypeOf).then(|| Utf8Builder::new("type_of", true));
    let mut properties_col =
        has(BuildingComponent::Properties).then(|| Utf8Builder::new("properties", true));
    let mut quantities_col =
        has(BuildingComponent::Quantities).then(|| Utf8Builder::new("quantities", true));
    let mut material_col =
        has(BuildingComponent::Material).then(|| Utf8Builder::new("material", true));
    let mut opening_cols = has(BuildingComponent::Opening).then(|| {
        (
            Utf8Builder::new("opening_voids", true),
            Utf8Builder::new("opening_fills", true),
        )
    });
    let mut joinery_cols = has(BuildingComponent::Joinery).then(|| {
        (
            Float64Builder::new("joinery_overall_width", true),
            Utf8Builder::new("joinery_overall_width_unit", true),
            Float64Builder::new("joinery_overall_height", true),
            Utf8Builder::new("joinery_overall_height_unit", true),
        )
    });
    let mut group_col = has(BuildingComponent::Group).then(|| Utf8Builder::new("group", true));
    let mut connection_col =
        has(BuildingComponent::Connection).then(|| Utf8Builder::new("connection", true));
    let mut level_cols = has(BuildingComponent::Level).then(|| {
        (
            Utf8Builder::new("level_name", true),
            Utf8Builder::new("level_kind", true),
            Float64Builder::new("level_height", true),
            Utf8Builder::new("level_height_unit", true),
            Utf8Builder::new("level_datum", true),
        )
    });
    let mut zone_cols = has(BuildingComponent::Zone).then(|| {
        (
            Utf8Builder::new("zone_kind", true),
            Utf8Builder::new("zone_members", true),
        )
    });
    let mut style_col = has(BuildingComponent::Style).then(|| Utf8Builder::new("style", true));
    let mut relations_col =
        has(BuildingComponent::Relations).then(|| Utf8Builder::new("relations", true));

    for element in elements {
        cx.check(Kind::Elements, 1)?;
        cx.check(Kind::Work, 1)?;
        id_col.push(&element.id, cx)?;
        hash_col.push(&element.hash, cx)?;
        if let Some((name, desc, tag, long_name)) = &mut identity_cols {
            let v = element.identity.as_ref();
            name.push_opt(v.and_then(|x| x.name.as_deref()), cx)?;
            desc.push_opt(v.and_then(|x| x.description.as_deref()), cx)?;
            tag.push_opt(v.and_then(|x| x.tag.as_deref()), cx)?;
            long_name.push_opt(v.and_then(|x| x.long_name.as_deref()), cx)?;
        }
        if let Some((name, predefined, user_defined, original)) = &mut class_cols {
            let v = element.class.as_ref();
            name.push_opt(v.map(|x| x.name.as_str()), cx)?;
            predefined.push_opt(v.and_then(|x| x.predefined.as_deref()), cx)?;
            user_defined.push_opt(v.and_then(|x| x.user_defined.as_deref()), cx)?;
            original.push_opt(v.map(|x| x.original.as_str()), cx)?;
        }
        if let Some(col) = &mut classification_col {
            let text = element.classification.as_deref().map(json_array_of);
            col.push_opt(text.as_deref(), cx)?;
        }
        if let Some((kind, elev, ref_elev)) = &mut spatial_cols {
            let v = element.spatial.as_ref();
            kind.push_opt(v.map(|x| x.kind.as_str()), cx)?;
            let elev_json = v.and_then(|x| x.elevation.as_ref()).map(json_of);
            elev.push_opt(elev_json.as_deref(), cx)?;
            let ref_json = v.and_then(|x| x.ref_elevation.as_ref()).map(json_of);
            ref_elev.push_opt(ref_json.as_deref(), cx)?;
        }
        if let Some((target, kind, order, refs)) = &mut parent_cols {
            let v = element.parent.as_ref();
            let of = v.and_then(|x| x.of.as_ref());
            target.push_opt(of.map(|m| m.target.as_str()), cx)?;
            kind.push_opt(of.map(|m| m.kind.name()), cx)?;
            order.push_opt(of.and_then(|m| m.order), cx)?;
            let refs_json = v.map(|x| json_strings(&x.referenced_in));
            refs.push_opt(refs_json.as_deref(), cx)?;
        }
        if let Some(col) = &mut placement_col {
            let text = element.placement.as_ref().map(json_of);
            col.push_opt(text.as_deref(), cx)?;
        }
        if let Some(col) = &mut type_of_col {
            col.push_opt(element.type_of.as_deref(), cx)?;
        }
        if let Some(col) = &mut properties_col {
            let text = element.properties.as_deref().map(json_array_of);
            col.push_opt(text.as_deref(), cx)?;
        }
        if let Some(col) = &mut quantities_col {
            let text = element.quantities.as_deref().map(json_array_of);
            col.push_opt(text.as_deref(), cx)?;
        }
        if let Some(col) = &mut material_col {
            let text = element.material.as_ref().map(json_of);
            col.push_opt(text.as_deref(), cx)?;
        }
        if let Some((voids, fills)) = &mut opening_cols {
            let v = element.opening.as_ref();
            voids.push_opt(v.and_then(|x| x.voids.as_deref()), cx)?;
            fills.push_opt(v.and_then(|x| x.fills.as_deref()), cx)?;
        }
        if let Some((w, w_unit, h, h_unit)) = &mut joinery_cols {
            let v = element.joinery.as_ref();
            let ow = v.and_then(|x| x.overall_width.as_ref());
            let oh = v.and_then(|x| x.overall_height.as_ref());
            w.push_opt(ow.map(|m| m.value), cx)?;
            let wu = ow.and_then(|m| m.unit.as_ref()).map(json_of);
            w_unit.push_opt(wu.as_deref(), cx)?;
            h.push_opt(oh.map(|m| m.value), cx)?;
            let hu = oh.and_then(|m| m.unit.as_ref()).map(json_of);
            h_unit.push_opt(hu.as_deref(), cx)?;
        }
        if let Some(col) = &mut group_col {
            let text = element.group.as_deref().map(json_strings);
            col.push_opt(text.as_deref(), cx)?;
        }
        if let Some(col) = &mut connection_col {
            let text = element.connection.as_deref().map(json_array_of);
            col.push_opt(text.as_deref(), cx)?;
        }
        if let Some((name, kind, height, height_unit, datum)) = &mut level_cols {
            let v = element.level.as_ref();
            name.push_opt(v.and_then(|x| x.name.as_deref()), cx)?;
            kind.push_opt(v.and_then(|x| x.kind.as_deref()), cx)?;
            height.push_opt(v.map(|x| x.height.value), cx)?;
            let hu = v.and_then(|x| x.height.unit.as_ref()).map(json_of);
            height_unit.push_opt(hu.as_deref(), cx)?;
            datum.push_opt(v.and_then(|x| x.datum.as_deref()), cx)?;
        }
        if let Some((kind, members)) = &mut zone_cols {
            let v = element.zone.as_ref();
            kind.push_opt(v.and_then(|x| x.kind.as_deref()), cx)?;
            let mem_json = v.map(|x| json_strings(&x.members));
            members.push_opt(mem_json.as_deref(), cx)?;
        }
        if let Some(col) = &mut style_col {
            let text = element.style.as_ref().map(json_of);
            col.push_opt(text.as_deref(), cx)?;
        }
        if let Some(col) = &mut relations_col {
            let text = element.relations.as_ref().map(json_of);
            col.push_opt(text.as_deref(), cx)?;
        }
    }

    let mut columns = Vec::new();
    columns.push(id_col.finish());
    columns.push(hash_col.finish());
    if let Some((a, b, c, d)) = identity_cols {
        columns.extend([a.finish(), b.finish(), c.finish(), d.finish()]);
    }
    if let Some((a, b, c, d)) = class_cols {
        columns.extend([a.finish(), b.finish(), c.finish(), d.finish()]);
    }
    if let Some(col) = classification_col {
        columns.push(col.finish());
    }
    if let Some((a, b, c)) = spatial_cols {
        columns.extend([a.finish(), b.finish(), c.finish()]);
    }
    if let Some((a, b, c, d)) = parent_cols {
        columns.extend([a.finish(), b.finish(), c.finish(), d.finish()]);
    }
    if let Some(col) = placement_col {
        columns.push(col.finish());
    }
    if let Some(col) = type_of_col {
        columns.push(col.finish());
    }
    if let Some(col) = properties_col {
        columns.push(col.finish());
    }
    if let Some(col) = quantities_col {
        columns.push(col.finish());
    }
    if let Some(col) = material_col {
        columns.push(col.finish());
    }
    if let Some((a, b)) = opening_cols {
        columns.extend([a.finish(), b.finish()]);
    }
    if let Some((a, b, c, d)) = joinery_cols {
        columns.extend([a.finish(), b.finish(), c.finish(), d.finish()]);
    }
    if let Some(col) = group_col {
        columns.push(col.finish());
    }
    if let Some(col) = connection_col {
        columns.push(col.finish());
    }
    if let Some((a, b, c, d, e)) = level_cols {
        columns.extend([a.finish(), b.finish(), c.finish(), d.finish(), e.finish()]);
    }
    if let Some((a, b)) = zone_cols {
        columns.extend([a.finish(), b.finish()]);
    }
    if let Some(col) = style_col {
        columns.push(col.finish());
    }
    if let Some(col) = relations_col {
        columns.push(col.finish());
    }
    Ok(Table {
        rows: elements.len(),
        columns,
    })
}

/// `pointcloud` で選んだ点を表にする。属性列は点群が持つものだけを含める
#[cfg(feature = "pointcloud")]
pub(crate) fn pointcloud(
    cloud: &zumen_pointcloud::PointCloud,
    chosen: &[u32],
    cx: &mut Cx<'_>,
) -> Result<Table, Stop> {
    let points = &cloud.points;
    let mut northing = Float64Builder::new("northing", false);
    let mut easting = Float64Builder::new("easting", false);
    let mut height = Float64Builder::new("height", false);
    let mut intensity = points
        .intensity
        .is_some()
        .then(|| UInt16Builder::new("intensity", false));
    let mut classification = points
        .classification
        .is_some()
        .then(|| UInt8Builder::new("classification", false));
    let mut color = points.color.is_some().then(|| {
        (
            UInt16Builder::new("color_r", false),
            UInt16Builder::new("color_g", false),
            UInt16Builder::new("color_b", false),
        )
    });

    let mut rows = 0_usize;
    for &raw_index in chosen {
        let at = raw_index as usize;
        let (Some(&n), Some(&e), Some(&h)) = (
            points.northing.get(at),
            points.easting.get(at),
            points.height.get(at),
        ) else {
            continue;
        };
        cx.check(Kind::Elements, 1)?;
        cx.check(Kind::Work, 1)?;
        northing.push(n, cx)?;
        easting.push(e, cx)?;
        height.push(h, cx)?;
        if let (Some(builder), Some(values)) = (&mut intensity, points.intensity.as_ref()) {
            builder.push(values.get(at).copied().unwrap_or(0), cx)?;
        }
        if let (Some(builder), Some(values)) = (&mut classification, points.classification.as_ref())
        {
            builder.push(values.get(at).copied().unwrap_or(0), cx)?;
        }
        if let (Some((r, g, b)), Some(values)) = (&mut color, points.color.as_ref()) {
            let [rv, gv, bv] = values.get(at).copied().unwrap_or([0, 0, 0]);
            r.push(rv, cx)?;
            g.push(gv, cx)?;
            b.push(bv, cx)?;
        }
        rows += 1;
    }

    let mut columns: Vec<Column> = vec![northing.finish(), easting.finish(), height.finish()];
    if let Some(col) = intensity {
        columns.push(col.finish());
    }
    if let Some(col) = classification {
        columns.push(col.finish());
    }
    if let Some((r, g, b)) = color {
        columns.extend([r.finish(), g.finish(), b.finish()]);
    }
    Ok(Table { rows, columns })
}

/// `deviation` で評価した点（`offset`〜`offset + limit`）を表にする
#[cfg(feature = "pointcloud")]
pub(crate) fn deviation(
    cloud: &zumen_pointcloud::PointCloud,
    evaluated: &[zumen_asbuilt::Evaluated],
    rules: &[zumen_asbuilt::Rule],
    start: u64,
    end: u64,
    cx: &mut Cx<'_>,
) -> Result<Table, Stop> {
    let points = &cloud.points;
    let mut index = UInt64Builder::new("index", false);
    let mut northing = Float64Builder::new("northing", false);
    let mut easting = Float64Builder::new("easting", false);
    let mut height = Float64Builder::new("height", false);
    let mut difference = Float64Builder::new("difference", false);
    let mut rule = Utf8Builder::new("rule", false);

    let mut rows = 0_usize;
    let skip = usize::try_from(start).unwrap_or(usize::MAX);
    let take = usize::try_from(end.saturating_sub(start)).unwrap_or(usize::MAX);
    for point in evaluated.iter().skip(skip).take(take) {
        let at = point.index;
        let (Some(&n), Some(&e), Some(&h), Some(found_rule)) = (
            points.northing.get(at),
            points.easting.get(at),
            points.height.get(at),
            rules.get(point.rule),
        ) else {
            continue;
        };
        cx.check(Kind::Elements, 1)?;
        cx.check(Kind::Work, 1)?;
        index.push(at as u64, cx)?;
        northing.push(n, cx)?;
        easting.push(e, cx)?;
        height.push(h, cx)?;
        difference.push(point.difference, cx)?;
        rule.push(&found_rule.id, cx)?;
        rows += 1;
    }

    Ok(Table {
        rows,
        columns: vec![
            index.finish(),
            northing.finish(),
            easting.finish(),
            height.finish(),
            difference.finish(),
            rule.finish(),
        ],
    })
}

/// `extract_tables` の 3 つの表（`tables`・`cells`・`title_block_items`）を作る（#945・#938）。
#[cfg(feature = "drawing")]
pub(crate) fn extract_tables(
    tables: &[ExtractedTable],
    title_blocks: &[ExtractedTitleBlock],
    cx: &mut Cx<'_>,
) -> Result<[Table; 3], Stop> {
    let tables_tab = {
        let mut table_index = UInt64Builder::new("table_index", false);
        let mut kind = Utf8Builder::new("kind", false);
        let mut id = Utf8Builder::new("id", true);
        let mut rows = UInt64Builder::new("rows", false);
        let mut columns = UInt64Builder::new("columns", false);
        let mut bbox_min_x = Float64Builder::new("bbox_min_x", false);
        let mut bbox_min_y = Float64Builder::new("bbox_min_y", false);
        let mut bbox_max_x = Float64Builder::new("bbox_max_x", false);
        let mut bbox_max_y = Float64Builder::new("bbox_max_y", false);
        let mut element_ids = Utf8Builder::new("element_ids", false);
        let mut sources = Utf8Builder::new("sources", false);

        for (idx, table) in tables.iter().enumerate() {
            cx.check(Kind::Elements, 1)?;
            cx.check(Kind::Work, 1)?;
            table_index.push(idx as u64, cx)?;
            kind.push(table.kind.name(), cx)?;
            id.push_opt(table.id.as_deref(), cx)?;
            rows.push(table.rows, cx)?;
            columns.push(table.columns, cx)?;
            bbox_min_x.push(table.bbox.min_x, cx)?;
            bbox_min_y.push(table.bbox.min_y, cx)?;
            bbox_max_x.push(table.bbox.max_x, cx)?;
            bbox_max_y.push(table.bbox.max_y, cx)?;
            let ids_json = json_strings(&table.element_ids);
            element_ids.push(&ids_json, cx)?;
            let src_json = json_array_of(&table.sources);
            sources.push(&src_json, cx)?;
        }

        Table {
            rows: tables.len(),
            columns: vec![
                table_index.finish(),
                kind.finish(),
                id.finish(),
                rows.finish(),
                columns.finish(),
                bbox_min_x.finish(),
                bbox_min_y.finish(),
                bbox_max_x.finish(),
                bbox_max_y.finish(),
                element_ids.finish(),
                sources.finish(),
            ],
        }
    };

    let cells_tab = {
        let mut table_index = UInt64Builder::new("table_index", false);
        let mut table_kind = Utf8Builder::new("table_kind", false);
        let mut table_id = Utf8Builder::new("table_id", true);
        let mut row = UInt64Builder::new("row", false);
        let mut column = UInt64Builder::new("column", false);
        let mut row_span = UInt64Builder::new("row_span", false);
        let mut col_span = UInt64Builder::new("col_span", false);
        let mut text = Utf8Builder::new("text", false);
        let mut symbol = Utf8Builder::new("symbol", true);
        let mut bbox_min_x = Float64Builder::new("bbox_min_x", false);
        let mut bbox_min_y = Float64Builder::new("bbox_min_y", false);
        let mut bbox_max_x = Float64Builder::new("bbox_max_x", false);
        let mut bbox_max_y = Float64Builder::new("bbox_max_y", false);
        let mut text_element_ids = Utf8Builder::new("text_element_ids", false);
        let mut border_element_ids = Utf8Builder::new("border_element_ids", false);
        let mut sources = Utf8Builder::new("sources", false);

        let mut total_rows = 0_usize;
        for (idx, table) in tables.iter().enumerate() {
            for cell in &table.cells {
                cx.check(Kind::Elements, 1)?;
                cx.check(Kind::Work, 1)?;
                table_index.push(idx as u64, cx)?;
                table_kind.push(table.kind.name(), cx)?;
                table_id.push_opt(table.id.as_deref(), cx)?;
                row.push(cell.row, cx)?;
                column.push(cell.column, cx)?;
                row_span.push(cell.row_span, cx)?;
                col_span.push(cell.col_span, cx)?;
                text.push(&cell.text, cx)?;
                symbol.push_opt(cell.symbol.as_deref(), cx)?;
                bbox_min_x.push(cell.bbox.min_x, cx)?;
                bbox_min_y.push(cell.bbox.min_y, cx)?;
                bbox_max_x.push(cell.bbox.max_x, cx)?;
                bbox_max_y.push(cell.bbox.max_y, cx)?;
                let text_ids_json = json_strings(&cell.text_element_ids);
                text_element_ids.push(&text_ids_json, cx)?;
                let border_ids_json = json_strings(&cell.border_element_ids);
                border_element_ids.push(&border_ids_json, cx)?;
                let src_json = json_array_of(&cell.sources);
                sources.push(&src_json, cx)?;
                total_rows += 1;
            }
        }

        Table {
            rows: total_rows,
            columns: vec![
                table_index.finish(),
                table_kind.finish(),
                table_id.finish(),
                row.finish(),
                column.finish(),
                row_span.finish(),
                col_span.finish(),
                text.finish(),
                symbol.finish(),
                bbox_min_x.finish(),
                bbox_min_y.finish(),
                bbox_max_x.finish(),
                bbox_max_y.finish(),
                text_element_ids.finish(),
                border_element_ids.finish(),
                sources.finish(),
            ],
        }
    };

    let title_block_items_tab = {
        let mut title_block_index = UInt64Builder::new("title_block_index", false);
        let mut title_block_kind = Utf8Builder::new("title_block_kind", false);
        let mut title_block_id = Utf8Builder::new("title_block_id", true);
        let mut symbol_name = Utf8Builder::new("symbol_name", true);
        let mut table_index = UInt64Builder::new("table_index", true);
        let mut anchor = Utf8Builder::new("anchor", true);
        let mut key = Utf8Builder::new("key", true);
        let mut label = Utf8Builder::new("label", false);
        let mut prompt = Utf8Builder::new("prompt", true);
        let mut value = Utf8Builder::new("value", false);
        let mut hidden = BoolBuilder::new("hidden", true);
        let mut bbox_min_x = Float64Builder::new("bbox_min_x", true);
        let mut bbox_min_y = Float64Builder::new("bbox_min_y", true);
        let mut bbox_max_x = Float64Builder::new("bbox_max_x", true);
        let mut bbox_max_y = Float64Builder::new("bbox_max_y", true);
        let mut label_element_ids = Utf8Builder::new("label_element_ids", false);
        let mut value_element_ids = Utf8Builder::new("value_element_ids", false);
        let mut sources = Utf8Builder::new("sources", false);

        let mut total_rows = 0_usize;
        for (tb_idx, tb) in title_blocks.iter().enumerate() {
            for item in &tb.items {
                cx.check(Kind::Elements, 1)?;
                cx.check(Kind::Work, 1)?;
                title_block_index.push(tb_idx as u64, cx)?;
                title_block_kind.push(tb.kind.name(), cx)?;
                title_block_id.push_opt(tb.id.as_deref(), cx)?;
                symbol_name.push_opt(tb.symbol_name.as_deref(), cx)?;
                table_index.push_opt(tb.table_index, cx)?;
                anchor.push_opt(tb.anchor.map(|a| a.name()), cx)?;
                key.push_opt(item.key.as_deref(), cx)?;
                label.push(&item.label, cx)?;
                prompt.push_opt(item.prompt.as_deref(), cx)?;
                value.push(&item.value, cx)?;
                hidden.push_opt(item.hidden, cx)?;
                let b = item.bbox.as_ref();
                bbox_min_x.push_opt(b.map(|e| e.min_x), cx)?;
                bbox_min_y.push_opt(b.map(|e| e.min_y), cx)?;
                bbox_max_x.push_opt(b.map(|e| e.max_x), cx)?;
                bbox_max_y.push_opt(b.map(|e| e.max_y), cx)?;
                let label_ids_json = json_strings(&item.label_element_ids);
                label_element_ids.push(&label_ids_json, cx)?;
                let value_ids_json = json_strings(&item.value_element_ids);
                value_element_ids.push(&value_ids_json, cx)?;
                let src_json = json_array_of(&item.sources);
                sources.push(&src_json, cx)?;
                total_rows += 1;
            }
        }

        Table {
            rows: total_rows,
            columns: vec![
                title_block_index.finish(),
                title_block_kind.finish(),
                title_block_id.finish(),
                symbol_name.finish(),
                table_index.finish(),
                anchor.finish(),
                key.finish(),
                label.finish(),
                prompt.finish(),
                value.finish(),
                hidden.finish(),
                bbox_min_x.finish(),
                bbox_min_y.finish(),
                bbox_max_x.finish(),
                bbox_max_y.finish(),
                label_element_ids.finish(),
                value_element_ids.finish(),
                sources.finish(),
            ],
        }
    };

    Ok([tables_tab, cells_tab, title_block_items_tab])
}
