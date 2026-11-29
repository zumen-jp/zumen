"""HATCH 楕円弧・円弧境界の L2 読み書きを AutoCAD 2027 Core Console と公開 scene で校正する。

使い方:
    python -I xtask/verify/hatch_elliptic/verify.py [--zumen <zumen.exe>] [--exe <accoreconsole.exe>]
                                                    [--timeout <秒>] [--skip-roundtrip] [--json <出力JSON>]

ルール:
- 自作スクリプトと自作の最小 DXF のみを使い、製品付属ファイルは開かない・読まない。
- 一時ファイルはリポジトリ外（システムの TEMP）に置き、終了時に削除する。
- 標準出力・JSON 出力にはローカルのパスや製品の生メッセージを含めず、件数・実測値・SHA-256 のみを記録する。
"""

from __future__ import annotations

import argparse
import base64
import glob
import hashlib
import json
import math
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib

ROOT = Path(__file__).resolve().parents[3]
MARK = "@@zhl2"
SUMMARY_RE = re.compile(r"^\D*(\d+)\D+(\d+)$")
PDF_DPI_PER_MM = 600.0 / 25.4  # DWG To PDF.pc3 の内部座標 (0.12 = 72/600)

# ZMSC セクション番号（schema/scene.toml / crates/zumen-scene/src/layout.rs）
SEC_CHUNK_ORIGINS = 0
SEC_CHUNK_FACES = 3
SEC_FACE_RINGS = 10
SEC_FACE_UNITS = 11
SEC_RING_VERTICES = 12
SEC_FACE_XY = 13
SEC_UNIT_ENTITIES = 40
SEC_ENTITY_IDS = 45
SEC_STRINGS = 61

ELLIPSE_A = 20.0
ELLIPSE_RATIO = 0.4
ELLIPSE_ROT_DEG = 25.0
ARC_R = 15.0

CONTROL_TEMPLATE = """
0:SECTION 2:HEADER 9:$ACADVER 1:AC1015 9:$HANDSEED 5:FF 0:ENDSEC
0:SECTION 2:TABLES
0:TABLE 2:VPORT 5:8 330:0 100:AcDbSymbolTable 70:0 0:ENDTAB
0:TABLE 2:LTYPE 5:5 330:0 100:AcDbSymbolTable 70:3
0:LTYPE 5:14 330:5 100:AcDbSymbolTableRecord 100:AcDbLinetypeTableRecord 2:ByBlock 70:0 3: 72:65 73:0 40:0.0
0:LTYPE 5:15 330:5 100:AcDbSymbolTableRecord 100:AcDbLinetypeTableRecord 2:ByLayer 70:0 3: 72:65 73:0 40:0.0
0:LTYPE 5:16 330:5 100:AcDbSymbolTableRecord 100:AcDbLinetypeTableRecord 2:Continuous 70:0 3: 72:65 73:0 40:0.0
0:ENDTAB
0:TABLE 2:LAYER 5:2 330:0 100:AcDbSymbolTable 70:1
0:LAYER 5:10 330:2 100:AcDbSymbolTableRecord 100:AcDbLayerTableRecord 2:0 70:0 62:7 6:Continuous 370:-3 390:F
0:ENDTAB
0:TABLE 2:STYLE 5:3 330:0 100:AcDbSymbolTable 70:1
0:STYLE 5:11 330:3 100:AcDbSymbolTableRecord 100:AcDbTextStyleTableRecord 2:Standard 70:0 40:0.0 41:1.0 50:0.0 71:0 42:2.5 3:arial.ttf 4:
0:ENDTAB
0:TABLE 2:VIEW 5:6 330:0 100:AcDbSymbolTable 70:0 0:ENDTAB
0:TABLE 2:UCS 5:7 330:0 100:AcDbSymbolTable 70:0 0:ENDTAB
0:TABLE 2:APPID 5:9 330:0 100:AcDbSymbolTable 70:1
0:APPID 5:12 330:9 100:AcDbSymbolTableRecord 100:AcDbRegAppTableRecord 2:ACAD 70:0
0:ENDTAB
0:TABLE 2:DIMSTYLE 5:A 330:0 100:AcDbSymbolTable 70:0 100:AcDbDimStyleTable 0:ENDTAB
0:TABLE 2:BLOCK_RECORD 5:1 330:0 100:AcDbSymbolTable 70:2
0:BLOCK_RECORD 5:1F 330:1 100:AcDbSymbolTableRecord 100:AcDbBlockTableRecord 2:*Model_Space
0:BLOCK_RECORD 5:1B 330:1 100:AcDbSymbolTableRecord 100:AcDbBlockTableRecord 2:*Paper_Space
0:ENDTAB
0:ENDSEC
0:SECTION 2:BLOCKS
0:BLOCK 5:20 330:1F 100:AcDbEntity 8:0 100:AcDbBlockBegin 2:*Model_Space 70:0 10:0.0 20:0.0 30:0.0 3:*Model_Space 1:
0:ENDBLK 5:21 330:1F 100:AcDbEntity 8:0 100:AcDbBlockEnd
0:BLOCK 5:1C 330:1B 100:AcDbEntity 67:1 8:0 100:AcDbBlockBegin 2:*Paper_Space 70:0 10:0.0 20:0.0 30:0.0 3:*Paper_Space 1:
0:ENDBLK 5:1D 330:1B 100:AcDbEntity 67:1 8:0 100:AcDbBlockEnd
0:ENDSEC
0:SECTION 2:ENTITIES
0:CIRCLE 5:30 330:1F 100:AcDbEntity 8:0 100:AcDbCircle 10:0.0 20:0.0 30:0.0 40:1.0 {circle}
0:ENDSEC
0:SECTION 2:OBJECTS
0:DICTIONARY 5:C 330:0 100:AcDbDictionary 281:1 3:ACAD_GROUP 350:D 3:ACAD_PLOTSTYLENAME 350:E
0:DICTIONARY 5:D 330:C 100:AcDbDictionary 281:1
0:ACDBDICTIONARYWDFLT 5:E 330:C 100:AcDbDictionary 281:1 3:Normal 350:F 100:AcDbDictionaryWithDefault 340:F
0:ACDBPLACEHOLDER 5:F 330:E
0:ENDSEC 0:EOF
"""
ZERO_NORMAL = "210:0.0 220:0.0 230:0.0"


