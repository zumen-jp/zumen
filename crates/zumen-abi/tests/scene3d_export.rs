//! `scene3d_export`（GLB・OBJ・STL 書き出し）の ABI 契約・全 4 種ソース・原子性の試験。
#![cfg(any(feature = "bim", feature = "civil", feature = "pointcloud"))]
#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::string_slice,
    reason = "合成入力と公開サンプルの固定した期待値の検証（分割モジュールの feature ごとに使う補助関数が異なる）"
)]

use zumen_abi1::{Session, Status};
use zumen_base::CancelToken;
use zumen_json::Value;

#[cfg(feature = "bim")]
const IFC_SYNTHETIC: &str = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('Synthetic'),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n#1=IFCPROJECT('0000000000000000000001',$,'Synthetic',$,$,$,$,(#10),#11);\n#10=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,0.001,#20,$);\n#11=IFCUNITASSIGNMENT((#12));\n#12=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n#20=IFCAXIS2PLACEMENT3D(#21,$,$);\n#21=IFCCARTESIANPOINT((0.,0.,0.));\n#30=IFCBUILDINGSTOREY('0000000000000000000030',$,'1F',$,$,$,$,$,.ELEMENT.,0.);\n#40=IFCLOCALPLACEMENT($,#41);\n#41=IFCAXIS2PLACEMENT3D(#42,$,$);\n#42=IFCCARTESIANPOINT((1000000000000.,2000.,0.));\n#44=IFCLOCALPLACEMENT($,#45);\n#45=IFCAXIS2PLACEMENT3D(#46,$,$);\n#46=IFCCARTESIANPOINT((1000000005000.,2000.,0.));\n#47=IFCLOCALPLACEMENT($,#48);\n#48=IFCAXIS2PLACEMENT3D(#49,$,$);\n#49=IFCCARTESIANPOINT((1000000000000.,4000.,0.));\n#50=IFCWALL('0000000000000000000050',$,'Wall A',$,$,#40,#100,$,.NOTDEFINED.);\n#60=IFCWALL('0000000000000000000060',$,'Wall B',$,$,#44,#100,$,.NOTDEFINED.);\n#70=IFCCOLUMN('0000000000000000000070',$,'Column',$,$,#47,#170,$,.NOTDEFINED.);\n#80=IFCOPENINGELEMENT('0000000000000000000080',$,'Opening',$,$,#40,#180,$,.OPENING.);\n#100=IFCPRODUCTDEFINITIONSHAPE($,$,(#101));\n#101=IFCSHAPEREPRESENTATION(#10,'Body','MappedRepresentation',(#110,#111));\n#110=IFCMAPPEDITEM(#120,#130);\n#111=IFCMAPPEDITEM(#120,#131);\n#120=IFCREPRESENTATIONMAP(#20,#121);\n#121=IFCSHAPEREPRESENTATION(#10,'Body','SweptSolid',(#140));\n#130=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#21,1.,$);\n#131=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#132,1.,$);\n#132=IFCCARTESIANPOINT((2000.,0.,0.));\n#140=IFCEXTRUDEDAREASOLID(#141,#20,#142,1000.);\n#141=IFCRECTANGLEPROFILEDEF(.AREA.,$,$,1000.,200.);\n#142=IFCDIRECTION((0.,0.,1.));\n#170=IFCPRODUCTDEFINITIONSHAPE($,$,(#171));\n#171=IFCSHAPEREPRESENTATION(#10,'Body','SweptSolid',(#172));\n#172=IFCEXTRUDEDAREASOLID(#173,#20,#142,1000.);\n#173=IFCCIRCLEPROFILEDEF(.AREA.,$,$,500.);\n#180=IFCPRODUCTDEFINITIONSHAPE($,$,(#181));\n#181=IFCSHAPEREPRESENTATION(#10,'Body','SweptSolid',(#182));\n#182=IFCEXTRUDEDAREASOLID(#183,#20,#142,1000.);\n#183=IFCRECTANGLEPROFILEDEF(.AREA.,$,$,500.,400.);\n#200=IFCCOLOURRGB($,0.25,0.5,1.);\n#201=IFCSURFACESTYLESHADING(#200,0.25);\n#202=IFCSURFACESTYLE($,.BOTH.,(#201));\n#203=IFCSTYLEDITEM(#140,(#202),$);\n#215=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000215',$,$,$,(#50,#60,#70,#80),#30);\n#216=IFCRELVOIDSELEMENT('0000000000000000000216',$,$,$,#50,#80);\n#300=IFCPROJECTEDCRS('EPSG:6677',$,$,$,$,$,#301);\n#301=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\n#302=IFCMAPCONVERSION(#10,#300,500000.,-100000.,5.,1.,0.,0.001);\nENDSEC;\nEND-ISO-10303-21;\n";

