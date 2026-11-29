//! 建物（地図変換付き IFC）・地物（CityGML など）・点群（LAS・LAZ など）・地形（TIN・DEM）から
//! OGC 3D Tiles 1.1 タイルセット（`tileset.json` と GLB タイル群）を書き出す（#941）。

use super::*;
use crate::messages::{
    Tiles3dBoundingVolume as ApiBoundingVolume, Tiles3dContentKind,
    Tiles3dCoordinateMode as ApiCoordMode, Tiles3dCounts as ApiCounts, Tiles3dExportRequest,
    Tiles3dExportResult, Tiles3dHeightReference, Tiles3dPartition as ApiPartition,
    Tiles3dTileEntry,
};
use zumen_crs::{Crs, Grid, MapConversion, UtmZone, VerticalCrs};
use zumen_scene3d::{
    DEFAULT_MAX_DEPTH, DEFAULT_MAX_POINTS_PER_TILE, DEFAULT_MAX_TILES,
    DEFAULT_MAX_TRIANGLES_PER_TILE, Tiles3dBoundingVolume, Tiles3dCoordinateMode, Tiles3dGeoref,
    Tiles3dHeightTransform, Tiles3dOptions, Tiles3dOutput, Tiles3dPartition, Tiles3dSourceCrs,
};

fn metre_unit() -> BuildingUnit {
    BuildingUnit {
        kind: "LENGTHUNIT".into(),
        name: "METRE".into(),
        prefix: None,
        scale: None,
    }
}

fn map_coord_mode(mode: Tiles3dCoordinateMode) -> ApiCoordMode {
    match mode {
        Tiles3dCoordinateMode::Ecef => ApiCoordMode::Ecef,
        Tiles3dCoordinateMode::Local => ApiCoordMode::Local,
    }
}

fn map_partition(part: Tiles3dPartition) -> ApiPartition {
    match part {
        Tiles3dPartition::Quadtree => ApiPartition::Quadtree,
        Tiles3dPartition::Octree => ApiPartition::Octree,
    }
}

fn map_bounding_volume(bv: Tiles3dBoundingVolume) -> ApiBoundingVolume {
    match bv {
        Tiles3dBoundingVolume::Box => ApiBoundingVolume::Box,
        Tiles3dBoundingVolume::Region => ApiBoundingVolume::Region,
    }
}

/// 入力文書から読み取った高さ基準。
enum SourceVertical {
    Ellipsoidal(Option<u64>),
    Orthometric(Option<u64>),
    Unsupported(String),
    Missing,
}

impl SourceVertical {
    fn epsg(&self) -> Option<u64> {
        match self {
            Self::Ellipsoidal(e) | Self::Orthometric(e) => *e,
            Self::Unsupported(_) | Self::Missing => None,
        }
    }
}

#[cfg(feature = "bim")]
fn parse_ifc_vertical_datum(raw: Option<&str>) -> SourceVertical {
    let Some(text) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return SourceVertical::Missing;
    };
    if let Some(vcrs) = VerticalCrs::from_name(text) {
        return SourceVertical::Orthometric(Some(u64::from(vcrs.epsg())));
    }
    let upper = text.to_ascii_uppercase();
    if upper == "EPSG:4979"
        || upper == "ELLIPSOIDAL"
        || upper == "WGS 84"
        || upper == "WGS84"
        || upper == "GRS80"
        || upper == "ITRF"
    {
        return SourceVertical::Ellipsoidal(Some(4979));
    }
    if upper == "T.P." || upper == "TP" || upper == "TOKYO PEIL" || upper.contains("JGD2011") {
        return SourceVertical::Orthometric(Some(6695));
    }
    if upper.contains("JGD2024") {
        return SourceVertical::Orthometric(Some(11317));
    }
    SourceVertical::Unsupported(text.to_owned())
}

