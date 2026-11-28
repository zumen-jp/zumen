//! `tiles3d_export`（OGC 3D Tiles 1.1 タイルセット書き出し）の ABI 契約・全 5 種ソース・座標系検査・原子性の試験。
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

/// 平面直角座標系 9 系（EPSG:6677）と JGD2011 標高（EPSG:6695）の地図変換を持つ合成 IFC4。
#[cfg(feature = "bim")]
const IFC_GEOREF_PLANE: &str = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('Synthetic'),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n#1=IFCPROJECT('0000000000000000000001',$,'Synthetic',$,$,$,$,(#10),#11);\n#10=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,0.001,#20,$);\n#11=IFCUNITASSIGNMENT((#12));\n#12=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n#20=IFCAXIS2PLACEMENT3D(#21,$,$);\n#21=IFCCARTESIANPOINT((0.,0.,0.));\n#30=IFCBUILDINGSTOREY('0000000000000000000030',$,'1F',$,$,$,$,$,.ELEMENT.,0.);\n#40=IFCLOCALPLACEMENT($,#41);\n#41=IFCAXIS2PLACEMENT3D(#42,$,$);\n#42=IFCCARTESIANPOINT((0.,0.,0.));\n#44=IFCLOCALPLACEMENT($,#45);\n#45=IFCAXIS2PLACEMENT3D(#46,$,$);\n#46=IFCCARTESIANPOINT((50000.,0.,0.));\n#47=IFCLOCALPLACEMENT($,#48);\n#48=IFCAXIS2PLACEMENT3D(#49,$,$);\n#49=IFCCARTESIANPOINT((0.,40000.,0.));\n#50=IFCWALL('0000000000000000000050',$,'Wall A',$,$,#40,#100,$,.NOTDEFINED.);\n#60=IFCWALL('0000000000000000000060',$,'Wall B',$,$,#44,#100,$,.NOTDEFINED.);\n#70=IFCCOLUMN('0000000000000000000070',$,'Column',$,$,#47,#170,$,.NOTDEFINED.);\n#80=IFCOPENINGELEMENT('0000000000000000000080',$,'Opening',$,$,#40,#180,$,.OPENING.);\n#100=IFCPRODUCTDEFINITIONSHAPE($,$,(#101));\n#101=IFCSHAPEREPRESENTATION(#10,'Body','MappedRepresentation',(#110,#111));\n#110=IFCMAPPEDITEM(#120,#130);\n#111=IFCMAPPEDITEM(#120,#131);\n#120=IFCREPRESENTATIONMAP(#20,#121);\n#121=IFCSHAPEREPRESENTATION(#10,'Body','SweptSolid',(#140));\n#130=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#21,1.,$);\n#131=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#132,1.,$);\n#132=IFCCARTESIANPOINT((2000.,0.,0.));\n#140=IFCEXTRUDEDAREASOLID(#141,#20,#142,3000.);\n#141=IFCRECTANGLEPROFILEDEF(.AREA.,$,$,4000.,300.);\n#142=IFCDIRECTION((0.,0.,1.));\n#170=IFCPRODUCTDEFINITIONSHAPE($,$,(#171));\n#171=IFCSHAPEREPRESENTATION(#10,'Body','SweptSolid',(#172));\n#172=IFCEXTRUDEDAREASOLID(#173,#20,#142,3000.);\n#173=IFCCIRCLEPROFILEDEF(.AREA.,$,$,500.);\n#180=IFCPRODUCTDEFINITIONSHAPE($,$,(#181));\n#181=IFCSHAPEREPRESENTATION(#10,'Body','SweptSolid',(#182));\n#182=IFCEXTRUDEDAREASOLID(#183,#20,#142,1000.);\n#183=IFCRECTANGLEPROFILEDEF(.AREA.,$,$,500.,400.);\n#200=IFCCOLOURRGB($,0.25,0.5,1.);\n#201=IFCSURFACESTYLESHADING(#200,0.25);\n#202=IFCSURFACESTYLE($,.BOTH.,(#201));\n#203=IFCSTYLEDITEM(#140,(#202),$);\n#215=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000215',$,$,$,(#50,#60,#70,#80),#30);\n#216=IFCRELVOIDSELEMENT('0000000000000000000216',$,$,$,#50,#80);\n#300=IFCPROJECTEDCRS('EPSG:6677',$,'JGD2011','EPSG:6695',$,$,#301);\n#301=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\n#302=IFCMAPCONVERSION(#10,#300,-6000.,-34000.,12.,1.,0.,1.);\nENDSEC;\nEND-ISO-10303-21;\n";

/// WGS 84 UTM 54N（EPSG:32654）を持つ合成 IFC4（高さ基準なし）。
#[cfg(feature = "bim")]
const IFC_GEOREF_UTM: &str = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('Synthetic UTM'),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n#1=IFCPROJECT('0000000000000000000001',$,'SyntheticUTM',$,$,$,$,(#10),#11);\n#10=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,0.001,#20,$);\n#11=IFCUNITASSIGNMENT((#12));\n#12=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\n#20=IFCAXIS2PLACEMENT3D(#21,$,$);\n#21=IFCCARTESIANPOINT((0.,0.,0.));\n#30=IFCBUILDINGSTOREY('0000000000000000000030',$,'1F',$,$,$,$,$,.ELEMENT.,0.);\n#40=IFCLOCALPLACEMENT($,#20);\n#50=IFCWALL('0000000000000000000050',$,'UTM Wall',$,$,#40,#100,$,.NOTDEFINED.);\n#100=IFCPRODUCTDEFINITIONSHAPE($,$,(#101));\n#101=IFCSHAPEREPRESENTATION(#10,'Body','SweptSolid',(#140));\n#140=IFCEXTRUDEDAREASOLID(#141,#20,#142,4.);\n#141=IFCRECTANGLEPROFILEDEF(.AREA.,$,$,6.,0.4);\n#142=IFCDIRECTION((0.,0.,1.));\n#215=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000215',$,$,$,(#50),#30);\n#300=IFCPROJECTEDCRS('EPSG:32654',$,'WGS84',$,$,$,#12);\n#302=IFCMAPCONVERSION(#10,#300,388500.,3949000.,45.,1.,0.,1.);\nENDSEC;\nEND-ISO-10303-21;\n";

