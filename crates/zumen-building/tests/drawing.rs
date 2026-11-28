//! 合成した建物の平断面・断面・立面と、元の要素への対応。
#![cfg(feature = "drawing")]
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "試験用に作る既知の建物と、その期待値の検査"
)]

#[path = "support/evaluation.rs"]
mod fixtures;

#[path = "support/drawing.rs"]
mod drawing_fixtures;
use drawing_fixtures::*;
use fixtures::*;
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits, Stop};
use zumen_building::{
    drawing::{self, Options, Role, Side, View},
    *,
};

use zumen_drawing::{ModelLength, PaperLength, Shape, SpaceId};
use zumen_geom3d::Failure;

#[test]
fn plan_section_and_elevation_have_roles_scale_and_original_sources() {
    let b = cube();
    let views = [
        View::Plan {
            floor: point(0.0, 0.0, 0.0),
            height: 500.0,
            depth: 1000.0,
        },
        View::Vertical {
            start: point(0.0, 500.0, 0.0),
            end: point(1000.0, 500.0, 0.0),
            side: Side::Right,
            depth: 1000.0,
            section: true,
        },
        View::Vertical {
            start: point(0.0, -100.0, 0.0),
            end: point(1000.0, -100.0, 0.0),
            side: Side::Right,
            depth: 1200.0,
            section: false,
        },
    ];
    for view in views {
        let out = with(|cx| drawing::cut(&b, options(view), cx)).unwrap();
        assert!(out.complete);
        assert!(!out.lines.is_empty());
        assert_eq!(
            out.lines.iter().any(|l| l.role == Role::Cut),
            view.frame().unwrap().is_section()
        );
        assert_eq!(out.drawing.spaces[0].unit, zumen_drawing::Unit::Millimeter);
        let view = &out.drawing.sheets[0].views[0];
        assert_eq!(
            view.paper_length(
                ModelLength {
                    space: SpaceId(0),
                    value: 1000.0
                },
                [1.0, 0.0]
            ),
            Some(PaperLength(10.0))
        );
        let mut names = zumen_drawing::id::Namer::new("space/0");
        for (i, line) in out.lines.iter().enumerate() {
            let source = &out.sources[line.source];
            assert_eq!(source.id, b.id(ElementRef(0)).unwrap());
            assert_eq!(source.item, Some(GeometryRef(0)));
            assert_eq!(source.shape_instance, Some(42));
            assert_eq!(source.global_id.as_deref(), Some("0000000000000000000001"));
            assert_eq!(
                line.drawing_id,
                names.next(i, &out.drawing.spaces[0].elements[i])
            );
            assert_eq!(
                out.drawing.spaces[0].elements[i].source.id(),
                Some(line.id.as_str())
            );
            assert!(out.drawing.extensions[i].is_current(&out.drawing));
        }
        let again = with(|cx| drawing::cut(&b, options(views[0]), cx)).unwrap();
        let repeat = with(|cx| drawing::cut(&b, options(views[0]), cx)).unwrap();
        assert_eq!(again, repeat);
    }
}

#[test]
fn opening_remains_a_gap_in_the_wall_cut_at_large_coordinates() {
    let b = building();
    let original = b.clone();
    let out = with(|cx| {
        drawing::cut(
            &b,
            options(View::Plan {
                floor: point(1e9, 2e9, 3000.0),
                height: 1000.0,
                depth: 1500.0,
            }),
            cx,
        )
    })
    .unwrap();
    assert_eq!(b, original);
    let mut wall_lines = 0;
    for line in &out.lines {
        let source = &out.sources[line.source];
        assert!(!matches!(
            b.components.opening.get(source.element),
            Some(Opening::Voids(_))
        ));
        if source.element != ElementRef(0) || line.role != Role::Cut {
            continue;
        }
        wall_lines += 1;
        let Shape::Line { start, end } = out.drawing.spaces[0].elements[line.index].shape else {
            panic!()
        };
        let middle = (start.x + end.x) / 2.0;
        assert!(
            middle <= 500.0 || middle >= 1500.0,
            "opening gap: {start:?} {end:?}"
        );
    }
    assert!(wall_lines >= 8);
}