def find_exe(given: str | None) -> Path | None:
    for candidate in (given, os.environ.get("ZUMEN_ACCORECONSOLE")):
        if candidate:
            return Path(candidate) if Path(candidate).is_file() else None
    root = os.environ.get("ProgramFiles", r"C:\Program Files")
    found = sorted(glob.glob(os.path.join(root, "Autodesk", "AutoCAD *", "accoreconsole.exe")))
    return Path(found[-1]) if found else None


def lisp_path(path: Path) -> str:
    return str(path).replace("\\", "/")


def control_dxf(circle: str) -> bytes:
    tokens = CONTROL_TEMPLATE.format(circle=circle).split()
    return "".join(f"{c}\n{v}\n" for c, _, v in (t.partition(":") for t in tokens)).encode("ascii")


def polar_deg_to_param_deg(polar_deg: float, ratio: float) -> float:
    """楕円の長軸からの極角（度）を離心角（度）に換算する。"""
    if ratio == 1.0:
        return polar_deg
    rem = polar_deg % 180.0
    if rem == 0.0 or rem == 90.0:
        return polar_deg
    rad = math.radians(rem)
    s, c = math.sin(rad), math.cos(rad)
    return polar_deg + math.degrees(math.atan2((1.0 - ratio) * s * c, ratio * c * c + s * s))


def ellipse_point_polar(
    cx: float,
    cy: float,
    mx: float,
    my: float,
    ratio: float,
    polar_deg: float,
) -> tuple[float, float]:
    """楕円上の点（中心・長軸ベクトル・短軸比・長軸からの反時計回り極角）。"""
    a = math.hypot(mx, my)
    b = a * ratio
    ang = math.atan2(my, mx)
    t = math.radians(polar_deg_to_param_deg(polar_deg, ratio))
    lx = a * math.cos(t)
    ly = b * math.sin(t)
    return (
        cx + lx * math.cos(ang) - ly * math.sin(ang),
        cy + lx * math.sin(ang) + ly * math.cos(ang),
    )


def expected_segment_area(
    kind: str,
    a: float,
    ratio: float,
    start_dxf: float,
    end_dxf: float,
    ccw: bool,
) -> float:
    """DXF 境界辺（楕円弧または円弧）と弦（または全周）で囲まれる理論面積。"""
    ps = start_dxf if ccw else 360.0 - start_dxf
    pe = end_dxf if ccw else 360.0 - end_dxf
    if kind == "elliptic":
        ts = polar_deg_to_param_deg(ps, ratio)
        te = ts + (pe - ps) if abs(pe - ps) == 360.0 else polar_deg_to_param_deg(pe, ratio)
        b = a * ratio
    else:
        ts, te = ps, pe
        b = a
    if abs(te - ts) >= 360.0:
        return math.pi * a * b
    sweep_deg = (te - ts) % 360.0 if ccw else (ts - te) % 360.0
    if sweep_deg == 0.0:
        return math.pi * a * b
    dt = math.radians(sweep_deg)
    return 0.5 * a * b * (dt - math.sin(dt))


def case_specs() -> list[dict[str, object]]:
    """校正に使う HATCH 楕円弧・円弧の 10 ケース定義を返す。"""
    rot = math.radians(ELLIPSE_ROT_DEG)
    rx, ry = ELLIPSE_A * math.cos(rot), ELLIPSE_A * math.sin(rot)
    return [
        {"name": "rot25_ccw_30_150", "handle": "301", "kind": "elliptic", "cx": 30.0, "cy": 30.0, "mx": rx, "my": ry, "ratio": ELLIPSE_RATIO, "start": 30.0, "end": 150.0, "ccw": True, "full": False},
        {"name": "rot25_ccw_300_60", "handle": "302", "kind": "elliptic", "cx": 80.0, "cy": 30.0, "mx": rx, "my": ry, "ratio": ELLIPSE_RATIO, "start": 300.0, "end": 60.0, "ccw": True, "full": False},
        {"name": "rot25_ccw_300_420", "handle": "303", "kind": "elliptic", "cx": 130.0, "cy": 30.0, "mx": rx, "my": ry, "ratio": ELLIPSE_RATIO, "start": 300.0, "end": 420.0, "ccw": True, "full": False},
        {"name": "rot25_cw_20_110", "handle": "304", "kind": "elliptic", "cx": 180.0, "cy": 30.0, "mx": rx, "my": ry, "ratio": ELLIPSE_RATIO, "start": 20.0, "end": 110.0, "ccw": False, "full": False},
        {"name": "rot25_cw_300_60", "handle": "305", "kind": "elliptic", "cx": 30.0, "cy": 80.0, "mx": rx, "my": ry, "ratio": ELLIPSE_RATIO, "start": 300.0, "end": 60.0, "ccw": False, "full": False},
        {"name": "unrot_cw_110_20", "handle": "306", "kind": "elliptic", "cx": 80.0, "cy": 80.0, "mx": ELLIPSE_A, "my": 0.0, "ratio": ELLIPSE_RATIO, "start": 110.0, "end": 20.0, "ccw": False, "full": False},
        {"name": "unrot_cw_neg30_60", "handle": "307", "kind": "elliptic", "cx": 130.0, "cy": 80.0, "mx": ELLIPSE_A, "my": 0.0, "ratio": ELLIPSE_RATIO, "start": -30.0, "end": 60.0, "ccw": False, "full": False},
        {"name": "rot25_full_ccw", "handle": "308", "kind": "elliptic", "cx": 180.0, "cy": 80.0, "mx": rx, "my": ry, "ratio": ELLIPSE_RATIO, "start": 0.0, "end": 360.0, "ccw": True, "full": True},
        {"name": "rot25_full_cw", "handle": "309", "kind": "elliptic", "cx": 30.0, "cy": 130.0, "mx": rx, "my": ry, "ratio": ELLIPSE_RATIO, "start": 0.0, "end": 360.0, "ccw": False, "full": True},
        {"name": "arc_cw_20_110", "handle": "30A", "kind": "arc", "cx": 80.0, "cy": 130.0, "mx": ARC_R, "my": 0.0, "ratio": 1.0, "start": 20.0, "end": 110.0, "ccw": False, "full": False},
    ]