#[cfg(feature = "civil")]
const CITYGML_SYNTHETIC: &str = r#"<core:CityModel xmlns:core="http://www.opengis.net/citygml/2.0" xmlns:gml="http://www.opengis.net/gml" xmlns:bldg="http://www.opengis.net/citygml/building/2.0"><gml:boundedBy><gml:Envelope srsName="EPSG:6677" srsDimension="3"><gml:lowerCorner>200 100 12</gml:lowerCorner><gml:upperCorner>210 110 22</gml:upperCorner></gml:Envelope></gml:boundedBy><core:cityObjectMember><bldg:Building gml:id="bldg_1"><gml:name>テスト建物</gml:name><bldg:lod2MultiSurface><gml:MultiSurface><gml:surfaceMember><gml:Polygon><gml:exterior><gml:LinearRing><gml:posList>200 100 12 200 110 12 210 110 12 210 100 12 200 100 12</gml:posList></gml:LinearRing></gml:exterior></gml:Polygon></gml:surfaceMember><gml:surfaceMember><gml:Polygon><gml:exterior><gml:LinearRing><gml:posList>200 100 22 210 100 22 210 110 22 200 110 22 200 100 22</gml:posList></gml:LinearRing></gml:exterior></gml:Polygon></gml:surfaceMember></gml:MultiSurface></bldg:lod2MultiSurface></bldg:Building></core:cityObjectMember></core:CityModel>"#;

#[cfg(any(feature = "civil", feature = "pointcloud"))]
const LANDXML_TIN: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<LandXML xmlns="http://www.landxml.org/schema/LandXML-1.2" version="1.2">
<CoordinateSystem horizontalDatum="JGD2011" verticalDatum="T.P" horizontalCoordinateSystemName="9(X,Y)"/>
<Surfaces>
  <Surface name="現況地盤" desc="ExistingGround">
    <Definition surfType="TIN">
      <Pnts>
        <P id="1">50000 10000 10.0</P>
        <P id="2">50000 10010 11.0</P>
        <P id="3">50010 10010 12.5</P>
        <P id="4">50010 10000 11.5</P>
      </Pnts>
      <Faces>
        <F>1 2 3</F>
        <F>1 3 4</F>
      </Faces>
    </Definition>
  </Surface>
  <Surface name="計画地盤" desc="Design">
    <Definition surfType="TIN">
      <Pnts>
        <P id="10">50000 10000 15.0</P>
        <P id="11">50000 10010 15.0</P>
        <P id="12">50010 10010 15.0</P>
      </Pnts>
      <Faces>
        <F>10 11 12</F>
      </Faces>
    </Definition>
  </Surface>
</Surfaces>
</LandXML>
"#;

#[cfg(any(feature = "civil", feature = "pointcloud"))]
const DEM_TIFF_HEX: &str = "49492a00080000000d0000010400010000000200000001010400010000000200000002010300010000002000000003010300010000000100000006010300010000000100000011010400010000001a0100001501030001000000010000001601040001000000020000001701040001000000100000005301030001000000030000000e830c0003000000aa00000082840c0006000000c2000000af87030014000000f200000000000000000000000000f03f000000000000f03f0000000000000000000000000000000000000000000000000000000000000000000000000000694000000000000059400000000000000000010001000000040000040000010001000104000001000100000c00000100151a001000000100271a00002841000030410000384100004041";

#[cfg(any(feature = "bim", feature = "civil", feature = "pointcloud"))]
fn call(session: &mut Session, request: &str, expected: Status) -> Value {
    let reply = session.call(request.as_bytes(), &CancelToken::new());
    assert_eq!(
        reply.status,
        expected,
        "{}",
        String::from_utf8_lossy(&reply.response)
    );
    zumen_json::parse(&reply.response).unwrap()
}

