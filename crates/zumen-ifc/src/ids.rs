//! IDS の照合に、建物モデルにない IFC の属性を、渡した EXPRESS の名前で L1 から引いて渡す（決定 0217）。

use core::cell::{Cell, RefCell};

use zumen_base::Kind;
use zumen_building::{Building, ElementRef, Literal, Measured, Unit};
use zumen_ids::{AttributeValue, Lookup, Missing};
use zumen_sdk::{Cx, Stop};

use crate::building::MEASURES;
use crate::express::{Base, Layouts};
use crate::{Express, IfcFile, Value};

/// 建物モデルに写さないプロパティ・数量・既定プロパティセットと、材料の分類・組の名前の有無。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MissingFlags {
    pub property_kinds: bool,
    pub material_names: bool,
}

/// ファイル内に建物モデルへ写さないプロパティ種別や材料の分類・組の名前があるかを調べる。
pub(crate) fn scan_missing(file: &IfcFile) -> MissingFlags {
    let mut flags = MissingFlags::default();
    for record in file.records() {
        if record.id().is_none() {
            continue;
        }
        let kind = file.kind(record);
        if !flags.property_kinds && is_unlifted_property_kind(kind) {
            flags.property_kinds = true;
        }
        if !flags.material_names && has_unlifted_material_name(kind, record) {
            flags.material_names = true;
        }
        if flags.property_kinds && flags.material_names {
            break;
        }
    }
    flags
}

fn is_unlifted_property_kind(kind: &[u8]) -> bool {
    const UNLIFTED: &[&[u8]] = &[
        b"IFCPROPERTYBOUNDEDVALUE",
        b"IFCPROPERTYTABLEVALUE",
        b"IFCPROPERTYREFERENCEVALUE",
        b"IFCCOMPLEXPROPERTY",
        b"IFCPHYSICALCOMPLEXQUANTITY",
        b"IFCQUANTITYNUMBER",
        b"IFCPERMEABLECOVERINGPROPERTIES",
        b"IFCREINFORCEMENTDEFINITIONPROPERTIES",
        b"IFCELECTRICALBASEPROPERTIES",
        b"IFCENERGYPROPERTIES",
        b"IFCFLUIDFLOWPROPERTIES",
        b"IFCSERVICELIFEFACTOR",
        b"IFCSOUNDPROPERTIES",
        b"IFCSOUNDVALUE",
        b"IFCSPACETHERMALLOADPROPERTIES",
    ];
    UNLIFTED.iter().any(|u| kind.eq_ignore_ascii_case(u))
}

fn has_unlifted_material_name(kind: &[u8], record: &crate::Record) -> bool {
    let [part] = record.parts() else {
        return false;
    };
    let non_null = |index: usize| {
        part.args()
            .get(index)
            .is_some_and(|v| !matches!(v, Value::Null | Value::Derived))
    };
    if kind.eq_ignore_ascii_case(b"IFCMATERIAL") {
        non_null(2) // Category (IFC4/4.3)
    } else if kind.eq_ignore_ascii_case(b"IFCMATERIALLAYERSET") {
        non_null(1) // LayerSetName
    } else if kind.eq_ignore_ascii_case(b"IFCMATERIALLAYER") {
        non_null(5) // Category (IFC4/4.3)
    } else if kind.eq_ignore_ascii_case(b"IFCMATERIALCONSTITUENTSET") {
        non_null(0) // Name
    } else if kind.eq_ignore_ascii_case(b"IFCMATERIALCONSTITUENT") {
        non_null(4) // Category
    } else if kind.eq_ignore_ascii_case(b"IFCMATERIALPROFILESET") {
        non_null(0) // Name
    } else if kind.eq_ignore_ascii_case(b"IFCMATERIALPROFILE") {
        non_null(5) // Category
    } else {
        kind.eq_ignore_ascii_case(b"IFCMATERIALLAYERWITHOFFSETS")
            || kind.eq_ignore_ascii_case(b"IFCMATERIALPROFILEWITHOFFSETS")
            || kind.eq_ignore_ascii_case(b"IFCMATERIALPROFILESETUSAGE")
            || kind.eq_ignore_ascii_case(b"IFCMATERIALPROFILESETUSAGETAPERING")
    }
}

