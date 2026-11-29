//! 新しい非連動のハッチング。DXF Reference「HATCH」「Boundary Path Data」「Pattern Data」の順に並べる。

use super::{Born, Frame, Value, int, positive, real, text};
use zumen_base::{Cx, Ref};
use zumen_drawing::{Boundary, Edge, Fill, Hatch, Islands, PatternOrigin, Shape};
use zumen_sdk::Error;

impl Born {
    /// 拒否した追加の、条件に当たるフィールドと値。API が扱わない境界を Rust から渡した場合も知らせる。
    pub(crate) fn hatch_reason<P>(&self, shape: &Shape<P>) -> (String, String) {
        let Shape::Hatch(hatch) = shape else {
            return ("geometry".into(), "not_hatch".into());
        };
        if !self.version.is_empty() && !self.since(b"AC1012") {
            return (
                "version".into(),
                String::from_utf8_lossy(&self.version).into_owned(),
            );
        }
        if hatch.associative {
            return ("geometry/associative".into(), "true".into());
        }
        if hatch.loops.is_empty() {
            return ("geometry/loops".into(), "0".into());
        }
        for (index, path) in hatch.loops.iter().enumerate() {
            let at = format!("geometry/loops/{index}");
            if path.derived {
                return (format!("{at}/derived"), "true".into());
            }
            if path.text_box {
                return (format!("{at}/text_box"), "true".into());
            }
            if !path.sources.is_empty() {
                return (format!("{at}/sources"), path.sources.len().to_string());
            }
            match &path.boundary {
                Boundary::Polyline { vertices, closed } => {
                    if !closed {
                        return (format!("{at}/boundary/closed"), "false".into());
                    }
                    if vertices.len() < 2 {
                        return (format!("{at}/boundary/points"), vertices.len().to_string());
                    }
                }
                Boundary::Edges(edges) => {
                    if edges.is_empty() {
                        return (format!("{at}/boundary/edges"), "0".into());
                    }
                    if let [Edge::Arc { start, end, .. } | Edge::Elliptic { start, end, .. }] =
                        edges.as_slice()
                        && (*end - *start).abs() != 360.0
                    {
                        return (format!("{at}/boundary/sweep"), (end - start).to_string());
                    }
                    if let [Edge::Line { .. }] = edges.as_slice() {
                        return (format!("{at}/boundary/closed"), "false".into());
                    }
                    if let [Edge::Spline(spline)] = edges.as_slice()
                        && !spline.periodic
                        && !spline.closed
                    {
                        return (format!("{at}/boundary/closed"), "false".into());
                    }
                    let fit_data = self.since(b"AC1024");
                    for (edge_index, edge) in edges.iter().enumerate() {
                        match edge {
                            Edge::Clothoid { .. } => {
                                return (
                                    format!("{at}/boundary/edges/{edge_index}"),
                                    "clothoid".into(),
                                );
                            }
                            Edge::Elliptic { ratio, .. } if !(*ratio > 0.0 && *ratio <= 1.0) => {
                                return (
                                    format!("{at}/boundary/edges/{edge_index}/ratio"),
                                    ratio.to_string(),
                                );
                            }
                            Edge::Spline(spline)
                                if crate::drawing::check_spline(b"HATCH", spline).is_err()
                                    || (!fit_data && spline.control.is_empty()) =>
                            {
                                return (
                                    format!("{at}/boundary/edges/{edge_index}"),
                                    "spline".into(),
                                );
                            }
                            _ => {}
                        }
                    }
                }
                _ => return (format!("{at}/boundary"), "unsupported".into()),
            }
        }
        if let Fill::Gradient(_) = &hatch.fill {
            return ("geometry/fill".into(), "gradient".into());
        }
        if let Fill::Pattern(pattern) = &hatch.fill {
            if pattern.name.is_empty() || pattern.name.chars().any(char::is_control) {
                return ("geometry/pattern/name".into(), pattern.name.clone());
            }
            if !pattern.scale.is_finite() || pattern.scale <= 0.0 {
                return ("geometry/pattern/scale".into(), pattern.scale.to_string());
            }
            if pattern.lines.is_empty() || pattern.lines.len() > i16::MAX as usize {
                return (
                    "geometry/pattern/lines".into(),
                    pattern.lines.len().to_string(),
                );
            }
            for (index, line) in pattern.lines.iter().enumerate() {
                if line.offset == [0.0, 0.0] {
                    return (
                        format!("geometry/pattern/lines/{index}/offset"),
                        "[0,0]".into(),
                    );
                }
                if line.dashes.len() > i16::MAX as usize {
                    return (
                        format!("geometry/pattern/lines/{index}/dashes"),
                        line.dashes.len().to_string(),
                    );
                }
            }
        }
        // 座標の系や長さ、既存の画層・スタイルなどが書けない場合。個々の無効な数値は API の検証でも返す。
        (
            "geometry".into(),
            "unrepresentable_coordinates_pattern_or_style".into(),
        )
    }
    /// 閉じた折れ線と円の輪、単色と明示された模様だけを書く。境界への参照や勾配は新しく作らない。
    pub(super) fn hatching<P>(
        &self,
        values: &mut Vec<Value>,
        frame: &impl Frame<P>,
        hatch: &Hatch<P>,
    ) -> Option<()> {
        if (!self.version.is_empty() && !self.since(b"AC1012"))
            || hatch.associative
            || hatch.loops.is_empty()
        {
            return None;
        }
        let pattern = match &hatch.fill {
            Fill::Solid => None,
            Fill::Pattern(pattern)
                if !pattern.name.is_empty()
                    && !pattern.name.chars().any(char::is_control)
                    && pattern.scale.is_finite()
                    && pattern.scale > 0.0
                    && !pattern.lines.is_empty()
                    && pattern.lines.len() <= i16::MAX as usize
                    && frame.hatch_pattern_supported() =>
            {
                Some(pattern)
            }
            _ => return None,
        };
        values.extend([
            text(100, "AcDbHatch"),
            real(10, 0.0)?,
            real(20, 0.0)?,
            real(30, 0.0)?,
            // 押し出しの向き。AutoCAD 2027 は、DXF の HATCH に 210 がないと図面を開かない（#684）
            real(210, 0.0)?,
            real(220, 0.0)?,
            real(230, 1.0)?,
            self.string(2, pattern.map_or("SOLID", |pattern| pattern.name.as_str()))?,
            int(70, i64::from(pattern.is_none())),
            int(71, 0),
            int(91, i32::try_from(hatch.loops.len()).ok()?.into()),
        ]);
        for boundary in &hatch.loops {
            if boundary.derived || boundary.text_box || !boundary.sources.is_empty() {
                return None;
            }
            let flags = i64::from(boundary.external) | (i64::from(boundary.outermost) << 4);
            match &boundary.boundary {
                Boundary::Polyline { vertices, closed } if *closed && vertices.len() >= 2 => {
                    // 各頂点の bulge を必ず書き、DWG と DXF の並びをそろえる。
                    let bulges = vertices.iter().any(|vertex| vertex.bulge != 0.0);
                    values.extend([
                        int(92, flags | 2),
                        int(72, i64::from(bulges)),
                        int(73, 1),
                        int(93, i32::try_from(vertices.len()).ok()?.into()),
                    ]);
                    for vertex in vertices {
                        let [x, y] = frame.point(&vertex.point)?;
                        values.extend([real(10, x)?, real(20, y)?]);
                        if bulges {
                            values.push(real(42, vertex.bulge)?);
                        }
                    }
                }
                Boundary::Edges(edges) if !edges.is_empty() => {
                    if let [single] = edges.as_slice() {
                        match single {
                            Edge::Line { .. } | Edge::Clothoid { .. } => return None,
                            Edge::Arc { start, end, .. } | Edge::Elliptic { start, end, .. }
                                if !start.is_finite()
                                    || !end.is_finite()
                                    || (*end - *start).abs() != 360.0 =>
                            {
                                return None;
                            }
                            Edge::Spline(spline)
                                if !spline.periodic
                                    && !spline.closed
                                    && !(spline.control.len() >= 2
                                        && frame.point(spline.control.first()?)
                                            == frame.point(spline.control.last()?)) =>
                            {
                                return None;
                            }
                            _ => {}
                        }
                    }
                    let fit_data = self.since(b"AC1024");
                    values.extend([
                        int(92, flags),
                        int(93, i32::try_from(edges.len()).ok()?.into()),
                    ]);
                    for edge in edges {
                        match edge {
                            Edge::Line { start, end } => {
                                let [x0, y0] = frame.point(start)?;
                                let [x1, y1] = frame.point(end)?;
                                values.extend([
                                    int(72, 1),
                                    real(10, x0)?,
                                    real(20, y0)?,
                                    real(11, x1)?,
                                    real(21, y1)?,
                                ]);
                            }
                            Edge::Arc {
                                center,
                                radius,
                                start,
                                end,
                                counterclockwise,
                            } => {
                                if !start.is_finite() || !end.is_finite() {
                                    return None;
                                }
                                let [x, y] = frame.point(center)?;
                                // DXF・DWG の HATCH 円弧辺は、時計回り（73 = 0）で 360° − 反時計回り角を書く
                                let (dxf_start, dxf_end) = if *counterclockwise {
                                    (*start, *end)
                                } else {
                                    (360.0 - *start, 360.0 - *end)
                                };
                                values.extend([
                                    int(72, 2),
                                    real(10, x)?,
                                    real(20, y)?,
                                    real(40, positive(frame, radius)?)?,
                                    real(50, dxf_start)?,
                                    real(51, dxf_end)?,
                                    int(73, i64::from(*counterclockwise)),
                                ]);
                            }
                            Edge::Elliptic {
                                center,
                                major,
                                ratio,
                                start,
                                end,
                                counterclockwise,
                            } => {
                                if !start.is_finite()
                                    || !end.is_finite()
                                    || !(*ratio > 0.0 && *ratio <= 1.0)
                                {
                                    return None;
                                }
                                let [x, y] = frame.point(center)?;
                                let [mx, my] = frame.point(major)?;
                                let [dx, dy] = [mx - x, my - y];
                                if !dx.is_finite() || !dy.is_finite() || (dx == 0.0 && dy == 0.0) {
                                    return None;
                                }
                                // 図面モデルの離心角（度）を DXF の極角（度）に直し、時計回り（73 = 0）は 360° − 極角にする
                                let polar_start =
                                    crate::drawing::hatch::elliptic_param_to_polar_deg(
                                        *start, *ratio,
                                    );
                                let polar_end = if (*end - *start).abs() == 360.0 {
                                    polar_start + (*end - *start)
                                } else {
                                    crate::drawing::hatch::elliptic_param_to_polar_deg(*end, *ratio)
                                };
                                let (dxf_start, dxf_end) = if *counterclockwise {
                                    (polar_start, polar_end)
                                } else {
                                    (360.0 - polar_start, 360.0 - polar_end)
                                };
                                values.extend([
                                    int(72, 3),
                                    real(10, x)?,
                                    real(20, y)?,
                                    real(11, dx)?,
                                    real(21, dy)?,
                                    real(40, *ratio)?,
                                    real(50, dxf_start)?,
                                    real(51, dxf_end)?,
                                    int(73, i64::from(*counterclockwise)),
                                ]);
                            }
                            Edge::Spline(spline) => {
                                crate::drawing::check_spline(b"HATCH", spline).ok()?;
                                if !fit_data && spline.control.is_empty() {
                                    return None;
                                }
                                let rational = !spline.weights.is_empty();
                                values.extend([
                                    int(72, 4),
                                    int(94, i32::try_from(spline.degree).ok()?.into()),
                                    int(73, i64::from(rational)),
                                    int(74, i64::from(spline.periodic)),
                                    int(95, i32::try_from(spline.knots.len()).ok()?.into()),
                                    int(96, i32::try_from(spline.control.len()).ok()?.into()),
                                ]);
                                for &knot in &spline.knots {
                                    values.push(real(40, knot)?);
                                }
                                for (index, pt) in spline.control.iter().enumerate() {
                                    let [x, y] = frame.point(pt)?;
                                    values.extend([real(10, x)?, real(20, y)?]);
                                    if rational {
                                        values.push(real(42, *spline.weights.get(index)?)?);
                                    }
                                }
                                if fit_data {
                                    values.push(int(
                                        97,
                                        i32::try_from(spline.fit.len()).ok()?.into(),
                                    ));
                                    for pt in &spline.fit {
                                        let [x, y] = frame.point(pt)?;
                                        values.extend([real(11, x)?, real(21, y)?]);
                                    }
                                    if let Some([tx, ty]) = spline.start_tangent {
                                        values.extend([real(12, tx)?, real(22, ty)?]);
                                    }
                                    if let Some([tx, ty]) = spline.end_tangent {
                                        values.extend([real(13, tx)?, real(23, ty)?]);
                                    }
                                }
                            }
                            Edge::Clothoid { .. } => return None,
                            _ => return None,
                        }
                    }
                }
                _ => return None,
            }
            values.push(int(97, 0));
        }
        values.push(int(
            75,
            match hatch.islands {
                Islands::Nested => 0,
                Islands::Outer => 1,
                Islands::Ignore => 2,
                _ => return None,
            },
        ));
        let origin_code = match pattern {
            None => 1,
            Some(pattern) => match pattern.origin {
                PatternOrigin::UserDefined => 0,
                PatternOrigin::Predefined => 1,
                PatternOrigin::Custom => 2,
                _ => return None,
            },
        };
        values.push(int(76, origin_code));
        if let Some(pattern) = pattern {
            values.extend([
                real(52, pattern.angle)?,
                real(41, pattern.scale)?,
                int(77, i64::from(pattern.double)),
                int(78, i16::try_from(pattern.lines.len()).ok()?.into()),
            ]);
            for line in &pattern.lines {
                if line.offset == [0.0, 0.0] {
                    return None;
                }
                values.extend([
                    real(53, line.angle)?,
                    real(43, line.base[0])?,
                    real(44, line.base[1])?,
                    real(45, line.offset[0])?,
                    real(46, line.offset[1])?,
                    int(79, i16::try_from(line.dashes.len()).ok()?.into()),
                ]);
                for &dash in &line.dashes {
                    values.push(real(49, dash)?);
                }
            }
        }
        values.push(int(98, i32::try_from(hatch.seeds.len()).ok()?.into()));
        for seed in &hatch.seeds {
            let [x, y] = frame.point(seed)?;
            values.extend([real(10, x)?, real(20, y)?]);
        }
        Some(())
    }
}