#[cfg(any(feature = "bim", feature = "civil", feature = "pointcloud"))]
fn hex_decode(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

#[cfg(any(feature = "bim", feature = "civil", feature = "pointcloud"))]
fn parse_glb_json(bytes: &[u8]) -> Value {
    assert!(bytes.len() >= 20);
    assert_eq!(&bytes[0..4], b"glTF");
    let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    assert_eq!(&bytes[16..20], b"JSON");
    zumen_json::parse(&bytes[20..20 + json_len]).unwrap()
}

#[cfg(feature = "bim")]
#[test]
fn ifc_building_exports_glb_obj_stl_and_keeps_atomicity() {
    let mut session = Session::new(b"").unwrap();
    session
        .push(b"scene.ifc", IFC_SYNTHETIC.as_bytes())
        .unwrap();
    call(
        &mut session,
        r#"{"v":1,"op":"open","input":"scene.ifc"}"#,
        Status::Ok,
    );

    let glb_res = call(
        &mut session,
        r#"{"v":1,"op":"scene3d_export","doc":"scene.ifc","format":"glb","tolerance":1.0}"#,
        Status::Ok,
    );
    assert_eq!(
        glb_res.pointer("/result/format"),
        Some(&Value::String("glb".into()))
    );
    assert_eq!(
        glb_res.pointer("/result/coordinate_system"),
        Some(&Value::String("y_up".into()))
    );
    assert_eq!(
        glb_res.pointer("/result/origin_shifted"),
        Some(&Value::Bool(true))
    );
    assert_eq!(
        glb_res.pointer("/result/map/crs_name"),
        Some(&Value::String("EPSG:6677".into()))
    );
    assert_eq!(
        glb_res.pointer("/blobs/0/kind"),
        Some(&Value::String("file".into()))
    );
    let glb_bytes = session.take(0).unwrap();
    let glb_json = parse_glb_json(&glb_bytes);
    assert_eq!(
        glb_json.pointer("/asset/version"),
        Some(&Value::String("2.0".into()))
    );
    assert_eq!(
        glb_json.pointer("/asset/extras/zumen/originShifted"),
        Some(&Value::Bool(true))
    );
    assert_eq!(
        glb_json.pointer("/materials/0/alphaMode"),
        Some(&Value::String("BLEND".into()))
    );
    assert_eq!(
        glb_res
            .pointer("/result/counts/materials")
            .map(|v| match v {
                Value::Number(n) => n.as_str(),
                _ => "",
            }),
        Some("1")
    );

    // OBJ
    let obj_res = call(
        &mut session,
        r#"{"v":1,"op":"scene3d_export","doc":"scene.ifc","format":"obj","tolerance":1.0}"#,
        Status::Ok,
    );
    assert_eq!(
        obj_res.pointer("/result/coordinate_system"),
        Some(&Value::String("z_up".into()))
    );
    let obj_bytes = session.take(0).unwrap();
    let obj_text = std::str::from_utf8(&obj_bytes).unwrap();
    assert!(obj_text.contains("# origin: "));
    assert!(obj_text.contains("o 0000000000000000000050\n"));

    // STL
    let stl_res = call(
        &mut session,
        r#"{"v":1,"op":"scene3d_export","doc":"scene.ifc","format":"stl","tolerance":1.0}"#,
        Status::Ok,
    );
    let stl_bytes = session.take(0).unwrap();
    let tri_count = u32::from_le_bytes(stl_bytes[80..84].try_into().unwrap()) as usize;
    assert_eq!(stl_bytes.len(), 84 + tri_count * 50);
    assert_eq!(
        stl_res.pointer("/result/counts/triangles"),
        glb_res.pointer("/result/counts/triangles")
    );

    // 不正パラメーター・予算停止・中断は blob を残さず、後の呼び出しも同一結果を返す
    for req in [
        r#"{"v":1,"op":"scene3d_export","doc":"scene.ifc","format":"glb","zone":9}"#,
        r#"{"v":1,"op":"scene3d_export","doc":"scene.ifc","format":"glb","lod":2}"#,
        r#"{"v":1,"op":"scene3d_export","doc":"scene.ifc","format":"glb","limit":10}"#,
        r#"{"v":1,"op":"scene3d_export","doc":"scene.ifc","format":"glb","tolerance":0}"#,
        r#"{"v":1,"op":"scene3d_export","doc":"scene.ifc","format":"glb","budget":{"work":1}}"#,
        r#"{"v":1,"op":"scene3d_export","doc":"scene.ifc","format":"glb","budget":{"decoded_bytes":1}}"#,
        r#"{"v":1,"op":"scene3d_export","doc":"scene.ifc","format":"glb","budget":{"segments":1}}"#,
    ] {
        let err = call(&mut session, req, Status::Failed);
        assert_eq!(err.pointer("/blobs"), Some(&Value::Array(Vec::new())));
    }

    let cancel = CancelToken::new();
    cancel.cancel();
    let cancelled = session.call(
        br#"{"v":1,"op":"scene3d_export","doc":"scene.ifc","format":"glb","tolerance":1.0}"#,
        &cancel,
    );
    assert_eq!(cancelled.status, Status::Failed);
    let cancelled_json = zumen_json::parse(&cancelled.response).unwrap();
    assert_eq!(
        cancelled_json.pointer("/blobs"),
        Some(&Value::Array(Vec::new()))
    );

    // 失敗後も同じ文書で同一バイト列が得られる
    let retry = call(
        &mut session,
        r#"{"v":1,"op":"scene3d_export","doc":"scene.ifc","format":"glb","tolerance":1.0}"#,
        Status::Ok,
    );
    assert_eq!(retry, glb_res);
    assert_eq!(session.take(0).unwrap(), glb_bytes);
}

#[cfg(feature = "bim")]
#[test]
fn public_ifc_and_stbridge_samples_export_cleanly() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (name, rel) in [
        ("sample_model.ifc", "samples/ifc/text2bim/sample_model.ifc"),
        (
            "nakano_Outside.ifc",
            "samples/ifc/nakano/nakano_Outside.ifc",
        ),
        ("TallBuilding.ifc", "samples/ifc/bim-whale/TallBuilding.ifc"),
        (
            "hoaryfox.stb",
            "samples/stbridge/hoaryfox-sample-building.stb",
        ),
    ] {
        let bytes = std::fs::read(root.join(rel)).unwrap();
        let mut session = Session::new(b"").unwrap();
        session.push(name.as_bytes(), &bytes).unwrap();
        let open_req = format!(
            r#"{{"v":1,"op":"open","input":"{name}","budget":{{"work":"unlimited","decoded_bytes":"unlimited","elements":"unlimited","records":"unlimited"}}}}"#
        );
        call(&mut session, &open_req, Status::Ok);
        let mut tris = Vec::new();
        for fmt in ["glb", "obj", "stl"] {
            let req = format!(
                r#"{{"v":1,"op":"scene3d_export","doc":"{name}","format":"{fmt}","budget":{{"work":"unlimited","decoded_bytes":"unlimited","elements":"unlimited","segments":"unlimited"}}}}"#
            );
            let res = call(&mut session, &req, Status::Ok);
            let blob = session.take(0).unwrap();
            assert!(!blob.is_empty(), "{name}/{fmt}");
            let Some(Value::Number(t)) = res.pointer("/result/counts/triangles") else {
                panic!("{name}/{fmt}: missing triangles");
            };
            let t: u64 = t.as_str().parse().unwrap();
            assert!(t > 0, "{name}/{fmt} produced 0 triangles");
            tris.push(t);
        }
        assert_eq!(tris[0], tris[1], "{name} glb vs obj");
        assert_eq!(tris[1], tris[2], "{name} obj vs stl");
    }
}