#[test]
fn drawing_stops_on_shared_budgets_and_rejects_unknown_units() {
    let b = cube();
    let options = options(View::Plan {
        floor: point(0.0, 0.0, 0.0),
        height: 500.0,
        depth: 1000.0,
    });
    for kind in [Kind::Work, Kind::DecodedBytes, Kind::Segments] {
        let mut budget = Budget::new(Limits::default().with(kind, Limit::Finite(0)));
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        let result = drawing::cut(&b, options, &mut Cx::new(&mut budget, &mut diag, &cancel));
        assert!(matches!(result, Err(Failure::Stopped(Stop::Exceeded(e))) if e.kind == kind));
    }
    let mut unknown = b.clone();
    unknown.document.units.clear();
    assert!(matches!(
        with(|cx| drawing::cut(&unknown, options, cx)),
        Err(Failure::Invalid("drawing_unit"))
    ));
}

#[test]
fn joinery_uses_plan_then_typed_operation_symbol_then_cut_geometry() {
    let symbol_curves = [line_graph(321.0)];
    let rules = [drawing::JoinerySymbol {
        element: None,
        set: "panel",
        property: "PanelOperation",
        type_name: "IfcDoorPanelOperationEnum",
        operation: "SWINGING",
        curves: &symbol_curves,
    }];
    let mut opts = options(View::Plan {
        floor: point(0.0, 0.0, 0.0),
        height: 500.0,
        depth: 1000.0,
    });
    // 生存期間が異なる記号の列を、呼び出しごとの設定に渡す。
    let symbol_options = Options {
        symbols: &rules,
        ..opts
    };
    let mut b = door();
    let symbol = with(|cx| drawing::cut(&b, symbol_options, cx)).unwrap();
    assert!(symbol.complete);
    assert_eq!(symbol.lines.len(), 1);
    assert_eq!(symbol.lines[0].role, Role::Annotation);
    assert_eq!(symbol.sources[0].item, None);
    let Shape::Line { end, .. } = symbol.drawing.spaces[0].elements[0].shape else {
        panic!()
    };
    assert_eq!(end.x, 321.0);
    // 幅のある建具記号が格子で消えた場合は、母体の線を描けても不完全にする。
    let tiny = [line_graph(1.0)];
    let small_rules = [drawing::JoinerySymbol {
        curves: &tiny,
        ..rules[0].clone()
    }];
    let mut diagnostics = Diagnostics::new();
    let small = drawing::cut(
        &b,
        Options {
            symbols: &small_rules,
            tolerance: 10.0,
            ..opts
        },
        &mut Cx::new(
            &mut Budget::default(),
            &mut diagnostics,
            &CancelToken::new(),
        ),
    )
    .unwrap();
    assert!(!small.complete);
    assert_eq!(small.statistics.collapsed, 1);
    assert!(
        diagnostics
            .iter()
            .any(|d| d.code() == zumen_base::codes::BUILDING_LINE_DROPPED
                && d.param("reason")
                    == Some(&zumen_base::Value::Text("projected_curve".to_owned())))
    );

    add_plan(&mut b);
    let plan = with(|cx| drawing::cut(&b, symbol_options, cx)).unwrap();
    assert!(plan.complete);
    assert_eq!(plan.lines.len(), 1);
    assert_eq!(plan.sources[0].shape_instance, Some(99));
    let Shape::Line { end, .. } = plan.drawing.spaces[0].elements[0].shape else {
        panic!()
    };
    assert_eq!(end.x, 123.0);
    let mut diag = Diagnostics::new();
    opts.symbols = &[];
    let fallback = drawing::cut(
        &door(),
        opts,
        &mut Cx::new(&mut Budget::default(), &mut diag, &CancelToken::new()),
    )
    .unwrap();
    assert!(fallback.lines.iter().any(|l| l.role == Role::Cut));
    assert!(
        diag.iter()
            .any(|d| d.code() == zumen_base::codes::BUILDING_JOINERY_DRAWN)
    );
}

