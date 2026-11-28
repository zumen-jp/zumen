"""DWG「推定した扱い」（#156）の 10 項目を AutoCAD 2027 Core Console で一括照合する。

自作の最小 ASCII DXF を AutoCAD 2027 Core Console で R2000・R2004・R2007・R2010・R2013・R2018 の
DWG と ASCII DXF に保存し、監査（AUDIT _N = 0 件）と DBMOD = 0 を確認したうえで、
zumen-acad の DWG 読み取り（DXF との全項目照合）と R2000〜R2018 書き戻し往復を検証する。

使い方:
    python xtask/verify/dwg156/verify_inferred.py <accoreconsole.exe> <リポジトリ外の空の出力先>

実行には AutoCAD 2027 Core Console と cargo が必要。出力先は必ずリポジトリ外の空ディレクトリを指定する。
AutoCAD 製品付属ファイルは一切読まず、生成された DWG/DXF をリポジトリに置かない。
"""

from __future__ import annotations

import argparse
import hashlib
import math
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
REPO_ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE.parent))
from check_autocad import audit_counts, decode, mark, markers  # noqa: E402

READ_VERSIONS: tuple[tuple[str, str, str], ...] = (
    ("r2000", "2000", "AC1015"),
    ("r2004", "2004", "AC1018"),
    ("r2007", "2007", "AC1021"),
    ("r2010", "2010", "AC1024"),
    ("r2013", "2013", "AC1027"),
    ("r2018", "2018", "AC1032"),
)

WRITE_VERSIONS: tuple[tuple[str, str, str], ...] = (
    ("r2000", "2000", "AC1015"),
    ("r2004", "2004", "AC1018"),
    ("r2010", "2010", "AC1024"),
    ("r2013", "2013", "AC1027"),
    ("r2018", "2018", "AC1032"),
)

# HATCH 楕円弧の面積検証（長半径 a=20, 短軸比 ratio=0.5 -> b=10）
# 初期（30°..150°）と書き戻し後（45°..135°）の理論面積
ELLIPSE_A = 20.0
ELLIPSE_RATIO = 0.5
INITIAL_ELLIPSE_START_DEG = 30.0
INITIAL_ELLIPSE_END_DEG = 150.0
EDITED_ELLIPSE_START_DEG = 45.0
EDITED_ELLIPSE_END_DEG = 135.0


def lisp_path(path: Path) -> str:
    """AutoLISP 文字列リテラル向けにパス区切りを `/` に正規化する。"""
    return str(path).replace("\\", "/")


def polar_deg_to_param_rad(deg: float, ratio: float) -> float:
    """楕円の長軸からの極角（度）を離心角（ラジアン）に変換する。"""
    rad = math.radians(deg)
    s, c = math.sin(rad), math.cos(rad)
    return rad + math.atan2((1.0 - ratio) * s * c, ratio * c * c + s * s)


def ellipse_point_polar(
    cx: float,
    cy: float,
    mx: float,
    my: float,
    ratio: float,
    polar_deg: float,
) -> tuple[float, float]:
    """中心 (cx, cy)、長軸ベクトル (mx, my)、短軸比 ratio の楕円上の点（長軸からの極角 polar_deg）。"""
    a = math.hypot(mx, my)
    b = a * ratio
    ang = math.atan2(my, mx)
    t = polar_deg_to_param_rad(polar_deg, ratio)
    lx = a * math.cos(t)
    ly = b * math.sin(t)
    return (
        cx + lx * math.cos(ang) - ly * math.sin(ang),
        cy + lx * math.sin(ang) + ly * math.cos(ang),
    )


def ellipse_segment_area(a: float, ratio: float, start_polar_deg: float, end_polar_deg: float) -> float:
    """楕円弧（極角 start..end）と弦で囲まれた弓形の理論面積。"""
    t0 = polar_deg_to_param_rad(start_polar_deg, ratio)
    t1 = polar_deg_to_param_rad(end_polar_deg, ratio)
    dt = abs(t1 - t0)
    b = a * ratio
    return 0.5 * a * b * (dt - math.sin(dt))


def encode_dxf(tags: list[tuple[int, object]]) -> bytes:
    """(group_code, value) の組を ASCII DXF バイト列に組み立てる。"""
    return "".join(f"{code}\n{value}\n" for code, value in tags).encode("ascii")


def parse_dxf_objects(path: Path) -> dict[str, list[tuple[int, str]]]:
    """ASCII DXF からハンドル（5 または 105、大文字 16 進）ごとのタグ列を取り出す。"""
    lines = path.read_text(encoding="latin-1").splitlines()
    if len(lines) % 2 != 0:
        raise ValueError(f"DXF 行数が奇数です: {path}")
    objects: dict[str, list[tuple[int, str]]] = {}
    current: list[tuple[int, str]] = []

    def flush() -> None:
        if not current:
            return
        for code, val in current:
            if code in (5, 105) and val:
                objects[val.upper()] = list(current)
                return

    for i in range(0, len(lines), 2):
        code = int(lines[i].strip())
        val = lines[i + 1].strip()
        if code == 0:
            flush()
            current = [(code, val)]
        else:
            current.append((code, val))
    flush()
    return objects


def dxf_values(obj: list[tuple[int, str]], code: int) -> list[str]:
    """DXF オブジェクトから指定グループ・コードの値列を取り出す（XDATA 1001 より前）。"""
    out: list[str] = []
    for c, v in obj:
        if c == 1001:
            break
        if c == code:
            out.append(v)
    return out


