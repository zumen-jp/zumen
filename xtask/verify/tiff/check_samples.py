#!/usr/bin/env python3
"""公開サンプルおよび任意の GeoTIFF を rasterio（GDAL）・tifffile・Pillow と照合する（#955）。

使い方:
  python -I xtask/verify/tiff/check_samples.py --cli target/debug/zumen [追加の .tif ...]

追加の引数を省略すると `samples/tiff/*.tif` の全ファイルを照合します。
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import math
import pathlib
import sys
from typing import Any

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE.parent))
import make  # noqa: E402

BOUND_TOL = 1e-12
POINT_TOL = 1e-6


def expected_rgba_from_array(arr: Any, nodata: float | None) -> Any:
    """rasterio の (bands, H, W) 配列から zumen の raster 規則に基づく RGBA8 配列を作る。"""
    import numpy as np

    bands, h, w = arr.shape
    dtype = arr.dtype

    def to_u8(channel: Any) -> Any:
        if dtype == np.uint8:
            return channel.astype(np.uint8)
        if dtype == np.uint16:
            return ((channel.astype(np.uint32) + 128) // 257).astype(np.uint8)
        raise ValueError(f"unsupported channel dtype for direct image check: {dtype}")

    if bands == 3:
        rgb = np.stack([to_u8(arr[0]), to_u8(arr[1]), to_u8(arr[2])], axis=-1)
        alpha = np.full((h, w, 1), 255, dtype=np.uint8)
        return np.concatenate([rgb, alpha], axis=-1)
    if bands == 4:
        return np.stack([to_u8(arr[0]), to_u8(arr[1]), to_u8(arr[2]), to_u8(arr[3])], axis=-1)
    if bands == 2:
        g = to_u8(arr[0])
        a = to_u8(arr[1])
        return np.stack([g, g, g, a], axis=-1)
    if bands == 1:
        if dtype in (np.uint8, np.uint16):
            g = to_u8(arr[0])
            return np.stack([g, g, g, np.full((h, w), 255, dtype=np.uint8)], axis=-1)
        # Float / Int / uint32 DEM のグレースケール正規化（docs/formats/tiff.md）
        vals = arr[0].astype(np.float64)
        valid = np.isfinite(vals)
        if nodata is not None and math.isfinite(nodata):
            tol = abs(nodata) * 1e-7 + 1e-9
            valid = valid & (np.abs(vals - nodata) > tol)
        rgba = np.zeros((h, w, 4), dtype=np.uint8)
        if np.any(valid):
            vmin = float(vals[valid].min())
            vmax = float(vals[valid].max())
            span = vmax - vmin
            if span <= 1e-12:
                norm = np.full((h, w), 128, dtype=np.uint8)
            else:
                scaled = np.clip((vals - vmin) / span, 0.0, 1.0)
                norm = np.floor(scaled * 255.0 + 0.5).astype(np.uint8)
            rgba[valid, 0] = norm[valid]
            rgba[valid, 1] = norm[valid]
            rgba[valid, 2] = norm[valid]
            rgba[valid, 3] = 255
        return rgba
    raise ValueError(f"unsupported band count: {bands}")


def compare_bounds(zumen_bounds: tuple[float, float, float, float], gdal_bounds: tuple[float, float, float, float], tol: float = BOUND_TOL) -> float:
    diffs = [abs(a - b) for a, b in zip(zumen_bounds, gdal_bounds, strict=True)]
    max_diff = max(diffs)
    if max_diff > tol:
        raise AssertionError(
            f"GeoTIFF 外周座標が一致しません: zumen={zumen_bounds}, gdal={gdal_bounds}, max_diff={max_diff}"
        )
    return max_diff


def compare_rgba(got: Any, exp: Any, label: str) -> None:
    import numpy as np

    if got.shape != exp.shape:
        raise AssertionError(f"{label}: 画像寸法不一致 got={got.shape} exp={exp.shape}")
    if not np.array_equal(got, exp):
        diff = np.abs(got.astype(np.int16) - exp.astype(np.int16))
        max_diff = int(diff.max())
        idx = tuple(int(x) for x in np.unravel_index(np.argmax(diff), diff.shape))
        raise AssertionError(
            f"{label}: 画素不一致 max_diff={max_diff} at {idx} got={got[idx[:2]].tolist()} exp={exp[idx[:2]].tolist()}"
        )


def verify_sample(z: make.Zumen, path: pathlib.Path) -> dict[str, Any]:
    import numpy as np
    from PIL import Image
    import rasterio
    import shapely
    import tifffile

    raw = path.read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    name = path.name
    z.push(name, raw)

    st, opened = z.call({"op": "open", "input": name})
    if st != "ok":
        raise AssertionError(f"{name}: open failed: {opened}")
    if opened["result"]["format"] != "tiff":
        raise AssertionError(f"{name}: unexpected format: {opened['result']['format']}")
    doc = opened["result"]["doc"]

    try:
        with tifffile.TiffFile(path) as tf:
            tf_pages = len(tf.pages)
            tf_byteorder = tf.byteorder
            tf_first_shape = tf.pages[0].shape

        with rasterio.open(path) as ds:
            gdal_crs = ds.crs.to_epsg() if ds.crs is not None else None
            gdal_bounds = (float(ds.bounds.left), float(ds.bounds.bottom), float(ds.bounds.right), float(ds.bounds.top))
            gdal_w, gdal_h = ds.width, ds.height
            gdal_bands = ds.count
            gdal_dtype = ds.dtypes[0]
            gdal_nodata = ds.nodata
            gdal_area_or_point = ds.tags().get("AREA_OR_POINT", "Area")
            gdal_arr = ds.read()
            gdal_transform = ds.transform

        # 1. 全ページの raster PNG を復号し、1 ページ目を rasterio（GDAL）と全画素照合する
        st_ras, ras = z.call({"op": "raster", "doc": doc, "page": 1})
        if st_ras != "ok":
            raise AssertionError(f"{name}: raster page 1 failed: {ras}")
        ras_res = ras["result"]
        if ras_res["pages"] != tf_pages:
            raise AssertionError(f"{name}: page count mismatch zumen={ras_res['pages']} tifffile={tf_pages}")
        if (ras_res["width"], ras_res["height"]) != (gdal_w, gdal_h):
            raise AssertionError(
                f"{name}: size mismatch zumen={(ras_res['width'], ras_res['height'])} gdal={(gdal_w, gdal_h)}"
            )
        png_bytes = z.take(ras_res["blob"])
        with Image.open(io.BytesIO(png_bytes)) as im:
            if im.format != "PNG" or im.mode != "RGBA":
                raise AssertionError(f"{name}: unexpected PNG format/mode {im.format}/{im.mode}")
            got_rgba = np.asarray(im, dtype=np.uint8)
        exp_rgba = expected_rgba_from_array(gdal_arr, gdal_nodata)
        compare_rgba(got_rgba, exp_rgba, f"{name} page 1")

        # 2 ページ目以降（COG オーバービュー等）は rasterio（GDAL）の OVERVIEW_LEVEL または tifffile と照合する
        with rasterio.open(path) as ds0:
            ovr_count = len(ds0.overviews(1))
        for page_idx in range(2, tf_pages + 1):
            st_p, ras_p = z.call({"op": "raster", "doc": doc, "page": page_idx})
            if st_p != "ok":
                raise AssertionError(f"{name}: raster page {page_idx} failed: {ras_p}")
            p_png = z.take(ras_p["result"]["blob"])
            with Image.open(io.BytesIO(p_png)) as im_p:
                got_p = np.asarray(im_p, dtype=np.uint8)
            if page_idx - 2 < ovr_count:
                with rasterio.open(path, OVERVIEW_LEVEL=page_idx - 2) as ds_p:
                    arr_p_chw = ds_p.read()
            else:
                with tifffile.TiffFile(path) as tf:
                    arr_p = tf.pages[page_idx - 1].asarray()
                    if arr_p.ndim == 2:
                        arr_p_chw = arr_p[np.newaxis, :, :]
                    elif arr_p.ndim == 3 and arr_p.shape[2] in (2, 3, 4):
                        arr_p_chw = np.transpose(arr_p, (2, 0, 1))
                    elif arr_p.ndim == 3 and arr_p.shape[0] in (2, 3, 4):
                        arr_p_chw = arr_p
                    else:
                        raise AssertionError(f"{name} page {page_idx}: unexpected tifffile shape {arr_p.shape}")
            exp_p = expected_rgba_from_array(arr_p_chw, gdal_nodata)
            compare_rgba(got_p, exp_p, f"{name} page {page_idx}")

        # 2. GeoModel の CRS と外周座標を rasterio（GDAL）と照合する
        st_geo, geo = z.call({"op": "geo", "doc": doc})
        if st_geo != "ok":
            raise AssertionError(f"{name}: geo failed: {geo}")
        zumen_crs = geo["result"].get("crs")
        bounds_diff: float | None = None
        if gdal_crs in (4326, 6668) or (gdal_crs is not None and (6669 <= gdal_crs <= 6687 or 2443 <= gdal_crs <= 2461 or 30161 <= gdal_crs <= 30179)):
            if zumen_crs != gdal_crs:
                raise AssertionError(f"{name}: CRS mismatch zumen={zumen_crs} gdal={gdal_crs}")
            if gdal_crs == 4326:
                st_conv, conv = z.call({"op": "convert", "doc": doc, "format": "geojson", "to": f"{name}.geojson"})
                if st_conv != "ok":
                    raise AssertionError(f"{name}: convert geojson failed: {conv}")
                gj = json.loads(z.take(0).decode("utf-8"))
                poly = shapely.from_geojson(json.dumps(gj["features"][0]["geometry"]))
                bounds_diff = compare_bounds(tuple(poly.bounds), gdal_bounds)
            elif 6669 <= gdal_crs <= 6687:
                # 平面直角座標系の外周は drawing 空間の extent で直接メートル比較する
                st_dr, dr = z.call({"op": "drawing", "doc": doc})
                if st_dr != "ok":
                    raise AssertionError(f"{name}: drawing failed: {dr}")
                ext = dr["result"]["spaces"][0]["extent"]
                z_bounds = (ext["min_x"], ext["min_y"], ext["max_x"], ext["max_y"])
                bounds_diff = compare_bounds(z_bounds, gdal_bounds, tol=1e-6)

        # 3. 平面直角座標系の単バンド DEM なら pointcloud の全点と標高を rasterio と照合する
        dem_points_checked = 0
        if gdal_bands == 1 and gdal_crs is not None and 6669 <= gdal_crs <= 6687:
            st_pc, pc = z.call({"op": "pointcloud", "doc": doc, "limit": gdal_w * gdal_h + 16})
            if st_pc != "ok":
                raise AssertionError(f"{name}: pointcloud failed: {pc}")
            pts = pc["result"]["selected"]["positions"]
            expected_pts = []
            offset_mode = "center" if gdal_area_or_point == "Area" else "center"
            for r in range(gdal_h):
                for c in range(gdal_w):
                    val = float(gdal_arr[0, r, c])
                    if not math.isfinite(val):
                        continue
                    if gdal_nodata is not None and math.isfinite(gdal_nodata):
                        if abs(val - gdal_nodata) <= abs(gdal_nodata) * 1e-7 + 1e-9:
                            continue
                    x_e, y_n = rasterio.transform.xy(gdal_transform, r, c, offset=offset_mode)
                    expected_pts.append((float(y_n), float(x_e), val))
            if len(pts) != len(expected_pts):
                raise AssertionError(f"{name}: DEM point count mismatch zumen={len(pts)} gdal={len(expected_pts)}")
            got_sorted = sorted((float(p[0]), float(p[1]), float(p[2])) for p in pts)
            exp_sorted = sorted(expected_pts)
            for g_pt, e_pt in zip(got_sorted, exp_sorted, strict=True):
                if any(abs(a - b) > POINT_TOL for a, b in zip(g_pt, e_pt, strict=True)):
                    raise AssertionError(f"{name}: DEM point mismatch zumen={g_pt} gdal={e_pt}")
            dem_points_checked = len(pts)

        return {
            "file": name,
            "sha256": digest,
            "bytes": len(raw),
            "byteorder": tf_byteorder,
            "pages": tf_pages,
            "width": gdal_w,
            "height": gdal_h,
            "bands": gdal_bands,
            "dtype": gdal_dtype,
            "crs": zumen_crs,
            "area_or_point": gdal_area_or_point,
            "bounds_max_diff": bounds_diff,
            "dem_points_checked": dem_points_checked,
            "tifffile_shape": list(tf_first_shape),
        }
    finally:
        z.call({"op": "close", "doc": doc})


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=pathlib.Path, required=True, help="zumen CLI の実行ファイル")
    parser.add_argument("files", nargs="*", type=pathlib.Path, help="照合する GeoTIFF（省略時は samples/tiff/*.tif）")
    args = parser.parse_args(argv)

    import PIL
    import rasterio
    import tifffile

    targets = args.files if args.files else sorted((ROOT / "samples" / "tiff").glob("*.tif"))
    if not targets:
        raise SystemExit("照合対象の TIFF ファイルがありません")

    z = make.Zumen(args.cli)
    try:
        results = [verify_sample(z, p.resolve()) for p in targets]
    finally:
        z.close()

    summary = {
        "tools": {
            "rasterio": rasterio.__version__,
            "gdal": rasterio.__gdal_version__,
            "tifffile": tifffile.__version__,
            "pillow": PIL.__version__,
        },
        "verified": results,
    }
    print(json.dumps(summary, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