fn resolve_height_transform<'a>(
    source: &SourceVertical,
    request: &Tiles3dExportRequest,
    geoid_grid: Option<&'a Grid>,
    cx: &mut Cx<'_>,
) -> Result<Tiles3dHeightTransform<'a>, Failed> {
    match source {
        SourceVertical::Unsupported(datum) => Err(fail(
            cx,
            Diagnostic::new(codes::TILES3D_HEIGHT_DATUM_UNSUPPORTED).with("datum", datum.as_str()),
        )),
        SourceVertical::Ellipsoidal(_) => {
            if request.geoid.is_some() {
                return Err(fail(cx, invalid_value("/geoid")));
            }
            if request.geoid_offset.is_some() {
                return Err(fail(cx, invalid_value("/geoid_offset")));
            }
            Ok(Tiles3dHeightTransform::Ellipsoidal)
        }
        SourceVertical::Orthometric(_) => {
            if let Some(grid) = geoid_grid {
                Ok(Tiles3dHeightTransform::GeoidGrid(grid))
            } else if let Some(offset) = request.geoid_offset {
                Ok(Tiles3dHeightTransform::ConstantOffset(offset))
            } else {
                Ok(Tiles3dHeightTransform::OrthometricUnadjusted)
            }
        }
        SourceVertical::Missing => match request.height_reference {
            None if geoid_grid.is_none() && request.geoid_offset.is_none() => Err(fail(
                cx,
                Diagnostic::new(codes::TILES3D_HEIGHT_DATUM_MISSING),
            )),
            Some(Tiles3dHeightReference::Ellipsoidal) => {
                if request.geoid.is_some() {
                    return Err(fail(cx, invalid_value("/geoid")));
                }
                if request.geoid_offset.is_some() {
                    return Err(fail(cx, invalid_value("/geoid_offset")));
                }
                cx.report(
                    Diagnostic::new(codes::TILES3D_HEIGHT_DATUM_ASSUMED)
                        .with("reference", "ellipsoidal"),
                );
                Ok(Tiles3dHeightTransform::Ellipsoidal)
            }
            Some(Tiles3dHeightReference::Orthometric) | None => {
                cx.report(
                    Diagnostic::new(codes::TILES3D_HEIGHT_DATUM_ASSUMED)
                        .with("reference", "orthometric"),
                );
                if let Some(grid) = geoid_grid {
                    Ok(Tiles3dHeightTransform::GeoidGrid(grid))
                } else if let Some(offset) = request.geoid_offset {
                    Ok(Tiles3dHeightTransform::ConstantOffset(offset))
                } else {
                    Ok(Tiles3dHeightTransform::OrthometricUnadjusted)
                }
            }
        },
    }
}

fn base_options<'a>(
    request: &Tiles3dExportRequest,
    unit_scale: f64,
    default_partition: Tiles3dPartition,
    georef: Tiles3dGeoref<'a>,
) -> Tiles3dOptions<'a> {
    let partition = match request.partition {
        Some(ApiPartition::Quadtree) => Tiles3dPartition::Quadtree,
        Some(ApiPartition::Octree) => Tiles3dPartition::Octree,
        None => default_partition,
    };
    let bounding_volume = match request.bounding_volume {
        Some(ApiBoundingVolume::Box) | None => Tiles3dBoundingVolume::Box,
        Some(ApiBoundingVolume::Region) => Tiles3dBoundingVolume::Region,
    };
    Tiles3dOptions {
        unit_scale,
        georef,
        partition,
        bounding_volume,
        max_depth: request
            .max_depth
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(DEFAULT_MAX_DEPTH),
        max_tiles: request
            .max_tiles
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(DEFAULT_MAX_TILES),
        max_triangles_per_tile: request
            .max_triangles_per_tile
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(DEFAULT_MAX_TRIANGLES_PER_TILE),
        max_points_per_tile: request
            .max_points_per_tile
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(DEFAULT_MAX_POINTS_PER_TILE),
        include_metadata: request.include_metadata.unwrap_or(true),
    }
}