/// 地図変換（IFCMAPCONVERSION）を持たない合成 IFC4。
#[cfg(feature = "bim")]
const IFC_NO_MAP: &str = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('Synthetic Local'),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n#1=IFCPROJECT('0000000000000000000001',$,'Local',$,$,$,$,(#10),#11);\n#10=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,0.001,#20,$);\n#11=IFCUNITASSIGNMENT((#12));\n#12=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\n#20=IFCAXIS2PLACEMENT3D(#21,$,$);\n#21=IFCCARTESIANPOINT((0.,0.,0.));\n#30=IFCBUILDINGSTOREY('0000000000000000000030',$,'1F',$,$,$,$,$,.ELEMENT.,0.);\n#40=IFCLOCALPLACEMENT($,#20);\n#50=IFCWALL('0000000000000000000050',$,'Local Wall',$,$,#40,#100,$,.NOTDEFINED.);\n#100=IFCPRODUCTDEFINITIONSHAPE($,$,(#101));\n#101=IFCSHAPEREPRESENTATION(#10,'Body','SweptSolid',(#140));\n#140=IFCEXTRUDEDAREASOLID(#141,#20,#142,3.);\n#141=IFCRECTANGLEPROFILEDEF(.AREA.,$,$,4.,0.3);\n#142=IFCDIRECTION((0.,0.,1.));\n#215=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000215',$,$,$,(#50),#30);\nENDSEC;\nEND-ISO-10303-21;\n";

/// 東京周辺を覆う合成 ISG 2.0 ジオイド格子（ジオイド高 36.5 m 一定）。
#[cfg(any(feature = "bim", feature = "civil", feature = "pointcloud"))]
const SYNTHETIC_ISG: &str = "\
begin_of_head ================================================
model name     : synthetic_tokyo
model year     : 2026
model type     : gravimetric
data type      : geoid
data units     : meters
data format    : grid
data ordering  : N-to-S, W-to-E
ref ellipsoid  : GRS80
ref frame      : JGD2011
height datum   : JGD2011 (vertical)
tide system    : tide-free
coord type     : geodetic
coord units    : deg
map projection : none
EPSG code      : 6668
lat min        = 35.0
lat max        = 37.0
lon min        = 138.0
lon max        = 141.0
delta lat      = 1.0
delta lon      = 1.0
nrows          = 3
ncols          = 4
nodata         = -9999.0000
creation date  : 28/11/2026
ISG format     = 2.0
end_of_head ==================================================
36.5000 36.5000 36.5000 36.5000
36.5000 36.5000 36.5000 36.5000
36.5000 36.5000 36.5000 36.5000
";

/// PLATEAU 準拠の EPSG:6697（JGD2011 経緯度 + 標高）の 2 棟 CityGML 2.0。
#[cfg(feature = "civil")]
const CITYGML_PLATEAU_6697: &str = r#"<core:CityModel xmlns:core="http://www.opengis.net/citygml/2.0" xmlns:gml="http://www.opengis.net/gml" xmlns:bldg="http://www.opengis.net/citygml/building/2.0">
  <gml:boundedBy>
    <gml:Envelope srsName="http://www.opengis.net/def/crs/EPSG/0/6697" srsDimension="3">
      <gml:lowerCorner>35.6800 139.7600 10.0</gml:lowerCorner>
      <gml:upperCorner>35.6820 139.7630 30.0</gml:upperCorner>
    </gml:Envelope>
  </gml:boundedBy>
  <core:cityObjectMember>
    <bldg:Building gml:id="bldg_west">
      <gml:name>西棟</gml:name>
      <bldg:lod1Solid>
        <gml:Solid>
          <gml:exterior>
            <gml:CompositeSurface>
              <gml:surfaceMember><gml:Polygon><gml:exterior><gml:LinearRing><gml:posList>35.6800 139.7600 10 35.6800 139.7602 10 35.6802 139.7602 10 35.6802 139.7600 10 35.6800 139.7600 10</gml:posList></gml:LinearRing></gml:exterior></gml:Polygon></gml:surfaceMember>
              <gml:surfaceMember><gml:Polygon><gml:exterior><gml:LinearRing><gml:posList>35.6800 139.7600 25 35.6802 139.7600 25 35.6802 139.7602 25 35.6800 139.7602 25 35.6800 139.7600 25</gml:posList></gml:LinearRing></gml:exterior></gml:Polygon></gml:surfaceMember>
            </gml:CompositeSurface>
          </gml:exterior>
        </gml:Solid>
      </bldg:lod1Solid>
    </bldg:Building>
  </core:cityObjectMember>
  <core:cityObjectMember>
    <bldg:Building gml:id="bldg_east">
      <gml:name>東棟</gml:name>
      <bldg:lod1Solid>
        <gml:Solid>
          <gml:exterior>
            <gml:CompositeSurface>
              <gml:surfaceMember><gml:Polygon><gml:exterior><gml:LinearRing><gml:posList>35.6815 139.7625 12 35.6815 139.7627 12 35.6817 139.7627 12 35.6817 139.7625 12 35.6815 139.7625 12</gml:posList></gml:LinearRing></gml:exterior></gml:Polygon></gml:surfaceMember>
              <gml:surfaceMember><gml:Polygon><gml:exterior><gml:LinearRing><gml:posList>35.6815 139.7625 30 35.6817 139.7625 30 35.6817 139.7627 30 35.6815 139.7627 30 35.6815 139.7625 30</gml:posList></gml:LinearRing></gml:exterior></gml:Polygon></gml:surfaceMember>
            </gml:CompositeSurface>
          </gml:exterior>
        </gml:Solid>
      </bldg:lod1Solid>
    </bldg:Building>
  </core:cityObjectMember>
</core:CityModel>"#;