#[test]
fn failed_geometry_reports_its_element_and_has_no_invented_lines() {
    let mut b = cube();
    let mut geometry = b.geometry(ElementRef(0)).unwrap().data().clone();
    geometry.nodes[0].definition = GeometryDefinition::Unsupported("test_surface".into());
    with(|cx| b.insert_geometry(ElementRef(0), Geometry::new(geometry, cx).unwrap(), cx)).unwrap();
    let mut diag = Diagnostics::new();
    let out = drawing::cut(
        &b,
        options(View::Plan {
            floor: point(0.0, 0.0, 0.0),
            height: 500.0,
            depth: 1000.0,
        }),
        &mut Cx::new(&mut Budget::default(), &mut diag, &CancelToken::new()),
    )
    .unwrap();
    assert!(!out.complete);
    assert!(out.lines.is_empty());
    assert!(
        diag.iter()
            .any(|d| d.code() == zumen_base::codes::BUILDING_SHAPE_DROPPED
                && d.places().iter().any(|p| p.id() == Some("i1")))
    );
}

#[test]
fn grid_lines_keep_axis_and_curve_sources_and_define_a_vertical_view() {
    let mut b = cube();
    let (owner, axis) = add_grid(&mut b);
    let out = with(|cx| {
        drawing::cut(
            &b,
            options(View::Plan {
                floor: point(0.0, 0.0, 0.0),
                height: 500.0,
                depth: 1000.0,
            }),
            cx,
        )
    })
    .unwrap();
    assert!(out.complete);
    let lines = out
        .lines
        .iter()
        .filter(|l| l.role == Role::Grid)
        .collect::<Vec<_>>();
    assert_eq!(lines.len(), 1);
    let source = &out.sources[lines[0].source];
    assert_eq!(source.element, axis);
    assert_eq!(source.instance, Some(202));
    assert_eq!(source.shape_instance, Some(203));
    let request = drawing::GridView {
        grid: owner,
        axis,
        elevation: 3000.0,
        side: Side::Right,
        depth: 5000.0,
        section: true,
    };
    let view = with(|cx| request.view(&b, cx)).unwrap();
    assert_eq!(
        view,
        View::Vertical {
            start: point(0.0, 0.0, 3000.0),
            end: point(2000.0, 0.0, 3000.0),
            side: Side::Right,
            depth: 5000.0,
            section: true
        }
    );
    let mut geometry = b.geometry(owner).unwrap().data().clone();
    let Some(Acquired::Value(grid)) = &mut geometry.grid else {
        panic!()
    };
    grid.axes[0].definition.same_sense = false;
    with(|cx| b.insert_geometry(owner, Geometry::new(geometry, cx).unwrap(), cx)).unwrap();
    let reversed = with(|cx| request.view(&b, cx)).unwrap();
    assert_eq!(
        reversed,
        View::Vertical {
            start: point(2000.0, 0.0, 3000.0),
            end: point(0.0, 0.0, 3000.0),
            side: Side::Right,
            depth: 5000.0,
            section: true
        }
    );
    let invalid = drawing::GridView {
        axis: ElementRef(0),
        ..request
    };
    assert!(with(|cx| invalid.view(&b, cx)).is_err());
}

#[test]
fn joinery_symbol_retains_the_body_as_an_occluder() {
    let mut b = door();
    add_plan(&mut b);
    let behind = add(
        &mut b,
        data(
            vec![cuboid([200.0, 200.0, 0.0], [800.0, 800.0, 100.0])],
            &[0],
            "Body",
        ),
        "IfcSlab",
    );
    let out = with(|cx| {
        drawing::cut(
            &b,
            options(View::Plan {
                floor: point(0.0, 0.0, 0.0),
                height: 500.0,
                depth: 1000.0,
            }),
            cx,
        )
    })
    .unwrap();
    let lines = out
        .lines
        .iter()
        .filter(|l| out.sources[l.source].element == behind)
        .collect::<Vec<_>>();
    assert!(!lines.is_empty());
    assert!(lines.iter().all(|l| l.role == Role::Hidden));
    assert_eq!(
        out.lines
            .iter()
            .filter(|l| out.sources[l.source].element == ElementRef(0))
            .count(),
        1
    );
}

#[test]
fn spatial_volume_does_not_hide_the_physical_elements_inside_it() {
    let mut b = cube();
    b.components.spatial.insert(
        ElementRef(0),
        Spatial {
            kind: SpatialKind::Space,
            elevation: None,
            ref_elevation: None,
        },
    );
    let inside = add(
        &mut b,
        data(
            vec![cuboid([200.0, 200.0, 0.0], [800.0, 800.0, 100.0])],
            &[0],
            "Body",
        ),
        "IfcSlab",
    );
    let out = with(|cx| {
        drawing::cut(
            &b,
            options(View::Plan {
                floor: point(0.0, 0.0, 0.0),
                height: 500.0,
                depth: 1000.0,
            }),
            cx,
        )
    })
    .unwrap();
    assert!(
        out.lines
            .iter()
            .any(|line| out.sources[line.source].element == inside && line.role == Role::Visible)
    );
    assert!(out.lines.iter().any(|line| out.sources[line.source].element == ElementRef(0) && line.role == Role::Cut));
}

