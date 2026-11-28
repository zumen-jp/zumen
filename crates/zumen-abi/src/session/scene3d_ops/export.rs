//! 建物・地物・地形（TIN・GeoTIFF DEM）の 3D メッシュを GLB・OBJ・STL で書き出す（#940）。

use super::*;
use crate::messages::{
    Scene3dExportCoordinateSystem, Scene3dExportCounts, Scene3dExportFormat, Scene3dExportRequest,
    Scene3dExportResult,
};
use zumen_scene3d::{CoordinateSystem, ExportFormat, ExportOptions, ExportOutput};

#[cfg(any(feature = "civil", feature = "pointcloud"))]
const IDENTITY: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];

fn export_format(format: Scene3dExportFormat) -> ExportFormat {
    match format {
        Scene3dExportFormat::Glb => ExportFormat::Glb,
        Scene3dExportFormat::Obj => ExportFormat::Obj,
        Scene3dExportFormat::Stl => ExportFormat::Stl,
    }
}

fn export_coord_system(cs: CoordinateSystem) -> Scene3dExportCoordinateSystem {
    match cs {
        CoordinateSystem::YUp => Scene3dExportCoordinateSystem::YUp,
        CoordinateSystem::ZUp => Scene3dExportCoordinateSystem::ZUp,
    }
}

fn metre_unit() -> BuildingUnit {
    BuildingUnit {
        kind: "LENGTHUNIT".into(),
        name: "METRE".into(),
        prefix: None,
        scale: None,
    }
}

#[allow(clippy::too_many_arguments)]
fn build_result(
    session: &mut Session,
    request: &Scene3dExportRequest,
    source_unit: BuildingUnit,
    map: Option<Scene3dMap>,
    height_crs: Option<u64>,
    lod: Option<u64>,
    tolerance: Option<f64>,
    truncated: Option<bool>,
    exported: ExportOutput,
) -> Scene3dExportResult {
    let blob = session.blobs.len() as u64;
    session.blobs.push(Some(Blob {
        kind: BlobKind::File,
        bytes: exported.bytes,
    }));
    Scene3dExportResult {
        doc: request.doc.clone(),
        format: request.format,
        coordinate_system: export_coord_system(exported.coordinate_system),
        source_unit,
        unit: messages::Unit::Meter,
        map,
        height_crs,
        lod,
        tolerance,
        truncated,
        origin_shifted: exported.origin_shifted,
        origin: exported.origin.to_vec(),
        extent: exported.extent.map(output_box),
        exported_extent: exported.exported_extent.map(output_box),
        counts: Scene3dExportCounts {
            elements: exported.counts.elements,
            meshes: exported.counts.meshes,
            materials: exported.counts.materials,
            vertices: exported.counts.vertices,
            triangles: exported.counts.triangles,
        },
        blob,
    }
}

#[cfg(any(feature = "civil", feature = "pointcloud"))]
fn tin_role(role: &zumen_civil::SurfaceRole) -> &str {
    match role {
        zumen_civil::SurfaceRole::Existing => "existing",
        zumen_civil::SurfaceRole::Design => "design",
        zumen_civil::SurfaceRole::Other(other) => {
            if other.is_empty() {
                "tin"
            } else {
                other.as_str()
            }
        }
    }
}

#[cfg(any(feature = "civil", feature = "pointcloud"))]
fn overlaps_box(a: Bounds, b: Bounds) -> bool {
    a[0].into_iter().zip(b[1]).all(|(lo, hi)| lo <= hi)
        && a[1].into_iter().zip(b[0]).all(|(hi, lo)| hi >= lo)
}

