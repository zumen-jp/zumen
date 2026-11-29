//! `TiffFile` から `Drawing2D`・`GeoModel`・`PointCloud` への持ち上げ。

use std::borrow::Cow;

use zumen_base::{Diagnostic, Kind, Ref, codes};
use zumen_crs::{Axes, GeoPoint, MapPoint};
use zumen_drawing::{
    Draft, Drawing2D, Element, Field, FieldValue, Inherit, Layer, LayerId, LayerState, ModelPoint,
    ModelSpace, Polyline, Position as ExtPosition, Resource, Shape, SpaceId, Style, Underlay,
    UnderlayFrame, UnderlayKind, Unit, Vertex, check_draft_bytes, check_model_bytes,
};
use zumen_geo::{
    Attribute as GeoAttribute, Feature, Form, GeoModel, Geometry, Location, Position as GeoPos,
    Value as GeoValue,
};
use zumen_pointcloud::{Octree, PointCloud, Points};
use zumen_sdk::{Cx, Error};

use crate::geotiff::{GeoInfo, GeoTransform, norm_zero};
use crate::ifd::{DecodedIfd, PagePixels, ResolutionUnit};
use crate::raster::{DemCell, read_dem_cell};
use crate::{DemGrid, MAX_ALLOC, TiffFile, stopped};

const LAYER_IMAGE: LayerId = LayerId(0);
const LAYER_BOUNDS: LayerId = LayerId(1);

fn default_style() -> Style {
    Style {
        color: Inherit::Layer,
        line_type: Inherit::Layer,
        line_type_scale: 1.0,
        line_weight: None,
        transparency: Inherit::Layer,
    }
}

fn make_layer(id: LayerId, name: &str) -> Layer {
    Layer {
        id,
        name: name.to_string(),
        state: Some(LayerState {
            visible: true,
            printable: true,
            editable: true,
            frozen: false,
        }),
        style: None,
        follows_placement: false,
        description: None,
        source: Ref::default(),
    }
}

