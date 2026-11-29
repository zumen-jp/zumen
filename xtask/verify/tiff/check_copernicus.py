"""Copernicus GLO-90 の公開 DSM 原本と書き出した GeoTIFF の全標高・座標を比較する。"""

import argparse
import hashlib
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

import numpy as np
from osgeo import gdal
from qgis.core import Qgis, QgsApplication, QgsRasterLayer

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_qgis_samples import call, make


def verify(session, source, directory):
    data = source.read_bytes()
    assert hashlib.sha256(data).hexdigest() == "9bc9107eb2ae331b30c4acfef0d88fe65b1fa0282ddc54ad49fd4a97bc21dbcc"
    session.push("dsm.tif", data)
    doc = call(session, op="open", input="dsm.tif")["doc"]
    result = call(session, op="raster", doc=doc, page=1, format="geotiff")
    output = directory / "export.tif"
    output.write_bytes(session.take(result["blob"]))

    with gdal.Open(str(source)) as original, gdal.Open(str(output)) as written:
        assert original.GetMetadataItem("PREDICTOR", "IMAGE_STRUCTURE") == "3"
        assert original.GetSpatialRef().IsSame(written.GetSpatialRef())
        assert written.GetSpatialRef().GetAuthorityCode(None) == "4326"
        assert original.GetMetadataItem("AREA_OR_POINT") == written.GetMetadataItem("AREA_OR_POINT") == "Point"
        np.testing.assert_allclose(original.GetGeoTransform(), written.GetGeoTransform(), rtol=0, atol=1e-12)
        reference = original.ReadAsArray()
        heights = written.ReadAsArray()
        assert reference.shape == heights.shape == (1200, 1200)
        assert reference.dtype == heights.dtype == np.float32
        np.testing.assert_array_equal(reference.view(np.uint32), heights.view(np.uint32))
        np.testing.assert_array_equal(original.GetRasterBand(1).GetMaskBand().ReadAsArray(),
                                      written.GetRasterBand(1).GetMaskBand().ReadAsArray())

    layer = QgsRasterLayer(str(output), "DSM", "gdal")
    assert layer.isValid() and layer.crs().authid() == "EPSG:4326"
    block = layer.dataProvider().block(1, layer.extent(), layer.width(), layer.height())
    assert block.isValid() and block.dataType() == Qgis.DataType.Float32
    qgis_heights = np.frombuffer(block.data().data(), dtype=np.float32).reshape(reference.shape)
    np.testing.assert_array_equal(reference.view(np.uint32), qgis_heights.view(np.uint32))
    print(f"GDAL {gdal.VersionInfo('RELEASE_NAME')}, QGIS {Qgis.QGIS_VERSION}: "
          f"{reference.size} Float32 cells matched, range {reference.min()} to {reference.max()} m")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", required=True, type=Path)
    parser.add_argument("source", type=Path)
    args = parser.parse_args()
    app = QgsApplication([], False)
    app.initQgis()
    gdal.UseExceptions()
    session = make.Zumen(args.cli)
    try:
        with TemporaryDirectory() as tmp:
            verify(session, args.source, Path(tmp))
    finally:
        session.close()
        app.exitQgis()


if __name__ == "__main__":
    main()
