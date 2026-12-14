//! 保存と文書ハッシュが必要になるまで、確定した変更を文書エンジンに持つ。

use super::*;
use crate::changes::changes_at;

impl Session {
    pub(in crate::session) fn apply_deferred(
        &mut self,
        request: &messages::ApplyDeferredRequest,
        cx: &mut Cx<'_>,
    ) -> Result<messages::ApplyDeferredResult, Failed> {
        let doc = &request.doc;
        if !name::is_safe(doc) {
            return Err(fail(cx, invalid_value("/doc")));
        }
        let threads = self.threads;
        let document = self.docs.get_mut(doc).ok_or_else(|| {
            fail(
                cx,
                Diagnostic::new(codes::CALL_DOCUMENT_MISSING).with("name", doc.as_str()),
            )
        })?;
        let Document::Drawing { file, hash } = document else {
            return Err(fail(cx, unsupported(doc, self.op)));
        };
        if !served(file) {
            return Err(fail(cx, unsupported(doc, self.op)));
        }
        let drawing = file.lift(cx).map_err(|_| Failed)?;
        validate_symbol_add(&request.edits, cx)?;
        // 新しい表への参照と別の場所への複写には、ファイルモデルを作業用に保存する経路が要る。
        if batch::needed(&request.edits, cx)? || extended_copy(&request.edits, doc) {
            return Err(fail(cx, unsupported(doc, self.op)));
        }
        let mut changes = changes_at(
            &request.edits,
            request.hash.as_deref(),
            &drawing,
            &drawing,
            0,
            cx,
        )?;
        if let Some(expected) = changes.document.take()
            && expected != file.current_hash(*hash, cx)?
        {
            return Err(fail(cx, Diagnostic::new(codes::CHANGE_DOCUMENT_STALE)));
        }
        let numbered =
            file.format() == "dxf" && !changes.edits.is_empty() && keyless(&drawing, cx)?;
        drop(drawing);
        let mut live = match file.take_live() {
            Live::Absent => open(file.file(cx).map_err(|_| Failed)?, threads, cx)?,
            live => live,
        };
        // 失敗する処理は確定の前に終える。拒否・予算停止なら直前の未保存の状態を戻す。
        let attempt = (|| match &mut live {
            Live::Acad(engine) => {
                let (kind, objects) = match engine.format() {
                    LiveFormat::Dwg => (SavedKind::Dwg, Some(dwg_object_diagnostics(engine, cx)?)),
                    _ => (SavedKind::Dxf, None),
                };
                let applied = apply_acad(engine, objects, &changes, cx)?;
                engine.set_source_layout(SourceLayout::Full);
                engine.clear_history();
                Ok((applied, numbered, kind))
            }
            Live::Jww(engine) => {
                let (applied, shifted) = engine
                    .apply(&changes, cx)
                    .map_err(|error| engine_failed(cx, error))?;
                engine.clear_history();
                Ok((applied, shifted, SavedKind::Jww))
            }
            Live::Sxf(engine) => {
                let applied = engine
                    .apply(&changes, cx)
                    .map_err(|error| engine_failed(cx, error))?;
                engine.clear_history();
                Ok((applied, false, file.take_sxf_parts()))
            }
            _ => Err(fail(cx, unsupported(doc, self.op))),
        })();
        let (applied, check_ids, kind) = match attempt {
            Ok(done) => done,
            Err(error) => {
                file.put_live(live);
                return Err(error);
            }
        };
        file.commit_live(Saved::deferred(kind), None, None, live);
        Ok(messages::ApplyDeferredResult {
            applied: applied
                .into_iter()
                .map(|Applied { id, hash }| messages::Applied {
                    id,
                    hash: hash.map(|hash| hash.to_string()),
                })
                .collect(),
            check_ids,
        })
    }

    pub(in crate::session) fn save_deferred(
        &mut self,
        request: &messages::SaveDeferredRequest,
        cx: &mut Cx<'_>,
    ) -> Result<messages::SaveDeferredResult, Failed> {
        let doc = &request.doc;
        if !name::is_safe(doc) {
            return Err(fail(cx, invalid_value("/doc")));
        }
        let Document::Drawing { file, .. } = self.document(doc, cx)? else {
            return Err(fail(cx, unsupported(doc, self.op)));
        };
        let (data, hash) = file
            .deferred_output(cx)?
            .ok_or_else(|| fail(cx, unsupported(doc, self.op)))?;
        let size = data.len() as u64;
        cx.check(Kind::Work, size)
            .and_then(|()| cx.check(Kind::DecodedBytes, size))
            .map_err(|stop| stopped(cx, stop))?;
        let bytes = data.to_vec();
        let blob = self.blobs.len() as u64;
        self.blobs.push(Some(Blob {
            kind: BlobKind::File,
            bytes,
        }));
        Ok(messages::SaveDeferredResult {
            blob,
            hash: hash.to_string(),
        })
    }
}
