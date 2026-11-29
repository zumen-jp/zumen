//! セッションの図面の読み取り・編集・表の操作。

use super::*;
use std::borrow::Cow;
use zumen_acad::{Dwg, Dxf};
use zumen_jww::Jww;
use zumen_sdk::Lift;
use zumen_sxf::Sxf;

#[cfg(any(feature = "drawing", feature = "plugin"))]
mod batch;
mod details;
mod filters;
#[cfg(feature = "drawing")]
mod live;
mod metadata;
#[cfg(any(feature = "drawing", feature = "plugin"))]
mod prepared;
mod view;
use metadata::summary;
#[cfg(any(feature = "drawing", feature = "plugin"))]
pub(in crate::session) use prepared::quiet_lift;

impl Session {
    pub(super) fn drawing(
        &self,
        request: &DrawingRequest,
        cx: &mut Cx<'_>,
    ) -> Result<DrawingResult, Failed> {
        let (file, hash) = self.drawing_file(&request.doc, cx)?;
        let drawing = file.lift(cx).map_err(|_| Failed)?;
        summary(&drawing, Some(hash.to_string()), cx)
    }

    pub(super) fn entities(
        &mut self,
        request: &EntitiesRequest,
        cx: &mut Cx<'_>,
    ) -> Result<EntitiesResult, Failed> {
        let fields = match &request.fields {
            None => vec![EntityField::Kind, EntityField::Layer, EntityField::Source],
            Some(fields) => {
                let mut sorted = fields.clone();
                sorted.sort();
                sorted.dedup();
                if fields.is_empty() || sorted.len() != fields.len() {
                    return Err(fail(cx, invalid_value("/fields")));
                }
                sorted
            }
        };
        let region = match request.region.as_deref() {
            None => None,
            Some(&[min_x, min_y, max_x, max_y]) if min_x <= max_x && min_y <= max_y => {
                Some(Extent {
                    min_x,
                    min_y,
                    max_x,
                    max_y,
                })
            }
            Some(_) => return Err(fail(cx, invalid_value("/region"))),
        };
        if let Some(view_id) = request.view.as_deref() {
            cx.check(Kind::Work, view_id.len() as u64)
                .map_err(|stop| stopped(cx, stop))?;
            if request.place.is_some() || view::parse_view_id(view_id).is_none() {
                return Err(fail(cx, invalid_value("/view")));
            }
        }
        let (items, fields, total, next_offset) = {
            let drawing = self.lift(&request.doc, cx)?;
            let view = request
                .view
                .as_deref()
                .map(|view_id| view::resolve(view_id, &drawing, cx))
                .transpose()?;
            let filters = filters::Filters::new(request, &drawing, cx)?;
            let offset = request.offset.unwrap_or(0);
            let limit = request.limit.unwrap_or(ENTITIES_LIMIT);
            let mut page = Page {
                start: offset,
                end: offset.saturating_add(limit),
                fields,
                region,
                position: 0,
                items: Vec::new(),
                style_ids: None,
                details: None,
                filters,
            };
            if let Some(view) = &view {
                page.collect_in_view(&drawing, &view.place, &view.space.elements, Some(view), cx)?;
            } else {
                // 空間か用紙を指せば、その要素だけを返す。記号の定義の空間は、指したときだけ返す（決定 0177）
                let wanted = |place: &str| {
                    request
                        .place
                        .as_deref()
                        .is_none_or(|wanted| wanted == place)
                };
                for space in &drawing.spaces {
                    let place = id::space(space.id);
                    if wanted(&place) {
                        page.collect(&drawing, &place, &space.elements, cx)?;
                    }
                }
                if request.place.is_some() {
                    let mut definitions = id::DefinitionNamer::default();
                    for definition in &drawing.symbols {
                        cx.check(Kind::Work, 1)
                            .map_err(|stop| fail(cx, stop.to_diagnostic()))?;
                        let place = definitions.next(definition);
                        if wanted(&place) {
                            page.collect(&drawing, &place, &definition.space.elements, cx)?;
                        }
                    }
                }
                let mut sheets = id::SheetNamer::default();
                for sheet in &drawing.sheets {
                    cx.check(Kind::Work, 1)
                        .map_err(|stop| fail(cx, stop.to_diagnostic()))?;
                    let place = sheets.next(sheet);
                    if wanted(&place) {
                        page.collect(&drawing, &place, &sheet.elements, cx)?;
                    }
                }
            }
            let total = page.position;
            let next_offset = (page.end < total).then_some(page.end);
            (page.items, page.fields, total, next_offset)
        };
        match request.format {
            None | Some(messages::TableFormat::Json) => Ok(EntitiesResult {
                items,
                total,
                next_offset,
                blob: None,
            }),
            Some(format @ (messages::TableFormat::Arrow | messages::TableFormat::Tsv)) => {
                let table = crate::tabular::ops::entities(&fields, &items, cx)
                    .map_err(|stop| stopped(cx, stop))?;
                let prepared = prepare_table_blob(format, table, cx)?;
                let blob = self.push_table_blob(prepared);
                Ok(EntitiesResult {
                    items: Vec::new(),
                    total,
                    next_offset,
                    blob: Some(blob),
                })
            }
        }
    }