def build_seed_dxf() -> bytes:
    """検証対象の全 10 項目を含む最小の自作 ASCII DXF（AC1032）を組み立てる。"""
    ucss = [
        (0, "UCS"), (5, "201"), (330, "7"), (100, "AcDbSymbolTableRecord"), (100, "AcDbUCSTableRecord"),
        (2, "UCS_BASE"), (70, 0),
        (10, "5.0"), (20, "10.0"), (30, "0.0"),
        (11, "1.0"), (21, "0.0"), (31, "0.0"),
        (12, "0.0"), (22, "1.0"), (32, "0.0"),
        (79, 0), (146, "0.0"),
        (0, "UCS"), (5, "202"), (330, "7"), (100, "AcDbSymbolTableRecord"), (100, "AcDbUCSTableRecord"),
        (2, "UCS_NAMED"), (70, 0),
        (10, "100.0"), (20, "200.0"), (30, "15.0"),
        (11, "0.0"), (21, "1.0"), (31, "0.0"),
        (12, "-1.0"), (22, "0.0"), (32, "0.0"),
        (79, 0), (146, "2.5"),
        # 項目 8/10 関連: 基準の UCS（346）を持つ UCS
        (0, "UCS"), (5, "203"), (330, "7"), (100, "AcDbSymbolTableRecord"), (100, "AcDbUCSTableRecord"),
        (2, "UCS_ORTHO"), (70, 0),
        (10, "25.0"), (20, "35.0"), (30, "4.0"),
        (11, "1.0"), (21, "0.0"), (31, "0.0"),
        (12, "0.0"), (22, "1.0"), (32, "0.0"),
        (79, 0), (146, "12.5"), (346, "201"),
    ]

    def make_vport(handle: str, name: str, mode71: int, ortho79: int, ucs_handles: list[tuple[int, str]]) -> list[tuple[int, object]]:
        return [
            (0, "VPORT"), (5, handle), (330, "8"), (100, "AcDbSymbolTableRecord"), (100, "AcDbViewportTableRecord"),
            (2, name), (70, 0),
            (10, "0.0"), (20, "0.0"), (11, "1.0"), (21, "1.0"),
            (12, "50.0"), (22, "40.0"), (13, "0.0"), (23, "0.0"),
            (14, "10.0"), (24, "10.0"), (15, "10.0"), (25, "10.0"),
            (16, "0.0"), (26, "0.0"), (36, "1.0"),
            (17, "0.0"), (27, "0.0"), (37, "0.0"),
            (40, "100.0"), (41, "1.5"), (42, "50.0"), (43, "5.0"), (44, "-5.0"),
            (50, "15.0"), (51, "30.0"),
            (71, mode71), (72, 1000), (73, 1), (74, 3), (75, 0), (76, 0), (77, 0), (78, 0),
            (281, 0), (65, 1),
            (110, "100.0"), (120, "200.0"), (130, "15.0"),
            (111, "0.0"), (121, "1.0"), (131, "0.0"),
            (112, "-1.0"), (122, "0.0"), (132, "0.0"),
            (79, ortho79), (146, "2.5"),
            *ucs_handles,
        ]

    # 項目 10: VPORT の UCS に従うフラグ（71 の 8）と 345/346
    vports = [
        *make_vport("210", "*Active", 8, 0, []),
        *make_vport("211", "VP_NAMED_UCS", 30, 0, [(345, "202")]),
        *make_vport("212", "VP_BASE_UCS", 14, 1, [(346, "201")]),
    ]

    def make_view(
        handle: str,
        name: str,
        mode71: int,
        assoc72: int,
        ortho79: int = 0,
        ucs_handles: list[tuple[int, str]] | None = None,
    ) -> list[tuple[int, object]]:
        out: list[tuple[int, object]] = [
            (0, "VIEW"), (5, handle), (330, "6"), (100, "AcDbSymbolTableRecord"), (100, "AcDbViewTableRecord"),
            (2, name), (70, 0),
            (40, "80.0"), (10, "10.0"), (20, "20.0"), (41, "120.0"),
            (11, "0.0"), (21, "0.0"), (31, "1.0"),
            (12, "5.0"), (22, "6.0"), (32, "7.0"),
            (42, "50.0"), (43, "12.0"), (44, "-8.0"), (50, "25.0"),
            (71, mode71), (281, 0), (72, assoc72),
        ]
        if assoc72:
            out += [
                (110, "100.0"), (120, "200.0"), (130, "15.0"),
                (111, "0.0"), (121, "1.0"), (131, "0.0"),
                (112, "-1.0"), (122, "0.0"), (132, "0.0"),
                (79, ortho79), (146, "2.5"),
            ]
            if ucs_handles:
                out += ucs_handles
        return out

    # 項目 10: VIEW の 71 ビット 1/2/4/16 と 345/346
    views = [
        *make_view("220", "V_PERSP", 1, 0),
        *make_view("221", "V_FRONT_NOT_EYE", 18, 1, 0, [(345, "202")]),
        *make_view("222", "V_CLIP_BOTH", 6, 1, 1, [(346, "201")]),
        *make_view("223", "V_BACK", 4, 0),
        *make_view("224", "V_ALL_BITS", 23, 1, 0, [(345, "202")]),
    ]

    # 項目 3: MLINESTYLE のフラグ各ビット単独と合成
    mlinestyle_specs = [
        ("230", "MLS_FILL", 1, 1, "45.0", "135.0"),
        ("231", "MLS_JOINTS", 2, 256, "90.0", "90.0"),
        ("232", "MLS_S_SQ", 16, 256, "90.0", "90.0"),
        ("233", "MLS_S_INARC", 32, 256, "90.0", "90.0"),
        ("234", "MLS_S_OUTARC", 64, 256, "90.0", "90.0"),
        ("235", "MLS_E_SQ", 256, 256, "90.0", "90.0"),
        ("236", "MLS_E_INARC", 512, 256, "90.0", "90.0"),
        ("237", "MLS_E_OUTARC", 1024, 256, "90.0", "90.0"),
        ("238", "MLS_ALL", 1 | 2 | 16 | 32 | 64 | 256 | 512 | 1024, 3, "60.0", "120.0"),
    ]
    mlinestyle_dict_entries: list[tuple[int, object]] = []
    mlinestyle_objects: list[tuple[int, object]] = []
    for h, name, flags, fill_col, a1, a2 in mlinestyle_specs:
        mlinestyle_dict_entries += [(3, name), (350, h)]
        mlinestyle_objects += [
            (0, "MLINESTYLE"), (5, h), (330, "18"), (100, "AcDbMlineStyle"),
            (2, name), (70, flags), (3, f"desc_{name}"),
            (62, fill_col), (51, a1), (52, a2), (71, 2),
            (49, "0.5"), (62, 1), (6, "BYLAYER"),
            (49, "-0.5"), (62, 5), (6, "BYLAYER"),
        ]

    # 項目 9: XRECORD の 64 ビット整数（160..169）と 3D 点（1010..1019）
    xrecord_obj: list[tuple[int, object]] = [
        (0, "XRECORD"), (5, "250"), (330, "249"), (100, "AcDbXrecord"), (280, 1),
        (1, "XREC_LABEL"),
        (160, 5000000000),
        (161, -9000000000),
        (169, 123456789012345),
        (1010, "1.25"), (1020, "2.5"), (1030, "3.75"),
        (1011, "-4.5"), (1021, "5.125"), (1031, "-6.25"),
        (1012, "7.0"), (1022, "8.0"), (1032, "9.0"),
        (1013, "10.5"), (1023, "-11.5"), (1033, "12.5"),
    ]

    entities: list[tuple[int, object]] = []

    # 項目 1: TEXT の DataFlags（非既定の全フィールドと鏡映・揃えの組み合わせ）
    entities += [
        (0, "TEXT"), (5, "301"), (330, "1F"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbText"), (39, "3.25"),
        (10, "10.0"), (20, "20.0"), (30, "7.5"),
        (40, "5.0"), (1, "ALL_NONDEFAULT"),
        (50, "30.0"), (41, "0.85"), (51, "15.0"),
        (71, 2), (72, 1), (11, "15.0"), (21, "25.0"), (31, "7.5"),
        (210, "0.6"), (220, "0.0"), (230, "0.8"),
        (100, "AcDbText"), (73, 2),

        (0, "TEXT"), (5, "302"), (330, "1F"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbText"),
        (10, "30.0"), (20, "40.0"), (30, "0.0"),
        (40, "3.5"), (1, "MIRROR_Y_FIT"),
        (50, "135.0"), (41, "1.4"), (51, "-12.5"),
        (71, 4), (72, 5), (11, "50.0"), (21, "40.0"), (31, "0.0"),
        (100, "AcDbText"), (73, 0),

        (0, "TEXT"), (5, "303"), (330, "1F"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbText"),
        (10, "60.0"), (20, "10.0"), (30, "-2.5"),
        (40, "4.0"), (1, "MIRROR_XY_TOP"),
        (71, 6), (72, 2), (11, "65.0"), (21, "15.0"), (31, "-2.5"),
        (100, "AcDbText"), (73, 3),

        (0, "TEXT"), (5, "304"), (330, "1F"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbText"),
        (10, "70.0"), (20, "10.0"), (30, "0.0"),
        (40, "2.5"), (1, "MIDDLE_ALIGN"),
        (72, 4), (11, "72.0"), (21, "12.0"), (31, "0.0"),
        (100, "AcDbText"), (73, 0),

        (0, "TEXT"), (5, "305"), (330, "1F"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbText"),
        (10, "80.0"), (20, "10.0"), (30, "0.0"),
        (40, "2.5"), (1, "ROT_ONLY"), (50, "90.0"),
        (100, "AcDbText"),
    ]

    # 項目 2: TRACE（4 角・標高・厚さ・非既定押し出し）
    entities += [
        (0, "TRACE"), (5, "311"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbTrace"),
        (10, "0.0"), (20, "0.0"), (30, "0.0"),
        (11, "10.0"), (21, "0.0"), (31, "0.0"),
        (12, "2.0"), (22, "8.0"), (32, "0.0"),
        (13, "12.0"), (23, "8.0"), (33, "0.0"),

        (0, "TRACE"), (5, "312"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbTrace"),
        (10, "20.0"), (20, "5.0"), (30, "4.5"),
        (11, "30.0"), (21, "5.0"), (31, "4.5"),
        (12, "20.0"), (22, "15.0"), (32, "4.5"),
        (13, "30.0"), (23, "15.0"), (33, "4.5"),
        (39, "2.25"), (210, "0.0"), (220, "0.6"), (230, "0.8"),

        (0, "TRACE"), (5, "313"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbTrace"),
        (10, "40.0"), (20, "5.0"), (30, "-3.0"),
        (11, "45.0"), (21, "6.0"), (31, "-3.0"),
        (12, "41.0"), (22, "12.0"), (32, "-3.0"),
        (13, "46.0"), (23, "13.0"), (33, "-3.0"),
        (39, "1.5"), (210, "0.6"), (220, "0.0"), (230, "0.8"),
    ]

    # 項目 7: POINT の非 0 X 軸角度（50）
    entities += [
        (0, "POINT"), (5, "321"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbPoint"),
        (10, "1.0"), (20, "2.0"), (30, "3.0"), (50, "37.5"),

        (0, "POINT"), (5, "322"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbPoint"),
        (10, "4.0"), (20, "5.0"), (30, "6.0"), (39, "1.25"),
        (210, "0.0"), (220, "0.6"), (230, "0.8"), (50, "142.25"),

        (0, "POINT"), (5, "323"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbPoint"),
        (10, "7.0"), (20, "8.0"), (30, "9.0"), (50, "270.0"),
    ]

    # 項目 4: VIEWPORT のスナップ角度（50）とねじれ角度（51）
    def make_viewport(handle: str, vp_id: int, cx: str, cy: str, w: str, h: str, snap50: str, twist51: str) -> list[tuple[int, object]]:
        return [
            (0, "VIEWPORT"), (5, handle), (330, "1B"), (100, "AcDbEntity"), (67, 1), (8, "0"),
            (100, "AcDbViewport"),
            (10, cx), (20, cy), (30, "0.0"),
            (40, w), (41, h), (68, vp_id), (69, vp_id),
            (12, "0.0"), (22, "0.0"), (13, "0.0"), (23, "0.0"),
            (14, "10.0"), (24, "10.0"), (15, "10.0"), (25, "10.0"),
            (16, "0.0"), (26, "0.0"), (36, "1.0"),
            (17, "0.0"), (27, "0.0"), (37, "0.0"),
            (42, "50.0"), (43, "0.0"), (44, "0.0"), (45, "100.0"),
            (50, snap50), (51, twist51), (72, 1000), (90, 32864),
            (1, ""), (281, 0), (71, 1), (74, 0),
            (110, "0.0"), (120, "0.0"), (130, "0.0"),
            (111, "1.0"), (121, "0.0"), (131, "0.0"),
            (112, "0.0"), (122, "1.0"), (132, "0.0"),
            (79, 0), (146, "0.0"),
        ]

    entities += [
        *make_viewport("331", 1, "100.0", "100.0", "200.0", "150.0", "0.0", "0.0"),
        *make_viewport("332", 2, "60.0", "60.0", "80.0", "60.0", "22.5", "37.5"),
        *make_viewport("333", 3, "150.0", "60.0", "80.0", "60.0", "115.0", "245.5"),
    ]

    # 項目 5: HATCH 非線分辺（円弧 CCW/CW・楕円弧 CCW/CW/全周/折り返し/負角/傾斜・有理スプライン・画素47・R2010+ フィット点）
    p_ccw0 = ellipse_point_polar(100.0, 0.0, ELLIPSE_A, 0.0, ELLIPSE_RATIO, INITIAL_ELLIPSE_START_DEG)
    p_ccw1 = ellipse_point_polar(100.0, 0.0, ELLIPSE_A, 0.0, ELLIPSE_RATIO, INITIAL_ELLIPSE_END_DEG)
    p_cw0 = ellipse_point_polar(145.0, 0.0, ELLIPSE_A, 0.0, ELLIPSE_RATIO, 360.0 - 30.0)
    p_cw1 = ellipse_point_polar(145.0, 0.0, ELLIPSE_A, 0.0, ELLIPSE_RATIO, 360.0 - 150.0)
    p_wrap0 = ellipse_point_polar(260.0, 0.0, ELLIPSE_A, 0.0, ELLIPSE_RATIO, 330.0)
    p_wrap1 = ellipse_point_polar(260.0, 0.0, ELLIPSE_A, 0.0, ELLIPSE_RATIO, 30.0)
    p_tilt0 = ellipse_point_polar(310.0, 0.0, 16.0, 12.0, ELLIPSE_RATIO, 30.0)
    p_tilt1 = ellipse_point_polar(310.0, 0.0, 16.0, 12.0, ELLIPSE_RATIO, 150.0)
    p_neg0 = ellipse_point_polar(360.0, 0.0, ELLIPSE_A, 0.0, ELLIPSE_RATIO, -30.0)
    p_neg1 = ellipse_point_polar(360.0, 0.0, ELLIPSE_A, 0.0, ELLIPSE_RATIO, 60.0)

    entities += [
        # 0x341: 円弧 CCW (72=2, 73=1)
        (0, "HATCH"), (5, "341"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbHatch"),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (210, "0.0"), (220, "0.0"), (230, "1.0"),
        (2, "SOLID"), (70, 1), (71, 0),
        (91, 1), (92, 1), (93, 2),
        (72, 2), (10, "10.0"), (20, "0.0"), (40, "10.0"), (50, "0.0"), (51, "180.0"), (73, 1),
        (72, 1), (10, "0.0"), (20, "0.0"), (11, "20.0"), (21, "0.0"),
        (97, 0), (75, 0), (76, 1), (98, 1), (10, "10.0"), (20, "5.0"),

        # 0x342: 円弧 CW (72=2, 73=0)
        (0, "HATCH"), (5, "342"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbHatch"),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (210, "0.0"), (220, "0.0"), (230, "1.0"),
        (2, "SOLID"), (70, 1), (71, 0),
        (91, 1), (92, 1), (93, 2),
        (72, 2), (10, "50.0"), (20, "0.0"), (40, "10.0"), (50, "30.0"), (51, "150.0"), (73, 0),
        (72, 1), (10, f"{50.0 + 10.0 * math.cos(math.radians(-150.0)):.15g}"),
        (20, f"{10.0 * math.sin(math.radians(-150.0)):.15g}"),
        (11, f"{50.0 + 10.0 * math.cos(math.radians(-30.0)):.15g}"),
        (21, f"{10.0 * math.sin(math.radians(-30.0)):.15g}"),
        (97, 0), (75, 0), (76, 1), (98, 1), (10, "50.0"), (20, "-8.0"),

        # 0x343: 楕円弧 CCW 30..150 (ratio=0.5, a=20)
        (0, "HATCH"), (5, "343"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbHatch"),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (210, "0.0"), (220, "0.0"), (230, "1.0"),
        (2, "SOLID"), (70, 1), (71, 0),
        (91, 1), (92, 1), (93, 2),
        (72, 3), (10, "100.0"), (20, "0.0"), (11, "20.0"), (21, "0.0"),
        (40, "0.5"), (50, "30.0"), (51, "150.0"), (73, 1),
        (72, 1), (10, f"{p_ccw1[0]:.15g}"), (20, f"{p_ccw1[1]:.15g}"),
        (11, f"{p_ccw0[0]:.15g}"), (21, f"{p_ccw0[1]:.15g}"),
        (97, 0), (75, 0), (76, 1), (98, 1), (10, "100.0"), (20, "8.5"),

        # 0x344: 楕円弧 CW 30..150 (ratio=0.5, a=20)
        (0, "HATCH"), (5, "344"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbHatch"),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (210, "0.0"), (220, "0.0"), (230, "1.0"),
        (2, "SOLID"), (70, 1), (71, 0),
        (91, 1), (92, 1), (93, 2),
        (72, 3), (10, "145.0"), (20, "0.0"), (11, "20.0"), (21, "0.0"),
        (40, "0.5"), (50, "30.0"), (51, "150.0"), (73, 0),
        (72, 1), (10, f"{p_cw1[0]:.15g}"), (20, f"{p_cw1[1]:.15g}"),
        (11, f"{p_cw0[0]:.15g}"), (21, f"{p_cw0[1]:.15g}"),
        (97, 0), (75, 0), (76, 1), (98, 1), (10, "145.0"), (20, "-8.5"),

        # 0x345: 有理 2 次スプライン辺（重み 42 = [1, sqrt(0.5), 1]）
        (0, "HATCH"), (5, "345"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbHatch"),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (210, "0.0"), (220, "0.0"), (230, "1.0"),
        (2, "SOLID"), (70, 1), (71, 0),
        (91, 1), (92, 1), (93, 2),
        (72, 4), (94, 2), (73, 1), (74, 0), (95, 6), (96, 3),
        (40, "0.0"), (40, "0.0"), (40, "0.0"), (40, "1.0"), (40, "1.0"), (40, "1.0"),
        (10, "190.0"), (20, "0.0"), (42, "1.0"),
        (10, "190.0"), (20, "12.0"), (42, f"{math.sqrt(0.5):.15g}"),
        (10, "178.0"), (20, "12.0"), (42, "1.0"),
        (97, 0),
        (72, 1), (10, "178.0"), (20, "12.0"), (11, "190.0"), (21, "0.0"),
        (97, 0), (75, 0), (76, 1), (98, 1), (10, "186.0"), (20, "8.0"),

        # 0x346: 非有理 3 次スプライン辺 + フラグ 4（画素の大きさ 47 = 0.25）
        (0, "HATCH"), (5, "346"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbHatch"),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (210, "0.0"), (220, "0.0"), (230, "1.0"),
        (2, "SOLID"), (70, 1), (71, 0),
        (91, 1), (92, 5), (93, 2),
        (72, 4), (94, 3), (73, 0), (74, 0), (95, 8), (96, 4),
        (40, "0.0"), (40, "0.0"), (40, "0.0"), (40, "0.0"),
        (40, "1.0"), (40, "1.0"), (40, "1.0"), (40, "1.0"),
        (10, "200.0"), (20, "0.0"), (10, "205.0"), (20, "10.0"),
        (10, "215.0"), (20, "10.0"), (10, "220.0"), (20, "0.0"),
        (97, 0),
        (72, 1), (10, "220.0"), (20, "0.0"), (11, "200.0"), (21, "0.0"),
        (97, 0), (75, 0), (76, 1), (47, "0.25"), (98, 1), (10, "210.0"), (20, "3.0"),

        # 0x347: R2010+ フィット点・接線つき 3 次スプライン辺（97=2, 11/21, 12/22, 13/23）
        (0, "HATCH"), (5, "347"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbHatch"),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (210, "0.0"), (220, "0.0"), (230, "1.0"),
        (2, "SOLID"), (70, 1), (71, 0),
        (91, 1), (92, 1), (93, 2),
        (72, 4), (94, 3), (73, 0), (74, 0), (95, 8), (96, 4),
        (40, "0.0"), (40, "0.0"), (40, "0.0"), (40, "0.0"),
        (40, "1.0"), (40, "1.0"), (40, "1.0"), (40, "1.0"),
        (10, "230.0"), (20, "0.0"), (10, "235.0"), (20, "10.0"),
        (10, "245.0"), (20, "10.0"), (10, "250.0"), (20, "0.0"),
        (97, 2),
        (11, "230.0"), (21, "0.0"), (11, "250.0"), (21, "0.0"),
        (12, "15.0"), (22, "30.0"), (13, "15.0"), (23, "-30.0"),
        (72, 1), (10, "250.0"), (20, "0.0"), (11, "230.0"), (21, "0.0"),
        (97, 0), (75, 0), (76, 1), (98, 1), (10, "240.0"), (20, "3.0"),

        # 0x348: 全周楕円 0..360 CCW
        (0, "HATCH"), (5, "348"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbHatch"),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (210, "0.0"), (220, "0.0"), (230, "1.0"),
        (2, "SOLID"), (70, 1), (71, 0),
        (91, 1), (92, 1), (93, 1),
        (72, 3), (10, "260.0"), (20, "40.0"), (11, "20.0"), (21, "0.0"),
        (40, "0.5"), (50, "0.0"), (51, "360.0"), (73, 1),
        (97, 0), (75, 0), (76, 1), (98, 1), (10, "260.0"), (20, "40.0"),

        # 0x349: 0° またぎ楕円弧 330..390 CCW
        (0, "HATCH"), (5, "349"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbHatch"),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (210, "0.0"), (220, "0.0"), (230, "1.0"),
        (2, "SOLID"), (70, 1), (71, 0),
        (91, 1), (92, 1), (93, 2),
        (72, 3), (10, "260.0"), (20, "0.0"), (11, "20.0"), (21, "0.0"),
        (40, "0.5"), (50, "330.0"), (51, "390.0"), (73, 1),
        (72, 1), (10, f"{p_wrap1[0]:.15g}"), (20, f"{p_wrap1[1]:.15g}"),
        (11, f"{p_wrap0[0]:.15g}"), (21, f"{p_wrap0[1]:.15g}"),
        (97, 0), (75, 0), (76, 1), (98, 1), (10, "275.0"), (20, "0.0"),

        # 0x34A: 傾いた長軸 (16, 12) の楕円弧 30..150 CCW
        (0, "HATCH"), (5, "34A"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbHatch"),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (210, "0.0"), (220, "0.0"), (230, "1.0"),
        (2, "SOLID"), (70, 1), (71, 0),
        (91, 1), (92, 1), (93, 2),
        (72, 3), (10, "310.0"), (20, "0.0"), (11, "16.0"), (21, "12.0"),
        (40, "0.5"), (50, "30.0"), (51, "150.0"), (73, 1),
        (72, 1), (10, f"{p_tilt1[0]:.15g}"), (20, f"{p_tilt1[1]:.15g}"),
        (11, f"{p_tilt0[0]:.15g}"), (21, f"{p_tilt0[1]:.15g}"),
        (97, 0), (75, 0), (76, 1), (98, 1), (10, "305.0"), (20, "6.0"),

        # 0x34B: 負の開始角 -30..60 CCW
        (0, "HATCH"), (5, "34B"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbHatch"),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (210, "0.0"), (220, "0.0"), (230, "1.0"),
        (2, "SOLID"), (70, 1), (71, 0),
        (91, 1), (92, 1), (93, 2),
        (72, 3), (10, "360.0"), (20, "0.0"), (11, "20.0"), (21, "0.0"),
        (40, "0.5"), (50, "-30.0"), (51, "60.0"), (73, 1),
        (72, 1), (10, f"{p_neg1[0]:.15g}"), (20, f"{p_neg1[1]:.15g}"),
        (11, f"{p_neg0[0]:.15g}"), (21, f"{p_neg0[1]:.15g}"),
        (97, 0), (75, 0), (76, 1), (98, 1), (10, "370.0"), (20, "0.0"),
    ]

    # 項目 6: 2D POLYLINE（開・閉+線種生成、標高・厚さ・幅・膨らみ・接線）と 3D Polygon Mesh
    entities += [
        (0, "POLYLINE"), (5, "350"), (330, "1F"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDb2dPolyline"), (66, 1),
        (10, "0.0"), (20, "0.0"), (30, "5.5"), (39, "1.25"),
        (70, 0), (40, "0.5"), (41, "1.0"),
        (0, "VERTEX"), (5, "351"), (330, "350"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDb2dVertex"),
        (10, "0.0"), (20, "30.0"), (30, "5.5"), (40, "2.0"), (41, "2.0"), (42, "0.5"), (70, 0),
        (0, "VERTEX"), (5, "352"), (330, "350"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDb2dVertex"),
        (10, "10.0"), (20, "30.0"), (30, "5.5"), (40, "1.5"), (41, "3.0"), (42, "-0.25"),
        (70, 2), (50, "35.0"),
        (0, "VERTEX"), (5, "353"), (330, "350"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDb2dVertex"),
        (10, "20.0"), (20, "40.0"), (30, "5.5"), (70, 0),
        (0, "SEQEND"), (5, "354"), (330, "350"), (100, "AcDbEntity"), (8, "0"),

        (0, "POLYLINE"), (5, "355"), (330, "1F"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDb2dPolyline"), (66, 1),
        (10, "0.0"), (20, "0.0"), (30, "-3.0"),
        (70, 129), (210, "0.0"), (220, "0.0"), (230, "-1.0"),
        (0, "VERTEX"), (5, "356"), (330, "355"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDb2dVertex"),
        (10, "30.0"), (20, "30.0"), (30, "-3.0"), (42, "1.0"), (70, 0),
        (0, "VERTEX"), (5, "357"), (330, "355"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDb2dVertex"),
        (10, "40.0"), (20, "30.0"), (30, "-3.0"), (70, 0),
        (0, "VERTEX"), (5, "358"), (330, "355"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDb2dVertex"),
        (10, "35.0"), (20, "40.0"), (30, "-3.0"), (70, 0),
        (0, "SEQEND"), (5, "359"), (330, "355"), (100, "AcDbEntity"), (8, "0"),

        # 3D Polygon Mesh 1 (開, 70=16, 2x3)
        (0, "POLYLINE"), (5, "360"), (330, "1F"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbPolygonMesh"), (66, 1),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (70, 16), (71, 2), (72, 3),
        (0, "VERTEX"), (5, "361"), (330, "360"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDbPolygonMeshVertex"),
        (10, "0.0"), (20, "60.0"), (30, "0.0"), (70, 64),
        (0, "VERTEX"), (5, "362"), (330, "360"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDbPolygonMeshVertex"),
        (10, "5.0"), (20, "60.0"), (30, "2.0"), (70, 64),
        (0, "VERTEX"), (5, "363"), (330, "360"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDbPolygonMeshVertex"),
        (10, "10.0"), (20, "60.0"), (30, "0.0"), (70, 64),
        (0, "VERTEX"), (5, "364"), (330, "360"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDbPolygonMeshVertex"),
        (10, "0.0"), (20, "70.0"), (30, "1.0"), (70, 64),
        (0, "VERTEX"), (5, "365"), (330, "360"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDbPolygonMeshVertex"),
        (10, "5.0"), (20, "70.0"), (30, "4.0"), (70, 64),
        (0, "VERTEX"), (5, "366"), (330, "360"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDbPolygonMeshVertex"),
        (10, "10.0"), (20, "70.0"), (30, "1.0"), (70, 64),
        (0, "SEQEND"), (5, "367"), (330, "360"), (100, "AcDbEntity"), (8, "0"),

        # 3D Polygon Mesh 2 (M/N 閉, 70=49=16|1|32, 2x2)
        (0, "POLYLINE"), (5, "370"), (330, "1F"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbPolygonMesh"), (66, 1),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (70, 49), (71, 2), (72, 2),
        (0, "VERTEX"), (5, "371"), (330, "370"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDbPolygonMeshVertex"),
        (10, "20.0"), (20, "60.0"), (30, "0.0"), (70, 64),
        (0, "VERTEX"), (5, "372"), (330, "370"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDbPolygonMeshVertex"),
        (10, "25.0"), (20, "60.0"), (30, "2.0"), (70, 64),
        (0, "VERTEX"), (5, "373"), (330, "370"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDbPolygonMeshVertex"),
        (10, "20.0"), (20, "65.0"), (30, "3.0"), (70, 64),
        (0, "VERTEX"), (5, "374"), (330, "370"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbVertex"), (100, "AcDbPolygonMeshVertex"),
        (10, "25.0"), (20, "65.0"), (30, "1.0"), (70, 64),
        (0, "SEQEND"), (5, "375"), (330, "370"), (100, "AcDbEntity"), (8, "0"),
    ]

    tags: list[tuple[int, object]] = [
        (0, "SECTION"), (2, "HEADER"),
        (9, "$ACADVER"), (1, "AC1032"),
        (9, "$DWGCODEPAGE"), (3, "ANSI_1252"),
        (9, "$HANDSEED"), (5, "2000"),
        (0, "ENDSEC"),
        (0, "SECTION"), (2, "TABLES"),
        (0, "TABLE"), (2, "VPORT"), (5, "8"), (330, "0"), (100, "AcDbSymbolTable"), (70, 3),
        *vports,
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "LTYPE"), (5, "5"), (330, "0"), (100, "AcDbSymbolTable"), (70, 3),
        (0, "LTYPE"), (5, "14"), (330, "5"), (100, "AcDbSymbolTableRecord"), (100, "AcDbLinetypeTableRecord"),
        (2, "ByBlock"), (70, 0), (3, ""), (72, 65), (73, 0), (40, "0.0"),
        (0, "LTYPE"), (5, "15"), (330, "5"), (100, "AcDbSymbolTableRecord"), (100, "AcDbLinetypeTableRecord"),
        (2, "ByLayer"), (70, 0), (3, ""), (72, 65), (73, 0), (40, "0.0"),
        (0, "LTYPE"), (5, "16"), (330, "5"), (100, "AcDbSymbolTableRecord"), (100, "AcDbLinetypeTableRecord"),
        (2, "Continuous"), (70, 0), (3, "Solid line"), (72, 65), (73, 0), (40, "0.0"),
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "LAYER"), (5, "2"), (330, "0"), (100, "AcDbSymbolTable"), (70, 1),
        (0, "LAYER"), (5, "10"), (330, "2"), (100, "AcDbSymbolTableRecord"), (100, "AcDbLayerTableRecord"),
        (2, "0"), (70, 0), (62, 7), (6, "Continuous"), (370, -3), (390, "F"),
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "STYLE"), (5, "3"), (330, "0"), (100, "AcDbSymbolTable"), (70, 1),
        (0, "STYLE"), (5, "11"), (330, "3"), (100, "AcDbSymbolTableRecord"), (100, "AcDbTextStyleTableRecord"),
        (2, "Standard"), (70, 0), (40, "0.0"), (41, "1.0"), (50, "0.0"), (71, 0), (42, "2.5"),
        (3, "arial.ttf"), (4, ""),
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "VIEW"), (5, "6"), (330, "0"), (100, "AcDbSymbolTable"), (70, 5),
        *views,
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "UCS"), (5, "7"), (330, "0"), (100, "AcDbSymbolTable"), (70, 3),
        *ucss,
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "APPID"), (5, "9"), (330, "0"), (100, "AcDbSymbolTable"), (70, 1),
        (0, "APPID"), (5, "12"), (330, "9"), (100, "AcDbSymbolTableRecord"), (100, "AcDbRegAppTableRecord"),
        (2, "ACAD"), (70, 0),
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "DIMSTYLE"), (5, "A"), (330, "0"), (100, "AcDbSymbolTable"), (70, 1),
        (100, "AcDbDimStyleTable"), (71, 0),
        (0, "DIMSTYLE"), (105, "2A"), (330, "A"), (100, "AcDbSymbolTableRecord"), (100, "AcDbDimStyleTableRecord"),
        (2, "Standard"), (70, 0), (40, "1.0"), (41, "2.5"), (42, "0.625"), (44, "1.25"),
        (140, "2.5"), (271, 2), (340, "11"),
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "BLOCK_RECORD"), (5, "1"), (330, "0"), (100, "AcDbSymbolTable"), (70, 3),
        (0, "BLOCK_RECORD"), (5, "1F"), (330, "1"), (100, "AcDbSymbolTableRecord"), (100, "AcDbBlockTableRecord"),
        (2, "*Model_Space"), (340, "22"),
        (0, "BLOCK_RECORD"), (5, "1B"), (330, "1"), (100, "AcDbSymbolTableRecord"), (100, "AcDbBlockTableRecord"),
        (2, "*Paper_Space"), (340, "23"),
        (0, "BLOCK_RECORD"), (5, "2B"), (330, "1"), (100, "AcDbSymbolTableRecord"), (100, "AcDbBlockTableRecord"),
        (2, "*Paper_Space0"), (340, "24"),
        (0, "ENDTAB"),
        (0, "ENDSEC"),
        (0, "SECTION"), (2, "BLOCKS"),
        (0, "BLOCK"), (5, "20"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbBlockBegin"),
        (2, "*Model_Space"), (70, 0), (10, "0.0"), (20, "0.0"), (30, "0.0"), (3, "*Model_Space"), (1, ""),
        (0, "ENDBLK"), (5, "21"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbBlockEnd"),
        (0, "BLOCK"), (5, "1C"), (330, "1B"), (100, "AcDbEntity"), (67, 1), (8, "0"), (100, "AcDbBlockBegin"),
        (2, "*Paper_Space"), (70, 0), (10, "0.0"), (20, "0.0"), (30, "0.0"), (3, "*Paper_Space"), (1, ""),
        (0, "ENDBLK"), (5, "1D"), (330, "1B"), (100, "AcDbEntity"), (67, 1), (8, "0"), (100, "AcDbBlockEnd"),
        (0, "BLOCK"), (5, "2C"), (330, "2B"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbBlockBegin"),
        (2, "*Paper_Space0"), (70, 0), (10, "0.0"), (20, "0.0"), (30, "0.0"), (3, "*Paper_Space0"), (1, ""),
        (0, "ENDBLK"), (5, "2D"), (330, "2B"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbBlockEnd"),
        (0, "ENDSEC"),
        (0, "SECTION"), (2, "ENTITIES"),
        *entities,
        (0, "ENDSEC"),
        (0, "SECTION"), (2, "OBJECTS"),
        (0, "DICTIONARY"), (5, "C"), (330, "0"), (100, "AcDbDictionary"), (281, 1),
        (3, "ACAD_GROUP"), (350, "D"),
        (3, "ACAD_LAYOUT"), (350, "1A"),
        (3, "ACAD_MLINESTYLE"), (350, "18"),
        (3, "ACAD_PLOTSTYLENAME"), (350, "E"),
        (3, "ZUMEN_TEST_DICT"), (350, "249"),
        (0, "DICTIONARY"), (5, "D"), (330, "C"), (100, "AcDbDictionary"), (281, 1),
        (0, "ACDBDICTIONARYWDFLT"), (5, "E"), (330, "C"), (100, "AcDbDictionary"), (281, 1),
        (3, "Normal"), (350, "F"), (100, "AcDbDictionaryWithDefault"), (340, "F"),
        (0, "ACDBPLACEHOLDER"), (5, "F"), (330, "E"),
        (0, "DICTIONARY"), (5, "18"), (330, "C"), (100, "AcDbDictionary"), (281, 1),
        (3, "Standard"), (350, "19"),
        *mlinestyle_dict_entries,
        (0, "MLINESTYLE"), (5, "19"), (330, "18"), (100, "AcDbMlineStyle"),
        (2, "Standard"), (70, 0), (3, ""), (62, 256), (51, "90.0"), (52, "90.0"), (71, 2),
        (49, "0.5"), (62, 256), (6, "BYLAYER"),
        (49, "-0.5"), (62, 256), (6, "BYLAYER"),
        *mlinestyle_objects,
        (0, "DICTIONARY"), (5, "249"), (330, "C"), (100, "AcDbDictionary"), (281, 1),
        (3, "ITEM156"), (350, "250"),
        *xrecord_obj,
        (0, "DICTIONARY"), (5, "1A"), (330, "C"), (100, "AcDbDictionary"), (281, 1),
        (3, "Model"), (350, "22"),
        (3, "Layout1"), (350, "23"),
        (3, "Layout2"), (350, "24"),
        (0, "LAYOUT"), (5, "22"), (330, "1A"),
        (100, "AcDbPlotSettings"),
        (1, ""), (2, "none_device"), (4, "Letter"), (6, ""),
        (40, "0.0"), (41, "0.0"), (42, "0.0"), (43, "0.0"),
        (44, "215.9"), (45, "279.4"), (46, "0.0"), (47, "0.0"),
        (48, "0.0"), (49, "0.0"), (140, "0.0"), (141, "0.0"),
        (142, "1.0"), (143, "1.0"), (70, 1712), (72, 0), (73, 0), (74, 0),
        (7, ""), (75, 0), (147, "1.0"), (148, "0.0"), (149, "0.0"),
        (100, "AcDbLayout"),
        (1, "Model"), (70, 1), (71, 0),
        (10, "0.0"), (20, "0.0"), (11, "12.0"), (21, "9.0"),
        (12, "0.0"), (22, "0.0"), (32, "0.0"),
        (14, "0.0"), (24, "0.0"), (34, "0.0"),
        (15, "0.0"), (25, "0.0"), (35, "0.0"),
        (146, "0.0"), (13, "0.0"), (23, "0.0"), (33, "0.0"),
        (16, "1.0"), (26, "0.0"), (36, "0.0"),
        (17, "0.0"), (27, "1.0"), (37, "0.0"),
        (76, 0), (330, "1F"),
        # 項目 8: Layout1 は 3 個の VIEWPORT を持ち、スクリプトで名前付き UCS（345=202）を設定する
        (0, "LAYOUT"), (5, "23"), (330, "1A"),
        (100, "AcDbPlotSettings"),
        (1, ""), (2, "none_device"), (4, "Letter"), (6, ""),
        (40, "0.0"), (41, "0.0"), (42, "0.0"), (43, "0.0"),
        (44, "215.9"), (45, "279.4"), (46, "0.0"), (47, "0.0"),
        (48, "0.0"), (49, "0.0"), (140, "0.0"), (141, "0.0"),
        (142, "1.0"), (143, "1.0"), (70, 688), (72, 0), (73, 0), (74, 0),
        (7, ""), (75, 0), (147, "1.0"), (148, "0.0"), (149, "0.0"),
        (100, "AcDbLayout"),
        (1, "Layout1"), (70, 1), (71, 1),
        (10, "0.0"), (20, "0.0"), (11, "12.0"), (21, "9.0"),
        (12, "0.0"), (22, "0.0"), (32, "0.0"),
        (14, "0.0"), (24, "0.0"), (34, "0.0"),
        (15, "0.0"), (25, "0.0"), (35, "0.0"),
        (146, "0.0"), (13, "0.0"), (23, "0.0"), (33, "0.0"),
        (16, "1.0"), (26, "0.0"), (36, "0.0"),
        (17, "0.0"), (27, "1.0"), (37, "0.0"),
        (76, 0), (330, "1B"), (331, "331"),
        # 項目 8: Layout2 は正投影の基準 UCS（76=1, 346=201）を持つ
        (0, "LAYOUT"), (5, "24"), (330, "1A"),
        (100, "AcDbPlotSettings"),
        (1, ""), (2, "none_device"), (4, "Letter"), (6, ""),
        (40, "0.0"), (41, "0.0"), (42, "0.0"), (43, "0.0"),
        (44, "215.9"), (45, "279.4"), (46, "0.0"), (47, "0.0"),
        (48, "0.0"), (49, "0.0"), (140, "0.0"), (141, "0.0"),
        (142, "1.0"), (143, "1.0"), (70, 688), (72, 0), (73, 0), (74, 0),
        (7, ""), (75, 0), (147, "1.0"), (148, "0.0"), (149, "0.0"),
        (100, "AcDbLayout"),
        (1, "Layout2"), (70, 1), (71, 2),
        (10, "0.0"), (20, "0.0"), (11, "12.0"), (21, "9.0"),
        (12, "0.0"), (22, "0.0"), (32, "0.0"),
        (14, "0.0"), (24, "0.0"), (34, "0.0"),
        (15, "0.0"), (25, "0.0"), (35, "0.0"),
        (146, "0.0"), (13, "5.0"), (23, "10.0"), (33, "0.0"),
        (16, "1.0"), (26, "0.0"), (36, "0.0"),
        (17, "0.0"), (27, "1.0"), (37, "0.0"),
        (76, 1), (330, "2B"), (346, "201"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ]
    return encode_dxf(tags)


def build_script(lines: list[str]) -> str:
    """AutoCAD Core Console 用の ASCII スクリプトを組み立てる。空行は含めない。"""
    full = [
        '(setvar "FILEDIA" 0)',
        '(setvar "CMDDIA" 0)',
        mark("open", '(getvar "DWGNAME")'),
        mark("dbmod", '(getvar "DBMOD")'),
        mark("version", '(getvar "ACADVER")', '(getvar "_VERNUM")'),
        *lines,
        mark("done"),
        "_.QUIT _Y",
    ]
    for line in full:
        if not line.strip() or not line.isascii():
            raise ValueError(f"不正なスクリプト行です: {line!r}")
    return "".join(line + "\r\n" for line in full)


def run_console(exe: Path, input_path: Path, lines: list[str], work_dir: Path, stem: str, timeout: int = 120) -> tuple[str, dict[str, str]]:
    """accoreconsole.exe をバッチ実行し、コンソール出力とマーカー辞書を返す。"""
    scr = work_dir / f"{stem}.scr"
    scr.write_text(build_script(lines), encoding="ascii", newline="")
    run = subprocess.run(
        [str(exe), "/i", str(input_path), "/s", str(scr)],
        cwd=work_dir,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        timeout=timeout,
    )
    text = decode(run.stdout)
    found = dict(markers(text))
    if run.returncode != 0 or "done" not in found:
        raise RuntimeError(f"accoreconsole failed: stem={stem} rc={run.returncode} markers={sorted(found)}")
    return text, found


def sha256_file(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify_roundtrip_dxf(ver: str, dxf_path: Path, area_343: float, view_modes: dict[str, str]) -> None:
    """書き戻した DWG を AutoCAD が再読・出力した DXF と面積・entget 結果を照合する。"""
    objs = parse_dxf_objects(dxf_path)

    def req_float(handle: str, code: int, expected: float, tol: float = 1e-6) -> None:
        vals = dxf_values(objs[handle], code)
        if not vals:
            raise AssertionError(f"{ver} 0x{handle} code {code} missing")
        got = float(vals[0])
        if abs(got - expected) > tol * max(1.0, abs(expected)):
            raise AssertionError(f"{ver} 0x{handle} code {code}: got {got}, expected {expected}")

    def req_int(handle: str, code: int, expected: int) -> None:
        vals = dxf_values(objs[handle], code)
        if not vals or int(vals[0]) != expected:
            raise AssertionError(f"{ver} 0x{handle} code {code}: got {vals}, expected {expected}")

    def req_text(handle: str, code: int, expected: str) -> None:
        vals = dxf_values(objs[handle], code)
        if not vals or vals[0] != expected:
            raise AssertionError(f"{ver} 0x{handle} code {code}: got {vals}, expected {expected}")

    # 1. TEXT 0x301: 書き換えた DataFlags フィールド
    req_text("301", 1, "EDITED_TXT")
    req_float("301", 50, 45.0)
    req_float("301", 51, 20.0)
    req_float("301", 41, 1.25)
    req_int("301", 71, 6)
    req_float("301", 30, 9.5)

    # 2. TRACE 0x312: 書き換えた 4 角・標高・厚さ
    req_float("312", 10, 22.0)
    req_float("312", 30, 6.5)
    req_float("312", 39, 3.5)

    # 3. MLINESTYLE 0x230: 入れ替えビットを反転（1->2, 32->64, 512->1024 など -> 1|2|32|64|512|1024 = 1635）
    req_int("230", 70, 1635)
    req_float("230", 51, 60.0)
    req_float("230", 52, 120.0)

    # 4. VIEWPORT 0x332: スナップ角 50 とねじれ角 51
    req_float("332", 50, 35.0)
    req_float("332", 51, 125.0)

    # 5. HATCH 0x343: 楕円弧の極角 45..135° と AutoCAD 計算面積の一致
    req_float("343", 50, EDITED_ELLIPSE_START_DEG, tol=1e-9)
    req_float("343", 51, EDITED_ELLIPSE_END_DEG, tol=1e-9)
    expected_area = ellipse_segment_area(ELLIPSE_A, ELLIPSE_RATIO, EDITED_ELLIPSE_START_DEG, EDITED_ELLIPSE_END_DEG)
    if abs(area_343 - expected_area) > 1e-6:
        raise AssertionError(f"{ver} 0x343 AREA: got {area_343}, expected {expected_area}")

    # 5b. HATCH 0x346: 画素の大きさ 47 の書き戻し
    req_float("346", 47, 0.5)

    # 6. 2D POLYLINE / VERTEX / 3D Mesh
    req_float("351", 40, 2.5)
    req_float("351", 41, 2.5)
    req_float("351", 42, 0.75)
    req_float("352", 50, 55.0)
    req_float("365", 30, 6.5)

    # 7. POINT 0x321: X 軸角度 50
    req_float("321", 50, 82.5)

    # 9. XRECORD 0x250: 1010 点（全版）と 160 64-bit 整数（R2010+）
    req_float("250", 1010, 11.25)
    req_float("250", 1020, 22.5)
    req_float("250", 1030, 33.75)
    if ver in ("r2010", "r2013", "r2018"):
        req_int("250", 160, 7777777777)

    # 10. VIEW 0x220 / VPORT 0x210 と、新規追加した VIEW（345・346 付き）
    # R2000/R2004 の DXFOUT は VIEW 71 のビット 1（透視）を落とすため、entget 値も確認する
    if int(view_modes["220"]) != 23:
        raise AssertionError(f"{ver} VIEW 0x220 entget 71: got {view_modes['220']}, expected 23")
    req_int("210", 71, 14)

    added_views = [
        o for o in objs.values()
        if o and o[0] == (0, "VIEW") and dxf_values(o, 2) in (["V_ADD_NAMED"], ["V_ADD_BASE"])
    ]
    if len(added_views) != 2:
        raise AssertionError(f"{ver}: expected 2 added VIEWs, found {len(added_views)}")
    by_name = {dxf_values(o, 2)[0]: o for o in added_views}
    if dxf_values(by_name["V_ADD_NAMED"], 345) != ["202"]:
        raise AssertionError(f"{ver} V_ADD_NAMED 345: {dxf_values(by_name['V_ADD_NAMED'], 345)}")
    if dxf_values(by_name["V_ADD_BASE"], 346) != ["201"]:
        raise AssertionError(f"{ver} V_ADD_BASE 346: {dxf_values(by_name['V_ADD_BASE'], 346)}")


def run_verification(exe: Path, output_dir: Path, run_cargo: bool = True) -> dict[str, object]:
    """全フェーズを実行して検証結果の要約辞書を返す。"""
    saved = output_dir / "saved"
    recheck = output_dir / "recheck"
    roundtrip = output_dir / "roundtrip"
    for d in (saved, recheck, roundtrip):
        d.mkdir(parents=True, exist_ok=True)

    seed = output_dir / "seed.dxf"
    seed.write_bytes(build_seed_dxf())

    # Phase 1: seed.dxf を開き、Layout1 の名前付き UCS とネイティブ TEXT を設定し、6 版を保存する
    seed_lines = [
        '(setvar "CTAB" "Layout1")',
        '(command "_.UCS" "_R" "UCS_NAMED")',
        '(setvar "CTAB" "Model")',
        '(entmake (list (cons 0 "TEXT") (cons 8 "0") (cons 10 (list 0.0 0.0 0.0)) (cons 40 2.5) (cons 1 "NATIVE_TXT") (cons 50 0.5)))',
        mark("audit-begin"),
        "_.AUDIT _N",
        mark("audit-end"),
        '(command "_.AREA" "_O" (handent "343"))',
        mark("area343", '(rtos (getvar "AREA") 2 10)'),
    ]
    for tag, ver, _ in READ_VERSIONS:
        dwg = saved / f"all156_{tag}.dwg"
        dxf = saved / f"all156_{tag}_ascii.dxf"
        seed_lines += [
            f'(command "_.SAVEAS" "{ver}" "{lisp_path(dwg)}")',
            f'(command "_.DXFOUT" "{lisp_path(dxf)}" "_V" "{ver}" "16")',
        ]
    text, found = run_console(exe, seed, seed_lines, output_dir, "seed")
    seed_audit = audit_counts(text, "audit-begin", "audit-end")
    if seed_audit != (0, 0):
        raise AssertionError(f"seed AUDIT _N != (0, 0): {seed_audit}")
    expected_init_area = ellipse_segment_area(
        ELLIPSE_A, ELLIPSE_RATIO, INITIAL_ELLIPSE_START_DEG, INITIAL_ELLIPSE_END_DEG
    )
    got_init_area = float(found["area343"])
    if abs(got_init_area - expected_init_area) > 1e-6:
        raise AssertionError(f"seed 0x343 AREA: got {got_init_area}, expected {expected_init_area}")

    # Phase 2: 保存した全 6 版 DWG を AutoCAD で開き直し、AUDIT = (0,0) と DBMOD = 0 と VIEW 71 を確かめる
    saved_hashes: dict[str, str] = {}
    for tag, _, _ in READ_VERSIONS:
        dwg = saved / f"all156_{tag}.dwg"
        saved_hashes[tag] = sha256_file(dwg)
        rc_lines = [
            mark("audit-begin"),
            "_.AUDIT _N",
            mark("audit-end"),
            mark("v220", '(itoa (cdr (assoc 71 (entget (handent "220")))))'),
            mark("v224", '(itoa (cdr (assoc 71 (entget (handent "224")))))'),
        ]
        rtext, rfound = run_console(exe, dwg, rc_lines, recheck, f"recheck_{tag}")
        raudit = audit_counts(rtext, "audit-begin", "audit-end")
        if rfound.get("dbmod") != "0" or raudit != (0, 0):
            raise AssertionError(f"recheck {tag}: dbmod={rfound.get('dbmod')} audit={raudit}")
        if rfound.get("v220") != "1" or rfound.get("v224") != "23":
            raise AssertionError(f"recheck {tag} VIEW 71: v220={rfound.get('v220')} v224={rfound.get('v224')}")

    # Phase 3: Rust 側の全項目 DWG vs DXF 照合と R2000..R2018 書き戻し出力の生成
    if run_cargo:
        env = os.environ.copy()
        env["CARGO_PROFILE_DEV_DEBUG"] = "0"
        env["ZUMEN_DWG156_VERIFY_DIR"] = str(output_dir)
        subprocess.run(
            ["cargo", "test", "-p", "zumen-acad", "--test", "dwg_inferred_156", "autocad_live_verify_and_roundtrip", "--", "--nocapture"],
            cwd=REPO_ROOT,
            env=env,
            check=True,
        )

    # Phase 4: 書き戻した R2000..R2018 DWG 5 ファイルを AutoCAD 2027 で開き直して監査・DXFOUT・面積照合する
    rt_hashes: dict[str, str] = {}
    for tag, ver, _ in WRITE_VERSIONS:
        rt_dwg = roundtrip / f"rt_{tag}.dwg"
        rt_dxf = roundtrip / f"rt_{tag}_autocad.dxf"
        rt_hashes[tag] = sha256_file(rt_dwg)
        rt_lines = [
            mark("audit-begin"),
            "_.AUDIT _N",
            mark("audit-end"),
            '(command "_.AREA" "_O" (handent "343"))',
            mark("area343", '(rtos (getvar "AREA") 2 10)'),
            mark("v220", '(itoa (cdr (assoc 71 (entget (handent "220")))))'),
            f'(command "_.DXFOUT" "{lisp_path(rt_dxf)}" "_V" "{ver}" "16")',
        ]
        t, m = run_console(exe, rt_dwg, rt_lines, roundtrip, f"verify_rt_{tag}")
        a = audit_counts(t, "audit-begin", "audit-end")
        if m.get("dbmod") != "0" or a != (0, 0):
            raise AssertionError(f"roundtrip {tag}: dbmod={m.get('dbmod')} audit={a}")
        verify_roundtrip_dxf(tag, rt_dxf, float(m["area343"]), {"220": m["v220"]})

    return {
        "autocad_version": found.get("version", ""),
        "seed_audit": seed_audit,
        "initial_area_343": got_init_area,
        "saved_sha256": saved_hashes,
        "roundtrip_sha256": rt_hashes,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("accoreconsole", type=Path, help="AutoCAD 2027 accoreconsole.exe のパス")
    parser.add_argument("output", type=Path, help="リポジトリ外の空の出力ディレクトリ")
    args = parser.parse_args()
    root = args.output.resolve()
    if root.is_relative_to(REPO_ROOT) or (root.exists() and any(root.iterdir())):
        parser.error("リポジトリ外の空の出力先を指定してください。")
    root.mkdir(parents=True, exist_ok=True)
    summary = run_verification(args.accoreconsole.resolve(), root)
    print(f"AutoCAD: {summary['autocad_version']}")
    print(f"seed AUDIT _N: {summary['seed_audit']}, initial HATCH 0x343 AREA: {summary['initial_area_343']:.10f}")
    for tag, digest in summary["saved_sha256"].items():
        print(f"  saved/{tag}:     sha256={digest}")
    for tag, digest in summary["roundtrip_sha256"].items():
        print(f"  roundtrip/{tag}: sha256={digest}")


if __name__ == "__main__":
    main()