#[cfg(any(feature = "civil", feature = "pointcloud"))]
pub(super) fn civil_tin_data(
    model: &zumen_civil::CivilModel,
    ids_filter: Option<&[String]>,
    classes_filter: Option<&[String]>,
    region: Option<Bounds>,
    cx: &mut Cx<'_>,
) -> Result<zumen_scene3d::Data, Failed> {
    use zumen_scene3d::{Chunk, Color, Data, Element, Instance, Mesh};

    let mut data = Data::default();
    for tin in &model.surfaces {
        cx.check(Kind::Work, 1).map_err(|s| stopped(cx, s))?;
        let role = tin_role(&tin.role);
        if ids_filter.is_some_and(|ids| !ids.iter().any(|id| id == &tin.id)) {
            continue;
        }
        if classes_filter.is_some_and(|classes| !classes.iter().any(|c| c == role)) {
            continue;
        }
        if tin.points.is_empty() || tin.triangles.is_empty() {
            continue;
        }
        cx.check(
            Kind::Work,
            tin.points.len() as u64 + tin.triangles.len() as u64,
        )
        .map_err(|s| stopped(cx, s))?;

        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for &(point, height) in &tin.points {
            let p = [point.easting, point.northing, height];
            if !p.iter().all(|v| v.is_finite()) {
                return Err(scene_error(cx, Error::Invalid("coordinate")));
            }
            for axis in 0..3 {
                if let (Some(lo), Some(hi), Some(&val)) =
                    (min.get_mut(axis), max.get_mut(axis), p.get(axis))
                {
                    *lo = lo.min(val);
                    *hi = hi.max(val);
                }
            }
        }
        if region.is_some_and(|r| !overlaps_box([min, max], r)) {
            continue;
        }

        let v_bytes = (tin.points.len() as u64).saturating_mul(12);
        let t_bytes = (tin.triangles.len() as u64).saturating_mul(12);
        cx.check(
            Kind::DecodedBytes,
            v_bytes.saturating_add(t_bytes).saturating_add(256),
        )
        .map_err(|s| stopped(cx, s))?;
        cx.check(Kind::Elements, 1).map_err(|s| stopped(cx, s))?;

        let mut vertices = Vec::new();
        vertices
            .try_reserve_exact(tin.points.len())
            .map_err(|_| scene_error(cx, Error::Invalid("allocation")))?;
        for &(point, height) in &tin.points {
            let vx = (point.easting - min[0]) as f32;
            let vy = (point.northing - min[1]) as f32;
            let vz = (height - min[2]) as f32;
            if !vx.is_finite() || !vy.is_finite() || !vz.is_finite() {
                return Err(scene_error(cx, Error::Invalid("f32_range")));
            }
            vertices.push([vx, vy, vz]);
        }

        let vlen = vertices.len();
        let mut triangles = Vec::new();
        triangles
            .try_reserve_exact(tin.triangles.len())
            .map_err(|_| scene_error(cx, Error::Invalid("allocation")))?;
        for &[a, b, c] in &tin.triangles {
            if a as usize >= vlen || b as usize >= vlen || c as usize >= vlen {
                return Err(scene_error(cx, Error::Invalid("vertex_reference")));
            }
            triangles.push([a, b, c]);
        }

        if data.colors.is_empty() {
            data.colors.push(Color {
                rgba: [0.0, 0.0, 0.0, 1.0],
                unresolved: true,
            });
        }
        let elem_idx = u32::try_from(data.elements.len())
            .map_err(|_| scene_error(cx, Error::Invalid("size")))?;
        let mesh_idx = u32::try_from(data.meshes.len())
            .map_err(|_| scene_error(cx, Error::Invalid("size")))?;
        let inst_idx = u32::try_from(data.instances.len())
            .map_err(|_| scene_error(cx, Error::Invalid("size")))?;
        let bounds = [
            0.0,
            0.0,
            0.0,
            (max[0] - min[0]) as f32,
            (max[1] - min[1]) as f32,
            (max[2] - min[2]) as f32,
        ];
        if !bounds.iter().all(|v| v.is_finite()) {
            return Err(scene_error(cx, Error::Invalid("f32_bounds")));
        }

        data.elements.push(Element {
            id: tin.id.clone(),
            class: role.to_owned(),
            name: tin.name.clone().unwrap_or_default(),
            storey: None,
        });
        data.meshes.push(Mesh {
            vertices,
            triangles,
            edges: Vec::new(),
        });
        data.chunks.push(Chunk {
            origin: min,
            bounds,
            instances: inst_idx,
        });
        data.instances.push(Instance {
            mesh: mesh_idx,
            element: elem_idx,
            color: 0,
            transform: IDENTITY,
        });
    }
    Ok(data)
}

