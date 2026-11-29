"""GeoJSON 公開例と、FGD・SIMA 合成入力から移した地物を QGIS で照合する（#955）。"""

import argparse
import json
import math
import sys
import tempfile
from pathlib import Path

from qgis.core import (
    Qgis, QgsApplication, QgsCoordinateTransform, QgsMapRendererSequentialJob, QgsMapSettings,
    QgsProject, QgsRectangle, QgsSingleSymbolRenderer, QgsSymbol, QgsVectorLayer,
)
from qgis.PyQt.QtCore import QSize, QUrl
from qgis.PyQt.QtGui import QColor

VERIFY = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(VERIFY))
from fgd.basic_inputs import SYNTH_BASIC_XMLS
from make import ROOT, Zumen


def converted(zumen, path, fmt, directory):
    zumen.push(path.name, path.read_bytes())
    request = {"op": "open", "input": path.name}
    if fmt == "geojson":
        request["format"] = fmt
    status, opened = zumen.call(request)
    assert status == "ok" and opened["result"]["format"] == fmt, opened
    doc = opened["result"]["doc"]
    out = directory / (path.name + ".geojson")
    try:
        status, geo = zumen.call({"op": "geo", "doc": doc})
        assert status == "ok", geo
        status, result = zumen.call({"op": "convert", "doc": doc, "format": "geojson", "to": out.name})
        assert status == "ok", result
        out.write_bytes(zumen.take(0))
    finally:
        status, result = zumen.call({"op": "close", "docs": [doc], "inputs": [path.name]})
        assert status == "ok", result
    return geo["result"], layer(out)


def layer(path):
    result = QgsVectorLayer(str(path), Path(path).stem, "ogr")
    assert result.isValid(), path
    return result


def coordinates(geometry):
    # 輪の向きや始点が違っても、部品・輪・頂点の構造と各 XYZ は個別に照らす。
    geometry.normalize()
    value = json.loads(geometry.asJson(17))
    return value["type"], value["coordinates"]


def compare_coords(actual, expected, tol=1e-12):
    if isinstance(expected, list):
        assert len(actual) == len(expected), (actual, expected)
        for a, e in zip(actual, expected, strict=True):
            compare_coords(a, e, tol)
    else:
        assert math.isclose(actual, expected, abs_tol=tol, rel_tol=0), (actual, expected)


def render(data, extent):
    symbol = QgsSymbol.defaultSymbol(data.geometryType())
    symbol.setColor(QColor(40, 95, 180))
    data.setRenderer(QgsSingleSymbolRenderer(symbol))
    settings = QgsMapSettings()
    settings.setOutputSize(QSize(256, 256))
    settings.setDestinationCrs(data.crs())
    settings.setExtent(extent)
    settings.setBackgroundColor(QColor(255, 255, 255))
    settings.setLayers([data])
    job = QgsMapRendererSequentialJob(settings)
    job.start()
    job.waitForFinished()
    assert not job.errors(), job.errors()
    return job.renderedImage()


def geojson(zumen, path, directory):
    original = layer(path)
    summary, written = converted(zumen, path, "geojson", directory)
    assert original.crs().authid() == written.crs().authid() in ("EPSG:4326", "EPSG:4979")
    assert summary["crs"] == 4326
    assert summary["features"] == original.featureCount() == written.featureCount()
    vertices = 0
    for before, after in zip(original.getFeatures(), written.getFeatures(), strict=True):
        for field in original.fields().names():
            assert before[field] == after[field], (path, field)
        kind, coords = coordinates(before.geometry())
        new_kind, new_coords = coordinates(after.geometry())
        assert kind == new_kind, (path, kind, new_kind)
        compare_coords(new_coords, coords)
        vertices += sum(1 for _ in before.geometry().vertices())

    extent = original.extent()
    margin = max(extent.width(), extent.height(), 0.001) * 0.1
    extent = QgsRectangle(extent.xMinimum() - margin, extent.yMinimum() - margin,
                          extent.xMaximum() + margin, extent.yMaximum() + margin)
    reference = render(original, extent)
    result = render(written, extent)
    white = QColor(255, 255, 255)
    foreground = 0
    max_delta = 0
    for y in range(reference.height()):
        for x in range(reference.width()):
            before, after = reference.pixelColor(x, y), result.pixelColor(x, y)
            assert (before == white) == (after == white), (path, x, y)
            foreground += before != white
            if before != after:
                delta = max(abs(a - b) for a, b in zip(before.getRgb(), after.getRgb(), strict=True))
                max_delta = max(max_delta, delta)
    # 輪の向きの変更で、アンチエイリアス境界の 8 ビット色成分に丸め差が出る。
    assert foreground > 0 and max_delta <= 1, (path, foreground, max_delta)
    return summary["features"], vertices, max_delta