/// IFC から作った建物モデルを IDS で照合するときの、[`Lookup`]。
///
/// IFC からの変換が建物モデルに写さない値（材料の分類と組の名前、単一・列・列挙でないプロパティ。決定 0215）が
/// ファイル内にあるときだけ持たないと示す。EXPRESS を渡せば、要素のインスタンスのすべての明示の属性を、EXPRESS の属性の名前で返す。
///
/// 実体の属性の並びは、初めて使うときに作って覚え、要素ごとに作り直さない。覚えるのは、属性の数の合う要素があった
/// 実体の並びだけにする。並びを作る手順と、属性を引くたびの手間は、照合の予算の work で数える（#672）。
#[derive(Clone, Debug)]
pub struct IdsLookup<'a> {
    file: &'a IfcFile,
    /// EXPRESS の実体ごとの属性の数と並び。照合は `&self` で呼ばれるので、内側で覚える
    layouts: Option<RefCell<Layouts<'a>>>,
    /// ファイル内に未変換のプロパティ種別・材料名があるか（初回参照時に走査して覚える）
    missing: Cell<Option<MissingFlags>>,
}

impl<'a> IdsLookup<'a> {
    /// 建物モデルを作った IFC と、属性の名前を引く EXPRESS
    pub fn new(file: &'a IfcFile, schema: Option<&'a Express>) -> Self {
        Self {
            file,
            layouts: schema.map(|schema| RefCell::new(Layouts::new(schema))),
            missing: Cell::new(None),
        }
    }
}

pub(crate) fn attributes_from_record_slice(
    layouts: &RefCell<Layouts<'_>>,
    building: &Building,
    record: &crate::Record,
    base: usize,
    slice: &[u8],
    shift_jis: bool,
    cx: &mut Cx,
) -> Result<Option<Vec<(String, AttributeValue)>>, Stop> {
    attributes_from_text_slice(
        layouts,
        building,
        record,
        TextSlice {
            base,
            slice,
            shift_jis,
        },
        cx,
    )
}

#[derive(Clone, Copy)]
struct TextSlice<'a> {
    base: usize,
    slice: &'a [u8],
    shift_jis: bool,
}

fn attributes_from_text_slice(
    layouts: &RefCell<Layouts<'_>>,
    building: &Building,
    record: &crate::Record,
    text: TextSlice<'_>,
    cx: &mut Cx,
) -> Result<Option<Vec<(String, AttributeValue)>>, Stop> {
    // 複合のインスタンスは、属性の名前が部分ごとに分かれる。まだ引かない
    let [part] = record.parts() else {
        return Ok(None);
    };
    let kind =
        String::from_utf8_lossy(slice_at(text.base, text.slice, part.name())).to_ascii_uppercase();
    // 並びは実体ごとに 1 度だけ作り、作る手順をチェックと同じく work で数える
    let (schema, slots) = {
        let Ok(mut layouts) = layouts.try_borrow_mut() else {
            return Ok(None);
        };
        let schema = layouts.schema();
        let Some(entity) = schema.entity_named(&kind) else {
            return Ok(None);
        };
        let mut tick = |n: u64| cx.check(Kind::Work, n);
        if layouts.count(entity, &mut tick)? != part.args().len() {
            return Ok(None);
        }
        (schema, layouts.slots(entity, &mut tick)?)
    };
    // 照合は、要素と属性の facet ごとに呼ぶ。呼ぶたびに、値を読む手間をインスタンスのバイトの数で、名前を写す手間を
    // 属性の名前の長さで数える（#672）
    cx.check(Kind::Work, record.span().len() as u64)?;
    let mut list = Vec::new();
    for (slot, value) in slots
        .iter()
        .zip(part.args())
        .filter(|(slot, _)| !slot.is_derived())
    {
        let name = slot.written();
        cx.check(Kind::Work, name.len() as u64)?;
        let value = typed_from_slice(
            building,
            schema.type_name(slot),
            schema.base(slot),
            value,
            text,
            cx,
        )?;
        list.push((name.to_owned(), value));
    }
    Ok(Some(list))
}

fn slice_at(base: usize, slice: &[u8], range: core::ops::Range<usize>) -> &[u8] {
    let Some(start) = range.start.checked_sub(base) else {
        return &[];
    };
    let Some(end) = range.end.checked_sub(base) else {
        return &[];
    };
    slice.get(start..end).unwrap_or_default()
}

