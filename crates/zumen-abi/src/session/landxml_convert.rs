//! 土木モデルの新規書き出しと見積もり。
use super::*;
use zumen_landxml::export::{Output, Project};
use zumen_sdk::{Error, Lift};

impl Session {
    fn prepare_landxml(
        &self,
        doc: &str,
        to: &str,
        settings: Option<&messages::LandxmlOutput>,
        limit: u64,
        cx: &mut Cx<'_>,
    ) -> Result<(Output, Hash), Failed> {
        if !name::is_safe(to) {
            return Err(fail(cx, invalid_value("/to")));
        }
        self.check_new_document(to, cx)?;
        let options = settings.ok_or_else(|| fail(cx, invalid_value("/landxml")))?;
        let project = Project {
            name: &options.project,
            phase: &options.project_phase,
            date: &options.date,
            time: &options.time,
        };
        cx.check(
            Kind::Work,
            (project.name.len() as u64).saturating_add(project.phase.len() as u64),
        )
        .map_err(|s| stopped(cx, s))?;
        if let Some(field) = project.invalid_field() {
            return Err(fail(cx, invalid_value(format!("/landxml/{field}"))));
        }
        let model = self.civil_model(doc, "/doc", self.op, cx)?;
        let output =
            zumen_landxml::export::write(&model, &project, limit, cx).map_err(|e| match e {
                Error::Stopped(s) => stopped(cx, s),
                _ => fail(
                    cx,
                    Diagnostic::new(codes::LANDXML_VALUE_INVALID)
                        .with("element", "LandXML")
                        .with("field", "output"),
                ),
            })?;
        let hash = Hash::document_checked(&output.bytes, cx).map_err(|s| stopped(cx, s))?;
        Ok((output, hash))
    }

    pub(super) fn convert_landxml(
        &mut self,
        r: &ConvertRequest,
        cx: &mut Cx<'_>,
    ) -> Result<ConvertResult, Failed> {
        let (output, hash) = self.prepare_landxml(&r.doc, &r.to, r.landxml.as_ref(), 0, cx)?;
        let model = zumen_landxml::LandXml::read(&output.bytes, cx)
            .and_then(|file| file.lift(cx))
            .map_err(|e| match e {
                Error::Stopped(s) => stopped(cx, s),
                _ => Failed,
            })?;
        self.docs
            .insert(r.to.clone(), Document::Civil(Box::new(model)));
        self.blobs.push(Some(Blob {
            kind: BlobKind::File,
            bytes: output.bytes,
        }));
        Ok(ConvertResult {
            doc: r.to.clone(),
            format: r.format.clone(),
            elements: output.elements,
            hash: hash.to_string(),
        })
    }

    pub(super) fn estimate_landxml(
        &self,
        r: &messages::ConvertEstimateRequest,
        cx: &mut Cx<'_>,
    ) -> Result<messages::ConvertEstimateResult, Failed> {
        let (output, hash) = self.prepare_landxml(
            &r.doc,
            &r.to,
            r.landxml.as_ref(),
            r.limit.unwrap_or(100),
            cx,
        )?;
        Ok(messages::ConvertEstimateResult {
            estimate: super::conversion_ops::conversion_estimate(
                &r.to,
                &r.format,
                hash,
                output.elements,
                output.report,
                None,
            ),
        })
    }
}
