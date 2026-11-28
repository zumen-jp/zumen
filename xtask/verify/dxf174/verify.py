"""#174 DXF の「推定した扱い」を AutoCAD 2027 Core Console と zumen scene で校正する。

使い方:
    python -I xtask/verify/dxf174/verify.py [--zumen <zumen.exe>] [--exe <accoreconsole.exe>]
                                            [--timeout <秒>] [--json <出力JSON>]

ルール:
- 自作スクリプトと自作の最小 PNG・PDF・DXF のみを使い、製品付属ファイルは開かない・読まない。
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
MARK = "@@z174"
SUMMARY_RE = re.compile(r"^\D*(\d+)\D+(\d+)$")
PDF_DPI_PER_MM = 600.0 / 25.4  # DWG To PDF.pc3 の内部座標 (0.12 = 72/600)

# ZMSC セクション番号（schema/scene.toml / crates/zumen-scene/src/layout.rs）
SEC_CHUNK_ORIGINS = 0
SEC_CHUNK_LINES = 2
SEC_LINE_VERTICES = 7
SEC_LINE_UNITS = 8
SEC_LINE_XY = 9
SEC_IMAGE_NAMES = 33
SEC_IMAGE_KINDS = 37
SEC_IMAGE_UNITS = 39
SEC_UNIT_COLORS = 41
SEC_UNIT_CLIPS = 43
SEC_COLOR_RGBA = 53
SEC_CLIP_POLYGONS = 55
SEC_POLYGON_VERTICES = 56
SEC_POLYGON_FLAGS = 57
SEC_CLIP_XY = 58
SEC_STRINGS = 61
SCENE_NONE = 0xFFFFFFFF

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


def control_dxf(circle: str) -> bytes:
    tokens = CONTROL_TEMPLATE.format(circle=circle).split()
    return "".join(f"{c}\n{v}\n" for c, _, v in (t.partition(":") for t in tokens)).encode("ascii")


def make_quadrant_png() -> bytes:
    """8x8 RGB PNG（左上赤・右上緑・左下青・右下黄）。"""
    w, h = 8, 8
    raw = bytearray()
    for y in range(h):
        raw.append(0)
        for x in range(w):
            if y < 4 and x < 4:
                rgb = (255, 0, 0)
            elif y < 4 and x >= 4:
                rgb = (0, 255, 0)
            elif y >= 4 and x < 4:
                rgb = (0, 0, 255)
            else:
                rgb = (255, 255, 0)
            raw.extend(rgb)

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
        + chunk(b"IEND", b"")
    )


def make_grid_pdf() -> bytes:
    """最小の 1 ページ PDF（144x72 pt = 2x1 インチ、色付き格子線と外枠）。"""
    ops = ["0.5 w", "0 0.8 0 RG 0 0 144 72 re S", "1 0 0 RG"]
    for x in range(9, 144, 18):
        ops.append(f"{x} 0 m {x} 72 l S")
    ops.append("0 0 1 RG")
    for y in range(9, 72, 18):
        ops.append(f"0 {y} m 144 {y} l S")
    stream = ("\n".join(ops) + "\n").encode("ascii")
    objs = [
        b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
        b"2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n",
        b"3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 144 72] /Contents 4 0 R /Resources << >> >>\nendobj\n",
        f"4 0 obj\n<< /Length {len(stream)} >>\nstream\n".encode("ascii") + stream + b"endstream\nendobj\n",
    ]
    out = bytearray(b"%PDF-1.4\n")
    offsets = [0]
    for obj in objs:
        offsets.append(len(out))
        out.extend(obj)
    xref_pos = len(out)
    out.extend(f"xref\n0 {len(objs) + 1}\n0000000000 65535 f \n".encode("ascii"))
    for off in offsets[1:]:
        out.extend(f"{off:010d} 00000 n \n".encode("ascii"))
    out.extend(f"trailer\n<< /Size {len(objs) + 1} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n".encode("ascii"))
    return bytes(out)


def encode_tags(tags: list[tuple[int, str]]) -> bytes:
    return "".join(f"{c}\n{v}\n" for c, v in tags).encode("ascii")


def base_r2010_dxf(
    classes: list[tuple[int, str]],
    entities: list[tuple[int, str]],
    extra_root: list[tuple[int, str]],
    extra_objs: list[tuple[int, str]],
    *,
    insunits: int = 4,
    extra_header: list[tuple[int, str]] | None = None,
    model_layout_ref: str | None = None,
    paper_layout_ref: str | None = None,
) -> bytes:
    hdr = [
        (0, "SECTION"), (2, "HEADER"),
        (9, "$ACADVER"), (1, "AC1024"),
        (9, "$DWGCODEPAGE"), (3, "ANSI_932"),
        (9, "$INSUNITS"), (70, str(insunits)),
    ] + (extra_header or []) + [
        (9, "$HANDSEED"), (5, "1000"),
        (0, "ENDSEC"),
    ]
    cls = ([(0, "SECTION"), (2, "CLASSES")] + classes + [(0, "ENDSEC")]) if classes else []
    m_rec = [(0, "BLOCK_RECORD"), (5, "1F"), (330, "1"), (100, "AcDbSymbolTableRecord"), (100, "AcDbBlockTableRecord"), (2, "*Model_Space")]
    if model_layout_ref:
        m_rec.append((340, model_layout_ref))
    p_rec = [(0, "BLOCK_RECORD"), (5, "1B"), (330, "1"), (100, "AcDbSymbolTableRecord"), (100, "AcDbBlockTableRecord"), (2, "*Paper_Space")]
    if paper_layout_ref:
        p_rec.append((340, paper_layout_ref))
    tables = [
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
    ] + m_rec + p_rec + [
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
    ] + extra_root + [
        (0, "DICTIONARY"), (5, "D"), (330, "C"), (100, "AcDbDictionary"), (281, "1"),
        (0, "ACDBDICTIONARYWDFLT"), (5, "E"), (330, "C"), (100, "AcDbDictionary"), (281, "1"),
        (3, "Normal"), (350, "F"), (100, "AcDbDictionaryWithDefault"), (340, "F"),
        (0, "ACDBPLACEHOLDER"), (5, "F"), (330, "E"),
    ] + extra_objs + [
        (0, "ENDSEC"), (0, "EOF"),
    ]
    return encode_tags(hdr + cls + tables)


def build_image_pdf_dxf(img_inverted: bool, img_poly: bool, pdf_inverted: bool, pdf_nonuniform: bool) -> bytes:
    classes = [
        (0, "CLASS"), (1, "IMAGE"), (2, "AcDbRasterImage"), (3, "ISM"), (90, "2175"), (91, "1"), (280, "0"), (281, "1"),
        (0, "CLASS"), (1, "IMAGEDEF"), (2, "AcDbRasterImageDef"), (3, "ISM"), (90, "0"), (91, "1"), (280, "0"), (281, "0"),
        (0, "CLASS"), (1, "IMAGEDEF_REACTOR"), (2, "AcDbRasterImageDefReactor"), (3, "ISM"), (90, "1"), (91, "1"), (280, "0"), (281, "0"),
        (0, "CLASS"), (1, "PDFUNDERLAY"), (2, "AcDbPdfReference"), (3, "ObjectDBX Classes"), (90, "4095"), (91, "1"), (280, "0"), (281, "1"),
        (0, "CLASS"), (1, "PDFDEFINITION"), (2, "AcDbPdfDefinition"), (3, "ObjectDBX Classes"), (90, "1151"), (91, "1"), (280, "0"), (281, "0"),
    ]
    ang = math.radians(25.0)
    ux, uy = 5.0 * math.cos(ang), 5.0 * math.sin(ang)
    vx, vy = -5.0 * math.sin(ang), 5.0 * math.cos(ang)
    clip_type = 2 if img_poly else 1
    img_pts = [(0.5, 0.5), (6.5, 1.5), (5.5, 6.5), (1.5, 5.5), (0.5, 0.5)] if img_poly else [(0.5, 0.5), (4.5, 5.5)]
    img_tags = [
        (0, "IMAGE"), (5, "300"), (330, "1F"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbRasterImage"), (90, "0"),
        (10, "20.0"), (20, "20.0"), (30, "0.0"),
        (11, f"{ux:.12f}"), (21, f"{uy:.12f}"), (31, "0.0"),
        (12, f"{vx:.12f}"), (22, f"{vy:.12f}"), (32, "0.0"),
        (13, "8.0"), (23, "8.0"), (340, "403"),
        (70, "7"), (280, "1"), (281, "50"), (282, "50"), (283, "0"),
        (360, "405"), (71, str(clip_type)), (91, str(len(img_pts))),
    ]
    for cx, cy in img_pts:
        img_tags += [(14, f"{cx}"), (24, f"{cy}")]
    img_tags += [(290, "1" if img_inverted else "0")]

    pdf_flags = 2 | 1 | (16 if pdf_inverted else 0)
    if pdf_nonuniform:
        ox, oy, sx, sy, rot = 100.0, 20.0, 35.0, 20.0, 20.0
        pdf_pts = [(0.3, 0.2), (1.4, 0.8)]
    else:
        ox, oy, sx, sy, rot = 100.0, 20.0, 30.0, 30.0, 15.0
        pdf_pts = [(0.25, 0.15), (1.65, 0.20), (1.50, 0.85), (0.40, 0.80), (0.15, 0.50)]
    pdf_tags = [
        (0, "PDFUNDERLAY"), (5, "301"), (330, "1F"), (100, "AcDbEntity"), (8, "0"),
        (100, "AcDbUnderlayReference"), (340, "404"),
        (10, f"{ox}"), (20, f"{oy}"), (30, "0.0"),
        (41, f"{sx}"), (42, f"{sy}"), (43, "1.0"), (50, f"{rot}"),
        (210, "0.0"), (220, "0.0"), (230, "1.0"),
        (280, str(pdf_flags)), (281, "100"), (282, "0"),
    ]
    for cx, cy in pdf_pts:
        pdf_tags += [(11, f"{cx}"), (21, f"{cy}")]

    extra_root = [(3, "ACAD_IMAGE_DICT"), (350, "401"), (3, "ACAD_PDFDEFINITIONS"), (350, "402")]
    extra_objs = [
        (0, "DICTIONARY"), (5, "401"), (330, "C"), (100, "AcDbDictionary"), (281, "1"), (3, "quad"), (350, "403"),
        (0, "DICTIONARY"), (5, "402"), (330, "C"), (100, "AcDbDictionary"), (281, "1"), (3, "grid - 1"), (350, "404"),
        (0, "IMAGEDEF"), (5, "403"), (330, "401"), (102, "{ACAD_REACTORS"), (330, "405"), (102, "}"),
        (100, "AcDbRasterImageDef"), (90, "0"), (1, "quad.png"),
        (10, "8.0"), (20, "8.0"), (11, "1.0"), (21, "1.0"), (280, "1"), (281, "0"),
        (0, "IMAGEDEF_REACTOR"), (5, "405"), (330, "300"), (100, "AcDbRasterImageDefReactor"), (90, "2"), (330, "300"),
        (0, "PDFDEFINITION"), (5, "404"), (330, "402"), (102, "{ACAD_REACTORS"), (330, "301"), (102, "}"),
        (100, "AcDbUnderlayDefinition"), (1, "grid.pdf"), (2, "1"),
    ]
    return base_r2010_dxf(classes, img_tags + pdf_tags, extra_root, extra_objs)


def build_viewport_dxf() -> bytes:
    """5 色のモデル空間十字と 6 個のペーパー空間 VIEWPORT（非零注視点を含む）を持つ R2010 DXF。"""
    model_lines = []
    h_id = 0x300
    crosses = [
        (1, 100.0, 50.0, 8.0),   # 赤
        (3, 130.0, 90.0, 10.0),  # 緑
        (5, 70.0, 10.0, 12.0),   # 青
        (4, 80.0, 65.0, 6.0),    # シアン
        (6, 120.0, 35.0, 14.0),  # マゼンタ
    ]
    for aci, mx, my, half in crosses:
        model_lines += [
            (0, "LINE"), (5, f"{h_id:X}"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (62, str(aci)),
            (100, "AcDbLine"), (10, f"{mx - half}"), (20, f"{my}"), (30, "0.0"), (11, f"{mx + half}"), (21, f"{my}"), (31, "0.0"),
        ]
        h_id += 1
        model_lines += [
            (0, "LINE"), (5, f"{h_id:X}"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (62, str(aci)),
            (100, "AcDbLine"), (10, f"{mx}"), (20, f"{my - half}"), (30, "0.0"), (11, f"{mx}"), (21, f"{my + half}"), (31, "0.0"),
        ]
        h_id += 1

    paper_ents = [
        (0, "VIEWPORT"), (5, "390"), (330, "1B"), (100, "AcDbEntity"), (67, "1"), (8, "0"),
        (100, "AcDbViewport"), (10, "120.0"), (20, "80.0"), (30, "0.0"), (40, "240.0"), (41, "160.0"),
        (68, "1"), (69, "1"), (12, "120.0"), (22, "80.0"), (16, "0.0"), (26, "0.0"), (36, "1.0"),
        (17, "0.0"), (27, "0.0"), (37, "0.0"), (45, "160.0"), (51, "0.0"), (90, "32864"),
    ]
    vps = [
        (2, "392",  40.0,  40.0, 50.0, 50.0, 100.0, (100.0, 50.0), (  0.0,  0.0,  0.0)),
        (3, "393", 110.0,  40.0, 50.0, 50.0, 100.0, (  0.0,  0.0), (100.0, 50.0,  0.0)),
        (4, "394", 180.0,  40.0, 50.0, 50.0, 100.0, ( 30.0, 40.0), (100.0, 50.0,  0.0)),
        (5, "395",  40.0, 110.0, 50.0, 50.0, 100.0, (-20.0, 15.0), (100.0, 50.0,  0.0)),
        (6, "396", 110.0, 110.0, 50.0, 50.0, 100.0, ( 30.0, 40.0), (100.0, 50.0, 25.0)),
        (7, "397", 180.0, 110.0, 50.0, 50.0,  50.0, ( 30.0, 40.0), (100.0, 50.0,  0.0)),
    ]
    for vp_id, handle, px, py, pw, ph, vh, (vx, vy), (tx, ty, tz) in vps:
        paper_ents += [
            (0, "VIEWPORT"), (5, handle), (330, "1B"), (100, "AcDbEntity"), (67, "1"), (8, "0"),
            (100, "AcDbViewport"), (10, f"{px}"), (20, f"{py}"), (30, "0.0"), (40, f"{pw}"), (41, f"{ph}"),
            (68, str(vp_id)), (69, str(vp_id)), (12, f"{vx}"), (22, f"{vy}"),
            (16, "0.0"), (26, "0.0"), (36, "1.0"), (17, f"{tx}"), (27, f"{ty}"), (37, f"{tz}"),
            (45, f"{vh}"), (51, "0.0"), (90, "32864"),
        ]

    extra_root = [(3, "ACAD_LAYOUT"), (350, "1A")]
    extra_objs = [
        (0, "DICTIONARY"), (5, "1A"), (330, "C"), (100, "AcDbDictionary"), (281, "1"),
        (3, "Layout1"), (350, "1E"), (3, "Model"), (350, "22"),
        (0, "LAYOUT"), (5, "22"), (330, "1A"), (100, "AcDbPlotSettings"), (1, ""), (2, "none_device"),
        (4, ""), (6, ""), (40, "0.0"), (41, "0.0"), (42, "0.0"), (43, "0.0"), (44, "0.0"), (45, "0.0"),
        (46, "0.0"), (47, "0.0"), (48, "0.0"), (49, "0.0"), (140, "0.0"), (141, "0.0"),
        (142, "1.0"), (143, "1.0"), (70, "1712"), (72, "1"), (73, "0"), (74, "0"), (7, ""), (75, "0"), (147, "1.0"),
        (100, "AcDbLayout"), (1, "Model"), (70, "1"), (71, "0"), (10, "0.0"), (20, "0.0"), (11, "240.0"), (21, "160.0"),
        (12, "0.0"), (22, "0.0"), (32, "0.0"), (14, "0.0"), (24, "0.0"), (34, "0.0"), (15, "0.0"), (25, "0.0"), (35, "0.0"),
        (146, "0.0"), (13, "0.0"), (23, "0.0"), (33, "0.0"), (16, "1.0"), (26, "0.0"), (36, "0.0"),
        (17, "0.0"), (27, "1.0"), (37, "0.0"), (76, "0"), (330, "1F"),
        (0, "LAYOUT"), (5, "1E"), (330, "1A"), (100, "AcDbPlotSettings"), (1, ""), (2, "none_device"),
        (4, ""), (6, ""), (40, "0.0"), (41, "0.0"), (42, "0.0"), (43, "0.0"), (44, "240.0"), (45, "160.0"),
        (46, "0.0"), (47, "0.0"), (48, "0.0"), (49, "0.0"), (140, "0.0"), (141, "0.0"),
        (142, "1.0"), (143, "1.0"), (70, "688"), (72, "1"), (73, "0"), (74, "5"), (7, ""), (75, "16"), (147, "1.0"),
        (100, "AcDbLayout"), (1, "Layout1"), (70, "1"), (71, "1"), (10, "0.0"), (20, "0.0"), (11, "240.0"), (21, "160.0"),
        (12, "0.0"), (22, "0.0"), (32, "0.0"), (14, "0.0"), (24, "0.0"), (34, "0.0"), (15, "240.0"), (25, "160.0"), (35, "0.0"),
        (146, "0.0"), (13, "0.0"), (23, "0.0"), (33, "0.0"), (16, "1.0"), (26, "0.0"), (36, "0.0"),
        (17, "0.0"), (27, "1.0"), (37, "0.0"), (76, "0"), (330, "1B"), (331, "390"),
    ]
    return base_r2010_dxf(
        [],
        model_lines + paper_ents,
        extra_root,
        extra_objs,
        extra_header=[
            (9, "$TILEMODE"), (70, "0"),
            (9, "$PLIMMIN"), (10, "0.0"), (20, "0.0"),
            (9, "$PLIMMAX"), (10, "240.0"), (20, "160.0"),
        ],
        model_layout_ref="22",
        paper_layout_ref="1E",
    )


def build_layout_unit_dxf(insunits: int, measurement: int, mode: str) -> bytes:
    if mode == "no_subclass":
        ps: list[tuple[int, str]] = []
    elif mode == "minimal":
        ps = [(100, "AcDbPlotSettings"), (1, "")]
    elif mode == "pixel":
        ps = [
            (100, "AcDbPlotSettings"), (1, ""), (2, "PublishToWeb PNG.pc3"), (4, ""), (6, ""),
            (40, "0.0"), (41, "0.0"), (42, "0.0"), (43, "0.0"), (44, "800.0"), (45, "600.0"),
            (46, "0.0"), (47, "0.0"), (48, "0.0"), (49, "0.0"), (140, "0.0"), (141, "0.0"),
            (142, "1.0"), (143, "1.0"), (70, "688"), (72, "2"), (73, "0"), (74, "5"), (7, ""), (75, "16"), (147, "1.0"),
        ]
    else:
        raise ValueError(mode)
    ents = [
        (0, "LINE"), (5, "30"), (330, "1B"), (100, "AcDbEntity"), (67, "1"), (8, "0"),
        (100, "AcDbLine"), (10, "0.0"), (20, "0.0"), (30, "0.0"), (11, "10.0"), (21, "0.0"), (31, "0.0"),
    ]
    extra_root = [(3, "ACAD_LAYOUT"), (350, "1A")]
    extra_objs = [
        (0, "DICTIONARY"), (5, "1A"), (330, "C"), (100, "AcDbDictionary"), (281, "1"),
        (3, "Layout1"), (350, "1E"), (3, "Model"), (350, "22"),
        (0, "LAYOUT"), (5, "22"), (330, "1A"), (100, "AcDbPlotSettings"), (1, ""), (2, "none_device"),
        (4, ""), (6, ""), (40, "0.0"), (41, "0.0"), (42, "0.0"), (43, "0.0"), (44, "0.0"), (45, "0.0"),
        (46, "0.0"), (47, "0.0"), (48, "0.0"), (49, "0.0"), (140, "0.0"), (141, "0.0"),
        (142, "1.0"), (143, "1.0"), (70, "1712"), (72, "1"), (73, "0"), (74, "0"), (7, ""), (75, "0"), (147, "1.0"),
        (100, "AcDbLayout"), (1, "Model"), (70, "1"), (71, "0"), (10, "0.0"), (20, "0.0"), (11, "420.0"), (21, "297.0"),
        (12, "0.0"), (22, "0.0"), (32, "0.0"), (14, "0.0"), (24, "0.0"), (34, "0.0"), (15, "0.0"), (25, "0.0"), (35, "0.0"),
        (146, "0.0"), (13, "0.0"), (23, "0.0"), (33, "0.0"), (16, "1.0"), (26, "0.0"), (36, "0.0"),
        (17, "0.0"), (27, "1.0"), (37, "0.0"), (76, "0"), (330, "1F"),
        (0, "LAYOUT"), (5, "1E"), (330, "1A"),
    ] + ps + [
        (100, "AcDbLayout"), (1, "Layout1"), (70, "1"), (71, "1"), (10, "0.0"), (20, "0.0"), (11, "210.0"), (21, "297.0"),
        (12, "0.0"), (22, "0.0"), (32, "0.0"), (14, "0.0"), (24, "0.0"), (34, "0.0"), (15, "210.0"), (25, "297.0"), (35, "0.0"),
        (146, "0.0"), (13, "0.0"), (23, "0.0"), (33, "0.0"), (16, "1.0"), (26, "0.0"), (36, "0.0"),
        (17, "0.0"), (27, "1.0"), (37, "0.0"), (76, "0"), (330, "1B"),
    ]
    return base_r2010_dxf(
        [],
        ents,
        extra_root,
        extra_objs,
        insunits=insunits,
        extra_header=[(9, "$MEASUREMENT"), (70, str(measurement))],
        model_layout_ref="22",
        paper_layout_ref="1E",
    )


def build_r12_dxf(extra_header: list[tuple[int, str]], extra_line: list[tuple[int, str]]) -> bytes:
    tags = [
        (0, "SECTION"), (2, "HEADER"),
        (9, "$ACADVER"), (1, "AC1009"),
        (9, "$HANDLING"), (70, "1"),
    ] + extra_header + [
        (0, "ENDSEC"),
        (0, "SECTION"), (2, "TABLES"),
        (0, "TABLE"), (2, "LAYER"), (70, "1"),
        (0, "LAYER"), (2, "0"), (70, "0"), (62, "7"), (6, "CONTINUOUS"),
        (0, "ENDTAB"),
        (0, "TABLE"), (2, "APPID"), (70, "1"),
        (0, "APPID"), (2, "ZUMENAPP"), (70, "0"),
        (0, "ENDTAB"),
        (0, "ENDSEC"),
        (0, "SECTION"), (2, "BLOCKS"), (0, "ENDSEC"),
        (0, "SECTION"), (2, "ENTITIES"),
        (0, "LINE"), (5, "30"), (8, "0"),
        (10, "0.0"), (20, "0.0"), (30, "0.0"), (11, "10.0"), (21, "0.0"), (31, "0.0"),
    ] + extra_line + [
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


def parse_zmsc(blob: bytes) -> dict[str, object]:
    """ZMSC シーンバイナリからアンダーレイの切り抜きと線分を抽出する。"""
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

    def u8s(idx: int) -> list[int]:
        return list(sec(idx))

    def f32s(idx: int) -> list[float]:
        b = sec(idx)
        return list(struct.unpack(f"<{len(b) // 4}f", b)) if b else []

    def f64s(idx: int) -> list[float]:
        b = sec(idx)
        return list(struct.unpack(f"<{len(b) // 8}d", b)) if b else []

    strings_raw = sec(SEC_STRINGS)
    img_names_raw = u32s(SEC_IMAGE_NAMES)
    img_kinds = u8s(SEC_IMAGE_KINDS)
    img_units = u32s(SEC_IMAGE_UNITS)
    unit_clips = u32s(SEC_UNIT_CLIPS)
    unit_colors = u32s(SEC_UNIT_COLORS)
    color_rgba = u8s(SEC_COLOR_RGBA)
    clip_polys = u32s(SEC_CLIP_POLYGONS)
    poly_verts = u32s(SEC_POLYGON_VERTICES)
    poly_flags = u8s(SEC_POLYGON_FLAGS)
    clip_xy_flat = f64s(SEC_CLIP_XY)
    clip_xy = [(clip_xy_flat[i], clip_xy_flat[i + 1]) for i in range(0, len(clip_xy_flat), 2)]

    images = []
    for i, kind in enumerate(img_kinds):
        s_off, s_len = img_names_raw[2 * i], img_names_raw[2 * i + 1]
        name = strings_raw[s_off : s_off + s_len].decode("utf-8", "replace")
        clip_row = unit_clips[img_units[i]]
        polys = []
        if clip_row != SCENE_NONE:
            p_start = clip_polys[clip_row]
            p_end = clip_polys[clip_row + 1] if clip_row + 1 < len(clip_polys) else len(poly_verts)
            for p_idx in range(p_start, p_end):
                v_start = poly_verts[p_idx]
                v_end = poly_verts[p_idx + 1] if p_idx + 1 < len(poly_verts) else len(clip_xy)
                polys.append({"inverted": bool(poly_flags[p_idx] & 1), "points": clip_xy[v_start:v_end]})
        images.append({"name": name, "kind": kind, "clips": polys})

    # 線分（chunk 原点からの相対 f32 + 色）
    chunk_origins_flat = f64s(SEC_CHUNK_ORIGINS)
    chunk_lines = u32s(SEC_CHUNK_LINES)
    line_verts = u32s(SEC_LINE_VERTICES)
    line_units = u32s(SEC_LINE_UNITS)
    line_xy_flat = f32s(SEC_LINE_XY)
    lines = []
    n_chunks = len(chunk_origins_flat) // 2
    for ci in range(n_chunks):
        ox, oy = chunk_origins_flat[2 * ci], chunk_origins_flat[2 * ci + 1]
        l_start = chunk_lines[ci]
        l_end = chunk_lines[ci + 1] if ci + 1 < n_chunks else len(line_verts)
        for li in range(l_start, l_end):
            v_start = line_verts[li]
            v_end = line_verts[li + 1] if li + 1 < len(line_verts) else len(line_xy_flat) // 2
            pts = [(ox + line_xy_flat[2 * vi], oy + line_xy_flat[2 * vi + 1]) for vi in range(v_start, v_end)]
            c_idx = unit_colors[line_units[li]]
            rgba = tuple(color_rgba[4 * c_idx : 4 * c_idx + 4])
            lines.append({"rgba": rgba, "points": pts})
    return {"images": images, "lines": lines}


def parse_pdf_objects(pdf_bytes: bytes) -> list[tuple[int, str, bytes]]:
    out = []
    for m in re.finditer(rb"(\d+)\s+0\s+obj\s*<<(.*?)>>\s*stream\r?\n(.*?)\r?\nendstream", pdf_bytes, re.S):
        obj_id = int(m.group(1))
        hdr = m.group(2).decode("latin-1", "replace")
        dec = m.group(3)
        if "/FlateDecode" in hdr:
            try:
                dec = zlib.decompress(dec)
            except Exception:
                pass
        if "/ASCII85Decode" in hdr:
            try:
                dec = base64.a85decode(dec, adobe=True)
            except Exception:
                pass
        out.append((obj_id, hdr, dec))
    return out


def signed_area(pts: list[tuple[float, float]]) -> float:
    area = 0.0
    n = len(pts)
    for i in range(n):
        x0, y0 = pts[i]
        x1, y1 = pts[(i + 1) % n]
        area += x0 * y1 - x1 * y0
    return 0.5 * area


def extract_pdf_clip_subpaths(stream_text: str) -> list[list[tuple[float, float]]]:
    """`/Xop` 直前の `W n` クリップ経路からサブパス一覧（mm 座標）を取り出す。"""
    # 最初のページ枠クリップ以外の、`W n` で終わるサブパス群を抽出
    blocks = stream_text.split("W n")
    if len(blocks) < 2:
        return []
    target = blocks[-2]
    subpaths: list[list[tuple[float, float]]] = []
    cur: list[tuple[float, float]] = []
    for m in re.finditer(r"([-0-9.]+)\s+([-0-9.]+)\s+([ml])\b", target):
        pt = (float(m.group(1)) / PDF_DPI_PER_MM, float(m.group(2)) / PDF_DPI_PER_MM)
        if m.group(3) == "m":
            if cur:
                subpaths.append(cur)
            cur = [pt]
        else:
            cur.append(pt)
    if cur:
        subpaths.append(cur)
    return subpaths


def extract_pdf_stroked_polygons(stream_text: str) -> list[list[tuple[float, float]]]:
    """`S` で描かれた線分列（mm 座標）を取り出す。"""
    polys: list[list[tuple[float, float]]] = []
    cur: list[tuple[float, float]] = []
    for raw in stream_text.splitlines():
        line = raw.strip()
        m = re.match(r"^([-0-9.]+)\s+([-0-9.]+)\s+([ml])$", line)
        if m:
            pt = (float(m.group(1)) / PDF_DPI_PER_MM, float(m.group(2)) / PDF_DPI_PER_MM)
            if m.group(3) == "m":
                cur = [pt]
            else:
                cur.append(pt)
        elif line == "S" or line.startswith("S "):
            if len(cur) >= 2:
                polys.append(cur)
            cur = []
    return polys


def extract_pdf_colored_segments(pdf_bytes: bytes) -> list[tuple[tuple[float, float, float], tuple[float, float], tuple[float, float]]]:
    segs = []
    cur_rgb: tuple[float, float, float] | None = None
    cur_pt: tuple[float, float] | None = None
    for _, hdr, dec in parse_pdf_objects(pdf_bytes):
        if "/Subtype /Image" in hdr:
            continue
        for raw in dec.decode("latin-1", "replace").splitlines():
            line = raw.strip()
            m_rgb = re.match(r"^([0-9.]+)\s+([0-9.]+)\s+([0-9.]+)\s+RG$", line)
            if m_rgb:
                cur_rgb = (round(float(m_rgb.group(1)), 2), round(float(m_rgb.group(2)), 2), round(float(m_rgb.group(3)), 2))
                continue
            m_m = re.match(r"^([-0-9.]+)\s+([-0-9.]+)\s+m$", line)
            if m_m:
                cur_pt = (float(m_m.group(1)) / PDF_DPI_PER_MM, float(m_m.group(2)) / PDF_DPI_PER_MM)
                continue
            m_l = re.match(r"^([-0-9.]+)\s+([-0-9.]+)\s+l$", line)
            if m_l and cur_pt is not None and cur_rgb is not None:
                nxt = (float(m_l.group(1)) / PDF_DPI_PER_MM, float(m_l.group(2)) / PDF_DPI_PER_MM)
                segs.append((cur_rgb, cur_pt, nxt))
                cur_pt = nxt
    return segs


def min_vertex_match_err(expected: list[tuple[float, float]], observed: list[tuple[float, float]]) -> float:
    return max(min(math.hypot(ex - ox, ey - oy) for ox, oy in observed) for ex, ey in expected)


def smask_has_interior_hole(width: int, height: int, gray: bytes) -> bool:
    """外周付近が不透明（255）で中央付近に透明の穴（0）があるかを判定する。"""
    if len(gray) < width * height or width < 6 or height < 6:
        return False
    center_zeros = sum(
        1
        for y in range(height // 3, (2 * height) // 3)
        for x in range(width // 3, (2 * width) // 3)
        if gray[y * width + x] < 128
    )
    outer_opaque = sum(
        1
        for y in range(height)
        for x in range(width)
        if (x < width // 4 or x >= (3 * width) // 4 or y < height // 4 or y >= (3 * height) // 4)
        and gray[y * width + x] > 128
    )
    return center_zeros >= 4 and outer_opaque >= 8


class ZumenClient:
    def __init__(self, exe: Path):
        self.proc = subprocess.Popen([str(exe.resolve()), "serve", "--stdio"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.seq = 0
        self.rpc("session_new", {})
        palette = json.dumps(
            {
                "values": [
                    {"aci": 1, "rgb": "#ff0000"},
                    {"aci": 3, "rgb": "#00ff00"},
                    {"aci": 4, "rgb": "#00ffff"},
                    {"aci": 5, "rgb": "#0000ff"},
                    {"aci": 6, "rgb": "#ff00ff"},
                ]
            }
        ).encode("utf-8")
        self.rpc("push", {"name": "aci.json", "base64": base64.b64encode(palette).decode("ascii")})

    def rpc(self, method: str, params: dict) -> dict:
        self.seq += 1
        assert self.proc.stdin and self.proc.stdout
        self.proc.stdin.write((json.dumps({"jsonrpc": "2.0", "id": self.seq, "method": method, "params": params}) + "\n").encode("utf-8"))
        self.proc.stdin.flush()
        msg = json.loads(self.proc.stdout.readline())
        if "error" in msg:
            raise RuntimeError(f"{method}: {msg['error']}")
        return msg["result"]

    def scene(self, name: str, dxf_bytes: bytes, kind: str) -> dict[str, object]:
        self.rpc("push", {"name": name, "base64": base64.b64encode(dxf_bytes).decode("ascii")})
        r = self.rpc("call", {"request": {"v": 1, "op": "open", "input": name}})
        if r["status"] != "ok":
            raise RuntimeError(f"open {name}: {r}")
        doc = json.loads(r["response"])["result"]["doc"]
        try:
            d = self.rpc("call", {"request": {"v": 1, "op": "drawing", "doc": doc}})
            if d["status"] != "ok":
                raise RuntimeError(f"drawing {name}: {d}")
            dres = json.loads(d["response"])["result"]
            from_id = dres["spaces"][0]["id"] if kind == "space" else dres["sheets"][0]["id"]
            r = self.rpc("call", {"request": {"v": 1, "op": "scene", "doc": doc, "from": from_id, "palette": "aci.json"}})
            if r["status"] != "ok":
                raise RuntimeError(f"scene {name}: {r}")
            resp = json.loads(r["response"])
            blob = base64.b64decode(self.rpc("take", {"blob": resp["blobs"][0]["id"]})["base64"])
            return parse_zmsc(blob)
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

    def run(
        self,
        dxf_bytes: bytes,
        extra_lines: list[str],
        *,
        assets: dict[str, bytes] | None = None,
    ) -> dict[str, object]:
        self.seq += 1
        sub = self.work / f"{self.seq:04d}"
        sub.mkdir(parents=True)
        for fname, content in (assets or {}).items():
            (sub / fname).write_bytes(content)
        dxf_path = sub / "drawing.dxf"
        dxf_path.write_bytes(dxf_bytes)
        lines = [
            f'(progn (princ "\\n{MARK} open ") (princ (getvar "DWGNAME")) (princ "\\n") (princ))',
            f'(progn (princ "\\n{MARK} version ") (princ (getvar "ACADVER")) (princ " ") (princ (getvar "_VERNUM")) (princ "\\n") (princ))',
            f'(progn (princ "\\n{MARK} audit-begin\\n") (princ))',
            "_.AUDIT _N",
            f'(progn (princ "\\n{MARK} audit-end\\n") (princ))',
            *extra_lines,
            f'(progn (princ "\\n{MARK} done\\n") (princ))',
            "_.QUIT _Y",
        ]
        scr = sub / "run.scr"
        scr.write_text("\n".join(lines) + "\n", encoding="ascii", newline="\n")
        log = sub / "console.log"
        with open(log, "wb") as f:
            r = subprocess.run(
                [str(self.exe), "/i", str(dxf_path), "/s", str(scr)],
                cwd=sub,
                stdin=subprocess.DEVNULL,
                stdout=f,
                stderr=subprocess.STDOUT,
                timeout=self.timeout,
            )
        text = decode_console(log.read_bytes()).replace("\r\n", "\n")
        clines = console_lines(text)
        marks = {}
        for line in clines:
            if line.startswith(MARK + " "):
                k, _, v = line[len(MARK) + 1 :].partition(" ")
                marks[k] = v.strip()
        return {
            "sub": sub,
            "exit": r.returncode,
            "opened": "open" in marks,
            "version": marks.get("version", ""),
            "audit": parse_audit(text) if "open" in marks else None,
            "marks": marks,
        }


def run_suite(zumen_exe: Path, autocad_exe: Path, timeout: int) -> dict[str, object]:
    work = Path(tempfile.mkdtemp(prefix="zumen-dxf174-"))
    z = ZumenClient(zumen_exe)
    try:
        runner = Runner(autocad_exe, work, timeout)
        bad = runner.run(control_dxf(ZERO_NORMAL), [])
        good = runner.run(control_dxf(""), [])
        if not bad["opened"] or not good["opened"] or not bad["audit"] or bad["audit"][0] < 1 or good["audit"] != (0, 0):
            raise RuntimeError(f"AUDIT 校正失敗: bad={bad['audit']} good={good['audit']}")

        png_bytes = make_quadrant_png()
        pdf_bytes = make_grid_pdf()
        assets = {"quad.png": png_bytes, "grid.pdf": pdf_bytes}
        report: dict[str, object] = {
            "autocad_version": good["version"],
            "controls": {"bad_audit": bad["audit"], "good_audit": good["audit"]},
            "assets_sha256": {
                "quad.png": hashlib.sha256(png_bytes).hexdigest(),
                "grid.pdf": hashlib.sha256(pdf_bytes).hexdigest(),
            },
        }

        # 1 & 2. IMAGE + PDFUNDERLAY clip & inversion
        underlay_results = []
        for label, img_inv, img_poly, pdf_inv, pdf_nonuniform in [
            ("norm_rect_uniform", False, False, False, False),
            ("inv_rect_uniform", True, False, True, False),
            ("norm_poly_nonuniform", False, True, False, True),
            ("inv_poly_nonuniform", True, True, True, True),
        ]:
            dxf = build_image_pdf_dxf(img_inv, img_poly, pdf_inv, pdf_nonuniform)
            sc = z.scene(f"{label}.dxf", dxf, "space")
            img_scene = next(im for im in sc["images"] if im["kind"] == 0)
            pdf_scene = next(im for im in sc["images"] if im["kind"] == 1)
            assert img_scene["clips"][0]["inverted"] == img_inv
            assert pdf_scene["clips"][0]["inverted"] == pdf_inv

            out_pdf_name = "plotted.pdf"
            plot_lines = [
                "_.IMAGEFRAME 0",
                "_.PDFFRAME 0",
                "_.-PLOT", "_Y", "Model", "DWG To PDF.pc3", "", "_M", "_L", "_N",
                "_W", "0,0", "200,140", "1:1", "0,0", "_Y", ".", "_Y", "_A", out_pdf_name, "_N", "_Y",
            ]
            res = runner.run(dxf, plot_lines, assets=assets)
            assert res["opened"] and res["audit"] == (0, 0), f"{label}: {res}"
            plotted = (res["sub"] / out_pdf_name).read_bytes()
            objs = parse_pdf_objects(plotted)

            # IMAGE: 最初の /DeviceGray SMask と最初の /Xop ストリーム（境界枠）を照合
            smask_obj = next((o for o in objs if "/Subtype /Image" in o[1] and "/DeviceGray" in o[1]), None)
            assert smask_obj is not None
            sw = int(re.search(r"/Width\s+(\d+)", smask_obj[1]).group(1))
            sh = int(re.search(r"/Height\s+(\d+)", smask_obj[1]).group(1))
            hole = smask_has_interior_hole(sw, sh, smask_obj[2])
            assert hole == img_inv, f"{label}: IMAGE SMask hole={hole} != expected {img_inv}"

            xop_contents = [o[2].decode("latin-1", "replace") for o in objs if "/Subtype /Image" not in o[1] and "/Xop" in o[2].decode("latin-1", "replace")]
            assert len(xop_contents) >= 2, f"{label}: xop_contents={len(xop_contents)}"
            img_stroked = extract_pdf_stroked_polygons(xop_contents[0])
            assert img_stroked, f"{label}: IMAGE boundary missing"
            img_err = min_vertex_match_err(img_scene["clips"][0]["points"], img_stroked[0])
            assert img_err < 0.06, f"{label}: IMAGE clip err={img_err}"

            # PDFUNDERLAY: 2 つ目の /Xop ストリームの W n クリップ経路を照合
            pdf_subpaths = extract_pdf_clip_subpaths(xop_contents[1])
            expected_subpaths = 2 if pdf_inv else 1
            assert len(pdf_subpaths) == expected_subpaths, f"{label}: subpaths={len(pdf_subpaths)}"
            if pdf_inv:
                a0, a1 = signed_area(pdf_subpaths[0]), signed_area(pdf_subpaths[1])
                assert a0 * a1 < 0.0, f"{label}: inverted subpaths not opposite winding ({a0}, {a1})"
                inner_path = pdf_subpaths[0] if abs(a0) < abs(a1) else pdf_subpaths[1]
            else:
                inner_path = pdf_subpaths[0]
            pdf_err = min_vertex_match_err(pdf_scene["clips"][0]["points"], inner_path)
            assert pdf_err < 0.05, f"{label}: PDFUNDERLAY clip err={pdf_err}"

            underlay_results.append({
                "case": label,
                "sha256": hashlib.sha256(dxf).hexdigest(),
                "audit": res["audit"],
                "image_clip_max_err_mm": round(img_err, 4),
                "image_inverted_hole": hole,
                "pdf_clip_max_err_mm": round(pdf_err, 4),
                "pdf_clip_subpaths": len(pdf_subpaths),
            })
        report["underlays"] = underlay_results

        # 3. VIEWPORT non-zero target (17/27/37) + view center (12/22)
        vp_dxf = build_viewport_dxf()
        vp_scene = z.scene("vp.dxf", vp_dxf, "sheet")
        vp_plot_lines = [
            "_.-PLOT", "_Y", "Layout1", "DWG To PDF.pc3", "", "_M", "_L", "_N",
            "_W", "0,0", "240,160", "1:1", "0,0", "_Y", ".", "_Y", "_N", "_N", "_N", "vp.pdf", "_N", "_Y",
        ]
        vp_res = runner.run(vp_dxf, vp_plot_lines)
        assert vp_res["opened"] and vp_res["audit"] == (0, 0), f"viewport: {vp_res}"
        pdf_segs = extract_pdf_colored_segments((vp_res["sub"] / "vp.pdf").read_bytes())

        # 各ビューポートの中心に載るべき色の十字（赤・緑・シアン）を AutoCAD PDF と zumen scene の両方で照合
        vp_specs = [
            ("vp2_ctrl",     (40.0, 40.0),   (1.0, 0.0, 0.0), (255, 0, 0, 255)),
            ("vp3_tgt_only", (110.0, 40.0),  (1.0, 0.0, 0.0), (255, 0, 0, 255)),
            ("vp4_tgt_pos",  (180.0, 40.0),  (0.0, 1.0, 0.0), (0, 255, 0, 255)),
            ("vp5_tgt_neg",  (40.0, 110.0),  (0.0, 1.0, 1.0), (0, 255, 255, 255)),
            ("vp6_tgt_z25",  (110.0, 110.0), (0.0, 1.0, 0.0), (0, 255, 0, 255)),
            ("vp7_scale1",   (180.0, 110.0), (0.0, 1.0, 0.0), (0, 255, 0, 255)),
        ]
        vp_results = []
        for name, (cx, cy), pdf_rgb, scene_rgba in vp_specs:
            # AutoCAD PDF で該当ビューポート内にある期待色線分の中点平均
            p_mids = [
                (0.5 * (p0[0] + p1[0]), 0.5 * (p0[1] + p1[1]))
                for rgb, p0, p1 in pdf_segs
                if rgb == pdf_rgb and abs(0.5 * (p0[0] + p1[0]) - cx) <= 24.0 and abs(0.5 * (p0[1] + p1[1]) - cy) <= 24.0
            ]
            # zumen scene で該当ビューポート内にある期待色線分の中点平均
            s_mids = [
                (0.5 * (l["points"][0][0] + l["points"][-1][0]), 0.5 * (l["points"][0][1] + l["points"][-1][1]))
                for l in vp_scene["lines"]
                if l["rgba"] == scene_rgba
                and len(l["points"]) >= 2
                and abs(0.5 * (l["points"][0][0] + l["points"][-1][0]) - cx) <= 24.0
                and abs(0.5 * (l["points"][0][1] + l["points"][-1][1]) - cy) <= 24.0
            ]
            assert len(p_mids) == 2 and len(s_mids) == 2, f"{name}: pdf={p_mids} scene={s_mids}"
            pm = (sum(x for x, _ in p_mids) / 2.0, sum(y for _, y in p_mids) / 2.0)
            sm = (sum(x for x, _ in s_mids) / 2.0, sum(y for _, y in s_mids) / 2.0)
            err_pdf_scene = math.hypot(pm[0] - sm[0], pm[1] - sm[1])
            err_scene_center = math.hypot(sm[0] - cx, sm[1] - cy)
            assert err_pdf_scene < 0.08 and err_scene_center < 1e-4, f"{name}: err_ps={err_pdf_scene} err_sc={err_scene_center}"
            vp_results.append({
                "case": name,
                "paper_center_mm": [cx, cy],
                "autocad_pdf_mm": [round(pm[0], 3), round(pm[1], 3)],
                "zumen_scene_mm": [round(sm[0], 3), round(sm[1], 3)],
                "diff_mm": round(err_pdf_scene, 4),
            })
        report["viewports"] = {
            "sha256": hashlib.sha256(vp_dxf).hexdigest(),
            "audit": vp_res["audit"],
            "cases": vp_results,
        }

        # 4A. LAYOUT plot units (missing subclass / minimal PlotSettings / pixel 72=2)
        lisp_l1 = [
            '(setq ld (cdr (assoc -1 (dictsearch (namedobjdict) "ACAD_LAYOUT"))))',
            '(setq l1 (cdr (assoc -1 (dictsearch ld "Layout1"))))',
            '(setq eg (entget l1))',
            f'(progn (princ "\\n{MARK} l1 72=")(prin1 (cdr (assoc 72 eg)))(princ " 142=")(prin1 (cdr (assoc 142 eg)))(princ " 143=")(prin1 (cdr (assoc 143 eg)))(princ " 147=")(prin1 (cdr (assoc 147 eg)))(princ "\\n")(princ))',
        ]
        layout_results = []
        for label, ins, meas, mode, exp_open, exp_72 in [
            ("no_subclass_ins4", 4, 1, "no_subclass", False, None),
            ("minimal_ins4_meas1", 4, 1, "minimal", True, "72=0 142=1.0 143=1.0 147=1.0"),
            ("minimal_ins1_meas0", 1, 0, "minimal", True, "72=0 142=1.0 143=1.0 147=1.0"),
            ("minimal_ins6_meas1", 6, 1, "minimal", True, "72=0 142=1.0 143=1.0 147=1.0"),
            ("pixel_ins4", 4, 1, "pixel", True, "72=2 142=1.0 143=1.0 147=1.0"),
            ("pixel_ins1", 1, 0, "pixel", True, "72=2 142=1.0 143=1.0 147=1.0"),
        ]:
            res = runner.run(build_layout_unit_dxf(ins, meas, mode), lisp_l1)
            assert res["opened"] == exp_open, f"{label}: opened={res['opened']}"
            if exp_open:
                assert res["audit"] == (0, 0), f"{label}: audit={res['audit']}"
                assert res["marks"].get("l1") == exp_72, f"{label}: got {res['marks'].get('l1')!r}"
            layout_results.append({"case": label, "opened": res["opened"], "audit": res["audit"], "observed": res["marks"].get("l1")})
        report["layout_units"] = layout_results

        # 4B. R12 unknown header vars, entity codes, and DXFOUT R12 DIMSTYLE codes
        r12_results = []
        for label, hdr, ent, exp_open in [
            ("r12_clean", [], [], True),
            ("r12_hdr_insunits_70", [(9, "$INSUNITS"), (70, "4")], [], True),
            ("r12_hdr_unknown_70", [(9, "$ZUMENFOO"), (70, "42")], [], True),
            ("r12_hdr_unknown_40", [(9, "$ZUMENBAR"), (40, "3.5")], [], True),
            ("r12_ent_comment_999", [], [(999, "comment")], True),
            ("r12_ent_xdata_1000", [], [(1001, "ZUMENAPP"), (1000, "hi"), (1070, "7"), (1071, "99")], True),
            ("r12_ent_code_90", [], [(90, "1")], False),
            ("r12_ent_code_140", [], [(140, "2.5")], False),
            ("r12_ent_code_170", [], [(170, "1")], False),
            ("r12_ent_code_280", [], [(280, "1")], False),
            ("r12_ent_code_290", [], [(290, "1")], False),
            ("r12_ent_code_370", [], [(370, "25")], False),
            ("r12_ent_code_420", [], [(420, "16711680")], False),
        ]:
            extra = []
            if label == "r12_hdr_unknown_70":
                extra = ["_.FILEDIA 0", "_.CMDDIA 0", '(command "_.DXFOUT" "resaved.dxf" "_V" "R12" 16)']
            res = runner.run(build_r12_dxf(hdr, ent), extra)
            assert res["opened"] == exp_open, f"{label}: opened={res['opened']}"
            if exp_open:
                assert res["audit"] == (0, 0), f"{label}: audit={res['audit']}"
            entry = {"case": label, "opened": res["opened"], "audit": res["audit"]}
            if label == "r12_hdr_unknown_70":
                resaved = (res["sub"] / "resaved.dxf").read_text(encoding="ascii", errors="replace").splitlines()
                dim_codes = set()
                in_dim = False
                for i in range(0, len(resaved) - 1, 2):
                    c = int(resaved[i].strip())
                    v = resaved[i + 1].strip()
                    if c == 0:
                        in_dim = v == "DIMSTYLE"
                    if in_dim:
                        dim_codes.add(c)
                assert 5 in dim_codes and 140 in dim_codes and 173 in dim_codes and 178 in dim_codes
                entry["resaved_has_unknown_var"] = "$ZUMENFOO" in resaved
                entry["resaved_dimstyle_codes"] = sorted(dim_codes)
            r12_results.append(entry)
        report["r12"] = r12_results
        return report
    finally:
        z.close()
        shutil.rmtree(work, ignore_errors=True)


def main() -> int:
    parser = argparse.ArgumentParser(description="#174 DXF 推定仕様を AutoCAD Core Console で校正する")
    parser.add_argument("--zumen", default=str(ROOT / "target/debug/zumen.exe"))
    parser.add_argument("--exe", help="accoreconsole.exe のパス")
    parser.add_argument("--timeout", type=int, default=45)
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
    report = run_suite(zumen_exe, exe, args.timeout)
    out = json.dumps(report, ensure_ascii=False, indent=2)
    if args.json:
        Path(args.json).write_text(out + "\n", encoding="utf-8")
    print(out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