    /// レイヤと線種の表の項目を、ID・名前・ハッシュで返す（決定 0156）
    pub(super) fn tables(
        &mut self,
        request: &TablesRequest,
        cx: &mut Cx<'_>,
    ) -> Result<TablesResult, Failed> {
        let result = {
            let drawing = self.lift(&request.doc, cx)?;
            // 線種に添える文字が指す文字スタイルの ID（決定 0166）
            let marked = drawing.line_types.iter().any(|line_type| {
                line_type
                    .definition
                    .as_ref()
                    .is_some_and(|d| !d.marks.is_empty())
            });
            let style_ids = match marked {
                true => StyleIds::new(&drawing, cx)?,
                false => StyleIds::default(),
            };
            let mut seen = BTreeMap::new();
            let mut line_types = Vec::with_capacity(drawing.line_types.len());
            let mut line_type_ids = BTreeMap::new();
            for line_type in &drawing.line_types {
                let hash =
                    Hash::line_type_checked(line_type, cx).map_err(|stop| stopped(cx, stop))?;
                let id = table_id(id::line_type(line_type), &mut seen);
                line_type_ids
                    .entry(line_type.id)
                    .or_insert_with(|| id.clone());
                line_types.push(line_type_item(id, line_type, hash, &style_ids, cx)?);
            }
            seen.clear();
            let mut layers = Vec::with_capacity(drawing.layers.len());
            for layer in &drawing.layers {
                let hash = Hash::layer_checked(layer, cx).map_err(|stop| stopped(cx, stop))?;
                layers.push(layer_item(
                    table_id(id::layer(layer), &mut seen),
                    layer,
                    hash,
                    &line_type_ids,
                ));
            }
            seen.clear();
            let mut dimension_styles = Vec::with_capacity(drawing.dimension_styles.len());
            for (index, style) in drawing.dimension_styles.iter().enumerate() {
                let hash =
                    Hash::dimension_style_checked(style, cx).map_err(|stop| stopped(cx, stop))?;
                dimension_styles.push(dimension_style_item(
                    table_id(id::dimension_style(style, index), &mut seen),
                    style,
                    hash,
                ));
            }
            seen.clear();
            let mut text_styles = Vec::with_capacity(drawing.text_styles.len());
            for (index, style) in drawing.text_styles.iter().enumerate() {
                let hash = Hash::text_style_checked(style, cx).map_err(|stop| stopped(cx, stop))?;
                text_styles.push(text_style_item(
                    table_id(id::text_style(style, index), &mut seen),
                    style,
                    hash,
                ));
            }
            TablesResult {
                layers,
                line_types,
                dimension_styles,
                text_styles,
                symbols: metadata::symbols(&drawing, cx)?,
                table_blobs: None,
            }
        };
        match request.format {
            None | Some(messages::TableFormat::Json) => Ok(result),
            Some(format @ (messages::TableFormat::Arrow | messages::TableFormat::Tsv)) => {
                let [t_layers, t_line_types, t_dim, t_text, t_sym] =
                    crate::tabular::ops::tables(&result, cx).map_err(|stop| stopped(cx, stop))?;
                // 5 つすべての符号化が成功してから blob を登録し、途中で止まったときに部分登録を残さない
                let b_layers = prepare_table_blob(format, t_layers, cx)?;
                let b_line_types = prepare_table_blob(format, t_line_types, cx)?;
                let b_dim = prepare_table_blob(format, t_dim, cx)?;
                let b_text = prepare_table_blob(format, t_text, cx)?;
                let b_sym = prepare_table_blob(format, t_sym, cx)?;
                let layers = self.push_table_blob(b_layers);
                let line_types = self.push_table_blob(b_line_types);
                let dimension_styles = self.push_table_blob(b_dim);
                let text_styles = self.push_table_blob(b_text);
                let symbols = self.push_table_blob(b_sym);
                Ok(TablesResult {
                    layers: Vec::new(),
                    line_types: Vec::new(),
                    dimension_styles: Vec::new(),
                    text_styles: Vec::new(),
                    symbols: Vec::new(),
                    table_blobs: Some(messages::TableBlobs {
                        layers,
                        line_types,
                        dimension_styles,
                        text_styles,
                        symbols,
                    }),
                })
            }
        }
    }

    /// 変更の一覧を文書に当てて書き戻し、書き戻したファイルを blob で返す（決定 0139）
    ///
    /// 当てる前の図面モデルは、常駐させたものを移して使う。失敗したときは文書を変えないので、そのまま戻す
    #[cfg(any(feature = "drawing", feature = "plugin"))]
    pub(super) fn apply(
        &mut self,
        request: &ApplyRequest,
        cx: &mut Cx<'_>,
    ) -> Result<ApplyResult, Failed> {
        if !name::is_safe(&request.doc) {
            return Err(fail(cx, invalid_value("/doc")));
        }
        let (drawing, replay) = match self.docs.get_mut(&request.doc) {
            Some(Document::Drawing { file, hash }) => {
                // 従来の apply は失敗時に元の文書エンジンを捨てる場合がある。先に直前の編集を保存する。
                *hash = file.current_hash(*hash, cx)?;
                file.take_lift(cx).map_err(|_| Failed)?
            }
            Some(_) => return Err(fail(cx, unsupported(&request.doc, self.op))),
            None => {
                return Err(fail(
                    cx,
                    Diagnostic::new(codes::CALL_DOCUMENT_MISSING)
                        .with("name", request.doc.as_str()),
                ));
            }
        };
        let result = self.apply_lifted(request, &drawing, cx);
        if result.is_err()
            && let Some(replay) = replay
            && let Some(Document::Drawing { file, .. }) = self.docs.get_mut(&request.doc)
        {
            file.restore(drawing, replay);
        }
        result
    }

    /// 当てる前の図面モデル `drawing` で、変更の一覧を当てる。失敗したときは文書を変えない
    #[cfg(any(feature = "drawing", feature = "plugin"))]
    fn apply_lifted(
        &mut self,
        request: &ApplyRequest,
        drawing: &Drawing2D,
        cx: &mut Cx<'_>,
    ) -> Result<ApplyResult, Failed> {
        validate_symbol_add(&request.edits, cx)?;
        if batch::needed(&request.edits, cx)? {
            return self.apply_with_tables(request, drawing, cx);
        }
        let changes = changes(request, drawing, cx)?;
        if extended_copy(&request.edits, &request.doc) {
            #[cfg(feature = "drawing")]
            {
                let kept = self.take_live(&request.doc);
                let result = self.apply_on_file_with_copies(request, drawing, &changes, cx);
                if result.is_err() {
                    self.put_live(&request.doc, kept);
                }
                return result;
            }
            #[cfg(not(feature = "drawing"))]
            {
                return Err(fail(cx, unsupported(&request.doc, self.op)));
            }
        }
        // DXF・DWG・JWW・SXF は文書エンジンで当てる。当てない文書と、JWW・SXF の文書エンジンが断った変更は、
        // 今までの経路で当てる
        #[cfg(feature = "drawing")]
        let changes = match self.apply_on_engine(request, drawing, changes, cx)? {
            Ok(result) => return Ok(result),
            Err(changes) => changes,
        };
        // 今までの経路はファイルモデルを書き換えるので、文書エンジンを捨てる。断られたとき・止まったときは
        // ファイルモデルが変わらないので、文書エンジンを戻す
        #[cfg(feature = "drawing")]
        let kept = self.take_live(&request.doc);
        let result = self.apply_on_file(request, drawing, &changes, cx);
        #[cfg(feature = "drawing")]
        if result.is_err() {
            self.put_live(&request.doc, kept);
        }
        result
    }