#[cfg(feature = "civil")]
#[test]
fn citygml_exports_glb_obj_stl() {
    let mut session = Session::new(b"").unwrap();
    session
        .push(b"geo.gml", CITYGML_SYNTHETIC.as_bytes())
        .unwrap();
    call(
        &mut session,
        r#"{"v":1,"op":"open","input":"geo.gml"}"#,
        Status::Ok,
    );
    for fmt in ["glb", "obj", "stl"] {
        let req = format!(
            r#"{{"v":1,"op":"scene3d_export","doc":"geo.gml","format":"{fmt}","zone":9,"lod":2,"ids":["bldg_1"],"classes":["bldg:Building"]}}"#
        );
        let res = call(&mut session, &req, Status::Ok);
        assert_eq!(
            res.pointer("/result/map/crs_name"),
            Some(&Value::String("EPSG:6677".into()))
        );
        assert_eq!(
            res.pointer("/result/counts/triangles").map(|v| match v {
                Value::Number(n) => n.as_str(),
                _ => "",
            }),
            Some("4")
        );
        let blob = session.take(0).unwrap();
        assert!(!blob.is_empty());
    }
}

#[cfg(any(feature = "civil", feature = "pointcloud"))]
#[test]
fn landxml_tin_exports_glb_obj_stl_with_origin_shift_and_filters() {
    let mut session = Session::new(b"").unwrap();
    session.push(b"tin.xml", LANDXML_TIN.as_bytes()).unwrap();
    call(
        &mut session,
        r#"{"v":1,"op":"open","input":"tin.xml"}"#,
        Status::Ok,
    );
    let glb_res = call(
        &mut session,
        r#"{"v":1,"op":"scene3d_export","doc":"tin.xml","format":"glb"}"#,
        Status::Ok,
    );
    assert_eq!(
        glb_res.pointer("/result/origin_shifted"),
        Some(&Value::Bool(true))
    );
    assert_eq!(
        glb_res.pointer("/result/map/crs_name"),
        Some(&Value::String("EPSG:6677".into()))
    );
    assert_eq!(
        glb_res.pointer("/result/counts/elements").map(|v| match v {
            Value::Number(n) => n.as_str(),
            _ => "",
        }),
        Some("2")
    );
    assert_eq!(
        glb_res
            .pointer("/result/counts/triangles")
            .map(|v| match v {
                Value::Number(n) => n.as_str(),
                _ => "",
            }),
        Some("3")
    );
    let _ = session.take(0).unwrap();

    // 役割フィルター（existing のみ）
    let filtered = call(
        &mut session,
        r#"{"v":1,"op":"scene3d_export","doc":"tin.xml","format":"stl","classes":["existing"]}"#,
        Status::Ok,
    );
    assert_eq!(
        filtered
            .pointer("/result/counts/triangles")
            .map(|v| match v {
                Value::Number(n) => n.as_str(),
                _ => "",
            }),
        Some("2")
    );
    let stl = session.take(0).unwrap();
    assert_eq!(stl.len(), 84 + 2 * 50);
}

