//! 交換標準 1.8 §4-3 の TIN・縦断・横断の座標だけを元の XML 上で変更する。

use crate::{LandXmlFile, NAMESPACE};
use zumen_base::{Cx, Diagnostic, Error, Kind, Ref, Stop, codes};
use zumen_xml::{Document, Edit, Element};

/// 元のファイルで変更できる点。座標の並びは交換標準のまま。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoordinateKind {
    /// 北・東・標高
    Tin,
    /// 累加距離・標高
    Pvi,
    /// 横断の離れ・高さ
    CrossSection,
}

impl CoordinateKind {
    /// 同名の拡張要素を拾わず、根までの経路で判定する。
    pub fn at(doc: &Document, element: &Element, cx: &mut Cx<'_>) -> Result<Option<Self>, Stop> {
        let (kind, path): (_, &[&[u8]]) = match doc.parsed_local_name(element.name()) {
            b"P" => (
                Self::Tin,
                &[
                    b"P",
                    b"Pnts",
                    b"Definition",
                    b"Surface",
                    b"Surfaces",
                    b"LandXML",
                ],
            ),
            b"PVI" => (
                Self::Pvi,
                &[
                    b"PVI",
                    b"ProfAlign",
                    b"Profile",
                    b"Alignment",
                    b"Alignments",
                    b"LandXML",
                ],
            ),
            b"CrossSectPnt" => (
                Self::CrossSection,
                &[
                    b"CrossSectPnt",
                    b"DesignCrossSectSurf",
                    b"CrossSect",
                    b"CrossSects",
                    b"Alignment",
                    b"Alignments",
                    b"LandXML",
                ],
            ),
            _ => return Ok(None),
        };
        if !doc.has_path(element, NAMESPACE, path, cx)? {
            return Ok(None);
        }
        if kind == Self::Tin {
            let Some(definition) = element
                .parent()
                .and_then(|p| doc.element(p))
                .and_then(Element::parent)
                .and_then(|p| doc.element(p))
            else {
                return Ok(None);
            };
            if doc
                .plain_attribute_value(definition, b"surfType", cx)?
                .as_deref()
                != Some("TIN")
            {
                return Ok(None);
            }
        }
        if kind == Self::CrossSection
            && doc
                .plain_attribute_value(element, b"dataFormat", cx)?
                .as_deref()
                .is_some_and(|f| !matches!(f.trim(), "" | "Offset Elevation" | "OffsetElevation"))
        {
            return Ok(None);
        }
        Ok(Some(kind))
    }

    /// 運用ガイドライン §5.4 の桁数（累加距離は小数 4 桁、距離・高さは 3 桁）。
    pub fn places(self) -> &'static [usize] {
        match self {
            Self::Tin => &[3, 3, 3],
            Self::Pvi => &[4, 3],
            Self::CrossSection => &[3, 3],
        }
    }
}

/// 座標の変更。元の要素の開始バイト位置で参照する。
pub struct CoordinateEdit<'a> {
    /// 開始タグの `<` の元のバイト位置。
    pub start: u64,
    /// その種類に定めた順の値。
    pub coordinates: &'a [f64],
}

fn reject(cx: &mut Cx<'_>, field: &str, at: Ref) -> Error {
    cx.report(
        Diagnostic::new(codes::LANDXML_EDIT_INVALID)
            .with("field", field)
            .at(at),
    );
    Error::Rejected
}

/// Project の無名 Feature が示す唯一の applicationCriterion を確かめる。
fn edition(doc: &Document, cx: &mut Cx<'_>) -> Result<bool, Stop> {
    let Some(root) = doc.element(doc.root()) else {
        return Ok(false);
    };
    if !doc.is_checked(root.name(), NAMESPACE, b"LandXML", cx)?
        || doc.plain_attribute_value(root, b"version", cx)?.as_deref() != Some("1.2")
    {
        return Ok(false);
    }
    let mut count = 0;
    for element in doc.elements() {
        cx.check(Kind::Work, 1)?;
        if doc.has_path(
            element,
            NAMESPACE,
            &[b"Property", b"Feature", b"Project", b"LandXML"],
            cx,
        )? {
            let Some(feature) = element.parent().and_then(|p| doc.element(p)) else {
                continue;
            };
            if doc.plain_attribute_value(feature, b"name", cx)?.is_none()
                && doc.plain_attribute_value(element, b"label", cx)?.as_deref()
                    == Some("applicationCriterion")
            {
                if doc.plain_attribute_value(element, b"value", cx)?.as_deref()
                    != Some("MlitLandXmlVer.1.8")
                {
                    return Ok(false);
                }
                count += 1;
            }
        }
    }
    Ok(count == 1)
}

/// すべての参照と座標を原本で照らし、指定した点だけを書き換えたファイルを返す。
pub fn edit_coordinates(
    file: &LandXmlFile,
    edits: &[CoordinateEdit<'_>],
    cx: &mut Cx<'_>,
) -> Result<Vec<u8>, Error> {
    let doc = file.document();
    if !edition(doc, cx)? {
        return Err(reject(cx, "applicationCriterion", Ref::default()));
    }
    cx.check(Kind::DecodedBytes, (edits.len() as u64).saturating_mul(128))?;
    let mut replacements = Vec::with_capacity(edits.len());
    for edit in edits {
        cx.check(Kind::Work, 65)?;
        let i = doc
            .elements()
            .binary_search_by_key(&edit.start, |e| e.span().start as u64)
            .map_err(|_| reject(cx, "start", Ref::default()))?;
        let element = doc
            .element(i)
            .ok_or_else(|| reject(cx, "start", Ref::default()))?;
        let at = Ref::at_bytes(edit.start, element.span().end as u64);
        let kind = CoordinateKind::at(doc, element, cx)?
            .ok_or_else(|| reject(cx, "element", at.clone()))?;
        if edit.coordinates.len() != kind.places().len() {
            return Err(reject(cx, "coordinates", at));
        }
        let mut value = String::new();
        for (&coord, &places) in edit.coordinates.iter().zip(kind.places()) {
            // f64 の整数部は最大 309 桁。書き込みと十進での読み直しを先に数える。
            cx.check(Kind::Work, 320)?;
            cx.check(Kind::DecodedBytes, 960)?;
            let number = format!("{coord:.places$}");
            if !coord.is_finite() || number.parse::<f64>().ok() != Some(coord) {
                return Err(reject(cx, "precision", at));
            }
            if !value.is_empty() {
                value.push(' ');
            }
            value.push_str(number.trim_end_matches('0').trim_end_matches('.'));
        }
        replacements.push((i as u64, value));
    }
    let edits: Vec<_> = replacements
        .iter()
        .map(|(i, value)| Edit::SetText { element: *i, value })
        .collect();
    zumen_xml::write(doc, &edits, cx)
}