#[test]
fn horizontal_cylinder_silhouette_has_no_spurious_visibility_drops_across_angles_and_grids() {
    let angles = [
        (1.0, 0.0),
        (0.6, 0.8),
        (
            libm::cos(core::f64::consts::FRAC_PI_6),
            libm::sin(core::f64::consts::FRAC_PI_6),
        ),
        (
            libm::cos(core::f64::consts::FRAC_PI_4),
            libm::sin(core::f64::consts::FRAC_PI_4),
        ),
        (0.0, 1.0),
    ];
    let (rc, rs) = (libm::cos(0.2), libm::sin(0.2));
    for origin in [[0.0, 0.0, 0.0], [1e9, 2e9, 3000.0]] {
        for (c, s) in angles {
            let mut b = Building::new(Document {
                units: vec![mm()],
                ..Document::default()
            });
            // 上下の稜線が 2D で重ならないよう軸回りにわずかに傾け、扉ハンドルと同様のシルエット共有頂点を作る。
            let cylinder = node(
                GeometryLinks::Leaf,
                GeometryDefinition::Extrusion {
                    definition: ProfileExtrusion {
                        profile: AreaProfile {
                            name: None,
                            position: None,
                            kind: AreaProfileKind::Circle { radius: 10.0 },
                        },
                        position: Some(AxisPlacement3 {
                            location: [0.0, 0.0, 300.0],
                            axis: Some([c, s, 0.0]),
                            reference_direction: Some([-s * rc, c * rc, rs]),
                        }),
                        direction: [0.0, 0.0, 1.0],
                        depth: 100.0,
                    },
                    boundary: None,
                    length_unit: Some(mm()),
                },
            );
            let e = add(&mut b, data(vec![cylinder], &[0], "Body"), "IfcDoor");
            b.components.placement.insert(
                e,
                Placement {
                    relative_to: None,
                    local: Local::Transform(Transform::translation(
                        origin[0], origin[1], origin[2],
                    )),
                },
            );
            for depth in [500.0, 2000.0] {
                for tolerance in [0.01, 0.001, 0.00001] {
                    let out = with(|cx| {
                        drawing::cut(
                            &b,
                            Options {
                                tolerance,
                                chord: 0.2,
                                ..options(View::Plan {
                                    floor: point(origin[0], origin[1], origin[2]),
                                    height: 500.0,
                                    depth,
                                })
                            },
                            cx,
                        )
                    })
                    .unwrap();
                    assert!(
                        out.complete,
                        "origin={origin:?} angle=({c},{s}) depth={depth} tol={tolerance} dropped={:?}",
                        out.dropped
                    );
                    assert_eq!(out.statistics.collapsed, 0);
                    assert!(out.dropped.is_empty());
                    assert!(out.lines.iter().any(|l| l.role == Role::Visible));
                    assert!(out.lines.iter().any(|l| l.role == Role::Hidden));
                }
            }
        }
    }
}

