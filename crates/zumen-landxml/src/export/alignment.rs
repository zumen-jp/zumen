use super::*;

impl Writer<'_, '_> {
    /// 4-3-11〜24。書けない区間を抜き取ると、それ以降の測点が変わるので線形ごとに扱う。
    pub(super) fn alignment(&mut self, a: &Alignment) -> Result {
        self.cx.check(Kind::Work, a.horizontal.len() as u64)?;
        let begin = self.text.len();
        self.raw("<Alignments><Alignment")?;
        self.attr("name", a.name.as_deref().unwrap_or(&a.id))?;
        self.number("staStart", a.stations.start)?;
        self.number("length", zumen_civil::length(a))?;
        self.raw("><CoordGeom>")?;
        for (i, segment) in a.horizontal.iter().enumerate() {
            match self.segment(i, segment) {
                Ok(()) => (),
                Err(Error::Rejected) => {
                    self.text.truncate(begin);
                    self.drop_item("horizontal_segment", &segment.source)?;
                    return self.drop_item("alignment", &a.source);
                }
                Err(e) => return Err(e),
            }
        }
        self.raw("</CoordGeom>")?;
        if !a.intersection_points.is_empty() {
            self.raw("<AlignPIs>")?;
            for p in &a.intersection_points {
                self.raw("<AlignPI>")?;
                self.survey("PI", p, None)?;
                self.raw("</AlignPI>")?;
                if p.class.is_some() {
                    self.drop_item("survey_point_class", &p.source)?;
                }
            }
            self.raw("</AlignPIs>")?;
        }
        for b in &a.stations.breaks {
            self.raw("<StaEquation")?;
            self.number("staInternal", a.stations.start + b.distance)?;
            self.number("staBack", b.back)?;
            self.number("staAhead", b.ahead)?;
            self.raw("/>")?;
        }
        let has_profile = self.profile(a)?;
        self.cross_sections(a, has_profile)?;
        if let Some(pitch) = a.stations.pitch {
            self.feature(Some("Interval"), "main", &pitch.to_string())?;
        }
        for c in &a.cant {
            self.drop_item("cant", &c.source)?;
        }
        if a.usage.is_some() {
            self.drop_item("alignment_usage", &a.source)?;
        }
        self.raw("</Alignment></Alignments>")?;
        self.item("alignment", &a.source)
    }

    fn point(&mut self, tag: &str, p: [f64; 2]) -> Result {
        self.raw("<")?;
        self.raw(tag)?;
        self.raw(">")?;
        self.coords(&p)?;
        self.raw("</")?;
        self.raw(tag)?;
        self.raw(">")
    }

    fn segment(&mut self, i: usize, s: &Horizontal) -> Result {
        let start = [s.start.northing, s.start.easting];
        if !s.length.is_finite() || s.length <= 0.0 || !s.direction.is_finite() {
            return Err(Error::Rejected);
        }
        if let HorizontalKind::Transition {
            curve: TransitionCurve::Other(name),
            ..
        } = &s.kind
        {
            self.cx.check(Kind::DecodedBytes, name.len() as u64)?;
        }
        let (k, ramp) = curvature(i, s).map_err(|_| Error::Rejected)?;
        self.cx.check(
            Kind::Work,
            zumen_geom2d::along_work(k, s.length, ramp, s.length),
        )?;
        let (end, dir) = zumen_geom2d::along(start, s.direction, k, s.length, ramp, s.length);
        let (sin, cos) = libm::sincos(s.direction);
        let tag = match &s.kind {
            HorizontalKind::Line => {
                self.raw("<Line")?;
                self.number("length", s.length)?;
                self.raw(">")?;
                self.point("Start", start)?;
                "Line"
            }
            HorizontalKind::Arc { radius } => {
                self.raw("<Curve")?;
                self.attr("rot", if *radius > 0.0 { "cw" } else { "ccw" })?;
                self.number("length", s.length)?;
                self.number("radius", radius.abs())?;
                self.raw(">")?;
                self.point("Start", start)?;
                self.point("Center", [start[0] - sin * radius, start[1] + cos * radius])?;
                "Curve"
            }
            HorizontalKind::Transition {
                start_radius,
                end_radius,
                curve,
            } => {
                let spi = match curve {
                    TransitionCurve::Clothoid => "clothoid",
                    // 3 次放物線は X 軸長と弧長の規約をモデルで区別できない。
                    TransitionCurve::SineHalfWave => "sineHalfWave",
                    TransitionCurve::Bloss => "bloss",
                    TransitionCurve::Cosine => "cosine",
                    TransitionCurve::Viennese => "weinerBogen",
                    _ => return Err(Error::Rejected),
                };
                // PI は始点・終点における接線の交点。交点が始点の後方なら初期方向を表せない。
                let (sin_end, cos_end) = libm::sincos(dir);
                let determinant = cos * sin_end - sin * cos_end;
                let distance =
                    ((end[0] - start[0]) * sin_end - (end[1] - start[1]) * cos_end) / determinant;
                if !distance.is_finite() || distance <= 0.0 || k[0] * k[1] < 0.0 {
                    return Err(Error::Rejected);
                }
                self.raw("<Spiral")?;
                self.attr("spiType", spi)?;
                self.number("length", s.length)?;
                self.attr("rot", if k[0] + k[1] > 0.0 { "cw" } else { "ccw" })?;
                for (name, radius) in [("radiusStart", start_radius), ("radiusEnd", end_radius)] {
                    if let Some(r) = radius {
                        self.number(name, r.abs())?;
                    } else {
                        self.attr(name, "INF")?;
                    }
                }
                self.raw(">")?;
                self.point("Start", start)?;
                self.point("PI", [start[0] + cos * distance, start[1] + sin * distance])?;
                "Spiral"
            }
        };
        self.point("End", end)?;
        self.raw("</")?;
        self.raw(tag)?;
        self.raw(">")
    }

