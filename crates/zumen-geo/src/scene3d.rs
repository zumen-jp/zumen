//! 地物の ID・型・名前と、投影した面・辺を既存の ZMS3 の列へ移す。
use zumen_base::{Cx, Diagnostic, Kind, codes};
use zumen_crs::{
    Crs, GeoPoint, GeodeticPosition, VerticalCrs, Zone, ecef_to_enu, geodetic_to_ecef,
};
use zumen_geom3d::{Face, Failure, ManifoldKernel, Mesh, MeshChanges, Shape, Tolerance, Transform};
use zumen_scene3d::{Bounds, Data, Scene};

use crate::{
    Feature, Form, GeoModel, Selection,
    visual::{self, Projection},
};

mod packing;
mod shape;

/// 地物のシーンの選択と精度。長さと座標はすべてメートル。
#[derive(Clone, Copy, Debug, Default)]
pub struct Options<'a> {
    /// 投影先。省略時は平面座標の元の系か、経緯度の範囲の中心から仮定した系。
    pub zone: Option<Zone>,
    /// 地物と LOD。LOD の省略時は選んだ地物にある最大の LOD を 1 段だけ使う。
    pub selection: Selection<'a>,
    /// 座標を丸める誤差の上限。省略時は選択した範囲の対角線の 1/50000。
    pub tolerance: Option<f64>,
    /// 投影先の東・北・高さの箱と重なる地物を選ぶ。切り抜かない。
    pub region: Option<Bounds>,
}

/// 共通のシーンと、その座標の意味。高さの基準が不明でも数値を変えない。
#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    /// 共通のメッシュ・要素・配置・塊。
    pub scene: Scene,
    /// X は東、Y は北、Z は高さ。平面直角座標の系。
    pub zone: Zone,
    /// 元の標高の基準と成果。
    pub height: Option<VerticalCrs>,
    /// 選択した LOD。LOD のない形だけなら None。
    pub lod: Option<u8>,
}

struct Pending {
    feature: usize,
    element: u32,
    meshes: Vec<Mesh>,
    bounds: Bounds,
}

