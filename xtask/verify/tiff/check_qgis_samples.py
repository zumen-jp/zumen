"""第三者の公開 GeoTIFF の第 1 ページを QGIS で開き、画素・外枠・地図表示を照合する。"""

import argparse
import json
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

import numpy as np
from qgis.core import Qgis, QgsApplication, QgsMapRendererSequentialJob, QgsMapSettings, QgsRasterLayer
from qgis.PyQt.QtCore import QSize
from qgis.PyQt.QtGui import QColor, QImage

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from check_samples import ROOT, compare_bounds, compare_rgba, expected_rgba_from_array, make


def call(session, **request):
    status, response = session.call(request)
    assert status == "ok", response
    return response["result"]


def map_image(layer, extent=None, size=None):
    settings = QgsMapSettings()
    settings.setDestinationCrs(layer.crs())
    settings.setOutputSize(size if size is not None else QSize(layer.width(), layer.height()))
    settings.setBackgroundColor(QColor(0, 0, 0, 0))
    settings.setExtent(extent if extent is not None else layer.extent())
    settings.setLayers([layer])
    job = QgsMapRendererSequentialJob(settings)
    job.start()
    job.waitForFinished()
    assert not job.errors(), job.errors()
    return job.renderedImage()


def compare(session, path, directory):
    # QGIS/GDAL の統計キャッシュはサンプルの隣に作らない。
    original = directory / path.name
    original.write_bytes(path.read_bytes())
    layer = QgsRasterLayer(str(original), original.stem, "gdal")
    assert layer.isValid() and layer.crs().authid() == "EPSG:4326", path
    w, h = layer.width(), layer.height()
    session.push(path.name, original.read_bytes())
    doc = call(session, op="open", input=path.name)["doc"]
    try:
        model = call(session, op="geo", doc=doc)
        assert model["crs"] == 4326 and model["features"] == 1, model
        call(session, op="convert", doc=doc, format="geojson", to=path.stem + ".geojson")
        geometry = json.loads(session.take(0))["features"][0]["geometry"]
        assert geometry["type"] == "Polygon"
        xs, ys = zip(*geometry["coordinates"][0], strict=True)
        extent = layer.extent()
        compare_bounds((min(xs), min(ys), max(xs), max(ys)),
                       (extent.xMinimum(), extent.yMinimum(), extent.xMaximum(), extent.yMaximum()))

        provider = layer.dataProvider()
        bands = []
        for index in range(1, layer.bandCount() + 1):
            block = provider.block(index, extent, w, h)
            dtype = {Qgis.DataType.Byte: np.uint8, Qgis.DataType.UInt16: np.uint16}[block.dataType()]
            bands.append(np.frombuffer(block.data().data(), dtype=dtype).reshape(h, w))
        reference = expected_rgba_from_array(np.stack(bands), None)
        raster = call(session, op="raster", doc=doc, page=1)
        assert (raster["width"], raster["height"]) == (w, h)
        png = QImage.fromData(session.take(raster["blob"])).convertToFormat(QImage.Format.Format_RGBA8888)
        pixels = np.frombuffer(png.constBits().asstring(png.sizeInBytes()), dtype=np.uint8).reshape(h, w, 4)
        compare_rgba(pixels, reference, path.name)

        raster = call(session, op="raster", doc=doc, page=1, format="tiff")
        output = directory / ("out-" + path.name)
        output.write_bytes(session.take(raster["blob"]))
        output.with_suffix(".tfw").write_bytes(session.take(raster["world_file_blob"]))
        other = QgsRasterLayer(str(output), output.stem, "gdal")
        assert other.isValid() and other.extent() == extent
        other.setCrs(layer.crs())  # TFW は CRS を記録しない。
        other.setRenderer(layer.renderer().clone())
        image = map_image(layer)
        assert image == map_image(other), path
        assert any(image.pixelColor(x, y).alpha() for y in range(h) for x in range(w)), path
        return w * h
    finally:
        call(session, op="close", docs=[doc], inputs=[path.name])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    args = parser.parse_args()
    app = QgsApplication([], False)
    app.initQgis()
    session = make.Zumen(args.cli)
    with TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        try:
            sources = sorted((ROOT / "samples/tiff").glob("*.tif"))
            assert len(sources) == 5
            pixels = sum(compare(session, path, Path(tmp)) for path in sources)
            print(f"QGIS {Qgis.QGIS_VERSION}: {len(sources)} rasters, {pixels} pixels and map rendering matched")
        finally:
            session.close()
            app.exitQgis()


if __name__ == "__main__":
    main()