/// すべてのタイルが成功した後にだけ `session.blobs` へ一括登録する（原子性保証）。
#[allow(clippy::too_many_arguments)]
fn register_result(
    session: &mut Session,
    request: &Tiles3dExportRequest,
    content_kind: Tiles3dContentKind,
    source_crs: Option<String>,
    height_crs: Option<u64>,
    source_unit: BuildingUnit,
    lod: Option<u64>,
    tolerance: Option<f64>,
    truncated: Option<bool>,
    output: Tiles3dOutput,
) -> Tiles3dExportResult {
    let tileset_blob = session.blobs.len() as u64;
    session.blobs.push(Some(Blob {
        kind: BlobKind::File,
        bytes: output.tileset_json,
    }));

    let mut tile_entries = Vec::with_capacity(output.tiles.len());
    for tile in output.tiles {
        let blob_id = session.blobs.len() as u64;
        let len = tile.bytes.len() as u64;
        session.blobs.push(Some(Blob {
            kind: BlobKind::File,
            bytes: tile.bytes,
        }));
        tile_entries.push(Tiles3dTileEntry {
            uri: tile.uri,
            blob: blob_id,
            depth: u64::from(tile.depth),
            vertices: tile.vertices,
            triangles: tile.triangles,
            points: tile.points,
            bytes: len,
        });
    }

    Tiles3dExportResult {
        doc: request.doc.clone(),
        content_kind,
        coordinate_mode: map_coord_mode(output.coordinate_mode),
        partition: map_partition(output.partition),
        bounding_volume: map_bounding_volume(output.bounding_volume),
        source_crs,
        height_crs,
        source_unit,
        unit: messages::Unit::Meter,
        root_transform: output.root_transform.to_vec(),
        extent: output.extent.map(output_box),
        region: output.region.map(|r| r.to_vec()),
        lod,
        tolerance,
        truncated,
        counts: ApiCounts {
            tiles: output.counts.tiles,
            max_depth: output.counts.max_depth,
            elements: output.counts.elements,
            materials: output.counts.materials,
            vertices: output.counts.vertices,
            triangles: output.counts.triangles,
            points: output.counts.points,
        },
        tileset_blob,
        tiles: tile_entries,
    }
}

fn tiles3d_error(cx: &mut Cx<'_>, error: Error) -> Failed {
    match error {
        Error::Stopped(stop) => stopped(cx, stop),
        Error::Invalid("geoid_missing") => Failed,
        Error::Invalid(reason) => fail(
            cx,
            Diagnostic::new(codes::SCENE3D_VALUE_INVALID).with("reason", reason),
        ),
        _ => fail(
            cx,
            Diagnostic::new(codes::SCENE3D_VALUE_INVALID).with("reason", "unknown"),
        ),
    }
}

impl Session {
    pub(in crate::session) fn tiles3d_export(
        &mut self,
        request: &Tiles3dExportRequest,
        cx: &mut Cx<'_>,
    ) -> Result<Tiles3dExportResult, Failed> {
        if !name::is_safe(&request.doc) {
            return Err(fail(cx, invalid_value("/doc")));
        }
        if request
            .tolerance
            .is_some_and(|v| !v.is_finite() || v <= 0.0)
        {
            return Err(fail(cx, invalid_value("/tolerance")));
        }
        if request.geoid.is_some() && request.geoid_offset.is_some() {
            return Err(fail(cx, invalid_value("/geoid_offset")));
        }
        if request.geoid_offset.is_some_and(|v| !v.is_finite()) {
            return Err(fail(cx, invalid_value("/geoid_offset")));
        }
        let is_local = request.coordinate_mode == Some(ApiCoordMode::Local);
        if is_local {
            if request.bounding_volume == Some(ApiBoundingVolume::Region) {
                return Err(fail(cx, invalid_value("/bounding_volume")));
            }
            if request.height_reference.is_some() {
                return Err(fail(cx, invalid_value("/height_reference")));
            }
            if request.geoid.is_some() {
                return Err(fail(cx, invalid_value("/geoid")));
            }
            if request.geoid_offset.is_some() {
                return Err(fail(cx, invalid_value("/geoid_offset")));
            }
        }

        let geoid_grid = if let Some(geoid_name) = request.geoid.as_deref() {
            let bytes = self.input(geoid_name, "/geoid", cx)?;
            match Grid::read(bytes, cx) {
                Ok(grid) => Some(grid),
                Err(zumen_base::Error::Stopped(stop)) => return Err(stopped(cx, stop)),
                Err(_) => return Err(Failed),
            }
        } else {
            None
        };

        let doc_kind = match self.document(&request.doc, cx)? {
            Document::Building { .. } => Tiles3dDocKind::Building,
            Document::Civil(_) => Tiles3dDocKind::Civil,
            Document::Cloud(_) => Tiles3dDocKind::Cloud,
            _ => {
                #[cfg(any(feature = "civil", feature = "pointcloud"))]
                if self.is_projected_dem(&request.doc) {
                    Tiles3dDocKind::Dem
                } else {
                    Tiles3dDocKind::Geo
                }
                #[cfg(not(any(feature = "civil", feature = "pointcloud")))]
                {
                    return Err(fail(cx, unsupported(&request.doc, "tiles3d_export")));
                }
            }
        };

        match doc_kind {
            Tiles3dDocKind::Building => {
                #[cfg(feature = "bim")]
                {
                    self.tiles3d_building(request, geoid_grid.as_ref(), cx)
                }
                #[cfg(not(feature = "bim"))]
                {
                    Err(fail(cx, unsupported(&request.doc, "tiles3d_export")))
                }
            }
            Tiles3dDocKind::Civil => {
                #[cfg(any(feature = "civil", feature = "pointcloud"))]
                {
                    self.tiles3d_civil_tin(request, geoid_grid.as_ref(), cx)
                }
                #[cfg(not(any(feature = "civil", feature = "pointcloud")))]
                {
                    Err(fail(cx, unsupported(&request.doc, "tiles3d_export")))
                }
            }
            Tiles3dDocKind::Cloud => {
                #[cfg(feature = "pointcloud")]
                {
                    self.tiles3d_pointcloud(request, geoid_grid.as_ref(), cx)
                }
                #[cfg(not(feature = "pointcloud"))]
                {
                    Err(fail(cx, unsupported(&request.doc, "tiles3d_export")))
                }
            }
            #[cfg(any(feature = "civil", feature = "pointcloud"))]
            Tiles3dDocKind::Dem => self.tiles3d_dem(request, geoid_grid.as_ref(), cx),
            #[cfg(any(feature = "civil", feature = "pointcloud"))]
            Tiles3dDocKind::Geo => {
                #[cfg(feature = "civil")]
                {
                    self.tiles3d_geo(request, geoid_grid.as_ref(), cx)
                }
                #[cfg(not(feature = "civil"))]
                {
                    Err(fail(cx, unsupported(&request.doc, "tiles3d_export")))
                }
            }
        }
    }

