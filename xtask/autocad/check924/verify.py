"""#924 寸法・弧長寸法・表の DXF（ASCII・バイナリ）・DWG 連続編集結果を AutoCAD Core Console で校正する。

使い方:
    python -I xtask/autocad/check924/verify.py [--zumen <zumen.exe>] [--exe <accoreconsole.exe>]
                                               [--timeout <秒>] [--json <出力JSON>]

ルール:
- 自作スクリプト（dump924.lsp）と自作・公開試料のみを使い、製品付属ファイルは開かない・読まない。
- AutoCAD は一時フォルダーの写しを読み取り専用で開き、保存しない（ログイン名や端末名を書き込まない）。
- 開始時に正常対照（誤り 0）と異常対照（押し出し零ベクトル、誤り >= 1）で AUDIT の読み取りを校正する。
- 標準出力と JSON 出力には、利用者のホームやローカルのパスを含めない。
"""

import argparse
import base64
import glob
import hashlib
import json
import math
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
MARK = "@@z924"
SUMMARY = re.compile(r"^\D*(\d+)\D+(\d+)$")

# 監査の誤り数の読み取りを校正するための最小自作 R2000 DXF（xtask/verify/check_autocad.py と同構成）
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


def find_exe(given):
    for candidate in (given, os.environ.get("ZUMEN_ACCORECONSOLE")):
        if candidate:
            return Path(candidate) if Path(candidate).is_file() else None
    root = os.environ.get("ProgramFiles", r"C:\Program Files")
    found = sorted(glob.glob(os.path.join(root, "Autodesk", "AutoCAD *", "accoreconsole.exe")))
    return Path(found[-1]) if found else None


def control_dxf(circle):
    tokens = CONTROL_TEMPLATE.format(circle=circle).split()
    return "".join(
        f"{code}\n{val}\n" for code, _, val in (tok.partition(":") for tok in tokens)
    ).encode("ascii")


