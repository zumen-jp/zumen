"""J-LandXML / LandXML 1.2 の独立照合キット（平面線形・緩和曲線・縦断・片勾配・横断・Roadways・座標点・TIN）。

`samples/landxml/` の Apache-2.0 公開サンプル、J-LandXML 固有要素（片勾配・fhOffset・Roadways）の
解析照合、およびコマンド引数で渡した外部公開原本（農林水産省 `01_hojo-seichi.xml`・`02_douro-keihan.xml`
や利用者ローカルファイル）を、独立した XML 解析・数値積分（SciPy）と `zumen serve --stdio` で突き合わせる。
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import sys
import xml.etree.ElementTree as ET
from pathlib import Path
from typing import Any

from scipy import integrate

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE.parent))
import make  # noqa: E402

NS = {"lx": "http://www.landxml.org/schema/LandXML-1.2"}
DEFAULT_SAMPLES = ROOT / "samples" / "landxml"

# J-LandXML 固有要素（片勾配すりつけ・SlopeList・fhOffset・Roadways・differTP）の解析照合入力
JLANDXML_ANALYTICAL_CASES: dict[str, str] = {
    "superelevation_basic_and_roadway": """<?xml version="1.0" encoding="UTF-8"?>
<LandXML xmlns="http://www.landxml.org/schema/LandXML-1.2" version="1.2" date="2026-11-28" time="00:00:00">
  <Project name="JLandXMLVerify"><Feature><Property label="applicationCriterion" value="MlitLandXmlVer.1.8"/></Feature></Project>
  <Units><Metric areaUnit="squareMeter" linearUnit="meter" volumeUnit="cubicMeter" temperatureUnit="celsius" pressureUnit="HPA"/></Units>
  <CoordinateSystem horizontalDatum="JGD2024" verticalDatum="A.P" horizontalCoordinateSystemName="9(X,Y)">
    <Feature name="HeightRef"><Property label="differTP" value="-1.1344"/></Feature>
  </CoordinateSystem>
  <CgPoints name="ControlPnts">
    <CgPoint name="T1">100.0 200.0 15.25</CgPoint>
    <CgPoint name="T2">200.0 200.0</CgPoint>
  </CgPoints>
  <Alignments name="道路">
    <Alignment name="本線A" length="200" staStart="100">
      <CoordGeom>
        <Line length="200"><Start>100 200</Start><End>300 200</End></Line>
      </CoordGeom>
      <AlignPIs>
        <AlignPI><PI name="BP">100 200</PI></AlignPI>
        <AlignPI><PI name="EP">300 200</PI></AlignPI>
      </AlignPIs>
      <Profile name="縦断">
        <ProfAlign name="計画縦断A">
          <PVI>100 10</PVI>
          <ParaCurve length="40">200 12</ParaCurve>
          <PVI>300 11</PVI>
        </ProfAlign>
        <ProfSurf name="地盤縦断"><PntList2D>100 9.5 300 10.5</PntList2D></ProfSurf>
      </Profile>
      <CrossSects name="横断">
        <Feature name="CrossSectProfile"><Property label="profAlignRefs" value="計画縦断A"/></Feature>
        <CrossSect sta="200" name="No.5+0.000">
          <DesignCrossSectSurf name="Carriageway" side="right" desc="道路面">
            <CrossSectPnt>0 0.0</CrossSectPnt>
            <CrossSectPnt>3.5 -0.07</CrossSectPnt>
            <Feature><Property label="heightType" value="fhOffset"/></Feature>
          </DesignCrossSectSurf>
          <CrossSectSurf name="ExistingGround"><PntList2D>-5 9.8 0 10.0 5 10.2</PntList2D></CrossSectSurf>
        </CrossSect>
      </CrossSects>
      <Feature name="SuperelevationConfig">
        <Property label="normalCrown" value="2.0"/>
        <Property label="singleLaneRoad" value="false"/>
        <Property label="useSlopeList" value="false"/>
      </Feature>
      <Superelevation>
        <BeginRunoutSta>120</BeginRunoutSta>
        <BeginRunoffSta>140</BeginRunoffSta>
        <FullSuperSta>180</FullSuperSta>
        <RunoffSta>220</RunoffSta>
        <StartofRunoutSta>260</StartofRunoutSta>
        <EndofRunoutSta>280</EndofRunoutSta>
        <FullSuperelev>4.0</FullSuperelev>
      </Superelevation>
      <Feature name="Interval"><Property label="main" value="20"/></Feature>
    </Alignment>
  </Alignments>
  <Roadways>
    <Roadway name="設計条件A" alignmentRefs="本線A" staStart="100" staEnd="300">
      <Speeds>
        <DesignSpeed speed="60" staStart="100" staEnd="300"/>
      </Speeds>
    </Roadway>
  </Roadways>
</LandXML>
""",
    "superelevation_slope_list": """<?xml version="1.0" encoding="UTF-8"?>
<LandXML xmlns="http://www.landxml.org/schema/LandXML-1.2" version="1.2" date="2026-11-28" time="00:00:00">
  <Units><Metric areaUnit="squareMeter" linearUnit="meter" volumeUnit="cubicMeter" temperatureUnit="celsius" pressureUnit="HPA"/></Units>
  <Alignments>
    <Alignment name="任意勾配" length="100" staStart="0">
      <CoordGeom>
        <Line length="100"><Start>0 0</Start><End>100 0</End></Line>
      </CoordGeom>
      <Feature name="SuperelevationConfig">
        <Property label="normalCrown" value="2.0"/>
        <Property label="singleLaneRoad" value="false"/>
        <Property label="useSlopeList" value="true"/>
      </Feature>
      <Feature name="SlopeList">
        <Property label="slopeValue" value="0 -2.0 2.0"/>
        <Property label="slopeValue" value="40 0.0 2.0"/>
        <Property label="slopeValue" value="100 4.0 4.0"/>
      </Feature>
    </Alignment>
  </Alignments>