impl Session {
    pub(in crate::session) fn scene3d_export(
        &mut self,
        request: &Scene3dExportRequest,
        cx: &mut Cx<'_>,
    ) -> Result<Scene3dExportResult, Failed> {
        if !name::is_safe(&request.doc) {
            return Err(fail(cx, invalid_value("/doc")));
        }
        if request
            .tolerance
            .is_some_and(|v| !v.is_finite() || v <= 0.0)
        {
            return Err(fail(cx, invalid_value("/tolerance")));
        }

        // 文書の存在を先に確認する。
        let doc_kind = match self.document(&request.doc, cx)? {
            Document::Building { .. } => DocKind::Building,
            Document::Civil(_) => DocKind::Civil,
            Document::Cloud(_) => DocKind::Unsupported,
            _ => {
                #[cfg(any(feature = "civil", feature = "pointcloud"))]
                if self.is_projected_dem(&request.doc) {
                    DocKind::Dem
                } else {
                    DocKind::Geo
                }
                #[cfg(not(any(feature = "civil", feature = "pointcloud")))]
                {
                    DocKind::Unsupported
                }
            }
        };

        match doc_kind {
            DocKind::Building => {
                #[cfg(feature = "bim")]
                {
                    self.export_building(request, cx)
                }
                #[cfg(not(feature = "bim"))]
                {
                    Err(fail(cx, unsupported(&request.doc, "scene3d_export")))
                }
            }
            DocKind::Civil => {
                #[cfg(any(feature = "civil", feature = "pointcloud"))]
                {
                    self.export_civil_tin(request, cx)
                }
                #[cfg(not(any(feature = "civil", feature = "pointcloud")))]
                {
                    Err(fail(cx, unsupported(&request.doc, "scene3d_export")))
                }
            }
            DocKind::Dem => {
                #[cfg(any(feature = "civil", feature = "pointcloud"))]
                {
                    self.export_dem(request, cx)
                }
                #[cfg(not(any(feature = "civil", feature = "pointcloud")))]
                {
                    Err(fail(cx, unsupported(&request.doc, "scene3d_export")))
                }
            }
            DocKind::Geo => {
                #[cfg(feature = "civil")]
                {
                    self.export_geo(request, cx)
                }
                #[cfg(not(feature = "civil"))]
                {
                    Err(fail(cx, unsupported(&request.doc, "scene3d_export")))
                }
            }
            DocKind::Unsupported => Err(fail(cx, unsupported(&request.doc, "scene3d_export"))),
        }
    }

    #[cfg(feature = "bim")]
    fn export_building(
        &mut self,
        request: &Scene3dExportRequest,
        cx: &mut Cx<'_>,
    ) -> Result<Scene3dExportResult, Failed> {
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
        let model = self.model(&request.doc, "scene3d_export", cx)?;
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
        cx.check(
            Kind::DecodedBytes,
            512 + request.doc.len() as u64
                + unit.kind.len() as u64
                + unit.name.len() as u64
                + unit.prefix.as_ref().map_or(0, |s| s.len()) as u64
                + building
                    .document
                    .map
                    .as_ref()
                    .and_then(|m| m.crs_name.as_ref())
                    .map_or(0, |s| s.len()) as u64,
        )
        .map_err(|s| stopped(cx, s))?;
        let map = building.document.map.as_ref().map(|map| Scene3dMap {
            crs_name: map.crs_name.clone(),
            eastings: map.eastings,
            northings: map.northings,
            height: map.height,
            x_axis_abscissa: map.x_axis_abscissa,
            x_axis_ordinate: map.x_axis_ordinate,
            scale: map.scale,
        });
        if map.as_ref().is_some_and(|m| {
            [
                Some(m.eastings),
                Some(m.northings),
                Some(m.height),
                m.x_axis_abscissa,
                m.x_axis_ordinate,
                m.scale,
            ]
            .into_iter()
            .flatten()
            .any(|v| !v.is_finite())
        }) {
            return Err(scene_error(cx, Error::Invalid("map")));
        }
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
        let exported = zumen_scene3d::export_data(
            &scene.data,
            ExportOptions {
                format: export_format(request.format),
                unit_scale,
                origin_shift: request.origin_shift.unwrap_or(true),
            },
            cx,
        )
        .map_err(|e| scene_error(cx, e))?;
        Ok(build_result(
            self,
            request,
            source_unit,
            map,
            None,
            None,
            Some(scene.tolerance),
            None,
            exported,
        ))
    }

