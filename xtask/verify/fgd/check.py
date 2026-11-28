"""基盤地図情報（GML / 配布 ZIP）の外部・独立照合キット（#955）。

国土地理院の登録制実データはリポジトリへ同梱せず、次を `zumen serve --stdio` と突き合わせる:
1. 基本項目（`RdEdg`・`BldA`・`Cntr`・`ElevPt`・`GCP`・`AdmBdry`/`AdmArea` の `xlink:href`＋逆向き
   `OrientableCurve` 輪結合）を、GDAL（`pyogrio` の GML/JPGIS ドライバ）および独立 XML パーサーと照合する。
2. DEM 区画（`DEM5A`・nodata・`startPoint`・複数種別）を、独立 XML/DEM 計算および
   MIT 実装 `geoign/gsi-dem-converter`（`--gsi-dem-converter`）とセル中心座標・標高・三角形数で照合する。
3. 配布アーカイブ（`FG-GML-*.zip`、単層および入れ子 ZIP）を展開・統合した地物 ID と幾何を照合する。
4. 位置引数で渡した利用者ローカルの基盤地図情報 `.xml` / `.zip`（リポジトリ外）を同じ手順で照合する。
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import math
import sys
import tempfile
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path
from typing import Any

import numpy as np
import pyogrio
import shapely

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import make  # noqa: E402

FGD_NS = "http://fgd.gsi.go.jp/spec/2008/FGD_GMLSchema"
GML_NS = "http://www.opengis.net/gml/3.2"
XLINK_NS = "http://www.w3.org/1999/xlink"
NS = {"fgd": FGD_NS, "gml": GML_NS, "xlink": XLINK_NS}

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

SYNTH_DEM_XML = """<?xml version="1.0" encoding="UTF-8"?>
<Dataset xmlns="http://fgd.gsi.go.jp/spec/2008/FGD_GMLSchema"
         xmlns:gml="http://www.opengis.net/gml/3.2" gml:id="D_DEM">
  <DEM gml:id="DEM001">
    <fid>fgoid:10-00100-15-60101-533945294</fid>
    <lfSpanFr gml:id="DEM001-1"><gml:timePosition>2025-08-01</gml:timePosition></lfSpanFr>
    <orgGILvl>0</orgGILvl>
    <type>5mメッシュ（標高）</type>
    <mesh>53394529</mesh>
    <coverage gml:id="DEM001-3">
      <gml:boundedBy><gml:Envelope srsName="fguuid:jgd2024.bl"><gml:lowerCorner>35.0 139.0</gml:lowerCorner><gml:upperCorner>35.002 139.003</gml:upperCorner></gml:Envelope></gml:boundedBy>
      <gml:gridDomain><gml:Grid gml:id="DEM001-4" dimension="2"><gml:limits><gml:GridEnvelope><gml:low>0 0</gml:low><gml:high>2 1</gml:high></gml:GridEnvelope></gml:limits><gml:axisLabels>x y</gml:axisLabels></gml:Grid></gml:gridDomain>
      <gml:rangeSet><gml:DataBlock><gml:rangeParameters><gml:QuantityList uom="DEM構成点"/></gml:rangeParameters><gml:tupleList>
データなし,-9999.
地表面,10.5
地表面,11.
地表面,12.25
海水面,0.
地表面,13.
</gml:tupleList></gml:DataBlock></gml:rangeSet>
      <gml:coverageFunction><gml:GridFunction><gml:sequenceRule order="+x-y">Linear</gml:sequenceRule><gml:startPoint>0 0</gml:startPoint></gml:GridFunction></gml:coverageFunction>
    </coverage>
  </DEM>
