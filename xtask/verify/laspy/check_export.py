"""非圧縮 LAS 1.4 と XYZ の変換出力を PDAL・laspy・NumPy で照らす。"""

import io
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

import laspy
import numpy as np
from pyproj import CRS
from pyproj.crs import CompoundCRS

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from make import Zumen


def call(session, op, **options):
    status, reply = session.call({"op": op, **options})
    assert status == "ok", reply
    return reply["result"]


def read_pdal(pdal, source, directory, columns, reader_options):
    output = directory / "observed.csv"
    subprocess.run(
        [
            pdal, "translate", str(source), str(output), "--writer=writers.text",
            "--writers.text.keep_unspecified=false", "--writers.text.precision=8",
            "--writers.text.order=" + columns, *reader_options,
        ],
        check=True,
    )
    return np.loadtxt(output, delimiter=",", skiprows=1)


def compare(cli, pdal):
    header = laspy.LasHeader(point_format=7, version="1.4")
    crs = CompoundCRS("Japan IX and height", [CRS.from_epsg(6677), CRS.from_epsg(6695)])
    header.add_crs(crs)
    header.scales = [0.001, 0.001, 0.001]
    source = laspy.LasData(header)
    source.x, source.y, source.z = [12.125, -111.375], [-7.25, 90.125], [10.5, 20.625]
    source.intensity = [123, 65535]
    source.red, source.green, source.blue = [1, 65535], [256, 37], [32767, 1024]
    source.return_number = [1, 2]
    source.number_of_returns = [2, 2]
    source.classification = [37, 2]
    source.gps_time = [12.5, 40.125]
    buf = io.BytesIO()
    source.write(buf)
    rows = np.column_stack((source.xyz, source.intensity, source.red, source.green, source.blue))
    columns = "X,Y,Z,Intensity,Red,Green,Blue"
    session = Zumen(cli)
    try:
        session.push("original.las", buf.getvalue())
        call(session, "open", input="original.las")
        with TemporaryDirectory() as tmp:
            directory = Path(tmp)
            for fmt in ["las", "xyz"]:
                source_path = directory / ("out." + fmt)
                request = dict(doc="original.las", format=fmt, to=source_path.name)
                expected = call(session, "convert_estimate", **request)["estimate"]
                result = call(session, "convert", **request)
                assert result["hash"] == expected["hash"] and result["elements"] == 2
                source_path.write_bytes(session.take(0))
                if fmt == "las":
                    reread = laspy.read(source_path)
                    assert str(reread.header.version) == "1.4" and reread.point_format.id == 7
                    assert not reread.header.are_points_compressed
                    assert [part.to_epsg() for part in reread.header.parse_crs().sub_crs_list] == [6677, 6695]
                    assert reread.header.global_encoding.gps_time_type == header.global_encoding.gps_time_type
                    for name in ["xyz", "red", "green", "blue", "intensity", "gps_time", "classification", "return_number", "number_of_returns"]:
                        np.testing.assert_array_equal(getattr(reread, name), getattr(source, name))
                    reader_options = []
                else:
                    np.testing.assert_array_equal(np.loadtxt(source_path, delimiter=","), rows)
                    reader_options = ["--reader=readers.text", "--readers.text.header=" + columns, "--readers.text.separator=,"]
                np.testing.assert_array_equal(read_pdal(pdal, source_path, directory, columns, reader_options), rows)
        source.header.add_crs(CRS.from_epsg(32654))
        unsupported = io.BytesIO()
        source.write(unsupported)
        session.push("utm.las", unsupported.getvalue())
        call(session, "open", input="utm.las")
        for fmt in ["xyz", "las"]:
            request = dict(doc="utm.las", format=fmt, to="utm-out." + fmt)
            estimate = call(session, "convert_estimate", **request)["estimate"]
            assert any(row["kind"] == "crs" and row["fidelity"] == "dropped" and row["count"] == 1 for row in estimate["counts"])
            status, reply = session.call({"op": "convert", **request})
            assert status == "ok", reply
            assert any(d["code"] == "pointcloud.attribute.dropped" and d["params"]["attribute"] == "crs" and d["params"]["values"] == 1 for d in reply["diagnostics"])
    finally:
        session.close()


if __name__ == "__main__":
    compare(*sys.argv[1:])