/// 外側の輪の数は呼出し元で数え済み。内側の列をたどる前にも作業量を数える。
pub(super) fn work<P>(hatch: &Hatch<P>, cx: &mut Cx, at: &Ref) -> Result<(), Error> {
    for boundary in &hatch.loops {
        let count = match &boundary.boundary {
            Boundary::Polyline { vertices, .. } => vertices.len(),
            Boundary::Edges(edges) => edges.len(),
            _ => 0,
        }
        .saturating_add(boundary.sources.len());
        super::super::work(cx, count as u64, at)?;
        if let Boundary::Edges(edges) = &boundary.boundary {
            for edge in edges {
                if let Edge::Spline(spline) = edge {
                    let pts = spline
                        .knots
                        .len()
                        .saturating_add(spline.control.len())
                        .saturating_add(spline.fit.len());
                    super::super::work(cx, pts as u64, at)?;
                }
            }
        }
    }
    if let Fill::Pattern(pattern) = &hatch.fill {
        super::super::work(
            cx,
            (pattern.name.len() as u64).saturating_add(pattern.lines.len() as u64),
            at,
        )?;
        for line in &pattern.lines {
            super::super::work(cx, line.dashes.len() as u64, at)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use zumen_base::{Budget, CancelToken, Diagnostics, Kind, Limit, Limits};
    use zumen_drawing::{Pattern, PatternLine};

    #[test]
    fn nested_pattern_data_is_charged_before_writing() {
        let hatch = |dashes| {
            Shape::Hatch(Hatch::<()> {
                loops: Vec::new(),
                islands: Islands::Nested,
                associative: false,
                seeds: Vec::new(),
                fill: Fill::Pattern(Pattern {
                    name: "TEST".into(),
                    origin: PatternOrigin::Custom,
                    angle: 0.0,
                    scale: 1.0,
                    double: false,
                    lines: vec![PatternLine {
                        angle: 0.0,
                        base: [0.0, 0.0],
                        offset: [0.0, 1.0],
                        dashes,
                    }],
                }),
            })
        };
        for (values, accepted) in [(Vec::new(), true), (vec![1.0; 64], false)] {
            let mut budget = Budget::new(Limits::default().with(Kind::Work, Limit::Finite(32)));
            let mut diagnostics = Diagnostics::new();
            let cancel = CancelToken::new();
            let result = super::super::work(
                &hatch(values),
                &mut Cx::new(&mut budget, &mut diagnostics, &cancel),
                &Ref::default(),
            );
            assert_eq!(result.is_ok(), accepted);
            if !accepted {
                assert!(matches!(result, Err(Error::Stopped(_))));
            }
        }
        let cancel = CancelToken::new();
        cancel.cancel();
        assert!(matches!(
            super::super::work(
                &hatch(Vec::new()),
                &mut Cx::new(&mut Budget::default(), &mut Diagnostics::new(), &cancel),
                &Ref::default()
            ),
            Err(Error::Stopped(_))
        ));
    }
}