    /// 4-3-33〜38。縦断曲線は接線の交点の測点・標高と曲線長で表す。
    fn profile(&mut self, a: &Alignment) -> Result<bool> {
        if a.vertical.is_empty() && a.ground_profiles.is_empty() {
            return Ok(false);
        }
        self.raw("<Profile>")?;
        let begin = self.text.len();
        let mut has_profile = false;
        if !a.vertical.is_empty() {
            match self.design_profile(a) {
                Ok(()) => {
                    has_profile = true;
                    self.item("profile", &a.source)?;
                }
                Err(Error::Rejected) => {
                    self.text.truncate(begin);
                    self.drop_item("profile", &a.source)?;
                }
                Err(e) => return Err(e),
            }
        }
        for p in &a.ground_profiles {
            if p.points.is_empty() {
                self.drop_item("ground_profile", &p.source)?;
                continue;
            }
            self.raw("<ProfSurf")?;
            self.attr("name", p.name.as_deref().unwrap_or(""))?;
            self.opt("desc", p.description.as_deref())?;
            self.raw("><PntList2D>")?;
            self.pairs(&p.points, a.stations.start)?;
            self.raw("</PntList2D></ProfSurf>")?;
            self.item("ground_profile", &p.source)?;
        }
        self.raw("</Profile>")?;
        Ok(has_profile)
    }

    fn pairs(&mut self, points: &[[f64; 2]], origin: f64) -> Result {
        for (i, [s, h]) in points.iter().enumerate() {
            if i != 0 {
                self.raw(" ")?;
            }
            self.coords(&[origin + s, *h])?;
        }
        Ok(())
    }

    fn design_profile(&mut self, a: &Alignment) -> Result {
        let origin = a.stations.start;
        let first = a.vertical.first().ok_or(Error::Rejected)?;
        self.raw("<ProfAlign")?;
        self.attr("name", a.vertical_name.as_deref().unwrap_or("profile"))?;
        self.raw(">")?;
        let mut end = [first.start_distance, first.start_height];
        let mut previous_gradient = None;
        let mut previous_curve = false;
        self.point("PVI", [origin + end[0], end[1]])?;
        for (i, v) in a.vertical.iter().enumerate() {
            self.cx.check(Kind::Work, 1)?;
            if (v.start_distance - end[0]).abs() > 1e-8
                || (v.start_height - end[1]).abs() > 1e-8
                || !v.length.is_finite()
                || v.length <= 0.0
            {
                return Err(Error::Rejected);
            }
            let gradient = match v.kind {
                VerticalKind::Parabola { end_gradient } => {
                    if previous_gradient.is_some_and(|g: f64| (g - v.start_gradient).abs() > 1e-10)
                    {
                        return Err(Error::Rejected);
                    }
                    self.raw("<ParaCurve")?;
                    self.number("length", v.length)?;
                    self.raw(">")?;
                    self.coords(&[
                        origin + v.start_distance + 0.5 * v.length,
                        v.start_height + 0.5 * v.length * v.start_gradient,
                    ])?;
                    self.raw("</ParaCurve>")?;
                    previous_curve = true;
                    end_gradient
                }
                VerticalKind::ConstantGradient => {
                    if i > 0 && !previous_curve {
                        self.point("PVI", [origin + v.start_distance, v.start_height])?;
                    }
                    if previous_curve
                        && previous_gradient
                            .is_some_and(|g: f64| (g - v.start_gradient).abs() > 1e-10)
                    {
                        return Err(Error::Rejected);
                    }
                    previous_curve = false;
                    v.start_gradient
                }
                _ => return Err(Error::Rejected),
            };
            end = [
                v.start_distance + v.length,
                v.start_height + v.length * (v.start_gradient + gradient) * 0.5,
            ];
            previous_gradient = Some(gradient);
        }
        self.point("PVI", [origin + end[0], end[1]])?;
        self.raw("</ProfAlign>")
    }