pub(crate) fn lift_drawing(file: &TiffFile, cx: &mut Cx) -> Result<Drawing2D, Error> {
    let mut spaces = Vec::with_capacity(file.pages.len());
    let mut drafts = Vec::new();
    let mut accounted = 0u64;

    for (idx, page) in file.pages.iter().enumerate() {
        cx.check(Kind::Work, 1)
            .map_err(|s| stopped(cx, s, Some(page.info.source.clone())))?;

        let space_id = SpaceId(u32::try_from(idx).unwrap_or(u32::MAX));
        let (unit, corners) = page_drawing_frame(page, idx == 0 && file.has_world_file);

        let mut elements = Vec::new();
        let prev_dr = drafts.len();
        if matches!(page.data, PagePixels::Native(_)) {
            cx.check(Kind::Elements, 2)
                .map_err(|s| stopped(cx, s, Some(page.info.source.clone())))?;
            cx.check(Kind::Segments, 4)
                .map_err(|s| stopped(cx, s, Some(page.info.source.clone())))?;

            let [bl, br, tr, tl] = corners;
            let pt = |(x, y): (f64, f64)| ModelPoint {
                space: space_id,
                x: norm_zero(x),
                y: norm_zero(y),
            };

            elements.push(Element {
                source: page.info.source.clone(),
                layer: LAYER_IMAGE,
                style: default_style(),
                shape: Shape::Underlay(Underlay {
                    kind: UnderlayKind::Image,
                    resource: Resource {
                        path: ".".to_string(),
                        definition: page.info.source.clone(),
                    },
                    page: Some((idx + 1).to_string()),
                    frame: UnderlayFrame::Pixels {
                        size: [f64::from(page.info.width), f64::from(page.info.height)],
                        origin: pt(bl),
                        right: pt(br),
                        top: pt(tl),
                    },
                    clip: None,
                    visible: true,
                }),
            });

            elements.push(Element {
                source: page.info.source.clone(),
                layer: LAYER_BOUNDS,
                style: default_style(),
                shape: Shape::Polyline(Polyline {
                    vertices: vec![
                        Vertex {
                            point: pt(bl),
                            bulge: 0.0,
                        },
                        Vertex {
                            point: pt(br),
                            bulge: 0.0,
                        },
                        Vertex {
                            point: pt(tr),
                            bulge: 0.0,
                        },
                        Vertex {
                            point: pt(tl),
                            bulge: 0.0,
                        },
                    ],
                    closed: true,
                    width: None,
                    vertex_widths: Vec::new(),
                    line_type_generation: false,
                }),
            });

            let mut fields = vec![
                Field {
                    key: Cow::Borrowed("page"),
                    code: None,
                    value: FieldValue::Integer((idx + 1) as i64),
                },
                Field {
                    key: Cow::Borrowed("width"),
                    code: None,
                    value: FieldValue::Integer(i64::from(page.info.width)),
                },
                Field {
                    key: Cow::Borrowed("height"),
                    code: None,
                    value: FieldValue::Integer(i64::from(page.info.height)),
                },
                Field {
                    key: Cow::Borrowed("bits_per_sample"),
                    code: None,
                    value: FieldValue::Integer(i64::from(page.info.bits_per_sample)),
                },
                Field {
                    key: Cow::Borrowed("samples_per_pixel"),
                    code: None,
                    value: FieldValue::Integer(i64::from(page.info.samples_per_pixel)),
                },
            ];
            if let Some(crs) = page.info.geo.as_ref().and_then(|g| g.crs) {
                fields.push(Field {
                    key: Cow::Borrowed("epsg"),
                    code: None,
                    value: FieldValue::Integer(i64::from(crs.epsg())),
                });
            }
            drafts.push(Draft {
                namespace: Cow::Borrowed("tiff.page"),
                name: "metadata".to_string(),
                version: None,
                schema: 1,
                at: ExtPosition::Model {
                    space: space_id,
                    index: 0,
                },
                fields,
                source: page.info.source.clone(),
            });
        }

        for el in &elements {
            let bytes = check_model_bytes(el, cx)
                .map_err(|s| stopped(cx, s, Some(page.info.source.clone())))?;
            accounted = accounted.saturating_add(bytes);
        }
        for draft in drafts.get(prev_dr..).unwrap_or_default() {
            let bytes = check_draft_bytes(draft, cx)
                .map_err(|s| stopped(cx, s, Some(page.info.source.clone())))?;
            accounted = accounted.saturating_add(bytes);
        }
        let order = (0..elements.len()).collect();
        spaces.push(ModelSpace {
            id: space_id,
            unit,
            axes: Axes::EastNorth,
            elements,
            order,
        });
    }

    let mut drawing = {
        let mut drawing_out = Drawing2D::new();
        drawing_out.spaces = spaces;
        drawing_out.layers = vec![
            make_layer(LAYER_IMAGE, "画像"),
            make_layer(LAYER_BOUNDS, "境界"),
        ];
        drawing_out
    };
    drawing
        .settle_extensions(drafts, cx)
        .map_err(|s| stopped(cx, s, None))?;
    drawing
        .finish_model_bytes(accounted, cx)
        .map_err(|s| stopped(cx, s, None))?;
    Ok(drawing)
}

fn page_drawing_frame(page: &DecodedIfd, has_world_file: bool) -> (Unit, [(f64, f64); 4]) {
    let w = page.info.width;
    let h = page.info.height;
    if let Some(geo) = &page.info.geo
        && let Some(tf) = geo.transform
        && let Some(corners) = tf.footprint_corners(w, h, geo.raster_type)
    {
        if geo.crs.is_some_and(|crs| crs.zone().is_some()) {
            return (Unit::Meter, corners);
        }
        if has_world_file && geo.crs.is_none() {
            return (Unit::Unknown, corners);
        }
    }

    // 非 GeoTIFF（または経緯度画像）は解像度タグがあれば mm 実寸にし、なければピクセル座標にする
    if let (Some(xr), Some(yr)) = (page.info.x_resolution, page.info.y_resolution) {
        let factor_mm = match page.info.resolution_unit {
            ResolutionUnit::Inch => Some(25.4),
            ResolutionUnit::Centimeter => Some(10.0),
            ResolutionUnit::None => None,
        };
        if let Some(mm_per_unit) = factor_mm {
            let w_mm = f64::from(w) * mm_per_unit / xr;
            let h_mm = f64::from(h) * mm_per_unit / yr;
            if w_mm.is_finite() && h_mm.is_finite() && w_mm > 0.0 && h_mm > 0.0 {
                return (
                    Unit::Millimeter,
                    [(0.0, 0.0), (w_mm, 0.0), (w_mm, h_mm), (0.0, h_mm)],
                );
            }
        }
    }

    let wf = f64::from(w);
    let hf = f64::from(h);
    (Unit::Unknown, [(0.0, 0.0), (wf, 0.0), (wf, hf), (0.0, hf)])
}