    /// 配置先（`place`）または別文書（`from_doc`）を指定した `copy` を含む変更一覧をファイルモデルに当てる（#889）
    #[cfg(feature = "drawing")]
    fn apply_on_file_with_copies(
        &mut self,
        request: &ApplyRequest,
        drawing: &Drawing2D,
        changes: &zumen_drawing::Changes,
        cx: &mut Cx<'_>,
    ) -> Result<ApplyResult, Failed> {
        enum Staged {
            Dxf(zumen_acad::DxfFile),
            Dwg(zumen_acad::DwgFile),
            Sxf(zumen_sxf::SxfFile),
            Jww(zumen_jww::JwwFile),
        }

        let (staged, applied, bytes, hash, ids_shifted) = {
            let Some(Document::Drawing { file: dst_res, .. }) = self.docs.get(&request.doc) else {
                return Err(fail(
                    cx,
                    Diagnostic::new(codes::CALL_DOCUMENT_MISSING)
                        .with("name", request.doc.as_str()),
                ));
            };
            let dst_file = dst_res.file(cx).map_err(|_| Failed)?;
            let mut src_files = BTreeMap::new();
            for edit in &request.edits {
                if let messages::Edit::Copy(c) = edit
                    && let Some(from_doc) = c.from_doc.as_deref()
                    && from_doc != request.doc
                    && !src_files.contains_key(from_doc)
                {
                    let src_res = match self.docs.get(from_doc) {
                        Some(Document::Drawing { file, .. }) => file,
                        Some(_) => return Err(fail(cx, unsupported(from_doc, self.op))),
                        None => {
                            return Err(fail(
                                cx,
                                Diagnostic::new(codes::CALL_DOCUMENT_MISSING)
                                    .with("name", from_doc),
                            ));
                        }
                    };
                    let src_file = src_res.file(cx).map_err(|_| Failed)?;
                    src_files.insert(from_doc, src_file);
                }
            }

            let refuse_mismatch = |edit_idx: usize, fmt: &str, cx: &mut Cx<'_>| -> Failed {
                fail(
                    cx,
                    Diagnostic::new(codes::CHANGE_COPY_UNSUPPORTED)
                        .with("edit", edit_idx as u64)
                        .with("kind", "element")
                        .with("field", "format")
                        .with("value", "mismatch")
                        .with("format", fmt),
                )
            };

            let mut bytes = Vec::new();
            let mut ids_shifted = false;
            match dst_file {
                DrawingFile::Plugin(..)
                | DrawingFile::Lifted(..)
                | DrawingFile::Sima(..)
                | DrawingFile::Tiff(..) => {
                    return Err(fail(cx, unsupported(&request.doc, self.op)));
                }
                DrawingFile::Dxf(file) => {
                    let mut specs = Vec::with_capacity(request.edits.len());
                    for (idx, edit) in request.edits.iter().enumerate() {
                        match edit {
                            messages::Edit::Copy(c) => {
                                let from = match c.from_doc.as_deref() {
                                    Some(name) if name != request.doc => {
                                        match src_files.get(name) {
                                            Some(DrawingFile::Dxf(other)) => Some(other),
                                            _ => return Err(refuse_mismatch(idx, "DXF", cx)),
                                        }
                                    }
                                    _ => None,
                                };
                                specs.push(zumen_acad::CopyFrom {
                                    place: c.place.as_deref(),
                                    from,
                                });
                            }
                            _ => specs.push(zumen_acad::CopyFrom::default()),
                        }
                    }
                    let mut updated = file.snapshot(cx).map_err(|_| Failed)?;
                    let applied = updated
                        .apply_with_copies(changes, &specs, cx)
                        .map_err(|_| Failed)?;
                    Dxf::write(&updated, &mut bytes, cx).map_err(|_| Failed)?;
                    let hash =
                        Hash::document_checked(&bytes, cx).map_err(|stop| stopped(cx, stop))?;
                    if keyless(drawing, cx)? {
                        let mut quiet = Diagnostics::new();
                        let after = updated
                            .lift(&mut Cx::new(cx.budget, &mut quiet, cx.cancel))
                            .map_err(|error| match error {
                                zumen_sdk::Error::Stopped(stop) => stopped(cx, stop),
                                _ => {
                                    for diagnostic in quiet.iter() {
                                        cx.report(diagnostic.clone());
                                    }
                                    Failed
                                }
                            })?;
                        ids_shifted = record_ids_shifted(drawing, &after, changes, cx)?;
                    }
                    (Staged::Dxf(updated), applied, bytes, hash, ids_shifted)
                }
                DrawingFile::Dwg(file) => {
                    let mut specs = Vec::with_capacity(request.edits.len());
                    for (idx, edit) in request.edits.iter().enumerate() {
                        match edit {
                            messages::Edit::Copy(c) => {
                                let from = match c.from_doc.as_deref() {
                                    Some(name) if name != request.doc => {
                                        match src_files.get(name) {
                                            Some(DrawingFile::Dwg(other)) => Some(other),
                                            _ => return Err(refuse_mismatch(idx, "DWG", cx)),
                                        }
                                    }
                                    _ => None,
                                };
                                specs.push(zumen_acad::CopyFrom {
                                    place: c.place.as_deref(),
                                    from,
                                });
                            }
                            _ => specs.push(zumen_acad::CopyFrom::default()),
                        }
                    }
                    let mut updated = file.snapshot(cx).map_err(|_| Failed)?;
                    let applied = updated
                        .apply_with_copies(changes, &specs, cx)
                        .map_err(|_| Failed)?;
                    Dwg::write(&updated, &mut bytes, cx).map_err(|_| Failed)?;
                    let hash =
                        Hash::document_checked(&bytes, cx).map_err(|stop| stopped(cx, stop))?;
                    (Staged::Dwg(updated), applied, bytes, hash, false)
                }
                DrawingFile::Sxf(file, archive, _) => {
                    let fmt = match file.mode() {
                        zumen_sxf::Mode::Sfc => "SFC",
                        zumen_sxf::Mode::P21 => "P21",
                    };
                    let mut specs = Vec::with_capacity(request.edits.len());
                    for (idx, edit) in request.edits.iter().enumerate() {
                        match edit {
                            messages::Edit::Copy(c) => {
                                let from = match c.from_doc.as_deref() {
                                    Some(name) if name != request.doc => {
                                        match src_files.get(name) {
                                            Some(DrawingFile::Sxf(other, ..)) => Some(other),
                                            _ => return Err(refuse_mismatch(idx, fmt, cx)),
                                        }
                                    }
                                    _ => None,
                                };
                                specs.push(zumen_sxf::CopyFrom {
                                    place: c.place.as_deref(),
                                    from,
                                });
                            }
                            _ => specs.push(zumen_sxf::CopyFrom::default()),
                        }
                    }
                    let (updated, applied) = file
                        .applied_with_copies(changes, &specs, cx)
                        .map_err(|error| live::engine_failed(cx, error))?;
                    Sxf::write(&updated, &mut bytes, cx).map_err(|_| Failed)?;
                    if let Some(archive) = archive {
                        bytes = archive.write(&bytes).ok_or_else(|| {
                            fail(cx, Diagnostic::new(codes::SXF_ARCHIVE_UNSUPPORTED))
                        })?;
                    }
                    let hash =
                        Hash::document_checked(&bytes, cx).map_err(|stop| stopped(cx, stop))?;
                    (Staged::Sxf(updated), applied, bytes, hash, false)
                }
                DrawingFile::Jww(file) => {
                    let mut specs = Vec::with_capacity(request.edits.len());
                    for (idx, edit) in request.edits.iter().enumerate() {
                        match edit {
                            messages::Edit::Copy(c) => {
                                let from = match c.from_doc.as_deref() {
                                    Some(name) if name != request.doc => {
                                        match src_files.get(name) {
                                            Some(DrawingFile::Jww(other)) => Some(other),
                                            _ => return Err(refuse_mismatch(idx, "JWW", cx)),
                                        }
                                    }
                                    _ => None,
                                };
                                specs.push(zumen_jww::CopyFrom {
                                    place: c.place.as_deref(),
                                    from,
                                });
                            }
                            _ => specs.push(zumen_jww::CopyFrom::default()),
                        }
                    }
                    let mut updated = file.clone();
                    let (applied, shifted) = updated
                        .apply_with_copies(changes, &specs, cx)
                        .map_err(|_| Failed)?;
                    Jww::write(&updated, &mut bytes, cx).map_err(|_| Failed)?;
                    let hash =
                        Hash::document_checked(&bytes, cx).map_err(|stop| stopped(cx, stop))?;
                    ids_shifted = shifted;
                    (Staged::Jww(updated), applied, bytes, hash, ids_shifted)
                }
            }
        };

