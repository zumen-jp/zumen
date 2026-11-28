//! glTF 2.0 バイナリ（GLB）・Wavefront OBJ・バイナリ STL の書き出し契約。
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::string_slice,
    reason = "合成入力と固定した期待値の検証"
)]

mod support;
use support::*;
use zumen_base::{Budget, CancelToken, Cx, Diagnostics, Kind, Limit, Limits, codes};
use zumen_scene3d::{
    Chunk, Color, CoordinateSystem, Data, Element, Error, ExportFormat, ExportOptions, Instance,
    Mesh, Options, build, encode, export_data, export_zms3,
};

const IDENTITY: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];

fn dropped_attributes(diag: &Diagnostics) -> Vec<String> {
    diag.iter()
        .filter(|d| d.code() == codes::SCENE3D_EXPORT_ATTRIBUTE_DROPPED)
        .filter_map(|d| {
            d.params().iter().find_map(|(k, v)| {
                (*k == "attribute").then(|| match v {
                    zumen_base::Value::Key(s) => (*s).to_owned(),
                    zumen_base::Value::Text(s) => s.clone(),
                    other => format!("{other:?}"),
                })
            })
        })
        .collect()
}

fn run_export(
    data: &Data,
    options: ExportOptions,
) -> (Result<zumen_scene3d::ExportOutput, Error>, Diagnostics) {
    let mut budget = Budget::default();
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let out = export_data(data, options, &mut cx);
    (out, diag)
}

fn glb_chunks(bytes: &[u8]) -> (&str, Option<&[u8]>) {
    assert!(bytes.len() >= 20);
    assert_eq!(&bytes[0..4], b"glTF");
    assert_eq!(u32::from_le_bytes(bytes[4..8].try_into().unwrap()), 2);
    let total = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    assert_eq!(total, bytes.len());
    assert_eq!(total % 4, 0);

    let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    assert_eq!(&bytes[16..20], b"JSON");
    assert_eq!(json_len % 4, 0);
    let json_end = 20 + json_len;
    assert!(json_end <= bytes.len());
    let json_str = std::str::from_utf8(&bytes[20..json_end])
        .unwrap()
        .trim_end();

    if json_end == bytes.len() {
        (json_str, None)
    } else {
        assert!(json_end + 8 <= bytes.len());
        let bin_len =
            u32::from_le_bytes(bytes[json_end..json_end + 4].try_into().unwrap()) as usize;
        assert_eq!(&bytes[json_end + 4..json_end + 8], b"BIN\0");
        assert_eq!(bin_len % 4, 0);
        let bin_start = json_end + 8;
        assert_eq!(bin_start + bin_len, bytes.len());
        (json_str, Some(&bytes[bin_start..bin_start + bin_len]))
    }
}