/// 頂点・面の順と元の地物 ID を保って、シーンを作る。
pub fn build(model: &GeoModel, options: Options<'_>, cx: &mut Cx) -> Result<Output, Failure> {
    visual::validate(model, options.selection, cx)?;
    if options
        .tolerance
        .is_some_and(|v| !v.is_finite() || v <= 0.0)
    {
        return Err(Failure::Invalid("tolerance"));
    }
    if let Some([lo, hi]) = options.region
        && lo
            .into_iter()
            .zip(hi)
            .any(|(a, b)| !a.is_finite() || !b.is_finite() || a > b)
    {
        return Err(Failure::Invalid("box"));
    }
    let projection = Projection::new(model, options.zone, cx)?;
    let mut lod = options.selection.lod;
    if lod.is_none() {
        for feature in &model.features {
            if !options.selection.includes(feature, cx)? {
                continue;
            }
            for geometry in &feature.geometries {
                cx.check(Kind::Work, 1)?;
                if geometry.lod.is_some_and(|n| n > 4) {
                    return Err(Failure::Invalid("lod"));
                }
                lod = lod.max(geometry.lod);
            }
        }
    }
    let selection = Selection {
        lod,
        ..options.selection
    };
    let mut data = Data::default();
    let mut pending = Vec::new();
    let mut extent = None;
    for (feature_index, feature) in model.features.iter().enumerate() {
        if !selection.includes(feature, cx)? {
            continue;
        }
        let mut parts = Vec::new();
        let mut bounds = None;
        for geometry in &feature.geometries {
            cx.check(Kind::Work, 1)?;
            if !selection.geometry(geometry) {
                continue;
            }
            let result = shape::evaluate(&geometry.form, projection, cx);
            match result {
                Ok((mesh, changes)) => {
                    projection.report(feature, &geometry.form, cx)?;
                    let place = visual::source(feature, cx)?;
                    changes.report(
                        Some(&place),
                        Tolerance {
                            chord: 0.001,
                            length: 1e-9,
                        },
                        cx,
                    )?;
                    if let Some(part_bounds) = mesh_bounds(&mesh, cx)? {
                        union(&mut bounds, part_bounds);
                        visual::reserve(&mut parts, 1, 160, cx)?;
                        parts.push(mesh);
                    } else {
                        visual::omitted(feature, visual::form_name(&geometry.form), "empty", cx)?;
                    }
                }
                Err(error) => failed(feature, &geometry.form, error, cx)?,
            }
        }
        if let (Some(region), Some(bounds)) = (options.region, bounds)
            && !overlaps(region, bounds)
        {
            continue;
        }
        let element = u32::try_from(data.elements.len()).map_err(|_| Failure::Invalid("size"))?;
        visual::reserve(&mut data.elements, 1, 128, cx)?;
        data.elements.push(zumen_scene3d::Element {
            id: visual::text(&feature.id, cx)?,
            class: visual::text(&feature.kind, cx)?,
            name: visual::text(feature.name.as_deref().unwrap_or(""), cx)?,
            storey: None,
        });
        if let Some(bounds) = bounds {
            union(&mut extent, bounds);
            visual::reserve(&mut pending, 1, 192, cx)?;
            pending.push(Pending {
                feature: feature_index,
                element,
                meshes: parts,
                bounds,
            });
        }
    }
    let tolerance = options.tolerance.unwrap_or_else(|| {
        extent
            .map(|[lo, hi]| zumen_geom3d::length(zumen_geom3d::sub(hi, lo)) / 50_000.0)
            .filter(|n| n.is_finite() && *n > 0.0)
            .unwrap_or(0.001)
    });
    let mut extent = None;
    for part in pending {
        let feature = model
            .features
            .get(part.feature)
            .ok_or(Failure::Invalid("feature"))?;
        match packing::append(part, tolerance, &mut data, cx) {
            Ok((bounds, error)) => {
                union(&mut extent, bounds);
                let place = visual::source(feature, cx)?;
                cx.report(Diagnostic::new(codes::SCENE3D_COLOR_MISSING).at(place));
                if error > 0.0 {
                    let place = visual::source(feature, cx)?;
                    cx.report(
                        Diagnostic::new(codes::SCENE3D_COORDINATE_APPROXIMATED)
                            .with("error", error)
                            .at(place),
                    );
                }
            }
            Err(Failure::Stopped(stop)) => return Err(stop.into()),
            Err(error) => visual::omitted(feature, "mesh", reason(&error), cx)?,
        }
    }
    cx.check(Kind::Work, 0)?;
    Ok(Output {
        scene: Scene {
            data,
            tolerance,
            extent,
        },
        zone: projection.zone,
        height: model.height,
        lod,
    })
}

/// 経緯度座標系（WGS 84 / JGD2011）の地物を、測地重心における局所 ENU（メートル）の 3D シーンへ移した結果。
#[derive(Clone, Debug, PartialEq)]
pub struct EnuOutput {
    /// 共通のメッシュ・要素・配置・塊（局所 ENU、東・北・上、メートル）
    pub scene: Scene,
    /// 局所 ENU の測地原点（WGS 84 経緯度・高さ）
    pub origin: GeodeticPosition,
    /// 元の標高の基準と成果
    pub height: Option<VerticalCrs>,
    /// 選択した LOD。LOD のない形だけなら `None`
    pub lod: Option<u8>,
}