        let Some(Document::Drawing {
            file,
            hash: current_hash,
        }) = self.docs.get_mut(&request.doc)
        else {
            return Err(fail(
                cx,
                Diagnostic::new(codes::CALL_DOCUMENT_MISSING).with("name", request.doc.as_str()),
            ));
        };
        match (file.file_mut(cx).map_err(|_| Failed)?, staged) {
            (DrawingFile::Dxf(dst), Staged::Dxf(updated)) => *dst = updated,
            (DrawingFile::Dwg(dst), Staged::Dwg(updated)) => *dst = updated,
            (DrawingFile::Sxf(dst, ..), Staged::Sxf(updated)) => *dst = updated,
            (DrawingFile::Jww(dst), Staged::Jww(updated)) => *dst = updated,
            _ => return Err(fail(cx, unsupported(&request.doc, self.op))),
        }
        *current_hash = hash;
        self.blobs.push(Some(Blob {
            kind: BlobKind::File,
            bytes,
        }));
        Ok(ApplyResult {
            applied: applied
                .into_iter()
                .map(|Applied { id, hash }| messages::Applied {
                    id,
                    hash: hash.map(|hash| hash.to_string()),
                })
                .collect(),
            hash: hash.to_string(),
            ids_shifted: ids_shifted.then_some(true),
        })
    }

    /// 変更の一覧を、ファイルモデルの写しに当てて書き出す今までの経路
    #[cfg(any(feature = "drawing", feature = "plugin"))]
    fn apply_on_file(
        &mut self,
        request: &ApplyRequest,
        drawing: &Drawing2D,
        changes: &zumen_drawing::Changes,
        cx: &mut Cx<'_>,
    ) -> Result<ApplyResult, Failed> {
        let Some(Document::Drawing {
            file,
            hash: current_hash,
        }) = self.docs.get_mut(&request.doc)
        else {
            return Err(fail(
                cx,
                Diagnostic::new(codes::CALL_DOCUMENT_MISSING).with("name", request.doc.as_str()),
            ));
        };
        // 書き出しが予算や中断で止まっても、元の文書は変更しない。
        let (applied, hash, bytes, ids_shifted) = match file
            .file_for_edit(cx)
            .map_err(|_| Failed)?
        {
            DrawingFile::Plugin(doc) => {
                let (Some(plugin::Applier::Drawing(apply_fn)), Some(source_bytes)) =
                    (doc.plugin.apply, doc.bytes.as_deref())
                else {
                    return Err(fail(cx, unsupported(&request.doc, self.op)));
                };
                let Some(read_fn) = doc.plugin.drawing_reader() else {
                    return Err(fail(cx, unsupported(&request.doc, self.op)));
                };
                if changes
                    .document
                    .is_some_and(|expected| expected != *current_hash)
                {
                    return Err(fail(cx, Diagnostic::new(codes::CHANGE_DOCUMENT_STALE)));
                }
                let result = apply_fn(source_bytes, changes, cx)
                    .map_err(|error| formats::plugin_failed(cx, error))?;
                if result.applied.len() != changes.edits.len() {
                    return Err(fail(
                        cx,
                        Diagnostic::new(codes::CHANGE_REFERENCES_FAILED)
                            .with("reason", "result-count"),
                    ));
                }
                let hash =
                    Hash::document_checked(&result.bytes, cx).map_err(|stop| stopped(cx, stop))?;
                // 書き戻したバイト列から静かに読み直し、セッションの図面モデルと ID のずれを確定させる
                let after = quiet_lift(cx, |cx| read_fn(&result.bytes, cx))?;
                let ids_shifted = match result.ids_shifted {
                    Some(shifted) => shifted,
                    None => {
                        if keyless(drawing, cx)? {
                            record_ids_shifted(drawing, &after, changes, cx)?
                        } else {
                            false
                        }
                    }
                };
                cx.check(Kind::DecodedBytes, result.bytes.len() as u64)
                    .map_err(|stop| stopped(cx, stop))?;
                doc.bytes = Some(result.bytes.clone());
                doc.drawing = after;
                (result.applied, hash, result.bytes, ids_shifted)
            }
            // 図面モデルのバイナリ・SIMA・TIFF は、apply では書き戻せない（決定 0247・#374・#877）
            DrawingFile::Lifted(..) => {
                return Err(fail(cx, unsupported(&request.doc, self.op)));
            }
            #[cfg(feature = "drawing")]
            DrawingFile::Sima(..) | DrawingFile::Tiff(..) => {
                return Err(fail(cx, unsupported(&request.doc, self.op)));
            }
            #[cfg(feature = "drawing")]
            DrawingFile::Dxf(file) => {
                let mut bytes = Vec::new();
                let mut ids_shifted = false;
                let mut updated = file.snapshot(cx).map_err(|_| Failed)?;
                let applied = updated.apply(changes, cx).map_err(|_| Failed)?;
                Dxf::write(&updated, &mut bytes, cx).map_err(|_| Failed)?;
                let hash = Hash::document_checked(&bytes, cx).map_err(|stop| stopped(cx, stop))?;
                // ハンドルを持たない DXF（R12 など）の要素の ID は、レコードの番号で決まる（決定 0156、#722）
                if keyless(drawing, cx)? {
                    // 作り直しの診断は、書き戻しの診断と重なるので返さない。失敗したときだけ返す
                    let mut quiet = Diagnostics::new();
                    let lifted = updated.lift(&mut Cx::new(cx.budget, &mut quiet, cx.cancel));
                    let after = lifted.map_err(|error| match error {
                        zumen_sdk::Error::Stopped(stop) => stopped(cx, stop),
                        _ => {
                            for diagnostic in quiet.iter() {
                                cx.report(diagnostic.clone());
                            }
                            Failed
                        }
                    })?;
                    ids_shifted = record_ids_shifted(drawing, &after, changes, cx)?;
                }
                *file = updated;
                (applied, hash, bytes, ids_shifted)
            }
            #[cfg(feature = "drawing")]
            DrawingFile::Dwg(file) => {
                let mut bytes = Vec::new();
                let mut updated = file.snapshot(cx).map_err(|_| Failed)?;
                let applied = updated.apply(changes, cx).map_err(|_| Failed)?;
                Dwg::write(&updated, &mut bytes, cx).map_err(|_| Failed)?;
                let hash = Hash::document_checked(&bytes, cx).map_err(|stop| stopped(cx, stop))?;
                *file = updated;
                (applied, hash, bytes, false)
            }
            #[cfg(feature = "drawing")]
            DrawingFile::Sxf(file, archive, _) => {
                let mut bytes = Vec::new();
                // 変換で止まったときは、止まった理由を足す
                let (updated, applied) = file
                    .applied(changes, cx)
                    .map_err(|error| live::engine_failed(cx, error))?;
                Sxf::write(&updated, &mut bytes, cx).map_err(|_| Failed)?;
                if let Some(archive) = archive {
                    bytes = archive
                        .write(&bytes)
                        .ok_or_else(|| fail(cx, Diagnostic::new(codes::SXF_ARCHIVE_UNSUPPORTED)))?;
                }
                let hash = Hash::document_checked(&bytes, cx).map_err(|stop| stopped(cx, stop))?;
                *file = updated;
                (applied, hash, bytes, false)
            }
            #[cfg(feature = "drawing")]
            DrawingFile::Jww(file) => {
                let mut bytes = Vec::new();
                let mut updated = file.clone();
                let (applied, shifted) = updated.apply(changes, cx).map_err(|_| Failed)?;
                Jww::write(&updated, &mut bytes, cx).map_err(|_| Failed)?;
                let hash = Hash::document_checked(&bytes, cx).map_err(|stop| stopped(cx, stop))?;
                *file = updated;
                (applied, hash, bytes, shifted)
            }
        };
        file.finish_file_edit();
        *current_hash = hash;
        self.blobs.push(Some(Blob {
            kind: BlobKind::File,
            bytes,
        }));
        Ok(ApplyResult {
            applied: applied
                .into_iter()
                .map(|Applied { id, hash }| messages::Applied {
                    id,
                    hash: hash.map(|hash| hash.to_string()),
                })
                .collect(),
            hash: hash.to_string(),
            ids_shifted: ids_shifted.then_some(true),
        })
    }

    /// 文書を図面モデルに変換し、図面モデルのバイナリ（決定 0247）を blob で返す。元の文書の形式・系統・ハッシュも書く。
    /// 図面モデルを持つ文書は、複製せずに書く。書くときは、要素ごとに作業量を使い、中断の合図を確かめる
    pub(super) fn lift_binary(
        &mut self,
        request: &LiftRequest,
        cx: &mut Cx<'_>,
    ) -> Result<LiftResult, Failed> {
        let bytes = {
            let (doc, hash) = self.drawing_file(&request.doc, cx)?;
            let drawing = doc.lift(cx).map_err(|_| Failed)?;
            let source = binary::Source {
                format: doc.format().to_string(),
                family: doc.family().to_string(),
                hash,
            };
            binary::write(&source, &drawing, cx).map_err(|error| match error {
                binary::WriteError::Stopped(stop) => stopped(cx, stop),
                binary::WriteError::TooLarge => {
                    fail(cx, Diagnostic::new(codes::DRAWING_BINARY_SIZE_EXCEEDED))
                }
                _ => fail(cx, Diagnostic::new(codes::DRAWING_BINARY_SIZE_EXCEEDED)),
            })?
        };
        let blob = self.blobs.len() as u64;
        self.blobs.push(Some(Blob {
            kind: BlobKind::Drawing,
            bytes,
        }));
        Ok(LiftResult { blob })
    }

    /// 名前の文書の図面モデルを借りる。常駐させたものがあれば、変換し直さずに貸す（`docs/live.md`）
    pub(super) fn lift(&self, doc: &str, cx: &mut Cx<'_>) -> Result<Cow<'_, Drawing2D>, Failed> {
        if !name::is_safe(doc) {
            return Err(fail(cx, invalid_value("/doc")));
        }
        match self.document(doc, cx)? {
            Document::Drawing { file, .. } => file.lift(cx).map_err(|_| Failed),
            _ => Err(fail(cx, unsupported(doc, self.op))),
        }
    }

    pub(super) fn drawing_file(
        &self,
        doc: &str,
        cx: &mut Cx<'_>,
    ) -> Result<(&Resident, Hash), Failed> {
        if !name::is_safe(doc) {
            return Err(fail(cx, invalid_value("/doc")));
        }
        match self.document(doc, cx)? {
            Document::Drawing { file, hash } => Ok((file, file.current_hash(*hash, cx)?)),
            _ => Err(fail(cx, unsupported(doc, self.op))),
        }
    }
}

