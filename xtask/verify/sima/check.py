"""SIMA（`.sim` および JPGIS 版 XML）の外部・独立照合キット（#955）。

次の 5 系統を `zumen serve --stdio` と突き合わせる:
1. `zumen` が書き出した `.sim` を MIT 実装 `KMR-zoar/sima2geojson.js`（`--sima2geojson`）で読み、
   `zumen` の GeoJSON 出力および `pyproj`（EPSG:6677 -> WGS 84）と全頂点を照合する。
2. MIT 実装 `fort-inc/shikichi-sima`（`--shikichi-sima`）が生成した Shift_JIS `.sim`（`G99,` を含む）を
   `zumen` と独立パーサー・`sima2geojson.js` で読み、診断 0 件と座標・画地の一致を確認する。
3. 路線データ（`F00`/`C01` 単曲線・`C02` クロソイド）を SciPy の独立数値積分と照合する。
4. 公式公開スキーマ `jsima102.xsd` + `jpsRoot.xsd` に適合する JPGIS 版 SIMA XML を
   `lxml.etree.XMLSchema`（`--xsd-cache`）で検証した上で `zumen` と独立 XML パーサーで照合する。
5. コマンド引数で渡した任意の利用者ローカル `.sim` / `.xml` を独立パーサー・外部ツールと照合する。
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import shutil
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path
from typing import Any

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import make  # noqa: E402

JSIMA_XSD_URL = "https://www.jsima.or.jp/JSIMASchema/201004/jsima102.xsd"
JSIMA_NS = "http://www.jsima.or.jp/JSIMASchema/201206"
JPS_NS = "http://www.gsi.go.jp/GIS/jpgis/standardSchemas2.1_2009-05"

# jsima102.xsd + jpsRoot.xsd の厳格な検証を通る JPGIS 版 SIMA XML 試料
VALID_JSIMA_XML = """<?xml version="1.0" encoding="UTF-8"?>
<GI xmlns="http://www.jsima.or.jp/JSIMASchema/201206"
    xmlns:jps="http://www.gsi.go.jp/GIS/jpgis/standardSchemas2.1_2009-05"
    xmlns:xlink="http://www.w3.org/1999/xlink"
    version="1.0" timeStamp="2026-11-28T00:00:00">
  <exchangeMetadata>
    <jps:datasetCitation>
      <jps:title>JSIMA Schema Validation Fixture</jps:title>
      <jps:date>
        <jps:date>2026-11-28</jps:date>
        <jps:dateType>001</jps:dateType>
      </jps:date>
    </jps:datasetCitation>
    <jps:encodingRule>
      <jps:encodingRuleCitation>
        <jps:title>JPGIS 2.1 XML Encoding Rule</jps:title>
        <jps:date>
          <jps:date>2009-05-01</jps:date>
          <jps:dateType>002</jps:dateType>
        </jps:date>
      </jps:encodingRuleCitation>
      <jps:toolName>zumen-verify</jps:toolName>
      <jps:toolVersion>1.0</jps:toolVersion>
    </jps:encodingRule>
  </exchangeMetadata>
  <dataset>
    <GenbaJoho id="gj1">
      <Name>JSIMA検証地区</Name>
      <CoordinateSystem>9</CoordinateSystem>
      <Crs>3</Crs>
    </GenbaJoho>
    <object>
      <jps:GM_Point id="pt1">
        <jps:position><jps:coordinate>-34000.0 -12500.0 15.5</jps:coordinate></jps:position>
      </jps:GM_Point>
      <jps:GM_Point id="pt2">
        <jps:position><jps:coordinate>-33980.0 -12500.0 15.5</jps:coordinate></jps:position>
      </jps:GM_Point>
      <jps:GM_Point id="pt3">
        <jps:position><jps:coordinate>-33980.0 -12470.0 15.5</jps:coordinate></jps:position>
      </jps:GM_Point>
      <jps:GM_Point id="pt4">
        <jps:position><jps:coordinate>-34000.0 -12470.0 15.5</jps:coordinate></jps:position>
      </jps:GM_Point>
      <jps:GM_Curve id="cv_outer">
        <jps:orientation>+</jps:orientation>
        <jps:primitive idref="cv_outer"/>
        <jps:segment>
          <jps:GM_LineString>
            <jps:interpolation>linear</jps:interpolation>
            <jps:controlPoint>
              <jps:column><jps:indirect><jps:point idref="pt1"/></jps:indirect></jps:column>
              <jps:column><jps:indirect><jps:point idref="pt2"/></jps:indirect></jps:column>
              <jps:column><jps:indirect><jps:point idref="pt3"/></jps:indirect></jps:column>
              <jps:column><jps:indirect><jps:point idref="pt4"/></jps:indirect></jps:column>
              <jps:column><jps:indirect><jps:point idref="pt1"/></jps:indirect></jps:column>
            </jps:controlPoint>
          </jps:GM_LineString>
        </jps:segment>
      </jps:GM_Curve>
      <jps:GM_Surface id="sf1">
        <jps:orientation>+</jps:orientation>
        <jps:primitive idref="sf1"/>
        <jps:patch>
          <jps:GM_Polygon>
            <jps:interpolation>planar</jps:interpolation>
            <jps:boundary>
              <jps:element idref="cv_outer"/>
              <jps:exterior id="ring1">
                <jps:orientation>+</jps:orientation>
                <jps:primitive idref="ring1"/>
                <jps:generator idref="cv_outer"/>
              </jps:exterior>
            </jps:boundary>
          </jps:GM_Polygon>
        </jps:patch>
      </jps:GM_Surface>
      <Sokuten id="sk1">
        <Number>1</Number>
        <Name>KBM1</Name>
        <Altitude>15.5</Altitude>
        <RefPoint idref="pt1"/>
      </Sokuten>
      <Kijyunten id="kj1">
        <Class>KJ12</Class>
        <RefSokuten idref="sk1"/>
      </Kijyunten>
      <Suijyunten id="sj1">
        <AveAltitude>15.512</AveAltitude>
        <Class>SJ11</Class>
        <RefSokuten idref="sk1"/>
      </Suijyunten>
      <Kakuchi id="kk1">
        <Number>100</Number>
        <Name>百番</Name>
        <RefSurface idref="sf1"/>
      </Kakuchi>
      <Chiban id="cb1">
        <Chimoku>3</Chimoku>
        <Area>600.0</Area>
        <Rotation>1</Rotation>
        <RefKakuchi idref="kk1"/>
      </Chiban>
      <KaihouKakuchi id="kh1">
        <Number>200</Number>
        <Name>水路中心</Name>
        <RefCurve idref="cv_outer"/>
      </KaihouKakuchi>
    </object>
  </dataset>
