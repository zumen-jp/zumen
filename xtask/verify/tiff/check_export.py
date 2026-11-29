"""GDAL で作った入力を raster で切り出し、全画素・アフィン・CRS・NoData を GDAL で照合する。"""

import argparse
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

import numpy as np
import rasterio
from affine import Affine

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from make import Zumen


def checked_call(session, **request):
    status, response = session.call(request)
    if status != "ok":
        raise AssertionError(response)
    return response["result"]


def check(session, directory, gdalinfo):
    transform = Affine(2, 0.5, 100, 0.25, -3, 200)
    window = {"column": 1, "row": 1, "width": 2, "height": 2}
    expected_transform = transform * Affine.translation(1, 1)
    values = np.arange(12, dtype="int16").reshape(3, 4)
    values[2, 2] = -9999
    for pixel_type in ("Area", "Point"):
        name = f"source-{pixel_type}.tif"
        source = directory / name
        with rasterio.open(source, "w", driver="GTiff", width=4, height=3, count=1,
                           dtype="int16", crs="EPSG:6677", transform=transform, nodata=-9999) as ds:
            ds.update_tags(AREA_OR_POINT=pixel_type)
            ds.write(values, 1)
        session.push(name, source.read_bytes())
        checked_call(session, op="open", input=name)
        for fmt in ("tiff", "geotiff"):
            result = checked_call(session, op="raster", doc=name, format=fmt, window=window)
            out = directory / f"{fmt}-{pixel_type}.tif"
            out.write_bytes(session.take(result["blob"]))
            if fmt == "tiff":
                out.with_suffix(".tfw").write_bytes(session.take(result["world_file_blob"]))
            if gdalinfo:
                info = json.loads(subprocess.check_output([gdalinfo, "-json", str(out)]))
                assert info["size"] == [2, 2]
                assert info["bands"][0]["type"] == ("Float32" if fmt == "geotiff" else "Int16")
            with rasterio.open(out) as ds:
                assert ds.transform.almost_equals(expected_transform)
                data = ds.read(1, masked=True)
                expected = np.ma.masked_equal(values[1:3, 1:3], -9999)
                np.testing.assert_array_equal(np.ma.getmaskarray(data), expected.mask)
                np.testing.assert_array_equal(data.compressed(), expected.compressed())
                if fmt == "geotiff":
                    assert ds.dtypes == ("float32",)
                    assert ds.crs.to_epsg() == 6677 and np.isnan(ds.nodata)
                    assert ds.tags()["AREA_OR_POINT"] == pixel_type
                else:
                    assert ds.dtypes == ("int16",) and ds.nodata == -9999
    samples = Path(__file__).resolve().parents[3] / "samples/tiff"
    files = sorted(samples.glob("*.tif"))
    assert files, "公開 TIFF サンプルがない"
    for source in files:
        session.push(source.name, source.read_bytes())
        checked_call(session, op="open", input=source.name)
        with rasterio.open(source) as ds:
            width, height = ds.width - 1, ds.height - 1
            expected = ds.read(window=((1, ds.height), (1, ds.width)))
            expected_transform = ds.transform * Affine.translation(1, 1)
        result = checked_call(session, op="raster", doc=source.name, format="tiff",
                              window={"column": 1, "row": 1, "width": width, "height": height})
        out = directory / source.name
        out.write_bytes(session.take(result["blob"]))
        out.with_suffix(".tfw").write_bytes(session.take(result["world_file_blob"]))
        with rasterio.open(out) as ds:
            assert ds.transform.almost_equals(expected_transform)
            np.testing.assert_array_equal(ds.read(), expected)
    return len(files)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    parser.add_argument("--gdalinfo", type=Path)
    parser.add_argument("--qgis-dir", type=Path, help="QGIS で開く検証ファイルを新しいディレクトリに残す")
    args = parser.parse_args()
    session = Zumen(args.cli)
    try:
        if args.qgis_dir:
            args.qgis_dir.mkdir()
            samples = check(session, args.qgis_dir, args.gdalinfo)
        else:
            with TemporaryDirectory() as directory:
                samples = check(session, Path(directory), args.gdalinfo)
    finally:
        session.close()
    print(f"合成格子 4 件・公開 TIFF {samples} 件が一致 (rasterio {rasterio.__version__}, GDAL {rasterio.__gdal_version__})")


if __name__ == "__main__":
    main()
