//! J-LandXML Ver.1.8 4-3 の新規文書。すべての座標は北・東・高さ、距離はメートル。
use zumen_base::{Cx, Kind, Ref};
use zumen_civil::*;
use zumen_crs::{Crs, HeightDatum, Realization};
use zumen_sdk::{
    Error,
    conversion::{ConversionFidelity, ConversionReport, Report, note},
};

mod alignment;

/// 元の土木モデルにない成果品の情報。実行環境の時計は使わない。
pub struct Project<'a> {
    /// プロジェクト名
    pub name: &'a str,
    /// 事業段階
    pub phase: &'a str,
    /// 作成日（YYYY-MM-DD）
    pub date: &'a str,
    /// 作成時刻（HH:MM:SS、末尾の Z は任意）
    pub time: &'a str,
}

impl Project<'_> {
    /// 設定の検査。呼び出し側が該当する JSON Pointer で知らせる。
    pub fn invalid_field(&self) -> Option<&'static str> {
        if self.name.trim().is_empty() || !self.name.chars().all(xml_char) {
            return Some("project");
        }
        if self.phase.trim().is_empty() || !self.phase.chars().all(xml_char) {
            return Some("project_phase");
        }
        let num = |s: &str, a, b| {
            s.get(a..b)
                .filter(|v| v.bytes().all(|c| c.is_ascii_digit()))
                .and_then(|v| v.parse::<u32>().ok())
        };
        let d = self.date;
        let year = num(d, 0, 4).unwrap_or(0);
        let month = num(d, 5, 7).unwrap_or(0);
        let days = match month {
            2 if year.is_multiple_of(4)
                && (!year.is_multiple_of(100) || year.is_multiple_of(400)) =>
            {
                29
            }
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            _ => 0,
        };
        if d.len() != 10
            || d.get(4..5) != Some("-")
            || d.get(7..8) != Some("-")
            || year == 0
            || !num(d, 8, 10).is_some_and(|v| (1..=days).contains(&v))
        {
            return Some("date");
        }
        let t = self.time.strip_suffix('Z').unwrap_or(self.time);
        if t.len() != 8
            || t.get(2..3) != Some(":")
            || t.get(5..6) != Some(":")
            || num(t, 0, 2).unwrap_or(24) > 23
            || num(t, 3, 5).unwrap_or(60) > 59
            || num(t, 6, 8).unwrap_or(60) > 59
        {
            return Some("time");
        }
        None
    }
}

fn xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')
}

/// 新規文書のバイト列と見積もり。
pub struct Output {
    /// UTF-8 で書いたファイル
    pub bytes: Vec<u8>,
    /// 書き出した領域の要素数
    pub elements: u64,
    /// 元の項目ごとの結果
    pub report: ConversionReport,
}

struct Writer<'a, 'b> {
    text: String,
    report: Report,
    elements: u64,
    reserved_codes: std::collections::BTreeSet<u64>,
    next_code: u64,
    cx: &'a mut Cx<'b>,
}

type Result<T = ()> = std::result::Result<T, Error>;

impl Writer<'_, '_> {
    /// 4-3-42。同じコードは断面をまたいで同じ点を指す。既存のコードを予約してから欠落分を採番する。
    fn reserve_point_codes(&mut self, model: &CivilModel) -> Result {
        for a in &model.alignments {
            self.cx.check(Kind::Work, 1)?;
            for section in &a.cross_sections {
                self.cx.check(Kind::Work, 1)?;
                for line in &section.lines {
                    self.cx.check(Kind::Work, 1)?;
                    for code in &line.point_codes {
                        self.cx
                            .check(Kind::Work, code.as_ref().map_or(1, |s| s.len() as u64 + 1))?;
                        if let Some(n) = code
                            .as_deref()
                            .and_then(|s| s.strip_prefix("zumen-"))
                            .and_then(|v| v.parse::<u64>().ok())
                        {
                            self.cx.check(
                                Kind::Work,
                                u64::from(self.reserved_codes.len().saturating_add(1).ilog2()) + 1,
                            )?;
                            self.cx.check(Kind::DecodedBytes, 64)?;
                            self.reserved_codes.insert(n);
                        }
                    }
                }
            }
        }
        Ok(())
    }
    fn generated_code(&mut self, source: &Ref) -> Result {
        loop {
            self.cx.check(
                Kind::Work,
                u64::from(self.reserved_codes.len().saturating_add(1).ilog2()) + 1,
            )?;
            self.next_code = self.next_code.checked_add(1).ok_or(Error::Invalid)?;
            if !self.reserved_codes.contains(&self.next_code) {
                break;
            }
        }
        self.attr("code", &format!("zumen-{}", self.next_code))?;
        self.report.record(
            "cross_section_point_code",
            ConversionFidelity::Approximated,
            source,
            0,
            self.cx,
        )?;
        self.cx.check(
            Kind::DecodedBytes,
            256 + (source.id().map_or(0, str::len) as u64),
        )?;
        self.cx.report(
            zumen_base::Diagnostic::new(zumen_base::codes::LANDXML_CROSS_SECTION_CODE_ASSUMED)
                .at(source.clone()),
        );
        Ok(())
    }