/// WGS 84（EPSG:4326）経緯度の CityGML 2.0（日本国外・グリニッジ付近、局所 ENU 経路の確認）。
#[cfg(feature = "civil")]
const CITYGML_WGS84: &str = r#"<core:CityModel xmlns:core="http://www.opengis.net/citygml/2.0" xmlns:gml="http://www.opengis.net/gml" xmlns:bldg="http://www.opengis.net/citygml/building/2.0">
  <gml:boundedBy>
    <gml:Envelope srsName="http://www.opengis.net/def/crs/EPSG/0/4326" srsDimension="3">
      <gml:lowerCorner>51.4768 -0.0005 15.0</gml:lowerCorner>
      <gml:upperCorner>51.4770 -0.0003 30.0</gml:upperCorner>
    </gml:Envelope>
  </gml:boundedBy>
  <core:cityObjectMember>
    <bldg:Building gml:id="bldg_greenwich">
      <gml:name>Greenwich</gml:name>
      <bldg:lod2MultiSurface>
        <gml:MultiSurface>
          <gml:surfaceMember><gml:Polygon><gml:exterior><gml:LinearRing><gml:posList>51.4768 -0.0005 15 51.4768 -0.0003 15 51.4770 -0.0003 15 51.4770 -0.0005 15 51.4768 -0.0005 15</gml:posList></gml:LinearRing></gml:exterior></gml:Polygon></gml:surfaceMember>
          <gml:surfaceMember><gml:Polygon><gml:exterior><gml:LinearRing><gml:posList>51.4768 -0.0005 30 51.4770 -0.0005 30 51.4770 -0.0003 30 51.4768 -0.0003 30 51.4768 -0.0005 30</gml:posList></gml:LinearRing></gml:exterior></gml:Polygon></gml:surfaceMember>
        </gml:MultiSurface>
      </bldg:lod2MultiSurface>
    </bldg:Building>
  </core:cityObjectMember>
</core:CityModel>"#;

/// 平面直角座標系 9 系（EPSG:6677）のみで高さ基準を持たない CityGML 2.0。
#[cfg(feature = "civil")]
const CITYGML_2D_ONLY: &str = r#"<core:CityModel xmlns:core="http://www.opengis.net/citygml/2.0" xmlns:gml="http://www.opengis.net/gml" xmlns:bldg="http://www.opengis.net/citygml/building/2.0"><gml:boundedBy><gml:Envelope srsName="EPSG:6677" srsDimension="3"><gml:lowerCorner>200 100 12</gml:lowerCorner><gml:upperCorner>210 110 22</gml:upperCorner></gml:Envelope></gml:boundedBy><core:cityObjectMember><bldg:Building gml:id="bldg_1"><gml:name>2D建物</gml:name><bldg:lod2MultiSurface><gml:MultiSurface><gml:surfaceMember><gml:Polygon><gml:exterior><gml:LinearRing><gml:posList>200 100 12 200 110 12 210 110 12 210 100 12 200 100 12</gml:posList></gml:LinearRing></gml:exterior></gml:Polygon></gml:surfaceMember></gml:MultiSurface></bldg:lod2MultiSurface></bldg:Building></core:cityObjectMember></core:CityModel>"#;

/// 未対応の座標系（EPSG:30169）を持つ CityGML 2.0。
#[cfg(feature = "civil")]
const CITYGML_UNSUPPORTED_CRS: &str = r#"<core:CityModel xmlns:core="http://www.opengis.net/citygml/2.0" xmlns:gml="http://www.opengis.net/gml" xmlns:bldg="http://www.opengis.net/citygml/building/2.0"><gml:boundedBy><gml:Envelope srsName="EPSG:30169" srsDimension="3"><gml:lowerCorner>200 100 12</gml:lowerCorner><gml:upperCorner>210 110 22</gml:upperCorner></gml:Envelope></gml:boundedBy><core:cityObjectMember><bldg:Building gml:id="bldg_1"><bldg:lod2MultiSurface><gml:MultiSurface><gml:surfaceMember><gml:Polygon><gml:exterior><gml:LinearRing><gml:posList>200 100 12 200 110 12 210 110 12 210 100 12 200 100 12</gml:posList></gml:LinearRing></gml:exterior></gml:Polygon></gml:surfaceMember></gml:MultiSurface></bldg:lod2MultiSurface></bldg:Building></core:cityObjectMember></core:CityModel>"#;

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

#[cfg(any(feature = "civil", feature = "pointcloud"))]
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

#[cfg(any(feature = "bim", feature = "civil", feature = "pointcloud"))]
fn num_f64(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Number(n)) => n.as_str().parse().unwrap(),
        other => panic!("expected number, got {other:?}"),
    }
}

#[cfg(any(feature = "bim", feature = "civil", feature = "pointcloud"))]
fn num_u64(value: Option<&Value>) -> u64 {
    match value {
        Some(Value::Number(n)) => n.as_str().parse().unwrap(),
        other => panic!("expected integer, got {other:?}"),
    }
}