/// 配置先を指定するか、別の文書から複写する変更を含むか。
#[cfg(any(feature = "drawing", feature = "plugin"))]
fn extended_copy(edits: &[messages::Edit], doc: &str) -> bool {
    edits.iter().any(|edit| match edit {
        messages::Edit::Copy(c) => {
            c.place.is_some() || c.from_doc.as_deref().is_some_and(|from| from != doc)
        }
        _ => false,
    })
}

#[cfg(any(feature = "drawing", feature = "plugin"))]
fn validate_symbol_add(edits: &[messages::Edit], cx: &mut Cx<'_>) -> Result<(), Failed> {
    // 移せなかった ATTDEF は図面モデルの定義に現れない。どの定義の属性かを API で判定できないため、
    // 安全に属性を作れない記号の追加は拒否する。
    let mut symbol_add = None;
    for (index, edit) in edits.iter().enumerate() {
        cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
        if matches!(edit, messages::Edit::Add(edit) if matches!(edit.geometry, messages::Geometry::Symbol(_)))
        {
            symbol_add = Some(index);
            break;
        }
    }
    if let Some(index) = symbol_add {
        let diagnostics = u64::try_from(cx.diag.len()).unwrap_or(u64::MAX);
        cx.check(Kind::Work, diagnostics)
            .map_err(|stop| stopped(cx, stop))?;
        let invalid_definitions = cx.diag.iter().any(|diagnostic| {
                matches!(diagnostic.param("kind"), Some(zumen_base::Value::Text(kind)) if kind == "ATTDEF")
            });
        if invalid_definitions {
            return Err(fail(
                cx,
                invalid_value(format!("/edits/{index}/geometry/attributes")),
            ));
        }
    }
    Ok(())
}