#[test]
fn rotated_extrusion_in_angled_vertical_view_keeps_complete_at_large_coordinates() {
    let cases = [
        (0.6, 0.8, [600.0, 800.0], [400.0, -300.0]),
        (
            core::f64::consts::FRAC_1_SQRT_2,
            core::f64::consts::FRAC_1_SQRT_2,
            [1000.0, 1000.0],
            [500.0, -500.0],
        ),
    ];
    for (c, s, span, shift) in cases {
        let mut b = Building::new(Document {
            units: vec![mm()],
            ..Document::default()
        });
        let box_node = cuboid([-200.0, -100.0, 0.0], [200.0, 100.0, 600.0]);
        let e = add(&mut b, data(vec![box_node], &[0], "Body"), "IfcWall");
        let base = [1e9, 2e9, 3000.0];
        // 要素の配置で回転と大きな座標を与え、投影前の局所辺が見る向きに平行な状態を保つ。
        b.components.placement.insert(
            e,
            Placement {
                relative_to: None,
                local: Local::Transform(Transform([
                    [c, -s, 0.0, base[0]],
                    [s, c, 0.0, base[1]],
                    [0.0, 0.0, 1.0, base[2]],
                ])),
            },
        );
        for (side, section) in [(Side::Right, true), (Side::Left, false)] {
            let sign = match (section, side) {
                (true, _) => 0.0,
                (false, Side::Right) => 1.0,
                (false, Side::Left) => -1.0,
            };
            let view = View::Vertical {
                start: point(
                    base[0] + shift[0] * sign,
                    base[1] + shift[1] * sign,
                    base[2],
                ),
                end: point(
                    base[0] + shift[0] * sign + span[0],
                    base[1] + shift[1] * sign + span[1],
                    base[2],
                ),
                side,
                depth: 1500.0,
                section,
            };
            for tolerance in [0.01, 0.001] {
                let out = with(|cx| {
                    drawing::cut(
                        &b,
                        Options {
                            tolerance,
                            ..options(view)
                        },
                        cx,
                    )
                })
                .unwrap();
                assert!(
                    out.complete,
                    "angle=({c},{s}) side={side:?} section={section} tol={tolerance} dropped={:?}",
                    out.dropped
                );
                assert_eq!(out.statistics.collapsed, 0);
                assert!(out.dropped.is_empty());
                assert!(!out.lines.is_empty());
            }
        }
    }
}