/// 経緯度（[`Crs::Wgs84`]・[`Crs::Geographic`]）の地物を直接 WGS 84 局所 ENU（メートル）へ変換し、
/// 3D シーンへ組み立てる（3D Tiles 1.1 の広域出力向け）。
pub fn build_enu(
    model: &GeoModel,
    options: Options<'_>,
    cx: &mut Cx,
) -> Result<EnuOutput, Failure> {
    visual::validate(model, options.selection, cx)?;
    if options
        .tolerance
        .is_some_and(|v| !v.is_finite() || v <= 0.0)
    {
        return Err(Failure::Invalid("tolerance"));
    }
    if let Some([lo, hi]) = options.region
        && lo
            .into_iter()
            .zip(hi)
            .any(|(a, b)| !a.is_finite() || !b.is_finite() || a > b)
    {
        return Err(Failure::Invalid("box"));
    }
    let source = model.crs.ok_or(Failure::Invalid("crs_missing"))?;
    if !matches!(source, Crs::Wgs84 | Crs::Geographic) {
        return Err(Failure::Unsupported("crs"));
    }

    let mut lod = options.selection.lod;
    if lod.is_none() {
        for feature in &model.features {
            if !options.selection.includes(feature, cx)? {
                continue;
            }
            for geometry in &feature.geometries {
                cx.check(Kind::Work, 1)?;
                if geometry.lod.is_some_and(|n| n > 4) {
                    return Err(Failure::Invalid("lod"));
                }
                lod = lod.max(geometry.lod);
            }
        }
    }
    let selection = Selection {
        lod,
        ..options.selection
    };

    // 選択対象の地物から測地範囲（lat, lon, h）を集めて ENU 原点を決める。
    let mut geo_bounds: Option<Bounds> = None;
    for feature in &model.features {
        if !selection.includes(feature, cx)? {
            continue;
        }
        for geometry in &feature.geometries {
            if !selection.geometry(geometry) {
                continue;
            }
            let _ = visual::visit(&geometry.form, cx, &mut |p, cx| {
                cx.check(Kind::Work, 1)?;
                if p.iter().all(|v| v.is_finite())
                    && (-90.0..=90.0).contains(&p[0])
                    && (-180.0..=180.0).contains(&p[1])
                {
                    union(&mut geo_bounds, [p, p]);
                }
                Ok(())
            });
        }
    }
    let origin = match geo_bounds {
        Some([lo, hi]) => GeodeticPosition {
            point: GeoPoint {
                latitude: lo[0] * 0.5 + hi[0] * 0.5,
                longitude: lo[1] * 0.5 + hi[1] * 0.5,
            },
            height: lo[2] * 0.5 + hi[2] * 0.5,
        },
        None => GeodeticPosition {
            point: GeoPoint {
                latitude: 0.0,
                longitude: 0.0,
            },
            height: 0.0,
        },
    };

    let mut data = Data::default();
    let mut pending = Vec::new();
    let mut extent = None;
    for (feature_index, feature) in model.features.iter().enumerate() {
        if !selection.includes(feature, cx)? {
            continue;
        }
        let mut parts = Vec::new();
        let mut bounds = None;
        for geometry in &feature.geometries {
            cx.check(Kind::Work, 1)?;
            if !selection.geometry(geometry) {
                continue;
            }
            match evaluate_enu(&geometry.form, origin, cx) {
                Ok((mesh, changes)) => {
                    let place = visual::source(feature, cx)?;
                    changes.report(
                        Some(&place),
                        Tolerance {
                            chord: 0.001,
                            length: 1e-9,
                        },
                        cx,
                    )?;
                    if let Some(part_bounds) = mesh_bounds(&mesh, cx)? {
                        union(&mut bounds, part_bounds);
                        visual::reserve(&mut parts, 1, 160, cx)?;
                        parts.push(mesh);
                    } else {
                        visual::omitted(feature, visual::form_name(&geometry.form), "empty", cx)?;
                    }
                }
                Err(error) => failed(feature, &geometry.form, error, cx)?,
            }
        }
        if let (Some(region), Some(bounds)) = (options.region, bounds)
            && !overlaps(region, bounds)
        {
            continue;
        }
        let element = u32::try_from(data.elements.len()).map_err(|_| Failure::Invalid("size"))?;
        visual::reserve(&mut data.elements, 1, 128, cx)?;
        data.elements.push(zumen_scene3d::Element {
            id: visual::text(&feature.id, cx)?,
            class: visual::text(&feature.kind, cx)?,
            name: visual::text(feature.name.as_deref().unwrap_or(""), cx)?,
            storey: None,
        });
        if let Some(bounds) = bounds {
            union(&mut extent, bounds);
            visual::reserve(&mut pending, 1, 192, cx)?;
            pending.push(Pending {
                feature: feature_index,
                element,
                meshes: parts,
                bounds,
            });
        }
    }
    let tolerance = options.tolerance.unwrap_or_else(|| {
        extent
            .map(|[lo, hi]| zumen_geom3d::length(zumen_geom3d::sub(hi, lo)) / 50_000.0)
            .filter(|n| n.is_finite() && *n > 0.0)
            .unwrap_or(0.001)
    });
    let mut extent = None;
    for part in pending {
        let feature = model
            .features
            .get(part.feature)
            .ok_or(Failure::Invalid("feature"))?;
        match packing::append(part, tolerance, &mut data, cx) {
            Ok((bounds, error)) => {
                union(&mut extent, bounds);
                let place = visual::source(feature, cx)?;
                cx.report(Diagnostic::new(codes::SCENE3D_COLOR_MISSING).at(place));
                if error > 0.0 {
                    let place = visual::source(feature, cx)?;
                    cx.report(
                        Diagnostic::new(codes::SCENE3D_COORDINATE_APPROXIMATED)
                            .with("error", error)
                            .at(place),
                    );
                }
            }
            Err(Failure::Stopped(stop)) => return Err(stop.into()),
            Err(error) => visual::omitted(feature, "mesh", reason(&error), cx)?,
        }
    }
    cx.check(Kind::Work, 0)?;
    Ok(EnuOutput {
        scene: Scene {
            data,
            tolerance,
            extent,
        },
        origin,
        height: model.height,
        lod,
    })
}