def fgd(zumen, directory):
    for kind in ("RdEdg", "BldA", "Cntr", "ElevPt"):
        name, xml = next((n, x) for n, x in SYNTH_BASIC_XMLS.items() if f"-{kind}-" in n)
        path = directory / name
        path.write_bytes(xml.encode())
        original = layer(path)
        summary, written = converted(zumen, path, "fgd", directory)
        assert original.crs().authid() == "EPSG:6668" and summary["crs"] == 6668
        assert written.crs().authid() in ("EPSG:4326", "EPSG:4979")
        assert original.featureCount() == written.featureCount() == summary["features"] == 1
        before, after = next(original.getFeatures()), next(written.getFeatures())
        assert before["gml_id"] == after["id"]
        assert before["fid"] == after["fgd:fid"] and before["type"] == after["code"]
        assert after["kind"] == f"fgd:{kind}"
        geom = after.geometry()
        if kind in ("Cntr", "ElevPt"):
            assert all(p.z() == before["alti"] for p in geom.vertices())
            geom.get().dropZValue()
        shape, coords = coordinates(before.geometry())
        new_shape, new_coords = coordinates(geom)
        assert shape == new_shape, (kind, shape, new_shape)
        compare_coords(new_coords, coords)


def sima(zumen, directory):
    case = json.loads((ROOT / "bindings/conformance/cases/sima.json").read_bytes())
    data = next(s["push"] for s in case["steps"] if s.get("push", {}).get("name") == "survey.sim")
    path = directory / data["name"]
    path.write_bytes(data["text"].encode())
    # SIMA の A01 は北 X、東 Y、高さ。QGIS の区切りテキストの X・Y は東・北。
    url = QUrl.fromLocalFile(str(path)).toString() + (
        "?type=csv&useHeader=no&xField=field_5&yField=field_4&zField=field_6&crs=EPSG:6677"
    )
    original = QgsVectorLayer(url, path.stem, "delimitedtext")
    assert original.isValid() and original.setSubsetString("\"field_1\" = 'A01'")
    summary, written = converted(zumen, path, "sima", directory)
    assert summary["crs"] == 6677 and written.crs().authid() in ("EPSG:4326", "EPSG:4979")
    points = {f["name"]: f for f in written.getFeatures() if f["kind"] == "sima:Sokuten"}
    transform = QgsCoordinateTransform(original.crs(), written.crs(), QgsProject.instance())
    measured = list(original.getFeatures())
    assert len(measured) == len(points) == 3
    for row in measured:
        match = points[row["field_3"]]
        assert str(row["field_2"]) == match["code"]
        point = row.geometry()
        point.transform(transform)
        kind, coords = coordinates(point)
        new_kind, new_coords = coordinates(match.geometry())
        assert kind == new_kind == "Point"
        compare_coords(new_coords[:2], coords[:2], 1e-9)
        compare_coords(new_coords[2], coords[2])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    args = parser.parse_args()
    app = QgsApplication([], False)
    app.initQgis()
    zumen = Zumen(args.cli)
    try:
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
            directory = Path(tmp)
            paths = sorted((ROOT / "samples/geojson").glob("*.geojson"))
            assert len(paths) == 5
            for path in paths:
                features, vertices, delta = geojson(zumen, path, directory)
                print(f"{path.name}: {features} features, {vertices} vertices, max RGBA delta {delta}")
            fgd(zumen, directory)
            sima(zumen, directory)
            print(f"QGIS {Qgis.QGIS_VERSION}: FGD 4 features, SIMA 3 survey points matched")
    finally:
        zumen.close()
        app.exitQgis()


if __name__ == "__main__":
    main()