</GI>
"""


def parse_sim_independent(data: bytes) -> dict[str, Any]:
    """独立したカンマ区切り `.sim` パーサー（UTF-8 / Shift_JIS 自動判別）。"""
    raw = data[3:] if data.startswith(b"\xef\xbb\xbf") else data
    try:
        text = raw.decode("utf-8")
        encoding = "utf-8"
    except UnicodeDecodeError:
        text = raw.decode("cp932")
        encoding = "shift_jis"

    points: list[dict[str, Any]] = []
    by_key: dict[tuple[str, str], dict[str, Any]] = {}
    by_num: dict[str, dict[str, Any]] = {}
    parcels: list[dict[str, Any]] = []
    cur_parcel: dict[str, Any] | None = None
    header: dict[str, Any] = {}
    has_g99 = False

    for line in text.splitlines():
        line = line.strip()
        if not line:
            continue
        cols = [c.strip() for c in line.split(",")]
        tag = cols[0].upper()
        if tag == "G00":
            header = {"version": cols[1] if len(cols) > 1 else "", "site": cols[2] if len(cols) > 2 else ""}
        elif tag == "G99":
            has_g99 = True
            if cur_parcel is not None:
                parcels.append(cur_parcel)
                cur_parcel = None
        elif tag == "A01":
            pt = {
                "number": cols[1],
                "name": cols[2],
                "northing": float(cols[3]),
                "easting": float(cols[4]),
                "altitude": float(cols[5]) if len(cols) > 5 and cols[5] != "" else None,
            }
            points.append(pt)
            by_key[(pt["number"], pt["name"])] = pt
            by_num[pt["number"]] = pt
        elif tag == "D00":
            if cur_parcel is not None:
                parcels.append(cur_parcel)
            cur_parcel = {
                "number": cols[1] if len(cols) > 1 else "",
                "name": cols[2] if len(cols) > 2 else "",
                "closed": (cols[3] if len(cols) > 3 and cols[3] else "1") != "2",
                "points": [],
            }
        elif tag == "B01" and cur_parcel is not None:
            num = cols[1] if len(cols) > 1 else ""
            name = cols[2] if len(cols) > 2 else ""
            pt = by_key.get((num, name)) or by_num.get(num)
            if pt is not None:
                cur_parcel["points"].append(pt)
        elif tag == "D99":
            if cur_parcel is not None:
                parcels.append(cur_parcel)
                cur_parcel = None
    if cur_parcel is not None:
        parcels.append(cur_parcel)
    return {"encoding": encoding, "header": header, "points": points, "parcels": parcels, "has_g99": has_g99}


def run_sima2geojson(sima2geojson_dir: Path, sim_path: Path, epsg: int) -> dict[str, Any]:
    """外部 MIT 実装 sima2geojson.js を黒箱実行して出力 GeoJSON を返す。"""
    with tempfile.TemporaryDirectory(prefix="zumen-sima2gj-") as td:
        tmp = Path(td)
        local_sim = tmp / sim_path.name
        shutil.copy2(sim_path, local_sim)
        proc = subprocess.run(
            ["node", str((sima2geojson_dir / "index.js").resolve()), "-S", str(local_sim.resolve()), "-E", str(epsg)],
            cwd=str(tmp),
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            check=False,
        )
        if proc.returncode != 0:
            raise RuntimeError(f"sima2geojson.js failed ({proc.returncode}): {proc.stdout}\n{proc.stderr}")
        out = {}
        for gj in sorted(tmp.glob("*.geojson")):
            out[gj.name] = json.loads(gj.read_text(encoding="utf-8"))
        return out


def verify_write_with_sima2geojson(z: make.Zumen, sima2geojson_dir: Path | None) -> dict[str, Any]:
    """zumen が書き出した .sim を sima2geojson.js と pyproj で照合する。"""
    import pyproj

    sim_in = (
        "G00,01,VerifySite,EPSG:6677,\r\n"
        "A00,\r\n"
        "A01,1,P1,-34000.500,-12500.250,12.345,\r\n"
        "A01,2,P2,-33980.000,-12500.250,12.500,\r\n"
        "A01,3,P3,-33980.000,-12470.000,13.000,\r\n"
        "A01,4,P4,-34000.500,-12470.000,12.750,\r\n"
        "A99,\r\n"
        "D00,1,LOT1,1,\r\n"
        "B01,1,P1,\r\n"
        "B01,2,P2,\r\n"
        "B01,3,P3,\r\n"
        "B01,4,P4,\r\n"
        "D99,\r\n"
    ).encode("utf-8")
    z.push("write_src.sim", sim_in)
    st, op = z.call({"op": "open", "input": "write_src.sim"})
    if st != "ok" or op.get("diagnostics"):
        raise AssertionError(f"write_src open failed/diags: {op}")
    doc = op["result"]["doc"]
    try:
        st_w, _ = z.call({"op": "convert", "doc": doc, "format": "sima", "to": "written.sim"})
        if st_w != "ok":
            raise AssertionError("convert to sima failed")
        written_sim = z.take(0)

        st_g, _ = z.call({"op": "convert", "doc": doc, "format": "geojson", "to": "written.geojson"})
        if st_g != "ok":
            raise AssertionError("convert to geojson failed")
        zumen_gj = json.loads(z.take(0).decode("utf-8"))
    finally:
        z.call({"op": "close", "doc": doc})

    parsed = parse_sim_independent(written_sim)
    if len(parsed["points"]) != 4 or len(parsed["parcels"]) != 1:
        raise AssertionError(f"written .sim structure mismatch: {parsed}")

    # pyproj で EPSG:6677 -> WGS 84 (lon, lat) を独立計算し zumen GeoJSON と照合
    tr = pyproj.Transformer.from_crs("EPSG:6677", "EPSG:4326", always_xy=True)
    exp_lonlat = {}
    for pt in parsed["points"]:
        lon, lat = tr.transform(pt["easting"], pt["northing"])
        exp_lonlat[pt["name"]] = (lon, lat)

    zumen_pts = {}
    zumen_poly_ring = None
    for feat in zumen_gj["features"]:
        geom = feat["geometry"]
        if geom["type"] == "Point":
            name = feat["properties"]["name"]
            zumen_pts[name] = (geom["coordinates"][0], geom["coordinates"][1])
        elif geom["type"] == "Polygon":
            zumen_poly_ring = geom["coordinates"][0]

    max_pyproj_deg_err = 0.0
    for name, (elon, elat) in exp_lonlat.items():
        zlon, zlat = zumen_pts[name]
        err = max(abs(zlon - elon), abs(zlat - elat))
        if err > 1e-9:
            raise AssertionError(f"pyproj mismatch on {name}: zumen=({zlon},{zlat}) vs pyproj=({elon},{elat})")
        max_pyproj_deg_err = max(max_pyproj_deg_err, err)

    res: dict[str, Any] = {
        "written_bytes": len(written_sim),
        "points": len(parsed["points"]),
        "parcels": len(parsed["parcels"]),
        "max_pyproj_deg_err": max_pyproj_deg_err,
        "sima2geojson_checked": False,
    }

    if sima2geojson_dir is not None:
        with tempfile.TemporaryDirectory(prefix="zumen-simw-") as td:
            p = Path(td) / "written.sim"
            p.write_bytes(written_sim)
            ext_out = run_sima2geojson(sima2geojson_dir, p, 6677)
        # sima2geojson.js は 0_polygon.geojson (Polygon) と 1_point.geojson (Point) 等を出力
        ext_pts = {}
        ext_poly_rings = []
        for gj in ext_out.values():
            for feat in gj.get("features", []):
                g = feat["geometry"]
                if g["type"] == "Point":
                    ext_pts[feat["properties"]["name"]] = (g["coordinates"][0], g["coordinates"][1])
                elif g["type"] == "Polygon":
                    ext_poly_rings.append(g["coordinates"][0])
        if set(ext_pts.keys()) != set(zumen_pts.keys()) or not ext_poly_rings:
            raise AssertionError(f"sima2geojson output mismatch: pts={ext_pts}, polys={len(ext_poly_rings)}")
        max_ext_deg_err = 0.0
        for name, (zlon, zlat) in zumen_pts.items():
            elon, elat = ext_pts[name]
            err = max(abs(zlon - elon), abs(zlat - elat))
            if err > 1e-8:
                raise AssertionError(f"sima2geojson point diff on {name}: {err}")
            max_ext_deg_err = max(max_ext_deg_err, err)
        # ポリゴン頂点集合の一致確認（向き・始点順の差を許容し全頂点が一致すること）
        ext_ring = ext_poly_rings[0][:-1]
        z_ring = zumen_poly_ring[:-1]
        if len(ext_ring) != len(z_ring):
            raise AssertionError(f"polygon ring vertex count mismatch: {len(ext_ring)} != {len(z_ring)}")
        for z_pt in z_ring:
            zx, zy = z_pt[0], z_pt[1]
            best = min(max(abs(zx - e_pt[0]), abs(zy - e_pt[1])) for e_pt in ext_ring)
            if best > 1e-8:
                raise AssertionError(f"polygon vertex mismatch vs sima2geojson: {best}")
            max_ext_deg_err = max(max_ext_deg_err, best)
        res["sima2geojson_checked"] = True
        res["max_sima2geojson_deg_err"] = max_ext_deg_err
    return res


def verify_shikichi_sima_read(
    z: make.Zumen, shikichi_dir: Path | None, sima2geojson_dir: Path | None
) -> dict[str, Any]:
    """外部 MIT 実装 fort-inc/shikichi-sima が生成した Shift_JIS `.sim`（G99 を含む）を読む。"""
    if shikichi_dir is None:
        return {"skipped": True, "reason": "--shikichi-sima not provided"}
    scripts_dir = shikichi_dir / "plugins" / "shikichi-sima" / "scripts"
    sys.path.insert(0, str(scripts_dir))
    import sima_gen  # type: ignore[import-not-found]

    sample_data = {
        "genba": "架空の試験敷地",
        "chiban": [
            {
                "name": "1号地",
                "points": [
                    ["K1", -34000.0, -12500.0],
                    ["K2", -33980.0, -12500.0],
                    ["K3", -33980.0, -12480.0],
                    ["K4", -34000.0, -12480.0],
                ],
            },
            {
                "name": "道路1",
                "points": [
                    ["K2", -33980.0, -12500.0],
                    ["R1", -33975.0, -12500.0],
                    ["R2", -33975.0, -12480.0],
                    ["K3", -33980.0, -12480.0],
                ],
            },
        ],
    }
    sima_text, _warnings = sima_gen.build(sima_gen.normalize(sample_data))
    sjis_bytes = sima_text.encode("cp932")
    parsed = parse_sim_independent(sjis_bytes)
    if not parsed["has_g99"]:
        raise AssertionError("shikichi-sima の出力に G99 がありません")

    z.push("shikichi.sim", sjis_bytes)
    st, op = z.call({"op": "open", "input": "shikichi.sim"})
    if st != "ok":
        raise AssertionError(f"shikichi.sim open failed: {op}")
    # G99 対応により open 診断が 0 件であることを厳格に検証
    if op.get("diagnostics"):
        raise AssertionError(f"shikichi.sim に予期しない open 診断: {op['diagnostics']}")
    doc = op["result"]["doc"]
    try:
        st_c, cv = z.call({"op": "civil", "doc": doc, "details": True})
        if st_c != "ok":
            raise AssertionError(f"shikichi.sim civil failed: {cv}")
        # G99 対応により sima.record.unsupported が出ないことを検証
        cv_unsupported = [d for d in cv.get("diagnostics", []) if d["code"] == "sima.record.unsupported"]
        if cv_unsupported:
            raise AssertionError(f"shikichi.sim civil に sima.record.unsupported が残っています: {cv_unsupported}")
        got_pts = cv["result"]["details"]["point_sets"][0]["points"]
        if len(got_pts) != len(parsed["points"]):
            raise AssertionError(f"point count mismatch: {len(got_pts)} != {len(parsed['points'])}")
        for gp, ep in zip(got_pts, parsed["points"]):
            if gp["name"] != ep["name"]:
                raise AssertionError(f"point name mismatch: {gp['name']} != {ep['name']}")
            if abs(gp["northing"] - ep["northing"]) > 1e-9 or abs(gp["easting"] - ep["easting"]) > 1e-9:
                raise AssertionError(f"point coord mismatch: {gp} vs {ep}")

        st_d, dr = z.call({"op": "drawing", "doc": doc})
        if st_d != "ok":
            raise AssertionError(f"shikichi.sim drawing failed: {dr}")
        if dr.get("diagnostics"):
            raise AssertionError(f"shikichi.sim drawing に予期しない診断: {dr['diagnostics']}")
        els = dr["result"]["spaces"][0]["elements"]
        if (
            els["points"] != len(parsed["points"])
            or els["texts"] != len(parsed["points"])
            or els["polylines"] != len(parsed["parcels"])
        ):
            raise AssertionError(f"drawing element counts mismatch: {els}")
    finally:
        z.call({"op": "close", "doc": doc})

    ext_checked = False
    if sima2geojson_dir is not None:
        with tempfile.TemporaryDirectory(prefix="zumen-shikichi-") as td:
            p = Path(td) / "shikichi.sim"
            p.write_bytes(sjis_bytes)
            ext_out = run_sima2geojson(sima2geojson_dir, p, 6677)
        ext_polys = sum(
            1 for gj in ext_out.values() for f in gj.get("features", []) if f["geometry"]["type"] == "Polygon"
        )
        ext_pts = sum(
            1 for gj in ext_out.values() for f in gj.get("features", []) if f["geometry"]["type"] == "Point"
        )
        if ext_polys != len(parsed["parcels"]) or ext_pts != len(parsed["points"]):
            raise AssertionError(f"sima2geojson count mismatch on shikichi.sim: polys={ext_polys}, pts={ext_pts}")
        ext_checked = True

    return {
        "encoding": parsed["encoding"],
        "bytes": len(sjis_bytes),
        "has_g99": parsed["has_g99"],
        "open_diagnostics": 0,
        "points": len(parsed["points"]),
        "parcels": len(parsed["parcels"]),
        "sima2geojson_cross_checked": ext_checked,
    }


def verify_route_clothoid_and_arc(z: make.Zumen) -> dict[str, Any]:
    """SIMA 路線（直線 + C01 円弧 + C02 クロソイド）の座標を SciPy 数値積分と独立照合する。"""
    from scipy import integrate

    # 直線 100 m (北向き): (0, 0) -> (100, 0)
    # クロソイド A=100, L=50, R: INF -> +200 (右回り):
    a_param = 100.0
    l_cl = 50.0
    r_arc = 200.0

    def theta_cl(s: float) -> float:
        return (s * s) / (2.0 * a_param * a_param)

    dn_cl, _ = integrate.quad(lambda s: math.cos(theta_cl(s)), 0.0, l_cl, epsabs=1e-12, epsrel=1e-12)
    de_cl, _ = integrate.quad(lambda s: math.sin(theta_cl(s)), 0.0, l_cl, epsabs=1e-12, epsrel=1e-12)
    n1, e1 = 100.0 + dn_cl, de_cl
    dir1 = theta_cl(l_cl)

    # 単曲線 R=+200, L=40 (右回り)
    l_arc = 40.0
    cn = n1 - r_arc * math.sin(dir1)
    ce = e1 + r_arc * math.cos(dir1)
    dir2 = dir1 + l_arc / r_arc
    n2 = cn + r_arc * math.sin(dir2)
    e2 = ce - r_arc * math.cos(dir2)

    sim_route = (
        "G00,01,RouteVerify,EPSG:6677,\r\n"
        "A00,\r\n"
        "A01,1,BP,0.000000,0.000000,0.000,\r\n"
        "A01,2,KA1,100.000000,0.000000,0.000,\r\n"
        f"A01,3,KE1,{n1:.10f},{e1:.10f},0.000,\r\n"
        f"A01,4,EP,{n2:.10f},{e2:.10f},0.000,\r\n"
        "A99,\r\n"
        "F00,1,ROUTE1,0,\r\n"
        "C00,\r\n"
        "B01,1,BP,\r\n"
        "B01,2,KA1,\r\n"
        "C99,\r\n"
        "C00,\r\n"
        f"C02,{a_param},{l_cl},,{r_arc},\r\n"
        "B01,2,KA1,\r\n"
        "B01,3,KE1,\r\n"
        "C99,\r\n"
        "C00,\r\n"
        f"C01,{r_arc},\r\n"
        "B01,3,KE1,\r\n"
        "B01,4,EP,\r\n"
        "C99,\r\n"
        "F99,\r\n"
        "G99,\r\n"
    ).encode("utf-8")

    z.push("route.sim", sim_route)
    st, op = z.call({"op": "open", "input": "route.sim"})
    if st != "ok" or op.get("diagnostics"):
        raise AssertionError(f"route.sim open failed/diags: {op}")
    doc = op["result"]["doc"]
    try:
        st_c, cv = z.call({"op": "civil", "doc": doc, "distances": [0.0, 100.0, 125.0, 150.0, 170.0, 190.0]})
        if st_c != "ok":
            raise AssertionError(f"route.sim civil failed: {cv}")
        # 中間点の独立期待値
        dn_mid, _ = integrate.quad(lambda s: math.cos(theta_cl(s)), 0.0, 25.0, epsabs=1e-12, epsrel=1e-12)
        de_mid, _ = integrate.quad(lambda s: math.sin(theta_cl(s)), 0.0, 25.0, epsabs=1e-12, epsrel=1e-12)
        dir_amid = dir1 + 20.0 / r_arc
        n_amid = cn + r_arc * math.sin(dir_amid)
        e_amid = ce - r_arc * math.cos(dir_amid)
        expected = [
            (0.0, 0.0),
            (100.0, 0.0),
            (100.0 + dn_mid, de_mid),
            (n1, e1),
            (n_amid, e_amid),
            (n2, e2),
        ]
        max_err = 0.0
        for pos, (en, ee) in zip(cv["result"]["positions"], expected):
            err = math.hypot(pos["northing"] - en, pos["easting"] - ee)
            if err > 1e-6:
                raise AssertionError(f"route d={pos['distance']}: err={err} > 1e-6")
            max_err = max(max_err, err)
        return {"route_length": 190.0, "points_checked": len(expected), "max_scipy_err_m": max_err}
    finally:
        z.call({"op": "close", "doc": doc})


def load_jsima_schema(xsd_cache: Path):
    """公式 jsima102.xsd + jpsRoot.xsd をキャッシュディレクトリへ取得して lxml XMLSchema を返す。"""
    import lxml.etree as LET

    xsd_cache.mkdir(parents=True, exist_ok=True)
    visited: set[str] = set()

    def fetch(url: str) -> Path:
        name = url.rsplit("/", 1)[-1]
        dest = xsd_cache / name
        if url in visited:
            return dest
        visited.add(url)
        if not dest.exists():
            subprocess.run(["curl.exe", "-fsSL", "-o", str(dest), url], check=True)
        doc = LET.parse(str(dest))
        base = url.rsplit("/", 1)[0] + "/"
        for el in doc.getroot():
            if isinstance(el.tag, str) and (el.tag.endswith("}import") or el.tag.endswith("}include")):
                loc = el.attrib.get("schemaLocation")
                if loc:
                    fetch(loc if loc.startswith("http") else base + loc)
        return dest

    main_xsd = fetch(JSIMA_XSD_URL)

    class LocalResolver(LET.Resolver):
        def resolve(self, url, _id, context):
            cand = xsd_cache / url.rsplit("/", 1)[-1]
            return self.resolve_filename(str(cand), context) if cand.exists() else None

    parser = LET.XMLParser()
    parser.resolvers.add(LocalResolver())
    return LET.XMLSchema(LET.parse(str(main_xsd), parser))


def verify_jpgis_xml(z: make.Zumen, xsd_cache: Path | None) -> dict[str, Any]:
    """公式 jsima102.xsd 検証 + zumen の JPGIS 版 SIMA XML 読み取り独立照合。"""
    import pyproj

    xml_bytes = VALID_JSIMA_XML.encode("utf-8")
    xsd_valid = None
    if xsd_cache is not None:
        import lxml.etree as LET

        schema = load_jsima_schema(xsd_cache)
        doc_xml = LET.fromstring(xml_bytes)
        if not schema.validate(doc_xml):
            errs = "\n".join(str(e) for e in list(schema.error_log)[:10])
            raise AssertionError(f"jsima102.xsd validation failed:\n{errs}")
        xsd_valid = True

    z.push("valid_jsima.xml", xml_bytes)
    st, op = z.call({"op": "open", "input": "valid_jsima.xml"})
    if st != "ok" or op.get("diagnostics"):
        raise AssertionError(f"valid_jsima.xml open failed/diags: {op}")
    doc = op["result"]["doc"]
    try:
        st_g, gj_res = z.call({"op": "convert", "doc": doc, "format": "geojson", "to": "jsima.geojson"})
        if st_g != "ok":
            raise AssertionError(f"valid_jsima.xml convert geojson failed: {gj_res}")
        gj = json.loads(z.take(0).decode("utf-8"))
    finally:
        z.call({"op": "close", "doc": doc})

    kinds = sorted(f["properties"]["kind"] for f in gj["features"])
    expected_kinds = sorted(
        ["sima:Sokuten", "sima:Kijyunten", "sima:Suijyunten", "sima:Kakuchi", "sima:Chiban", "sima:KaihouKakuchi"]
    )
    if kinds != expected_kinds:
        raise AssertionError(f"JPGIS XML feature kinds mismatch: {kinds} != {expected_kinds}")

    # pyproj で pt1 (-34000, -12500) の経緯度を独立照合
    tr = pyproj.Transformer.from_crs("EPSG:6677", "EPSG:4326", always_xy=True)
    exp_lon, exp_lat = tr.transform(-12500.0, -34000.0)
    max_err = 0.0
    for f in gj["features"]:
        if f["properties"]["kind"] in ("sima:Sokuten", "sima:Kijyunten", "sima:Suijyunten"):
            lon, lat = f["geometry"]["coordinates"][:2]
            err = max(abs(lon - exp_lon), abs(lat - exp_lat))
            if err > 1e-9:
                raise AssertionError(f"JPGIS XML coord err {err} on {f['properties']['kind']}")
            max_err = max(max_err, err)
    return {
        "xsd_validated": xsd_valid,
        "features": len(gj["features"]),
        "kinds": kinds,
        "max_pyproj_deg_err": max_err,
    }


def verify_external_file(
    z: make.Zumen, path: Path, xsd_cache: Path | None, sima2geojson_dir: Path | None, epsg: int | None
) -> dict[str, Any]:
    """利用者ローカル等の任意 `.sim` / `.xml` を独立照合する。"""
    data = path.read_bytes()
    z.push(path.name, data)
    st, op = z.call({"op": "open", "input": path.name})
    if st != "ok":
        raise AssertionError(f"{path}: open failed: {op}")
    doc = op["result"]["doc"]
    try:
        is_xml = data.lstrip().startswith(b"<")
        if is_xml:
            xsd_ok = None
            if xsd_cache is not None:
                import lxml.etree as LET

                schema = load_jsima_schema(xsd_cache)
                xsd_ok = schema.validate(LET.fromstring(data))
            _, geo = z.call({"op": "geo", "doc": doc})
            return {
                "file": path.name,
                "sha256": hashlib.sha256(data).hexdigest(),
                "kind": "xml",
                "xsd_valid": xsd_ok,
                "open_diagnostics": [d["code"] for d in op.get("diagnostics", [])],
                "geo": geo.get("result"),
            }
        parsed = parse_sim_independent(data)
        _, cv = z.call({"op": "civil", "doc": doc, "details": True})
        got_pts = sum(len(ps["points"]) for ps in cv["result"]["details"].get("point_sets", []))
        if got_pts != len(parsed["points"]):
            raise AssertionError(f"{path}: point count {got_pts} != {len(parsed['points'])}")
        ext_pts = None
        if sima2geojson_dir is not None and epsg is not None:
            ext_out = run_sima2geojson(sima2geojson_dir, path, epsg)
            ext_pts = sum(
                1 for gj in ext_out.values() for f in gj.get("features", []) if f["geometry"]["type"] == "Point"
            )
            if ext_pts != len(parsed["points"]):
                raise AssertionError(f"{path}: sima2geojson point count {ext_pts} != {len(parsed['points'])}")
        return {
            "file": path.name,
            "sha256": hashlib.sha256(data).hexdigest(),
            "kind": "sim",
            "encoding": parsed["encoding"],
            "points": len(parsed["points"]),
            "parcels": len(parsed["parcels"]),
            "sima2geojson_points": ext_pts,
            "open_diagnostics": [d["code"] for d in op.get("diagnostics", [])],
        }
    finally:
        z.call({"op": "close", "doc": doc})


def main() -> int:
    ap = argparse.ArgumentParser(description="SIMA（.sim / JPGIS XML）の外部・独立照合")
    ap.add_argument("--cli", type=Path, required=True, help="zumen CLI の実行ファイル")
    ap.add_argument("--sima2geojson", type=Path, default=None, help="MIT KMR-zoar/sima2geojson.js のローカル展開先")
    ap.add_argument("--shikichi-sima", type=Path, default=None, help="MIT fort-inc/shikichi-sima のローカル展開先")
    ap.add_argument("--xsd-cache", type=Path, default=None, help="公式 jsima102.xsd の一時キャッシュ先（リポジトリ外）")
    ap.add_argument("--epsg", type=int, default=None, help="追加外部 .sim を sima2geojson.js で照合する EPSG 番号")
    ap.add_argument("external", nargs="*", type=Path, help="追加で照合する外部 .sim / .xml ファイル")
    args = ap.parse_args()

    z = make.Zumen(str(args.cli))
    try:
        out = {
            "write_roundtrip": verify_write_with_sima2geojson(z, args.sima2geojson),
            "shikichi_sima_read": verify_shikichi_sima_read(z, args.shikichi_sima, args.sima2geojson),
            "route_clothoid_and_arc": verify_route_clothoid_and_arc(z),
            "jpgis_xml": verify_jpgis_xml(z, args.xsd_cache),
            "external_files": [
                verify_external_file(z, p, args.xsd_cache, args.sima2geojson, args.epsg) for p in args.external
            ],
        }
    finally:
        z.close()

    print(json.dumps(out, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