    #[cfg(feature = "bim")]
    fn tiles3d_building(
        &mut self,
        request: &Tiles3dExportRequest,
        geoid_grid: Option<&Grid>,
        cx: &mut Cx<'_>,
    ) -> Result<Tiles3dExportResult, Failed> {
        for (present, pointer) in [
            (request.zone.is_some(), "/zone"),
            (request.lod.is_some(), "/lod"),
            (request.limit.is_some(), "/limit"),
        ] {
            if present {
                return Err(fail(cx, invalid_value(pointer)));
            }
        }
        let region = request
            .r#box
            .as_ref()
            .map(|b| box_value(b, cx))
            .transpose()?;
        let element_ids = ids(request.ids.as_deref(), "/ids", cx)?;
        let storeys = ids(request.storeys.as_deref(), "/storeys", cx)?;
        let model = self.model(&request.doc, "tiles3d_export", cx)?;
        let vertical_raw = model.file.as_ref().and_then(|f| f.map_vertical_datum());
        let source_vertical = parse_ifc_vertical_datum(vertical_raw.as_deref());
        let is_local = request.coordinate_mode == Some(ApiCoordMode::Local);

        // 座標参照系と高さ基準を形状展開より先に確かめる
        let (georef, source_crs, height_crs) = if is_local {
            let crs_str = model
                .building
                .document
                .map
                .as_ref()
                .and_then(|m| m.crs_name.clone());
            (Tiles3dGeoref::Local, crs_str, source_vertical.epsg())
        } else {
            let Some(map) = model.building.document.map.as_ref() else {
                return Err(fail(cx, Diagnostic::new(codes::TILES3D_CRS_MISSING)));
            };
            let Some(crs_name) = map
                .crs_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            else {
                return Err(fail(cx, Diagnostic::new(codes::TILES3D_CRS_MISSING)));
            };
            let conv = MapConversion {
                eastings: map.eastings,
                northings: map.northings,
                orthogonal_height: map.height,
                x_axis_abscissa: map.x_axis_abscissa.unwrap_or(1.0),
                x_axis_ordinate: map.x_axis_ordinate.unwrap_or(0.0),
                scale: map.scale.unwrap_or(1.0),
            };
            let (source, canonical_crs) = if let Some(Crs::Plane(zone)) = Crs::from_name(crs_name) {
                (
                    Tiles3dSourceCrs::Plane {
                        zone,
                        map: Some(conv),
                    },
                    format!("EPSG:{}", zone.epsg()),
                )
            } else if let Some(utm) = UtmZone::from_name(crs_name) {
                (
                    Tiles3dSourceCrs::Utm {
                        utm,
                        map: Some(conv),
                    },
                    format!("EPSG:{}", utm.epsg()),
                )
            } else {
                return Err(fail(
                    cx,
                    Diagnostic::new(codes::TILES3D_CRS_UNSUPPORTED).with("crs", crs_name),
                ));
            };
            let height_tx = resolve_height_transform(&source_vertical, request, geoid_grid, cx)?;
            (
                Tiles3dGeoref::Ecef {
                    source,
                    height: height_tx,
                },
                Some(canonical_crs),
                source_vertical.epsg(),
            )
        };

        let mut geometry;
        let building = if let Some(file) = &model.file {
            geometry = file.lift_geometry(cx).map_err(|_| Failed)?;
            zumen_scene3d::resolve_building_styles(&mut geometry, cx)
                .map_err(|e| scene_error(cx, e))?;
            &geometry
        } else {
            &model.building
        };
        let unit = building
            .document
            .units
            .iter()
            .find(|u| u.kind == "LENGTHUNIT")
            .ok_or_else(|| scene_error(cx, Error::Invalid("unit_missing")))?;
        let unit_scale = zumen_building::evaluation::length_scale(unit)
            .map_err(|e| scene_error(cx, e.into()))?;
        cx.check(Kind::DecodedBytes, 1024 + request.doc.len() as u64)
            .map_err(|s| stopped(cx, s))?;

        let source_unit = BuildingUnit {
            kind: unit.kind.clone(),
            prefix: unit.prefix.clone(),
            name: unit.name.clone(),
            scale: unit.scale,
        };

        let options = Options {
            storeys: storeys.as_deref(),
            classes: request.classes.as_deref(),
            ids: element_ids.as_deref(),
            region,
            tolerance: request.tolerance,
            ..Options::default()
        };
        let scene = zumen_scene3d::build(building, options, cx).map_err(|e| scene_error(cx, e))?;
        let tiles_opts = base_options(request, unit_scale, Tiles3dPartition::Quadtree, georef);
        let output = zumen_scene3d::export_tiles3d_mesh(&scene.data, tiles_opts, cx)
            .map_err(|e| tiles3d_error(cx, e))?;

        Ok(register_result(
            self,
            request,
            Tiles3dContentKind::Mesh,
            source_crs,
            height_crs,
            source_unit,
            None,
            Some(scene.tolerance),
            None,
            output,
        ))
    }