/// 文書の点の表し方の要約（決定 0193）
fn point_style_summary(style: PointStyle) -> PointStyleSummary {
    let (size, size_kind) = match style.size {
        PointSize::Length(size) => (size, messages::PointSizeKind::Length),
        PointSize::Screen(size) => (size, messages::PointSizeKind::Screen),
        _ => (0.0, messages::PointSizeKind::Length),
    };
    PointStyleSummary {
        mark: match style.mark {
            PointMark::Dot => messages::PointMark::Dot,
            PointMark::None => messages::PointMark::None,
            PointMark::Plus => messages::PointMark::Plus,
            PointMark::Cross => messages::PointMark::Cross,
            PointMark::Tick => messages::PointMark::Tick,
            _ => messages::PointMark::None,
        },
        circle: style.circle,
        square: style.square,
        size,
        size_kind,
    }
}

/// entities の op で返す範囲と、そこまでに数えた要素
pub(super) struct Page {
    /// 返す最初の要素の位置
    pub(super) start: u64,
    /// 返す範囲の終わり（含まない）
    pub(super) end: u64,
    /// 返すフィールド。`id` のほかに返すもの
    pub(super) fields: Vec<EntityField>,
    /// 範囲がこの長方形と重なる要素だけを数える
    pub(super) region: Option<Extent>,
    /// 次に数える要素の位置
    pub(super) position: u64,
    pub(super) items: Vec<Entity>,
    /// 形の値に書くスタイルの ID。形の値を返すときに作る
    pub(super) style_ids: Option<StyleIds>,
    /// 指定されたときだけ作る、スタイルと拡張の参照の索引。
    pub(super) details: Option<details::Index>,
    /// 指定されたときだけ使う、ID・レイヤ・種類・出所の条件。
    pub(super) filters: Option<filters::Filters>,
}

impl Page {
    /// 空間か用紙の要素を数え、返す範囲にあるものを足す
    pub(super) fn collect<P: geometry::Spot + Encode>(
        &mut self,
        drawing: &Drawing2D,
        place: &str,
        elements: &[Element<P>],
        cx: &mut Cx<'_>,
    ) -> Result<(), Failed> {
        self.collect_in_view(drawing, place, elements, None, cx)
    }