fn single_triangle_data(vertices: [[f32; 3]; 3], origin: [f64; 3], transform: [f32; 12]) -> Data {
    Data {
        chunks: vec![Chunk {
            origin,
            bounds: [0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            instances: 0,
        }],
        meshes: vec![Mesh {
            vertices: vertices.to_vec(),
            triangles: vec![[0, 1, 2]],
            edges: Vec::new(),
        }],
        instances: vec![Instance {
            mesh: 0,
            element: 0,
            color: 0,
            transform,
        }],
        elements: vec![Element {
            id: "elem_1".into(),
            class: "TestClass".into(),
            name: "テスト要素".into(),
            storey: None,
        }],
        colors: vec![Color {
            rgba: [0.5, 0.25, 0.75, 1.0],
            unresolved: false,
        }],
    }
}

#[test]
fn building_export_glb_obj_stl_with_origin_shift_and_zms3_parity() {
    let b = building();
    let scene = with(|cx| {
        build(
            &b,
            Options {
                tolerance: Some(0.1),
                ..Options::default()
            },
            cx,
        )
    })
    .unwrap();
    let zms3 = with(|cx| encode(&scene.data, cx)).unwrap();

    // GLB: mm -> m 変換・大座標原点移動・Y-up 変換・色/透明度・階メタデータ・忠実度欠落なし
    let glb_opts = ExportOptions {
        format: ExportFormat::Glb,
        unit_scale: 0.001,
        origin_shift: true,
    };
    let (glb_res, glb_diag) = run_export(&scene.data, glb_opts);
    let glb = glb_res.unwrap();
    assert!(glb_diag.is_empty(), "unexpected diagnostics: {glb_diag:?}");
    assert_eq!(glb.coordinate_system, CoordinateSystem::YUp);
    assert!(glb.origin_shifted);
    assert!(glb.origin[0] > 1e8);
    assert_eq!(glb.counts.elements, 2);
    assert_eq!(glb.counts.meshes, 2);
    assert_eq!(glb.counts.materials, 1); // 1 枚は透過色あり、もう 1 枚は unresolved かつ不透明で既定材質
    assert_eq!(glb.counts.triangles, 36);
    let (json_str, bin) = glb_chunks(&glb.bytes);
    assert!(bin.is_some());
    assert!(json_str.contains(r#""version":"2.0""#));
    assert!(json_str.contains(r#""originShifted":true"#));
    assert!(json_str.contains(r#""name":"i2 (IfcWall)""#));
    assert!(json_str.contains(r#""name":"i3 (IfcWall)""#));
    assert!(json_str.contains(r#""storeyId":"i1""#));
    assert!(json_str.contains(r#""alphaMode":"BLEND""#));
    assert!(json_str.contains(r#""baseColorFactor":[0.25,0.5,1,0.75]"#));

    // ZMS3 経由でも完全一致
    let zms3_glb = with(|cx| export_zms3(&zms3, glb_opts, cx)).unwrap();
    assert_eq!(zms3_glb.bytes, glb.bytes);
    assert_eq!(zms3_glb.counts, glb.counts);

    // OBJ: Z-up・原点コメント・o/g グループ・色/透明度/メタデータ欠落診断
    let obj_opts = ExportOptions {
        format: ExportFormat::Obj,
        unit_scale: 0.001,
        origin_shift: true,
    };
    let (obj_res, obj_diag) = run_export(&scene.data, obj_opts);
    let obj = obj_res.unwrap();
    assert_eq!(obj.coordinate_system, CoordinateSystem::ZUp);
    assert!(obj.origin_shifted);
    assert_eq!(obj.counts.elements, 2);
    assert_eq!(obj.counts.triangles, 36);
    assert_eq!(obj.counts.materials, 0);
    let obj_text = std::str::from_utf8(&obj.bytes).unwrap();
    assert!(!obj_text.contains('\r'));
    assert!(obj_text.contains("# origin: "));
    assert!(obj_text.contains("o i2\n"));
    assert!(obj_text.contains("g IfcWall\n"));
    assert!(obj_text.contains("o i3\n"));
    assert_eq!(obj_text.lines().filter(|l| l.starts_with("f ")).count(), 36);
    let dropped_attrs = dropped_attributes(&obj_diag);
    assert_eq!(dropped_attrs, vec!["color", "transparency", "metadata"]);

    let zms3_obj = with(|cx| export_zms3(&zms3, obj_opts, cx)).unwrap();
    assert_eq!(zms3_obj.bytes, obj.bytes);

    // STL: バイナリヘッダー・36 三角形・法線/頂点・属性 0・欠落診断
    let stl_opts = ExportOptions {
        format: ExportFormat::Stl,
        unit_scale: 0.001,
        origin_shift: true,
    };
    let (stl_res, stl_diag) = run_export(&scene.data, stl_opts);
    let stl = stl_res.unwrap();
    assert_eq!(stl.coordinate_system, CoordinateSystem::ZUp);
    assert!(stl.origin_shifted);
    assert_eq!(stl.counts.triangles, 36);
    assert_eq!(stl.counts.vertices, 108);
    assert_eq!(stl.bytes.len(), 84 + 36 * 50);
    assert!(!stl.bytes[..80].starts_with(b"solid"));
    assert_eq!(
        u32::from_le_bytes(stl.bytes[80..84].try_into().unwrap()),
        36
    );
    let stl_dropped = dropped_attributes(&stl_diag);
    assert_eq!(
        stl_dropped,
        vec!["element_id", "color", "transparency", "metadata", "origin"]
    );

    let zms3_stl = with(|cx| export_zms3(&zms3, stl_opts, cx)).unwrap();
    assert_eq!(zms3_stl.bytes, stl.bytes);

    // 決定性: 2 回目もバイト列が完全一致
    let (glb2, _) = run_export(&scene.data, glb_opts);
    assert_eq!(glb2.unwrap().bytes, glb.bytes);
}

#[test]
fn origin_shift_threshold_and_disable_flag() {
    let small = single_triangle_data(
        [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        [100.0, 200.0, 10.0],
        IDENTITY,
    );
    let (out_small, _) = run_export(
        &small,
        ExportOptions {
            format: ExportFormat::Glb,
            unit_scale: 1.0,
            origin_shift: true,
        },
    );
    let out_small = out_small.unwrap();
    assert!(!out_small.origin_shifted);
    assert_eq!(out_small.origin, [0.0; 3]);

    let large = single_triangle_data(
        [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]],
        [5000.0, 6000.0, 10.0],
        IDENTITY,
    );
    let (shifted, _) = run_export(
        &large,
        ExportOptions {
            format: ExportFormat::Stl,
            unit_scale: 1.0,
            origin_shift: true,
        },
    );
    let shifted = shifted.unwrap();
    assert!(shifted.origin_shifted);
    assert!((shifted.origin[0] - 5001.0).abs() < 1e-6);
    assert!((shifted.origin[1] - 6001.0).abs() < 1e-6);
    assert!((shifted.origin[2] - 10.0).abs() < 1e-6);

    let (unshifted, _) = run_export(
        &large,
        ExportOptions {
            format: ExportFormat::Stl,
            unit_scale: 1.0,
            origin_shift: false,
        },
    );
    let unshifted = unshifted.unwrap();
    assert!(!unshifted.origin_shifted);
    assert_eq!(unshifted.origin, [0.0; 3]);
    let ext = unshifted.exported_extent.unwrap();
    assert!((ext[0][0] - 5000.0).abs() < 1e-3);
    assert!((ext[1][0] - 5002.0).abs() < 1e-3);
}

#[test]
fn reflection_transform_flips_winding_and_keeps_right_handed_normal() {
    // X 軸鏡映（det = -1）では巻き順を反転し、外向き法線が (v1-v0)x(v2-v0) と一致する。
    let mirror_x: [f32; 12] = [-1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let data = single_triangle_data(
        [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        [0.0; 3],
        mirror_x,
    );
    let (stl, _) = run_export(
        &data,
        ExportOptions {
            format: ExportFormat::Stl,
            unit_scale: 1.0,
            origin_shift: true,
        },
    );
    let stl = stl.unwrap();
    let rec = &stl.bytes[84..134];
    let f = |i: usize| f32::from_le_bytes(rec[i * 4..i * 4 + 4].try_into().unwrap());
    let n = [f(0), f(1), f(2)];
    let v0 = [f(3), f(4), f(5)];
    let v1 = [f(6), f(7), f(8)];
    let v2 = [f(9), f(10), f(11)];
    // (0,0,0) -> (0,1,0) -> (-1,0,0) となるので外積は (0, 0, +1)
    assert!((n[0]).abs() < 1e-6);
    assert!((n[1]).abs() < 1e-6);
    assert!((n[2] - 1.0).abs() < 1e-6, "normal = {n:?}");
    let e1 = [v1[0] - v0[0], v1[1] - v0[1], v1[2] - v0[2]];
    let e2 = [v2[0] - v0[0], v2[1] - v0[1], v2[2] - v0[2]];
    let cross = [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ];
    let dot = cross[0] * n[0] + cross[1] * n[1] + cross[2] * n[2];
    assert!(dot > 0.99, "winding/normal mismatch: dot={dot}");
}

#[test]
fn degenerate_triangles_are_dropped_with_diagnostic() {
    let data = Data {
        chunks: vec![Chunk {
            origin: [0.0; 3],
            bounds: [0.0, 0.0, 0.0, 2.0, 2.0, 2.0],
            instances: 0,
        }],
        meshes: vec![Mesh {
            vertices: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [2.0, 0.0, 0.0],
            ],
            triangles: vec![
                [0, 1, 2], // 正常
                [0, 1, 1], // 頂点重複
                [0, 1, 3], // 同一直線
            ],
            edges: Vec::new(),
        }],
        instances: vec![Instance {
            mesh: 0,
            element: 0,
            color: 0,
            transform: IDENTITY,
        }],
        elements: vec![Element {
            id: "e0".into(),
            class: "Mesh".into(),
            name: String::new(),
            storey: None,
        }],
        colors: vec![Color {
            rgba: [1.0, 1.0, 1.0, 1.0],
            unresolved: true,
        }],
    };
    let (out, diag) = run_export(
        &data,
        ExportOptions {
            format: ExportFormat::Glb,
            unit_scale: 1.0,
            origin_shift: true,
        },
    );
    let out = out.unwrap();
    assert_eq!(out.counts.triangles, 1);
    let dropped_count: u64 = diag
        .iter()
        .filter(|d| d.code() == codes::SCENE3D_SHAPE_DROPPED)
        .map(zumen_base::Diagnostic::count)
        .sum();
    assert_eq!(dropped_count, 2);
}

#[test]
fn empty_scene_produces_minimal_valid_outputs() {
    let empty = Data::default();
    for format in [ExportFormat::Glb, ExportFormat::Obj, ExportFormat::Stl] {
        let (out, diag) = run_export(
            &empty,
            ExportOptions {
                format,
                unit_scale: 1.0,
                origin_shift: true,
            },
        );
        let out = out.unwrap();
        assert!(diag.is_empty());
        assert_eq!(out.counts.triangles, 0);
        assert_eq!(out.counts.vertices, 0);
        assert_eq!(out.counts.elements, 0);
        assert_eq!(out.extent, None);
        assert_eq!(out.exported_extent, None);
        match format {
            ExportFormat::Glb => {
                let (json_str, bin) = glb_chunks(&out.bytes);
                assert!(bin.is_none());
                assert!(json_str.contains(r#""version":"2.0""#));
                assert!(!json_str.contains(r#""nodes""#));
            }
            ExportFormat::Obj => {
                let s = std::str::from_utf8(&out.bytes).unwrap();
                assert!(s.contains("# origin: 0 0 0"));
                assert!(!s.contains("\nf "));
            }
            ExportFormat::Stl => {
                assert_eq!(out.bytes.len(), 84);
                assert_eq!(u32::from_le_bytes(out.bytes[80..84].try_into().unwrap()), 0);
            }
        }
    }
}

#[test]
fn glb_switches_indices_to_u32_above_65535_vertices() {
    // 21,846 枚の独立三角形（各 3 頂点 = 65,538 頂点 > 65,535）で UNSIGNED_INT(5125) を確認。
    let tri_count = 21_846usize;
    let mut vertices = Vec::with_capacity(tri_count * 3);
    let mut triangles = Vec::with_capacity(tri_count);
    for i in 0..tri_count {
        let x = i as f32;
        let base = (i * 3) as u32;
        vertices.push([x, 0.0, 0.0]);
        vertices.push([x + 0.5, 0.0, 0.0]);
        vertices.push([x, 0.5, 0.0]);
        triangles.push([base, base + 1, base + 2]);
    }
    let data = Data {
        chunks: vec![Chunk {
            origin: [0.0; 3],
            bounds: [0.0, 0.0, 0.0, tri_count as f32, 1.0, 1.0],
            instances: 0,
        }],
        meshes: vec![Mesh {
            vertices,
            triangles,
            edges: Vec::new(),
        }],
        instances: vec![Instance {
            mesh: 0,
            element: 0,
            color: 0,
            transform: IDENTITY,
        }],
        elements: vec![Element {
            id: "big".into(),
            class: "Grid".into(),
            name: String::new(),
            storey: None,
        }],
        colors: vec![Color {
            rgba: [1.0; 4],
            unresolved: true,
        }],
    };
    let mut budget = Budget::new(
        Limits::default()
            .with(Kind::Work, Limit::Unlimited)
            .with(Kind::DecodedBytes, Limit::Unlimited)
            .with(Kind::Segments, Limit::Unlimited),
    );
    let mut diag = Diagnostics::new();
    let cancel = CancelToken::new();
    let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
    let glb = export_data(
        &data,
        ExportOptions {
            format: ExportFormat::Glb,
            unit_scale: 1.0,
            origin_shift: true,
        },
        &mut cx,
    )
    .unwrap();
    assert_eq!(glb.counts.vertices, 65_538);
    assert_eq!(glb.counts.triangles, 21_846);
    let (json_str, _) = glb_chunks(&glb.bytes);
    assert!(
        json_str.contains(r#""componentType":5125"#),
        "expected UNSIGNED_INT (5125) in {json_str}"
    );
}

#[test]
fn export_stops_cleanly_on_budgets_and_cancellation() {
    let b = building();
    let scene = with(|cx| {
        build(
            &b,
            Options {
                tolerance: Some(0.1),
                ..Options::default()
            },
            cx,
        )
    })
    .unwrap();

    for format in [ExportFormat::Glb, ExportFormat::Obj, ExportFormat::Stl] {
        let opts = ExportOptions {
            format,
            unit_scale: 0.001,
            origin_shift: true,
        };
        for (kind, limit) in [
            (Kind::DecodedBytes, 64),
            (Kind::Segments, 5),
            (Kind::Work, 10),
        ] {
            let mut budget = Budget::new(Limits::default().with(kind, Limit::Finite(limit)));
            let mut diag = Diagnostics::new();
            let cancel = CancelToken::new();
            let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
            let err = export_data(&scene.data, opts, &mut cx).unwrap_err();
            assert!(
                matches!(err, Error::Stopped(_)),
                "format={format:?} kind={kind:?} err={err:?}"
            );
        }

        let mut budget = Budget::default();
        let mut diag = Diagnostics::new();
        let cancel = CancelToken::new();
        cancel.cancel();
        let mut cx = Cx::new(&mut budget, &mut diag, &cancel);
        let err = export_data(&scene.data, opts, &mut cx).unwrap_err();
        assert!(matches!(err, Error::Stopped(_)));
    }
}