    #[cfg(feature = "civil")]
    fn tiles3d_geo(
        &mut self,
        request: &Tiles3dExportRequest,
        geoid_grid: Option<&Grid>,
        cx: &mut Cx<'_>,
    ) -> Result<Tiles3dExportResult, Failed> {
        for (present, pointer) in [
            (request.storeys.is_some(), "/storeys"),
            (request.limit.is_some(), "/limit"),
        ] {
            if present {
                return Err(fail(cx, invalid_value(pointer)));
            }
        }
        let zone = request
            .zone
            .map(|number| {
                u8::try_from(number)
                    .ok()
                    .and_then(zumen_crs::Zone::new)
                    .ok_or_else(|| fail(cx, invalid_value("/zone")))
            })
            .transpose()?;
        let lod = request
            .lod
            .map(|number| {
                u8::try_from(number)
                    .ok()
                    .filter(|n| *n <= 4)
                    .ok_or_else(|| fail(cx, invalid_value("/lod")))
            })
            .transpose()?;
        let region = request
            .r#box
            .as_ref()
            .map(|b| box_value(b, cx))
            .transpose()?;
        cx.check(Kind::DecodedBytes, 1024 + request.doc.len() as u64)
            .map_err(|s| stopped(cx, s))?;

        let model = self.geo_model(&request.doc, "tiles3d_export", cx)?;
        let is_local = request.coordinate_mode == Some(ApiCoordMode::Local);
        let source_vertical = match model.height {
            Some(v) => SourceVertical::Orthometric(Some(u64::from(v.epsg()))),
            None => SourceVertical::Missing,
        };

        // 水平 CRS を先に検査する（不明・非対応は形状評価前に拒む）。
        let Some(model_crs) = model.crs else {
            return Err(fail(cx, Diagnostic::new(codes::TILES3D_CRS_MISSING)));
        };
        if !is_local && !matches!(model_crs, Crs::Plane(_) | Crs::Geographic | Crs::Wgs84) {
            return Err(fail(
                cx,
                Diagnostic::new(codes::TILES3D_CRS_UNSUPPORTED)
                    .with("crs", format!("EPSG:{}", model_crs.epsg())),
            ));
        }

        let height_tx = if is_local {
            None
        } else {
            Some(resolve_height_transform(
                &source_vertical,
                request,
                geoid_grid,
                cx,
            )?)
        };

        let geo_opts = zumen_geo::scene3d::Options {
            zone,
            selection: zumen_geo::Selection {
                ids: request.ids.as_deref(),
                kinds: request.classes.as_deref(),
                lod,
            },
            tolerance: request.tolerance,
            region,
        };

        // WGS 84（および系未指定の広域経緯度）は直接 ENU へ変換し、平面直角・日本経緯度は既存投影を使う。
        let (scene_data, scene_tol, out_lod, source_crs, georef) =
            if model_crs == Crs::Wgs84 || (model_crs == Crs::Geographic && zone.is_none()) {
                if zone.is_some() {
                    return Err(fail(cx, invalid_value("/zone")));
                }
                let built = zumen_geo::scene3d::build_enu(&model, geo_opts, cx)
                    .map_err(|e| scene_error(cx, e.into()))?;
                let georef = if is_local {
                    Tiles3dGeoref::Local
                } else {
                    Tiles3dGeoref::Ecef {
                        source: Tiles3dSourceCrs::Enu {
                            origin: built.origin,
                        },
                        height: height_tx.unwrap_or(Tiles3dHeightTransform::Ellipsoidal),
                    }
                };
                (
                    built.scene.data,
                    built.scene.tolerance,
                    built.lod.map(u64::from),
                    Some(format!("EPSG:{}", model_crs.epsg())),
                    georef,
                )
            } else {
                let built = zumen_geo::scene3d::build(&model, geo_opts, cx)
                    .map_err(|e| scene_error(cx, e.into()))?;
                let georef = if is_local {
                    Tiles3dGeoref::Local
                } else {
                    Tiles3dGeoref::Ecef {
                        source: Tiles3dSourceCrs::Plane {
                            zone: built.zone,
                            map: None,
                        },
                        height: height_tx.unwrap_or(Tiles3dHeightTransform::Ellipsoidal),
                    }
                };
                (
                    built.scene.data,
                    built.scene.tolerance,
                    built.lod.map(u64::from),
                    Some(format!("EPSG:{}", built.zone.epsg())),
                    georef,
                )
            };

        let tiles_opts = base_options(request, 1.0, Tiles3dPartition::Quadtree, georef);
        let output = zumen_scene3d::export_tiles3d_mesh(&scene_data, tiles_opts, cx)
            .map_err(|e| tiles3d_error(cx, e))?;

        Ok(register_result(
            self,
            request,
            Tiles3dContentKind::Mesh,
            source_crs,
            source_vertical.epsg(),
            metre_unit(),
            out_lod,
            Some(scene_tol),
            None,
            output,
        ))
    }