    /// ビュー指定があれば可視レイヤと切り抜き範囲で絞って要素を数え、返す範囲にあるものを足す
    fn collect_in_view<P: geometry::Spot + Encode>(
        &mut self,
        drawing: &Drawing2D,
        place: &str,
        elements: &[Element<P>],
        view: Option<&view::ViewFilter<'_>>,
        cx: &mut Cx<'_>,
    ) -> Result<(), Failed> {
        let mut namer = id::Namer::new(place);
        // 引出線の注記の出所から、同じ並びの要素の ID。注記を持つ引出線の形の値を返すときに作る。同じ出所の
        // 要素が複数あれば、どれか決まらないので `None`
        let mut annotations: Option<BTreeMap<&Ref, Option<String>>> = None;
        // ID で絞るときだけ、絞る前に ID を作る。ほかは、返す範囲に入った要素だけ作る
        let ids_filtered = self
            .filters
            .as_ref()
            .is_some_and(filters::Filters::uses_ids);
        for (index, element) in elements.iter().enumerate() {
            let name = namer.name(index, element);
            let early_id = ids_filtered.then(|| namer.id(name));
            let mut bbox = None;
            // 止めたら、扱っていた要素の出所を場所に入れる（決定 0119）
            let stop_at = |cx: &mut Cx<'_>, stop: Stop| {
                let mut diagnostic = stop.to_diagnostic();
                if element.source != Ref::default() {
                    diagnostic = diagnostic.at(element.source.clone());
                }
                fail(cx, diagnostic)
            };
            if let Some(view) = view
                && !view
                    .layer_visible(element.layer, cx)
                    .map_err(|stop| stop_at(cx, stop))?
            {
                continue;
            }
            if let Some(filters) = &self.filters
                && !filters
                    .matches(early_id.as_deref().unwrap_or_default(), element, cx)
                    .map_err(|stop| stop_at(cx, stop))?
            {
                continue;
            }
            let view_clipped = view.is_some_and(view::ViewFilter::has_clip);
            if view_clipped {
                cx.check(Kind::Work, 1).map_err(|stop| stop_at(cx, stop))?;
                bbox = bounds::bbox(&element.shape);
                let Some(extent) = bbox.as_ref() else {
                    continue;
                };
                if let Some(view) = view
                    && !view
                        .overlaps_clip(extent, cx)
                        .map_err(|stop| stop_at(cx, stop))?
                {
                    continue;
                }
            }
            if let Some(region) = &self.region {
                cx.check(Kind::Work, 1).map_err(|stop| stop_at(cx, stop))?;
                if !view_clipped {
                    bbox = bounds::bbox(&element.shape);
                }
                if !bbox
                    .as_ref()
                    .is_some_and(|extent| bounds::overlaps(extent, region))
                {
                    continue;
                }
            }
            let position = self.position;
            self.position += 1;
            if position < self.start || position >= self.end {
                continue;
            }
            let id = early_id.unwrap_or_else(|| namer.id(name));
            cx.check(Kind::Work, 1).map_err(|stop| stop_at(cx, stop))?;
            let has = |field| self.fields.contains(&field);
            if self.details.is_none() && (has(EntityField::Style) || has(EntityField::Extensions)) {
                self.details = Some(
                    details::Index::new(
                        drawing,
                        has(EntityField::Style),
                        has(EntityField::Extensions),
                        cx,
                    )
                    .map_err(|error| details::failed(error, &id, &element.source, cx))?,
                );
            }
            let extension_range = self
                .details
                .as_ref()
                .filter(|_| has(EntityField::Extensions))
                .map(|index| index.extension_range(drawing, &id, cx))
                .transpose()
                .map_err(|error| details::failed(error, &id, &element.source, cx))?;
            if has(EntityField::Bbox) && self.region.is_none() && !view_clipped {
                bbox = bounds::bbox(&element.shape);
            }
            let hash_value = if has(EntityField::Hash)
                || extension_range
                    .as_ref()
                    .is_some_and(|range| !range.is_empty())
            {
                Some(Hash::element_checked(element, cx).map_err(|stop| stop_at(cx, stop))?)
            } else {
                None
            };
            let hash = hash_value
                .filter(|_| has(EntityField::Hash))
                .map(|hash| hash.to_string());
            let style = self
                .details
                .as_ref()
                .filter(|_| has(EntityField::Style))
                .map(|index| index.style(&element.style, cx))
                .transpose()
                .map_err(|error| details::failed(error, &id, &element.source, cx))?;
            let extensions = self
                .details
                .as_ref()
                .zip(extension_range)
                .map(|(index, range)| index.extensions(drawing, range, hash_value, cx))
                .transpose()
                .map_err(|error| details::failed(error, &id, &element.source, cx))?;
            // 形の値に複製する頂点と文字列の大きさを数える
            let geometry = if has(EntityField::Geometry) {
                if let Shape::Hatch(hatch) = &element.shape {
                    geometry::hatch_work(hatch, cx).map_err(|stop| stop_at(cx, stop))?;
                }
                let size = match &element.shape {
                    Shape::Polyline(line) => {
                        line.vertices.len().saturating_add(line.vertex_widths.len())
                    }
                    Shape::Curve(zumen_drawing::Edge::Spline(spline)) => spline
                        .control
                        .len()
                        .saturating_add(spline.knots.len())
                        .saturating_add(spline.weights.len())
                        .saturating_add(spline.fit.len()),
                    Shape::Text(text) => text.content.len().saturating_add(text.style.len()),
                    Shape::Formatted(text) => text.content.len().saturating_add(text.style.len()),
                    Shape::Symbol(symbol) => symbol.key.name.len(),
                    Shape::Underlay(underlay) => underlay
                        .resource
                        .path
                        .len()
                        .saturating_add(underlay.page.as_ref().map_or(0, String::len))
                        .saturating_add(underlay.clip.as_ref().map_or(0, |c| c.vertices.len())),
                    _ => 0,
                };
                cx.check(Kind::Work, u64::try_from(size).unwrap_or(u64::MAX))
                    .map_err(|stop| stop_at(cx, stop))?;
                if let Shape::Symbol(symbol) = &element.shape {
                    for attribute in &symbol.attributes {
                        let size = 1_usize
                            .saturating_add(attribute.tag.len())
                            .saturating_add(attribute.text.content.len());
                        cx.check(Kind::Work, u64::try_from(size).unwrap_or(u64::MAX))
                            .map_err(|stop| stop_at(cx, stop))?;
                    }
                }
                if self.style_ids.is_none() {
                    self.style_ids = Some(StyleIds::new(drawing, cx)?);
                }
                let annotation = match &element.shape {
                    Shape::Leader(Leader {
                        annotation: Some(annotation),
                        ..
                    }) => {
                        if annotations.is_none() {
                            let mut found = BTreeMap::new();
                            let mut namer = id::Namer::new(place);
                            for (index, element) in elements.iter().enumerate() {
                                cx.check(Kind::Work, 1).map_err(|stop| stop_at(cx, stop))?;
                                let id = namer.next(index, element);
                                found
                                    .entry(&element.source)
                                    .and_modify(|id: &mut Option<String>| *id = None)
                                    .or_insert(Some(id));
                            }
                            annotations = Some(found);
                        }
                        annotations
                            .as_ref()
                            .and_then(|found| found.get(annotation).cloned().flatten())
                    }
                    _ => None,
                };
                let geometry = geometry::geometry_of(&element.shape).map(|mut geometry| {
                    if let Some(ids) = &self.style_ids {
                        ids.fill(&mut geometry);
                    }
                    if let messages::Geometry::Leader(leader) = &mut geometry {
                        leader.annotation = annotation;
                    }
                    geometry
                });
                // 形の値で表せない要素は、黙って geometry を省かず、種類と元のレコードを示す（#884）
                if geometry.is_none() {
                    cx.report(
                        Diagnostic::new(codes::DRAWING_ENTITY_GEOMETRY_UNSUPPORTED)
                            .with("kind", kind_of(&element.shape).name())
                            .at(element.source.clone()),
                    );
                }
                geometry
            } else {
                None
            };
            self.items.push(Entity {
                id,
                kind: has(EntityField::Kind).then(|| kind_of(&element.shape)),
                layer: drawing
                    .layer(element.layer)
                    .filter(|_| has(EntityField::Layer))
                    .map(|layer| layer.name.clone()),
                source: has(EntityField::Source).then(|| Source {
                    record: element.source.record(),
                    bytes: element.source.bytes().map(|bytes| ByteRange {
                        start: bytes.start,
                        end: bytes.end,
                    }),
                    handle: match element.source.key() {
                        Some(Key::Handle(handle)) => Some(format!("{handle:X}")),
                        _ => None,
                    },
                    instance: match element.source.key() {
                        Some(Key::Instance(number)) => Some(number.to_string()),
                        _ => None,
                    },
                }),
                bbox: bbox.filter(|_| has(EntityField::Bbox)),
                hash,
                geometry,
                style,
                extensions,
            });
        }
        Ok(())
    }
}