#[cfg(any(feature = "bim", feature = "civil", feature = "pointcloud"))]
fn diag_codes(res: &Value) -> Vec<String> {
    let Some(Value::Array(diags)) = res.pointer("/diagnostics") else {
        return Vec::new();
    };
    diags
        .iter()
        .filter_map(|d| match d.pointer("/code") {
            Some(Value::String(s)) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

/// 合成 LAS 1.2（点形式 2、RGB・反射強度・分類付き）を組み立てる。
#[cfg(feature = "pointcloud")]
fn build_synthetic_las(epsg: Option<(u16, Option<u16>)>) -> Vec<u8> {
    let mut points = Vec::new();
    for ix in 0..4 {
        for iy in 0..2 {
            for iz in 0..2 {
                let easting = -6000.0 + f64::from(ix) * 30.0;
                let northing = -34000.0 + f64::from(iy) * 30.0;
                let height = 10.0 + f64::from(iz) * 15.0;
                let intensity = (ix * 100 + iy * 10 + iz) as u16;
                let classification = if iz == 0 { 2u8 } else { 6u8 };
                let rgb = [
                    (ix * 15000) as u16,
                    (iy * 30000) as u16,
                    (iz * 45000) as u16,
                ];
                points.push((easting, northing, height, intensity, classification, rgb));
            }
        }
    }

    let mut vlr_payload = Vec::new();
    let vlr_count = if let Some((h_epsg, v_epsg)) = epsg {
        let key_count = if v_epsg.is_some() { 2u16 } else { 1u16 };
        let mut keys = vec![1u16, 1, 0, key_count, 3072, 0, 1, h_epsg];
        if let Some(v) = v_epsg {
            keys.extend_from_slice(&[4096, 0, 1, v]);
        }
        for k in keys {
            vlr_payload.extend_from_slice(&k.to_le_bytes());
        }
        1u32
    } else {
        0u32
    };

    let header_size = 227u16;
    let vlr_total = if vlr_count > 0 {
        54 + vlr_payload.len()
    } else {
        0
    };
    let point_offset = u32::from(header_size) + vlr_total as u32;
    let record_length = 26u16;

    let mut out = vec![0u8; usize::from(header_size)];
    out[0..4].copy_from_slice(b"LASF");
    out[24] = 1; // version major
    out[25] = 2; // version minor
    out[94..96].copy_from_slice(&header_size.to_le_bytes());
    out[96..100].copy_from_slice(&point_offset.to_le_bytes());
    out[100..104].copy_from_slice(&vlr_count.to_le_bytes());
    out[104] = 2; // point format 2 (XYZ + intensity + flags + class + RGB)
    out[105..107].copy_from_slice(&record_length.to_le_bytes());
    let n_pts = points.len() as u32;
    out[107..111].copy_from_slice(&n_pts.to_le_bytes());
    out[111..115].copy_from_slice(&n_pts.to_le_bytes());
    // Scale = 0.001, Offset = 0.0
    for (i, scale) in [0.001f64, 0.001, 0.001].into_iter().enumerate() {
        out[131 + i * 8..139 + i * 8].copy_from_slice(&scale.to_le_bytes());
    }
    let min_x = points.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let max_x = points.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let min_y = points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let max_y = points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
    let min_z = points.iter().map(|p| p.2).fold(f64::INFINITY, f64::min);
    let max_z = points.iter().map(|p| p.2).fold(f64::NEG_INFINITY, f64::max);
    for (i, val) in [max_x, min_x, max_y, min_y, max_z, min_z]
        .into_iter()
        .enumerate()
    {
        out[179 + i * 8..187 + i * 8].copy_from_slice(&val.to_le_bytes());
    }

    if vlr_count > 0 {
        let mut vlr_hdr = vec![0u8; 54];
        vlr_hdr[2..17].copy_from_slice(b"LASF_Projection");
        vlr_hdr[18..20].copy_from_slice(&34735u16.to_le_bytes());
        vlr_hdr[20..22].copy_from_slice(&(vlr_payload.len() as u16).to_le_bytes());
        out.extend_from_slice(&vlr_hdr);
        out.extend_from_slice(&vlr_payload);
    }

    for (x, y, z, intensity, classification, rgb) in points {
        let xi = (x * 1000.0).round() as i32;
        let yi = (y * 1000.0).round() as i32;
        let zi = (z * 1000.0).round() as i32;
        out.extend_from_slice(&xi.to_le_bytes());
        out.extend_from_slice(&yi.to_le_bytes());
        out.extend_from_slice(&zi.to_le_bytes());
        out.extend_from_slice(&intensity.to_le_bytes());
        out.push(0x11); // return 1 of 1
        out.push(classification);
        out.push(0); // scan angle
        out.push(0); // user data
        out.extend_from_slice(&0u16.to_le_bytes()); // point source ID
        for c in rgb {
            out.extend_from_slice(&c.to_le_bytes());
        }
    }
    out
}

#[cfg(feature = "bim")]
#[test]
fn ifc_georeferenced_exports_3d_tiles_and_keeps_atomicity() {
    let mut session = Session::new(b"").unwrap();
    session
        .push(b"scene.ifc", IFC_GEOREF_PLANE.as_bytes())
        .unwrap();
    session
        .push(b"tokyo.isg", SYNTHETIC_ISG.as_bytes())
        .unwrap();
    call(
        &mut session,
        r#"{"v":1,"op":"open","input":"scene.ifc"}"#,
        Status::Ok,
    );

    // 1. 既定の ECEF + quadtree + box（ジオイドなし → 近似診断あり）
    let res = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","tolerance":1.0,"max_triangles_per_tile":80}"#,
        Status::Ok,
    );
    assert_eq!(
        res.pointer("/result/content_kind"),
        Some(&Value::String("mesh".into()))
    );
    assert_eq!(
        res.pointer("/result/coordinate_mode"),
        Some(&Value::String("ecef".into()))
    );
    assert_eq!(
        res.pointer("/result/source_crs"),
        Some(&Value::String("EPSG:6677".into()))
    );
    assert_eq!(num_u64(res.pointer("/result/height_crs")), 6695);
    assert_eq!(
        res.pointer("/result/partition"),
        Some(&Value::String("quadtree".into()))
    );
    assert_eq!(
        res.pointer("/result/bounding_volume"),
        Some(&Value::String("box".into()))
    );
    assert!(
        diag_codes(&res).contains(&"tiles3d.height.approximated".to_string()),
        "orthometric height without geoid must report approximation"
    );
    let tile_count = num_u64(res.pointer("/result/counts/tiles"));
    assert!(
        tile_count >= 2,
        "expected multi-tile split, got {tile_count}"
    );
    assert_eq!(num_u64(res.pointer("/result/tileset_blob")), 0);
    let tileset_bytes = session.take(0).unwrap();
    let tileset = zumen_json::parse(&tileset_bytes).unwrap();
    assert_eq!(
        tileset.pointer("/asset/version"),
        Some(&Value::String("1.1".into()))
    );
    let Some(Value::Array(root_tf)) = tileset.pointer("/root/transform") else {
        panic!("missing root transform");
    };
    assert_eq!(root_tf.len(), 16);
    let tx = num_f64(Some(&root_tf[12]));
    let ty = num_f64(Some(&root_tf[13]));
    let tz = num_f64(Some(&root_tf[14]));
    let radius = libm::sqrt(tx * tx + ty * ty + tz * tz);
    assert!(
        (6_360_000.0..=6_385_000.0).contains(&radius),
        "ECEF origin radius out of range: {radius}"
    );
    let Some(Value::Array(tiles_meta)) = res.pointer("/result/tiles") else {
        panic!("missing tiles array");
    };
    assert_eq!(tiles_meta.len() as u64, tile_count);
    let mut tile_blobs = Vec::new();
    for entry in tiles_meta {
        let blob_id = num_u64(entry.pointer("/blob")) as u32;
        let glb = session.take(blob_id).unwrap();
        let glb_json = parse_glb_json(&glb);
        assert_eq!(
            glb_json.pointer("/asset/version"),
            Some(&Value::String("2.0".into()))
        );
        assert!(
            glb_json
                .pointer("/extensions/EXT_structural_metadata")
                .is_some()
        );
        tile_blobs.push(glb);
    }

    // 2. ISG 2.0 ジオイド格子＋region（近似診断なし）
    let geoid_res = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","tolerance":1.0,"geoid":"tokyo.isg","bounding_volume":"region","max_triangles_per_tile":80}"#,
        Status::Ok,
    );
    assert!(
        !diag_codes(&geoid_res).contains(&"tiles3d.height.approximated".to_string()),
        "ISG geoid grid should produce exact ellipsoidal height without approximation"
    );
    let ts_region_bytes = session.take(0).unwrap();
    let ts_region = zumen_json::parse(&ts_region_bytes).unwrap();
    let Some(Value::Array(region)) = ts_region.pointer("/root/boundingVolume/region") else {
        panic!("missing root boundingVolume.region");
    };
    assert_eq!(region.len(), 6);
    let west = num_f64(Some(&region[0])).to_degrees();
    let south = num_f64(Some(&region[1])).to_degrees();
    let min_h = num_f64(Some(&region[4]));
    assert!((139.0..=140.5).contains(&west), "west={west}");
    assert!((35.0..=36.5).contains(&south), "south={south}");
    assert!(
        min_h > 40.0,
        "geoid offset 36.5m + height 12m => min_h={min_h}"
    );

    // 3. 定数ジオイド高（近似診断は constant_geoid_offset を記録）
    let offset_res = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","tolerance":1.0,"geoid_offset":36.5}"#,
        Status::Ok,
    );
    let Some(Value::Array(offset_diags)) = offset_res.pointer("/diagnostics") else {
        panic!("missing diagnostics");
    };
    assert!(offset_diags.iter().any(|d| {
        d.pointer("/code") == Some(&Value::String("tiles3d.height.approximated".into()))
            && d.pointer("/params/reason") == Some(&Value::String("constant_geoid_offset".into()))
    }));

    // 4. 空シーン（classes: []）
    let empty_res = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","tolerance":1.0,"classes":[]}"#,
        Status::Ok,
    );
    assert_eq!(num_u64(empty_res.pointer("/result/counts/tiles")), 0);
    assert_eq!(
        empty_res.pointer("/result/tiles"),
        Some(&Value::Array(Vec::new()))
    );
    let empty_ts = zumen_json::parse(&session.take(0).unwrap()).unwrap();
    assert!(empty_ts.pointer("/root/content").is_none());

    // 5. 不正パラメーター・予算停止・中断は blob を残さない
    for req in [
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","zone":9}"#,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","lod":2}"#,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","limit":10}"#,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","tolerance":0}"#,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","max_tiles":0}"#,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","max_triangles_per_tile":0}"#,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","max_points_per_tile":0}"#,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","max_depth":20}"#,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","geoid":"tokyo.isg","geoid_offset":36.5}"#,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","coordinate_mode":"local","bounding_volume":"region"}"#,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","coordinate_mode":"local","height_reference":"ellipsoidal"}"#,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","tolerance":1.0,"budget":{"work":1}}"#,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","tolerance":1.0,"budget":{"decoded_bytes":1}}"#,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","tolerance":1.0,"budget":{"segments":1}}"#,
    ] {
        let err = call(&mut session, req, Status::Failed);
        assert_eq!(
            err.pointer("/blobs"),
            Some(&Value::Array(Vec::new())),
            "{req}"
        );
    }

    let cancel = CancelToken::new();
    cancel.cancel();
    let cancelled = session.call(
        br#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","tolerance":1.0}"#,
        &cancel,
    );
    assert_eq!(cancelled.status, Status::Failed);
    let cancelled_json = zumen_json::parse(&cancelled.response).unwrap();
    assert_eq!(
        cancelled_json.pointer("/blobs"),
        Some(&Value::Array(Vec::new()))
    );

    // 6. 失敗後も同一の応答と全バイト列を返す
    let retry = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"scene.ifc","tolerance":1.0,"max_triangles_per_tile":80}"#,
        Status::Ok,
    );
    assert_eq!(retry, res);
    assert_eq!(session.take(0).unwrap(), tileset_bytes);
    for (idx, expected_glb) in tile_blobs.iter().enumerate() {
        assert_eq!(&session.take((idx + 1) as u32).unwrap(), expected_glb);
    }

    // 7. UTM 座標系（EPSG:32654）＋明示的 ellipsoidal
    session.push(b"utm.ifc", IFC_GEOREF_UTM.as_bytes()).unwrap();
    call(
        &mut session,
        r#"{"v":1,"op":"open","input":"utm.ifc"}"#,
        Status::Ok,
    );
    let missing_v = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"utm.ifc"}"#,
        Status::Failed,
    );
    assert!(diag_codes(&missing_v).contains(&"tiles3d.height-datum.missing".to_string()));
    let utm_ok = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"utm.ifc","height_reference":"ellipsoidal","bounding_volume":"region"}"#,
        Status::Ok,
    );
    assert_eq!(
        utm_ok.pointer("/result/source_crs"),
        Some(&Value::String("EPSG:32654".into()))
    );
    assert!(diag_codes(&utm_ok).contains(&"tiles3d.height-datum.assumed".to_string()));
    let utm_ts = zumen_json::parse(&session.take(0).unwrap()).unwrap();
    let Some(Value::Array(utm_reg)) = utm_ts.pointer("/root/boundingVolume/region") else {
        panic!("missing utm region");
    };
    let utm_west = num_f64(Some(&utm_reg[0])).to_degrees();
    let utm_south = num_f64(Some(&utm_reg[1])).to_degrees();
    assert!((139.5..=140.0).contains(&utm_west), "utm_west={utm_west}");
    assert!((35.5..=36.0).contains(&utm_south), "utm_south={utm_south}");
}

