"""熱海市伊豆山の公開 UAV オルソ原本と TIFF＋TFW 出力の座標・画素・QGIS 表示を照合する。"""

import argparse
import hashlib
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

import numpy as np
from osgeo import gdal
from qgis.core import Qgis, QgsApplication, QgsRasterLayer, QgsRectangle
from qgis.PyQt.QtCore import QSize
from qgis.PyQt.QtGui import QImage

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_qgis_samples import call, make, map_image


HASHES = {
    "2cm-5-3.tif": "d80241de0445c9d48fb9afc685cccf59ec77b46bdb3f51dbf2a6edd13866e90d",
    "2cm-5-3.tfw": "39daa5737bc4297c8b4ec7144e8272e0d86749e512ee140a671539efe0f78642",
    "NF2239.tif": "55f3e15a6e527d08c5d6b3cf26834cd507e0d384ebfb78524b97ba3c55f01196",
    "NF2239.tfw": "b52daf00a4346e254d3bdbd552085490a024160c829beeae2c09df369f690b57",
}


def assert_coords(actual, expected):
    np.testing.assert_allclose(actual, expected, rtol=0, atol=1e-8)


def check_window(session, doc, directory, dataset, layer, x, y, opaque):
    size = 64
    ref = dataset.ReadAsArray(x, y, size, size)
    assert np.count_nonzero(ref[3] == 255) == opaque
    assert np.count_nonzero(ref[3] == 0) == size * size - opaque
    assert np.unique(ref[0]).size > 1

    window = {"column": x, "row": y, "width": size, "height": size}
    raster = call(session, op="raster", doc=doc, page=1, format="tiff", window=window)
    assert (raster["source_width"], raster["source_height"], raster["pages"]) == (7904, 10000, 7)
    assert (raster["width"], raster["height"]) == (size, size)
    out = directory / f"window-{x}-{y}.tif"
    out.write_bytes(session.take(raster["blob"]))
    tfw = out.with_suffix(".tfw")
    tfw.write_bytes(session.take(raster["world_file_blob"]))

    transform = dataset.GetGeoTransform()
    left, top = gdal.ApplyGeoTransform(transform, x, y)
    right, bottom = gdal.ApplyGeoTransform(transform, x + size, y + size)
    center = gdal.ApplyGeoTransform(transform, x + 0.5, y + 0.5)
    assert_coords(np.loadtxt(tfw), [transform[1], transform[4], transform[2], transform[5], *center])
    with gdal.Open(str(out)) as written:
        assert written.GetSpatialRef() is None
        assert_coords(written.GetGeoTransform(), [left, transform[1], transform[2], top, transform[4], transform[5]])
        np.testing.assert_array_equal(written.ReadAsArray(), ref)

    # 公開 API で切り出しを開き直し、PNG の RGBA も原本の GDAL バンドと直接照合する。
    session.push(out.name, out.read_bytes())
    call(session, op="open", input=out.name)
    png = call(session, op="raster", doc=out.name)
    assert (png["width"], png["height"]) == (size, size)
    pixels = QImage.fromData(session.take(png["blob"])).convertToFormat(QImage.Format.Format_RGBA8888)
    rgba = np.frombuffer(pixels.constBits().asstring(pixels.sizeInBytes()), dtype=np.uint8)
    np.testing.assert_array_equal(rgba.reshape(size, size, 4), ref.transpose(1, 2, 0))
    call(session, op="close", docs=[out.name], inputs=[out.name])

    other = QgsRasterLayer(str(out), out.stem, "gdal")
    assert other.isValid() and (other.width(), other.height()) == (size, size)
    ext = other.extent()
    assert_coords([ext.xMinimum(), ext.yMinimum(), ext.xMaximum(), ext.yMaximum()], [left, bottom, right, top])
    other.setCrs(layer.crs())  # TFW の出力は CRS を持たない。
    other.setRenderer(layer.renderer().clone())
    area = QgsRectangle(left, bottom, right, top)
    sz = QSize(size, size)
    image = map_image(layer, area, sz)
    assert image == map_image(other, area, sz)
    assert sum(image.pixelColor(c, r).alpha() > 0 for r in range(size) for c in range(size)) == opaque