def minimal_autocad_dxf_tags(version):
    """AutoCAD 2027 が AUDIT 0 件で読み込める最小の自作 DXF タグ列。"""
    return [
        (0, "SECTION"), (2, "HEADER"),
        (9, "$ACADVER"), (1, version),
        (9, "$DWGCODEPAGE"), (3, "ANSI_932"),
        (9, "$INSUNITS"), (70, "4"),
        (9, "$HANDSEED"), (5, "500"),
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
        (0, "BLOCK_RECORD"), (5, "1F"), (330, "1"), (100, "AcDbSymbolTableRecord"), (100, "AcDbBlockTableRecord"),
        (2, "*Model_Space"),
        (0, "BLOCK_RECORD"), (5, "1B"), (330, "1"), (100, "AcDbSymbolTableRecord"), (100, "AcDbBlockTableRecord"),
        (2, "*Paper_Space"),
        (0, "ENDTAB"),
        (0, "ENDSEC"),
        (0, "SECTION"), (2, "BLOCKS"),
        (0, "BLOCK"), (5, "20"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbBlockBegin"),
        (2, "*Model_Space"), (70, "0"), (10, "0.0"), (20, "0.0"), (30, "0.0"), (3, "*Model_Space"), (1, ""),
        (0, "ENDBLK"), (5, "21"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbBlockEnd"),
        (0, "BLOCK"), (5, "1C"), (330, "1B"), (100, "AcDbEntity"), (67, "1"), (8, "0"), (100, "AcDbBlockBegin"),
        (2, "*Paper_Space"), (70, "0"), (10, "0.0"), (20, "0.0"), (30, "0.0"), (3, "*Paper_Space"), (1, ""),
        (0, "ENDBLK"), (5, "1D"), (330, "1B"), (100, "AcDbEntity"), (67, "1"), (8, "0"), (100, "AcDbBlockEnd"),
        (0, "ENDSEC"),
        (0, "SECTION"), (2, "ENTITIES"),
        (0, "LINE"), (5, "30"), (330, "1F"), (100, "AcDbEntity"), (8, "0"), (100, "AcDbLine"),
        (10, "-50.0"), (20, "-50.0"), (30, "0.0"), (11, "-20.0"), (21, "-50.0"), (31, "0.0"),
        (0, "ENDSEC"),
        (0, "SECTION"), (2, "OBJECTS"),
        (0, "DICTIONARY"), (5, "C"), (330, "0"), (100, "AcDbDictionary"), (281, "1"),
        (3, "ACAD_GROUP"), (350, "D"), (3, "ACAD_PLOTSTYLENAME"), (350, "E"),
        (0, "DICTIONARY"), (5, "D"), (330, "C"), (100, "AcDbDictionary"), (281, "1"),
        (0, "ACDBDICTIONARYWDFLT"), (5, "E"), (330, "C"), (100, "AcDbDictionary"), (281, "1"),
        (3, "Normal"), (350, "F"), (100, "AcDbDictionaryWithDefault"), (340, "F"),
        (0, "ACDBPLACEHOLDER"), (5, "F"), (330, "E"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ]


def encode_ascii_dxf(tags):
    return "".join(f"{code}\n{val}\n" for code, val in tags).encode("ascii")


def encode_binary_dxf(tags):
    out = bytearray(b"AutoCAD Binary DXF\r\n\x1a\0")
    for code, val in tags:
        out += struct.pack("<h", code)
        if 10 <= code <= 59 or 110 <= code <= 149 or 210 <= code <= 239 or 460 <= code <= 469 or 1010 <= code <= 1059:
            out += struct.pack("<d", float(val))
        elif 90 <= code <= 99 or 420 <= code <= 429 or 440 <= code <= 459 or code == 1071:
            out += struct.pack("<i", int(val))
        elif 160 <= code <= 169:
            out += struct.pack("<q", int(val))
        elif (
            60 <= code <= 79
            or 170 <= code <= 179
            or 270 <= code <= 289
            or 370 <= code <= 389
            or 400 <= code <= 409
            or 1060 <= code <= 1070
        ):
            out += struct.pack("<h", int(val))
        elif 290 <= code <= 299:
            out += struct.pack("<B", int(val))
        else:
            out += val.encode("ascii") + b"\0"
    return bytes(out)


def lisp_lines():
    lines = [line.rstrip() for line in (HERE / "dump924.lsp").read_text(encoding="utf-8").splitlines()]
    lines = [line for line in lines if line.strip() and not line.lstrip().startswith(";")]
    wrong = [line for line in lines if len(line) > 200 or not line.isascii()]
    if wrong:
        raise ValueError(f"dump924.lsp の式は ASCII 200 文字以内にする: {wrong[0][:40]}")
    return lines


def mark(name, *values):
    shown = "".join(f' (princ " ") (princ {v})' for v in values)
    return f'(progn (princ "\\n{MARK} {name}"){shown} (princ "\\n") (princ))'


def build_script(handles=None, audit_only=False):
    lines = [
        mark("open", '(getvar "DWGNAME")'),
        mark("dbmod", '(getvar "DBMOD")'),
        mark("version", '(getvar "ACADVER")', '(getvar "_VERNUM")'),
    ]
    if not audit_only:
        h_arg = "nil" if not handles else "'(" + " ".join(f'"{h.upper()}"' for h in handles) + ")"
        lines += [
            *lisp_lines(),
            f'(z9-dump (strcat (getvar "DWGPREFIX") "dump.txt") {h_arg})',
            mark("dumped"),
        ]
    lines += [
        mark("audit-begin"),
        "_.AUDIT _N",
        mark("audit-end"),
        mark("done"),
        "_.QUIT _Y",
    ]
    return "".join(line + "\r\n" for line in lines)


def decode_console(raw):
    if raw.count(b"\0") > len(raw) // 4:
        return raw.decode("utf-16-le", "replace")
    return raw.decode("mbcs" if os.name == "nt" else "utf-8", "replace")


def console_lines(text):
    return [line.rstrip("\r").rpartition("\r")[2].strip() for line in text.split("\n")]


def parse_markers(text):
    found = {}
    for line in console_lines(text):
        if line.startswith(MARK + " "):
            name, _, value = line[len(MARK) + 1 :].partition(" ")
            found[name] = value.strip()
    return found


def parse_audit(text):
    lines = console_lines(text)
    try:
        i = lines.index(f"{MARK} audit-begin")
        j = lines.index(f"{MARK} audit-end", i)
    except ValueError:
        return None
    matches = [m for m in (SUMMARY.match(line) for line in lines[i + 1 : j]) if m]
    if not matches:
        return None
    errors, fixed = int(matches[-1][1]), int(matches[-1][2])
    return (errors, fixed) if fixed <= errors else None


class DumpRow:
    def __init__(self, handle, kind, layer, parts):
        self.handle = handle.upper()
        self.type = kind
        self.layer = layer
        self.fields = []
        self.xdata = []
        for part in parts:
            code_s, _, val = part.partition("=")
            if code_s.startswith("X"):
                self.xdata.append((int(code_s[1:]), val))
            else:
                self.fields.append((int(code_s), val))

    def values(self, code):
        return [v for c, v in self.fields if c == code]

    def text(self, code, default=None):
        vals = self.values(code)
        return vals[0] if vals else default

    def number(self, code, default=None):
        vals = self.values(code)
        return float(vals[0]) if vals else default

    def integer(self, code, default=0):
        vals = self.values(code)
        return int(vals[0]) if vals else default

    def point(self, code):
        vals = self.values(code)
        return [float(x) for x in vals[0].split(",")[:2]] if vals else None

    def xdata_pairs(self):
        return self.xdata


class DumpData:
    def __init__(self, text):
        self.rows = []
        self.blocks = {}
        self.by_handle = {}
        self.complete = False
        block = None
        count = 0
        for line in text.split("\n"):
            parts = line.rstrip("\r").split("\t")
            if parts == [""]:
                continue
            if parts[0] == "@END":
                self.complete = int(parts[1]) == count
            elif parts[0] == "@BLOCK":
                block = parts[1]
                self.blocks[block] = []
            else:
                row = DumpRow(parts[0], parts[1], parts[2], parts[3:])
                count += 1
                if block is None:
                    self.rows.append(row)
                    self.by_handle[row.handle] = row
                else:
                    self.blocks[block].append(row)


def parse_dump_bytes(raw):
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        text = re.sub(
            r"\\U\+([0-9A-Fa-f]{4})",
            lambda m: chr(int(m[1], 16)),
            raw.decode("mbcs" if os.name == "nt" else "latin-1", "replace"),
        )
    return DumpData(text)


class AutoCADRunner:
    def __init__(self, exe, work, timeout):
        self.exe = Path(exe)
        self.work = Path(work)
        self.timeout = timeout
        self.count = 0

    def open(self, data, suffix, handles=None, audit_only=False):
        self.count += 1
        sub = self.work / f"{self.count:04d}"
        sub.mkdir(parents=True)
        dwg_path = sub / ("drawing" + suffix.lower())
        scr_path = sub / "run.scr"
        log_path = sub / "console.log"
        dwg_path.write_bytes(data)
        scr_path.write_text(build_script(handles=handles, audit_only=audit_only), encoding="ascii", newline="")
        with open(log_path, "wb") as log:
            try:
                done = subprocess.run(
                    [str(self.exe), "/i", str(dwg_path), "/s", str(scr_path)],
                    cwd=sub,
                    stdin=subprocess.DEVNULL,
                    stdout=log,
                    stderr=subprocess.STDOUT,
                    timeout=self.timeout,
                )
            except subprocess.TimeoutExpired:
                return {"status": "timeout", "errors": None, "fixed": None, "dump": None}
        text = decode_console(log_path.read_bytes())
        marks = parse_markers(text)
        if "open" not in marks:
            return {"status": "unopened", "exit": done.returncode, "errors": None, "fixed": None, "dump": None}
        audit = parse_audit(text)
        dump_path = sub / "dump.txt"
        dump = None if audit_only else (parse_dump_bytes(dump_path.read_bytes()) if dump_path.exists() else None)
        if audit is None or (not audit_only and (dump is None or not dump.complete)) or "done" not in marks:
            return {
                "status": "error",
                "exit": done.returncode,
                "errors": audit[0] if audit else None,
                "fixed": audit[1] if audit else None,
                "dump": dump,
                "version": marks.get("version", ""),
            }
        return {
            "status": "ok",
            "exit": done.returncode,
            "version": marks.get("version", ""),
            "dbmod": marks.get("dbmod", "0") != "0",
            "errors": audit[0],
            "fixed": audit[1],
            "dump": dump,
        }


class ZumenClient:
    def __init__(self, exe):
        self.proc = subprocess.Popen(
            [str(Path(exe).resolve()), "serve", "--stdio"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
        )
        self.seq = 0
        self.rpc("session_new", {})

    def rpc(self, method, params):
        self.seq += 1
        line = json.dumps({"jsonrpc": "2.0", "id": self.seq, "method": method, "params": params}) + "\n"
        self.proc.stdin.write(line.encode("utf-8"))
        self.proc.stdin.flush()
        msg = json.loads(self.proc.stdout.readline())
        if "error" in msg:
            raise RuntimeError(f"{method}: {msg['error']}")
        return msg["result"]

    def open(self, name, data):
        r = self.rpc("push", {"name": name, "base64": base64.b64encode(data).decode("ascii")})
        if r["status"] != "ok":
            raise RuntimeError(f"push {name}: {r}")
        st, resp = self.call({"op": "open", "input": name})
        if st != "ok":
            raise RuntimeError(f"open {name}: {st} {resp}")

    def call(self, req):
        r = self.rpc("call", {"request": {"v": 1, **req}})
        return r["status"], json.loads(r["response"]) if r.get("response") else None

    def take(self, blob_id):
        r = self.rpc("take", {"blob": blob_id})
        if r["status"] != "ok":
            raise RuntimeError(f"take {blob_id}: {r}")
        return base64.b64decode(r["base64"])

    def apply_and_take(self, doc, edits):
        st, resp = self.call({"op": "apply", "doc": doc, "edits": edits})
        if st != "ok":
            raise RuntimeError(f"apply {doc}: {st} {resp['diagnostics']}")
        return resp["result"]["applied"], self.take(resp["blobs"][0]["id"])

    def entities(self, doc):
        st, resp = self.call({"op": "entities", "doc": doc, "fields": ["id", "kind", "hash", "source", "geometry"], "offset": 0, "limit": 1000})
        if st != "ok":
            raise RuntimeError(f"entities {doc}: {st}")
        return resp["result"]["items"]

    def close(self):
        self.proc.stdin.close()
        self.proc.wait()


def clean_dim(g, **updates):
    out = {k: v for k, v in g.items() if k not in ("measurement", "measurement_key", "block", "spans")}
    out.update(updates)
    return out


def clean_tbl(g, cell_updates, **updates):
    out = {k: v for k, v in g.items() if k not in ("drawn", "style", "formats")}
    out.update(updates)
    cells = []
    for i, c in enumerate(g["cells"]):
        if i in cell_updates:
            cells.append(cell_updates[i])
        else:
            cells.append({k: v for k, v in c.items() if k not in ("value", "spans", "format")})
    out["cells"] = cells
    return out


def standard_seven_dims(style):
    return [
        {"shape": "dimension", "kind": "linear", "first": [0, 0], "second": [80, 0], "line": [80, 15], "rotation": 0, "oblique": 0, "label": "measurement", "style": style},
        {"shape": "dimension", "kind": "aligned", "first": [0, 0], "second": [30, 40], "line": [30, 50], "oblique": 0, "label": "measurement", "style": style},
        {"shape": "dimension", "kind": "radius", "center": [0, 0], "chord": [20, 0], "leader": 0, "label": "measurement", "style": style},
        {"shape": "dimension", "kind": "diameter", "chord": [15, 0], "opposite": [-15, 0], "leader": 0, "label": "measurement", "style": style},
        {"shape": "dimension", "kind": "angular", "vertex": [0, 0], "first": [25, 0], "second": [0, 25], "arc": [18, 18], "label": "measurement", "style": style},
        {"shape": "dimension", "kind": "angular_lines", "first_line": [[0, 0], [25, 0]], "second_line": [[0, 0], [0, 25]], "arc": [15, 15], "label": "measurement", "style": style},
        {"shape": "dimension", "kind": "ordinate", "origin": [0, 0], "feature": [42, 10], "leader_end": [42, 20], "axis": "x", "label": "measurement", "style": style},
    ]


def arc_dim(style, cx=0, cy=0, r=30):
    return {
        "shape": "dimension", "kind": "arc_length",
        "center": [cx, cy], "first": [cx + r, cy], "second": [cx, cy + r],
        "arc": [cx + r * 0.75, cy + r * 0.75],
        "label": "measurement", "style": style,
    }


def close_num(a, b, tol=1e-5):
    return a is not None and b is not None and math.isclose(a, b, rel_tol=tol, abs_tol=tol)


def close_pt(a, b, tol=1e-5):
    return a is not None and b is not None and len(a) == 2 and close_num(a[0], b[0], tol) and close_num(a[1], b[1], tol)


def table_texts(row):
    """ACAD_TABLE の各セル（171 で区切る）の文字を再構成する（303+302 または 2+1 の分割を結合）。"""
    cells = []
    cur = None
    for code, val in row.fields:
        if code == 171:
            if cur is not None:
                cells.append(cur)
            cur = []
        elif cur is not None:
            cur.append((code, val))
    if cur is not None:
        cells.append(cur)
    if not cells:
        # 171 を含まない最小ダンプ向けのフォールバック
        t302 = "".join(v for c, v in row.fields if c in (303, 302))
        if t302:
            return [v for c, v in row.fields if c == 302]
        return [v for c, v in row.fields if c == 1]
    out = []
    for cell in cells:
        # 303* + 302 が非空なら優先、そうでなければ 2* + 1 を使う
        fmt = "".join(v for c, v in cell if c in (303, 302))
        raw = "".join(v for c, v in cell if c in (2, 1))
        out.append(fmt if fmt else raw)
    return out


def verify_case(name, suffix, data, baseline_errors, runner, checks, handles=None):
    res = runner.open(data, suffix, handles=handles)
    digest = hashlib.sha256(data).hexdigest()
    failures = []
    if res["status"] != "ok":
        failures.append(f"AutoCAD 状態が {res['status']}")
    else:
        if baseline_errors is None:
            if res["errors"] != 0 or res["fixed"] != 0:
                failures.append(f"AUDIT 誤り={res['errors']} 修復={res['fixed']}（期待 0/0）")
        else:
            if res["errors"] > baseline_errors or res["fixed"] != 0:
                failures.append(f"AUDIT 誤り={res['errors']}（入力基準 {baseline_errors}）修復={res['fixed']}")
        dump = res["dump"]
        for check in checks:
            err = check(dump)
            if err:
                failures.append(err)
    print(
        f"[{name}] status={res['status']} audit={res.get('errors')}/{res.get('fixed')} "
        f"(base={baseline_errors}) failures={len(failures)} {failures if failures else ''}",
        file=sys.stderr,
        flush=True,
    )
    return {
        "name": name,
        "format": suffix.lstrip("."),
        "sha256": digest,
        "bytes": len(data),
        "status": res["status"],
        "baseline_audit_errors": baseline_errors,
        "audit_errors": res.get("errors"),
        "audit_fixed": res.get("fixed"),
        "dbmod": res.get("dbmod"),
        "failures": failures,
    }


def check_dim(handle, expected_type, expected_style, expected_meas, expected_override=None, expected_p13=None, expected_p15=None, min_parts=3):
    h = handle.upper()

    def _check(dump):
        row = dump.by_handle.get(h)
        if row is None:
            return f"ハンドル {h} が AutoCAD にない"
        if row.type != expected_type:
            return f"{h}: 種類 {row.type} != {expected_type}"
        if expected_style and (row.text(3) or "").lower() != expected_style.lower():
            return f"{h}: スタイル {row.text(3)} != {expected_style}"
        if not close_num(row.number(42), expected_meas, 1e-4):
            return f"{h}: 測定値 {row.number(42)} != {expected_meas}"
        if expected_override is not None and row.text(1) != expected_override:
            return f"{h}: 上書き文字 {row.text(1)!r} != {expected_override!r}"
        if expected_p13 is not None and not close_pt(row.point(13), expected_p13, 1e-4):
            return f"{h}: 点13 {row.point(13)} != {expected_p13}"
        if expected_p15 is not None and not close_pt(row.point(15), expected_p15, 1e-4):
            return f"{h}: 点15 {row.point(15)} != {expected_p15}"
        blk_name = row.text(2)
        parts = dump.blocks.get(blk_name, [])
        if len(parts) < min_parts:
            return f"{h}: ブロック {blk_name} の部品数 {len(parts)} < {min_parts}"
        return None

    return _check


def check_table(handle, expected_pos, expected_dir, expected_rows, expected_cols, expected_non_empty_texts, min_parts=4):
    h = handle.upper()

    def _check(dump):
        row = dump.by_handle.get(h)
        if row is None:
            return f"表ハンドル {h} が AutoCAD にない"
        if row.type != "ACAD_TABLE":
            return f"{h}: 種類 {row.type} != ACAD_TABLE"
        if not close_pt(row.point(10), expected_pos, 1e-4):
            return f"{h}: 表位置 {row.point(10)} != {expected_pos}"
        if not close_pt(row.point(11), expected_dir, 1e-4):
            return f"{h}: 表向き {row.point(11)} != {expected_dir}"
        if row.integer(91) != expected_rows or row.integer(92) != expected_cols:
            return f"{h}: 行列 ({row.integer(91)},{row.integer(92)}) != ({expected_rows},{expected_cols})"
        actual_non_empty = [t for t in table_texts(row) if t]
        if actual_non_empty != expected_non_empty_texts:
            return f"{h}: セル文字 {actual_non_empty!r} != {expected_non_empty_texts!r}"
        blk_name = row.text(2)
        parts = dump.blocks.get(blk_name, [])
        if len(parts) < min_parts:
            return f"{h}: 表ブロック {blk_name} の部品数 {len(parts)} < {min_parts}"
        return None

    return _check


def check_dstyle(handle, expected_meas, expected_mtext):
    h = handle.upper()

    def _check(dump):
        row = dump.by_handle.get(h)
        if row is None:
            return f"DSTYLE 寸法 {h} がない"
        if not close_num(row.number(42), expected_meas, 1e-4):
            return f"{h}: 測定値 {row.number(42)} != {expected_meas}"
        xd = row.xdata_pairs()
        pairs = list(zip(xd, xd[1:]))
        has_arrow = any(a == (1070, "41") and close_num(float(b[1]), 3.625, 1e-6) for a, b in pairs if b[0] == 1040)
        has_height = any(a == (1070, "140") and close_num(float(b[1]), 4.75, 1e-6) for a, b in pairs if b[0] == 1040)
        has_dec = any(a == (1070, "271") and b == (1070, "3") for a, b in pairs)
        if not (has_arrow and has_height and has_dec):
            return f"{h}: ACAD/DSTYLE 上書き欠落 ({xd})"
        parts = dump.blocks.get(row.text(2), [])
        if any(p.type == "POINT" for p in parts):
            return f"{h}: 匿名ブロックに補助 POINT が残存"
        mtexts = [p for p in parts if p.type == "MTEXT"]
        if not mtexts or mtexts[0].text(1) != expected_mtext or not close_num(mtexts[0].number(40), 4.75, 1e-4):
            return f"{h}: MTEXT 不一致 ({[(p.text(1), p.number(40)) for p in mtexts]})"
        return None

    return _check


def handle_of(entity):
    return entity["source"]["handle"]


def run_suite(zumen_exe, autocad_exe, timeout):
    work = Path(tempfile.mkdtemp(prefix="zumen-check924-"))
    z = ZumenClient(zumen_exe)
    rigid = [0, -1, 10, 1, 0, 20]
    try:
        runner = AutoCADRunner(autocad_exe, work, timeout)
        bad = runner.open(control_dxf(ZERO_NORMAL), ".dxf")
        good = runner.open(control_dxf(""), ".dxf")
        if bad["status"] != "ok" or good["status"] != "ok" or bad["errors"] < 1 or good["errors"] != 0:
            raise RuntimeError(
                f"対照図面による監査校正に失敗: broken=({bad['status']},{bad.get('errors')}) clean=({good['status']},{good.get('errors')})"
            )
        results = []

        # 1. DXF ASCII (R2000, R2004, R2018) と Binary (R2004, R2018)
        for label, version, binary, has_arc_table in [
            ("dxf-ascii-r2000", "AC1015", False, False),
            ("dxf-ascii-r2004", "AC1018", False, True),
            ("dxf-ascii-r2018", "AC1032", False, True),
            ("dxf-binary-r2004", "AC1018", True, True),
            ("dxf-binary-r2018", "AC1032", True, True),
        ]:
            tags = minimal_autocad_dxf_tags(version)
            raw = encode_binary_dxf(tags) if binary else encode_ascii_dxf(tags)
            doc = f"{label}.dxf"
            z.open(doc, raw)
            adds = [{"kind": "add", "place": "space/0", "layer": "0", "geometry": g} for g in standard_seven_dims("Standard")]
            if has_arc_table:
                adds.append({"kind": "add", "place": "space/0", "layer": "0", "geometry": arc_dim("Standard", 0, 0, 30)})
                adds.append({
                    "kind": "add", "place": "space/0", "layer": "0",
                    "geometry": {
                        "shape": "table", "position": [120, 80], "direction": [1, 0],
                        "row_heights": [10, 8], "column_widths": [30, 40],
                        "cells": [
                            {"content": "text", "text": "表題", "span": [2, 1]},
                            {"content": "empty", "covered": True},
                            {"content": "empty"},
                            {"content": "text", "text": "D1"},
                        ],
                    },
                })
            _, b1 = z.apply_and_take(doc, adds)
            e1 = z.entities(doc)
            reps = [{
                "kind": "replace", "id": e1[1]["id"], "hash": e1[1]["hash"],
                "geometry": clean_dim(e1[1]["geometry"], second=[120.25, 0], line=[120.25, 20], label="override", content="L=<>"),
            }]
            if has_arc_table:
                reps.append({
                    "kind": "replace", "id": e1[8]["id"], "hash": e1[8]["hash"],
                    "geometry": clean_dim(e1[8]["geometry"], first=[40, 0], second=[0, 40], arc=[30, 30], label="override", content="A=<>"),
                })
                reps.append({
                    "kind": "replace", "id": e1[9]["id"], "hash": e1[9]["hash"],
                    "geometry": clean_tbl(
                        e1[9]["geometry"],
                        {0: {"content": "text", "text": "更新表", "span": [2, 1]}, 2: {"content": "text", "text": "NEW"}},
                        position=[140, 90], column_widths=[35, 40],
                    ),
                })
            _, b2 = z.apply_and_take(doc, reps)
            e2 = z.entities(doc)
            trs = [{"kind": "transform", "id": e["id"], "hash": e["hash"], "matrix": rigid} for e in e2[1:]]
            _, final_bytes = z.apply_and_take(doc, trs)
            if binary and not final_bytes.startswith(b"AutoCAD Binary DXF"):
                raise RuntimeError(f"{label}: バイナリ DXF が保持されていない")
            ef = z.entities(doc)
            checks = [
                check_dim(handle_of(ef[1]), "DIMENSION", "Standard", 120.25, expected_override="L=<>", expected_p13=[10, 20]),
                check_dim(handle_of(ef[2]), "DIMENSION", "Standard", 50.0),
                check_dim(handle_of(ef[3]), "DIMENSION", "Standard", 20.0),
                check_dim(handle_of(ef[4]), "DIMENSION", "Standard", 30.0),
                check_dim(handle_of(ef[5]), "DIMENSION", "Standard", math.pi / 2),
                check_dim(handle_of(ef[6]), "DIMENSION", "Standard", math.pi / 2),
                check_dim(handle_of(ef[7]), "DIMENSION", "Standard", 42.0, min_parts=2),
            ]
            if has_arc_table:
                checks.append(check_dim(handle_of(ef[8]), "ARC_DIMENSION", "Standard", 20.0 * math.pi, expected_override="A=<>", expected_p15=[10, 20]))
                checks.append(check_table(handle_of(ef[9]), [-80, 160], [0, 1], 2, 2, ["更新表", "NEW", "D1"]))
            results.append(verify_case(label, ".dxf", final_bytes, None, runner, checks))

        # 2. DWG R2000 標準寸法 7 種（0 エラー公開サンプル基準）
        raw_p00 = (ROOT / "samples/dwg/zumen-points-a-r2000.dwg").read_bytes()
        z.open("dwg-r2000-dims.dwg", raw_p00)
        adds = [{"kind": "add", "place": "space/0", "layer": "0", "geometry": g} for g in standard_seven_dims("ISO-25")]
        added_p00, _ = z.apply_and_take("dwg-r2000-dims.dwg", adds)
        added_ids = [a["id"] for a in added_p00]
        by_id1 = {e["id"]: e for e in z.entities("dwg-r2000-dims.dwg")}
        lin_e1 = by_id1[added_ids[0]]
        z.apply_and_take("dwg-r2000-dims.dwg", [{
            "kind": "replace", "id": lin_e1["id"], "hash": lin_e1["hash"],
            "geometry": clean_dim(lin_e1["geometry"], second=[140, 0], line=[140, 22], label="override", content="W=<>"),
        }])
        by_id2 = {e["id"]: e for e in z.entities("dwg-r2000-dims.dwg")}
        _, b_p00 = z.apply_and_take("dwg-r2000-dims.dwg", [
            {"kind": "transform", "id": eid, "hash": by_id2[eid]["hash"], "matrix": rigid} for eid in added_ids
        ])
        by_idf = {e["id"]: e for e in z.entities("dwg-r2000-dims.dwg")}
        results.append(verify_case("dwg-r2000-dims", ".dwg", b_p00, None, runner, [
            check_dim(handle_of(by_idf[added_ids[0]]), "DIMENSION", "ISO-25", 140.0, expected_override="W=<>", expected_p13=[10, 20]),
            check_dim(handle_of(by_idf[added_ids[1]]), "DIMENSION", "ISO-25", 50.0),
            check_dim(handle_of(by_idf[added_ids[2]]), "DIMENSION", "ISO-25", 20.0),
            check_dim(handle_of(by_idf[added_ids[3]]), "DIMENSION", "ISO-25", 30.0),
            check_dim(handle_of(by_idf[added_ids[4]]), "DIMENSION", "ISO-25", math.pi / 2),
            check_dim(handle_of(by_idf[added_ids[5]]), "DIMENSION", "ISO-25", math.pi / 2),
            check_dim(handle_of(by_idf[added_ids[6]]), "DIMENSION", "ISO-25", 42.0, min_parts=2),
        ]))

        # 3. DWG R2004 / R2018 ARC_DIMENSION + 標準寸法（0 エラー公開サンプル基準）
        for label, sample_name in [("dwg-r2004-arcdim", "zumen-arcdim-r2004.dwg"), ("dwg-r2018-arcdim", "zumen-arcdim-r2018.dwg")]:
            raw = (ROOT / "samples/dwg" / sample_name).read_bytes()
            z.open(label + ".dwg", raw)
            e0 = z.entities(label + ".dwg")
            idx0 = len(e0)
            adds = [{"kind": "add", "place": "space/0", "layer": "0", "geometry": g} for g in standard_seven_dims("ISO-25")]
            adds.append({"kind": "add", "place": "space/0", "layer": "0", "geometry": arc_dim("ISO-25", 100, 0, 30)})
            z.apply_and_take(label + ".dwg", adds)
            e1 = z.entities(label + ".dwg")
            z.apply_and_take(label + ".dwg", [
                {"kind": "replace", "id": e1[idx0]["id"], "hash": e1[idx0]["hash"],
                 "geometry": clean_dim(e1[idx0]["geometry"], second=[140, 0], line=[140, 22], label="override", content="W=<>")},
                {"kind": "replace", "id": e1[idx0 + 7]["id"], "hash": e1[idx0 + 7]["hash"],
                 "geometry": clean_dim(e1[idx0 + 7]["geometry"], first=[140, 0], second=[100, 40], arc=[135, 35], label="override", content="ARC=<>")},
            ])
            e2 = z.entities(label + ".dwg")
            _, b_out = z.apply_and_take(label + ".dwg", [
                {"kind": "transform", "id": e["id"], "hash": e["hash"], "matrix": rigid} for e in e2[idx0:]
            ])
            ef = z.entities(label + ".dwg")
            results.append(verify_case(label, ".dwg", b_out, None, runner, [
                check_dim(handle_of(ef[idx0]), "DIMENSION", "ISO-25", 140.0, expected_override="W=<>"),
                check_dim(handle_of(ef[idx0 + 7]), "ARC_DIMENSION", "ISO-25", 20.0 * math.pi, expected_override="ARC=<>", expected_p15=[10, 120]),
            ]))

        # 4. DWG 表: R2004 新規表 (table-add-r2004), R2010/R2013/R2018 (table-styled-r*), R2018 Standard 余白・表題結合 (table-title-standard-r2018)
        for label, fname, is_r2004, is_title_std in [
            ("dwg-r2004-table", "table-add-r2004.dwg", True, False),
            ("dwg-r2010-table", "table-styled-r2010.dwg", False, False),
            ("dwg-r2013-table", "table-styled-r2013.dwg", False, False),
            ("dwg-r2018-table", "table-styled-r2018.dwg", False, False),
            ("dwg-r2018-table-standard", "table-title-standard-r2018.dwg", False, True),
        ]:
            raw = (ROOT / "crates/zumen-acad/tests/fixtures" / fname).read_bytes()
            base_res = runner.open(raw, ".dwg", audit_only=True)
            base_err = base_res["errors"]
            if base_res["status"] != "ok":
                raise RuntimeError(f"基準 {fname} を AutoCAD で開けない: {base_res}")
            doc = label + ".dwg"
            z.open(doc, raw)
            if is_title_std:
                add_tbl = {
                    "shape": "table", "position": [100, 80], "direction": [1, 0],
                    "row_heights": [12, 10, 10], "column_widths": [60, 60],
                    "cells": [
                        {"content": "text", "text": "一覧"}, {"content": "empty"},
                        {"content": "text", "text": "品名"}, {"content": "text", "text": "数量"},
                        {"content": "text", "text": "ボルト"}, {"content": "text", "text": "12"},
                    ],
                }
            else:
                c0 = "C00" if is_r2004 else "見出し1"
                c3 = "C11" if is_r2004 else "値2"
                add_tbl = {
                    "shape": "table", "position": [120, 80], "direction": [1, 0],
                    "row_heights": [10, 12], "column_widths": [25, 35],
                    "cells": [
                        {"content": "text", "text": c0}, {"content": "empty"},
                        {"content": "text", "text": "a" * 251}, {"content": "text", "text": c3},
                    ],
                }
            z.apply_and_take(doc, [{"kind": "add", "place": "space/0", "layer": "0", "geometry": add_tbl}])
            e1 = z.entities(doc)
            t_ent = e1[-1]
            if is_title_std:
                rep_g = clean_tbl(t_ent["geometry"], {
                    0: {"content": "text", "text": "改訂表", "span": [2, 1]},
                    5: {"content": "text", "text": "24"},
                }, row_heights=[14, 11, 11], column_widths=[70, 70])
            else:
                new0 = "EDIT_R2004" if is_r2004 else "更新セル"
                rep_g = clean_tbl(t_ent["geometry"], {
                    0: {"content": "text", "text": new0},
                    1: {"content": "text", "text": "FILLED"},
                }, position=[130, 90], row_heights=[14, 16], column_widths=[30, 45])
            z.apply_and_take(doc, [{"kind": "replace", "id": t_ent["id"], "hash": t_ent["hash"], "geometry": rep_g}])
            e2 = z.entities(doc)
            t_ent2 = e2[-1]
            _, b_out = z.apply_and_take(doc, [{"kind": "transform", "id": t_ent2["id"], "hash": t_ent2["hash"], "matrix": rigid}])
            ef = z.entities(doc)
            tf = ef[-1]
            if is_title_std:
                # (100, 80) -> (-80+10, 100+20) = (-70, 120)
                chk = check_table(handle_of(tf), [-70, 120], [0, 1], 3, 2, ["改訂表", "品名", "数量", "ボルト", "24"])
            else:
                new0 = "EDIT_R2004" if is_r2004 else "更新セル"
                c3 = "C11" if is_r2004 else "値2"
                # (130, 90) -> (-90+10, 130+20) = (-80, 150)
                chk = check_table(handle_of(tf), [-80, 150], [0, 1], 2, 2, [new0, "FILLED", "a" * 251, c3])
            results.append(verify_case(label, ".dwg", b_out, base_err, runner, [chk], handles=[handle_of(tf)]))

        # 5. DWG #905 DSTYLE (R2010, R2013, R2018): replace (50 -> 100.125) -> rigid transform
        for ver in ("r2010", "r2013", "r2018"):
            label = f"dwg-{ver}-dstyle"
            raw = (ROOT / f"crates/zumen-acad/tests/fixtures/dim-dstyle-{ver}.dwg").read_bytes()
            base_res = runner.open(raw, ".dwg", audit_only=True)
            base_err = base_res["errors"]
            if base_res["status"] != "ok":
                raise RuntimeError(f"基準 dim-dstyle-{ver}.dwg を開けない: {base_res}")
            doc = label + ".dwg"
            z.open(doc, raw)
            e0 = z.entities(doc)
            dim = next(e for e in e0 if e["kind"] == "dimension")
            rep_g = clean_dim(dim["geometry"], first=[0, 0], second=[60.075, 80.1], line=[48, 89])
            rep_g.pop("text_position", None)
            z.apply_and_take(doc, [{"kind": "replace", "id": dim["id"], "hash": dim["hash"], "geometry": rep_g}])
            e1 = z.entities(doc)
            dim1 = next(e for e in e1 if e["id"] == dim["id"])
            _, b_out = z.apply_and_take(doc, [{"kind": "transform", "id": dim1["id"], "hash": dim1["hash"], "matrix": rigid}])
            results.append(verify_case(label, ".dwg", b_out, base_err, runner, [
                check_dstyle(handle_of(dim1), 100.125, "100.125"),
            ]))

        return {
            "autocad_version": good.get("version", ""),
            "control": {"broken_errors": bad["errors"], "clean_errors": good["errors"]},
            "cases": results,
            "failed_count": sum(1 for r in results if r["failures"]),
        }
    finally:
        z.close()
        shutil.rmtree(work, ignore_errors=True)


def main():
    parser = argparse.ArgumentParser(description="#924 寸法・表の書き戻しを AutoCAD Core Console で検証する")
    parser.add_argument("--zumen", default=str(ROOT / "target/debug/zumen.exe"), help="zumen CLI の実行ファイル")
    parser.add_argument("--exe", help="accoreconsole.exe のパス（既定: 環境変数 ZUMEN_ACCORECONSOLE または既定導入先）")
    parser.add_argument("--timeout", type=float, default=120.0, help="1 図面の待機秒数（既定 120）")
    parser.add_argument("--json", help="結果 JSON の出力先（任意）")
    args = parser.parse_args()
    exe = find_exe(args.exe)
    if exe is None:
        print("accoreconsole.exe が見つかりません（--exe または ZUMEN_ACCORECONSOLE で指定してください）", file=sys.stderr)
        return 2
    if not Path(args.zumen).is_file():
        print("zumen 実行ファイルが見つかりません（先に cargo build -p zumen-cli を実行してください）", file=sys.stderr)
        return 2
    try:
        report = run_suite(args.zumen, exe, args.timeout)
    except RuntimeError as exc:
        print(f"実行エラー: {exc}", file=sys.stderr)
        return 2
    text = json.dumps(report, ensure_ascii=False, indent=2)
    if args.json:
        Path(args.json).write_text(text + "\n", encoding="utf-8")
    print(text)
    return 0 if report["failed_count"] == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
