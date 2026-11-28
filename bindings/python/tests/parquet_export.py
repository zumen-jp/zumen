"""Arrow（C Stream Interface・IPC）から pyarrow・DuckDB 経由で Parquet へ書き出し、再読照合する（#939）。

使い方:
  uv run --with pyarrow --with duckdb python bindings/python/tests/parquet_export.py target/debug/zumen_abi1.dll

対象 5 op（entities・tables・building_elements・pointcloud・deviation）および 0 行表について、
- zm_take_arrow（Arrow C Stream Interface）→ pyarrow.parquet / DuckDB で Parquet 書き出し
- zm_take（Arrow IPC Stream）→ pyarrow.parquet / DuckDB で Parquet 書き出し
の 4 経路と、ページ送り結果の逐次書き出し（ParquetWriter）・DuckDB の COPY 文で書き出した
Parquet ファイルを pyarrow と DuckDB の双方で再読し、format: "json" の基準結果と全列・列名・
型・欠損（NULL）・全行・行順・0 行表が一致することを確かめる。ネイティブと engine: "process" の
両方で確認する。
"""

from __future__ import annotations

import json
import math
import sys
import tempfile
from pathlib import Path
from typing import Any

import duckdb
import pyarrow as pa
import pyarrow.ipc as pa_ipc
import pyarrow.parquet as pq

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

from zumen import load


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

