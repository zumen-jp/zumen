//! 建物要素が持つ `Geometry` の表示（直接・レイヤ・材料）から、書き出し用の面色と透明度を引く。
//!
//! 既存の `zumen_scene3d::build` が参照する `building.components.style` を、要素ごとに
//! 決定的な規則（`Geometry::resolved_surface`）で補う。複数色の混在や未対応・競合は
//! 黙って 1 色へまとめず未解決のまま残す。

use crate::Error;
use zumen_base::{Cx, Kind};
use zumen_building::{
    Building, ElementRef, Geometry, GeometryError, GeometryLinks, GeometryRef,
    GeometrySurfaceStyle, ResolvedSurface, SurfaceAppearance, SurfaceSide,
};

#[derive(Clone, Copy, PartialEq)]
struct ResolvedColor {
    rgb: [f64; 3],
    transparency: Option<f64>,
}

fn valid_rgb(rgb: [f64; 3]) -> bool {
    rgb.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v))
}

fn valid_transparency(t: Option<f64>) -> bool {
    t.is_none_or(|v| v.is_finite() && (0.0..=1.0).contains(&v))
}

fn pick_surface_color(surfaces: &[GeometrySurfaceStyle]) -> Option<ResolvedColor> {
    let preferred = surfaces
        .iter()
        .find(|s| matches!(s.definition.side, SurfaceSide::Both | SurfaceSide::Positive))
        .or_else(|| surfaces.first())?;
    let shading = &preferred.definition.shading;
    if !valid_rgb(shading.colour.rgb) || !valid_transparency(shading.transparency) {
        return None;
    }
    Some(ResolvedColor {
        rgb: shading.colour.rgb,
        transparency: shading.transparency,
    })
}

#[derive(Clone, Copy)]
enum ColorOutcome {
    None,
    One(ResolvedColor),
    Conflict,
}

impl ColorOutcome {
    fn merge(&mut self, next: ResolvedColor) {
        match *self {
            Self::None => *self = Self::One(next),
            Self::One(existing) => {
                let same_rgb = existing
                    .rgb
                    .iter()
                    .zip(next.rgb)
                    .all(|(a, b)| a.to_bits() == b.to_bits());
                let same_t = match (existing.transparency, next.transparency) {
                    (Some(a), Some(b)) => a.to_bits() == b.to_bits(),
                    (None, None) => true,
                    _ => false,
                };
                if !(same_rgb && same_t) {
                    *self = Self::Conflict;
                }
            }
            Self::Conflict => {}
        }
    }
}

fn walk_representation(
    geom: &Geometry,
    rep: GeometryRef,
    path: &mut Vec<GeometryRef>,
    outcome: &mut ColorOutcome,
    cx: &mut Cx,
) -> Result<(), Error> {
    if matches!(outcome, ColorOutcome::Conflict) {
        return Ok(());
    }
    cx.check(Kind::Work, 1)?;
    cx.enter()?;
    let res = (|| -> Result<(), Error> {
        let Some(node) = geom.data().nodes.get(rep.0 as usize) else {
            return Ok(());
        };
        let GeometryLinks::Representation { items, .. } = &node.links else {
            return Ok(());
        };
        for &item in items {
            cx.check(Kind::Work, 1)?;
            if path.contains(&item) {
                continue;
            }
            let Some(child) = geom.data().nodes.get(item.0 as usize) else {
                continue;
            };
            match &child.links {
                GeometryLinks::Mapped(map_ref) => {
                    if path.contains(map_ref) {
                        continue;
                    }
                    let Some(map_node) = geom.data().nodes.get(map_ref.0 as usize) else {
                        continue;
                    };
                    let GeometryLinks::Map(target_rep) = map_node.links else {
                        continue;
                    };
                    if path.contains(&target_rep) {
                        continue;
                    }
                    path.push(item);
                    path.push(*map_ref);
                    path.push(target_rep);
                    let sub = walk_representation(geom, target_rep, path, outcome, cx);
                    path.pop();
                    path.pop();
                    path.pop();
                    sub?;
                }
                GeometryLinks::Definition(_)
                | GeometryLinks::Representation { .. }
                | GeometryLinks::Map(_) => {}
                GeometryLinks::Set { .. } | GeometryLinks::Boolean { .. } | GeometryLinks::Leaf => {
                    path.push(item);
                    let resolved = geom.resolved_surface(path, cx);
                    path.pop();
                    match resolved {
                        Ok(ResolvedSurface::Item(SurfaceAppearance::Value {
                            surfaces, ..
                        })) => {
                            if let Some(color) = pick_surface_color(surfaces) {
                                outcome.merge(color);
                            }
                        }
                        Ok(ResolvedSurface::Material { representation, .. }) => {
                            for mat_item in &representation.items {
                                cx.check(Kind::Work, 1)?;
                                if let Some(color) = pick_surface_color(&mat_item.surfaces) {
                                    outcome.merge(color);
                                }
                            }
                        }
                        Ok(
                            ResolvedSurface::Unspecified
                            | ResolvedSurface::Unsupported
                            | ResolvedSurface::Ambiguous { .. }
                            | ResolvedSurface::Item(_),
                        ) => {}
                        Err(GeometryError::Stopped(stop)) => return Err(Error::Stopped(stop)),
                        Err(_) => {}
                    }
                }
                _ => {}
            }
            if matches!(outcome, ColorOutcome::Conflict) {
                break;
            }
        }
        Ok(())
    })();
    cx.leave();
    res
}