pub(crate) fn lift_geo(file: &TiffFile, cx: &mut Cx) -> Result<GeoModel, Error> {
    let Some(first) = file.pages.first() else {
        return Ok(GeoModel {
            crs: None,
            height: None,
            features: Vec::new(),
        });
    };

    cx.check(Kind::Work, 1)
        .map_err(|s| stopped(cx, s, Some(first.info.source.clone())))?;

    let crs = first.info.geo.as_ref().and_then(|g| g.crs);
    let height = first.info.geo.as_ref().and_then(|g| g.vertical_crs);

    let Some(crs_val) = crs else {
        if first
            .info
            .geo
            .as_ref()
            .and_then(|g| g.unsupported_epsg)
            .is_none()
        {
            cx.report(Diagnostic::new(codes::TIFF_CRS_MISSING).at(first.info.source.clone()));
        }
        return Ok(GeoModel {
            crs: None,
            height,
            features: Vec::new(),
        });
    };

    let Some(geo) = &first.info.geo else {
        return Ok(GeoModel {
            crs: Some(crs_val),
            height,
            features: Vec::new(),
        });
    };
    let Some(tf) = geo.transform else {
        cx.report(Diagnostic::new(codes::TIFF_CRS_MISSING).at(first.info.source.clone()));
        return Ok(GeoModel {
            crs: Some(crs_val),
            height,
            features: Vec::new(),
        });
    };
    let Some([bl, br, tr, tl]) =
        tf.footprint_corners(first.info.width, first.info.height, geo.raster_type)
    else {
        return Ok(GeoModel {
            crs: Some(crs_val),
            height,
            features: Vec::new(),
        });
    };

    cx.check(Kind::Elements, 1)
        .map_err(|s| stopped(cx, s, Some(first.info.source.clone())))?;
    cx.check(Kind::Segments, 5)
        .map_err(|s| stopped(cx, s, Some(first.info.source.clone())))?;

    let ring_coords = [bl, br, tr, tl, bl];
    let outer = if crs_val.zone().is_some() {
        ring_coords
            .iter()
            .map(|&(x, y)| Location {
                position: GeoPos::Map(MapPoint {
                    northing: norm_zero(y),
                    easting: norm_zero(x),
                }),
                height: None,
            })
            .collect()
    } else {
        ring_coords
            .iter()
            .map(|&(lon, lat)| Location {
                position: GeoPos::Geo(GeoPoint {
                    latitude: norm_zero(lat),
                    longitude: norm_zero(lon),
                }),
                height: None,
            })
            .collect()
    };

    let attributes = vec![
        GeoAttribute {
            name: "width".to_string(),
            value: GeoValue::Integer(i64::from(first.info.width)),
        },
        GeoAttribute {
            name: "height".to_string(),
            value: GeoValue::Integer(i64::from(first.info.height)),
        },
        GeoAttribute {
            name: "bands".to_string(),
            value: GeoValue::Integer(i64::from(first.info.samples_per_pixel)),
        },
        GeoAttribute {
            name: "bits_per_sample".to_string(),
            value: GeoValue::Integer(i64::from(first.info.bits_per_sample)),
        },
        GeoAttribute {
            name: "compression".to_string(),
            value: GeoValue::Integer(i64::from(first.info.compression)),
        },
        GeoAttribute {
            name: "pages".to_string(),
            value: GeoValue::Integer(file.pages.len() as i64),
        },
    ];

    Ok(GeoModel {
        crs: Some(crs_val),
        height,
        features: vec![Feature {
            id: "page-1".to_string(),
            kind: "raster_footprint".to_string(),
            code: None,
            name: None,
            attributes,
            geometries: vec![Geometry {
                lod: None,
                form: Form::Area {
                    outer,
                    holes: Vec::new(),
                },
            }],
            parent: None,
            source: first.info.source.clone(),
        }],
    })
}

