#!/usr/bin/env python3
"""公開サンプルおよび任意の GeoJSON の読み書きを Shapely（GEOS）と GDAL（pyogrio）で照合する（#955）。

使い方:
  python -I xtask/verify/geojson/check.py --cli target/debug/zumen [追加の .geojson ...]

追加の引数を省略すると `samples/geojson/*.geojson` の全ファイルを照合します。
"""

from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import sys
import tempfile
from typing import Any

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE.parent))
import make  # noqa: E402

COORD_TOL = 1e-12


def normalize_to_features(doc: dict[str, Any]) -> list[tuple[str, dict[str, Any], dict[str, Any] | None]]:
    """GeoJSON ルートオブジェクトを (expected_kind, properties, geometry) の一覧へ正規化する。"""
    t = doc.get("type")
    if t == "FeatureCollection":
        out = []
        for f in doc.get("features", []):
            if f.get("type") == "Feature":
                props = f.get("properties") or {}
                out.append(("Feature", props, f.get("geometry")))
        return out
    if t == "Feature":
        return [("Feature", doc.get("properties") or {}, doc.get("geometry"))]
    if t in ("Point", "MultiPoint", "LineString", "MultiLineString", "Polygon", "MultiPolygon", "GeometryCollection"):
        return [(t, {}, doc)]
    raise ValueError(f"unsupported GeoJSON root type: {t}")


def check_right_hand_rule(geom: Any, label: str) -> None:
    """RFC 7946 3.1.6 に従い外周が反時計回り・穴が時計回りであることを確かめる。"""
    if geom.geom_type == "Polygon":
        if not geom.exterior.is_ccw:
            raise AssertionError(f"{label}: exterior ring is not CCW")
        for i, hole in enumerate(geom.interiors):
            if hole.is_ccw:
                raise AssertionError(f"{label}: interior ring {i} is not CW")
    elif geom.geom_type in ("MultiPolygon", "GeometryCollection"):
        for idx, part in enumerate(geom.geoms):
            check_right_hand_rule(part, f"{label}[{idx}]")


def compare_geometries(got: Any, exp: Any, label: str, tol: float = COORD_TOL) -> float:
    """2 つの Shapely 幾何が位相的・座標的に一致することを確かめ、最大誤差を返す。"""
    import shapely

    if got.geom_type != exp.geom_type:
        raise AssertionError(f"{label}: geometry type mismatch got={got.geom_type} exp={exp.geom_type}")
    if bool(got.has_z) != bool(exp.has_z):
        raise AssertionError(f"{label}: has_z mismatch got={got.has_z} exp={exp.has_z}")

    if not got.equals_exact(exp, tolerance=tol) and not shapely.normalize(got).equals_exact(
        shapely.normalize(exp), tolerance=tol
    ):
        raise AssertionError(f"{label}: geometry mismatch\n  got={got.wkt}\n  exp={exp.wkt}")

    # 3D Z 座標も厳密に比較する（Shapely の equals_exact は 2D 座標のみを見るため）
    if exp.has_z:
        gc = shapely.get_coordinates(got, include_z=True)
        ec = shapely.get_coordinates(exp, include_z=True)
        if gc.shape != ec.shape:
            raise AssertionError(f"{label}: 3D vertex count mismatch got={gc.shape} exp={ec.shape}")
        max_z = float(abs(gc[:, 2] - ec[:, 2]).max()) if len(gc) else 0.0
        if max_z > tol:
            raise AssertionError(f"{label}: 3D Z mismatch max_diff={max_z}")
        return max(float(abs(gc[:, :2] - ec[:, :2]).max()) if len(gc) else 0.0, max_z)

    return float(got.hausdorff_distance(exp))


def read_with_gdal(path: pathlib.Path) -> list[tuple[dict[str, Any], Any]]:
    """pyogrio（GDAL OGR GeoJSON ドライバー）で全地物の属性と WKB 幾何を読み取る。"""
    import pyogrio.raw
    import shapely

    meta, _, geoms, cols = pyogrio.raw.read(path)
    fields = list(meta["fields"])
    rows: list[tuple[dict[str, Any], Any]] = []
    for i, wkb in enumerate(geoms):
        props: dict[str, Any] = {}
        for j, fname in enumerate(fields):
            val = cols[j][i]
            if val is not None:
                props[fname] = val.item() if hasattr(val, "item") else val
        geom = shapely.from_wkb(wkb) if wkb is not None else None
        rows.append((props, geom))
    return rows


