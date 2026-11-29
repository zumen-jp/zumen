//! セッションのシーンの生成と描画。

use super::*;

impl Session {
    /// 起点から配置をたどった 2D のシーンを、blob で返す（決定 0172）
    pub(super) fn scene(
        &mut self,
        request: &SceneRequest,
        cx: &mut Cx<'_>,
    ) -> Result<SceneResult, Failed> {
        let (mut result, bytes) = self.make_scene(request.into(), cx)?;
        result.blob = self.blobs.len() as u64;
        self.blobs.push(Some(Blob {
            kind: BlobKind::Scene,
            bytes,
        }));
        Ok(result)
    }

    /// 既存の scene と同じ生成経路を共有する。予算は描画まで同じ Cx で数える。
    pub(super) fn make_scene(
        &self,
        request: scene::View<'_>,
        cx: &mut Cx<'_>,
    ) -> Result<(SceneResult, Vec<u8>), Failed> {
        scene::check(request, cx)?;
        let palette = self.palette(request.palette, cx)?;
        let fonts = self.fonts(request, cx)?;
        let drawing = self.lift(request.doc, cx)?;
        scene::scene(&drawing, request, palette, &fonts, cx)
    }

    /// シーンを作って描画し、成功した画像だけを登録する（決定 0275）。
    #[cfg(feature = "drawing")]
    pub(super) fn render(
        &mut self,
        request: &messages::RenderRequest,
        cx: &mut Cx<'_>,
    ) -> Result<messages::RenderResult, Failed> {
        let options = crate::render::options(request, cx)?;
        let (scene, bytes) = self.make_scene(request.into(), cx)?;
        let (mut result, bytes) = crate::render::render(request, &options, scene, &bytes, cx)?;
        result.blob = self.blobs.len() as u64;
        self.blobs.push(Some(Blob {
            kind: BlobKind::Image,
            bytes,
        }));
        Ok(result)
    }

    /// TIFF のページを PNG、無圧縮 TIFF と TFW、または Float32 GeoTIFF に書く。
    #[cfg(feature = "drawing")]
    pub(super) fn raster(
        &mut self,
        request: &messages::RasterRequest,
        cx: &mut Cx<'_>,
    ) -> Result<messages::RasterResult, Failed> {
        if !name::is_safe(&request.doc) {
            return Err(fail(cx, invalid_value("/doc")));
        }
        let Document::Drawing { file, .. } = self.document(&request.doc, cx)? else {
            return Err(fail(cx, unsupported(&request.doc, "raster")));
        };
        let Some(DrawingFile::Tiff(tiff)) = file.held() else {
            return Err(fail(cx, unsupported(&request.doc, "raster")));
        };
        let page = match request.page {
            None => 1_usize,
            Some(p) => match usize::try_from(p) {
                Ok(p) if p >= 1 && p <= tiff.page_count() => p,
                _ => return Err(fail(cx, invalid_value("/page"))),
            },
        };
        if page > tiff.page_count() {
            return Err(fail(cx, invalid_value("/page")));
        }
        let output = match request.format {
            None | Some(messages::RasterFormat::Png) => None,
            Some(messages::RasterFormat::Tiff) => Some(zumen_tiff::TiffOutput::Image),
            Some(messages::RasterFormat::Geotiff) => Some(zumen_tiff::TiffOutput::Elevation),
        };
        if let Some(output) = output {
            if request.max_side.is_some() {
                return Err(fail(cx, invalid_value("/max_side")));
            }
            let window = request
                .window
                .as_ref()
                .map(|w| {
                    let mut coordinate =
                        |n| u32::try_from(n).map_err(|_| fail(cx, invalid_value("/window")));
                    Ok::<_, Failed>(zumen_tiff::RasterWindow {
                        column: coordinate(w.column)?,
                        row: coordinate(w.row)?,
                        width: coordinate(w.width)?,
                        height: coordinate(w.height)?,
                    })
                })
                .transpose()?;
            let info = tiff
                .page(page - 1)
                .ok_or_else(|| fail(cx, invalid_value("/page")))?;
            let source_width = u64::from(info.width);
            let source_height = u64::from(info.height);
            let pages = tiff.page_count() as u64;
            let export = in_input_order(cx, |cx| {
                tiff.export_page(page, window, output, cx)
                    .map_err(|_| Failed)
            })?;
            let blob = self.blobs.len() as u64;
            self.blobs.push(Some(Blob {
                kind: BlobKind::Image,
                bytes: export.bytes,
            }));
            let world_file_blob = export.world_file.map(|world| {
                let index = self.blobs.len() as u64;
                self.blobs.push(Some(Blob {
                    kind: BlobKind::File,
                    bytes: world.into_bytes(),
                }));
                index
            });
            return Ok(messages::RasterResult {
                width: u64::from(export.width),
                height: u64::from(export.height),
                source_width,
                source_height,
                page: page as u64,
                pages,
                blob,
                world_file_blob,
            });
        }
        if request.window.is_some() {
            return Err(fail(cx, invalid_value("/window")));
        }
        let max_side = match request.max_side {
            None => None,
            Some(s) => match u32::try_from(s) {
                Ok(s) if (1..=16_384).contains(&s) => Some(s),
                _ => return Err(fail(cx, invalid_value("/max_side"))),
            },
        };
        let png = in_input_order(cx, |cx| match tiff.encode_raster_png(page, max_side, cx) {
            Ok(png) => Ok(png),
            Err(zumen_sdk::Error::Unsupported) => {
                Err(fail(cx, unsupported(&request.doc, "raster")))
            }
            Err(_) => Err(Failed),
        })?;
        let blob = self.blobs.len() as u64;
        self.blobs.push(Some(Blob {
            kind: BlobKind::Image,
            bytes: png.bytes,
        }));
        Ok(messages::RasterResult {
            width: u64::from(png.width),
            height: u64::from(png.height),
            source_width: u64::from(png.source_width),
            source_height: u64::from(png.source_height),
            page: png.page as u64,
            pages: png.pages as u64,
            blob,
            world_file_blob: None,
        })
    }