</LandXML>
""",
}


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def parse_floats(text: str | None) -> list[float]:
    if not text:
        return []
    return [float(tok) for tok in text.split()]


def azimuth(n0: float, e0: float, n1: float, e1: float) -> float:
    """北向き 0・時計回り正の方向角（rad）。"""
    return math.atan2(e1 - e0, n1 - n0)


def parse_radius(raw: str | None, rot: str) -> float | None:
    if raw is None:
        raise ValueError("radius がありません")
    t = raw.strip()
    if t in ("INF", "inf", "Infinity"):
        return None
    r = float(t)
    if not math.isfinite(r) or r <= 0.0:
        raise ValueError(f"不正な半径: {raw!r}")
    return r if rot == "cw" else -r


def spiral_curvature_fn(spi_type: str, k0: float, k1: float, length: float):
    """緩和曲線の弧長 s に対する曲率 κ(s) を返す。"""
    dk = k1 - k0
    if spi_type == "clothoid":
        return lambda s: k0 + dk * (s / length)
    if spi_type == "bloss":
        return lambda s: k0 + dk * (3.0 * (s / length) ** 2 - 2.0 * (s / length) ** 3)
    if spi_type == "cosine":
        return lambda s: k0 + dk * 0.5 * (1.0 - math.cos(math.pi * s / length))
    return None


def integrate_spiral(
    n0: float,
    e0: float,
    dir0: float,
    length: float,
    r0: float | None,
    r1: float | None,
    spi_type: str,
    s_eval: float,
) -> tuple[float, float, float]:
    """SciPy 数値積分で緩和曲線の点 (northing, easting, direction) を求める。"""
    k0 = 0.0 if r0 is None else 1.0 / r0
    k1 = 0.0 if r1 is None else 1.0 / r1
    kappa = spiral_curvature_fn(spi_type, k0, k1, length)
    if kappa is None:
        raise ValueError(f"未対応の緩和曲線種別: {spi_type}")

    def theta(s: float) -> float:
        u = s / length
        dk = k1 - k0
        if spi_type == "clothoid":
            return dir0 + k0 * s + dk * length * 0.5 * u * u
        if spi_type == "bloss":
            return dir0 + k0 * s + dk * length * (u**3 - 0.5 * u**4)
        if spi_type == "cosine":
            return dir0 + k0 * s + dk * 0.5 * (s - (length / math.pi) * math.sin(math.pi * u))
        raise ValueError(spi_type)

    if s_eval == 0.0:
        return n0, e0, dir0
    dn, _ = integrate.quad(lambda s: math.cos(theta(s)), 0.0, s_eval, epsabs=1e-12, epsrel=1e-12)
    de, _ = integrate.quad(lambda s: math.sin(theta(s)), 0.0, s_eval, epsabs=1e-12, epsrel=1e-12)
    return n0 + dn, e0 + de, theta(s_eval)


def eval_horizontal_xml(al_el: ET.Element) -> list[dict[str, Any]]:
    """XML の CoordGeom を独立解析し、各区間の解析評価関数を組み立てる。"""
    cg = al_el.find("lx:CoordGeom", NS)
    if cg is None:
        return []
    segs: list[dict[str, Any]] = []
    cum = 0.0
    prev_dir: float | None = None
    for child in cg:
        tag = child.tag.split("}")[-1]
        if tag == "Line":
            s_pt = parse_floats(child.findtext("lx:Start", default="", namespaces=NS))
            e_pt = parse_floats(child.findtext("lx:End", default="", namespaces=NS))
            n0, e0 = s_pt[0], s_pt[1]
            n1, e1 = e_pt[0], e_pt[1]
            length = float(child.attrib["length"]) if "length" in child.attrib else math.hypot(n1 - n0, e1 - e0)
            d = azimuth(n0, e0, n1, e1)
            segs.append(
                {
                    "tag": "Line",
                    "s0": cum,
                    "s1": cum + length,
                    "length": length,
                    "n0": n0,
                    "e0": e0,
                    "dir0": d,
                    "xml_end": (n1, e1),
                    "eval": lambda u, n0=n0, e0=e0, d=d: (n0 + u * math.cos(d), e0 + u * math.sin(d), d),
                }
            )
            cum += length
            prev_dir = d
        elif tag == "Curve":
            rot = child.attrib["rot"].strip()
            s_pt = parse_floats(child.findtext("lx:Start", default="", namespaces=NS))
            c_pt = parse_floats(child.findtext("lx:Center", default="", namespaces=NS))
            e_pt = parse_floats(child.findtext("lx:End", default="", namespaces=NS))
            n0, e0 = s_pt[0], s_pt[1]
            nc, ec = c_pt[0], c_pt[1]
            n1, e1 = e_pt[0], e_pt[1]
            r_abs = float(child.attrib["radius"]) if "radius" in child.attrib else math.hypot(n0 - nc, e0 - ec)
            right = rot == "cw"
            r_signed = r_abs if right else -r_abs
            toward = azimuth(n0, e0, nc, ec)
            dir0 = toward - math.pi / 2.0 if right else toward + math.pi / 2.0
            if "length" in child.attrib:
                length = float(child.attrib["length"])
            else:
                turn = azimuth(nc, ec, n1, e1) - azimuth(nc, ec, n0, e0)
                if not right:
                    turn = -turn
                length = r_abs * ((turn + 4.0 * math.pi) % (2.0 * math.pi))

            def eval_arc(u: float, n0=n0, e0=e0, dir0=dir0, r_signed=r_signed):
                d_theta = u / r_signed
                # 中心は (n0 - r*sin(dir0), e0 + r*cos(dir0))
                cn = n0 - r_signed * math.sin(dir0)
                ce = e0 + r_signed * math.cos(dir0)
                th = dir0 + d_theta
                return cn + r_signed * math.sin(th), ce - r_signed * math.cos(th), th

            segs.append(
                {
                    "tag": "Curve",
                    "s0": cum,
                    "s1": cum + length,
                    "length": length,
                    "n0": n0,
                    "e0": e0,
                    "dir0": dir0,
                    "xml_end": (n1, e1),
                    "eval": eval_arc,
                }
            )
            cum += length
            _, _, prev_dir = eval_arc(length)
        elif tag == "Spiral":
            rot = child.attrib["rot"].strip()
            spi_type = child.attrib.get("spiType", "").strip()
            s_pt = parse_floats(child.findtext("lx:Start", default="", namespaces=NS))
            pi_el = child.find("lx:PI", NS)
            e_el = child.find("lx:End", NS)
            n0, e0 = s_pt[0], s_pt[1]
            length = float(child.attrib["length"])
            r0 = parse_radius(child.attrib.get("radiusStart"), rot)
            r1 = parse_radius(child.attrib.get("radiusEnd"), rot)
            if pi_el is not None and pi_el.text:
                pi_pt = parse_floats(pi_el.text)
                dir0 = azimuth(n0, e0, pi_pt[0], pi_pt[1])
            elif prev_dir is not None:
                dir0 = prev_dir
            else:
                raise ValueError("Spiral に PI も前区間向きもありません")
            xml_end = tuple(parse_floats(e_el.text)[:2]) if e_el is not None and e_el.text else None
            if spiral_curvature_fn(spi_type, 0.0, 0.0, length) is not None:
                ev = lambda u, n0=n0, e0=e0, dir0=dir0, length=length, r0=r0, r1=r1, spi_type=spi_type: integrate_spiral(
                    n0, e0, dir0, length, r0, r1, spi_type, u
                )
                _, _, prev_dir = ev(length)
            else:
                ev = None
            segs.append(
                {
                    "tag": "Spiral",
                    "spi_type": spi_type,
                    "s0": cum,
                    "s1": cum + length,
                    "length": length,
                    "n0": n0,
                    "e0": e0,
                    "dir0": dir0,
                    "xml_end": xml_end,
                    "eval": ev,
                }
            )
            cum += length
    return segs


def eval_vertical_xml(prof_align: ET.Element, sta_start: float):
    """XML の ProfAlign（PVI / ParaCurve）から内部測点ベースの縦断評価関数を作る。"""
    pts: list[tuple[float, float, float]] = []
    for child in prof_align:
        tag = child.tag.split("}")[-1]
        if tag == "PVI":
            vals = parse_floats(child.text)
            pts.append((vals[0] - sta_start, vals[1], 0.0))
        elif tag == "ParaCurve":
            vals = parse_floats(child.text)
            pts.append((vals[0] - sta_start, vals[1], float(child.attrib["length"])))
        else:
            return None  # UnsymParaCurve / CircCurve は未対応

    if len(pts) < 2:
        return None
    # PVI と対称 2 次放物線の区間を構築
    segs: list[tuple[float, float, float, float, float]] = []
    # (d_start, d_end, h_start, g_start, g_end)
    n = len(pts)
    grades = []
    for i in range(n - 1):
        d0, h0, _ = pts[i]
        d1, h1, _ = pts[i + 1]
        if d1 <= d0:
            return None
        grades.append((h1 - h0) / (d1 - d0))

    prev_end_d = pts[0][0]
    prev_end_h = pts[0][1]
    for i in range(1, n - 1):
        d_pvi, h_pvi, curve_len = pts[i]
        g_in = grades[i - 1]
        g_out = grades[i]
        if curve_len > 0.0:
            bvc_d = d_pvi - curve_len / 2.0
            evc_d = d_pvi + curve_len / 2.0
            bvc_h = h_pvi - g_in * (curve_len / 2.0)
            evc_h = h_pvi + g_out * (curve_len / 2.0)
            if bvc_d > prev_end_d:
                segs.append((prev_end_d, bvc_d, prev_end_h, g_in, g_in))
            segs.append((bvc_d, evc_d, bvc_h, g_in, g_out))
            prev_end_d = evc_d
            prev_end_h = evc_h
        else:
            if d_pvi > prev_end_d:
                segs.append((prev_end_d, d_pvi, prev_end_h, g_in, g_in))
            prev_end_d = d_pvi
            prev_end_h = h_pvi
    last_d, _last_h, _ = pts[-1]
    if last_d > prev_end_d:
        segs.append((prev_end_d, last_d, prev_end_h, grades[-1], grades[-1]))

    def eval_at(d: float) -> tuple[float, float] | None:
        for d0, d1, h0, g0, g1 in segs:
            if d0 - 1e-12 <= d <= d1 + 1e-12:
                u = max(0.0, min(d - d0, d1 - d0))
                span = d1 - d0
                if abs(g1 - g0) < 1e-15:
                    return h0 + g0 * u, g0
                a = (g1 - g0) / (2.0 * span)
                return h0 + g0 * u + a * u * u, g0 + 2.0 * a * u
        return None

    return eval_at


def eval_at_distance(segs: list[dict[str, Any]], d: float) -> tuple[float, float, float]:
    for seg in segs:
        if seg["s0"] - 1e-9 <= d <= seg["s1"] + 1e-9:
            u = max(0.0, min(d - seg["s0"], seg["length"]))
            return seg["eval"](u)
    raise ValueError(f"距離 {d} が平面線形範囲外です")


def assert_close(got: float, exp: float, tol: float, label: str) -> float:
    err = abs(got - exp)
    if err > tol:
        raise AssertionError(f"{label}: got={got!r}, exp={exp!r}, err={err:.3e} > tol={tol:.3e}")
    return err


def verify_kotin_spirals(z: make.Zumen, path: Path) -> dict[str, Any]:
    data = path.read_bytes()
    z.push(path.name, data)
    st, op = z.call({"op": "open", "input": path.name})
    if st != "ok":
        raise AssertionError(f"{path.name}: open failed: {op}")
    doc = op["result"]["doc"]
    try:
        root = ET.fromstring(data)
        report_als = []
        for al_el in root.findall(".//lx:Alignment", NS):
            name = al_el.attrib["name"]
            segs = eval_horizontal_xml(al_el)
            total_len = segs[-1]["s1"]
            # 各区間の終点＋中点をサンプリング
            dists = sorted({0.0, total_len} | {s["s1"] for s in segs} | {(s["s0"] + s["s1"]) * 0.5 for s in segs})
            st_c, cv = z.call({"op": "civil", "doc": doc, "id": name, "distances": dists})
            diag_codes = [d["code"] for d in cv.get("diagnostics", [])]
            if name == "Синусоида":
                # spiType="sinusoid" は仕様外の綴りのため未対応曲線診断を確認
                if "civil.curve.unsupported" not in diag_codes:
                    raise AssertionError(f"{name}: civil.curve.unsupported が出ません: {diag_codes}")
                report_als.append({"alignment": name, "status": "expected_unsupported", "diags": diag_codes})
                continue
            if st_c != "ok":
                raise AssertionError(f"{name}: civil failed: {cv}")
            positions = cv["result"]["positions"]
            if name == "Кубическая парабола":
                # KoTIN は 3 次放物線を X 軸長 L=60 基準で評価、zumen-civil は弧長基準で評価するため
                # 実測差を明示記録する
                last = positions[-1]
                en, ee = segs[-1]["xml_end"]
                diff_m = math.hypot(last["northing"] - en, last["easting"] - ee)
                report_als.append(
                    {
                        "alignment": name,
                        "status": "parameterization_difference_documented",
                        "end_diff_m": round(diff_m, 6),
                    }
                )
                continue

            max_scipy_err = 0.0
            max_xml_end_err = 0.0
            for pos in positions:
                d = pos["distance"]
                en, ee, _ = eval_at_distance(segs, d)
                err = math.hypot(pos["northing"] - en, pos["easting"] - ee)
                if err > 1e-6:
                    raise AssertionError(
                        f"{name} d={d}: zumen=({pos['northing']}, {pos['easting']}), scipy=({en}, {ee}), err={err}"
                    )
                max_scipy_err = max(max_scipy_err, err)
            # XML 添付の <End> 座標とも照合
            pos_by_d = {round(p["distance"], 6): p for p in positions}
            for seg in segs:
                if seg["xml_end"] is not None:
                    p = pos_by_d[round(seg["s1"], 6)]
                    en, ee = seg["xml_end"]
                    err = math.hypot(p["northing"] - en, p["easting"] - ee)
                    if err > 1e-5:
                        raise AssertionError(f"{name} XML End d={seg['s1']}: err={err}")
                    max_xml_end_err = max(max_xml_end_err, err)
            report_als.append(
                {
                    "alignment": name,
                    "length": total_len,
                    "points_checked": len(positions),
                    "max_scipy_err_m": max_scipy_err,
                    "max_xml_end_err_m": max_xml_end_err,
                }
            )
        return {"file": path.name, "sha256": sha256_bytes(data), "alignments": report_als}
    finally:
        z.call({"op": "close", "doc": doc})


def verify_kotin_profile(z: make.Zumen, path: Path) -> dict[str, Any]:
    data = path.read_bytes()
    z.push(path.name, data)
    st, op = z.call({"op": "open", "input": path.name})
    if st != "ok":
        raise AssertionError(f"{path.name}: open failed: {op}")
    open_diags = [(d["code"], d.get("params", {})) for d in op.get("diagnostics", [])]
    # UnsymParaCurve / CircCurve / 2nd ProfAlign の未対応診断を確認
    unsupported_els = {p.get("element") for c, p in open_diags if c == "landxml.element.unsupported"}
    for want in ("UnsymParaCurve", "CircCurve", "ProfAlign"):
        if want not in unsupported_els:
            raise AssertionError(f"{path.name}: {want} の未対応診断がありません: {unsupported_els}")

    doc = op["result"]["doc"]
    try:
        root = ET.fromstring(data)
        max_h_err = 0.0
        max_g_err = 0.0
        checked = 0
        for al_el in root.findall(".//lx:Alignment", NS):
            name = al_el.attrib["name"]
            sta_start = float(al_el.attrib.get("staStart", "0"))
            length = float(al_el.attrib["length"])
            dists = [round(length * i / 10.0, 6) for i in range(11)]
            st_c, cv = z.call({"op": "civil", "doc": doc, "id": name, "details": True, "distances": dists})
            if st_c != "ok":
                raise AssertionError(f"{path.name}/{name}: civil failed: {cv}")
            prof_aligns = al_el.findall("lx:Profile/lx:ProfAlign", NS)
            eval_v = eval_vertical_xml(prof_aligns[0], sta_start) if prof_aligns else None
            for pos in cv["result"]["positions"]:
                d = pos["distance"]
                exp = eval_v(d) if eval_v is not None else None
                if exp is None:
                    if pos.get("height") is not None:
                        raise AssertionError(f"{name} d={d}: 標高なしを期待したが {pos.get('height')}")
                else:
                    max_h_err = max(max_h_err, assert_close(pos["height"], exp[0], 1e-9, f"{name} h@{d}"))
                    max_g_err = max(max_g_err, assert_close(pos["gradient"], exp[1], 1e-9, f"{name} g@{d}"))
                    checked += 1
            # ProfSurf の一致確認
            prof_surfs = al_el.findall("lx:Profile/lx:ProfSurf", NS)
            got_gp = cv["result"]["details"]["alignment"]["ground_profiles"]
            if len(got_gp) != len(prof_surfs):
                raise AssertionError(f"{name}: ProfSurf 件数不一致 {len(got_gp)} != {len(prof_surfs)}")
            for ps_el, gp in zip(prof_surfs, got_gp):
                nums = parse_floats(ps_el.findtext("lx:PntList2D", default="", namespaces=NS))
                exp_pts = [(nums[i] - sta_start, nums[i + 1]) for i in range(0, len(nums), 2)]
                for (ed, eh), pt in zip(exp_pts, gp["points"]):
                    assert_close(pt["distance"], ed, 1e-12, f"{name} ProfSurf d")
                    assert_close(pt["height"], eh, 1e-12, f"{name} ProfSurf h")
        return {
            "file": path.name,
            "sha256": sha256_bytes(data),
            "vertical_samples_checked": checked,
            "max_height_err_m": max_h_err,
            "max_gradient_err": max_g_err,
            "unsupported_elements_reported": sorted(unsupported_els),
        }
    finally:
        z.call({"op": "close", "doc": doc})


def verify_kotin_crosssects(z: make.Zumen, path: Path) -> dict[str, Any]:
    data = path.read_bytes()
    z.push(path.name, data)
    st, op = z.call({"op": "open", "input": path.name})
    if st != "ok":
        raise AssertionError(f"{path.name}: open failed: {op}")
    # Slope Distance の未対応診断を確認
    has_slope_dist = any(
        d["code"] == "landxml.cross-section-line.unsupported"
        and d.get("params", {}).get("form") == "Slope Distance"
        for d in op.get("diagnostics", [])
    )
    if not has_slope_dist:
        raise AssertionError(f"{path.name}: Slope Distance の未対応診断が出ません")

    doc = op["result"]["doc"]
    try:
        root = ET.fromstring(data)
        total_sections = 0
        total_lines = 0
        total_points = 0
        for al_el in root.findall(".//lx:Alignment", NS):
            name = al_el.attrib["name"]
            sta_start = float(al_el.attrib.get("staStart", "0"))
            st_c, cv = z.call({"op": "civil", "doc": doc, "id": name, "details": True})
            if st_c != "ok":
                raise AssertionError(f"{path.name}/{name}: civil failed: {cv}")
            got_cs = cv["result"]["details"]["alignment"]["cross_sections"]
            xml_cs = al_el.findall("lx:CrossSects/lx:CrossSect", NS)
            if len(got_cs) != len(xml_cs):
                raise AssertionError(f"{name}: CrossSect 数不一致 {len(got_cs)} != {len(xml_cs)}")
            for cs_el, gcs in zip(xml_cs, got_cs):
                exp_d = float(cs_el.attrib["sta"]) - sta_start
                assert_close(gcs["distance"], exp_d, 1e-12, f"{name} CrossSect d")
                # 期待される線リスト（Slope Distance を含む DesignCrossSectSurf は除外される）
                exp_lines = []
                for ch in cs_el:
                    tag = ch.tag.split("}")[-1]
                    if tag == "CrossSectSurf":
                        for pl in ch.findall("lx:PntList2D", NS):
                            nums = parse_floats(pl.text)
                            exp_lines.append((ch.attrib.get("name"), [(nums[i], nums[i + 1]) for i in range(0, len(nums), 2)]))
                    elif tag == "DesignCrossSectSurf":
                        pnts = ch.findall("lx:CrossSectPnt", NS)
                        if any(p.attrib.get("dataFormat", "").strip() not in ("", "OffsetElevation", "Offset Elevation") for p in pnts):
                            continue
                        exp_lines.append((ch.attrib.get("name"), [tuple(parse_floats(p.text)[:2]) for p in pnts]))
                if len(gcs["lines"]) != len(exp_lines):
                    raise AssertionError(f"{name} sta={cs_el.attrib['sta']}: line count {len(gcs['lines'])} != {len(exp_lines)}")
                for gl, (ename, epts) in zip(gcs["lines"], exp_lines):
                    if gl.get("name") != ename or len(gl["points"]) != len(epts):
                        raise AssertionError(f"{name}: line mismatch {gl} vs {ename}")
                    for gp, (eo, eh) in zip(gl["points"], epts):
                        assert_close(gp["offset"], eo, 1e-12, f"{name} cs offset")
                        assert_close(gp["height"], eh, 1e-12, f"{name} cs height")
                        total_points += 1
                    total_lines += 1
                total_sections += 1
        return {
            "file": path.name,
            "sha256": sha256_bytes(data),
            "sections": total_sections,
            "lines": total_lines,
            "points": total_points,
            "slope_distance_diagnostic_ok": True,
        }
    finally:
        z.call({"op": "close", "doc": doc})


def verify_jlandxml_analytical(z: make.Zumen) -> dict[str, Any]:
    """J-LandXML 固有の片勾配すりつけ・SlopeList・fhOffset・Roadways・differTP を解析値と照合する。"""
    results: dict[str, Any] = {}

    # 1. 基本型片勾配 + fhOffset + Roadways + differTP
    xml1 = JLANDXML_ANALYTICAL_CASES["superelevation_basic_and_roadway"].encode("utf-8")
    z.push("jlandxml_basic.xml", xml1)
    st, op = z.call({"op": "open", "input": "jlandxml_basic.xml"})
    if st != "ok":
        raise AssertionError(f"jlandxml_basic open failed: {op}")
    doc = op["result"]["doc"]
    try:
        st_c, cv = z.call({"op": "civil", "doc": doc, "id": "本線A", "details": True, "distances": [0.0, 100.0, 200.0]})
        if st_c != "ok":
            raise AssertionError(f"jlandxml_basic civil failed: {cv}")
        res = cv["result"]
        det = res["details"]
        # CRS & height_reference (A.P., differTP=-1.1344)
        if res["crs"] != 6677:
            raise AssertionError(f"CRS mismatch: {res['crs']}")
        hr = det["height_reference"]
        if hr["name"] != "A.P":
            raise AssertionError(f"height_reference name: {hr}")
        assert_close(hr["tokyo_bay_offset"], -1.1344, 1e-12, "differTP")
        # CgPoints (2 points, 2nd has no height)
        ps = det["point_sets"][0]["points"]
        if len(ps) != 2 or ps[0]["height"] != 15.25 or "height" in ps[1]:
            raise AssertionError(f"point_sets mismatch: {ps}")
        # AlignPIs
        ips = det["alignment"]["intersection_points"]
        if [p["name"] for p in ips] != ["BP", "EP"]:
            raise AssertionError(f"AlignPIs mismatch: {ips}")
        # Roadways
        rws = det["roadways"]
        if len(rws) != 1 or rws[0]["alignment_refs"] != ["本線A"] or rws[0]["design_speeds"][0]["speed"] != 60:
            raise AssertionError(f"Roadways mismatch: {rws}")
        # fhOffset CrossSection
        cs0 = det["alignment"]["cross_sections"][0]
        if cs0["profile"] != "計画縦断A" or cs0["lines"][0]["height_reference"] != "formation_offset":
            raise AssertionError(f"fhOffset CrossSection mismatch: {cs0}")
        # Superelevation: normalCrown=2.0 (L=-2, R=+2), BeginRunout=20, BeginRunoff=40, FullSuper=80 (+4,+4),
        # Runoff=120, StartofRunout=160, EndofRunout=180 -> multi-lane adverse waiting slope transition!
        # ReverseCrown 省略時、左側の勾配は d=20(-2%) -> d=40(0%) -> d=60(+2%, waiting point) -> d=80(+4%)。
        # 明記された区間 [20, 180] の外へは延長しない（docs/formats/landxml.md）。
        cant = det["alignment"]["cant"]
        expected_cant = [
            (20.0, 20.0, [-2.0, 2.0], [0.0, 2.0]),
            (40.0, 20.0, [0.0, 2.0], [2.0, 2.0]),
            (60.0, 20.0, [2.0, 2.0], [4.0, 4.0]),
            (80.0, 40.0, [4.0, 4.0], [4.0, 4.0]),
            (120.0, 20.0, [4.0, 4.0], [2.0, 2.0]),
            (140.0, 20.0, [2.0, 2.0], [0.0, 2.0]),
            (160.0, 20.0, [0.0, 2.0], [-2.0, 2.0]),
        ]
        if len(cant) != len(expected_cant):
            raise AssertionError(f"cant count {len(cant)} != {len(expected_cant)}: {cant}")
        for got, (sd, ln, st_s, en_s) in zip(cant, expected_cant):
            assert_close(got["start_distance"], sd, 1e-12, "cant start_distance")
            assert_close(got["length"], ln, 1e-12, "cant length")
            for i in range(2):
                assert_close(got["start"][i], st_s[i], 1e-12, f"cant start[{i}]@{sd}")
                assert_close(got["end"][i], en_s[i], 1e-12, f"cant end[{i}]@{sd}")
        results["superelevation_basic_and_roadway"] = {
            "cant_segments": len(cant),
            "roadways": len(rws),
            "height_reference_offset": hr["tokyo_bay_offset"],
            "fh_offset_ok": True,
        }
    finally:
        z.call({"op": "close", "doc": doc})

    # 2. SlopeList
    xml2 = JLANDXML_ANALYTICAL_CASES["superelevation_slope_list"].encode("utf-8")
    z.push("jlandxml_slope_list.xml", xml2)
    st, op = z.call({"op": "open", "input": "jlandxml_slope_list.xml"})
    if st != "ok":
        raise AssertionError(f"jlandxml_slope_list open failed: {op}")
    doc = op["result"]["doc"]
    try:
        st_c, cv = z.call({"op": "civil", "doc": doc, "id": "任意勾配", "details": True})
        cant = cv["result"]["details"]["alignment"]["cant"]
        exp = [
            (0.0, 40.0, [-2.0, 2.0], [0.0, 2.0]),
            (40.0, 60.0, [0.0, 2.0], [4.0, 4.0]),
        ]
        if len(cant) != len(exp):
            raise AssertionError(f"SlopeList cant mismatch: {cant}")
        for got, (sd, ln, st_s, en_s) in zip(cant, exp):
            assert_close(got["start_distance"], sd, 1e-12, "slope_list sd")
            assert_close(got["length"], ln, 1e-12, "slope_list len")
            for i in range(2):
                assert_close(got["start"][i], st_s[i], 1e-12, "slope_list start")
                assert_close(got["end"][i], en_s[i], 1e-12, "slope_list end")
        results["superelevation_slope_list"] = {"cant_segments": len(cant)}
    finally:
        z.call({"op": "close", "doc": doc})
    return results


def verify_external_file(z: make.Zumen, path: Path) -> dict[str, Any]:
    """外部 J-LandXML（農林水産省公開原本・利用者ローカルファイル等）を全領域独立照合する。"""
    data = path.read_bytes()
    root = ET.fromstring(data)
    z.push(path.name, data)
    st, op = z.call({"op": "open", "input": path.name})
    if st != "ok":
        raise AssertionError(f"{path}: open failed: {op}")
    doc = op["result"]["doc"]
    try:
        st_s, summary = z.call({"op": "civil", "doc": doc})
        if st_s != "ok":
            raise AssertionError(f"{path}: civil summary failed: {summary}")
        sres = summary["result"]

        # 1. CoordinateSystem 照合
        cs_el = root.find("lx:CoordinateSystem", NS)
        if cs_el is not None:
            h_datum = cs_el.attrib.get("horizontalDatum", "")
            h_sys = cs_el.attrib.get("horizontalCoordinateSystemName", "")
            if h_datum in ("JGD2011", "JGD2024") and h_sys.endswith("(X,Y)"):
                zone = int(h_sys.split("(")[0])
                exp_epsg = 6668 + zone
                if sres.get("crs") != exp_epsg:
                    raise AssertionError(f"{path}: CRS mismatch {sres.get('crs')} != {exp_epsg}")

        # 2. Surfaces（TIN）件数照合
        xml_surfs = root.findall("lx:Surfaces/lx:Surface", NS)
        got_surfs = sres.get("surfaces", [])
        if len(got_surfs) != len(xml_surfs):
            raise AssertionError(f"{path}: Surface count {len(got_surfs)} != {len(xml_surfs)}")
        total_tin_pts = 0
        total_tin_faces = 0
        for sx, sg in zip(xml_surfs, got_surfs):
            defn = sx.find("lx:Definition", NS)
            n_pts = len(defn.findall("lx:Pnts/lx:P", NS))
            n_faces = sum(1 for f in defn.findall("lx:Faces/lx:F", NS) if f.attrib.get("i", "").strip() != "1")
            if sg["points"] != n_pts or sg["triangles"] != n_faces:
                raise AssertionError(f"{path} surface {sx.attrib.get('name')}: got={sg}, exp=({n_pts}, {n_faces})")
            total_tin_pts += n_pts
            total_tin_faces += n_faces

        # 3. Alignments 全照合（平面・縦断・IP・地盤縦断・横断・片勾配・CgPoints・Roadways）
        xml_als = root.findall("lx:Alignments/lx:Alignment", NS)
        got_als = sres.get("alignments", [])
        if len(got_als) != len(xml_als):
            raise AssertionError(f"{path}: Alignment count {len(got_als)} != {len(xml_als)}")

        max_plan_err = 0.0
        max_vert_err = 0.0
        total_cs = 0
        total_cs_lines = 0
        total_cs_pts = 0
        total_ips = 0
        total_gp_pts = 0
        checked_details_once = False
        cg_points_total = 0
        roadways_total = 0

        for al_el, al_meta in zip(xml_als, got_als):
            aid = al_meta["id"]
            sta_start = float(al_el.attrib.get("staStart", "0"))
            segs = eval_horizontal_xml(al_el)
            total_len = segs[-1]["s1"] if segs else 0.0
            assert_close(al_meta["length"], total_len, 1e-6, f"{path}/{aid} length")

            sample_dists = sorted({0.0, total_len} | {round(total_len * i / 8.0, 6) for i in range(9)}) if total_len > 0 else [0.0]
            st_c, cv = z.call({"op": "civil", "doc": doc, "id": aid, "details": True, "distances": sample_dists})
            if st_c != "ok":
                raise AssertionError(f"{path}/{aid}: civil detail failed: {cv}")
            res = cv["result"]
            det = res["details"]
            al_det = det["alignment"]

            # 平面 + 縦断サンプリング照合
            prof_aligns = al_el.findall("lx:Profile/lx:ProfAlign", NS)
            eval_v = eval_vertical_xml(prof_aligns[0], sta_start) if prof_aligns else None
            for pos in res["positions"]:
                d = pos["distance"]
                if segs and all(s["eval"] is not None for s in segs):
                    en, ee, _ = eval_at_distance(segs, d)
                    max_plan_err = max(max_plan_err, math.hypot(pos["northing"] - en, pos["easting"] - ee))
                    if max_plan_err > 1e-5:
                        raise AssertionError(f"{path}/{aid} d={d}: plan err {max_plan_err}")
                if eval_v is not None:
                    ev = eval_v(d)
                    if ev is not None and pos.get("height") is not None:
                        max_vert_err = max(max_vert_err, assert_close(pos["height"], ev[0], 1e-6, f"{path}/{aid} h@{d}"))
                        assert_close(pos["gradient"], ev[1], 1e-6, f"{path}/{aid} g@{d}")

            # AlignPIs 照合
            xml_pis = al_el.findall("lx:AlignPIs/lx:AlignPI/lx:PI", NS)
            got_pis = al_det["intersection_points"]
            if len(got_pis) != len(xml_pis):
                raise AssertionError(f"{path}/{aid}: AlignPI count {len(got_pis)} != {len(xml_pis)}")
            for px, pg in zip(xml_pis, got_pis):
                vals = parse_floats(px.text)
                assert_close(pg["northing"], vals[0], 1e-9, f"{aid} PI N")
                assert_close(pg["easting"], vals[1], 1e-9, f"{aid} PI E")
                total_ips += 1

            # ProfSurf 照合
            xml_ps = al_el.findall("lx:Profile/lx:ProfSurf/lx:PntList2D", NS)
            got_gp = al_det["ground_profiles"]
            if len(got_gp) != len(xml_ps):
                raise AssertionError(f"{path}/{aid}: ProfSurf count {len(got_gp)} != {len(xml_ps)}")
            for pl_el, gp in zip(xml_ps, got_gp):
                nums = parse_floats(pl_el.text)
                if len(gp["points"]) != len(nums) // 2:
                    raise AssertionError(f"{path}/{aid}: ProfSurf points mismatch")
                for i, pt in enumerate(gp["points"]):
                    assert_close(pt["distance"], nums[2 * i] - sta_start, 1e-9, f"{aid} ProfSurf d")
                    assert_close(pt["height"], nums[2 * i + 1], 1e-9, f"{aid} ProfSurf h")
                    total_gp_pts += 1

            # CrossSects 照合
            xml_cs = al_el.findall("lx:CrossSects/lx:CrossSect", NS)
            got_cs = al_det["cross_sections"]
            if len(got_cs) != len(xml_cs):
                raise AssertionError(f"{path}/{aid}: CrossSect count {len(got_cs)} != {len(xml_cs)}")
            for cs_el, gcs in zip(xml_cs, got_cs):
                assert_close(gcs["distance"], float(cs_el.attrib["sta"]) - sta_start, 1e-6, f"{aid} CS d")
                exp_lines = []
                for ch in cs_el:
                    tag = ch.tag.split("}")[-1]
                    if tag == "CrossSectSurf":
                        for pl in ch.findall("lx:PntList2D", NS):
                            nums = parse_floats(pl.text)
                            exp_lines.append([(nums[i], nums[i + 1]) for i in range(0, len(nums), 2)])
                    elif tag == "DesignCrossSectSurf":
                        pnts = ch.findall("lx:CrossSectPnt", NS)
                        exp_lines.append([tuple(parse_floats(p.text)[:2]) for p in pnts])
                if len(gcs["lines"]) != len(exp_lines):
                    raise AssertionError(f"{path}/{aid}: CS lines {len(gcs['lines'])} != {len(exp_lines)}")
                for gl, epts in zip(gcs["lines"], exp_lines):
                    if len(gl["points"]) != len(epts):
                        raise AssertionError(f"{path}/{aid}: CS points {len(gl['points'])} != {len(epts)}")
                    for gp, (eo, eh) in zip(gl["points"], epts):
                        assert_close(gp["offset"], eo, 1e-8, f"{aid} CS offset")
                        assert_close(gp["height"], eh, 1e-8, f"{aid} CS height")
                        total_cs_pts += 1
                    total_cs_lines += 1
                total_cs += 1

            # CgPoints と Roadways は文書全体で 1 回照合
            if not checked_details_once:
                checked_details_once = True
                xml_cg_sets = root.findall("lx:CgPoints", NS)
                got_cg_sets = det.get("point_sets", [])
                if len(got_cg_sets) != len(xml_cg_sets):
                    raise AssertionError(f"{path}: CgPoints sets {len(got_cg_sets)} != {len(xml_cg_sets)}")
                for cxs, cgs in zip(xml_cg_sets, got_cg_sets):
                    xpts = cxs.findall("lx:CgPoint", NS)
                    if len(cgs["points"]) != len(xpts):
                        raise AssertionError(f"{path}: CgPoint count mismatch")
                    for xp, gp in zip(xpts, cgs["points"]):
                        vals = parse_floats(xp.text)
                        assert_close(gp["northing"], vals[0], 1e-8, "CgPoint N")
                        assert_close(gp["easting"], vals[1], 1e-8, "CgPoint E")
                        if len(vals) >= 3:
                            assert_close(gp["height"], vals[2], 1e-8, "CgPoint Z")
                        cg_points_total += 1

                xml_rws = root.findall("lx:Roadways/lx:Roadway", NS)
                got_rws = det.get("roadways", [])
                if len(got_rws) != len(xml_rws):
                    raise AssertionError(f"{path}: Roadways count {len(got_rws)} != {len(xml_rws)}")
                for rwx, rwg in zip(xml_rws, got_rws):
                    if rwg.get("name") != rwx.attrib.get("name"):
                        raise AssertionError(f"{path}: Roadway name mismatch")
                    xspeeds = [float(ds.attrib["speed"]) for ds in rwx.findall("lx:Speeds/lx:DesignSpeed", NS)]
                    gspeeds = [float(ds["speed"]) for ds in rwg.get("design_speeds", [])]
                    if gspeeds != xspeeds:
                        raise AssertionError(f"{path}: DesignSpeed mismatch {gspeeds} != {xspeeds}")
                    roadways_total += 1

        return {
            "file": path.name,
            "sha256": sha256_bytes(data),
            "bytes": len(data),
            "crs": sres.get("crs"),
            "alignments": len(got_als),
            "max_plan_err_m": max_plan_err,
            "max_vert_err_m": max_vert_err,
            "align_pis": total_ips,
            "cg_points": cg_points_total,
            "prof_surf_points": total_gp_pts,
            "cross_sections": total_cs,
            "cross_section_lines": total_cs_lines,
            "cross_section_points": total_cs_pts,
            "roadways": roadways_total,
            "tin_surfaces": len(got_surfs),
            "tin_points": total_tin_pts,
            "tin_triangles": total_tin_faces,
        }
    finally:
        z.call({"op": "close", "doc": doc})


def main() -> int:
    ap = argparse.ArgumentParser(description="J-LandXML / LandXML 1.2 の全領域独立照合")
    ap.add_argument("--cli", type=Path, required=True, help="zumen CLI の実行ファイル")
    ap.add_argument(
        "--samples-dir",
        type=Path,
        default=DEFAULT_SAMPLES,
        help="公開 LandXML 1.2 サンプルのディレクトリ（既定: samples/landxml）",
    )
    ap.add_argument("external", nargs="*", type=Path, help="追加で照合する外部 J-LandXML ファイル")
    args = ap.parse_args()

    z = make.Zumen(str(args.cli))
    try:
        out: dict[str, Any] = {
            "public_samples": {
                "spirals": verify_kotin_spirals(z, args.samples_dir / "kotin-spirals.xml"),
                "profile": verify_kotin_profile(z, args.samples_dir / "kotin-profile.xml"),
                "crosssects": verify_kotin_crosssects(z, args.samples_dir / "kotin-crosssects.xml"),
            },
            "jlandxml_analytical": verify_jlandxml_analytical(z),
            "external_files": [verify_external_file(z, p) for p in args.external],
        }
    finally:
        z.close()

    print(json.dumps(out, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
