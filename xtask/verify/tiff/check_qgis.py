"""check_export.py --qgis-dir の 4 出力を QGIS の地図として描き、画素中心の表示を照らす。"""

import argparse
from pathlib import Path

from qgis.core import (
    Qgis, QgsApplication, QgsCoordinateReferenceSystem, QgsMapRendererSequentialJob,
    QgsMapSettings, QgsPointXY, QgsRasterLayer,
)
from qgis.PyQt.QtCore import QSize
from qgis.PyQt.QtGui import QColor


def render(path):
    layer = QgsRasterLayer(str(path), path.stem)
    assert layer.isValid(), path
    if path.name.startswith("geotiff-"):
        assert layer.crs().authid() == "EPSG:6677", path
    else:
        # TFW は座標参照系を記録しない。合成入力を作ったときの系を指定する。
        layer.setCrs(QgsCoordinateReferenceSystem("EPSG:6677"))
    settings = QgsMapSettings()
    settings.setDestinationCrs(layer.crs())
    settings.setOutputSize(QSize(256, 256))
    settings.setBackgroundColor(QColor(0, 0, 0, 0))
    settings.setExtent(layer.extent())
    settings.setLayers([layer])
    job = QgsMapRendererSequentialJob(settings)
    job.start()
    job.waitForFinished()
    assert not job.errors(), path
    image = job.renderedImage()
    colors = []
    for row, col in ((1, 1), (1, 2), (2, 1), (2, 2)):
        x, y = col + 0.5, row + 0.5
        center = QgsPointXY(100 + 2 * x + 0.5 * y, 200 + 0.25 * x - 3 * y)
        px = settings.mapToPixel().transform(center)
        colors.append(image.pixelColor(int(px.x()), int(px.y())))
    assert [c.alpha() for c in colors] == [255, 255, 255, 0], (path, colors)
    return [c.rgba() for c in colors]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    directory = parser.parse_args().directory
    app = QgsApplication([], False)
    app.initQgis()
    try:
        for mode in ("Area", "Point"):
            geotiff = render(directory / f"geotiff-{mode}.tif")
            tiff = render(directory / f"tiff-{mode}.tif")
            assert tiff == geotiff, (mode, tiff, geotiff)
            assert len(set(tiff[:3])) == 3, (mode, tiff)
        print(f"QGIS {Qgis.QGIS_VERSION}: 4 rasters rendered")
    finally:
        app.exitQgis()


if __name__ == "__main__":
    main()