#[cfg(feature = "bim")]
#[test]
fn ifc_without_map_conversion_requires_local_mode() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let sample_bytes = std::fs::read(root.join("samples/ifc/text2bim/sample_model.ifc")).unwrap();

    for (name, bytes) in [
        ("nomap.ifc", IFC_NO_MAP.as_bytes()),
        ("sample_model.ifc", sample_bytes.as_slice()),
    ] {
        let mut session = Session::new(b"").unwrap();
        session.push(name.as_bytes(), bytes).unwrap();
        let open_req = format!(
            r#"{{"v":1,"op":"open","input":"{name}","budget":{{"work":"unlimited","decoded_bytes":"unlimited","elements":"unlimited","records":"unlimited"}}}}"#
        );
        call(&mut session, &open_req, Status::Ok);

        // 既定の ecef モードでは推測せず拒否する
        let fail_req = format!(r#"{{"v":1,"op":"tiles3d_export","doc":"{name}"}}"#);
        let failed = call(&mut session, &fail_req, Status::Failed);
        assert!(
            diag_codes(&failed).contains(&"tiles3d.crs.missing".to_string()),
            "{name}: expected tiles3d.crs.missing"
        );
        assert_eq!(failed.pointer("/blobs"), Some(&Value::Array(Vec::new())));

        // 明示的 local モードでは単位行列＋診断で成功する
        let ok_req = format!(
            r#"{{"v":1,"op":"tiles3d_export","doc":"{name}","coordinate_mode":"local","budget":{{"work":"unlimited","decoded_bytes":"unlimited","elements":"unlimited","segments":"unlimited"}}}}"#
        );
        let ok = call(&mut session, &ok_req, Status::Ok);
        assert_eq!(
            ok.pointer("/result/coordinate_mode"),
            Some(&Value::String("local".into()))
        );
        assert!(diag_codes(&ok).contains(&"tiles3d.crs.assumed".to_string()));
        assert!(num_u64(ok.pointer("/result/counts/tiles")) >= 1);
        let ts = zumen_json::parse(&session.take(0).unwrap()).unwrap();
        // local モードの単位行列は tileset.json では省略され、応答の root_transform で単位行列を返す
        assert!(ts.pointer("/root/transform").is_none());
        let Some(Value::Array(tf)) = ok.pointer("/result/root_transform") else {
            panic!("missing result.root_transform");
        };
        let expected_id = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        for (a, b) in tf.iter().zip(expected_id) {
            assert!((num_f64(Some(a)) - b).abs() < 1e-12);
        }
    }
}