fn geo_to_enu_point(lat_lon_h: [f64; 3], origin: GeodeticPosition) -> Result<[f64; 3], Failure> {
    let ecef = geodetic_to_ecef(GeodeticPosition {
        point: GeoPoint {
            latitude: lat_lon_h[0],
            longitude: lat_lon_h[1],
        },
        height: lat_lon_h[2],
    })
    .ok_or(Failure::Invalid("coordinate"))?;
    ecef_to_enu(origin, ecef).ok_or(Failure::Invalid("coordinate"))
}

fn evaluate_enu(
    form: &Form,
    origin: GeodeticPosition,
    cx: &mut Cx,
) -> Result<(Mesh, MeshChanges), Failure> {
    let loc_to_enu = |locs: &[crate::Location], cx: &mut Cx| -> Result<Vec<[f64; 3]>, Failure> {
        let mut out = Vec::new();
        visual::reserve(&mut out, locs.len(), 24, cx)?;
        cx.check(Kind::Segments, locs.len() as u64)?;
        for loc in locs {
            cx.check(Kind::Work, 1)?;
            let height = loc
                .height
                .filter(|v| v.is_finite())
                .ok_or(Failure::Invalid("height_missing"))?;
            let crate::Position::Geo(geo) = loc.position else {
                return Err(Failure::Invalid("coordinate_space"));
            };
            out.push(geo_to_enu_point(
                [geo.latitude, geo.longitude, height],
                origin,
            )?);
        }
        Ok(out)
    };
    let shape = match form {
        Form::Solid(shape) => project_shape_enu(shape, Transform::IDENTITY, origin, 0, cx)?,
        Form::Area { outer, holes } => {
            let outer = loc_to_enu(outer, cx)?;
            let mut copied = Vec::new();
            visual::reserve(&mut copied, holes.len(), 32, cx)?;
            for ring in holes {
                copied.push(loc_to_enu(ring, cx)?);
            }
            cx.check(Kind::DecodedBytes, 64)?;
            Shape::FaceSet {
                faces: vec![Face {
                    outer,
                    holes: copied,
                }],
                closed: false,
            }
        }
        Form::Point(_) => return Err(Failure::Unsupported("point_primitive")),
        Form::Line(_) => return Err(Failure::Unsupported("line_primitive")),
    };
    let evaluated = ManifoldKernel.evaluate_with_changes(
        &shape,
        Tolerance {
            chord: 0.001,
            length: 1e-9,
        },
        cx,
    )?;
    Ok((evaluated.mesh, evaluated.changes))
}