    #[cfg(feature = "pointcloud")]
    fn tiles3d_pointcloud(
        &mut self,
        request: &Tiles3dExportRequest,
        geoid_grid: Option<&Grid>,
        cx: &mut Cx<'_>,
    ) -> Result<Tiles3dExportResult, Failed> {
        for (present, pointer) in [
            (request.storeys.is_some(), "/storeys"),
            (request.classes.is_some(), "/classes"),
            (request.ids.is_some(), "/ids"),
            (request.zone.is_some(), "/zone"),
            (request.lod.is_some(), "/lod"),
        ] {
            if present {
                return Err(fail(cx, invalid_value(pointer)));
            }
        }
        let selection = super::points::CloudSelection::read(
            request.r#box.as_ref(),
            request.tolerance,
            request.limit,
            "",
            cx,
        )?;
        cx.check(Kind::DecodedBytes, 1024 + request.doc.len() as u64)
            .map_err(|s| stopped(cx, s))?;

        let cloud = self.cloud(&request.doc, "/doc", cx)?;
        let is_local = request.coordinate_mode == Some(ApiCoordMode::Local);

        let source_vertical = if let Some(epsg) = cloud.unsupported_vertical_epsg {
            SourceVertical::Unsupported(format!("EPSG:{epsg}"))
        } else if let Some(v) = cloud.vertical {
            SourceVertical::Orthometric(Some(u64::from(v.epsg())))
        } else {
            SourceVertical::Missing
        };

        let (georef, source_crs) = if is_local {
            (
                Tiles3dGeoref::Local,
                cloud.crs.map(|c| format!("EPSG:{}", c.epsg())),
            )
        } else {
            let Some(crs) = cloud.crs else {
                return Err(fail(cx, Diagnostic::new(codes::TILES3D_CRS_MISSING)));
            };
            let Crs::Plane(zone) = crs else {
                return Err(fail(
                    cx,
                    Diagnostic::new(codes::TILES3D_CRS_UNSUPPORTED)
                        .with("crs", format!("EPSG:{}", crs.epsg())),
                ));
            };
            let height_tx = resolve_height_transform(&source_vertical, request, geoid_grid, cx)?;
            (
                Tiles3dGeoref::Ecef {
                    source: Tiles3dSourceCrs::Plane { zone, map: None },
                    height: height_tx,
                },
                Some(format!("EPSG:{}", zone.epsg())),
            )
        };

        let query = zumen_pointcloud::Query {
            bounds: selection
                .region
                .map(|[[e0, n0, h0], [e1, n1, h1]]| [[n0, e0, h0], [n1, e1, h1]]),
            spacing: selection.tolerance,
            limit: selection.limit.unwrap_or(u64::MAX),
        };
        let selected = zumen_pointcloud::select(&cloud, &query, cx).map_err(|s| stopped(cx, s))?;
        let tolerance = selection
            .tolerance
            .unwrap_or_else(|| cloud.octree.spacing(selected.level));

        let input = zumen_scene3d::Tiles3dPointsInput {
            easting: &cloud.points.easting,
            northing: &cloud.points.northing,
            height: &cloud.points.height,
            indices: Some(&selected.points),
            color: cloud.points.color.as_deref(),
            intensity: cloud.points.intensity.as_deref(),
            classification: cloud.points.classification.as_deref(),
        };
        let tiles_opts = base_options(request, 1.0, Tiles3dPartition::Octree, georef);
        let output = zumen_scene3d::export_tiles3d_points(input, tiles_opts, cx)
            .map_err(|e| tiles3d_error(cx, e))?;
        let truncated = selected.truncated;
        let height_crs = source_vertical.epsg();
        drop(cloud);

        Ok(register_result(
            self,
            request,
            Tiles3dContentKind::Points,
            source_crs,
            height_crs,
            metre_unit(),
            None,
            Some(tolerance),
            Some(truncated),
            output,
        ))
    }