#[cfg(feature = "civil")]
#[test]
fn citygml_plateau_wgs84_and_crs_errors() {
    let mut session = Session::new(b"").unwrap();
    session
        .push(b"plateau.gml", CITYGML_PLATEAU_6697.as_bytes())
        .unwrap();
    session
        .push(b"wgs84.gml", CITYGML_WGS84.as_bytes())
        .unwrap();
    session
        .push(b"only2d.gml", CITYGML_2D_ONLY.as_bytes())
        .unwrap();
    session
        .push(b"badcrs.gml", CITYGML_UNSUPPORTED_CRS.as_bytes())
        .unwrap();
    session
        .push(b"tokyo.isg", SYNTHETIC_ISG.as_bytes())
        .unwrap();

    for name in ["plateau.gml", "wgs84.gml", "only2d.gml", "badcrs.gml"] {
        call(
            &mut session,
            &format!(r#"{{"v":1,"op":"open","input":"{name}"}}"#),
            Status::Ok,
        );
    }

    // 1. PLATEAU EPSG:6697 + ISG 2.0 ジオイド + 複数タイル分割
    let plateau = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"plateau.gml","zone":9,"lod":1,"geoid":"tokyo.isg","max_triangles_per_tile":4,"bounding_volume":"region"}"#,
        Status::Ok,
    );
    assert_eq!(
        plateau.pointer("/result/source_crs"),
        Some(&Value::String("EPSG:6677".into()))
    );
    assert_eq!(num_u64(plateau.pointer("/result/height_crs")), 6695);
    assert!(num_u64(plateau.pointer("/result/counts/tiles")) >= 2);
    assert!(!diag_codes(&plateau).contains(&"tiles3d.height.approximated".to_string()));
    let plateau_ts = zumen_json::parse(&session.take(0).unwrap()).unwrap();
    let Some(Value::Array(reg)) = plateau_ts.pointer("/root/boundingVolume/region") else {
        panic!("missing plateau region");
    };
    assert!((num_f64(Some(&reg[0])).to_degrees() - 139.76).abs() < 0.01);
    assert!((num_f64(Some(&reg[1])).to_degrees() - 35.68).abs() < 0.01);
    assert!((num_f64(Some(&reg[4])) - 46.5).abs() < 0.5);

    // 2. WGS 84 EPSG:4326（日本国外・ENU 経路）
    let wgs84_fail = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"wgs84.gml","lod":2}"#,
        Status::Failed,
    );
    assert!(diag_codes(&wgs84_fail).contains(&"tiles3d.height-datum.missing".to_string()));

    let wgs84 = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"wgs84.gml","lod":2,"height_reference":"ellipsoidal","bounding_volume":"region"}"#,
        Status::Ok,
    );
    assert_eq!(
        wgs84.pointer("/result/source_crs"),
        Some(&Value::String("EPSG:4326".into()))
    );
    assert!(diag_codes(&wgs84).contains(&"tiles3d.height-datum.assumed".to_string()));
    let wgs84_ts = zumen_json::parse(&session.take(0).unwrap()).unwrap();
    let Some(Value::Array(wreg)) = wgs84_ts.pointer("/root/boundingVolume/region") else {
        panic!("missing wgs84 region");
    };
    assert!((num_f64(Some(&wreg[0])).to_degrees() - (-0.0005)).abs() < 0.01);
    assert!((num_f64(Some(&wreg[1])).to_degrees() - 51.4768).abs() < 0.01);

    // 3. 2D のみの EPSG:6677 は高さ基準欠落を拒否、明示 ellipsoidal なら成功
    let only2d_fail = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"only2d.gml","zone":9,"lod":2}"#,
        Status::Failed,
    );
    assert!(diag_codes(&only2d_fail).contains(&"tiles3d.height-datum.missing".to_string()));
    let only2d_ok = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"only2d.gml","zone":9,"lod":2,"height_reference":"ellipsoidal"}"#,
        Status::Ok,
    );
    assert!(num_u64(only2d_ok.pointer("/result/counts/tiles")) >= 1);

    // 4. 未対応の座標系 EPSG:30169 は ecef で拒否
    let bad = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"badcrs.gml"}"#,
        Status::Failed,
    );
    assert!(diag_codes(&bad).contains(&"tiles3d.crs.unsupported".to_string()));
}