def encode_tags(tags: list[tuple[int, object]]) -> bytes:
    return "".join(f"{c}\n{v}\n" for c, v in tags).encode("ascii")


def build_seed_dxf(specs: list[dict[str, object]] | None = None) -> bytes:
    """10 通りの HATCH 楕円弧・円弧境界を含む R2010 ASCII DXF を作る。"""
    specs = specs if specs is not None else case_specs()
    entities: list[tuple[int, object]] = []
    for sp in specs:
        cx, cy = float(sp["cx"]), float(sp["cy"])
        mx, my = float(sp["mx"]), float(sp["my"])
        ratio = float(sp["ratio"])
        start, end = float(sp["start"]), float(sp["end"])
        ccw = bool(sp["ccw"])
        full = bool(sp["full"])
        entities += [
            (0, "HATCH"), (5, sp["handle"]), (330, "1F"), (100, "AcDbEntity"), (8, "0"),
            (100, "AcDbHatch"),
            (10, "0.0"), (20, "0.0"), (30, "0.0"), (210, "0.0"), (220, "0.0"), (230, "1.0"),
            (2, "SOLID"), (70, 1), (71, 0),
            (91, 1), (92, 1), (93, 1 if full else 2),
        ]
        if sp["kind"] == "elliptic":
            entities += [
                (72, 3), (10, f"{cx:.15g}"), (20, f"{cy:.15g}"),
                (11, f"{mx:.15g}"), (21, f"{my:.15g}"),
                (40, f"{ratio:.15g}"), (50, f"{start:.15g}"), (51, f"{end:.15g}"),
                (73, 1 if ccw else 0),
            ]
            if not full:
                ps = start if ccw else 360.0 - start
                pe = end if ccw else 360.0 - end
                p0 = ellipse_point_polar(cx, cy, mx, my, ratio, ps)
                p1 = ellipse_point_polar(cx, cy, mx, my, ratio, pe)
                entities += [
                    (72, 1), (10, f"{p1[0]:.15g}"), (20, f"{p1[1]:.15g}"),
                    (11, f"{p0[0]:.15g}"), (21, f"{p0[1]:.15g}"),
                ]
        else:
            r = math.hypot(mx, my)
            entities += [
                (72, 2), (10, f"{cx:.15g}"), (20, f"{cy:.15g}"),
                (40, f"{r:.15g}"), (50, f"{start:.15g}"), (51, f"{end:.15g}"),
                (73, 1 if ccw else 0),
            ]
            if not full:
                ps = start if ccw else 360.0 - start
                pe = end if ccw else 360.0 - end
                p0 = (cx + r * math.cos(math.radians(ps)), cy + r * math.sin(math.radians(ps)))
                p1 = (cx + r * math.cos(math.radians(pe)), cy + r * math.sin(math.radians(pe)))
                entities += [
                    (72, 1), (10, f"{p1[0]:.15g}"), (20, f"{p1[1]:.15g}"),
                    (11, f"{p0[0]:.15g}"), (21, f"{p0[1]:.15g}"),
                ]
        entities += [
            (97, 0), (75, 0), (76, 1), (98, 1), (10, f"{cx:.15g}"), (20, f"{cy:.15g}"),
        ]

    tags: list[tuple[int, object]] = [
        (0, "SECTION"), (2, "HEADER"),
        (9, "$ACADVER"), (1, "AC1024"),
        (9, "$DWGCODEPAGE"), (3, "ANSI_932"),
        (9, "$INSUNITS"), (70, "4"),
        (9, "$HANDSEED"), (5, "1000"),
        (0, "ENDSEC"),
        (0, "SECTION"), (2, "TABLES"),
        (0, "TABLE"), (2, "VPORT"), (5, "8"), (330, "0"), (100, "AcDbSymbolTable"), (70, "0"), (0, "ENDTAB"),
        (0, "TABLE"), (2, "LTYPE"), (5, "5"), (330, "0"), (100, "AcDbSymbolTable"), (70, "3"),
        (0, "LTYPE"), (5, "14"), (330, "5"), (100, "AcDbSymbolTableRecord"), (100, "AcDbLinetypeTableRecord"),
        (2, "ByBlock"), (70, "0"), (3, ""), (72, "65"), (73, "0"), (40, "0.0"),
        (0, "LTYPE"), (5, "15"), (330, "5"), (100, "AcDbSymbolTableRecord"), (100, "AcDbLinetypeTableRecord"),
        (2, "ByLayer"), (70, "0"), (3, ""), (72, "65"), (73, "0"), (40, "0.0"),
        (0, "LTYPE"), (5, "16"), (330, "5"), (100, "AcDbSymbolTableRecord"), (100, "AcDbLinetypeTableRecord"),
        (2, "Continuous"), (70, "0"), (3, ""), (72, "65"), (73, "0"), (40, "0.0"),
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "LAYER"), (5, "2"), (330, "0"), (100, "AcDbSymbolTable"), (70, "1"),
        (0, "LAYER"), (5, "10"), (330, "2"), (100, "AcDbSymbolTableRecord"), (100, "AcDbLayerTableRecord"),
        (2, "0"), (70, "0"), (62, "7"), (6, "Continuous"), (370, "-3"), (390, "F"),
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "STYLE"), (5, "3"), (330, "0"), (100, "AcDbSymbolTable"), (70, "1"),
        (0, "STYLE"), (5, "11"), (330, "3"), (100, "AcDbSymbolTableRecord"), (100, "AcDbTextStyleTableRecord"),
        (2, "Standard"), (70, "0"), (40, "0.0"), (41, "1.0"), (50, "0.0"), (71, "0"), (42, "2.5"),
        (3, "arial.ttf"), (4, ""),
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "VIEW"), (5, "6"), (330, "0"), (100, "AcDbSymbolTable"), (70, "0"), (0, "ENDTAB"),
        (0, "TABLE"), (2, "UCS"), (5, "7"), (330, "0"), (100, "AcDbSymbolTable"), (70, "0"), (0, "ENDTAB"),
        (0, "TABLE"), (2, "APPID"), (5, "9"), (330, "0"), (100, "AcDbSymbolTable"), (70, "1"),
        (0, "APPID"), (5, "12"), (330, "9"), (100, "AcDbSymbolTableRecord"), (100, "AcDbRegAppTableRecord"),
        (2, "ACAD"), (70, "0"),
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "DIMSTYLE"), (5, "A"), (330, "0"), (100, "AcDbSymbolTable"), (70, "1"),
        (100, "AcDbDimStyleTable"), (71, "0"),
        (0, "DIMSTYLE"), (105, "2A"), (330, "A"), (100, "AcDbSymbolTableRecord"), (100, "AcDbDimStyleTableRecord"),
        (2, "Standard"), (70, "0"), (40, "1.0"), (41, "2.5"), (42, "0.625"), (44, "1.25"),
        (140, "2.5"), (271, "2"), (340, "11"),
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "BLOCK_RECORD"), (5, "1"), (330, "0"), (100, "AcDbSymbolTable"), (70, "2"),
        (0, "BLOCK_RECORD"), (5, "1F"), (330, "1"), (100, "AcDbSymbolTableRecord"), (100, "AcDbBlockTableRecord"), (2, "*Model_Space"),
        (0, "BLOCK_RECORD"), (5, "1B"), (330, "1"), (100, "AcDbSymbolTableRecord"), (100, "AcDbBlockTableRecord"), (2, "*Paper_Space"),
        (0, "ENDTAB"), (0, "ENDSEC"),
        (0, "SECTION"), (2, "BLOCKS"),
        (0, "BLOCK"), (5, "20"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbBlockBegin"),
        (2, "*Model_Space"), (70, "0"), (10, "0.0"), (20, "0.0"), (30, "0.0"), (3, "*Model_Space"), (1, ""),
        (0, "ENDBLK"), (5, "21"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbBlockEnd"),
        (0, "BLOCK"), (5, "1C"), (330, "1B"), (100, "AcDbEntity"), (67, "1"), (8, "0"), (100, "AcDbBlockBegin"),
        (2, "*Paper_Space"), (70, "0"), (10, "0.0"), (20, "0.0"), (30, "0.0"), (3, "*Paper_Space"), (1, ""),
        (0, "ENDBLK"), (5, "1D"), (330, "1B"), (100, "AcDbEntity"), (67, "1"), (8, "0"), (100, "AcDbBlockEnd"),
        (0, "ENDSEC"),
        (0, "SECTION"), (2, "ENTITIES"),
    ] + entities + [
        (0, "ENDSEC"),
        (0, "SECTION"), (2, "OBJECTS"),
        (0, "DICTIONARY"), (5, "C"), (330, "0"), (100, "AcDbDictionary"), (281, "1"),
        (3, "ACAD_GROUP"), (350, "D"), (3, "ACAD_PLOTSTYLENAME"), (350, "E"),
        (0, "DICTIONARY"), (5, "D"), (330, "C"), (100, "AcDbDictionary"), (281, "1"),
        (0, "ACDBDICTIONARYWDFLT"), (5, "E"), (330, "C"), (100, "AcDbDictionary"), (281, "1"),
        (3, "Normal"), (350, "F"), (100, "AcDbDictionaryWithDefault"), (340, "F"),
        (0, "ACDBPLACEHOLDER"), (5, "F"), (330, "E"),
        (0, "ENDSEC"), (0, "EOF"),
    ]
    return encode_tags(tags)


def decode_console(raw: bytes) -> str:
    if raw.count(b"\0") > len(raw) // 4:
        return raw.decode("utf-16-le", "replace")
    return raw.decode("mbcs" if os.name == "nt" else "utf-8", "replace")


def console_lines(text: str) -> list[str]:
    return [line.rstrip("\r").rpartition("\r")[2].strip() for line in text.split("\n")]


def parse_audit(text: str) -> tuple[int, int] | None:
    lines = console_lines(text)
    try:
        i = lines.index(f"{MARK} audit-begin")
        j = lines.index(f"{MARK} audit-end", i)
    except ValueError:
        return None
    matches = [m for m in (SUMMARY_RE.match(line) for line in lines[i + 1 : j]) if m]
    if not matches:
        return None
    errors, fixed = int(matches[-1][1]), int(matches[-1][2])
    return (errors, fixed) if fixed <= errors else None


def parse_pdf_filled_polys(pdf_bytes: bytes) -> list[list[tuple[float, float]]]:
    """DWG To PDF.pc3 出力から塗りつぶし多角形（mm 座標）を抽出する。"""
    polys: list[list[tuple[float, float]]] = []
    for m in re.finditer(rb"(\d+)\s+0\s+obj\s*<<(.*?)>>\s*stream\r?\n(.*?)\r?\nendstream", pdf_bytes, re.S):
        hdr = m.group(2).decode("latin-1", "replace")
        dec = m.group(3)
        if "/FlateDecode" in hdr:
            try:
                dec = zlib.decompress(dec)
            except Exception:
                continue
        text = dec.decode("latin-1", "replace")
        tokens = text.split()
        stack: list[str] = []
        cur: list[tuple[float, float]] = []
        for tok in tokens:
            if tok in ("m", "l"):
                if len(stack) >= 2:
                    x = float(stack[-2]) / PDF_DPI_PER_MM
                    y = float(stack[-1]) / PDF_DPI_PER_MM
                    if tok == "m":
                        cur = [(x, y)]
                    else:
                        cur.append((x, y))
                stack.clear()
            elif tok in ("f", "f*", "F", "b", "b*", "B", "B*"):
                stack.clear()
                if len(cur) >= 3:
                    polys.append(cur)
                cur = []
            elif tok in ("S", "s", "n"):
                stack.clear()
                cur = []
            elif tok in ("h", "q", "Q", "rg", "RG", "w", "J", "j", "M", "cm", "gs", "BDC", "EMC", "Do", "re", "W", "W*"):
                stack.clear()
            else:
                stack.append(tok)
    return polys


def parse_zmsc_faces(blob: bytes) -> dict[str, list[list[tuple[float, float]]]]:
    """ZMSC シーンバイナリから要素 ID ごとの面の輪（頂点列）を抽出する。"""
    if len(blob) < 16 or blob[:4] != b"ZMSC":
        raise ValueError("ZMSC ヘッダーが不正")
    _, _, _, n_sections = struct.unpack_from("<HHII", blob, 4)
    table = [struct.unpack_from("<II", blob, 16 + 8 * i) for i in range(n_sections)]

    def sec(idx: int) -> bytes:
        off, length = table[idx]
        return blob[off : off + length]

    def u32s(idx: int) -> list[int]:
        b = sec(idx)
        return list(struct.unpack(f"<{len(b) // 4}I", b)) if b else []

    def f32s(idx: int) -> list[float]:
        b = sec(idx)
        return list(struct.unpack(f"<{len(b) // 4}f", b)) if b else []

    def f64s(idx: int) -> list[float]:
        b = sec(idx)
        return list(struct.unpack(f"<{len(b) // 8}d", b)) if b else []

    strings_raw = sec(SEC_STRINGS)
    entity_ids_raw = u32s(SEC_ENTITY_IDS)
    unit_entities = u32s(SEC_UNIT_ENTITIES)
    chunk_origins = f64s(SEC_CHUNK_ORIGINS)
    chunk_faces = u32s(SEC_CHUNK_FACES)
    face_rings = u32s(SEC_FACE_RINGS)
    face_units = u32s(SEC_FACE_UNITS)
    ring_vertices = u32s(SEC_RING_VERTICES)
    face_xy = f32s(SEC_FACE_XY)

    out: dict[str, list[list[tuple[float, float]]]] = {}
    n_chunks = len(chunk_origins) // 2
    for ci in range(n_chunks):
        ox, oy = chunk_origins[2 * ci], chunk_origins[2 * ci + 1]
        f_start = chunk_faces[ci]
        f_end = chunk_faces[ci + 1] if ci + 1 < n_chunks else len(face_rings)
        for fi in range(f_start, f_end):
            r_start = face_rings[fi]
            r_end = face_rings[fi + 1] if fi + 1 < len(face_rings) else len(ring_vertices)
            ent_idx = unit_entities[face_units[fi]]
            s_off, s_len = entity_ids_raw[2 * ent_idx], entity_ids_raw[2 * ent_idx + 1]
            eid = strings_raw[s_off : s_off + s_len].decode("utf-8", "replace")
            rings = []
            for ri in range(r_start, r_end):
                v_start = ring_vertices[ri]
                v_end = ring_vertices[ri + 1] if ri + 1 < len(ring_vertices) else len(face_xy) // 2
                pts = [(ox + face_xy[2 * vi], oy + face_xy[2 * vi + 1]) for vi in range(v_start, v_end)]
                rings.append(pts)
            out[eid] = rings
    return out


def poly_area(pts: list[tuple[float, float]]) -> float:
    area = 0.0
    n = len(pts)
    for i in range(n):
        x0, y0 = pts[i]
        x1, y1 = pts[(i + 1) % n]
        area += x0 * y1 - x1 * y0
    return abs(0.5 * area)


def point_to_segment_dist(p: tuple[float, float], a: tuple[float, float], b: tuple[float, float]) -> float:
    px, py = p
    ax, ay = a
    bx, by = b
    dx, dy = bx - ax, by - ay
    d2 = dx * dx + dy * dy
    if d2 == 0.0:
        return math.hypot(px - ax, py - ay)
    t = max(0.0, min(1.0, ((px - ax) * dx + (py - ay) * dy) / d2))
    return math.hypot(px - (ax + t * dx), py - (ay + t * dy))


def point_to_ring_dist(p: tuple[float, float], ring: list[tuple[float, float]]) -> float:
    n = len(ring)
    return min(point_to_segment_dist(p, ring[i], ring[(i + 1) % n]) for i in range(n))


def point_in_ring(p: tuple[float, float], ring: list[tuple[float, float]]) -> bool:
    px, py = p
    inside = False
    n = len(ring)
    for i in range(n):
        x0, y0 = ring[i]
        x1, y1 = ring[(i + 1) % n]
        if (y0 > py) != (y1 > py):
            x_int = x0 + (py - y0) * (x1 - x0) / (y1 - y0)
            if px < x_int:
                inside = not inside
    return inside


def bbox_of(pts: list[tuple[float, float]]) -> tuple[float, float, float, float]:
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    return (min(xs), min(ys), max(xs), max(ys))


def bbox_max_diff(a: tuple[float, float, float, float], b: tuple[float, float, float, float]) -> float:
    return max(abs(x - y) for x, y in zip(a, b))


class ZumenClient:
    def __init__(self, exe: Path):
        self.proc = subprocess.Popen(
            [str(exe.resolve()), "serve", "--stdio"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
        )
        self.seq = 0
        self.rpc("session_new", {})

    def rpc(self, method: str, params: dict) -> dict:
        self.seq += 1
        assert self.proc.stdin and self.proc.stdout
        self.proc.stdin.write(
            (json.dumps({"jsonrpc": "2.0", "id": self.seq, "method": method, "params": params}) + "\n").encode("utf-8")
        )
        self.proc.stdin.flush()
        msg = json.loads(self.proc.stdout.readline())
        if "error" in msg:
            raise RuntimeError(f"{method}: {msg['error']}")
        return msg["result"]

    def faces(self, name: str, data: bytes, tolerance: float = 0.0001) -> dict[str, list[list[tuple[float, float]]]]:
        self.rpc("push", {"name": name, "base64": base64.b64encode(data).decode("ascii")})
        r = self.rpc("call", {"request": {"v": 1, "op": "open", "input": name}})
        if r["status"] != "ok":
            raise RuntimeError(f"open {name}: {r}")
        doc = json.loads(r["response"])["result"]["doc"]
        try:
            d = self.rpc("call", {"request": {"v": 1, "op": "drawing", "doc": doc}})
            if d["status"] != "ok":
                raise RuntimeError(f"drawing {name}: {d}")
            space_id = json.loads(d["response"])["result"]["spaces"][0]["id"]
            s = self.rpc("call", {"request": {"v": 1, "op": "scene", "doc": doc, "from": space_id, "tolerance": tolerance}})
            if s["status"] != "ok":
                raise RuntimeError(f"scene {name}: {s}")
            resp = json.loads(s["response"])
            blob = base64.b64decode(self.rpc("take", {"blob": resp["blobs"][0]["id"]})["base64"])
            return parse_zmsc_faces(blob)
        finally:
            self.rpc("call", {"request": {"v": 1, "op": "close", "doc": doc}})

    def close(self) -> None:
        if self.proc.stdin:
            self.proc.stdin.close()
        self.proc.wait()


class Runner:
    def __init__(self, exe: Path, work: Path, timeout: int):
        self.exe = exe
        self.work = work
        self.timeout = timeout
        self.seq = 0

    def run(self, input_path: Path, extra_lines: list[str]) -> dict[str, object]:
        self.seq += 1
        sub = self.work / f"run_{self.seq:04d}"
        sub.mkdir(parents=True)
        lines = [
            '(setvar "FILEDIA" 0)',
            '(setvar "CMDDIA" 0)',
            f'(progn (princ "\\n{MARK} open ") (princ (getvar "DWGNAME")) (princ "\\n") (princ))',
            f'(progn (princ "\\n{MARK} dbmod ") (princ (getvar "DBMOD")) (princ "\\n") (princ))',
            f'(progn (princ "\\n{MARK} version ") (princ (getvar "ACADVER")) (princ " ") (princ (getvar "_VERNUM")) (princ "\\n") (princ))',
            f'(progn (princ "\\n{MARK} audit-begin\\n") (princ))',
            "_.AUDIT _N",
            f'(progn (princ "\\n{MARK} audit-end\\n") (princ))',
            *extra_lines,
            f'(progn (princ "\\n{MARK} done\\n") (princ))',
            "_.QUIT _Y",
        ]
        scr = sub / "run.scr"
        scr.write_text("\r\n".join(lines) + "\r\n", encoding="ascii", newline="")
        log = sub / "console.log"
        with open(log, "wb") as f:
            r = subprocess.run(
                [str(self.exe), "/i", str(input_path), "/s", str(scr)],
                cwd=sub,
                stdin=subprocess.DEVNULL,
                stdout=f,
                stderr=subprocess.STDOUT,
                timeout=self.timeout,
            )
        text = decode_console(log.read_bytes()).replace("\r\n", "\n")
        marks = {}
        for line in console_lines(text):
            if line.startswith(MARK + " "):
                k, _, v = line[len(MARK) + 1 :].partition(" ")
                marks[k] = v.strip()
        return {
            "sub": sub,
            "exit": r.returncode,
            "opened": "open" in marks,
            "dbmod": marks.get("dbmod", ""),
            "version": marks.get("version", ""),
            "audit": parse_audit(text) if "open" in marks else None,
            "marks": marks,
        }


def run_suite(zumen_exe: Path, autocad_exe: Path, timeout: int, run_roundtrip: bool) -> dict[str, object]:
    work = Path(tempfile.mkdtemp(prefix="zumen-hatch-l2-"))
    z = ZumenClient(zumen_exe)
    try:
        runner = Runner(autocad_exe, work, timeout)
        bad_path = work / "ctrl_bad.dxf"
        good_path = work / "ctrl_good.dxf"
        bad_path.write_bytes(control_dxf(ZERO_NORMAL))
        good_path.write_bytes(control_dxf(""))
        bad = runner.run(bad_path, [])
        good = runner.run(good_path, [])
        if not bad["opened"] or not good["opened"] or not bad["audit"] or bad["audit"][0] < 1 or good["audit"] != (0, 0):
            raise RuntimeError(f"AUDIT 校正失敗: bad={bad['audit']} good={good['audit']}")

        specs = case_specs()
        seed_dxf_bytes = build_seed_dxf(specs)
        seed_dxf_path = work / "seed.dxf"
        seed_dxf_path.write_bytes(seed_dxf_bytes)

        # Phase 1: AutoCAD で開き、AUDIT・全 10 件の AREA・R2000/R2004/R2018 DWG 保存・DWG To PDF.pc3 印刷を行う
        phase1_lines: list[str] = []
        for sp in specs:
            h = sp["handle"]
            name = sp["name"]
            phase1_lines.append(f'(command "_.AREA" "_O" (handent "{h}"))')
            phase1_lines.append(
                f'(progn (princ "\\n{MARK} area_{name} ") (princ (rtos (getvar "AREA") 2 10)) (princ "\\n") (princ))'
            )
        dwg_versions = [("r2000", "2000"), ("r2004", "2004"), ("r2018", "2018")]
        for tag, ver in dwg_versions:
            phase1_lines.append(f'(command "_.SAVEAS" "{ver}" "{lisp_path(work / f"seed_{tag}.dwg")}")')
        phase1_lines += [
            "_.-PLOT", "_Y", "Model", "DWG To PDF.pc3", "", "_M", "_L", "_N",
            "_W", "0,0", "220,160", "1:1", "0,0", "_Y", ".", "_Y", "_A", "seed.pdf", "_N", "_Y",
        ]
        p1 = runner.run(seed_dxf_path, phase1_lines)
        if not p1["opened"] or p1["audit"] != (0, 0):
            raise RuntimeError(f"seed AUDIT 失敗: {p1['audit']}")

        pdf_polys = parse_pdf_filled_polys((p1["sub"] / "seed.pdf").read_bytes())
        if not pdf_polys:
            raise RuntimeError("seed.pdf から塗り多角形を抽出できなかった")

        grouped_pdf: dict[str, list[tuple[float, float]]] = {str(sp["name"]): [] for sp in specs}
        for poly in pdf_polys:
            px = sum(p[0] for p in poly) / len(poly)
            py = sum(p[1] for p in poly) / len(poly)
            best = min(specs, key=lambda sp: math.hypot(px - float(sp["cx"]), py - float(sp["cy"])))
            grouped_pdf[str(best["name"])].extend(poly)

        # Phase 2: DXF と AutoCAD 保存 DWG（R2000・R2004・R2018）を zumen scene で照合
        dxf_faces = z.faces("seed.dxf", seed_dxf_bytes)
        dwg_faces = {
            tag: z.faces(f"seed_{tag}.dwg", (work / f"seed_{tag}.dwg").read_bytes())
            for tag, _ in dwg_versions
        }

        case_results = []
        for sp in specs:
            name = str(sp["name"])
            h = str(sp["handle"])
            eid = f"space/0/h{h}"
            acad_area = float(p1["marks"][f"area_{name}"])
            theory_area = expected_segment_area(
                str(sp["kind"]),
                math.hypot(float(sp["mx"]), float(sp["my"])),
                float(sp["ratio"]),
                float(sp["start"]),
                float(sp["end"]),
                bool(sp["ccw"]),
            )
            if abs(acad_area - theory_area) > 1e-5:
                raise AssertionError(f"{name}: AutoCAD AREA={acad_area} != theory={theory_area}")

            ring_dxf = dxf_faces[eid][0]
            dxf_area = poly_area(ring_dxf)
            area_err_dxf = abs(dxf_area - acad_area)
            if area_err_dxf > 0.05:
                raise AssertionError(f"{name}: DXF scene area={dxf_area} != AutoCAD={acad_area}")

            dwg_area_errs: dict[str, float] = {}
            dwg_vertex_errs: dict[str, float] = {}
            for tag, _ in dwg_versions:
                ring_dwg = dwg_faces[tag][eid][0]
                dwg_area = poly_area(ring_dwg)
                dwg_area_errs[tag] = round(abs(dwg_area - acad_area), 6)
                if abs(dwg_area - acad_area) > 0.05:
                    raise AssertionError(f"{name} ({tag}): DWG scene area={dwg_area} != AutoCAD={acad_area}")
                v_err = max(point_to_ring_dist(pt, ring_dxf) for pt in ring_dwg)
                dwg_vertex_errs[tag] = round(v_err, 6)
                if v_err > 1e-3:
                    raise AssertionError(f"{name} ({tag}): DWG vs DXF scene vertex err={v_err}")

            pdf_pts = grouped_pdf[name]
            if not pdf_pts:
                raise AssertionError(f"{name}: PDF 頂点なし")
            pdf_bbox = bbox_of(pdf_pts)
            scene_bbox = bbox_of(ring_dxf)
            bbox_err = bbox_max_diff(pdf_bbox, scene_bbox)
            pdf_out_err = max(0.0 if point_in_ring(pt, ring_dxf) else point_to_ring_dist(pt, ring_dxf) for pt in pdf_pts)
            pdf_bnd_err = max(point_to_ring_dist(pt, ring_dxf) for pt in pdf_pts)
            if bbox_err > 0.10 or pdf_out_err > 0.10:
                raise AssertionError(f"{name}: bbox_err={bbox_err} pdf_out_err={pdf_out_err}")

            case_results.append({
                "name": name,
                "handle": h,
                "autocad_area": round(acad_area, 6),
                "theory_area": round(theory_area, 6),
                "zumen_dxf_area": round(dxf_area, 6),
                "area_err_dxf": round(area_err_dxf, 6),
                "area_err_dwg": dwg_area_errs,
                "dwg_vs_dxf_max_err_mm": dwg_vertex_errs,
                "pdf_bbox_err_mm": round(bbox_err, 4),
                "pdf_outside_max_err_mm": round(pdf_out_err, 4),
                "pdf_to_boundary_max_err_mm": round(pdf_bnd_err, 4),
            })

        report: dict[str, object] = {
            "autocad_version": p1["version"],
            "controls": {"bad_audit": bad["audit"], "good_audit": good["audit"]},
            "seed_dxf_sha256": hashlib.sha256(seed_dxf_bytes).hexdigest(),
            "seed_audit": p1["audit"],
            "cases": case_results,
        }

        # Phase 3: lower_to_dxf および DWG Edit::Add 往復を AutoCAD 2027 で再読・監査・面積照合
        if run_roundtrip:
            env = os.environ.copy()
            env["CARGO_PROFILE_DEV_DEBUG"] = "0"
            env["ZUMEN_HATCH_L2_VERIFY_DIR"] = str(work)
            subprocess.run(
                [
                    "cargo", "test", "-p", "zumen-acad", "--test", "hatch_elliptic_l2",
                    "autocad_lower_roundtrip_helper", "--locked", "--", "--ignored", "--nocapture",
                ],
                cwd=ROOT,
                env=env,
                check=True,
            )
            rt_manifest = json.loads((work / "roundtrip_manifest.json").read_text(encoding="utf-8"))
            lowered_path = work / "lowered.dxf"
            lowered_lines: list[str] = []
            for entry in rt_manifest["lowered_handles"]:
                h = entry["handle"]
                nm = entry["name"]
                lowered_lines.append(f'(command "_.AREA" "_O" (handent "{h}"))')
                lowered_lines.append(
                    f'(progn (princ "\\n{MARK} rt_{nm} ") (princ (rtos (getvar "AREA") 2 10)) (princ "\\n") (princ))'
                )
            lowered_lines += [
                "_.-PLOT", "_Y", "Model", "DWG To PDF.pc3", "", "_M", "_L", "_N",
                "_W", "0,0", "220,160", "1:1", "0,0", "_Y", ".", "_Y", "_A", "lowered.pdf", "_N", "_Y",
            ]
            rt_dxf = runner.run(lowered_path, lowered_lines)
            if not rt_dxf["opened"] or rt_dxf["audit"] != (0, 0):
                raise RuntimeError(f"lowered.dxf AUDIT 失敗: {rt_dxf['audit']}")
            lowered_pdf_polys = parse_pdf_filled_polys((rt_dxf["sub"] / "lowered.pdf").read_bytes())
            lowered_grouped: dict[str, list[tuple[float, float]]] = {str(sp["name"]): [] for sp in specs}
            for poly in lowered_pdf_polys:
                px = sum(p[0] for p in poly) / len(poly)
                py = sum(p[1] for p in poly) / len(poly)
                best = min(specs, key=lambda sp: math.hypot(px - float(sp["cx"]), py - float(sp["cy"])))
                lowered_grouped[str(best["name"])].extend(poly)

            lowered_max_area_err = 0.0
            lowered_max_bbox_err = 0.0
            for sp in specs:
                nm = str(sp["name"])
                orig_area = float(p1["marks"][f"area_{nm}"])
                got_area = float(rt_dxf["marks"][f"rt_{nm}"])
                err = abs(got_area - orig_area)
                lowered_max_area_err = max(lowered_max_area_err, err)
                if err > 1e-5:
                    raise AssertionError(f"lowered.dxf {nm}: AREA={got_area} != orig={orig_area}")
                berr = bbox_max_diff(bbox_of(grouped_pdf[nm]), bbox_of(lowered_grouped[nm]))
                lowered_max_bbox_err = max(lowered_max_bbox_err, berr)
                if berr > 0.08:
                    raise AssertionError(f"lowered.dxf {nm}: PDF bbox diff={berr}")

            dwg_rt_results = {}
            for tag, _ in dwg_versions:
                added_dwg = work / f"added_{tag}.dwg"
                add_lines: list[str] = []
                for entry in rt_manifest["added_dwg_handles"][tag]:
                    h = entry["handle"]
                    nm = entry["name"]
                    add_lines.append(f'(command "_.AREA" "_O" (handent "{h}"))')
                    add_lines.append(
                        f'(progn (princ "\\n{MARK} add_{nm} ") (princ (rtos (getvar "AREA") 2 10)) (princ "\\n") (princ))'
                    )
                res = runner.run(added_dwg, add_lines)
                if not res["opened"] or res["audit"] != (0, 0) or res["dbmod"] != "0":
                    raise RuntimeError(f"added_{tag}.dwg 検証失敗: audit={res['audit']} dbmod={res['dbmod']}")
                max_err = 0.0
                for entry in rt_manifest["added_dwg_handles"][tag]:
                    nm = entry["name"]
                    exp = float(entry["expected_area"])
                    got = float(res["marks"][f"add_{nm}"])
                    err = abs(got - exp)
                    max_err = max(max_err, err)
                    if err > 1e-5:
                        raise AssertionError(f"added_{tag}.dwg {nm}: AREA={got} != expected={exp}")
                dwg_rt_results[tag] = {
                    "sha256": hashlib.sha256(added_dwg.read_bytes()).hexdigest(),
                    "audit": res["audit"],
                    "dbmod": res["dbmod"],
                    "max_area_err": round(max_err, 8),
                }

            report["roundtrip"] = {
                "lowered_dxf_sha256": hashlib.sha256(lowered_path.read_bytes()).hexdigest(),
                "lowered_dxf_audit": rt_dxf["audit"],
                "lowered_dxf_max_area_err": round(lowered_max_area_err, 8),
                "lowered_dxf_pdf_max_bbox_err_mm": round(lowered_max_bbox_err, 4),
                "added_dwg": dwg_rt_results,
            }

        return report
    finally:
        z.close()
        shutil.rmtree(work, ignore_errors=True)


def main() -> int:
    parser = argparse.ArgumentParser(description="HATCH 楕円弧・円弧境界の L2 校正を AutoCAD 2027 で実行する")
    parser.add_argument("--zumen", default=str(ROOT / "target/debug/zumen.exe"))
    parser.add_argument("--exe", help="accoreconsole.exe のパス")
    parser.add_argument("--timeout", type=int, default=120)
    parser.add_argument("--skip-roundtrip", action="store_true", help="lower_to_dxf・DWG Edit::Add 往復を省略する")
    parser.add_argument("--json", help="結果 JSON の出力先（リポジトリ外推奨）")
    args = parser.parse_args()
    exe = find_exe(args.exe)
    if exe is None:
        print("accoreconsole.exe が見つからない", file=sys.stderr)
        return 2
    zumen_exe = Path(args.zumen)
    if not zumen_exe.is_file():
        print("zumen CLI が見つからない", file=sys.stderr)
        return 2
    report = run_suite(zumen_exe, exe, args.timeout, not args.skip_roundtrip)
    out = json.dumps(report, ensure_ascii=False, indent=2)
    if args.json:
        Path(args.json).write_text(out + "\n", encoding="utf-8")
    print(out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