/// 標高格子として読む IFD と、その画素・地理情報・座標系・変換
struct DemPage<'f> {
    page: &'f DecodedIfd,
    native: &'f [u8],
    geo: &'f GeoInfo,
    crs: zumen_crs::Crs,
    tf: GeoTransform,
}

/// 標高格子として読む IFD を選び、読めなければ理由を診断する
fn dem_page<'f>(file: &'f TiffFile, cx: &mut Cx) -> Result<DemPage<'f>, Error> {
    let Some(page) = file
        .pages
        .iter()
        .find(|p| p.is_dem_candidate())
        .or_else(|| file.pages.first())
    else {
        return Err(Error::Unsupported);
    };

    let PagePixels::Native(native) = &page.data else {
        cx.report(
            Diagnostic::new(codes::TIFF_GRID_UNSUPPORTED)
                .with("reason", "page-unsupported")
                .at(page.info.source.clone()),
        );
        return Err(Error::Unsupported);
    };

    if !page.is_dem_candidate() {
        cx.report(
            Diagnostic::new(codes::TIFF_GRID_UNSUPPORTED)
                .with("reason", "not-single-band-elevation")
                .at(page.info.source.clone()),
        );
        return Err(Error::Unsupported);
    }

    let Some(geo) = &page.info.geo else {
        cx.report(Diagnostic::new(codes::TIFF_CRS_MISSING).at(page.info.source.clone()));
        return Err(Error::Unsupported);
    };
    let Some(crs) = geo.crs else {
        if geo.unsupported_epsg.is_none() {
            cx.report(Diagnostic::new(codes::TIFF_CRS_MISSING).at(page.info.source.clone()));
        }
        return Err(Error::Unsupported);
    };
    if crs.zone().is_none() {
        cx.report(
            Diagnostic::new(codes::TIFF_GRID_UNSUPPORTED)
                .with("reason", "geographic-crs")
                .at(page.info.source.clone()),
        );
        return Err(Error::Unsupported);
    }
    let Some(tf) = geo.transform else {
        cx.report(
            Diagnostic::new(codes::TIFF_GRID_UNSUPPORTED)
                .with("reason", "missing-transform")
                .at(page.info.source.clone()),
        );
        return Err(Error::Unsupported);
    };

    let cell_count = u64::from(page.info.width).saturating_mul(u64::from(page.info.height));
    if cell_count.saturating_mul(24) > MAX_ALLOC {
        cx.report(
            Diagnostic::new(codes::TIFF_GRID_UNSUPPORTED)
                .with("reason", "grid-too-large")
                .at(page.info.source.clone()),
        );
        return Err(Error::Unsupported);
    }
    Ok(DemPage {
        page,
        native,
        geo,
        crs,
        tf,
    })
}

/// 除いたセルの数を、理由ごとに知らせる。nodata・非有限値・読めない値の順
fn report_dropped(dropped: [u64; 3], source: &Ref, cx: &mut Cx) {
    for (cells, reason) in dropped
        .into_iter()
        .zip(["nodata", "non-finite", "unreadable"])
    {
        if cells > 0 {
            cx.report(
                Diagnostic::new(codes::TIFF_CELL_DROPPED)
                    .with("reason", reason)
                    .with("cells", cells)
                    .at(source.clone()),
            );
        }
    }
}