#[test]
fn dropped_edges_spans_and_curves_keep_coordinates_and_element_ids_in_saved_drawing() {
    use zumen_building::drawing::DropKind;
    use zumen_drawing::{Basis, FieldValue, Target};

    let mut b = Building::new(Document {
        units: vec![mm()],
        ..Document::default()
    });
    // 1) 実際に 0.8 µm の傾きを持つ押し出し辺（粗い格子 0.01 mm で縮退、細かい格子 0.001 mm で描画）。
    let tilted = node(
        GeometryLinks::Leaf,
        GeometryDefinition::Extrusion {
            definition: ProfileExtrusion {
                profile: AreaProfile {
                    name: None,
                    position: None,
                    kind: AreaProfileKind::Rectangle {
                        x_dim: 100.0,
                        y_dim: 100.0,
                    },
                },
                position: Some(axis([100.0, 100.0, 100.0])),
                direction: [0.0008, 0.0, 100.0],
                depth: 100.0,
            },
            boundary: None,
            length_unit: Some(mm()),
        },
    );
    let e_tilted = add(&mut b, data(vec![tilted], &[0], "Body"), "IfcMember");
    b.source_mut(e_tilted).unwrap().global_id = Some("0000000000000000000011".into());

    // 2) 遮蔽板の端から 0.8 µm だけ手前に露出する別要素の傾斜材。
    let occluder = cuboid([1000.0, 0.0, 390.0], [1020.0, 100.0, 400.0]);
    let e_occluder = add(&mut b, data(vec![occluder], &[0], "Body"), "IfcSlab");
    b.source_mut(e_occluder).unwrap().global_id = Some("0000000000000000000012".into());

    let bar = node(
        GeometryLinks::Leaf,
        GeometryDefinition::Extrusion {
            definition: ProfileExtrusion {
                profile: AreaProfile {
                    name: None,
                    position: None,
                    kind: AreaProfileKind::Rectangle {
                        x_dim: 20.0,
                        y_dim: 20.0,
                    },
                },
                position: Some(axis([1000.0, 50.0, 400.006])),
                direction: [20.0, 0.0, -400.0],
                depth: libm::hypot(20.0, 400.0),
            },
            boundary: None,
            length_unit: Some(mm()),
        },
    );
    let e_bar = add(&mut b, data(vec![bar], &[0], "Body"), "IfcMember");
    b.source_mut(e_bar).unwrap().global_id = Some("0000000000000000000013".into());

    // 3) 0.8 µm の建具記号曲線。
    let door_el = add(
        &mut b,
        data(
            vec![cuboid([2000.0, 0.0, 0.0], [2100.0, 100.0, 1000.0])],
            &[0],
            "Body",
        ),
        "IfcDoor",
    );
    b.source_mut(door_el).unwrap().global_id = Some("0000000000000000000014".into());
    b.components.properties.insert(
        door_el,
        Properties {
            sets: vec![PropertySet {
                name: "panel".into(),
                properties: vec![Property {
                    name: "PanelOperation".into(),
                    unit: None,
                    value: Some(TypedValue {
                        type_name: Some("IfcDoorPanelOperationEnum".into()),
                        value: Literal::Enumeration("SWINGING".into()),
                    }),
                }],
            }],
        },
    );
    let tiny_curve = [line_graph(0.0008)];
    let rules = [drawing::JoinerySymbol {
        element: None,
        set: "panel",
        property: "PanelOperation",
        type_name: "IfcDoorPanelOperationEnum",
        operation: "SWINGING",
        curves: &tiny_curve,
    }];
    let view = View::Plan {
        floor: point(0.0, 0.0, 0.0),
        height: 500.0,
        depth: 1000.0,
    };

    let mut diag = Diagnostics::new();
    let coarse = drawing::cut(
        &b,
        Options {
            tolerance: 0.01,
            symbols: &rules,
            ..options(view)
        },
        &mut Cx::new(&mut Budget::default(), &mut diag, &CancelToken::new()),
    )
    .unwrap();
    assert!(!coarse.complete);
    assert_eq!(coarse.dropped.len() as u64, coarse.statistics.collapsed);
    assert!(coarse.dropped.iter().any(|d| {
        d.kind == DropKind::ProjectedEdge
            && coarse.sources[d.source].global_id.as_deref() == Some("0000000000000000000011")
    }));
    assert!(coarse.dropped.iter().any(|d| {
        d.kind == DropKind::VisibilitySpan
            && coarse.sources[d.source].global_id.as_deref() == Some("0000000000000000000013")
    }));
    assert!(coarse.dropped.iter().any(|d| {
        d.kind == DropKind::ProjectedCurve
            && coarse.sources[d.source].global_id.as_deref() == Some("0000000000000000000014")
    }));
    // 図面モデルの拡張から、欠落した種類・要素 ID・格子座標・丸め前両端をそのまま照合できる。
    assert_eq!(
        coarse.drawing.extensions.len(),
        coarse.lines.len() + coarse.dropped.len()
    );
    for ext in &coarse.drawing.extensions[..coarse.lines.len()] {
        assert_eq!(ext.name, "line");
        assert!(ext.is_current(&coarse.drawing));
    }
    for (ext, drop) in coarse.drawing.extensions[coarse.lines.len()..]
        .iter()
        .zip(&coarse.dropped)
    {
        let source = &coarse.sources[drop.source];
        assert_eq!(ext.namespace, "zumen.building.drawing");
        assert_eq!(ext.name, "dropped");
        assert_eq!(ext.target, Target::Document);
        assert_eq!(ext.basis, Basis::Document);
        let field = |key| ext.fields.iter().find(|f| f.key == key).map(|f| &f.value);
        assert_eq!(
            field("reason"),
            Some(&FieldValue::Text(drop.kind.name().into()))
        );
        assert_eq!(
            field("element"),
            Some(&FieldValue::Text(source.id.to_string()))
        );
        assert_eq!(
            field("global_id"),
            source.global_id.clone().map(FieldValue::Text).as_ref()
        );
        assert_eq!(
            field("point"),
            Some(&FieldValue::Point([drop.point[0], drop.point[1], 0.0]))
        );
        assert_eq!(
            field("start"),
            Some(&FieldValue::Point([drop.ends[0][0], drop.ends[0][1], 0.0]))
        );
        assert_eq!(
            field("end"),
            Some(&FieldValue::Point([drop.ends[1][0], drop.ends[1][1], 0.0]))
        );
    }

    // 細かい格子では 3 種類の実長区間すべてが保たれ、完全な図面になる。
    let fine = with(|cx| {
        drawing::cut(
            &b,
            Options {
                tolerance: 0.001,
                symbols: &rules,
                ..options(view)
            },
            cx,
        )
    })
    .unwrap();
    assert!(fine.complete, "dropped={:?}", fine.dropped);
    assert_eq!(fine.statistics.collapsed, 0);
    assert!(fine.dropped.is_empty());
    assert_eq!(fine.drawing.extensions.len(), fine.lines.len());
}