#[cfg(feature = "pointcloud")]
#[test]
fn las_pointcloud_exports_points_glb_tiles_and_respects_crs() {
    let mut session = Session::new(b"").unwrap();
    let georef_las = build_synthetic_las(Some((6677, Some(6695))));
    let local_las = build_synthetic_las(None);
    session.push(b"cloud.las", &georef_las).unwrap();
    session.push(b"nocrs.las", &local_las).unwrap();
    session
        .push(b"tokyo.isg", SYNTHETIC_ISG.as_bytes())
        .unwrap();

    call(
        &mut session,
        r#"{"v":1,"op":"open","input":"cloud.las"}"#,
        Status::Ok,
    );
    call(
        &mut session,
        r#"{"v":1,"op":"open","input":"nocrs.las"}"#,
        Status::Ok,
    );

    // 1. 既知の座標系（EPSG:6677 + EPSG:6695）＋ISG 2.0 ジオイド＋八分木分割
    let res = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"cloud.las","geoid":"tokyo.isg","max_points_per_tile":4}"#,
        Status::Ok,
    );
    assert_eq!(
        res.pointer("/result/content_kind"),
        Some(&Value::String("points".into()))
    );
    assert_eq!(
        res.pointer("/result/partition"),
        Some(&Value::String("octree".into()))
    );
    assert_eq!(
        res.pointer("/result/source_crs"),
        Some(&Value::String("EPSG:6677".into()))
    );
    assert_eq!(num_u64(res.pointer("/result/height_crs")), 6695);
    assert_eq!(num_u64(res.pointer("/result/counts/points")), 16);
    assert!(num_u64(res.pointer("/result/counts/tiles")) >= 4);
    assert!(!diag_codes(&res).contains(&"tiles3d.height.approximated".to_string()));

    let ts = zumen_json::parse(&session.take(0).unwrap()).unwrap();
    assert_eq!(
        ts.pointer("/asset/version"),
        Some(&Value::String("1.1".into()))
    );
    let Some(Value::Array(tiles_meta)) = res.pointer("/result/tiles") else {
        panic!("missing tiles");
    };
    for entry in tiles_meta {
        let blob_id = num_u64(entry.pointer("/blob")) as u32;
        let glb = session.take(blob_id).unwrap();
        let glb_json = parse_glb_json(&glb);
        assert_eq!(
            num_u64(glb_json.pointer("/meshes/0/primitives/0/mode")),
            0,
            "expected POINTS mode (0)"
        );
        assert!(
            glb_json
                .pointer("/meshes/0/primitives/0/attributes/COLOR_0")
                .is_some()
        );
        assert!(
            glb_json
                .pointer("/meshes/0/primitives/0/extensions/EXT_mesh_features")
                .is_some()
        );
        assert!(
            glb_json
                .pointer(
                    "/extensions/EXT_structural_metadata/schema/classes/point/properties/intensity"
                )
                .is_some()
        );
        assert!(
            glb_json
                .pointer("/extensions/EXT_structural_metadata/schema/classes/point/properties/classification")
                .is_some()
        );
    }

    // 2. limit と box での絞り込み
    let limited = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"cloud.las","geoid_offset":36.5,"box":{"min":[-6010,-34010,5],"max":[-5960,-33960,30]},"limit":4}"#,
        Status::Ok,
    );
    assert_eq!(
        limited.pointer("/result/truncated"),
        Some(&Value::Bool(true))
    );
    assert!(num_u64(limited.pointer("/result/counts/points")) <= 4);

    // 3. 座標系なし LAS は ecef で拒否、明示 local で成功
    let fail = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"nocrs.las"}"#,
        Status::Failed,
    );
    assert!(diag_codes(&fail).contains(&"tiles3d.crs.missing".to_string()));
    let local = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"nocrs.las","coordinate_mode":"local"}"#,
        Status::Ok,
    );
    assert!(diag_codes(&local).contains(&"tiles3d.crs.assumed".to_string()));
    assert_eq!(num_u64(local.pointer("/result/counts/points")), 16);
}

#[cfg(any(feature = "civil", feature = "pointcloud"))]
#[test]
fn landxml_tin_and_projected_dem_export_3d_tiles() {
    let mut session = Session::new(b"").unwrap();
    session.push(b"tin.xml", LANDXML_TIN.as_bytes()).unwrap();
    session.push(b"dem.tif", &hex_decode(DEM_TIFF_HEX)).unwrap();
    call(
        &mut session,
        r#"{"v":1,"op":"open","input":"tin.xml"}"#,
        Status::Ok,
    );
    call(
        &mut session,
        r#"{"v":1,"op":"open","input":"dem.tif"}"#,
        Status::Ok,
    );

    let tin = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"tin.xml","classes":["existing"],"geoid_offset":36.5}"#,
        Status::Ok,
    );
    assert_eq!(
        tin.pointer("/result/source_crs"),
        Some(&Value::String("EPSG:6677".into()))
    );
    assert_eq!(num_u64(tin.pointer("/result/height_crs")), 6695);
    assert_eq!(num_u64(tin.pointer("/result/counts/triangles")), 2);
    assert_eq!(
        tin.pointer("/diagnostics/0/params/reason"),
        Some(&Value::String("constant_geoid_offset".into()))
    );
    assert!(!session.take(0).unwrap().is_empty());

    let dem = call(
        &mut session,
        r#"{"v":1,"op":"tiles3d_export","doc":"dem.tif","geoid_offset":36.5}"#,
        Status::Ok,
    );
    assert_eq!(
        dem.pointer("/result/source_crs"),
        Some(&Value::String("EPSG:6677".into()))
    );
    assert_eq!(num_u64(dem.pointer("/result/counts/triangles")), 2);
    assert_eq!(dem.pointer("/result/truncated"), Some(&Value::Bool(false)));
    assert!(!session.take(0).unwrap().is_empty());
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
        r#"{"v":1,"op":"tiles3d_export","doc":"a.dxf"}"#,
        Status::Failed,
    );
    assert_eq!(
        err.pointer("/diagnostics/0/code"),
        Some(&Value::String("call.document.unsupported".into()))
    );
    assert_eq!(err.pointer("/blobs"), Some(&Value::Array(Vec::new())));
}