    /// 4-3-39〜43。CrossSects 一つに参照できる縦断は一つ。
    fn cross_sections(&mut self, a: &Alignment, has_profile: bool) -> Result {
        let Some(first) = a.cross_sections.first() else {
            return Ok(());
        };
        let begin = self.text.len();
        self.raw("<CrossSects>")?;
        let mut wrote = false;
        for s in &a.cross_sections {
            self.cx.check(
                Kind::Work,
                s.profile.as_ref().map_or(1, |v| v.len() as u64 + 1),
            )?;
            if s.profile != first.profile
                || s.profile.is_some()
                    && (!has_profile || a.vertical_name_ambiguous || s.profile != a.vertical_name)
            {
                self.drop_item("cross_section", &s.source)?;
                continue;
            }
            self.raw("<CrossSect")?;
            self.opt("name", s.name.as_deref())?;
            self.number("sta", a.stations.start + s.distance)?;
            self.raw(">")?;
            // 地形情報、設計横断の順がスキーマで決まっている。
            for design in [false, true] {
                for line in &s.lines {
                    self.cx.check(Kind::Work, 1)?;
                    if (line.role == SurfaceRole::Design) == design {
                        self.cross_line(line, has_profile)?;
                    }
                }
            }
            self.raw("</CrossSect>")?;
            self.item("cross_section", &s.source)?;
            wrote = true;
        }
        if !wrote {
            self.text.truncate(begin);
            return Ok(());
        }
        if let Some(profile) = &first.profile {
            self.feature(None, "profAlignRefs", profile)?;
        }
        self.raw("</CrossSects>")
    }
    fn cross_line(&mut self, line: &CrossSectionLine, has_profile: bool) -> Result {
        let design = line.role == SurfaceRole::Design;
        if line.points.is_empty()
            || line.height_reference == CrossSectionHeight::FormationOffset
                && (!design || !has_profile)
        {
            return self.drop_item("cross_section_line", &line.source);
        }
        if design {
            self.raw("<DesignCrossSectSurf")?;
            self.opt("name", line.name.as_deref())?;
            self.opt("desc", line.description.as_deref())?;
            match line.side.as_deref() {
                Some(side @ ("left" | "right" | "both")) => self.attr("side", side)?,
                Some(_) => self.drop_item("cross_section_side", &line.source)?,
                None => (),
            }
            self.raw(">")?;
            for (i, p) in line.points.iter().enumerate() {
                self.raw("<CrossSectPnt")?;
                if let Some(code) = line
                    .point_codes
                    .get(i)
                    .and_then(Option::as_deref)
                    .filter(|v| !v.trim().is_empty())
                {
                    self.attr("code", code)?;
                } else {
                    self.generated_code(&line.source)?;
                }
                self.raw(">")?;
                self.coords(p)?;
                self.raw("</CrossSectPnt>")?;
            }
            self.feature(
                None,
                "heightType",
                match line.height_reference {
                    CrossSectionHeight::FormationOffset => "fhOffset",
                    CrossSectionHeight::Elevation => "elevation",
                },
            )?;
            self.raw("</DesignCrossSectSurf>")
        } else {
            self.raw("<CrossSectSurf")?;
            let name = match &line.role {
                SurfaceRole::Existing => "ExistingGround",
                SurfaceRole::Other(n) => n,
                _ => return Err(Error::Invalid),
            };
            self.attr("name", name)?;
            if line.description.is_some() {
                self.drop_item("cross_section_description", &line.source)?;
            }
            if line.side.is_some() {
                self.drop_item("cross_section_side", &line.source)?;
            }
            self.raw("><PntList2D>")?;
            self.pairs(&line.points, 0.0)?;
            self.raw("</PntList2D></CrossSectSurf>")
        }
    }
}