def verify_sample(z: make.Zumen, path: pathlib.Path) -> dict[str, Any]:
    import shapely

    raw = path.read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    name = path.name
    doc_json = json.loads(raw.decode("utf-8-sig"))
    expected_features = normalize_to_features(doc_json)

    # 1. zumen で開いて地理モデルを取得し、RFC 7946 GeoJSON へ往復書き出しする
    z.push(name, raw)
    st, opened = z.call({"op": "open", "input": name, "format": "geojson"})
    if st != "ok":
        raise AssertionError(f"{name}: open failed: {opened}")
    if opened["result"]["format"] != "geojson":
        raise AssertionError(f"{name}: unexpected format: {opened['result']['format']}")
    doc = opened["result"]["doc"]
    open_diag_codes = sorted(d["code"] for d in opened.get("diagnostics", []))

    try:
        st_geo, geo = z.call({"op": "geo", "doc": doc})
        if st_geo != "ok":
            raise AssertionError(f"{name}: geo failed: {geo}")
        if geo["result"].get("crs") != 4326:
            raise AssertionError(f"{name}: expected CRS 4326, got {geo['result'].get('crs')}")
        if geo["result"]["features"] != len(expected_features):
            raise AssertionError(
                f"{name}: feature count mismatch zumen={geo['result']['features']} ref={len(expected_features)}"
            )

        st_conv, conv = z.call({"op": "convert", "doc": doc, "format": "geojson", "to": f"rt_{name}"})
        if st_conv != "ok":
            raise AssertionError(f"{name}: convert geojson failed: {conv}")
        rt_bytes = z.take(0)
        rt_doc = json.loads(rt_bytes.decode("utf-8"))
        rt_features = rt_doc.get("features", [])
        if len(rt_features) != len(expected_features):
            raise AssertionError(
                f"{name}: roundtrip feature count mismatch rt={len(rt_features)} exp={len(expected_features)}"
            )

        # 2. Shapely（GEOS）で元サンプルと zumen 往復出力を 1 地物ずつ照合する
        max_shapely_err = 0.0
        total_vertices = 0
        for idx, ((exp_kind, exp_props, exp_geom_obj), rt_feat) in enumerate(
            zip(expected_features, rt_features, strict=True)
        ):
            rt_geom_obj = rt_feat.get("geometry")
            if exp_geom_obj is None:
                if rt_geom_obj is not None:
                    raise AssertionError(f"{name}[{idx}]: expected null geometry, got {rt_geom_obj}")
                continue
            exp_g = shapely.from_geojson(json.dumps(exp_geom_obj))
            got_g = shapely.from_geojson(json.dumps(rt_geom_obj))
            if not shapely.is_valid(got_g):
                raise AssertionError(f"{name}[{idx}]: invalid geometry written: {shapely.is_valid_reason(got_g)}")
            check_right_hand_rule(got_g, f"{name}[{idx}]")
            err = compare_geometries(got_g, exp_g, f"{name}[{idx}] (Shapely)")
            max_shapely_err = max(max_shapely_err, err)
            total_vertices += len(shapely.get_coordinates(got_g, include_z=bool(got_g.has_z)))

            # 属性値の一致（null・配列は zumen の仕様で geojson.property.dropped となるため除外）
            rt_props = rt_feat.get("properties") or {}
            for k, v in exp_props.items():
                if v is None or isinstance(v, list):
                    continue
                if isinstance(v, dict):
                    continue
                if rt_props.get(k) != v:
                    raise AssertionError(f"{name}[{idx}] prop {k!r}: got={rt_props.get(k)!r} exp={v!r}")
            if exp_kind != "Feature" and rt_props.get("kind") != exp_kind:
                raise AssertionError(f"{name}[{idx}]: expected kind={exp_kind!r}, got {rt_props.get('kind')!r}")

        # 3. GDAL（pyogrio）でも元ファイルと zumen 書き出しファイルの双方を読み照合する
        max_gdal_err = 0.0
        with tempfile.TemporaryDirectory(prefix="zumen-geojson-") as td:
            rt_path = pathlib.Path(td) / f"rt_{name}"
            rt_path.write_bytes(rt_bytes)
            orig_gdal = read_with_gdal(path)
            rt_gdal = read_with_gdal(rt_path)
            if len(orig_gdal) != len(rt_gdal):
                raise AssertionError(
                    f"{name}: GDAL feature count mismatch orig={len(orig_gdal)} rt={len(rt_gdal)}"
                )
            for idx, ((op, og), (rp, rg)) in enumerate(zip(orig_gdal, rt_gdal, strict=True)):
                if og is None and rg is None:
                    continue
                if og is None or rg is None:
                    raise AssertionError(f"{name}[{idx}]: GDAL null geometry mismatch")
                err = compare_geometries(rg, og, f"{name}[{idx}] (GDAL)")
                max_gdal_err = max(max_gdal_err, err)
                for k, v in op.items():
                    if rp.get(k) != v:
                        raise AssertionError(
                            f"{name}[{idx}] GDAL prop {k!r}: got={rp.get(k)!r} exp={v!r}"
                        )

        return {
            "file": name,
            "sha256": digest,
            "bytes": len(raw),
            "features": len(expected_features),
            "vertices": total_vertices,
            "open_diagnostics": open_diag_codes,
            "max_shapely_err": max_shapely_err,
            "max_gdal_err": max_gdal_err,
        }
    finally:
        z.call({"op": "close", "doc": doc})


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=pathlib.Path, required=True, help="zumen CLI の実行ファイル")
    parser.add_argument("files", nargs="*", type=pathlib.Path, help="照合する GeoJSON（省略時は samples/geojson/*.geojson）")
    args = parser.parse_args(argv)

    import pyogrio
    import shapely

    targets = args.files if args.files else sorted((ROOT / "samples" / "geojson").glob("*.geojson"))
    if not targets:
        raise SystemExit("照合対象の GeoJSON ファイルがありません")

    z = make.Zumen(args.cli)
    try:
        results = [verify_sample(z, p.resolve()) for p in targets]
    finally:
        z.close()

    summary = {
        "tools": {
            "shapely": shapely.__version__,
            "geos": shapely.geos_version_string,
            "pyogrio": pyogrio.__version__,
            "gdal": pyogrio.__gdal_version_string__,
        },
        "verified": results,
    }
    print(json.dumps(summary, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
