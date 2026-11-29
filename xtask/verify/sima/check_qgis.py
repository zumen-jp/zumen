"""リポジトリ外の SIMA の測点を QGIS で読み、座標・標高・画地の結線を照合する。"""

import argparse
import hashlib
from pathlib import Path
import sys

from qgis.core import Qgis, QgsApplication, QgsVectorLayer
from qgis.PyQt.QtCore import QUrl, QUrlQuery

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check import make, parse_sim_independent


def call(session, **request):
    status, response = session.call(request)
    assert status == "ok", (request["op"], status)
    return response["result"]


def check(session, path, epsg):
    data = path.read_bytes()
    parsed = parse_sim_independent(data)
    uri = QUrl.fromLocalFile(str(path.resolve()))
    query = QUrlQuery()
    for key, value in {
        "type": "csv", "useHeader": "no", "detectTypes": "no", "trimFields": "yes",
        "encoding": parsed["encoding"], "crs": f"EPSG:{epsg}",
        "xField": "field_5", "yField": "field_4", "zField": "field_6",
    }.items():
        query.addQueryItem(key, value)
    uri.setQuery(query)
    layer = QgsVectorLayer(uri.toString(), "survey", "delimitedtext")
    assert layer.isValid() and layer.crs().authid() == f"EPSG:{epsg}"
    assert layer.setSubsetString("\"field_1\" = 'A01'")
    measured = list(layer.getFeatures())
    session.push(path.name, data)
    doc = call(session, op="open", input=path.name)["doc"]
    try:
        result = call(session, op="civil", doc=doc, details=True)
        points = [pt for group in result["details"]["point_sets"] for pt in group["points"]]
        for point, row, original in zip(points, measured, parsed["points"], strict=True):
            qpt = next(row.geometry().vertices())
            assert (point["name"], original["number"]) == (row["field_3"], row["field_2"])
            detail = call(session, op="geo", doc=doc, id=f"Sokuten/{original['number']}")["feature"]
            assert (detail["name"], detail["code"]) == (row["field_3"], row["field_2"])
            assert (point["easting"], point["northing"]) == (qpt.x(), qpt.y())
            if original["altitude"] is not None:
                assert point["height"] == qpt.z() == original["altitude"]
            else:
                assert point.get("height") is None

        # D00 の画地ごとに B01 の点参照を独立パーサーで解決し、図面に移した頂点順と閉合を比較する。
        shapes = []
        offset = 0
        while offset is not None:
            page = call(session, op="entities", doc=doc, fields=["kind", "geometry"], offset=offset, limit=1024)
            shapes.extend(item["geometry"] for item in page["items"] if item["kind"] == "polyline")
            offset = page.get("next_offset")
        vertices = 0
        for parcel, shape in zip(parsed["parcels"], shapes, strict=True):
            feature = call(session, op="geo", doc=doc, id=f"Kakuchi/{parcel['number']}")["feature"]
            assert (feature["kind"], feature["code"], feature["name"]) == (
                "sima:Kakuchi", parcel["number"], parcel["name"],
            )
            expected = [[point["easting"], point["northing"]] for point in parcel["points"]]
            assert shape["points"] == expected and shape["closed"] == parcel["closed"]
            vertices += len(expected)
        print(f"{hashlib.sha256(data).hexdigest()}: {len(points)} points, {len(shapes)} parcels, {vertices} vertices")
    finally:
        call(session, op="close", docs=[doc], inputs=[path.name])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    parser.add_argument("--epsg", type=int, required=True, help="提供元が示す平面直角座標系の EPSG 番号")
    parser.add_argument("files", type=Path, nargs="+")
    args = parser.parse_args()
    app = QgsApplication([], False)
    app.initQgis()
    session = make.Zumen(args.cli)
    try:
        for path in args.files:
            check(session, path, args.epsg)
        print(f"QGIS {Qgis.QGIS_VERSION}")
    finally:
        session.close()
        app.exitQgis()


if __name__ == "__main__":
    main()