fn kind_of<P>(shape: &Shape<P>) -> EntityKind {
    match shape {
        Shape::Line { .. } => EntityKind::Line,
        Shape::Circle { .. } => EntityKind::Circle,
        Shape::Curve(_) => EntityKind::Curve,
        Shape::Polyline(_) => EntityKind::Polyline,
        Shape::Text(_) => EntityKind::Text,
        Shape::Formatted(_) => EntityKind::FormattedText,
        Shape::Dimension(_) => EntityKind::Dimension,
        Shape::Leader(_) => EntityKind::Leader,
        Shape::Callout(_) => EntityKind::Callout,
        Shape::Table(_) => EntityKind::Table,
        Shape::Underlay(_) => EntityKind::Underlay,
        Shape::Symbol(_) => EntityKind::Symbol,
        Shape::Hatch(_) => EntityKind::Hatch,
        Shape::Point(_) => EntityKind::Point,
        _ => EntityKind::Symbol,
    }
}

/// 線分の端点と文字の基点（2 点の間に置く文字は 2 点とも）を囲む範囲。要素がなければ `None`
fn extent<P: Copy>(elements: &[Element<P>], xy: impl Fn(P) -> (f64, f64)) -> Option<Extent> {
    let points = elements.iter().flat_map(|e| match &e.shape {
        Shape::Line { start, end } => [Some(*start), Some(*end)],
        Shape::Text(text) => match text.placement {
            Placement::Anchor { point, .. } => [Some(point), None],
            Placement::Between { first, second, .. } => [Some(first), Some(second)],
        },
        Shape::Circle { .. }
        | Shape::Curve(_)
        | Shape::Polyline(_)
        | Shape::Formatted(_)
        | Shape::Dimension(_)
        | Shape::Leader(_)
        | Shape::Callout(_)
        | Shape::Table(_)
        | Shape::Underlay(_)
        | Shape::Symbol(_)
        | Shape::Hatch(_)
        | Shape::Point(_) => [None, None],
        _ => [None, None],
    });
    points.flatten().map(xy).fold(None, |extent, (x, y)| {
        Some(match extent {
            None => Extent {
                min_x: x,
                min_y: y,
                max_x: x,
                max_y: y,
            },
            Some(e) => Extent {
                min_x: e.min_x.min(x),
                min_y: e.min_y.min(y),
                max_x: e.max_x.max(x),
                max_y: e.max_y.max(y),
            },
        })
    })
}

/// キーを持たず、レコードの番号で ID が決まる要素があるか（決定 0156）。見つけたら抜ける。ID は要らないので
/// 作らずに、[`id::each_element`] と同じ順（実寸の空間、記号の定義の空間、用紙）にたどり、要素ごとに 1 数える
#[cfg(any(feature = "drawing", feature = "plugin"))]
fn keyless(drawing: &Drawing2D, cx: &mut Cx<'_>) -> Result<bool, Failed> {
    let models = drawing
        .spaces
        .iter()
        .flat_map(|space| &space.elements)
        .chain(
            drawing
                .symbols
                .iter()
                .flat_map(|symbol| &symbol.space.elements),
        )
        .map(|element| &element.source);
    let papers = drawing
        .sheets
        .iter()
        .flat_map(|sheet| &sheet.elements)
        .map(|element| &element.source);
    for source in models.chain(papers) {
        cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
        if numbered_source(source) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// キーを持たず、レコードの番号で ID が決まる要素か
#[cfg(any(feature = "drawing", feature = "plugin"))]
fn numbered(element: id::Found<'_>) -> bool {
    match element {
        id::Found::Model(element) => numbered_source(&element.source),
        id::Found::Paper(element) => numbered_source(&element.source),
    }
}

/// 出所がキーを持たず、レコードの番号を持つか
#[cfg(any(feature = "drawing", feature = "plugin"))]
fn numbered_source(source: &Ref) -> bool {
    source.key().is_none() && source.record().is_some()
}

/// 残した要素の ID が、apply の前と後でずれたか（決定 0156、#722）。キーを持たずレコードの番号で ID が決まる要素の
/// ID を、図面の順に並べて比べる。前の並びから除いた要素を抜いたものが、後の並びの頭と同じなら、ずれていない
/// （終わりに足した要素は、後ろに並ぶ）。前の要素を除くか足すか、置き換えでレコードの数が変わると、後ろの要素の
/// ID が変わるので、変えた要素も含めて並びが食い違う。値は比べないので、表の変更で要素の値が変わっても、ずれたとしない
#[cfg(any(feature = "drawing", feature = "plugin"))]
fn record_ids_shifted(
    before: &Drawing2D,
    after: &Drawing2D,
    changes: &zumen_drawing::Changes,
    cx: &mut Cx<'_>,
) -> Result<bool, Failed> {
    use std::collections::BTreeSet;
    use zumen_drawing::Edit;
    let removed: BTreeSet<&str> = changes
        .edits
        .iter()
        .filter_map(|edit| match edit {
            Edit::Remove { target } => Some(target.id.as_str()),
            _ => None,
        })
        .collect();
    let kept = numbered_ids(before, &removed, cx)?;
    let now = numbered_ids(after, &BTreeSet::new(), cx)?;
    Ok(!now.starts_with(&kept))
}

/// レコードの番号で決まる要素の ID を、図面の順に並べる。`skip` の ID は抜く
#[cfg(any(feature = "drawing", feature = "plugin"))]
fn numbered_ids(
    drawing: &Drawing2D,
    skip: &std::collections::BTreeSet<&str>,
    cx: &mut Cx<'_>,
) -> Result<Vec<String>, Failed> {
    let mut found = Vec::new();
    id::each_named(drawing, |_, namer, name, element| {
        cx.check(Kind::Work, 1)?;
        if numbered(element) {
            let id = namer.id(name);
            if !skip.contains(id.as_str()) {
                found.push(id);
            }
        }
        Ok::<(), Stop>(())
    })
    .map_err(|stop| stopped(cx, stop))?;
    Ok(found)
}