    /// シーンの文字を置くフォントの入力を読む（決定 0188）
    pub(super) fn fonts(
        &self,
        request: scene::View<'_>,
        cx: &mut Cx<'_>,
    ) -> Result<zumen_scene::FontSet<'_>, Failed> {
        let mut set = zumen_scene::FontSet::default();
        for (index, font) in request.fonts.into_iter().flatten().enumerate() {
            let pointer = format!("/fonts/{index}/input");
            if !name::is_safe(&font.input) {
                return Err(fail(cx, invalid_value(pointer)));
            }
            let Some(bytes) = self.inputs.get(&font.input) else {
                return Err(fail(cx, input_missing(&font.input)));
            };
            let number = u32::try_from(font.index.unwrap_or(0)).unwrap_or(u32::MAX);
            let face = match zumen_text::Typeface::parse(bytes, number, cx) {
                Ok(face) => face,
                Err(zumen_text::TypefaceError::Budget(stop)) => {
                    return Err(fail(cx, stop.to_diagnostic()));
                }
                Err(zumen_text::TypefaceError::Invalid) => {
                    return Err(fail(cx, invalid_value(pointer)));
                }
            };
            if !set.add(font.name.as_deref(), face) {
                let pointer = match font.name {
                    Some(_) => format!("/fonts/{index}/name"),
                    None => format!("/fonts/{index}"),
                };
                return Err(fail(cx, invalid_value(pointer)));
            }
        }
        for (key, reference) in request.heights.into_iter().flatten() {
            set.declare(key, scene::reference(*reference));
        }
        Ok(set)
    }

    /// 色の表の入力を読む。名前がなければ空の表
    pub(super) fn palette(
        &self,
        name: Option<&str>,
        cx: &mut Cx<'_>,
    ) -> Result<zumen_scene::Palette, Failed> {
        let Some(name) = name else {
            return Ok(zumen_scene::Palette::default());
        };
        if name == "builtin:cad-v1" {
            cx.check(Kind::Work, 1).map_err(|stop| stopped(cx, stop))?;
            return Ok(zumen_scene::Palette::cad());
        }
        if !name::is_safe(name) {
            return Err(fail(cx, invalid_value("/palette")));
        }
        let Some(bytes) = self.inputs.get(name) else {
            return Err(fail(cx, input_missing(name)));
        };
        scene::palette(bytes).ok_or_else(|| fail(cx, invalid_value("/palette")))
    }
}