    fn raw(&mut self, s: &str) -> Result {
        self.cx.check(Kind::Work, s.len() as u64)?;
        self.cx.check(Kind::DecodedBytes, s.len() as u64)?;
        self.text.push_str(s);
        Ok(())
    }
    fn attr(&mut self, key: &str, value: &str) -> Result {
        self.raw(" ")?;
        self.raw(key)?;
        self.raw("=\"")?;
        self.cx.check(Kind::Work, value.len() as u64)?;
        let mut begin = 0;
        for (i, c) in value.char_indices() {
            let escaped = match c {
                '&' => "&amp;",
                '<' => "&lt;",
                '>' => "&gt;",
                '"' => "&quot;",
                '\r' => "&#13;",
                '\n' => "&#10;",
                '\t' => "&#9;",
                _ if xml_char(c) => continue,
                _ => return Err(Error::Rejected),
            };
            self.raw(value.get(begin..i).ok_or(Error::Invalid)?)?;
            self.raw(escaped)?;
            begin = i + c.len_utf8();
        }
        self.raw(value.get(begin..).ok_or(Error::Invalid)?)?;
        self.raw("\"")
    }
    fn opt(&mut self, key: &str, value: Option<&str>) -> Result {
        if let Some(v) = value {
            self.attr(key, v)?;
        }
        Ok(())
    }
    fn n(&mut self, v: f64) -> Result {
        if !v.is_finite() {
            return Err(Error::Rejected);
        }
        self.raw(&v.to_string())
    }
    fn number(&mut self, k: &str, v: f64) -> Result {
        self.raw(" ")?;
        self.raw(k)?;
        self.raw("=\"")?;
        self.n(v)?;
        self.raw("\"")
    }
    fn coords(&mut self, values: &[f64]) -> Result {
        for (i, &v) in values.iter().enumerate() {
            if i != 0 {
                self.raw(" ")?;
            }
            self.n(v)?;
        }
        Ok(())
    }
    fn feature(&mut self, name: Option<&str>, label: &str, value: &str) -> Result {
        self.raw("<Feature")?;
        self.opt("name", name)?;
        self.raw("><Property")?;
        self.attr("label", label)?;
        self.attr("value", value)?;
        self.raw("/></Feature>")
    }
    fn item(&mut self, kind: &'static str, at: &Ref) -> Result {
        self.cx.check(Kind::Elements, 1)?;
        self.elements += 1;
        self.report
            .record(kind, ConversionFidelity::Native, at, 1, self.cx)
    }
    fn drop_item(&mut self, kind: &'static str, at: &Ref) -> Result {
        note(
            &mut self.report,
            "landxml",
            kind,
            ConversionFidelity::Dropped,
            at,
            0,
            &[],
            self.cx,
        )
    }
    fn crs(&mut self, model: &CivilModel) -> Result {
        let at = model
            .height_reference
            .as_ref()
            .map(|h| h.source.clone())
            .unwrap_or_default();
        self.raw("<CoordinateSystem")?;
        if let Some(Crs::Plane(z)) = model.crs {
            self.attr(
                "horizontalCoordinateSystemName",
                &format!("{}(X,Y)", z.number()),
            )?;
        }
        if let Some(r) = model.realization {
            self.attr(
                "horizontalDatum",
                match r {
                    Realization::Survey2011 => "JGD2011",
                    Realization::Survey2024 => "JGD2024",
                },
            )?;
        }
        if model.crs.is_some()
            && !(matches!(model.crs, Some(Crs::Plane(_))) && model.realization.is_some())
        {
            self.drop_item("horizontal_crs", &at)?;
        }
        let name = model
            .height_reference
            .as_ref()
            .and_then(|h| h.name.as_deref())
            .or((model.height_datum == Some(HeightDatum::TokyoBay)).then_some("T.P."));
        self.opt("verticalDatum", name)?;
        if model.height_datum.is_some() && name.is_none() {
            self.drop_item("height_datum", &at)?;
        }
        self.raw(">")?;
        if let Some(offset) = model
            .height_reference
            .as_ref()
            .and_then(|h| h.tokyo_bay_offset)
        {
            if !offset.is_finite() {
                return Err(Error::Rejected);
            }
            self.feature(None, "differTP", &offset.to_string())?;
        }
        self.raw("</CoordinateSystem>")
    }
    fn surface(&mut self, t: &Tin) -> Result {
        if t.points.len() < 3 || t.triangles.is_empty() {
            return self.drop_item("tin", &t.source);
        }
        self.raw("<Surfaces><Surface")?;
        self.attr("name", t.name.as_deref().unwrap_or(&t.id))?;
        self.attr(
            "desc",
            match &t.role {
                SurfaceRole::Existing => "ExistingGround",
                SurfaceRole::Design => "FinishedGrade",
                SurfaceRole::Other(n) => n,
            },
        )?;
        self.raw("><Definition surfType=\"TIN\"><Pnts>")?;
        for (i, (p, h)) in t.points.iter().enumerate() {
            self.raw("<P")?;
            self.attr("id", &(i + 1).to_string())?;
            self.raw(">")?;
            self.coords(&[p.northing, p.easting, *h])?;
            self.raw("</P>")?;
        }
        self.raw("</Pnts><Faces>")?;
        for face in &t.triangles {
            self.raw("<F>")?;
            self.indices(face, t.points.len())?;
            self.raw("</F>")?;
        }
        self.raw("</Faces></Definition>")?;
        for (i, b) in t.boundaries.iter().enumerate() {
            if i == 0 && !b.is_empty() {
                self.raw("<Feature name=\"AreaPnts\"><Property label=\"areaList\" value=\"")?;
                self.indices(b, t.points.len())?;
                self.raw("\"/></Feature>")?;
            } else {
                self.drop_item("tin_boundary", &t.source)?;
            }
        }
        for _ in &t.breaklines {
            self.drop_item("tin_breakline", &t.source)?;
        }
        self.raw("</Surface></Surfaces>")?;
        self.item("tin", &t.source)
    }
    fn indices(&mut self, indices: &[u32], count: usize) -> Result {
        for (i, &id) in indices.iter().enumerate() {
            if (id as usize) >= count {
                return Err(Error::Rejected);
            }
            if i != 0 {
                self.raw(" ")?;
            }
            self.raw(&(u64::from(id) + 1).to_string())?;
        }
        Ok(())
    }
    fn survey(&mut self, tag: &str, p: &SurveyPoint, index: Option<usize>) -> Result {
        self.raw("<")?;
        self.raw(tag)?;
        self.opt("name", p.name.as_deref())?;
        self.opt("desc", p.description.as_deref())?;
        if let Some(i) = index
            && p.class.is_some()
        {
            self.attr("featureRef", &format!("class-{i}"))?;
        }
        self.raw(">")?;
        self.coords(&[p.point.northing, p.point.easting])?;
        if let Some(h) = p.height {
            self.raw(" ")?;
            self.n(h)?;
        }
        self.raw("</")?;
        self.raw(tag)?;
        self.raw(">")?;
        self.item("survey_point", &p.source)
    }
}

