"""Arrow（C Stream Interface・IPC）と TSV の出力を pyarrow・DuckDB と突き合わせて確かめる（#938）。

使い方:
  uv run --with pyarrow --with duckdb python bindings/python/tests/arrow_table.py target/debug/zumen_abi1.dll

対象 5 op（entities・tables・building_elements・pointcloud・deviation）について、
- format: "json"（基準）
- format: "arrow" を zm_take_arrow（Arrow C Stream Interface）経由で pyarrow と DuckDB が読んだ表
- format: "arrow" を zm_take（Arrow IPC Stream）経由で pyarrow.ipc.open_stream が読んだ表
- format: "tsv" を zm_take で読み、エスケープを戻した 2 次元配列
の列名・型・欠損可否・行数・行順・全セル値が一致することを確かめる。
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path
from typing import Any

import duckdb
import pyarrow as pa
import pyarrow.ipc as pa_ipc

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

from zumen import ZumenError, load

INVALID = "invalid"


DXF_SAMPLE = (
    "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n"
    "0\nENDSEC\n0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLTYPE\n70\n1\n"
    "0\nLTYPE\n2\nDASHED\n70\n0\n3\nDashed __ __\n72\n65\n73\n2\n40\n15.0\n49\n10.0\n49\n-5.0\n"
    "0\nENDTAB\n0\nTABLE\n2\nLAYER\n70\n2\n"
    "0\nLAYER\n2\n0\n70\n0\n62\n7\n6\nCONTINUOUS\n"
    "0\nLAYER\n2\nWALL\n70\n0\n62\n1\n6\nDASHED\n"
    "0\nENDTAB\n0\nTABLE\n2\nSTYLE\n70\n1\n"
    "0\nSTYLE\n2\nSTANDARD\n70\n0\n40\n2.5\n41\n1.0\n50\n0.0\n71\n0\n42\n2.5\n3\ntxt.shx\n4\n\n"
    "0\nENDTAB\n0\nTABLE\n2\nDIMSTYLE\n70\n1\n"
    "0\nDIMSTYLE\n2\nSTANDARD\n70\n0\n40\n1.0\n41\n2.5\n"
    "0\nENDTAB\n0\nENDSEC\n"
    "0\nSECTION\n2\nBLOCKS\n0\nBLOCK\n8\n0\n2\nSYM1\n70\n0\n10\n1.0\n20\n2.0\n"
    "0\nLINE\n8\n0\n10\n0.0\n20\n0.0\n11\n5.0\n21\n0.0\n"
    "0\nENDBLK\n8\n0\n0\nENDSEC\n"
    "0\nSECTION\n2\nENTITIES\n"
    "0\nLINE\n5\n10\n8\nWALL\n10\n1.5\n20\n2.0\n11\n100.0\n21\n50.0\n"
    "0\nTEXT\n5\n11\n8\n0\n10\n-3.0\n20\n4.0\n40\n2.5\n1\nA\\B\tC\n"
    "0\nLINE\n5\n12\n8\n0\n67\n1\n10\n10.0\n20\n10.0\n11\n410.0\n21\n287.0\n"
    "0\nENDSEC\n0\nEOF\n"
).encode("utf-8")

IFC_SAMPLE = (
    "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n"
    "FILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n"
    "#1=IFCPROJECT('0000000000000000000001',$,'Project',$,$,$,$,$,#10);\n"
    "#10=IFCUNITASSIGNMENT((#11));\n"
    "#11=IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.);\n"
    "#20=IFCLOCALPLACEMENT($,#21);\n"
    "#21=IFCAXIS2PLACEMENT3D(#22,$,$);\n"
    "#22=IFCCARTESIANPOINT((0.,0.,3000.));\n"
    "#34=IFCBUILDINGSTOREY('0000000000000000000034',$,'1F',$,$,#20,$,$,.ELEMENT.,3000.);\n"
    "#40=IFCRELAGGREGATES('0000000000000000000040',$,$,$,#1,(#34));\n"
    "#60=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000060',$,$,$,(#80),#34);\n"
    "#61=IFCRELDEFINESBYPROPERTIES('0000000000000000000061',$,$,$,(#80),#62);\n"
    "#62=IFCPROPERTYSET('0000000000000000000062',$,'Pset_DoorCommon',$,(#63));\n"
    "#63=IFCPROPERTYSINGLEVALUE('IsExternal',$,IFCBOOLEAN(.T.),$);\n"
    "#80=IFCDOOR('0000000000000000000080',$,'Door',$,$,$,$,'D-1',2100.,900.,.DOOR.,$,$);\n"
    "ENDSEC;\nEND-ISO-10303-21;\n"
).encode("utf-8")

LAS_HEX = (
    "4c415346000000000000000000000000000000000000000001020000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000e30031010000010000000014000300000000000000000000000000000000000000000000007b14ae47e17a843f7b14ae47e17a843f7b14ae47e17a843f0000000000408f400000000000409f4000000000000000000000000000508f400000000000408f400000000000509f400000000000409f40000000000000f03f000000000000000000004c4153465f50726f6a656374696f6e00af87180000000000000000000000000000000000000000000000000000000000000000000100010000000200000c00000100151a001000000100271a0000000000000000000000000a0009020000000064000000c8000000320000001400090200000000c800000090010000640000001e00090200000000"
)

PLY_SAMPLE = (
    "ply\nformat ascii 1.0\nelement vertex 3\n"
    "property float x\nproperty float y\nproperty float z\n"
    "property uchar red\nproperty uchar green\nproperty uchar blue\n"
    "end_header\n1000 2000 1.25 255 0 128\n1001 2002 2.5 0 255 0\n1002 2004 -0.5 10 20 30\n"
).encode("utf-8")

LANDXML_SURFACE = (
    '<?xml version="1.0" encoding="UTF-8"?>\n'
    '<LandXML xmlns="http://www.landxml.org/schema/LandXML-1.2" version="1.2">\n'
    '<CoordinateSystem horizontalDatum="JGD2011" verticalDatum="T.P" horizontalCoordinateSystemName="9(X,Y)"/>\n'
    '<Surfaces><Surface name="Plan" desc="FinishedGrade"><Definition surfType="TIN">'
    '<Pnts><P id="1">0 0 0</P><P id="2">0 20 0</P><P id="3">20 20 0</P><P id="4">20 0 0</P></Pnts>'
    "<Faces><F>1 2 3</F><F>1 3 4</F></Faces></Definition></Surface></Surfaces>\n</LandXML>\n"
).encode("utf-8")

XYZ_DEVIATION = b"1 1 0\n2 2 0.075\n3 3 -0.15\n30 30 0\n"

EARTHWORK_PROFILE = json.dumps(
    {
        "edition": "2026-03",
        "format": "0.1",
        "id": "mlit-earthwork",
        "license": "CC-BY-4.0",
        "revision": 1,
        "rules": [
            {
                "check": "surface-elevation",
                "density": 1,
                "each": {"max": 150, "min": -150},
                "exclude": 0.05,
                "id": "road-excavation-flat",
                "level": "error",
                "mean": {"max": 50, "min": -50},
                "part": "flat",
                "slope": {"min": 20},
                "source": {"basis": "chosen", "document": "main", "item": "I-6", "section": "1-2-4-2"},
                "work": "road-excavation",
            }
        ],
        "sources": {
            "main": {
                "checked": "2026-11-01",
                "publisher": "MLIT",
                "title": "Earthwork",
                "url": "https://example.invalid/earthwork",
                "version": "2026-03",
            }
        },
        "title": "Earthwork",
    }
).encode("utf-8")


def parse_tsv(raw: bytes) -> list[list[str]]:
    text = raw.decode("utf-8")
    assert text.endswith("\n"), "TSV must end with LF"
    rows: list[list[str]] = []
    for line in text[:-1].split("\n"):
        row: list[str] = []
        for cell in line.split("\t"):
            out: list[str] = []
            i = 0
            while i < len(cell):
                ch = cell[i]
                if ch == "\\":
                    i += 1
                    assert i < len(cell), f"trailing backslash in TSV cell: {cell!r}"
                    esc = cell[i]
                    if esc == "\\":
                        out.append("\\")
                    elif esc == "t":
                        out.append("\t")
                    elif esc == "n":
                        out.append("\n")
                    elif esc == "r":
                        out.append("\r")
                    else:
                        raise AssertionError(f"unexpected TSV escape \\{esc}")
                else:
                    out.append(ch)
                i += 1
            row.append("".join(out))
        rows.append(row)
    return rows


def format_tsv_val(val: Any) -> str:
    if val is None:
        return ""
    if isinstance(val, bool):
        return "true" if val else "false"
    if isinstance(val, float):
        if val == 0.0:
            return "0"
        if math.isfinite(val) and val.is_integer() and abs(val) < 1e16:
            return str(int(val))
        return repr(val)
    return str(val)


def assert_arrow_and_tsv_agree(
    session: Any,
    request_base: dict[str, Any],
    blob_id_fn: Any,
    label: str,
) -> tuple[pa.Table, list[list[str]]]:
    # 1. Arrow IPC via zm_take
    req_arrow = {**request_base, "format": "arrow"}
    res_ipc = session.call(req_arrow)
    blob_id = blob_id_fn(res_ipc)
    ipc_bytes = session.take(blob_id)
    with pa_ipc.open_stream(pa.py_buffer(ipc_bytes)) as reader:
        ipc_table = reader.read_all()

    # 2. Arrow C Stream via zm_take_arrow -> pyarrow
    res_c = session.call(req_arrow)
    blob_id_c = blob_id_fn(res_c)
    with session.take_arrow(blob_id_c) as stream:
        c_table = pa.RecordBatchReader.from_stream(stream).read_all()

    assert c_table.schema.equals(ipc_table.schema, check_metadata=False), (
        f"{label}: schema mismatch\nC Stream: {c_table.schema}\nIPC: {ipc_table.schema}"
    )
    assert c_table.equals(ipc_table, check_metadata=False), (
        f"{label}: data mismatch between C Stream and IPC"
    )

    # 3. Arrow C Stream via zm_take_arrow -> DuckDB
    res_duck = session.call(req_arrow)
    blob_id_duck = blob_id_fn(res_duck)
    with session.take_arrow(blob_id_duck) as stream_duck:
        rel = duckdb.from_arrow(stream_duck)
        assert list(rel.columns) == c_table.column_names, f"{label}: DuckDB columns mismatch"
        duck_rows = rel.fetchall()
        assert len(duck_rows) == c_table.num_rows, f"{label}: DuckDB row count mismatch"
        py_rows = list(zip(*(c_table.column(i).to_pylist() for i in range(c_table.num_columns))))
        assert duck_rows == py_rows, f"{label}: DuckDB rows mismatch\n{duck_rows}\nvs\n{py_rows}"

    # 4. TSV via zm_take
    req_tsv = {**request_base, "format": "tsv"}
    res_tsv = session.call(req_tsv)
    blob_id_tsv = blob_id_fn(res_tsv)
    tsv_rows = parse_tsv(session.take(blob_id_tsv))
    assert tsv_rows[0] == c_table.column_names, f"{label}: TSV header mismatch"
    assert len(tsv_rows) == c_table.num_rows + 1, f"{label}: TSV row count mismatch"
    for r in range(c_table.num_rows):
        for c in range(c_table.num_columns):
            val = c_table.column(c)[r].as_py()
            cell = tsv_rows[r + 1][c]
            if isinstance(val, float):
                assert cell != "" and math.isclose(float(cell), val, rel_tol=0.0, abs_tol=0.0), (
                    f"{label}[{r},{c}]: float {cell!r} != {val!r}"
                )
            else:
                assert cell == format_tsv_val(val), f"{label}[{r},{c}]: {cell!r} != {val!r}"

    return c_table, tsv_rows


def main() -> int:
    if len(sys.argv) != 2:
        print(f"usage: {sys.argv[0]} <path-to-zumen-abi-lib>", file=sys.stderr)
        return 2
    lib = load(sys.argv[1])

    with lib.open() as session:
        session.push("a.dxf", DXF_SAMPLE)
        session.call({"v": 1, "op": "open", "input": "a.dxf"})

        # 1. entities (all fields + pagination + empty page)
        fields = ["kind", "layer", "source", "bbox", "hash", "geometry", "style", "extensions"]
        j_ent = session.call({"v": 1, "op": "entities", "doc": "a.dxf", "fields": fields})["result"]
        t_ent, _ = assert_arrow_and_tsv_agree(
            session,
            {"v": 1, "op": "entities", "doc": "a.dxf", "fields": fields},
            lambda r: r["result"]["blob"],
            "entities",
        )
        assert t_ent.num_rows == len(j_ent["items"]) == 3
        assert t_ent.schema.field("id").type == pa.string()
        assert t_ent.schema.field("id").nullable is False
        assert t_ent.schema.field("source_record").type == pa.uint64()
        assert t_ent.schema.field("bbox_min_x").type == pa.float64()
        rows_ent = t_ent.to_pylist()
        for row, item in zip(rows_ent, j_ent["items"]):
            assert row["id"] == item["id"]
            assert row["kind"] == item["kind"]
            assert row["layer"] == item.get("layer")
            assert row["source_handle"] == item.get("source", {}).get("handle")
            assert row["hash"] == item.get("hash")
            assert json.loads(row["geometry"]) == item["geometry"]

        # 0-row entities
        t_empty, _ = assert_arrow_and_tsv_agree(
            session,
            {"v": 1, "op": "entities", "doc": "a.dxf", "offset": 99},
            lambda r: r["result"]["blob"],
            "entities_empty",
        )
        assert t_empty.num_rows == 0
        assert t_empty.column_names[0] == "id"

        # 2. tables (all 5 tables)
        j_tbl = session.call({"v": 1, "op": "tables", "doc": "a.dxf"})["result"]
        for key in ["layers", "line_types", "dimension_styles", "text_styles", "symbols"]:
            t_sub, _ = assert_arrow_and_tsv_agree(
                session,
                {"v": 1, "op": "tables", "doc": "a.dxf"},
                lambda r, k=key: r["result"]["table_blobs"][k],
                f"tables.{key}",
            )
            assert t_sub.num_rows == len(j_tbl[key]), f"tables.{key} row count"
            for row, item in zip(t_sub.to_pylist(), j_tbl[key]):
                assert row["id"] == item["id"]
                assert row["name"] == item["name"]

        # 3. building_elements
        session.push("a.ifc", IFC_SAMPLE)
        session.call({"v": 1, "op": "open", "input": "a.ifc"})
        comps = ["identity", "class", "spatial", "parent", "placement", "properties", "joinery"]
        j_bim = session.call(
            {"v": 1, "op": "building_elements", "doc": "a.ifc", "components": comps}
        )["result"]
        t_bim, _ = assert_arrow_and_tsv_agree(
            session,
            {"v": 1, "op": "building_elements", "doc": "a.ifc", "components": comps},
            lambda r: r["result"]["blob"],
            "building_elements",
        )
        assert t_bim.num_rows == len(j_bim["elements"]) == 3
        for row, el in zip(t_bim.to_pylist(), j_bim["elements"]):
            assert row["id"] == el["id"]
            assert row["hash"] == el["hash"]
            assert row["identity_name"] == el.get("identity", {}).get("name")
            assert row["class_name"] == el.get("class", {}).get("name")
            assert row["parent_target"] == el.get("parent", {}).get("of", {}).get("target")
            if el.get("properties") is not None:
                assert json.loads(row["properties"]) == el["properties"]
            else:
                assert row["properties"] is None

        # 4. pointcloud (LAS + PLY + 0-row without limit)
        session.push("a.las", bytes.fromhex(LAS_HEX))
        session.call({"v": 1, "op": "open", "input": "a.las"})
        j_las = session.call({"v": 1, "op": "pointcloud", "doc": "a.las", "limit": 3})["result"]
        t_las, _ = assert_arrow_and_tsv_agree(
            session,
            {"v": 1, "op": "pointcloud", "doc": "a.las", "limit": 3},
            lambda r: r["result"]["blob"],
            "pointcloud.las",
        )
        assert t_las.schema.field("northing").type == pa.float64()
        assert t_las.schema.field("intensity").type == pa.uint16()
        assert t_las.schema.field("classification").type == pa.uint8()
        assert t_las.num_rows == len(j_las["selected"]["positions"]) == 3
        for idx, row in enumerate(t_las.to_pylist()):
            pos = j_las["selected"]["positions"][idx]
            assert [row["northing"], row["easting"], row["height"]] == pos
            assert row["intensity"] == j_las["selected"]["intensity"][idx]
            assert row["classification"] == j_las["selected"]["classification"][idx]

        session.push("a.ply", PLY_SAMPLE)
        session.call({"v": 1, "op": "open", "input": "a.ply"})
        j_ply = session.call({"v": 1, "op": "pointcloud", "doc": "a.ply", "limit": 3})["result"]
        t_ply, _ = assert_arrow_and_tsv_agree(
            session,
            {"v": 1, "op": "pointcloud", "doc": "a.ply", "limit": 3},
            lambda r: r["result"]["blob"],
            "pointcloud.ply",
        )
        assert t_ply.schema.field("color_r").type == pa.uint16()
        for idx, row in enumerate(t_ply.to_pylist()):
            assert [row["color_r"], row["color_g"], row["color_b"]] == j_ply["selected"]["color"][idx]

        t_ply_empty, _ = assert_arrow_and_tsv_agree(
            session,
            {"v": 1, "op": "pointcloud", "doc": "a.ply"},
            lambda r: r["result"]["blob"],
            "pointcloud.ply.empty",
        )
        assert t_ply_empty.num_rows == 0
        assert t_ply_empty.column_names == ["northing", "easting", "height", "color_r", "color_g", "color_b"]

        # 5. deviation (with scene3d combo)
        session.push("plan.xml", LANDXML_SURFACE)
        session.push("d.xyz", XYZ_DEVIATION)
        session.push("profile.json", EARTHWORK_PROFILE)
        session.call({"v": 1, "op": "open", "input": "plan.xml"})
        session.call({"v": 1, "op": "open", "input": "d.xyz", "format": "xyz"})
        dev_base = {
            "v": 1,
            "op": "deviation",
            "doc": "d.xyz",
            "surface": {"doc": "plan.xml", "id": "Plan"},
            "profiles": ["profile.json"],
            "profile": {"id": "mlit-earthwork", "edition": "2026-03"},
            "work": "road-excavation",
            "limit": 10,
            "scene3d": {},
        }
        j_dev = session.call(dev_base)["result"]
        t_dev, _ = assert_arrow_and_tsv_agree(
            session,
            dev_base,
            lambda r: r["result"]["blob"],
            "deviation",
        )
        assert t_dev.schema.field("index").type == pa.uint64()
        assert t_dev.schema.field("difference").type == pa.float64()
        assert t_dev.schema.field("rule").type == pa.string()
        assert t_dev.num_rows == len(j_dev["differences"]) == 3
        for row, diff in zip(t_dev.to_pylist(), j_dev["differences"]):
            assert row["index"] == diff["index"]
            assert [row["northing"], row["easting"], row["height"]] == diff["position"]
            assert row["difference"] == diff["difference"]
            assert row["rule"] == diff["rule"]

        # 6. Error handling: take_arrow on TSV does NOT consume blob
        session.call({"v": 1, "op": "entities", "doc": "a.dxf", "format": "tsv"})
        try:
            session.take_arrow(0)
            raise AssertionError("take_arrow must fail on TSV blob")
        except ZumenError as err:
            assert err.status == INVALID
        assert len(session.take(0)) > 0

        # 7. Error handling: double take_arrow / take
        session.call({"v": 1, "op": "entities", "doc": "a.dxf", "format": "arrow"})
        with session.take_arrow(0) as s1:
            try:
                session.take_arrow(0)
                raise AssertionError("second take_arrow must fail")
            except ZumenError as err:
                assert err.status == INVALID
            try:
                session.take(0)
                raise AssertionError("take after take_arrow must fail")
            except ZumenError as err:
                assert err.status == INVALID
            tbl = pa.RecordBatchReader.from_stream(s1).read_all()
            assert tbl.num_rows == 3

    # 8. Stream outlives session close
    s_detached = None
    with lib.open() as session:
        session.push("a.dxf", DXF_SAMPLE)
        session.call({"v": 1, "op": "open", "input": "a.dxf"})
        session.call({"v": 1, "op": "entities", "doc": "a.dxf", "format": "arrow"})
        s_detached = session.take_arrow(0)
    with s_detached:
        detached_tbl = pa.RecordBatchReader.from_stream(s_detached).read_all()
        assert detached_tbl.num_rows == 3

    # 9. Child process engine (`engine: "process"`) also serves zm_take_arrow via Arrow IPC decode
    cli_name = "zumen.exe" if sys.platform == "win32" else "zumen"
    cli_path = Path(sys.argv[1]).resolve().parent / cli_name
    if cli_path.is_file():
        with lib.open({"v": 1, "engine": "process", "process_path": str(cli_path)}) as ps:
            ps.push("a.dxf", DXF_SAMPLE)
            ps.call({"v": 1, "op": "open", "input": "a.dxf"})
            ps.call({"v": 1, "op": "entities", "doc": "a.dxf", "format": "arrow"})
            with ps.take_arrow(0) as pstream:
                ptbl = pa.RecordBatchReader.from_stream(pstream).read_all()
                assert ptbl.equals(detached_tbl, check_metadata=False)
            # Non-arrow blob on process engine still rejected without consuming
            ps.call({"v": 1, "op": "entities", "doc": "a.dxf", "format": "tsv"})
            try:
                ps.take_arrow(0)
                raise AssertionError("process engine take_arrow must fail on TSV")
            except ZumenError as err:
                assert err.status == INVALID
            assert len(ps.take(0)) > 0

    print("pyarrow + DuckDB 検証成功（全 5 op・C Stream・IPC・TSV・空表・寿命・エラー・process）")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
