//! 図面の 2 つの版の要素差分（`drawing_diff`、#944）。

use super::*;
use crate::messages::{
    DiffChange, DiffElement, DiffItem, DiffMatchKind, DiffMatching, DiffPlace, DiffStatus,
    DiffSummary, DrawingDiffRequest, DrawingDiffResult,
};
use zumen_drawing::diff::{self, DiffError, DiffOptions};

impl Session {
    pub(super) fn drawing_diff(
        &self,
        request: &DrawingDiffRequest,
        cx: &mut Cx<'_>,
    ) -> Result<DrawingDiffResult, Failed> {
        cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
        if !name::is_safe(&request.before) {
            return Err(fail(cx, invalid_value("/before")));
        }
        if !name::is_safe(&request.after) {
            return Err(fail(cx, invalid_value("/after")));
        }
        if request.changes.is_some() && request.include_unchanged.is_some() {
            return Err(fail(
                cx,
                Diagnostic::new(codes::CALL_FIELD_UNSUPPORTED)
                    .with("pointer", "/include_unchanged"),
            ));
        }
        let offset = match request.cursor.as_deref() {
            None => 0,
            Some(cursor) => {
                diff::parse_cursor(cursor).ok_or_else(|| fail(cx, invalid_value("/cursor")))?
            }
        };
        let geometry_tolerance = request
            .geometry_tolerance
            .unwrap_or(diff::DEFAULT_GEOMETRY_TOLERANCE);
        let angle_tolerance = request
            .angle_tolerance
            .unwrap_or(diff::DEFAULT_ANGLE_TOLERANCE);
        if !geometry_tolerance.is_finite() || geometry_tolerance < 0.0 {
            return Err(fail(cx, invalid_value("/geometry_tolerance")));
        }
        if !angle_tolerance.is_finite() || angle_tolerance < 0.0 {
            return Err(fail(cx, invalid_value("/angle_tolerance")));
        }
        if let Some(match_tol) = request.match_tolerance
            && (!match_tol.is_finite() || match_tol < geometry_tolerance)
        {
            return Err(fail(cx, invalid_value("/match_tolerance")));
        }
        let limit = request.limit.unwrap_or(diff::DEFAULT_LIMIT);
        if limit == 0 || limit > diff::MAX_LIMIT {
            return Err(fail(cx, invalid_value("/limit")));
        }

        let (before_file, before_hash) = self.drawing_doc(&request.before, cx)?;
        let (after_file, after_hash) = self.drawing_doc(&request.after, cx)?;
        let before_hash = before_hash.to_string();
        let after_hash = after_hash.to_string();
        if request
            .before_hash
            .as_ref()
            .is_some_and(|expected| expected != &before_hash)
        {
            return Err(fail(cx, invalid_value("/before_hash")));
        }
        if request
            .after_hash
            .as_ref()
            .is_some_and(|expected| expected != &after_hash)
        {
            return Err(fail(cx, invalid_value("/after_hash")));
        }

        let options = DiffOptions {
            before_place: request.before_place.clone(),
            after_place: request.after_place.clone(),
            matching: match request.matching.unwrap_or(DiffMatching::Auto) {
                DiffMatching::Auto => diff::DiffMatching::Auto,
                DiffMatching::IdOnly => diff::DiffMatching::IdOnly,
                DiffMatching::GeometricOnly => diff::DiffMatching::GeometricOnly,
            },
            geometry_tolerance,
            angle_tolerance,
            match_tolerance: request.match_tolerance,
            changes: request
                .changes
                .as_ref()
                .map(|list| list.iter().copied().map(change_from_msg).collect()),
            include_unchanged: request.include_unchanged.unwrap_or(false),
            offset,
            limit,
        };

        let before_drawing = before_file.lift(cx).map_err(|_| Failed)?;
        let after_drawing = after_file.lift(cx).map_err(|_| Failed)?;

        let result = diff::diff(&before_drawing, &after_drawing, &options, cx).map_err(
            |error| match error {
                DiffError::InvalidOption(pointer) => fail(cx, invalid_value(pointer)),
                DiffError::UnitMismatch { .. } | DiffError::AxesMismatch { .. } => Failed,
                DiffError::Stopped(stop) => stopped(cx, stop),
                _ => Failed,
            },
        )?;

        cx.check(
            Kind::DecodedBytes,
            (result.places.len() as u64)
                .saturating_mul(64)
                .saturating_add((result.items.len() as u64).saturating_mul(256)),
        )
        .map_err(|stop| stopped(cx, stop))?;

        let places = result
            .places
            .into_iter()
            .map(|p| DiffPlace {
                before_place: p.before_place,
                after_place: p.after_place,
                unit: unit_of(p.unit),
            })
            .collect();

        let mut items = Vec::with_capacity(result.items.len());
        for item in result.items {
            cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
            items.push(DiffItem {
                status: status_to_msg(item.status),
                changes: item.changes.into_iter().map(change_to_msg).collect(),
                match_kind: item.match_kind.map(match_kind_to_msg),
                before: item.before.map(element_to_msg),
                after: item.after.map(element_to_msg),
                displacement: item.displacement,
            });
        }

        Ok(DrawingDiffResult {
            before_hash,
            after_hash,
            matching: matching_to_msg(result.matching),
            geometry_tolerance: result.geometry_tolerance,
            angle_tolerance: result.angle_tolerance,
            match_tolerance: result.match_tolerance,
            places,
            summary: DiffSummary {
                before_elements: result.summary.before_elements,
                after_elements: result.summary.after_elements,
                added: result.summary.added,
                removed: result.summary.removed,
                modified: result.summary.modified,
                unchanged: result.summary.unchanged,
                geometry_changed: result.summary.geometry_changed,
                text_changed: result.summary.text_changed,
                style_changed: result.summary.style_changed,
                matched_by_id: result.summary.matched_by_id,
                matched_inferred: result.summary.matched_inferred,
            },
            items,
            total: result.total,
            next_cursor: result.next_offset.map(diff::format_cursor),
        })
    }

