# 合成の基本項目 GML（GDAL 原生 FGD ドライバでも開ける実仕様準拠 XML）
SYNTH_BASIC_XMLS: dict[str, str] = {
    "FG-GML-533945-RdEdg-20250801-0001.xml": """<?xml version="1.0" encoding="UTF-8"?>
<Dataset xmlns="http://fgd.gsi.go.jp/spec/2008/FGD_GMLSchema"
         xmlns:gml="http://www.opengis.net/gml/3.2"
         xmlns:xlink="http://www.w3.org/1999/xlink" gml:id="D_RdEdg">
  <description>基盤地図情報ダウンロードデータ（GML版）</description>
  <RdEdg gml:id="R1">
    <fid>fgoid:10-00100-11-6640-1</fid>
    <lfSpanFr gml:id="R1-1"><gml:timePosition>2025-08-01</gml:timePosition></lfSpanFr>
    <orgGILvl>2500</orgGILvl>
    <loc><gml:Curve gml:id="R1-g" srsName="fguuid:jgd2024.bl"><gml:segments><gml:LineStringSegment><gml:posList>35.1 139.1 35.1 139.2 35.2 139.2</gml:posList></gml:LineStringSegment></gml:segments></gml:Curve></loc>
    <type>道路縁</type>
  </RdEdg>
</Dataset>
""",
    "FG-GML-533945-BldA-20250801-0001.xml": """<?xml version="1.0" encoding="UTF-8"?>
<Dataset xmlns="http://fgd.gsi.go.jp/spec/2008/FGD_GMLSchema"
         xmlns:gml="http://www.opengis.net/gml/3.2"
         xmlns:xlink="http://www.w3.org/1999/xlink" gml:id="D_BldA">
  <description>基盤地図情報ダウンロードデータ（GML版）</description>
  <BldA gml:id="B1">
    <fid>fgoid:10-00100-11-6640-2</fid>
    <lfSpanFr gml:id="B1-1"><gml:timePosition>2025-08-01</gml:timePosition></lfSpanFr>
    <orgGILvl>2500</orgGILvl>
    <area><gml:Surface gml:id="B1-g" srsName="fguuid:jgd2024.bl"><gml:patches><gml:PolygonPatch><gml:exterior><gml:Ring><gml:curveMember><gml:Curve gml:id="B1-c"><gml:segments><gml:LineStringSegment><gml:posList>35.1 139.1 35.1 139.2 35.2 139.2 35.2 139.1 35.1 139.1</gml:posList></gml:LineStringSegment></gml:segments></gml:Curve></gml:curveMember></gml:Ring></gml:exterior></gml:PolygonPatch></gml:patches></gml:Surface></area>
    <type>普通建物</type>
    <name>試験庁舎</name>
  </BldA>
</Dataset>
""",
    "FG-GML-533945-Cntr-20250801-0001.xml": """<?xml version="1.0" encoding="UTF-8"?>
<Dataset xmlns="http://fgd.gsi.go.jp/spec/2008/FGD_GMLSchema"
         xmlns:gml="http://www.opengis.net/gml/3.2"
         xmlns:xlink="http://www.w3.org/1999/xlink" gml:id="D_Cntr">
  <Cntr gml:id="C1">
    <fid>fgoid:10-00100-11-6640-3</fid>
    <lfSpanFr gml:id="C1-1"><gml:timePosition>2025-08-01</gml:timePosition></lfSpanFr>
    <orgGILvl>2500</orgGILvl>
    <loc><gml:Curve gml:id="C1-g" srsName="fguuid:jgd2024.bl"><gml:segments><gml:LineStringSegment><gml:posList>35.1 139.1 35.15 139.15 35.2 139.2</gml:posList></gml:LineStringSegment></gml:segments></gml:Curve></loc>
    <type>一般等高線</type>
    <alti>50.5</alti>
  </Cntr>
</Dataset>
""",
    "FG-GML-533945-ElevPt-20250801-0001.xml": """<?xml version="1.0" encoding="UTF-8"?>
<Dataset xmlns="http://fgd.gsi.go.jp/spec/2008/FGD_GMLSchema"
         xmlns:gml="http://www.opengis.net/gml/3.2"
         xmlns:xlink="http://www.w3.org/1999/xlink" gml:id="D_ElevPt">
  <ElevPt gml:id="E1">
    <fid>fgoid:10-00100-11-6640-4</fid>
    <lfSpanFr gml:id="E1-1"><gml:timePosition>2025-08-01</gml:timePosition></lfSpanFr>
    <orgGILvl>2500</orgGILvl>
    <pos><gml:Point gml:id="E1-g" srsName="fguuid:jgd2024.bl"><gml:pos>35.15 139.15</gml:pos></gml:Point></pos>
    <type>標高点（測点）</type>
    <alti>12.3</alti>
  </ElevPt>
</Dataset>
""",
    "FG-GML-533945-AdmArea-20250801-0001.xml": """<?xml version="1.0" encoding="UTF-8"?>
<Dataset xmlns="http://fgd.gsi.go.jp/spec/2008/FGD_GMLSchema"
         xmlns:gml="http://www.opengis.net/gml/3.2"
         xmlns:xlink="http://www.w3.org/1999/xlink" gml:id="D_Adm">
  <AdmBdry gml:id="K1_1">
    <fid>fgoid:10-00100-11-6640-11</fid>
    <lfSpanFr gml:id="K1_1-1"><gml:timePosition>2025-08-01</gml:timePosition></lfSpanFr>
    <orgGILvl>2500</orgGILvl>
    <loc><gml:Curve gml:id="K1_1-g" srsName="fguuid:jgd2024.bl"><gml:segments><gml:LineStringSegment><gml:posList>35.1 139.1 35.1 139.2 35.2 139.2</gml:posList></gml:LineStringSegment></gml:segments></gml:Curve></loc>
    <type>町村・指定都市の区界</type>
  </AdmBdry>
  <AdmBdry gml:id="K1_2">
    <fid>fgoid:10-00100-11-6640-12</fid>
    <lfSpanFr gml:id="K1_2-1"><gml:timePosition>2025-08-01</gml:timePosition></lfSpanFr>
    <orgGILvl>2500</orgGILvl>
    <loc><gml:Curve gml:id="K1_2-g" srsName="fguuid:jgd2024.bl"><gml:segments><gml:LineStringSegment><gml:posList>35.1 139.1 35.2 139.1 35.2 139.2</gml:posList></gml:LineStringSegment></gml:segments></gml:Curve></loc>
    <type>町村・指定都市の区界</type>
  </AdmBdry>
  <AdmArea gml:id="K2_1">
    <fid>fgoid:10-00100-11-6640-13</fid>
    <lfSpanFr gml:id="K2_1-1"><gml:timePosition>2025-08-01</gml:timePosition></lfSpanFr>
    <orgGILvl>2500</orgGILvl>
    <area><gml:Surface gml:id="K2_1-g" srsName="fguuid:jgd2024.bl"><gml:patches><gml:PolygonPatch><gml:exterior><gml:Ring>
      <gml:curveMember xlink:href="#K1_1-g"/>
      <gml:curveMember><gml:OrientableCurve orientation="-"><gml:baseCurve xlink:href="#K1_2-g"/></gml:OrientableCurve></gml:curveMember>
    </gml:Ring></gml:exterior></gml:PolygonPatch></gml:patches></gml:Surface></area>
    <type>町村・指定都市の区</type>
    <name>試験区</name>
    <admCode>13101</admCode>
  </AdmArea>
</Dataset>
""",
}