pub(crate) fn lift_dem_grid(file: &TiffFile, cx: &mut Cx) -> Result<DemGrid, Error> {
    let DemPage {
        page,
        native,
        geo,
        crs,
        tf,
    } = dem_page(file, cx)?;
    let (w, h) = (page.info.width, page.info.height);
    let source = &page.info.source;
    let cell_count = u64::from(w).saturating_mul(u64::from(h));
    cx.check(Kind::DecodedBytes, cell_count.saturating_mul(24))
        .map_err(|s| stopped(cx, s, Some(source.clone())))?;
    let mut cells: Vec<[f64; 3]> = Vec::new();
    if cells.try_reserve_exact(cell_count as usize).is_err() {
        cx.report(
            Diagnostic::new(codes::TIFF_GRID_UNSUPPORTED)
                .with("reason", "grid-too-large")
                .at(source.clone()),
        );
        return Err(Error::Unsupported);
    }
    let mut dropped = [0u64; 3];
    for row in 0..h {
        cx.check(Kind::Work, u64::from(w))
            .map_err(|s| stopped(cx, s, Some(source.clone())))?;
        for col in 0..w {
            let center = tf.cell_center(col, row, geo.raster_type);
            let elev = match read_dem_cell(file.endian, page, native, col, row) {
                DemCell::Value(v) if center.is_some() => norm_zero(v),
                DemCell::NoData => {
                    dropped[0] += 1;
                    f64::NAN
                }
                DemCell::NonFinite => {
                    dropped[1] += 1;
                    f64::NAN
                }
                DemCell::Value(_) | DemCell::Unreadable => {
                    dropped[2] += 1;
                    f64::NAN
                }
            };
            let (x, y) = center.unwrap_or((f64::NAN, f64::NAN));
            cells.push([norm_zero(x), norm_zero(y), elev]);
        }
    }
    report_dropped(dropped, source, cx);
    let step = |col: u32, row: u32| {
        let (a, b) = (
            tf.cell_center(0, 0, geo.raster_type)?,
            tf.cell_center(col, row, geo.raster_type)?,
        );
        Some(libm::hypot(b.0 - a.0, b.1 - a.1))
    };
    let spacing = [step(1, 0), step(0, 1)]
        .into_iter()
        .flatten()
        .filter(|d| d.is_finite() && *d > 0.0)
        .fold(f64::INFINITY, f64::min);
    Ok(DemGrid {
        columns: w,
        rows: h,
        cells,
        spacing: if spacing.is_finite() { spacing } else { 1.0 },
        crs,
        vertical: geo.vertical_crs,
        source: source.clone(),
    })
}

pub(crate) fn lift_pointcloud(file: &TiffFile, cx: &mut Cx) -> Result<PointCloud, Error> {
    let DemPage {
        page,
        native,
        geo,
        crs,
        tf,
    } = dem_page(file, cx)?;
    let (w, h) = (page.info.width, page.info.height);
    let cell_count = u64::from(w).saturating_mul(u64::from(h));

    let init_cap = (cell_count as usize).min(65536);
    let mut northing = Vec::with_capacity(init_cap);
    let mut easting = Vec::with_capacity(init_cap);
    let mut height = Vec::with_capacity(init_cap);

    // 除いたセルの数。nodata・非有限値・読めない値（位置を求められないセルを含む）の順
    let mut dropped = [0u64; 3];
    for row in 0..h {
        cx.check(Kind::Work, u64::from(w))
            .map_err(|s| stopped(cx, s, Some(page.info.source.clone())))?;
        for col in 0..w {
            let elev = match read_dem_cell(file.endian, page, native, col, row) {
                DemCell::Value(v) => v,
                DemCell::NoData => {
                    dropped[0] += 1;
                    continue;
                }
                DemCell::NonFinite => {
                    dropped[1] += 1;
                    continue;
                }
                DemCell::Unreadable => {
                    dropped[2] += 1;
                    continue;
                }
            };
            let Some((x, y)) = tf.cell_center(col, row, geo.raster_type) else {
                dropped[2] += 1;
                continue;
            };
            cx.check(Kind::Elements, 1)
                .map_err(|s| stopped(cx, s, Some(page.info.source.clone())))?;
            cx.check(Kind::DecodedBytes, 24)
                .map_err(|s| stopped(cx, s, Some(page.info.source.clone())))?;
            northing.push(norm_zero(y));
            easting.push(norm_zero(x));
            height.push(norm_zero(elev));
        }
    }

    report_dropped(dropped, &page.info.source, cx);
    cx.check(
        Kind::DecodedBytes,
        (northing.len() as u64).saturating_mul(16),
    )
    .map_err(|s| stopped(cx, s, Some(page.info.source.clone())))?;
    let points = Points {
        northing,
        easting,
        height,
        intensity: None,
        classification: None,
        color: None,
        returns: None,
        time: None,
    };
    let octree =
        Octree::build(&points, cx).map_err(|s| stopped(cx, s, Some(page.info.source.clone())))?;

    Ok(PointCloud {
        omissions: Vec::new(),
        las_adjusted_time: None,
        crs: Some(crs),
        vertical: geo.vertical_crs,
        unsupported_vertical_epsg: geo.unsupported_vertical_epsg,
        points,
        octree,
        source: page.info.source.clone(),
    })
}