fn project_shape_enu(
    shape: &Shape,
    transform: Transform,
    origin: GeodeticPosition,
    depth: u32,
    cx: &mut Cx,
) -> Result<Shape, Failure> {
    cx.check(Kind::Work, 1)?;
    if depth >= 64 || !transform.is_finite() {
        return Err(Failure::Invalid("transform_depth"));
    }
    cx.enter()?;
    let res = (|| {
        let map_pts = |pts: &[[f64; 3]], cx: &mut Cx| -> Result<Vec<[f64; 3]>, Failure> {
            let mut out = Vec::new();
            visual::reserve(&mut out, pts.len(), 24, cx)?;
            cx.check(Kind::Segments, pts.len() as u64)?;
            for &p in pts {
                cx.check(Kind::Work, 1)?;
                out.push(geo_to_enu_point(transform.point(p), origin)?);
            }
            Ok(out)
        };
        Ok(match shape {
            Shape::FaceSet { faces, closed } => {
                let mut out = Vec::new();
                visual::reserve(&mut out, faces.len(), 64, cx)?;
                for face in faces {
                    cx.check(Kind::Work, 1)?;
                    let outer = map_pts(&face.outer, cx)?;
                    let mut holes = Vec::new();
                    visual::reserve(&mut holes, face.holes.len(), 32, cx)?;
                    for ring in &face.holes {
                        holes.push(map_pts(ring, cx)?);
                    }
                    out.push(Face { outer, holes });
                }
                Shape::FaceSet {
                    faces: out,
                    closed: *closed,
                }
            }
            Shape::Triangles {
                positions,
                triangles,
                closed,
            } => {
                let positions = map_pts(positions, cx)?;
                cx.check(Kind::Work, triangles.len() as u64)?;
                let mut copied = Vec::new();
                visual::reserve(&mut copied, triangles.len(), 12, cx)?;
                copied.extend_from_slice(triangles);
                Shape::Triangles {
                    positions,
                    triangles: copied,
                    closed: *closed,
                }
            }
            Shape::Mapped {
                transform: local,
                shape,
            } => project_shape_enu(shape, local.then(&transform), origin, depth + 1, cx)?,
            Shape::Group(shapes) => {
                let mut out = Vec::new();
                visual::reserve(&mut out, shapes.len(), 256, cx)?;
                for shape in shapes {
                    out.push(project_shape_enu(shape, transform, origin, depth + 1, cx)?);
                }
                Shape::Group(out)
            }
            _ => return Err(Failure::Unsupported(shape.kind())),
        })
    })();
    cx.leave();
    res
}

fn reason(error: &Failure) -> &str {
    match error {
        Failure::Unsupported(reason) | Failure::Invalid(reason) => reason,
        _ => "geometry",
    }
}
fn failed(feature: &Feature, form: &Form, error: Failure, cx: &mut Cx) -> Result<(), Failure> {
    match error {
        Failure::Stopped(stop) => Err(stop.into()),
        error => visual::omitted(feature, visual::form_name(form), reason(&error), cx),
    }
}
fn union(extent: &mut Option<Bounds>, bounds: Bounds) {
    match extent {
        Some([lo, hi]) => {
            for ((lo, hi), (a, b)) in lo
                .iter_mut()
                .zip(hi)
                .zip(bounds[0].into_iter().zip(bounds[1]))
            {
                *lo = lo.min(a);
                *hi = hi.max(b);
            }
        }
        None => *extent = Some(bounds),
    }
}
fn overlaps(a: Bounds, b: Bounds) -> bool {
    a[0].into_iter().zip(b[1]).all(|(lo, hi)| lo <= hi)
        && a[1].into_iter().zip(b[0]).all(|(hi, lo)| hi >= lo)
}
fn mesh_bounds(mesh: &Mesh, cx: &mut Cx) -> Result<Option<Bounds>, Failure> {
    let mut bounds = None;
    for &point in &mesh.positions {
        cx.check(Kind::Work, 1)?;
        if !point.iter().all(|n| n.is_finite()) {
            return Err(Failure::Invalid("coordinate"));
        }
        union(&mut bounds, [point, point]);
    }
    Ok(bounds)
}