# symbols が 0 行になる最小の DXF（tables の 0 行表検証用）
DXF_EMPTY_SYMBOLS = (
    "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n"
    "0\nENDSEC\n0\nSECTION\n2\nENTITIES\n0\nENDSEC\n0\nEOF\n"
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


def table_rows_tuples(table: pa.Table) -> list[tuple[Any, ...]]:
    if table.num_rows == 0:
        return []
    return list(zip(*(table.column(i).to_pylist() for i in range(table.num_columns))))


def assert_values_equal(actual: Any, expected: Any, label: str) -> None:
    if expected is None:
        assert actual is None, f"{label}: expected None, got {actual!r}"
        return
    if isinstance(expected, bool):
        assert type(actual) is bool and actual is expected, f"{label}: expected {expected!r}, got {actual!r}"
        return
    if isinstance(expected, float):
        assert isinstance(actual, float), f"{label}: expected float, got {type(actual)}"
        if math.isnan(expected):
            assert math.isnan(actual), f"{label}: expected NaN, got {actual!r}"
        else:
            assert actual == expected, f"{label}: float {actual!r} != {expected!r}"
        return
    assert actual == expected, f"{label}: {actual!r} != {expected!r}"


def assert_schema_types_match(
    actual: pa.Schema,
    expected: pa.Schema,
    label: str,
    check_nullable: bool,
) -> None:
    assert actual.names == expected.names, f"{label}: column names {actual.names} != {expected.names}"
    for a_field, e_field in zip(actual, expected):
        assert a_field.type == e_field.type, (
            f"{label}.{e_field.name}: type {a_field.type} != {e_field.type}"
        )
        if check_nullable:
            assert a_field.nullable == e_field.nullable, (
                f"{label}.{e_field.name}: nullable {a_field.nullable} != {e_field.nullable}"
            )


def assert_parquet_roundtrip(
    parquet_path: Path,
    expected_table: pa.Table,
    label: str,
    check_nullable: bool,
) -> None:
    assert parquet_path.is_file() and parquet_path.stat().st_size >= 12, f"{label}: missing parquet"
    raw = parquet_path.read_bytes()
    assert raw[:4] == b"PAR1" and raw[-4:] == b"PAR1", f"{label}: invalid PAR1 magic"

    # 1. pyarrow で再読してスキーマ・型・NULL・全行・行順を照合
    read_pa = pq.read_table(parquet_path)
    assert_schema_types_match(read_pa.schema, expected_table.schema, f"{label}/read_pa", check_nullable)
    assert read_pa.num_rows == expected_table.num_rows, (
        f"{label}/read_pa: rows {read_pa.num_rows} != {expected_table.num_rows}"
    )
    for col_idx, name in enumerate(expected_table.column_names):
        a_col = read_pa.column(col_idx)
        e_col = expected_table.column(col_idx)
        assert a_col.null_count == e_col.null_count, (
            f"{label}/read_pa.{name}: null_count {a_col.null_count} != {e_col.null_count}"
        )
        for row_idx, (av, ev) in enumerate(zip(a_col.to_pylist(), e_col.to_pylist())):
            assert_values_equal(av, ev, f"{label}/read_pa.{name}[{row_idx}]")

    # 2. DuckDB で再読して列名・行数・全行・NULL を照合
    rel = duckdb.read_parquet(str(parquet_path))
    assert list(rel.columns) == expected_table.column_names, (
        f"{label}/read_duckdb: columns {list(rel.columns)} != {expected_table.column_names}"
    )
    duck_rows = rel.fetchall()
    expected_rows = table_rows_tuples(expected_table)
    assert len(duck_rows) == len(expected_rows), (
        f"{label}/read_duckdb: rows {len(duck_rows)} != {len(expected_rows)}"
    )
    for row_idx, (d_row, e_row) in enumerate(zip(duck_rows, expected_rows)):
        for col_idx, (dv, ev) in enumerate(zip(d_row, e_row)):
            assert_values_equal(dv, ev, f"{label}/read_duckdb[{row_idx},{col_idx}]")


def verify_parquet_paths(
    session: Any,
    request_base: dict[str, Any],
    blob_id_fn: Any,
    tmp_dir: Path,
    label: str,
) -> tuple[pa.Table, bytes]:
    req_arrow = {**request_base, "format": "arrow"}
    safe = label.replace(".", "_")

    # 経路 1: zm_take_arrow（Arrow C Stream）→ pyarrow.parquet (ZSTD)
    res_c = session.call(req_arrow)
    with session.take_arrow(blob_id_fn(res_c)) as stream:
        c_table = pa.RecordBatchReader.from_stream(stream).read_all()
    p_c_pa = tmp_dir / f"{safe}_c_pyarrow.parquet"
    pq.write_table(c_table, p_c_pa, compression="zstd")
    assert_parquet_roundtrip(p_c_pa, c_table, f"{label}/c_stream->pyarrow", check_nullable=True)

    # 経路 2: zm_take（Arrow IPC Stream）→ pyarrow.parquet (Snappy)
    res_ipc = session.call(req_arrow)
    ipc_bytes = session.take(blob_id_fn(res_ipc))
    with pa_ipc.open_stream(pa.py_buffer(ipc_bytes)) as reader:
        ipc_table = reader.read_all()
    assert ipc_table.schema.equals(c_table.schema, check_metadata=False)
    assert ipc_table.equals(c_table, check_metadata=False)
    p_ipc_pa = tmp_dir / f"{safe}_ipc_pyarrow.parquet"
    pq.write_table(ipc_table, p_ipc_pa, compression="snappy")
    assert_parquet_roundtrip(p_ipc_pa, c_table, f"{label}/ipc->pyarrow", check_nullable=True)

    # 経路 3: zm_take_arrow（Arrow C Stream）→ DuckDB (ZSTD)
    res_d1 = session.call(req_arrow)
    p_c_duck = tmp_dir / f"{safe}_c_duckdb.parquet"
    with session.take_arrow(blob_id_fn(res_d1)) as stream_duck:
        rel = duckdb.from_arrow(stream_duck)
        rel.write_parquet(str(p_c_duck), compression="zstd")
    # DuckDB 書き出しは Parquet 標準スキーマ（ARROW:schema なし）のため nullable は OPTIONAL 扱い
    assert_parquet_roundtrip(p_c_duck, c_table, f"{label}/c_stream->duckdb", check_nullable=False)

    # 経路 4: zm_take（Arrow IPC Stream）→ pyarrow → DuckDB (Snappy)
    res_d2 = session.call(req_arrow)
    ipc_bytes_2 = session.take(blob_id_fn(res_d2))
    assert ipc_bytes_2 == ipc_bytes, f"{label}: Arrow IPC must be deterministic"
    with pa_ipc.open_stream(pa.py_buffer(ipc_bytes_2)) as reader_2:
        ipc_table_2 = reader_2.read_all()
    p_ipc_duck = tmp_dir / f"{safe}_ipc_duckdb.parquet"
    duckdb.from_arrow(ipc_table_2).write_parquet(str(p_ipc_duck), compression="snappy")
    assert_parquet_roundtrip(p_ipc_duck, c_table, f"{label}/ipc->duckdb", check_nullable=False)

    return c_table, ipc_bytes


def assert_entities_matches_json(table: pa.Table, j_ent: dict[str, Any], label: str) -> None:
    items = j_ent["items"]
    assert table.num_rows == len(items), f"{label}: row count {table.num_rows} != {len(items)}"
    for idx, (row, item) in enumerate(zip(table.to_pylist(), items)):
        src = item.get("source") or {}
        src_bytes = src.get("bytes") or {}
        bbox = item.get("bbox") or {}
        assert_values_equal(row["id"], item["id"], f"{label}[{idx}].id")
        assert_values_equal(row["kind"], item["kind"], f"{label}[{idx}].kind")
        assert_values_equal(row["layer"], item.get("layer"), f"{label}[{idx}].layer")
        assert_values_equal(row["source_record"], src.get("record"), f"{label}[{idx}].source_record")
        assert_values_equal(row["source_bytes_start"], src_bytes.get("start"), f"{label}[{idx}].source_bytes_start")
        assert_values_equal(row["source_bytes_end"], src_bytes.get("end"), f"{label}[{idx}].source_bytes_end")
        assert_values_equal(row["source_handle"], src.get("handle"), f"{label}[{idx}].source_handle")
        assert_values_equal(row["source_instance"], src.get("instance"), f"{label}[{idx}].source_instance")
        assert_values_equal(row["bbox_min_x"], bbox.get("min_x"), f"{label}[{idx}].bbox_min_x")
        assert_values_equal(row["bbox_min_y"], bbox.get("min_y"), f"{label}[{idx}].bbox_min_y")
        assert_values_equal(row["bbox_max_x"], bbox.get("max_x"), f"{label}[{idx}].bbox_max_x")
        assert_values_equal(row["bbox_max_y"], bbox.get("max_y"), f"{label}[{idx}].bbox_max_y")
        assert_values_equal(row["hash"], item.get("hash"), f"{label}[{idx}].hash")
        for json_col in ("geometry", "style", "extensions"):
            if item.get(json_col) is None:
                assert row[json_col] is None, f"{label}[{idx}].{json_col}"
            else:
                assert json.loads(row[json_col]) == item[json_col], f"{label}[{idx}].{json_col}"


def assert_tables_sub_matches_json(key: str, table: pa.Table, items: list[dict[str, Any]], label: str) -> None:
    assert table.num_rows == len(items), f"{label}: row count {table.num_rows} != {len(items)}"
    for idx, (row, item) in enumerate(zip(table.to_pylist(), items)):
        assert_values_equal(row["id"], item["id"], f"{label}[{idx}].id")
        assert_values_equal(row["name"], item["name"], f"{label}[{idx}].name")
        if key == "layers":
            assert_values_equal(row["hash"], item["hash"], f"{label}[{idx}].hash")
            assert_values_equal(row["defined"], item["defined"], f"{label}[{idx}].defined")
            for opt in ("visible", "printable", "editable", "frozen", "line_type_id"):
                assert_values_equal(row[opt], item.get(opt), f"{label}[{idx}].{opt}")
            for jcol in ("color", "line_weight"):
                if item.get(jcol) is None:
                    assert row[jcol] is None
                else:
                    assert json.loads(row[jcol]) == item[jcol]
        elif key == "line_types":
            assert_values_equal(row["hash"], item["hash"], f"{label}[{idx}].hash")
            assert_values_equal(row["defined"], item["defined"], f"{label}[{idx}].defined")
            for opt in ("description", "paper", "marked"):
                assert_values_equal(row[opt], item.get(opt), f"{label}[{idx}].{opt}")
            for jcol in ("pattern", "marks"):
                if item.get(jcol) is None:
                    assert row[jcol] is None
                else:
                    assert json.loads(row[jcol]) == item[jcol]
        elif key == "dimension_styles":
            assert_values_equal(row["hash"], item["hash"], f"{label}[{idx}].hash")
            for opt in ("leader", "size", "tick", "scale"):
                assert_values_equal(row[opt], item.get(opt), f"{label}[{idx}].{opt}")
            if item.get("ends") is None:
                assert row["ends"] is None
            else:
                assert json.loads(row["ends"]) == item["ends"]
        elif key == "text_styles":
            assert_values_equal(row["hash"], item["hash"], f"{label}[{idx}].hash")
            assert_values_equal(row["defined"], item["defined"], f"{label}[{idx}].defined")
            for opt in ("height", "width", "oblique", "backward", "upside_down", "vertical"):
                assert_values_equal(row[opt], item.get(opt), f"{label}[{idx}].{opt}")
            for jcol in ("font", "big_font"):
                if item.get(jcol) is None:
                    assert row[jcol] is None
                else:
                    assert json.loads(row[jcol]) == item[jcol]
        elif key == "symbols":
            assert_values_equal(row["namespace"], item["namespace"], f"{label}[{idx}].namespace")
            base = item.get("base") or {}
            assert_values_equal(row["base_x"], base.get("x"), f"{label}[{idx}].base_x")
            assert_values_equal(row["base_y"], base.get("y"), f"{label}[{idx}].base_y")
            assert json.loads(row["attributes"]) == item["attributes"]
            assert_values_equal(row["anonymous"], item["anonymous"], f"{label}[{idx}].anonymous")
            assert_values_equal(row["external"], item.get("external"), f"{label}[{idx}].external")
            src = item.get("source") or {}
            src_bytes = src.get("bytes") or {}
            assert_values_equal(row["source_record"], src.get("record"), f"{label}[{idx}].source_record")
            assert_values_equal(row["source_bytes_start"], src_bytes.get("start"), f"{label}[{idx}].source_bytes_start")
            assert_values_equal(row["source_bytes_end"], src_bytes.get("end"), f"{label}[{idx}].source_bytes_end")
            assert_values_equal(row["source_handle"], src.get("handle"), f"{label}[{idx}].source_handle")
            assert_values_equal(row["source_instance"], src.get("instance"), f"{label}[{idx}].source_instance")


def assert_building_matches_json(table: pa.Table, j_bim: dict[str, Any], label: str) -> None:
    elements = j_bim["elements"]
    assert table.num_rows == len(elements), f"{label}: row count {table.num_rows} != {len(elements)}"
    for idx, (row, el) in enumerate(zip(table.to_pylist(), elements)):
        ident = el.get("identity") or {}
        cls = el.get("class") or {}
        spatial = el.get("spatial") or {}
        parent = el.get("parent") or {}
        parent_of = parent.get("of") or {}
        joinery = el.get("joinery") or {}
        ow = joinery.get("overall_width") or {}
        oh = joinery.get("overall_height") or {}

        assert_values_equal(row["id"], el["id"], f"{label}[{idx}].id")
        assert_values_equal(row["hash"], el["hash"], f"{label}[{idx}].hash")
        assert_values_equal(row["identity_name"], ident.get("name"), f"{label}[{idx}].identity_name")
        assert_values_equal(row["identity_description"], ident.get("description"), f"{label}[{idx}].identity_description")
        assert_values_equal(row["identity_tag"], ident.get("tag"), f"{label}[{idx}].identity_tag")
        assert_values_equal(row["identity_long_name"], ident.get("long_name"), f"{label}[{idx}].identity_long_name")
        assert_values_equal(row["class_name"], cls.get("name"), f"{label}[{idx}].class_name")
        assert_values_equal(row["class_predefined"], cls.get("predefined"), f"{label}[{idx}].class_predefined")
        assert_values_equal(row["class_user_defined"], cls.get("user_defined"), f"{label}[{idx}].class_user_defined")
        assert_values_equal(row["class_original"], cls.get("original"), f"{label}[{idx}].class_original")
        assert_values_equal(row["spatial_kind"], spatial.get("kind"), f"{label}[{idx}].spatial_kind")
        assert_values_equal(row["parent_target"], parent_of.get("target"), f"{label}[{idx}].parent_target")
        assert_values_equal(row["parent_kind"], parent_of.get("kind"), f"{label}[{idx}].parent_kind")
        assert_values_equal(row["parent_order"], parent_of.get("order"), f"{label}[{idx}].parent_order")
        assert_values_equal(row["joinery_overall_width"], ow.get("value"), f"{label}[{idx}].joinery_overall_width")
        assert_values_equal(row["joinery_overall_height"], oh.get("value"), f"{label}[{idx}].joinery_overall_height")
        for jcol in ("placement", "properties"):
            if el.get(jcol) is None:
                assert row[jcol] is None, f"{label}[{idx}].{jcol}"
            else:
                assert json.loads(row[jcol]) == el[jcol], f"{label}[{idx}].{jcol}"


def run_all_five_ops(session: Any, tmp_dir: Path, prefix: str) -> dict[str, bytes]:
    ipc_snapshots: dict[str, bytes] = {}
    session.push("a.dxf", DXF_SAMPLE)
    session.call({"v": 1, "op": "open", "input": "a.dxf"})

    # 1. entities（全フィールド + 0 行表 + ページ送り逐次 ParquetWriter + DuckDB COPY 文）
    fields = ["kind", "layer", "source", "bbox", "hash", "geometry", "style", "extensions"]
    j_ent = session.call({"v": 1, "op": "entities", "doc": "a.dxf", "fields": fields})["result"]
    t_ent, ipc_snapshots["entities"] = verify_parquet_paths(
        session,
        {"v": 1, "op": "entities", "doc": "a.dxf", "fields": fields},
        lambda r: r["result"]["blob"],
        tmp_dir,
        f"{prefix}_entities",
    )
    assert t_ent.schema.field("id").type == pa.string()
    assert t_ent.schema.field("id").nullable is False
    assert t_ent.schema.field("source_record").type == pa.uint64()
    assert t_ent.schema.field("bbox_min_x").type == pa.float64()
    # 全 NULL 列（source_instance）・非 NULL 必須列（id）を実際に含むことを確かめる
    assert t_ent.column("id").null_count == 0
    assert t_ent.column("source_instance").null_count == 3
    assert_entities_matches_json(t_ent, j_ent, f"{prefix}.entities")

    # ページ送り（limit=2）を ParquetWriter で 1 つの Parquet ファイルへ逐次書き出し
    p_paged = tmp_dir / f"{prefix}_entities_paged.parquet"
    writer: pq.ParquetWriter | None = None
    offset = 0
    try:
        while True:
            res_page = session.call(
                {
                    "v": 1,
                    "op": "entities",
                    "doc": "a.dxf",
                    "fields": fields,
                    "offset": offset,
                    "limit": 2,
                    "format": "arrow",
                }
            )["result"]
            with session.take_arrow(res_page["blob"]) as page_stream:
                reader = pa.RecordBatchReader.from_stream(page_stream)
                if writer is None:
                    writer = pq.ParquetWriter(p_paged, reader.schema, compression="zstd")
                for batch in reader:
                    writer.write_batch(batch)
            if "next_offset" not in res_page:
                break
            offset = res_page["next_offset"]
    finally:
        if writer is not None:
            writer.close()
    assert_parquet_roundtrip(p_paged, t_ent, f"{prefix}_entities_paged", check_nullable=True)

    # DuckDB SQL COPY ... TO ... (FORMAT PARQUET, COMPRESSION ZSTD)
    p_sql_copy = tmp_dir / f"{prefix}_entities_copy.parquet"
    res_copy = session.call(
        {"v": 1, "op": "entities", "doc": "a.dxf", "fields": fields, "format": "arrow"}
    )["result"]
    with session.take_arrow(res_copy["blob"]) as copy_stream:
        con = duckdb.connect()
        try:
            con.register("zumen_entities", copy_stream)
            out_sql = p_sql_copy.as_posix().replace("'", "''")
            con.execute(f"COPY zumen_entities TO '{out_sql}' (FORMAT PARQUET, COMPRESSION ZSTD)")
        finally:
            con.close()
    assert_parquet_roundtrip(p_sql_copy, t_ent, f"{prefix}_entities_copy", check_nullable=False)

    t_ent_empty, ipc_snapshots["entities_empty"] = verify_parquet_paths(
        session,
        {"v": 1, "op": "entities", "doc": "a.dxf", "fields": fields, "offset": 99},
        lambda r: r["result"]["blob"],
        tmp_dir,
        f"{prefix}_entities_empty",
    )
    assert t_ent_empty.num_rows == 0
    assert t_ent_empty.schema.equals(t_ent.schema, check_metadata=False)

    # 2. tables（全 5 表 + 0 行の記号表）
    j_tbl = session.call({"v": 1, "op": "tables", "doc": "a.dxf"})["result"]
    for key in ["layers", "line_types", "dimension_styles", "text_styles", "symbols"]:
        t_sub, ipc_snapshots[f"tables.{key}"] = verify_parquet_paths(
            session,
            {"v": 1, "op": "tables", "doc": "a.dxf"},
            lambda r, k=key: r["result"]["table_blobs"][k],
            tmp_dir,
            f"{prefix}_tables_{key}",
        )
        assert_tables_sub_matches_json(key, t_sub, j_tbl[key], f"{prefix}.tables.{key}")

    session.push("empty.dxf", DXF_EMPTY_SYMBOLS)
    session.call({"v": 1, "op": "open", "input": "empty.dxf"})
    t_sym_empty, ipc_snapshots["tables.symbols_empty"] = verify_parquet_paths(
        session,
        {"v": 1, "op": "tables", "doc": "empty.dxf"},
        lambda r: r["result"]["table_blobs"]["symbols"],
        tmp_dir,
        f"{prefix}_tables_symbols_empty",
    )
    assert t_sym_empty.num_rows == 0
    assert t_sym_empty.column_names[0] == "id"

    # 3. building_elements（NULL 混在列 + 0 行表）
    session.push("a.ifc", IFC_SAMPLE)
    session.call({"v": 1, "op": "open", "input": "a.ifc"})
    comps = ["identity", "class", "spatial", "parent", "placement", "properties", "joinery"]
    j_bim = session.call(
        {"v": 1, "op": "building_elements", "doc": "a.ifc", "components": comps}
    )["result"]
    t_bim, ipc_snapshots["building_elements"] = verify_parquet_paths(
        session,
        {"v": 1, "op": "building_elements", "doc": "a.ifc", "components": comps},
        lambda r: r["result"]["blob"],
        tmp_dir,
        f"{prefix}_building_elements",
    )
    # 文字列・浮動小数それぞれで NULL と非 NULL が混在することを確かめる
    assert 0 < t_bim.column("parent_target").null_count < t_bim.num_rows
    assert 0 < t_bim.column("properties").null_count < t_bim.num_rows
    assert 0 < t_bim.column("joinery_overall_width").null_count < t_bim.num_rows
    assert_building_matches_json(t_bim, j_bim, f"{prefix}.building_elements")

    t_bim_empty, ipc_snapshots["building_elements_empty"] = verify_parquet_paths(
        session,
        {"v": 1, "op": "building_elements", "doc": "a.ifc", "components": comps, "offset": 99},
        lambda r: r["result"]["blob"],
        tmp_dir,
        f"{prefix}_building_elements_empty",
    )
    assert t_bim_empty.num_rows == 0
    assert t_bim_empty.schema.equals(t_bim.schema, check_metadata=False)

    # 4. pointcloud（LAS: uint16/uint8 + PLY: RGB uint16 + 0 行表）
    session.push("a.las", bytes.fromhex(LAS_HEX))
    session.call({"v": 1, "op": "open", "input": "a.las"})
    j_las = session.call({"v": 1, "op": "pointcloud", "doc": "a.las", "limit": 3})["result"]
    t_las, ipc_snapshots["pointcloud.las"] = verify_parquet_paths(
        session,
        {"v": 1, "op": "pointcloud", "doc": "a.las", "limit": 3},
        lambda r: r["result"]["blob"],
        tmp_dir,
        f"{prefix}_pointcloud_las",
    )
    assert t_las.schema.field("northing").type == pa.float64()
    assert t_las.schema.field("intensity").type == pa.uint16()
    assert t_las.schema.field("classification").type == pa.uint8()
    assert t_las.num_rows == len(j_las["selected"]["positions"]) == 3
    for idx, row in enumerate(t_las.to_pylist()):
        assert [row["northing"], row["easting"], row["height"]] == j_las["selected"]["positions"][idx]
        assert row["intensity"] == j_las["selected"]["intensity"][idx]
        assert row["classification"] == j_las["selected"]["classification"][idx]

    session.push("a.ply", PLY_SAMPLE)
    session.call({"v": 1, "op": "open", "input": "a.ply"})
    j_ply = session.call({"v": 1, "op": "pointcloud", "doc": "a.ply", "limit": 3})["result"]
    t_ply, ipc_snapshots["pointcloud.ply"] = verify_parquet_paths(
        session,
        {"v": 1, "op": "pointcloud", "doc": "a.ply", "limit": 3},
        lambda r: r["result"]["blob"],
        tmp_dir,
        f"{prefix}_pointcloud_ply",
    )
    assert t_ply.schema.field("color_r").type == pa.uint16()
    for idx, row in enumerate(t_ply.to_pylist()):
        assert [row["color_r"], row["color_g"], row["color_b"]] == j_ply["selected"]["color"][idx]

    t_ply_empty, ipc_snapshots["pointcloud.ply_empty"] = verify_parquet_paths(
        session,
        {"v": 1, "op": "pointcloud", "doc": "a.ply"},
        lambda r: r["result"]["blob"],
        tmp_dir,
        f"{prefix}_pointcloud_ply_empty",
    )
    assert t_ply_empty.num_rows == 0
    assert t_ply_empty.schema.equals(t_ply.schema, check_metadata=False)

    # 5. deviation（scene3d 併用 + 0 行表）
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
    t_dev, ipc_snapshots["deviation"] = verify_parquet_paths(
        session,
        dev_base,
        lambda r: r["result"]["blob"],
        tmp_dir,
        f"{prefix}_deviation",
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

    dev_empty_base = {k: v for k, v in dev_base.items() if k not in ("limit", "scene3d")}
    t_dev_empty, ipc_snapshots["deviation_empty"] = verify_parquet_paths(
        session,
        dev_empty_base,
        lambda r: r["result"]["blob"],
        tmp_dir,
        f"{prefix}_deviation_empty",
    )
    assert t_dev_empty.num_rows == 0
    assert t_dev_empty.schema.equals(t_dev.schema, check_metadata=False)

    return ipc_snapshots


def main() -> int:
    if len(sys.argv) != 2:
        print(f"usage: {sys.argv[0]} <path-to-zumen-abi-lib>", file=sys.stderr)
        return 2
    lib_path = Path(sys.argv[1]).resolve()
    lib = load(lib_path)

    with tempfile.TemporaryDirectory(prefix="zumen_parquet_") as tmp:
        tmp_dir = Path(tmp)
        with lib.open() as session:
            native_ipc = run_all_five_ops(session, tmp_dir, "native")

        cli_name = "zumen.exe" if sys.platform == "win32" else "zumen"
        cli_path = lib_path.parent / cli_name
        engines = ["native"]
        if cli_path.is_file():
            with lib.open({"v": 1, "engine": "process", "process_path": str(cli_path)}) as ps:
                process_ipc = run_all_five_ops(ps, tmp_dir, "process")
            assert process_ipc == native_ipc, "native と process で Arrow IPC バイト列が一致しない"
            engines.append("process")

    print(
        f"Parquet 書き出し・再読照合成功"
        f"（{len(native_ipc)} 表 × 4 経路 + ページ逐次 + COPY 文・engines={','.join(engines)}）"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