#[cfg(any(feature = "civil", feature = "pointcloud"))]
#[test]
fn projected_dem_tiff_exports_glb_obj_stl_and_handles_limit() {
    let mut session = Session::new(b"").unwrap();
    session.push(b"dem.tif", &hex_decode(DEM_TIFF_HEX)).unwrap();
    call(
        &mut session,
        r#"{"v":1,"op":"open","input":"dem.tif"}"#,
        Status::Ok,
    );
    for fmt in ["glb", "obj", "stl"] {
        let req = format!(r#"{{"v":1,"op":"scene3d_export","doc":"dem.tif","format":"{fmt}"}}"#);
        let res = call(&mut session, &req, Status::Ok);
        assert_eq!(
            res.pointer("/result/map/crs_name"),
            Some(&Value::String("EPSG:6677".into()))
        );
        assert_eq!(res.pointer("/result/truncated"), Some(&Value::Bool(false)));
        assert_eq!(
            res.pointer("/result/counts/triangles").map(|v| match v {
                Value::Number(n) => n.as_str(),
                _ => "",
            }),
            Some("2")
        );
        assert!(!session.take(0).unwrap().is_empty());
    }

    let truncated = call(
        &mut session,
        r#"{"v":1,"op":"scene3d_export","doc":"dem.tif","format":"glb","limit":3}"#,
        Status::Ok,
    );
    assert_eq!(
        truncated.pointer("/result/truncated"),
        Some(&Value::Bool(true))
    );
    assert_eq!(
        truncated
            .pointer("/result/counts/triangles")
            .map(|v| match v {
                Value::Number(n) => n.as_str(),
                _ => "",
            }),
        Some("0")
    );
    let _ = session.take(0).unwrap();
}

#[cfg(all(feature = "drawing", feature = "bim"))]
#[test]
fn unsupported_document_returns_unsupported_without_blobs() {
    let mut session = Session::new(b"").unwrap();
    session
        .push(b"a.dxf", b"0\nSECTION\n2\nENTITIES\n0\nENDSEC\n0\nEOF\n")
        .unwrap();
    call(
        &mut session,
        r#"{"v":1,"op":"open","input":"a.dxf"}"#,
        Status::Ok,
    );
    let err = call(
        &mut session,
        r#"{"v":1,"op":"scene3d_export","doc":"a.dxf","format":"glb"}"#,
        Status::Failed,
    );
    assert_eq!(
        err.pointer("/diagnostics/0/code"),
        Some(&Value::String("call.document.unsupported".into()))
    );
    assert_eq!(err.pointer("/blobs"), Some(&Value::Array(Vec::new())));
}