    fn drawing_doc(&self, doc: &str, cx: &mut Cx<'_>) -> Result<(&Resident, Hash), Failed> {
        match self.document(doc, cx)? {
            Document::Drawing { file, hash } => Ok((file, file.current_hash(*hash, cx)?)),
            _ => Err(fail(cx, unsupported(doc, self.op))),
        }
    }
}

fn matching_to_msg(matching: diff::DiffMatching) -> DiffMatching {
    match matching {
        diff::DiffMatching::Auto => DiffMatching::Auto,
        diff::DiffMatching::IdOnly => DiffMatching::IdOnly,
        diff::DiffMatching::GeometricOnly => DiffMatching::GeometricOnly,
        _ => DiffMatching::Auto,
    }
}

fn change_from_msg(change: DiffChange) -> diff::DiffChange {
    match change {
        DiffChange::Added => diff::DiffChange::Added,
        DiffChange::Removed => diff::DiffChange::Removed,
        DiffChange::GeometryChanged => diff::DiffChange::GeometryChanged,
        DiffChange::TextChanged => diff::DiffChange::TextChanged,
        DiffChange::StyleChanged => diff::DiffChange::StyleChanged,
        DiffChange::Unchanged => diff::DiffChange::Unchanged,
    }
}

fn change_to_msg(change: diff::DiffChange) -> DiffChange {
    match change {
        diff::DiffChange::Added => DiffChange::Added,
        diff::DiffChange::Removed => DiffChange::Removed,
        diff::DiffChange::GeometryChanged => DiffChange::GeometryChanged,
        diff::DiffChange::TextChanged => DiffChange::TextChanged,
        diff::DiffChange::StyleChanged => DiffChange::StyleChanged,
        diff::DiffChange::Unchanged => DiffChange::Unchanged,
        _ => DiffChange::Unchanged,
    }
}

fn status_to_msg(status: diff::DiffStatus) -> DiffStatus {
    match status {
        diff::DiffStatus::Added => DiffStatus::Added,
        diff::DiffStatus::Removed => DiffStatus::Removed,
        diff::DiffStatus::Modified => DiffStatus::Modified,
        diff::DiffStatus::Unchanged => DiffStatus::Unchanged,
        _ => DiffStatus::Unchanged,
    }
}

fn match_kind_to_msg(kind: diff::DiffMatchKind) -> DiffMatchKind {
    match kind {
        diff::DiffMatchKind::Id => DiffMatchKind::Id,
        diff::DiffMatchKind::Inferred => DiffMatchKind::Inferred,
        _ => DiffMatchKind::Inferred,
    }
}

fn kind_to_msg(kind: diff::ElementKind) -> EntityKind {
    match kind {
        diff::ElementKind::Line => EntityKind::Line,
        diff::ElementKind::Circle => EntityKind::Circle,
        diff::ElementKind::Curve => EntityKind::Curve,
        diff::ElementKind::Polyline => EntityKind::Polyline,
        diff::ElementKind::Text => EntityKind::Text,
        diff::ElementKind::FormattedText => EntityKind::FormattedText,
        diff::ElementKind::Dimension => EntityKind::Dimension,
        diff::ElementKind::Leader => EntityKind::Leader,
        diff::ElementKind::Callout => EntityKind::Callout,
        diff::ElementKind::Table => EntityKind::Table,
        diff::ElementKind::Underlay => EntityKind::Underlay,
        diff::ElementKind::Symbol => EntityKind::Symbol,
        diff::ElementKind::Hatch => EntityKind::Hatch,
        diff::ElementKind::Point => EntityKind::Point,
        _ => EntityKind::Symbol,
    }
}

fn source_to_msg(source: &Ref) -> Source {
    Source {
        record: source.record(),
        bytes: source.bytes().map(|bytes| ByteRange {
            start: bytes.start,
            end: bytes.end,
        }),
        handle: match source.key() {
            Some(Key::Handle(handle)) => Some(format!("{handle:X}")),
            _ => None,
        },
        instance: match source.key() {
            Some(Key::Instance(number)) => Some(number.to_string()),
            _ => None,
        },
    }
}

fn element_to_msg(elem: diff::DiffElement) -> DiffElement {
    DiffElement {
        id: elem.id,
        place: elem.place,
        kind: kind_to_msg(elem.kind),
        layer: elem.layer,
        hash: elem.hash.to_string(),
        source: source_to_msg(&elem.source),
        bbox: elem.bbox.map(|b| Extent {
            min_x: b.min_x,
            min_y: b.min_y,
            max_x: b.max_x,
            max_y: b.max_y,
        }),
    }
}