/// 4-3-1〜8、11〜43、48〜54。必須情報を検査して決定的な UTF-8 XML を作る。
pub fn write(
    model: &CivilModel,
    project: &Project<'_>,
    limit: u64,
    cx: &mut Cx<'_>,
) -> Result<Output> {
    cx.check(
        Kind::Work,
        (project.name.len() as u64).saturating_add(project.phase.len() as u64),
    )?;
    if project.invalid_field().is_some() {
        return Err(Error::Rejected);
    }
    let mut w = Writer {
        text: String::new(),
        report: Report::new(limit),
        elements: 0,
        reserved_codes: Default::default(),
        next_code: 0,
        cx,
    };
    w.reserve_point_codes(model)?;
    w.raw("<?xml version=\"1.0\" encoding=\"UTF-8\"?><LandXML")?;
    w.attr("xmlns", crate::NAMESPACE)?;
    w.attr("version", "1.2")?;
    w.attr("date", project.date)?;
    w.attr("time", project.time)?;
    w.raw("><Project")?;
    w.attr("name", project.name)?;
    w.raw("><Feature><Property label=\"applicationCriterion\" value=\"MlitLandXmlVer.1.8\"/><Property label=\"projectPhase\"")?;
    w.attr("value", project.phase)?;
    w.raw("/></Feature></Project><Application name=\"zumen\"")?;
    w.attr("version", env!("CARGO_PKG_VERSION"))?;
    w.raw("/>")?;
    w.crs(model)?;
    w.raw("<Units><Metric areaUnit=\"squareMeter\" linearUnit=\"meter\" volumeUnit=\"cubicMeter\" temperatureUnit=\"celsius\" pressureUnit=\"HPA\"/></Units>")?;
    for set in &model.point_sets {
        w.raw("<CgPoints")?;
        w.opt("name", set.name.as_deref())?;
        w.opt("desc", set.description.as_deref())?;
        w.raw(">")?;
        for (i, p) in set.points.iter().enumerate() {
            w.survey("CgPoint", p, Some(i))?;
        }
        for (i, p) in set.points.iter().enumerate() {
            w.cx.check(Kind::Work, 1)?;
            if let Some(class) = p.class.as_deref() {
                w.feature(Some(&format!("class-{i}")), "class", class)?;
            }
        }
        w.raw("</CgPoints>")?;
    }
    for a in &model.alignments {
        w.alignment(a)?;
    }
    for road in &model.roadways {
        w.drop_item("roadway", &road.source)?;
    }
    for t in &model.surfaces {
        w.surface(t)?;
    }
    w.raw("</LandXML>")?;
    Ok(Output {
        bytes: w.text.into_bytes(),
        elements: w.elements,
        report: w.report.finish(w.cx)?,
    })
}