    #[cfg(any(feature = "civil", feature = "pointcloud"))]
    fn export_civil_tin(
        &mut self,
        request: &Scene3dExportRequest,
        cx: &mut Cx<'_>,
    ) -> Result<Scene3dExportResult, Failed> {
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
        let (data, map) = {
            let Document::Civil(model) = self.document(&request.doc, cx)? else {
                return Err(fail(cx, unsupported(&request.doc, "scene3d_export")));
            };
            let data = civil_tin_data(
                model,
                request.ids.as_deref(),
                request.classes.as_deref(),
                region,
                cx,
            )?;
            let map = model.crs.map(|crs| Scene3dMap {
                crs_name: Some(format!("EPSG:{}", crs.epsg())),
                eastings: 0.0,
                northings: 0.0,
                height: 0.0,
                x_axis_abscissa: Some(1.0),
                x_axis_ordinate: Some(0.0),
                scale: Some(1.0),
            });
            (data, map)
        };
        let exported = zumen_scene3d::export_data(
            &data,
            ExportOptions {
                format: export_format(request.format),
                unit_scale: 1.0,
                origin_shift: request.origin_shift.unwrap_or(true),
            },
            cx,
        )
        .map_err(|e| scene_error(cx, e))?;
        Ok(build_result(
            self,
            request,
            metre_unit(),
            map,
            None,
            None,
            None,
            None,
            exported,
        ))
    }

    #[cfg(any(feature = "civil", feature = "pointcloud"))]
    fn export_dem(
        &mut self,
        request: &Scene3dExportRequest,
        cx: &mut Cx<'_>,
    ) -> Result<Scene3dExportResult, Failed> {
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
            return Err(fail(cx, unsupported(&request.doc, "scene3d_export")));
        };
        let built =
            super::terrain::terrain_data(&grid, region, request.tolerance, request.limit, cx)?;
        let exported = zumen_scene3d::export_data(
            &built.data,
            ExportOptions {
                format: export_format(request.format),
                unit_scale: 1.0,
                origin_shift: request.origin_shift.unwrap_or(true),
            },
            cx,
        )
        .map_err(|e| scene_error(cx, e))?;
        Ok(build_result(
            self,
            request,
            metre_unit(),
            Some(built.map),
            built.height_crs,
            None,
            Some(built.tolerance),
            Some(built.truncated),
            exported,
        ))
    }

    #[cfg(feature = "civil")]
    fn export_geo(
        &mut self,
        request: &Scene3dExportRequest,
        cx: &mut Cx<'_>,
    ) -> Result<Scene3dExportResult, Failed> {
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
        let model = self.geo_model(&request.doc, "scene3d_export", cx)?;
        let output = zumen_geo::scene3d::build(
            &model,
            zumen_geo::scene3d::Options {
                zone,
                selection: zumen_geo::Selection {
                    ids: request.ids.as_deref(),
                    kinds: request.classes.as_deref(),
                    lod,
                },
                tolerance: request.tolerance,
                region,
            },
            cx,
        )
        .map_err(|e| scene_error(cx, e.into()))?;
        let exported = zumen_scene3d::export_data(
            &output.scene.data,
            ExportOptions {
                format: export_format(request.format),
                unit_scale: 1.0,
                origin_shift: request.origin_shift.unwrap_or(true),
            },
            cx,
        )
        .map_err(|e| scene_error(cx, e))?;
        Ok(build_result(
            self,
            request,
            metre_unit(),
            Some(Scene3dMap {
                crs_name: Some(format!("EPSG:{}", output.zone.epsg())),
                eastings: 0.0,
                northings: 0.0,
                height: 0.0,
                x_axis_abscissa: Some(1.0),
                x_axis_ordinate: Some(0.0),
                scale: Some(1.0),
            }),
            output.height.map(|h| u64::from(h.epsg())),
            output.lod.map(u64::from),
            Some(output.scene.tolerance),
            None,
            exported,
        ))
    }
}

enum DocKind {
    Building,
    Civil,
    Dem,
    Geo,
    Unsupported,
}