/// 値を変換する。値を読む手間は、呼ぶ側がインスタンスのバイトの数で数えてある。量の値の単位を引く手間は、ここで
/// 数える
fn typed_from_slice(
    building: &Building,
    type_name: Option<&str>,
    base_kind: Base,
    value: &Value,
    text: TextSlice<'_>,
    cx: &mut Cx,
) -> Result<AttributeValue, Stop> {
    let bytes = |range: &core::ops::Range<usize>| slice_at(text.base, text.slice, range.clone());
    Ok(match value {
        Value::Null | Value::Derived => AttributeValue::Null,
        Value::Ref(_) => AttributeValue::Reference,
        Value::Enum(range) => {
            let name = String::from_utf8_lossy(bytes(range)).to_ascii_uppercase();
            let boolean = base_kind == Base::Boolean || type_name == Some("IFCBOOLEAN");
            let logical = base_kind == Base::Logical || type_name == Some("IFCLOGICAL");
            AttributeValue::Literal(match name.as_str() {
                "T" if boolean => Literal::Boolean(true),
                "F" if boolean => Literal::Boolean(false),
                "T" if logical => Literal::Logical(Some(true)),
                "F" if logical => Literal::Logical(Some(false)),
                "U" if logical => Literal::Logical(None),
                _ => Literal::Enumeration(name),
            })
        }
        Value::Text { raw, .. } => AttributeValue::Literal(Literal::Text(
            crate::text::decode(bytes(raw), text.shift_jis).text,
        )),
        Value::Number(range) => {
            let Ok(text) = core::str::from_utf8(bytes(range)) else {
                return Ok(AttributeValue::Reference);
            };
            let integer = match base_kind {
                Base::Integer => true,
                Base::Real => false,
                _ => !text.contains(['.', 'E', 'e']),
            };
            if integer && let Ok(i) = text.parse::<i64>() {
                return Ok(AttributeValue::Literal(Literal::Integer(i)));
            }
            let Ok(x) = text.parse::<f64>() else {
                return Ok(AttributeValue::Reference);
            };
            let unit_kind = type_name.and_then(|name| {
                MEASURES
                    .iter()
                    .find(|(measure, _)| measure.eq_ignore_ascii_case(name))
                    .and_then(|(_, unit)| *unit)
            });
            match unit_kind {
                Some(kind) => AttributeValue::Measured(Measured {
                    value: x,
                    unit: unit(building, kind, cx)?,
                }),
                None => AttributeValue::Literal(Literal::Real(x)),
            }
        }
        Value::Typed(part) => {
            let name = String::from_utf8_lossy(slice_at(text.base, text.slice, part.name()))
                .to_ascii_uppercase();
            match part.args() {
                [inner] => typed_from_slice(building, Some(&name), Base::Other, inner, text, cx)?,
                _ => AttributeValue::Reference,
            }
        }
        Value::List(items) => {
            let mut literals = Vec::with_capacity(items.len());
            for item in items {
                match typed_from_slice(building, type_name, base_kind, item, text, cx)? {
                    AttributeValue::Literal(literal) => literals.push(literal),
                    AttributeValue::Measured(measured) => {
                        literals.push(Literal::Real(measured.value))
                    }
                    _ => return Ok(AttributeValue::Reference),
                }
            }
            AttributeValue::Literal(Literal::List(literals))
        }
        _ => AttributeValue::Reference,
    })
}

/// 文書の単位の割り当てから、種類 `kind` の単位。前から探した単位の数と、写す単位の文字の数を work で数える（#672）
fn unit(building: &Building, kind: &str, cx: &mut Cx) -> Result<Option<Unit>, Stop> {
    let units = &building.document.units;
    let found = units.iter().position(|unit| unit.kind == kind);
    let unit = found.and_then(|at| units.get(at));
    let size = unit.map_or(0, |unit| {
        unit.kind.len() + unit.name.len() + unit.prefix.as_ref().map_or(0, String::len)
    });
    let searched = found.map_or(units.len(), |at| at + 1);
    cx.check(Kind::Work, (searched + size) as u64)?;
    Ok(unit.cloned())
}

