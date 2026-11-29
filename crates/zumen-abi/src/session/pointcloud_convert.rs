//! 点群の変換と見積もりに使う書き手。書いたファイルで新しい文書を開く。

use super::*;
use zumen_sdk::{
    Error, Lift,
    conversion::{ConversionFidelity, ConversionReport, Report},
};

struct Prepared {
    bytes: Vec<u8>,
    hash: Hash,
    elements: u64,
    report: ConversionReport,
}

fn failed(cx: &mut Cx<'_>, err: Error) -> Failed {
    match err {
        Error::Stopped(stop) => stopped(cx, stop),
        _ => Failed,
    }
}

fn triple(
    value: Option<&[f64]>,
    pointer: &str,
    cx: &mut Cx<'_>,
) -> Result<Option<[f64; 3]>, Failed> {
    value
        .map(|v| match v {
            [x, y, z] if v.iter().all(|c| c.is_finite()) => Ok([*x, *y, *z]),
            _ => Err(fail(cx, invalid_value(pointer))),
        })
        .transpose()
}

impl Session {
    #[allow(clippy::too_many_arguments)]
    fn prepare_cloud(
        &self,
        doc: &str,
        format: &str,
        to: &str,
        xyz: Option<&messages::XyzOutput>,
        las: Option<&messages::LasOutput>,
        limit: u64,
        cx: &mut Cx<'_>,
    ) -> Result<Prepared, Failed> {
        if !name::is_safe(to) {
            return Err(fail(cx, invalid_value("/to")));
        }
        self.check_new_document(to, cx)?;
        let cloud = self.cloud(doc, "/doc", cx)?;
        let (bytes, changes) = if format == "xyz" {
            use messages::{XyzColumns as C, XyzDelimiter as D};
            use zumen_xyz::export::{Columns, Options};
            let options = Options {
                columns: xyz.and_then(|o| o.columns).map(|v| match v {
                    C::Xyz => Columns::Xyz,
                    C::Xyzi => Columns::Xyzi,
                    C::Xyzrgb => Columns::Xyzrgb,
                    C::Xyzirgb => Columns::Xyzirgb,
                }),
                delimiter: match xyz.and_then(|o| o.delimiter).unwrap_or(D::Comma) {
                    D::Comma => ',',
                    D::Space => ' ',
                    D::Tab => '\t',
                    D::Semicolon => ';',
                },
                precision: xyz
                    .and_then(|o| o.precision)
                    .map(|v| {
                        usize::try_from(v).map_err(|_| fail(cx, invalid_value("/xyz/precision")))
                    })
                    .transpose()?,
                header: xyz.and_then(|o| o.header).unwrap_or(false),
            };
            zumen_xyz::export::write(&cloud, &options, cx)
        } else {
            let scale = triple(las.and_then(|o| o.scale.as_deref()), "/las/scale", cx)?
                .unwrap_or([0.001; 3]);
            if scale.iter().any(|v| *v <= 0.0) {
                return Err(fail(cx, invalid_value("/las/scale")));
            }
            let offset = triple(las.and_then(|o| o.offset.as_deref()), "/las/offset", cx)?;
            zumen_las::export::write(&cloud, &zumen_las::export::Options { scale, offset }, cx)
        }
        .map_err(|e| failed(cx, e))?;
        let elements = cloud.points.len() as u64;
        let mut report = Report::new(limit);
        let mut record = |kind: &str, fidelity, source: &Ref, items, outputs, cx: &mut Cx<'_>| {
            report
                .record_repeated(kind, fidelity, source, items, outputs, cx)
                .map_err(|e| failed(cx, e))
        };
        let source = &cloud.source;
        record(
            "point",
            ConversionFidelity::Native,
            source,
            elements - changes.rounded,
            1,
            cx,
        )?;
        if changes.rounded != 0 {
            record(
                "point",
                ConversionFidelity::Approximated,
                source,
                changes.rounded,
                1,
                cx,
            )?;
            cx.report(
                Diagnostic::new(codes::POINTCLOUD_POSITION_APPROXIMATED)
                    .with("points", changes.rounded)
                    .with("maximum", changes.maximum)
                    .at(source.clone()),
            );
        }
        if changes.rounded_colors > 0 {
            record(
                "color",
                ConversionFidelity::Approximated,
                source,
                changes.rounded_colors,
                0,
                cx,
            )?;
            cx.report(
                Diagnostic::new(codes::XYZ_COLOR_APPROXIMATED)
                    .with("points", changes.rounded_colors)
                    .at(source.clone()),
            );
        }
        let dropped = cloud
            .omissions
            .iter()
            .map(|o| (o.attribute.as_str(), o.values, &o.source))
            .chain(
                changes
                    .dropped
                    .iter()
                    .map(|&(name, count)| (name, count, source)),
            );
        // 複数スキャンが同じ属性を落とした場合も、診断の values はすべての値の合計。
        let mut totals = BTreeMap::new();
        for (kind, count, place) in dropped {
            cx.check(Kind::DecodedBytes, 128)
                .map_err(|e| stopped(cx, e))?;
            record(kind, ConversionFidelity::Dropped, place, count, 0, cx)?;
            let (total, places) = totals.entry(kind).or_insert_with(|| (0_u64, Vec::new()));
            *total = total.saturating_add(count);
            if places.len() < cx.diag.max_places() {
                places.push(place);
            }
        }
        for (kind, (count, places)) in totals {
            cx.check(Kind::DecodedBytes, (kind.len() as u64).saturating_add(128))
                .map_err(|e| stopped(cx, e))?;
            let mut diagnostic = Diagnostic::new(codes::POINTCLOUD_ATTRIBUTE_DROPPED)
                .with("attribute", kind)
                .with("values", count);
            for place in places {
                cx.check(
                    Kind::DecodedBytes,
                    128 + place.id().map_or(0, str::len) as u64,
                )
                .map_err(|e| stopped(cx, e))?;
                diagnostic = diagnostic.at(place.clone());
            }
            cx.report(diagnostic);
        }
        Ok(Prepared {
            hash: Hash::document_checked(&bytes, cx).map_err(|stop| stopped(cx, stop))?,
            bytes,
            elements,
            report: report.finish(cx).map_err(|e| failed(cx, e))?,
        })
    }

    pub(super) fn convert_cloud(
        &mut self,
        r: &ConvertRequest,
        cx: &mut Cx<'_>,
    ) -> Result<ConvertResult, Failed> {
        let prepared = self.prepare_cloud(
            &r.doc,
            &r.format,
            &r.to,
            r.xyz.as_ref(),
            r.las.as_ref(),
            0,
            cx,
        )?;
        // 出力そのものを開き直す。元ファイルの欠落と丸めの診断は書き手が報告済み。
        let mut diagnostics = Diagnostics::new();
        let mut reader = Cx::new(cx.budget, &mut diagnostics, cx.cancel);
        let reopened = if r.format == "xyz" {
            zumen_xyz::Xyz::read(&prepared.bytes, &mut reader).and_then(|f| f.lift(&mut reader))
        } else {
            zumen_las::Las::read(&prepared.bytes, &mut reader).and_then(|f| f.lift(&mut reader))
        }
        .map_err(|e| failed(cx, e))?;
        self.docs
            .insert(r.to.clone(), Document::Cloud(Box::new(reopened)));
        self.blobs.push(Some(Blob {
            kind: BlobKind::File,
            bytes: prepared.bytes,
        }));
        Ok(ConvertResult {
            doc: r.to.clone(),
            format: r.format.clone(),
            hash: prepared.hash.to_string(),
            elements: prepared.elements,
        })
    }

    pub(super) fn estimate_cloud(
        &self,
        r: &messages::ConvertEstimateRequest,
        cx: &mut Cx<'_>,
    ) -> Result<messages::ConvertEstimateResult, Failed> {
        let p = self.prepare_cloud(
            &r.doc,
            &r.format,
            &r.to,
            r.xyz.as_ref(),
            r.las.as_ref(),
            r.limit.unwrap_or(100),
            cx,
        )?;
        Ok(messages::ConvertEstimateResult {
            estimate: super::conversion_ops::conversion_estimate(
                &r.to, &r.format, p.hash, p.elements, p.report, None,
            ),
        })
    }
}