    #[cfg(any(feature = "civil", feature = "pointcloud"))]
    fn tiles3d_civil_tin(
        &mut self,
        request: &Tiles3dExportRequest,
        geoid_grid: Option<&Grid>,
        cx: &mut Cx<'_>,
    ) -> Result<Tiles3dExportResult, Failed> {
        for (present, pointer) in [
            (request.storeys.is_some(), "/storeys"),
            (request.zone.is_some(), "/zone"),
            (request.lod.is_some(), "/lod"),
            (request.limit.is_some(), "/limit"),
            (request.tolerance.is_some(), "/tolerance"),
        ] {
            if present {
                return Err(fail(cx, invalid_value(pointer)));
            }
        }
        let region = request
            .r#box
            .as_ref()
            .map(|b| box_value(b, cx))
            .transpose()?;
        cx.check(Kind::DecodedBytes, 1024 + request.doc.len() as u64)
            .map_err(|s| stopped(cx, s))?;

        let is_local = request.coordinate_mode == Some(ApiCoordMode::Local);
        let (data, crs_opt, height_datum, realization) = {
            let Document::Civil(model) = self.document(&request.doc, cx)? else {
                return Err(fail(cx, unsupported(&request.doc, "tiles3d_export")));
            };
            let data = super::export::civil_tin_data(
                model,
                request.ids.as_deref(),
                request.classes.as_deref(),
                region,
                cx,
            )?;
            (data, model.crs, model.height_datum, model.realization)
        };

        let source_vertical = match height_datum {
            Some(zumen_crs::HeightDatum::Ellipsoid) => SourceVertical::Ellipsoidal(Some(4979)),
            Some(zumen_crs::HeightDatum::TokyoBay) => {
                let epsg = match realization {
                    Some(zumen_crs::Realization::Survey2024) => Some(11317),
                    _ => Some(6695),
                };
                SourceVertical::Orthometric(epsg)
            }
            Some(zumen_crs::HeightDatum::Island) => SourceVertical::Unsupported("island".into()),
            None => SourceVertical::Missing,
        };

        let (georef, source_crs) = if is_local {
            (
                Tiles3dGeoref::Local,
                crs_opt.map(|c| format!("EPSG:{}", c.epsg())),
            )
        } else {
            let Some(crs) = crs_opt else {
                return Err(fail(cx, Diagnostic::new(codes::TILES3D_CRS_MISSING)));
            };
            let Crs::Plane(zone) = crs else {
                return Err(fail(
                    cx,
                    Diagnostic::new(codes::TILES3D_CRS_UNSUPPORTED)
                        .with("crs", format!("EPSG:{}", crs.epsg())),
                ));
            };
            let height_tx = resolve_height_transform(&source_vertical, request, geoid_grid, cx)?;
            (
                Tiles3dGeoref::Ecef {
                    source: Tiles3dSourceCrs::Plane { zone, map: None },
                    height: height_tx,
                },
                Some(format!("EPSG:{}", zone.epsg())),
            )
        };

        let tiles_opts = base_options(request, 1.0, Tiles3dPartition::Quadtree, georef);
        let output = zumen_scene3d::export_tiles3d_mesh(&data, tiles_opts, cx)
            .map_err(|e| tiles3d_error(cx, e))?;

        Ok(register_result(
            self,
            request,
            Tiles3dContentKind::Mesh,
            source_crs,
            source_vertical.epsg(),
            metre_unit(),
            None,
            None,
            None,
            output,
        ))
    }