def check(directory, session):
    path = directory / "2cm-5-3.tif"
    tfw = path.with_suffix(".tfw")
    session.push(path.name, path.read_bytes())
    session.push(tfw.name, tfw.read_bytes())
    # 元タイルには IFD が 7 個あり、全ページを復号してから第 1 ページを切り出す。
    doc = call(session, op="open", input=path.name, world_file={"input": tfw.name},
               budget={"decoded_bytes": 2_000_000_000, "work": 2_000_000_000})["doc"]
    assert call(session, op="geo", doc=doc)["crs"] == 2450
    with gdal.Open(str(path)) as ds:
        layer = QgsRasterLayer(str(path), path.stem, "gdal")
        # この WKT の測地変換を保持した QGIS の CRS には authid が付かない。
        assert layer.isValid() and layer.crs().description() == "JGD2000 / Japan Plane Rectangular CS VIII"
        assert ds.GetSpatialRef().GetAuthorityCode(None) == "2450"
        assert (ds.RasterXSize, ds.RasterYSize) == (layer.width(), layer.height()) == (7904, 10000)
        assert ds.RasterCount == layer.bandCount() == 4
        t = ds.GetGeoTransform()
        left, top = gdal.ApplyGeoTransform(t, 0, 0)
        right, bottom = gdal.ApplyGeoTransform(t, ds.RasterXSize, ds.RasterYSize)
        bounds = [left, bottom, right, top]
        ext = layer.extent()
        assert_coords([ext.xMinimum(), ext.yMinimum(), ext.xMaximum(), ext.yMaximum()], bounds)
        space = call(session, op="drawing", doc=doc)["spaces"][0]["id"]
        items = call(session, op="entities", doc=doc, place=space, fields=["kind", "bbox"])["items"]
        frame, = [item["bbox"] for item in items if item["kind"] == "polyline"]
        assert_coords([frame[k] for k in ("min_x", "min_y", "max_x", "max_y")], bounds)
        check_window(session, doc, directory, ds, layer, 80, 9816, 4096)
        check_window(session, doc, directory, ds, layer, 90, 9880, 3129)

    with gdal.Open(str(directory / "NF2239.tif")) as ds:
        assert (ds.RasterXSize, ds.RasterYSize, ds.RasterCount) == (4000, 3000, 3)
        assert ds.GetSpatialRef() is None
        assert_coords(ds.GetGeoTransform(), [51599.95, 0.1, 0, -96899.95, 0, -0.1])
        assert [ds.GetRasterBand(i).GetColorInterpretation() for i in (1, 2, 3)] == [
            gdal.GCI_RedBand, gdal.GCI_GreenBand, gdal.GCI_BlueBand]
        data = ds.ReadAsArray()
        assert data.dtype == np.uint8 and data[0].min() < data[0].max()
        np.testing.assert_array_equal(data[0], data[1])
        np.testing.assert_array_equal(data[0], data[2])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="公開の TIFF・TFW の 4 ファイルを置いたフォルダー")
    parser.add_argument("--cli", type=Path, required=True)
    args = parser.parse_args()
    gdal.UseExceptions()
    with TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        # QGIS と GDAL が作る補助ファイルは一時コピーの隣に置く。
        directory = Path(tmp)
        for name, digest in HASHES.items():
            raw = (args.directory / name).read_bytes()
            assert hashlib.sha256(raw).hexdigest() == digest, name
            (directory / name).write_bytes(raw)
        app = QgsApplication([], False)
        app.initQgis()
        session = make.Zumen(args.cli)
        try:
            check(directory, session)
            print(f"GDAL {gdal.VersionInfo('RELEASE_NAME')}, QGIS {Qgis.QGIS_VERSION}: "
                  "8192 ortho pixels (7225 opaque), 2 map renders and 12000000 analysis RGB triples matched")
        finally:
            session.close()
            app.exitQgis()


if __name__ == "__main__":
    main()