impl Lookup for IdsLookup<'_> {
    fn missing(&self, what: Missing) -> bool {
        let flags = self.missing.get().unwrap_or_else(|| {
            let scanned = scan_missing(self.file);
            self.missing.set(Some(scanned));
            scanned
        });
        match what {
            Missing::PropertyKinds => flags.property_kinds,
            Missing::MaterialNames => flags.material_names,
            _ => false,
        }
    }

    fn attributes(
        &self,
        building: &Building,
        element: ElementRef,
        cx: &mut Cx,
    ) -> Result<Option<Vec<(String, AttributeValue)>>, Stop> {
        let Some(layouts) = self.layouts.as_ref() else {
            return Ok(None);
        };
        let Some(record) = building
            .element(element)
            .and_then(|element| element.source().instance)
            .and_then(|instance| self.file.instance(instance))
        else {
            return Ok(None);
        };
        attributes_from_text_slice(
            layouts,
            building,
            record,
            TextSlice {
                base: 0,
                slice: self.file.source(),
                shift_jis: self.file.shift_jis(),
            },
            cx,
        )
    }
}

#[cfg(test)]
mod tests {
    use zumen_base::{Budget, CancelToken, Diagnostics, Limits};
    use zumen_sdk::{Codec, Cx, Lift};

    use super::*;
    use crate::Ifc;

    /// 要素の属性の並びは、実体ごとに 1 度だけ作って覚え、要素ごとに作り直さない。属性の数の合わない実体は、数だけを
    /// 覚えて並びを覚えない（#672）
    #[test]
    fn remembers_the_slots_once_per_entity() {
        let express = "SCHEMA IFC4;\nTYPE IfcLabel = STRING; END_TYPE;\nTYPE IfcReal = REAL; END_TYPE;\n\
            ENTITY IfcRoot ABSTRACT;\n  GlobalId : IfcLabel;\n  OwnerHistory : OPTIONAL IfcRoot;\n  \
            Name : OPTIONAL IfcLabel;\n  Description : OPTIONAL IfcLabel;\nEND_ENTITY;\n\
            ENTITY IfcProject SUBTYPE OF (IfcRoot);\n  A, B, C, D, E : OPTIONAL IfcLabel;\nEND_ENTITY;\n\
            ENTITY IfcDoor SUBTYPE OF (IfcRoot);\n  F, G, H, Tag : OPTIONAL IfcLabel;\n  \
            OverallHeight : OPTIONAL IfcReal;\n  I, J, K, L : OPTIONAL IfcLabel;\nEND_ENTITY;\n\
            ENTITY IfcWall SUBTYPE OF (IfcRoot);\n  ObjectType : OPTIONAL IfcLabel;\nEND_ENTITY;\n\
            END_SCHEMA;\n";
        let ifc = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n\
            FILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n\
            #1=IFCPROJECT('0000000000000000000001',$,'Project',$,$,$,$,$,#10);\n\
            #10=IFCUNITASSIGNMENT((#11));\n#11=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n\
            #80=IFCDOOR('0000000000000000000080',$,'Door',$,$,$,$,'D-1',2100.,$,.DOOR.,$,$);\n\
            #81=IFCDOOR('0000000000000000000081',$,'Door',$,$,$,$,'D-2',2000.,$,.DOOR.,$,$);\n\
            #90=IFCWALL('0000000000000000000090',$,'Wall',$,$,$,$,$,$);\nENDSEC;\nEND-ISO-10303-21;\n";
        let mut budget = Budget::new(Limits::default());
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        let schema = Express::read(express.as_bytes(), &mut cx).unwrap();
        let file = Ifc::read(ifc.as_bytes(), &mut cx).unwrap();
        let building: Building = file.lift(&mut cx).unwrap();
        let lookup = IdsLookup::new(&file, Some(&schema));
        let mut tags = Vec::new();
        for _ in 0..2 {
            tags.clear();
            for index in 0..building.elements().len() {
                let attributes = lookup
                    .attributes(&building, ElementRef(index as u32), &mut cx)
                    .unwrap();
                let tag = attributes.and_then(|list| {
                    list.into_iter()
                        .find(|(name, _)| name == "Tag")
                        .map(|(_, value)| value)
                });
                tags.push(tag);
            }
            // 属性の数は IfcRoot・IfcProject・IfcDoor・IfcWall、並びは数の合う IfcProject と IfcDoor だけ
            let remembered = lookup.layouts.as_ref().unwrap().borrow().remembered();
            assert_eq!(remembered, (4, 2));
        }
        let text = |tag: &str| AttributeValue::Literal(Literal::Text(tag.to_owned()));
        assert!(tags.contains(&Some(text("D-1"))));
        assert!(tags.contains(&Some(text("D-2"))));
    }
}