    #[cfg(any(feature = "civil", feature = "pointcloud"))]
    fn tiles3d_dem(
        &mut self,
        request: &Tiles3dExportRequest,
        geoid_grid: Option<&Grid>,
        cx: &mut Cx<'_>,
    ) -> Result<Tiles3dExportResult, Failed> {
        for (present, pointer) in [
            (request.storeys.is_some(), "/storeys"),
            (request.classes.is_some(), "/classes"),
            (request.ids.is_some(), "/ids"),
            (request.zone.is_some(), "/zone"),
            (request.lod.is_some(), "/lod"),
        ] {
            if present {
                return Err(fail(cx, invalid_value(pointer)));
            }
        }
        let region = request
            .r#box
            .as_ref()
            .map(|b| box_value(b, cx))
            .transpose()?;
        cx.check(Kind::DecodedBytes, 1024 + request.doc.len() as u64)
            .map_err(|s| stopped(cx, s))?;
        let Some(grid) = self.dem_grid(&request.doc, cx)? else {
            return Err(fail(cx, unsupported(&request.doc, "tiles3d_export")));
        };
        let is_local = request.coordinate_mode == Some(ApiCoordMode::Local);
        let source_vertical = match grid.vertical {
            Some(v) => SourceVertical::Orthometric(Some(u64::from(v.epsg()))),
            None => SourceVertical::Missing,
        };
        let (georef, source_crs) = if is_local {
            (
                Tiles3dGeoref::Local,
                Some(format!("EPSG:{}", grid.crs.epsg())),
            )
        } else {
            let Crs::Plane(zone) = grid.crs else {
                return Err(fail(
                    cx,
                    Diagnostic::new(codes::TILES3D_CRS_UNSUPPORTED)
                        .with("crs", format!("EPSG:{}", grid.crs.epsg())),
                ));
            };
            let height_tx = resolve_height_transform(&source_vertical, request, geoid_grid, cx)?;
            (
                Tiles3dGeoref::Ecef {
                    source: Tiles3dSourceCrs::Plane { zone, map: None },
                    height: height_tx,
                },
                Some(format!("EPSG:{}", zone.epsg())),
            )
        };
        let built =
            super::terrain::terrain_data(&grid, region, request.tolerance, request.limit, cx)?;
        let tiles_opts = base_options(request, 1.0, Tiles3dPartition::Quadtree, georef);
        let output = zumen_scene3d::export_tiles3d_mesh(&built.data, tiles_opts, cx)
            .map_err(|e| tiles3d_error(cx, e))?;

        Ok(register_result(
            self,
            request,
            Tiles3dContentKind::Mesh,
            source_crs,
            built.height_crs,
            metre_unit(),
            None,
            Some(built.tolerance),
            Some(built.truncated),
            output,
        ))
    }
}

enum Tiles3dDocKind {
    Building,
    Civil,
    Cloud,
    #[cfg(any(feature = "civil", feature = "pointcloud"))]
    Dem,
    #[cfg(any(feature = "civil", feature = "pointcloud"))]
    Geo,
}