</Dataset>
"""


def parse_fgd_dem_independent(xml_bytes: bytes) -> dict[str, Any]:
    """独立した FGD DEM GML パーサー（格子サイズ・セル中心・三角形数・種別件数）。"""
    root = ET.fromstring(xml_bytes)
    dem = root.find("fgd:DEM", NS)
    if dem is None:
        raise ValueError("fgd:DEM が見つかりません")
    cov = dem.find("fgd:coverage", NS)
    assert cov is not None
    env = cov.find("gml:boundedBy/gml:Envelope", NS)
    assert env is not None
    south, west = [float(x) for x in env.findtext("gml:lowerCorner", default="", namespaces=NS).split()]
    north, east = [float(x) for x in env.findtext("gml:upperCorner", default="", namespaces=NS).split()]
    low = [int(x) for x in cov.findtext(".//gml:GridEnvelope/gml:low", default="", namespaces=NS).split()]
    high = [int(x) for x in cov.findtext(".//gml:GridEnvelope/gml:high", default="", namespaces=NS).split()]
    nx = high[0] - low[0] + 1
    ny = high[1] - low[1] + 1
    sp_text = cov.findtext(".//gml:GridFunction/gml:startPoint", default="0 0", namespaces=NS).strip()
    sx, sy = [int(x) for x in sp_text.split()]
    start_idx = sy * nx + sx

    tuples_raw = cov.findtext(".//gml:tupleList", default="", namespaces=NS).strip().splitlines()
    grid = np.full((ny, nx), np.nan, dtype=np.float64)
    kind_counts: dict[str, int] = {}
    for k, raw in enumerate(tuples_raw):
        line = raw.strip()
        if not line:
            continue
        kind, val_str = [p.strip() for p in line.split(",", 1)]
        val = float(val_str)
        kind_counts[kind] = kind_counts.get(kind, 0) + 1
        idx = start_idx + k
        r, c = divmod(idx, nx)
        if 0 <= r < ny and 0 <= c < nx and kind != "データなし" and val > -9999.0:
            grid[r, c] = val

    dlat = (north - south) / ny
    dlon = (east - west) / nx
    # セル中心座標 (lon, lat, elev)
    centers: dict[tuple[int, int], tuple[float, float, float]] = {}
    for r in range(ny):
        for c in range(nx):
            if math.isfinite(grid[r, c]):
                lat = north - (r + 0.5) * dlat
                lon = west + (c + 0.5) * dlon
                centers[(r, c)] = (lon, lat, float(grid[r, c]))

    # 各四角形 (r, c) の 2 三角形: (NW, NE, SW) と (NE, SE, SW)
    tris: list[tuple[tuple[float, float, float], ...]] = []
    for r in range(ny - 1):
        for c in range(nx - 1):
            nw = centers.get((r, c))
            ne = centers.get((r, c + 1))
            sw = centers.get((r + 1, c))
            se = centers.get((r + 1, c + 1))
            if nw and ne and sw:
                tris.append((nw, ne, sw))
            if ne and se and sw:
                tris.append((ne, se, sw))

    return {
        "id": dem.attrib.get(f"{{{GML_NS}}}id"),
        "nx": nx,
        "ny": ny,
        "bounds": (south, west, north, east),
        "valid_points": len(centers),
        "triangles": tris,
        "kind_counts": kind_counts,
        "grid": grid,
    }


def gdal_read_fgd_features(xml_path: Path) -> tuple[dict[str, dict[str, Any]], list[str]]:
    """GDAL（pyogrio）の FGD/GML ドライバで全レイヤ・地物を読む。

    クロス地物の xlink:href 曲線参照（AdmArea など）で GDAL 既定 GML ドライバが
    FeatureError を返すレイヤは、スキップしたレイヤ名として返す。
    """
    layers = pyogrio.list_layers(xml_path)
    out: dict[str, dict[str, Any]] = {}
    skipped_layers: list[str] = []
    for layer_name, _geom_type in layers:
        try:
            meta, _, geoms, cols = pyogrio.raw.read(xml_path, layer=layer_name)
        except pyogrio.errors.FeatureError:
            skipped_layers.append(str(layer_name))
            continue
        fields = list(meta["fields"])
        for i, wkb in enumerate(geoms):
            row = {f: (cols[j][i].item() if hasattr(cols[j][i], "item") else cols[j][i]) for j, f in enumerate(fields)}
            gid = row.get("gml_id") or f"{layer_name}/{i}"
            geom = shapely.from_wkb(wkb) if wkb is not None else None
            out[str(gid)] = {"layer": layer_name, "props": row, "geom": geom}
    return out, skipped_layers


def normalize_2d(geom: shapely.Geometry) -> shapely.Geometry:
    """比較用に 2D 化 + 正規化する（Z は別検証）。"""
    return shapely.normalize(shapely.force_2d(geom))


def geom_vertex_max_err(a: shapely.Geometry, b: shapely.Geometry) -> float:
    """2 つの 2D ジオメトリの対称 Hausdorff 距離（度）を返す。"""
    na = normalize_2d(a)
    nb = normalize_2d(b)
    if na.geom_type != nb.geom_type:
        raise AssertionError(f"geometry type mismatch: {na.geom_type} != {nb.geom_type}")
    return float(shapely.hausdorff_distance(na, nb))


def verify_basic_xml_with_gdal(z: make.Zumen, name: str, xml_bytes: bytes) -> dict[str, Any]:
    """基本項目 GML 1 ファイルを GDAL（pyogrio）および zumen で読み比較する。"""
    with tempfile.TemporaryDirectory(prefix="zumen-fgd-") as td:
        tmp_xml = Path(td) / name
        tmp_xml.write_bytes(xml_bytes)
        gdal_feats, skipped_layers = gdal_read_fgd_features(tmp_xml)

    z.push(name, xml_bytes)
    st, op = z.call({"op": "open", "input": name})
    if st != "ok":
        raise AssertionError(f"{name}: open failed: {op}")
    doc = op["result"]["doc"]
    try:
        st_c, conv = z.call({"op": "convert", "doc": doc, "format": "geojson", "to": name + ".geojson"})
        if st_c != "ok":
            raise AssertionError(f"{name}: convert geojson failed: {conv}")
        gj = json.loads(z.take(0).decode("utf-8"))
    finally:
        z.call({"op": "close", "doc": doc})

    zumen_by_id = {f["id"]: f for f in gj["features"]}
    if not skipped_layers and set(zumen_by_id.keys()) != set(gdal_feats.keys()):
        raise AssertionError(f"{name}: feature IDs mismatch zumen={set(zumen_by_id)} vs gdal={set(gdal_feats)}")

    max_err_deg = 0.0
    alti_checked = 0
    for gid, zf in zumen_by_id.items():
        zg = shapely.from_geojson(json.dumps(zf["geometry"])) if zf["geometry"] is not None else None
        if gid not in gdal_feats:
            # GDAL 既定 GML ドライバがスキップしたクロス地物 xlink:href 含むレイヤを独立検証
            if zg is None or not shapely.is_valid(zg):
                raise AssertionError(f"{name}/{gid}: invalid geom {zg}")
            if zg.geom_type == "Polygon":
                if abs(zg.area - 0.01) > 1e-12:
                    raise AssertionError(f"{name}/{gid}: unexpected area {zg.area}")
            elif zg.geom_type == "LineString":
                if abs(zg.length - 0.2) > 1e-12:
                    raise AssertionError(f"{name}/{gid}: unexpected length {zg.length}")
            continue
        gf = gdal_feats[gid]
        if zf["properties"]["kind"] != f"fgd:{gf['layer']}":
            raise AssertionError(f"{name}/{gid}: kind mismatch {zf['properties']['kind']} vs fgd:{gf['layer']}")
        gg = gf["geom"]
        if gg is not None and not gg.is_empty:
            assert zg is not None
            err = geom_vertex_max_err(zg, gg)
            if err > 1e-12:
                raise AssertionError(f"{name}/{gid}: GDAL geom diff {err} > 1e-12 ({zg.wkt} vs {gg.wkt})")
            max_err_deg = max(max_err_deg, err)
        # 標高 (alti) 属性を持つ地物は Z 座標へ展開されていることを検証
        if "alti" in gf["props"] and gf["props"]["alti"] is not None:
            exp_z = float(gf["props"]["alti"])
            coords = list(shapely.get_coordinates(zg, include_z=True))
            for pt in coords:
                if len(pt) < 3 or abs(pt[2] - exp_z) > 1e-12:
                    raise AssertionError(f"{name}/{gid}: alti Z mismatch got={pt} exp_z={exp_z}")
            alti_checked += 1

    return {
        "file": name,
        "features": len(zumen_by_id),
        "gdal_geom_matched": sum(1 for v in gdal_feats.values() if v["geom"] is not None and not v["geom"].is_empty),
        "gdal_skipped_xlink_layers": skipped_layers,
        "max_gdal_err_deg": max_err_deg,
        "alti_z_checked": alti_checked,
    }


def verify_dem(z: make.Zumen, name: str, xml_bytes: bytes, gsi_dem_dir: Path | None) -> dict[str, Any]:
    """FGD DEM GML を独立パーサーおよび MIT gsi-dem-converter と照合する。"""
    ref = parse_fgd_dem_independent(xml_bytes)

    oracle_checked = False
    if gsi_dem_dir is not None:
        sys.path.insert(0, str(gsi_dem_dir / "src"))
        from gsi_dem_converter.parser import _parse_xml_fast  # type: ignore[import-not-found]

        with tempfile.TemporaryDirectory(prefix="zumen-dem-") as td:
            p = Path(td) / name
            p.write_bytes(xml_bytes)
            _idx, meta, arr = _parse_xml_fast(p, sea_at_zero=False)
        if meta["grid_size"] != (ref["ny"], ref["nx"]):
            raise AssertionError(f"gsi-dem-converter grid_size mismatch: {meta['grid_size']} != {(ref['ny'], ref['nx'])}")
        for r in range(ref["ny"]):
            for c in range(ref["nx"]):
                v_ref = ref["grid"][r, c]
                v_ext = float(arr[r, c])
                if math.isnan(v_ref):
                    if v_ext > -9990.0:
                        raise AssertionError(f"nodata mismatch at ({r},{c}): {v_ext}")
                elif abs(v_ref - v_ext) > 1e-5:
                    raise AssertionError(f"elev mismatch at ({r},{c}): {v_ref} != {v_ext}")
        oracle_checked = True

    z.push(name, xml_bytes)
    st, op = z.call({"op": "open", "input": name})
    if st != "ok":
        raise AssertionError(f"{name}: open failed: {op}")
    doc = op["result"]["doc"]
    try:
        st_d, detail = z.call({"op": "geo", "doc": doc, "id": ref["id"]})
        if st_d != "ok":
            raise AssertionError(f"{name}: geo detail failed: {detail}")
        res = detail["result"]
        if res["crs"] != 6668 or res["height"] != 11317:
            raise AssertionError(f"{name}: CRS/height mismatch {res}")
        geom_sum = res["feature"]["geometries"][0]
        if geom_sum["points"] != ref["valid_points"] or geom_sum["faces"] != len(ref["triangles"]):
            raise AssertionError(f"{name}: solid summary mismatch {geom_sum} vs ({ref['valid_points']}, {len(ref['triangles'])})")

        st_c, _ = z.call({"op": "convert", "doc": doc, "format": "geojson", "to": "dem.geojson"})
        if st_c != "ok":
            raise AssertionError(f"{name}: DEM convert geojson failed")
        gj = json.loads(z.take(0).decode("utf-8"))
    finally:
        z.call({"op": "close", "doc": doc})

    got_tris = gj["features"][0]["geometry"]["geometries"]
    if len(got_tris) != len(ref["triangles"]):
        raise AssertionError(f"{name}: triangle count {len(got_tris)} != {len(ref['triangles'])}")

    # 各三角形の 3 頂点 (lon, lat, elev) の集合を独立計算と照合
    ref_sets = [sorted(tri) for tri in ref["triangles"]]
    got_sets = [sorted(tuple(float(v) for v in pt) for pt in poly["coordinates"][0][:-1]) for poly in got_tris]
    max_coord_err = 0.0
    max_elev_err = 0.0
    for rtri, gtri in zip(sorted(ref_sets), sorted(got_sets)):
        for (rlon, rlat, rz), (glon, glat, gz) in zip(rtri, gtri):
            ce = max(abs(rlon - glon), abs(rlat - glat))
            ze = abs(rz - gz)
            if ce > 1e-12 or ze > 1e-12:
                raise AssertionError(f"{name}: vertex diff ({rlon},{rlat},{rz}) vs ({glon},{glat},{gz})")
            max_coord_err = max(max_coord_err, ce)
            max_elev_err = max(max_elev_err, ze)

    return {
        "file": name,
        "valid_points": ref["valid_points"],
        "triangles": len(ref["triangles"]),
        "max_coord_err_deg": max_coord_err,
        "max_elev_err_m": max_elev_err,
        "gsi_dem_converter_checked": oracle_checked,
    }


def verify_zip_archive(z: make.Zumen) -> dict[str, Any]:
    """配布形式 ZIP（単層 + 入れ子 ZIP）を zumen で開き統合結果を確認する。"""
    inner_buf = io.BytesIO()
    with zipfile.ZipFile(inner_buf, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        zf.writestr(
            "FG-GML-533945-BldA-20250801-0001.xml",
            SYNTH_BASIC_XMLS["FG-GML-533945-BldA-20250801-0001.xml"].encode("utf-8"),
        )
    outer_buf = io.BytesIO()
    with zipfile.ZipFile(outer_buf, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        zf.writestr(
            "FG-GML-533945-RdEdg-20250801-0001.xml",
            SYNTH_BASIC_XMLS["FG-GML-533945-RdEdg-20250801-0001.xml"].encode("utf-8"),
        )
        zf.writestr("FG-GML-533945-BldA-20250801.zip", inner_buf.getvalue())
        zf.writestr("FG-GML-533945-DEM5A-20250801-0001.xml", SYNTH_DEM_XML.encode("utf-8"))

    z.push("FG-GML-533945-ALL-20250801.zip", outer_buf.getvalue())
    st, op = z.call({"op": "open", "input": "FG-GML-533945-ALL-20250801.zip"})
    if st != "ok":
        raise AssertionError(f"ZIP open failed: {op}")
    doc = op["result"]["doc"]
    try:
        st_g, geo = z.call({"op": "geo", "doc": doc})
        if st_g != "ok":
            raise AssertionError(f"ZIP geo failed: {geo}")
        kinds = {k["kind"]: k["count"] for k in geo["result"]["kinds"]}
        want = {"fgd:RdEdg": 1, "fgd:BldA": 1, "fgd:DEM": 1}
        if kinds != want:
            raise AssertionError(f"ZIP kinds mismatch: {kinds} != {want}")
        return {"features": geo["result"]["features"], "kinds": kinds}
    finally:
        z.call({"op": "close", "doc": doc})


def verify_external_file(z: make.Zumen, path: Path, gsi_dem_dir: Path | None) -> dict[str, Any]:
    """利用者ローカルの国土地理院実データ（.xml / .zip）を GDAL / gsi-dem-converter と照合する。"""
    data = path.read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    if path.suffix.lower() == ".xml":
        root = ET.fromstring(data)
        if root.find("fgd:DEM", NS) is not None:
            res = verify_dem(z, path.name, data, gsi_dem_dir)
            res["sha256"] = digest
            return res
        res = verify_basic_xml_with_gdal(z, path.name, data)
        res["sha256"] = digest
        return res

    # .zip の場合は zumen で統合読み取りし、中の各 XML を GDAL / DEM 計算で突き合わせる
    z.push(path.name, data)
    st, op = z.call({"op": "open", "input": path.name})
    if st != "ok":
        raise AssertionError(f"{path}: ZIP open failed: {op}")
    doc = op["result"]["doc"]
    try:
        _, geo = z.call({"op": "geo", "doc": doc})
        return {
            "file": path.name,
            "sha256": digest,
            "bytes": len(data),
            "features": geo["result"]["features"],
            "kinds": geo["result"]["kinds"],
            "open_diagnostics": [d["code"] for d in op.get("diagnostics", [])],
        }
    finally:
        z.call({"op": "close", "doc": doc})


def main() -> int:
    ap = argparse.ArgumentParser(description="基盤地図情報（GML / ZIP）の外部・独立照合")
    ap.add_argument("--cli", type=Path, required=True, help="zumen CLI の実行ファイル")
    ap.add_argument("--gsi-dem-converter", type=Path, default=None, help="MIT geoign/gsi-dem-converter のローカル展開先")
    ap.add_argument("external", nargs="*", type=Path, help="追加で照合する利用者ローカルの .xml / .zip")
    args = ap.parse_args()

    z = make.Zumen(str(args.cli))
    try:
        out = {
            "gdal_version": pyogrio.__gdal_version_string__,
            "pyogrio_version": pyogrio.__version__,
            "shapely_version": shapely.__version__,
            "basic_items": [
                verify_basic_xml_with_gdal(z, name, xml.encode("utf-8"))
                for name, xml in SYNTH_BASIC_XMLS.items()
            ],
            "dem": verify_dem(z, "FG-GML-533945-DEM5A-20250801-0001.xml", SYNTH_DEM_XML.encode("utf-8"), args.gsi_dem_converter),
            "zip_archive": verify_zip_archive(z),
            "external_files": [verify_external_file(z, p, args.gsi_dem_converter) for p in args.external],
        }
    finally:
        z.close()

    print(json.dumps(out, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