/// 外部独立バリデーター（`3d-tiles-validator` 等）で検証するタイルセット一式を
/// 環境変数 `ZUMEN_TILES3D_VERIFY_OUT` で指定した一時フォルダーへ書き出す。
#[cfg(all(feature = "bim", feature = "civil", feature = "pointcloud"))]
#[test]
#[ignore = "外部バリデーター検証用の手動ダンプ（ZUMEN_TILES3D_VERIFY_OUT を指定して実行）"]
#[allow(
    clippy::disallowed_methods,
    reason = "外部バリデーター検証用ダンプの出力先を環境変数から受け取る"
)]
fn dump_tiles3d_for_external_validation() {
    let out_root = std::path::PathBuf::from(
        std::env::var("ZUMEN_TILES3D_VERIFY_OUT").expect("ZUMEN_TILES3D_VERIFY_OUT must be set"),
    );
    std::fs::create_dir_all(&out_root).unwrap();

    let write_tileset = |session: &mut Session, case_name: &str, req: &str| {
        let res = call(session, req, Status::Ok);
        let dir = out_root.join(case_name);
        std::fs::create_dir_all(&dir).unwrap();
        let ts_blob = num_u64(res.pointer("/result/tileset_blob")) as u32;
        let ts_bytes = session.take(ts_blob).unwrap();
        std::fs::write(dir.join("tileset.json"), &ts_bytes).unwrap();
        if let Some(Value::Array(tiles)) = res.pointer("/result/tiles") {
            for tile in tiles {
                let Some(Value::String(uri)) = tile.pointer("/uri") else {
                    panic!("missing uri");
                };
                let blob_id = num_u64(tile.pointer("/blob")) as u32;
                let tile_bytes = session.take(blob_id).unwrap();
                let tile_path = dir.join(uri);
                if let Some(parent) = tile_path.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(&tile_path, &tile_bytes).unwrap();
            }
        }
    };

    let mut session = Session::new(b"").unwrap();
    let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let public_ifc =
        std::fs::read(repo_root.join("samples/ifc/text2bim/sample_model.ifc")).unwrap();
    let georef_las = build_synthetic_las(Some((6677, Some(6695))));

    session
        .push(b"tokyo.isg", SYNTHETIC_ISG.as_bytes())
        .unwrap();
    session
        .push(b"plane.ifc", IFC_GEOREF_PLANE.as_bytes())
        .unwrap();
    session.push(b"utm.ifc", IFC_GEOREF_UTM.as_bytes()).unwrap();
    session.push(b"sample_model.ifc", &public_ifc).unwrap();
    session
        .push(b"plateau.gml", CITYGML_PLATEAU_6697.as_bytes())
        .unwrap();
    session
        .push(b"wgs84.gml", CITYGML_WGS84.as_bytes())
        .unwrap();
    session.push(b"cloud.las", &georef_las).unwrap();
    session.push(b"tin.xml", LANDXML_TIN.as_bytes()).unwrap();
    session.push(b"dem.tif", &hex_decode(DEM_TIFF_HEX)).unwrap();

    for doc in [
        "plane.ifc",
        "utm.ifc",
        "sample_model.ifc",
        "plateau.gml",
        "wgs84.gml",
        "cloud.las",
        "tin.xml",
        "dem.tif",
    ] {
        call(
            &mut session,
            &format!(
                r#"{{"v":1,"op":"open","input":"{doc}","budget":{{"work":"unlimited","decoded_bytes":"unlimited","elements":"unlimited","records":"unlimited"}}}}"#
            ),
            Status::Ok,
        );
    }

    write_tileset(
        &mut session,
        "ifc_plane_box",
        r#"{"v":1,"op":"tiles3d_export","doc":"plane.ifc","tolerance":1.0,"geoid":"tokyo.isg","max_triangles_per_tile":80}"#,
    );
    write_tileset(
        &mut session,
        "ifc_utm_region",
        r#"{"v":1,"op":"tiles3d_export","doc":"utm.ifc","height_reference":"ellipsoidal","bounding_volume":"region"}"#,
    );
    write_tileset(
        &mut session,
        "citygml_plateau_box",
        r#"{"v":1,"op":"tiles3d_export","doc":"plateau.gml","zone":9,"lod":1,"geoid":"tokyo.isg","max_triangles_per_tile":4}"#,
    );
    write_tileset(
        &mut session,
        "citygml_plateau_region",
        r#"{"v":1,"op":"tiles3d_export","doc":"plateau.gml","zone":9,"lod":1,"geoid":"tokyo.isg","max_triangles_per_tile":4,"bounding_volume":"region"}"#,
    );
    write_tileset(
        &mut session,
        "citygml_wgs84_enu",
        r#"{"v":1,"op":"tiles3d_export","doc":"wgs84.gml","lod":2,"height_reference":"ellipsoidal","bounding_volume":"region"}"#,
    );
    write_tileset(
        &mut session,
        "las_pointcloud_octree",
        r#"{"v":1,"op":"tiles3d_export","doc":"cloud.las","geoid":"tokyo.isg","max_points_per_tile":4}"#,
    );
    write_tileset(
        &mut session,
        "landxml_tin_box",
        r#"{"v":1,"op":"tiles3d_export","doc":"tin.xml","geoid_offset":36.5}"#,
    );
    write_tileset(
        &mut session,
        "geotiff_dem_box",
        r#"{"v":1,"op":"tiles3d_export","doc":"dem.tif","geoid_offset":36.5}"#,
    );
    write_tileset(
        &mut session,
        "public_ifc_local",
        r#"{"v":1,"op":"tiles3d_export","doc":"sample_model.ifc","coordinate_mode":"local","max_triangles_per_tile":500,"budget":{"work":"unlimited","decoded_bytes":"unlimited","elements":"unlimited","segments":"unlimited"}}"#,
    );
    write_tileset(
        &mut session,
        "empty_tileset",
        r#"{"v":1,"op":"tiles3d_export","doc":"plane.ifc","classes":[]}"#,
    );
}