fn resolve_element_color(geom: &Geometry, cx: &mut Cx) -> Result<Option<ResolvedColor>, Error> {
    let Some(root) = geom.data().root else {
        return Ok(None);
    };
    let Some(root_node) = geom.data().nodes.get(root.0 as usize) else {
        return Ok(None);
    };
    let GeometryLinks::Definition(reps) = &root_node.links else {
        return Ok(None);
    };

    let has_body = reps.iter().any(|&rep| {
        geom.data().nodes.get(rep.0 as usize).is_some_and(|n| {
            matches!(
                &n.links,
                GeometryLinks::Representation {
                    identifier: Some(id),
                    ..
                } if id == "Body"
            )
        })
    });

    let mut path = Vec::with_capacity(8);
    path.push(root);
    let mut outcome = ColorOutcome::None;
    for &rep in reps {
        cx.check(Kind::Work, 1)?;
        if has_body {
            let is_body = geom.data().nodes.get(rep.0 as usize).is_some_and(|n| {
                matches!(
                    &n.links,
                    GeometryLinks::Representation {
                        identifier: Some(id),
                        ..
                    } if id == "Body"
                )
            });
            if !is_body {
                continue;
            }
        }
        path.push(rep);
        let res = walk_representation(geom, rep, &mut path, &mut outcome, cx);
        path.pop();
        res?;
        if matches!(outcome, ColorOutcome::Conflict) {
            return Ok(None);
        }
    }
    Ok(match outcome {
        ColorOutcome::One(color) => Some(color),
        ColorOutcome::None | ColorOutcome::Conflict => None,
    })
}

/// 建物の各要素が持つ `Geometry` の表示定義から、未設定の `components.style` の面色・透明度を補う。
///
/// 既に `surface_color` が設定されている要素は上書きしない。単一の一意な色が解決できた要素だけ
/// 補い、複数色の混在・競合・未対応は未解決のまま残す。予算と中断は `cx` を共有する。
pub fn resolve_building_styles(building: &mut Building, cx: &mut Cx) -> Result<(), Error> {
    let count = building.elements().len();
    for idx in 0..count {
        cx.check(Kind::Work, 1)?;
        let elem = ElementRef(u32::try_from(idx).map_err(|_| Error::Invalid("size"))?);
        if building
            .components
            .style
            .get(elem)
            .is_some_and(|s| s.surface_color.is_some())
        {
            continue;
        }
        let Some(geom) = building.geometry(elem) else {
            continue;
        };
        let Some(color) = resolve_element_color(geom, cx)? else {
            continue;
        };
        cx.check(Kind::DecodedBytes, 64)?;
        let mut style = building
            .components
            .style
            .get(elem)
            .cloned()
            .unwrap_or_default();
        style.surface_color = Some(color.rgb);
        if style.transparency.is_none() {
            style.transparency = color.transparency;
        }
        building.components.style.insert(elem, style);
    }
    Ok(())
}
