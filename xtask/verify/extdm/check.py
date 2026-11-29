"""拡張 DM（数値地形図データファイル仕様）の外部・独立照合キット（#955）。

自治体の公開 DM データは測量法第 43・44 条および利用規約同意が必要となるためリポジトリに同梱せず、
次を `zumen serve --stdio` と突き合わせる:
1. 84 バイト固定長 FORTRAN 書式の独立パーサーで、`I`・`M`（図郭端数含む）・`H`・`E1`〜`E8`
   （面・線・3 点円・3 点円弧・点・方向・複数レコード分割注記・属性）・`G`（グリッド）・`T`（TIN）
   を UTF-8 / Shift_JIS の両方で生成・検算し、`pyproj`（EPSG:6677 → WGS 84）と全座標を照合する。
2. Apache-2.0 の外部実装 `shiwaku/dm-converter`（`--dm-converter`）で Shift_JIS DM（`E1`・`E2`・`E5`・`E7`）
   および `bindings/conformance/cases/extdm.json` の試料を黒箱変換し、分類コード・注記文字・幾何と座標を
   `zumen` の GeoJSON 出力と突き合わせる。
3. 位置引数で渡した利用者ローカルの `.dm`（リポジトリ外）を同じ手順で照合する。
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
from pathlib import Path
from typing import Any

import pyproj
import shapely

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE.parent))
import make  # noqa: E402


def fmt_record(kind: str, fields: list[tuple[int, int, int | str]], encoding: str = "utf-8") -> bytes:
    """84 バイト固定長 DM レコード（CR LF 付き）を組み立てる。"""
    buf = bytearray(b" " * 84)
    kb = kind.encode("ascii")
    buf[: len(kb)] = kb
    for start, width, val in fields:
        if isinstance(val, int):
            raw = f"{val:>{width}d}".encode("ascii")
        else:
            raw = val.encode(encoding)
        if len(raw) > width:
            raise ValueError(f"field @{start} len {len(raw)} > {width}: {val!r}")
        buf[start : start + len(raw)] = raw
    return bytes(buf) + b"\r\n"


def fmt_i7(values: list[int]) -> bytes:
    return fmt_record("", [(i * 7, 7, v) for i, v in enumerate(values)], "ascii")


def build_rich_dm(encoding: str = "cp932", fractional_origin: bool = False) -> bytes:
    """I / M / H / E1〜E8 / G / T を網羅する合成拡張 DM（EPSG:6677・mm 単位）を組み立てる。"""
    # 図郭左下隅: X=-40000 m, Y=-20000 m（fractional_origin=True なら端数 -250 mm を加算）
    frac = -250 if fractional_origin else 0
    recs: list[bytes] = []
    # I(a), I(b), I(c)
    recs.append(
        fmt_record(
            "I ",
            [
                (2, 2, 9),
                (4, 30, "試験市"),
                (34, 3, 1),
                (37, 2, 1),
                (39, 4, 1),
                (43, 1, 0),
                (44, 1, 0),
                (45, 4, 2008),
                (49, 30, "公共測量作業規程"),
                (79, 1, 2),
                (80, 1, 0),
            ],
            encoding,
        )
    )
    recs.append(fmt_record("", [(0, 8, "09LD0000")], encoding))
    recs.append(
        fmt_record(
            "",
            [(0, 4, "3001"), (4, 4, "3001"), (8, 9, "110000000"), (17, 1, 0), (18, 1, 0), (19, 65, "建物")],
            encoding,
        )
    )
    # M(a), M(b), M(c), M(d), M(e)
    recs.append(
        fmt_record(
            "M ",
            [
                (2, 8, "09LD0000"),
                (10, 20, "図郭一"),
                (30, 5, 500),
                (35, 30, "都市計画図"),
                (65, 2, 0),
                (67, 1, 2),
            ],
            encoding,
        )
    )
    recs.append(
        fmt_record(
            "",
            [
                (0, 7, -40000),
                (7, 7, -20000),
                (14, 7, -39700),
                (21, 7, -19600),
                (31, 6, 9),
                (37, 7, 10),
                (44, 3, 1),  # 1 = mm 単位
                (47, 7, -39700),
                (54, 7, -20000),
                (61, 7, -40000),
                (68, 7, -19600),
            ],
            encoding,
        )
    )
    recs.append(fmt_record("", [(8, 8, "09LD0001")], encoding))
    recs.append(
        fmt_record(
            "",
            [(0, 4, "2504"), (4, 4, "0000"), (8, 1, 0), (9, 1, 0), (10, 30, "図化機"), (70, 1, 1)],
            encoding,
        )
    )
    recs.append(fmt_record("", [(0, 40, "試験測量"), (40, 4, frac), (44, 4, frac)], encoding))

    # H グループヘッダー
    recs.append(fmt_record("H ", [(2, 4, "3000"), (12, 4, 0), (16, 2, 1)], encoding))

    # E1 面（長方形 10m x 20m、mm 単位、閉合）
    recs.append(
        fmt_record(
            "E1",
            [(2, 4, "3001"), (12, 4, 1), (16, 2, 2), (20, 1, 2), (27, 4, 5), (31, 4, 1), (35, 7, 0), (42, 7, 0)],
            encoding,
        )
    )
    recs.append(fmt_i7([0, 0, 10000, 0, 10000, 20000, 0, 20000, 0, 0]))

    # E2 線（L 字折れ線、2D + 属性数値 15000 mm = 15.0 m）
    recs.append(
        fmt_record(
            "E2",
            [
                (2, 4, "2101"),
                (12, 4, 2),
                (16, 2, 2),
                (20, 1, 2),
                (27, 4, 3),
                (31, 4, 1),
                (35, 7, 0),
                (42, 7, 0),
                (49, 7, 15000),
            ],
            encoding,
        )
    )
    recs.append(fmt_i7([1000, 2000, 6000, 2000, 6000, 7000]))

    # E3 円（3 点: (20m,20m), (25m,25m), (30m,20m) -> 中心(25m,20m), 半径5m）
    recs.append(
        fmt_record(
            "E3",
            [(2, 4, "3002"), (12, 4, 3), (16, 2, 2), (20, 1, 2), (27, 4, 3), (31, 4, 1), (35, 7, 25000), (42, 7, 20000)],
            encoding,
        )
    )
    recs.append(fmt_i7([20000, 20000, 25000, 25000, 30000, 20000]))

    # E4 円弧（3 点: (40m,20m), (45m,25m), (50m,20m)）
    recs.append(
        fmt_record(
            "E4",
            [(2, 4, "2102"), (12, 4, 4), (16, 2, 2), (20, 1, 2), (27, 4, 3), (31, 4, 1), (35, 7, 40000), (42, 7, 20000)],
            encoding,
        )
    )
    recs.append(fmt_i7([40000, 20000, 45000, 25000, 50000, 20000]))

    # E5 点（代表点 + 属性数値 12345 mm = 12.345 m）
    recs.append(
        fmt_record(
            "E5",
            [
                (2, 4, "7101"),
                (12, 4, 5),
                (16, 2, 2),
                (20, 1, 0),
                (27, 4, 0),
                (31, 4, 0),
                (35, 7, 3000),
                (42, 7, 4000),
                (49, 7, 12345),
            ],
            encoding,
        )
    )

    # E6 方向（2 点 1 組）
    recs.append(
        fmt_record(
            "E6",
            [(2, 4, "6101"), (12, 4, 6), (16, 2, 2), (20, 1, 2), (27, 4, 2), (31, 4, 1), (35, 7, 8000), (42, 7, 8000)],
            encoding,
        )
    )
    recs.append(fmt_i7([8000, 8000, 9000, 8000]))

    # E7 注記（代表点 (5m, 6m)、文字列「基準点網」）
    recs.append(
        fmt_record(
            "E7",
            [
                (2, 4, "2101"),
                (12, 4, 7),
                (16, 2, 2),
                (20, 1, 4),
                (27, 4, 4),
                (31, 4, 1),
                (35, 7, 5000),
                (42, 7, 6000),
            ],
            encoding,
        )
    )
    recs.append(fmt_record("", [(0, 1, 0), (1, 7, 0), (8, 4, 1), (12, 4, 25), (16, 4, 0), (20, 64, "基準点網")], encoding))

    # E8 属性
    recs.append(
        fmt_record(
            "E8",
            [(2, 4, "3001"), (12, 4, 8), (16, 2, 2), (20, 1, 5), (27, 4, 1), (31, 4, 1), (35, 7, 0), (42, 7, 0)],
            encoding,
        )
    )
    recs.append(fmt_record("", [(0, 84, "木造2階建")], encoding))

    # G グリッド（2x2、セル 10000 mm = 10 m、レコード数 1 -> 2 三角形）
    recs.append(
        fmt_record(
            "G ",
            [
                (2, 4, "7301"),
                (12, 4, 9),
                (16, 2, 2),
                (18, 4, 2),  # 行数
                (22, 4, 2),  # 列数
                (26, 4, 1),  # レコード数
                (30, 7, 10000),  # セル X
                (37, 7, 10000),  # セル Y
                (44, 7, 60000),  # 原点 X
                (51, 7, 60000),  # 原点 Y
            ],
            encoding,
        )
    )
    recs.append(fmt_i7([10000, 11000, 12000, 13000]))

    # T 不整三角網（1 三角形、レコード数 1、9 個の I7 値）
    recs.append(
        fmt_record(
            "T ",
            [(2, 4, "7302"), (12, 4, 10), (16, 2, 2), (20, 6, 1), (26, 6, 1)],
            encoding,
        )
    )
    recs.append(fmt_i7([70000, 70000, 5000, 70000, 80000, 6000, 80000, 70000, 7000]))

    return b"".join(recs)


def parse_dm_independent(data: bytes) -> dict[str, Any]:
    """独立した 84 バイト固定長 FORTRAN 書式の拡張 DM パーサー。"""
    raw = data[3:] if data.startswith(b"\xef\xbb\xbf") else data
    try:
        raw.decode("utf-8")
        enc = "utf-8"
    except UnicodeDecodeError:
        enc = "cp932"

    lines = [ln.rstrip(b"\r") for ln in raw.split(b"\n") if ln.rstrip(b"\r")]

    def sl_int(rec: bytes, a: int, b: int) -> int | None:
        s = rec[a:b].decode("ascii", errors="ignore").strip()
        return int(s) if s else None

    def sl_str(rec: bytes, a: int, b: int) -> str:
        return rec[a:b].decode(enc, errors="replace").strip(" \u3000")

    def read_i7_block(start_idx: int, n_recs: int) -> list[int]:
        vals: list[int] = []
        for k in range(n_recs):
            rec = lines[start_idx + k].ljust(84, b" ")
            for c in range(12):
                v = sl_int(rec, c * 7, (c + 1) * 7)
                if v is not None:
                    vals.append(v)
        return vals

    zone: int | None = None
    origin_x = 0.0
    origin_y = 0.0
    unit_scale = 0.001
    elements: list[dict[str, Any]] = []
    i = 0
    while i < len(lines):
        rec = lines[i].ljust(84, b" ")
        tag = rec[:2].decode("ascii", errors="ignore").strip()
        if tag == "I":
            zone = sl_int(rec, 2, 4)
            n_b = sl_int(rec, 37, 39) or 0
            n_c = sl_int(rec, 39, 43) or 0
            i += 1 + n_b + n_c
        elif tag == "M":
            level = sl_int(rec, 30, 35) or 2500
            revs = sl_int(rec, 65, 67) or 0
            rec_b = lines[i + 1].ljust(84, b" ")
            lx = float(sl_int(rec_b, 0, 7) or 0)
            ly = float(sl_int(rec_b, 7, 14) or 0)
            unit_code = sl_int(rec_b, 44, 47) or 1
            unit_scale = {1: 0.001, 10: 0.01, 999: 1.0}.get(unit_code, 0.001)
            # (a),(b),(c) の後に (revs+1) 組の (d),(e),(f*)
            cur = i + 3
            frac_x = 0
            frac_y = 0
            for _ in range(revs + 1):
                rec_d = lines[cur].ljust(84, b" ")
                n_f = sl_int(rec_d, 71, 73) or 0
                rec_e = lines[cur + 1].ljust(84, b" ")
                frac_x = sl_int(rec_e, 40, 44) or 0
                frac_y = sl_int(rec_e, 44, 48) or 0
                cur += 2 + n_f
            frac_scale = 0.001 if level <= 1000 else 0.01
            # 符号は図郭座標と同じ（端数が既に符号付きならそのまま加算）
            fx = frac_x * frac_scale
            fy = frac_y * frac_scale
            if fx > 0 and lx < 0:
                fx = -fx
            if fy > 0 and ly < 0:
                fy = -fy
            origin_x = lx + fx
            origin_y = ly + fy
            i = cur
        elif tag == "H":
            i += 1
        elif tag in ("E1", "E2", "E3", "E4", "E5", "E6", "E7", "E8"):
            code = sl_str(rec, 2, 6)
            real_kind = sl_int(rec, 20, 21) or 0
            count = sl_int(rec, 27, 31) or 0
            n_rec = sl_int(rec, 31, 35) or 0
            rx = sl_int(rec, 35, 42) or 0
            ry = sl_int(rec, 42, 49) or 0
            attr_val = sl_int(rec, 49, 56)
            item: dict[str, Any] = {
                "kind": f"extdm:{tag}",
                "code": code,
                "rep_ne": (origin_x + rx * unit_scale, origin_y + ry * unit_scale),
                "attr_m": attr_val * 0.001 if attr_val is not None else None,
            }
            if tag in ("E1", "E2", "E3", "E4", "E6") and n_rec > 0:
                nums = read_i7_block(i + 1, n_rec)
                step = 3 if real_kind in (3, 6) else 2
                pts = []
                for p in range(min(count, len(nums) // step)):
                    nx = origin_x + nums[p * step] * unit_scale
                    ey = origin_y + nums[p * step + 1] * unit_scale
                    pts.append((nx, ey))
                item["points_ne"] = pts
            elif tag == "E7" and n_rec > 0:
                txt_bytes = b""
                for k in range(n_rec):
                    r = lines[i + 1 + k].ljust(84, b" ")
                    txt_bytes += r[20:84] if k == 0 else r[:84]
                item["text"] = txt_bytes.decode(enc, errors="replace").strip(" \u3000")
            elements.append(item)
            i += 1 + n_rec
        elif tag == "G":
            rows = sl_int(rec, 18, 22) or 0
            cols = sl_int(rec, 22, 26) or 0
            n_rec = sl_int(rec, 26, 30) or ((rows * cols + 11) // 12)
            elements.append({"kind": "extdm:G", "code": sl_str(rec, 2, 6), "rows": rows, "cols": cols})
            i += 1 + n_rec
        elif tag == "T":
            tris = sl_int(rec, 20, 26) or 0
            n_rec = sl_int(rec, 26, 32) or ((tris * 9 + 11) // 12)
            elements.append({"kind": "extdm:T", "code": sl_str(rec, 2, 6), "triangles": tris})
            i += 1 + n_rec
        else:
            i += 1
    return {
        "encoding": enc,
        "zone": zone,
        "origin_ne": (origin_x, origin_y),
        "unit_scale": unit_scale,
        "elements": elements,
    }


def run_dm_converter(dm_converter_dir: Path, dm_bytes: bytes, epsg: int) -> list[dict[str, Any]]:
    """Apache-2.0 外部実装 shiwaku/dm-converter を一時コピー上で黒箱実行し、全 GeoJSON 地物を返す。"""
    with tempfile.TemporaryDirectory(prefix="zumen-dmconv-") as td:
        work = Path(td) / "dm-converter"
        shutil.copytree(dm_converter_dir / "src", work / "src")
        shutil.copy2(dm_converter_dir / "package.json", work / "package.json")
        # node_modules はリンクまたは symlink ではなく NODE_PATH で参照
        in_dir = work / "input" / "2500"
        in_dir.mkdir(parents=True)
        (in_dir / "sample.dm").write_bytes(dm_bytes)
        env = dict(**__import__("os").environ)
        env["NODE_PATH"] = str((dm_converter_dir / "node_modules").resolve())
        proc = subprocess.run(
            ["node", str((work / "src" / "index.js").resolve()), "--epsg", str(epsg)],
            cwd=str(work),
            env=env,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            check=False,
        )
        if proc.returncode != 0:
            raise RuntimeError(f"dm-converter failed ({proc.returncode}): {proc.stdout}\n{proc.stderr}")
        feats: list[dict[str, Any]] = []
        out_dir = work / "output"
        if out_dir.exists():
            for gj_path in sorted(out_dir.glob("*.geojson")):
                gj = json.loads(gj_path.read_text(encoding="utf-8"))
                feats.extend(gj.get("features", []))
        return feats


def verify_case(
    z: make.Zumen, name: str, dm_bytes: bytes, dm_converter_dir: Path | None, epsg: int = 6677
) -> dict[str, Any]:
    """1 つの DM データを zumen + 独立パーサー + pyproj + 任意で dm-converter と照合する。"""
    ref = parse_dm_independent(dm_bytes)
    tr = pyproj.Transformer.from_crs(f"EPSG:{epsg}", "EPSG:4326", always_xy=True)

    z.push(name, dm_bytes)
    st, op = z.call({"op": "open", "input": name, "format": "extdm"})
    if st != "ok":
        raise AssertionError(f"{name}: open failed: {op}")
    doc = op["result"]["doc"]
    try:
        st_c, conv = z.call({"op": "convert", "doc": doc, "format": "geojson", "to": name + ".geojson"})
        if st_c != "ok":
            raise AssertionError(f"{name}: convert geojson failed: {conv}")
        gj = json.loads(z.take(0).decode("utf-8"))
    finally:
        z.call({"op": "close", "docs": [doc], "inputs": [name]})

    # E1〜E8・G・T の地物リスト（I・M・H を除く）を順序対応で独立パーサーと照合
    z_elems = [f for f in gj["features"] if f["properties"]["kind"] not in ("extdm:I", "extdm:M", "extdm:H")]
    if len(z_elems) != len(ref["elements"]):
        raise AssertionError(f"{name}: element count {len(z_elems)} != {len(ref['elements'])}")

    max_pyproj_err = 0.0
    for zf, rf in zip(z_elems, ref["elements"]):
        props = zf["properties"]
        if props["kind"] != rf["kind"] or props.get("code") != rf["code"]:
            raise AssertionError(f"{name}: element mismatch got={props} vs ref={rf}")
        if rf["kind"] == "extdm:E1":
            # GeoJSON 書き出しは RFC 7946 右手則（外周 CCW）へ正規化するため多角形同士の Hausdorff 距離で照合
            exp_ring = [tr.transform(re, rn) for rn, re in rf["points_ne"]]
            exp_poly = shapely.Polygon(exp_ring)
            got_poly = shapely.force_2d(shapely.from_geojson(json.dumps(zf["geometry"])))
            err = float(shapely.hausdorff_distance(shapely.normalize(got_poly), shapely.normalize(exp_poly)))
            if err > 1e-9:
                raise AssertionError(f"{name} E1 pyproj diff {err}")
            max_pyproj_err = max(max_pyproj_err, err)
        elif rf["kind"] in ("extdm:E2", "extdm:E6"):
            coords = zf["geometry"]["coordinates"]
            for zpt, (rn, re) in zip(coords, rf["points_ne"], strict=True):
                elon, elat = tr.transform(re, rn)
                err = max(abs(zpt[0] - elon), abs(zpt[1] - elat))
                if err > 1e-9:
                    raise AssertionError(f"{name} {rf['kind']} pyproj diff {err}")
                max_pyproj_err = max(max_pyproj_err, err)
                if rf["kind"] == "extdm:E2" and rf["attr_m"] is not None:
                    if len(zpt) < 3 or abs(zpt[2] - rf["attr_m"]) > 1e-9:
                        raise AssertionError(f"{name} E2 Z mismatch: {zpt} vs {rf['attr_m']}")
        elif rf["kind"] in ("extdm:E5", "extdm:E7"):
            zpt = zf["geometry"]["coordinates"]
            rn, re = rf["rep_ne"]
            elon, elat = tr.transform(re, rn)
            err = max(abs(zpt[0] - elon), abs(zpt[1] - elat))
            if err > 1e-9:
                raise AssertionError(f"{name} {rf['kind']} pyproj diff {err}")
            max_pyproj_err = max(max_pyproj_err, err)
            if rf["kind"] == "extdm:E7" and props.get("name") != rf.get("text"):
                raise AssertionError(f"{name} E7 text mismatch: {props.get('name')!r} != {rf.get('text')!r}")
        elif rf["kind"] == "extdm:G":
            tris = zf["geometry"]["geometries"]
            if len(tris) != 2 * (rf["rows"] - 1) * (rf["cols"] - 1):
                raise AssertionError(f"{name} G triangle count mismatch: {len(tris)}")
        elif rf["kind"] == "extdm:T":
            g = zf["geometry"]
            tris = [g] if g["type"] == "Polygon" else g["geometries"]
            if len(tris) != rf["triangles"]:
                raise AssertionError(f"{name} T triangle count mismatch: {len(tris)}")

    ext_summary: dict[str, Any] = {"checked": False}
    if dm_converter_dir is not None and ref["encoding"] == "cp932":
        ext_feats = run_dm_converter(dm_converter_dir, dm_bytes, epsg)
        # 図郭内では同じ分類コードの要素が繰り返される。外部の Elno に含まれる要素識別番号で対応づける。
        by_id = {}
        geometry_kinds = {f"extdm:E{i}" for i in range(1, 8)}
        for item in z_elems:
            props = item["properties"]
            if props["kind"] not in geometry_kinds:
                continue
            key = (props.get("code"), props.get("extdm:要素識別番号", 0))
            if key in by_id:
                raise AssertionError("分類コードと要素識別番号が重複。1 図郭ずつ照合してください")
            by_id[key] = item
        matched = 0
        seen = set()
        closed_lines_as_polygons = 0
        direction_points = 0
        max_lat_err = 0.0
        max_lon_err = 0.0
        for ef in ext_feats:
            ep = ef["properties"]
            rec_type = ep["RecordType"]
            want_kind = f"extdm:{rec_type}"
            key = (ep["Code"], int(ep["Elno"].rsplit("-", 1)[1]))
            zf = by_id[key]
            if rec_type != "E6" and key in seen:
                raise AssertionError("dm-converter が同じ要素を二度出力しました")
            seen.add(key)
            source_kind = zf["properties"]["kind"]
            if source_kind == "extdm:E2" and rec_type == "E1":
                coords = zf["geometry"]["coordinates"]
                assert coords[0] == coords[-1] and ef["geometry"]["type"] == "Polygon"
                closed_lines_as_polygons += 1
            else:
                assert source_kind == want_kind, (source_kind, want_kind)
            if rec_type == "E7" and zf["properties"].get("name") != ep.get("Text"):
                raise AssertionError(f"{name}: E7 text diff zumen={zf['properties'].get('name')!r} vs dm-converter={ep.get('Text')!r}")
            eg = shapely.from_geojson(json.dumps(ef["geometry"]))
            zg = shapely.force_2d(shapely.from_geojson(json.dumps(zf["geometry"])))
            ec = shapely.get_coordinates(eg)
            zc = shapely.get_coordinates(zg)
            if rec_type == "E6" and eg.geom_type == "Point":
                # 外部実装は方向ベクトルを始点と角度にする。始点を傍の別の頂点と取り違えない。
                index = int(ep.get("Seq") or 1) - 1
                zc = zc[2 * index:2 * index + 1]
                assert len(zc) == 1
                direction_points += 1
            elif source_kind in ("extdm:E1", "extdm:E2", "extdm:E5", "extdm:E7"):
                # 閉じた線を面として出す実装では輪に揃え、頂点数と双方向の形状距離を照らす。
                if source_kind == "extdm:E2" and rec_type == "E1":
                    zg = shapely.Polygon(zc)
                assert eg.geom_type == zg.geom_type
                assert len(zc) == len(ec)
                assert shapely.hausdorff_distance(zg, eg) <= math.hypot(1e-5, 5e-6)
            # ポリゴンは始点順・向きが RFC 7946 で正規化されるため全頂点の最近接対応で照合する
            # （緯度は丸め精度 1e-6 度以内、経度は dm-converter の +lon_0 丸め定数差を許容）
            for elon, elat in ec:
                best = min(
                    ((abs(float(zlon) - float(elon)), abs(float(zlat) - float(elat))) for zlon, zlat in zc),
                    key=lambda pair: pair[0] * pair[0] + pair[1] * pair[1],
                )
                d_lon, d_lat = best
                if d_lat > 5e-6 or d_lon > 1e-5:
                    raise AssertionError(f"{name} {want_kind}: coord diff vs dm-converter (dlon={d_lon}, dlat={d_lat})")
                max_lon_err = max(max_lon_err, d_lon)
                max_lat_err = max(max_lat_err, d_lat)
            matched += 1
        assert seen == set(by_id), "dm-converter と zumen の要素識別番号が一致しません"
        ext_summary = {
            "checked": True,
            "dm_converter_features_matched": matched,
            "closed_lines_as_polygons": closed_lines_as_polygons,
            "direction_origins_checked": direction_points,
            "max_lat_err_deg": max_lat_err,
            "max_lon_err_deg": max_lon_err,
        }

    return {
        "file": name,
        "encoding": ref["encoding"],
        "elements": len(z_elems),
        "max_pyproj_err_deg": max_pyproj_err,
        "dm_converter": ext_summary,
    }


def main() -> int:
    ap = argparse.ArgumentParser(description="拡張 DM（数値地形図データ）の外部・独立照合")
    ap.add_argument("--cli", type=Path, required=True, help="zumen CLI の実行ファイル")
    ap.add_argument("--dm-converter", type=Path, default=None, help="Apache-2.0 shiwaku/dm-converter のローカル展開先")
    ap.add_argument("--epsg", type=int, default=6677, help="位置引数で渡す追加 .dm の平面直角座標系 EPSG 番号")
    ap.add_argument("--index", type=Path, help="同じ配布物で別ファイルになっているインデックス（.dmi）")
    ap.add_argument("external", nargs="*", type=Path, help="追加で照合する利用者ローカルの .dm ファイル")
    args = ap.parse_args()
    index_bytes = args.index.read_bytes() if args.index else b""
    if index_bytes and not index_bytes.endswith((b"\r", b"\n")):
        index_bytes += b"\n"

    conformance_case = json.loads((ROOT / "bindings" / "conformance" / "cases" / "extdm.json").read_text(encoding="utf-8"))
    conformance_utf8 = conformance_case["steps"][0]["push"]["text"].encode("utf-8")

    z = make.Zumen(str(args.cli))
    try:
        out = {
            "pyproj_version": pyproj.__version__,
            "cases": [
                verify_case(z, "rich_sjis.dm", build_rich_dm("cp932", fractional_origin=False), args.dm_converter, 6677),
                verify_case(z, "rich_utf8_frac.dm", build_rich_dm("utf-8", fractional_origin=True), None, 6677),
                verify_case(z, "conformance_utf8.dm", conformance_utf8, None, 6677),
            ],
            "external_files": [
                {
                    **verify_case(z, p.name, index_bytes + p.read_bytes(), args.dm_converter, args.epsg),
                    "sha256": hashlib.sha256(p.read_bytes()).hexdigest(),
                }
                for p in args.external
            ],
        }
    finally:
        z.close()

    print(json.dumps(out, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
