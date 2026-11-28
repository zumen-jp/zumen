"""IFC の新規作成（create+building_apply）・変換（convert）・IFC4X3 書き出しを IfcOpenShell と FreeCAD で照合する。"""

import argparse
import hashlib
import importlib.metadata
import importlib.util
import json
import math
import os
from pathlib import Path
import platform
import subprocess
import sys
import tomllib

import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.util.element
import ifcopenshell.util.placement
import ifcopenshell.util.shape
import ifcopenshell.validate

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
PINS = {"ifcopenshell": "0.9.0.post1", "pytest": "9.2.0"}

HEADER = {
    "name": "converted.ifc",
    "time_stamp": "2026-11-28T00:00:00",
    "author": ["Person"],
    "organization": ["Organization"],
    "originating_system": "zumen",
}
OWNER = {
    "person": "Person",
    "organization": "Organization",
    "developer": "zumen",
    "application": "zumen",
    "version": "0.4.0",
    "identifier": "zumen",
    "created": 1764288000,
}

# 新規作成 2 階建て（author.py）の設計寸法から一意に定まる期待値（全 3 版共通）
EXPECTED_AUTHOR = {
    "built": {
        "geom_ok": 16,
        "total_vol_m3": 34.5565,
        "vols": {
            "B2012": 1.08,
            "C2011": 0.448,
            "D2021": 0.0945,
            "S2010": 4.8,
            "W2000": 2.982,
            "W3000": 3.072,
            "WIN3021": 0.072,
        },
        "z_mm": {
            "0000000000000000001002": 3000.0,
            "0000000000000000002000": 0.0,
            "0000000000000000003000": 3000.0,
            "0000000000000000003021": 3900.0,
        },
        "fc_named": {
            "W2000": {"zMm": [0.0, 2800.0], "xyMm": [6000.0, 200.0]},
            "W3000": {"zMm": [3000.0, 5800.0], "xyMm": [6000.0, 200.0]},
            "WIN3021": {"zMm": [3900.0, 5100.0], "xyMm": [1200.0, 50.0]},
            "D2021": {"zMm": [0.0, 2100.0], "xyMm": [900.0, 50.0]},
        },
    },
    "changed": {
        "geom_ok": 16,
        "total_vol_m3": 36.3383,
        "vols": {
            "B2012": 1.08,
            "C2011": 0.448,
            "D2021": 0.1276,
            "S2010": 4.8,
            "W2000": 4.7547,
            "W3000": 3.04,
            "WIN3021": 0.08,
        },
        "z_mm": {
            "0000000000000000001002": 3200.0,
            "0000000000000000002000": 0.0,
            "0000000000000000003000": 3200.0,
            "0000000000000000003021": 4200.0,
        },
        "fc_named": {
            "W2000": {"zMm": [0.0, 3000.0], "xyMm": [6500.0, 270.0]},
            "W3000": {"zMm": [3200.0, 6000.0], "xyMm": [6000.0, 200.0]},
            "WIN3021": {"zMm": [4200.0, 5200.0], "xyMm": [1600.0, 50.0]},
            "D2021": {"zMm": [0.0, 2100.0], "xyMm": [900.0, 67.5]},
        },
    },
}

CONVERT_SPECS = [
    ("authored_ifc4", None, ["ifc2x3", "ifc4", "ifc4x3"], 16, 0),
    ("gni_model9", "ifc/gni/model_9.ifc", ["ifc2x3", "ifc4x3"], 80, 0),
    ("text2bim", "ifc/text2bim/sample_model.ifc", ["ifc4", "ifc4x3"], 19, 6),
    ("stbridge_hoaryfox", "stbridge/hoaryfox-sample-building.stb", ["ifc2x3", "ifc4", "ifc4x3"], 32, 0),
]


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def sha(data):
    return hashlib.sha256(data).hexdigest()


def json_bytes(value):
    return (
        json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True, allow_nan=False) + "\n"
    ).encode("utf-8")


def write_json(path, value):
    path.write_bytes(json_bytes(value))


def output_folder(path):
    path = path.resolve()
    if path.exists() or any((parent / ".git").exists() for parent in [path, *path.parents]):
        raise ValueError("output.must_be_new_and_outside_git")
    path.mkdir(parents=True)
    return path


def inspect_ifc_with_ifcopenshell(ifc_path):
    """IfcOpenShell 0.9.0.post1 でスキーマ・EXPRESS 規則・配置・OCCT 形状・属性・プロパティ・数量・材料を観測する。"""
    model = ifcopenshell.open(str(ifc_path))
    logger = ifcopenshell.validate.json_logger()
    ifcopenshell.validate.validate(model, logger, express_rules=True)
    val_errors = sum(1 for row in logger.statements if row.get("level") == "error")
    val_warnings = sum(1 for row in logger.statements if row.get("level") != "error")

    settings = ifcopenshell.geom.settings()
    geom_ok = 0
    geom_fail = 0
    vols = {}
    z_mm = {}
    psets_by_name = {}
    materials = set()

    for mat in model.by_type("IfcMaterial"):
        if mat.Name:
            materials.add(mat.Name)

    for prod in model.by_type("IfcProduct"):
        if prod.ObjectPlacement:
            mat4 = ifcopenshell.util.placement.get_local_placement(prod.ObjectPlacement)
            z_mm[prod.GlobalId] = round(float(mat4[2][3]), 3)
        if prod.Name in ("W2000", "W3000"):
            psets = ifcopenshell.util.element.get_psets(prod)
            psets_by_name[prod.Name] = {
                s: {k: v for k, v in g.items() if k != "id"} for s, g in psets.items()
            }
        if prod.Representation and not prod.is_a("IfcOpeningElement") and not prod.is_a("IfcGrid"):
            try:
                shape = ifcopenshell.geom.create_shape(settings, prod)
                vol = float(ifcopenshell.util.shape.get_volume(shape.geometry))
                if prod.Name:
                    vols[prod.Name] = round(vol, 4)
                geom_ok += 1
            except Exception:
                geom_fail += 1

    return {
        "schema": model.schema,
        "validationErrors": val_errors,
        "validationWarnings": val_warnings,
        "geomOk": geom_ok,
        "geomFail": geom_fail,
        "vols": vols,
        "zMm": z_mm,
        "psets": psets_by_name,
        "materials": sorted(materials),
    }


def check_author_observation(obs, stage, *, require_extra_props=False):
    exp = EXPECTED_AUTHOR[stage]
    errs = []
    if obs["validationErrors"] != 0:
        errs.append("validation_errors")
    if obs["validationWarnings"] != 0:
        errs.append("validation_warnings")
    if obs["geomOk"] != exp["geom_ok"] or obs["geomFail"] != 0:
        errs.append("geom_count")
    for name, wanted_vol in exp["vols"].items():
        actual = obs["vols"].get(name)
        if actual is None or not math.isclose(actual, wanted_vol, rel_tol=0.0, abs_tol=1e-3):
            errs.append(f"vol:{name}")
    for gid, wanted_z in exp["z_mm"].items():
        actual = obs["zMm"].get(gid)
        if actual is None or not math.isclose(actual, wanted_z, rel_tol=0.0, abs_tol=1e-2):
            errs.append(f"z:{gid}")
    for mat in ("Concrete", "Insulation", "Steel"):
        if mat not in obs["materials"]:
            errs.append(f"material:{mat}")
    if require_extra_props:
        w_psets = obs["psets"].get("W2000", {})
        if w_psets.get("Pset_WallCommon", {}).get("IsExternal") is not True:
            errs.append("prop:IsExternal")
        if w_psets.get("Zumen_Verify", {}).get("Code") != "W-01":
            errs.append("prop:Code")
        qto = w_psets.get("Qto_WallBaseQuantities", {})
        if qto.get("Length") is None or not math.isclose(float(qto["Length"]), 6500.0, abs_tol=1e-2):
            errs.append("qto:Length")
    return errs


def check_convert_observation(obs, expected_schema, expected_geom_ok, expected_geom_fail):
    errs = []
    if obs["schema"] != expected_schema:
        errs.append("schema")
    if obs["validationErrors"] != 0:
        errs.append("validation_errors")
    if obs["validationWarnings"] != 0:
        errs.append("validation_warnings")
    if obs["geomOk"] != expected_geom_ok or obs["geomFail"] != expected_geom_fail:
        errs.append("geom_count")
    return errs


def check_freecad_author(fc_case, stage):
    exp = EXPECTED_AUTHOR[stage]
    errs = []
    if fc_case["totalSolids"] != exp["geom_ok"]:
        errs.append("fc_solids")
    if not math.isclose(fc_case["totalVolumeM3"], exp["total_vol_m3"], rel_tol=0.0, abs_tol=1e-3):
        errs.append("fc_total_volume")
    if fc_case.get("expandedObjects") != 22:
        errs.append("fc_expanded_objects")
    named = fc_case.get("named", {})
    for label, want in exp["fc_named"].items():
        got = named.get(label)
        if not got or got.get("zMm") != want["zMm"] or got.get("xyMm") != want["xyMm"]:
            errs.append(f"fc_named:{label}")
    if fc_case.get("exportedBytes", 0) <= 0:
        errs.append("fc_export_empty")
    return errs


def check_freecad_convert_parity(group_cases):
    """同じ元モデルを異なる版（IFC2X3 / IFC4 / IFC4X3）へ変換したとき、FreeCAD 上の立体数・面数・体積・寸法が一致すること。"""
    errs = []
    if not group_cases:
        return ["fc_empty_group"]
    ref = group_cases[0]
    if ref["totalSolids"] <= 0 or ref["totalFaces"] <= 0 or ref["totalVolumeM3"] <= 0:
        errs.append(f"fc_empty_geometry:{ref['id']}")
    for other in group_cases[1:]:
        for field in ("totalSolids", "totalFaces", "dimsMm"):
            if other[field] != ref[field]:
                errs.append(f"fc_parity:{other['id']}:{field}")
        if not math.isclose(other["totalVolumeM3"], ref["totalVolumeM3"], abs_tol=1e-3):
            errs.append(f"fc_parity:{other['id']}:totalVolumeM3")
    return errs


def run(exe, output, freecad_exe, summary):
    versions = {name: importlib.metadata.version(name) for name in PINS}
    if versions != PINS:
        raise ValueError("tool.version")
    summary["externalTools"] = versions

    ledger = tomllib.loads((ROOT / "samples/ledger.toml").read_text(encoding="utf-8"))
    by_path = {item["path"]: item for item in ledger["samples"]}

    # 1. 新規作成 2 階建て 3 版（built / changed）を author.py で生成
    summary["stage"] = "author_make"
    author_kit = output / "author-kit"
    made = subprocess.run(
        [sys.executable, "-I", str(HERE.parent / "author.py"), "make", str(exe), str(author_kit)],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        timeout=180,
        check=False,
    )
    if made.returncode != 0:
        raise ValueError("author.make_failed")

    # 2. changed.ifc へプロパティ・数量を追加した版も 3 版すべて生成し、属性・プロパティ・数量を照合する
    transport = load("verify_make", ROOT / "xtask/verify/make.py")
    z = transport.Zumen(exe)
    author_results = []
    convert_results = []
    fc_plan_cases = []

    try:
        summary["stage"] = "author_check"
        for ver, expected_schema in (("ifc2x3", "IFC2X3"), ("ifc4", "IFC4"), ("ifc4x3", "IFC4X3")):
            for stage in ("built", "changed"):
                ifc_path = author_kit / ver / f"{stage}.ifc"
                obs = inspect_ifc_with_ifcopenshell(ifc_path)
                errs = check_author_observation(obs, stage)
                if obs["schema"] != expected_schema:
                    errs.append("schema")
                author_results.append(
                    {
                        "case": f"author-{ver}-{stage}",
                        "schema": obs["schema"],
                        "matched": not errs,
                        "errors": errs,
                        "validationErrors": obs["validationErrors"],
                        "validationWarnings": obs["validationWarnings"],
                        "geomOk": obs["geomOk"],
                    }
                )
                fc_plan_cases.append(
                    {
                        "id": f"author_{ver}_{stage}",
                        "group": f"author_{stage}",
                        "ver": ver,
                        "stage": stage,
                        "path": str(ifc_path),
                        "expand": True,
                        "export_to": f"fc-export-{ver}-{stage}.ifc",
                    }
                )

            # changed.ifc にプロパティ・数量を追加した 3 版検証
            changed_path = author_kit / ver / "changed.ifc"
            in_name = f"prop_{ver}.ifc"
            z.push(in_name, changed_path.read_bytes())
            st, opened = z.call({"op": "open", "input": in_name})
            if st != "ok":
                raise ValueError(f"open.failed:{in_name}")
            st_b, bldg = z.call({"op": "building", "doc": in_name})
            if st_b != "ok":
                raise ValueError(f"building.failed:{in_name}")
            st_e, elems = z.call(
                {"op": "building_elements", "doc": in_name, "components": ["identity"], "limit": 100}
            )
            if st_e != "ok":
                raise ValueError(f"elements.failed:{in_name}")
            w2000 = next(
                e for e in elems["result"]["elements"] if e["id"] == "0000000000000000002000"
            )
            st_a, applied = z.call(
                {
                    "op": "building_apply",
                    "doc": in_name,
                    "hash": bldg["result"]["hash"],
                    "edits": [
                        {
                            "kind": "property",
                            "id": w2000["id"],
                            "hash": w2000["hash"],
                            "set": "Pset_WallCommon",
                            "name": "IsExternal",
                            "value": {"kind": "boolean", "type_name": "IfcBoolean", "boolean": True},
                        },
                        {
                            "kind": "property",
                            "id": w2000["id"],
                            "hash": w2000["hash"],
                            "set": "Zumen_Verify",
                            "name": "Code",
                            "value": {"kind": "text", "type_name": "IfcLabel", "text": "W-01"},
                        },
                        {
                            "kind": "quantity",
                            "id": w2000["id"],
                            "hash": w2000["hash"],
                            "set": "Qto_WallBaseQuantities",
                            "name": "Length",
                            "quantity": "length",
                            "value": 6500.0,
                        },
                    ],
                }
            )
            if st_a != "ok":
                raise ValueError(f"apply_props.failed:{ver}")
            blob_id = next(b["id"] for b in applied["blobs"] if b["kind"] == "file")
            prop_path = output / f"author-{ver}-changed-props.ifc"
            prop_path.write_bytes(z.take(blob_id))
            obs_p = inspect_ifc_with_ifcopenshell(prop_path)
            errs_p = check_author_observation(obs_p, "changed", require_extra_props=True)
            if obs_p["schema"] != expected_schema:
                errs_p.append("schema")
            author_results.append(
                {
                    "case": f"author-{ver}-changed-props-qto",
                    "schema": obs_p["schema"],
                    "matched": not errs_p,
                    "errors": errs_p,
                    "validationErrors": obs_p["validationErrors"],
                    "validationWarnings": obs_p["validationWarnings"],
                    "geomOk": obs_p["geomOk"],
                }
            )

        # 3. convert 照合（新規作成 IFC4 / 公開 IFC4 / 公開 IFC2X3 / 公開 ST-Bridge → IFC2X3/IFC4/IFC4X3）
        summary["stage"] = "convert_check"
        conv_dir = output / "convert"
        conv_dir.mkdir()
        schema_map = {"ifc2x3": "IFC2X3", "ifc4": "IFC4", "ifc4x3": "IFC4X3"}
        for src_id, sample_rel, targets, exp_ok, exp_fail in CONVERT_SPECS:
            if sample_rel is None:
                src_bytes = (author_kit / "ifc4/built.ifc").read_bytes()
                in_name = "src_authored_ifc4.ifc"
            else:
                entry = by_path[sample_rel]
                src_bytes = (ROOT / "samples" / sample_rel).read_bytes()
                if len(src_bytes) != entry["bytes"] or sha(src_bytes) != entry["sha256"]:
                    raise ValueError(f"sample.hash_mismatch:{sample_rel}")
                ext = Path(sample_rel).suffix
                in_name = f"src_{src_id}{ext}"
            z.push(in_name, src_bytes)
            st, _ = z.call({"op": "open", "input": in_name})
            if st != "ok":
                raise ValueError(f"convert.open_failed:{src_id}")

            for target in targets:
                out_name = f"{src_id}_to_{target}.ifc"
                ifc_opt = {"version": target, "header": HEADER, "namespace": "verify956"}
                if target == "ifc2x3":
                    ifc_opt["owner"] = OWNER
                req = {
                    "op": "convert",
                    "doc": in_name,
                    "format": "ifc",
                    "to": out_name,
                    "ifc": ifc_opt,
                }
                st_c, resp_c = z.call(req)
                if st_c != "ok":
                    raise ValueError(f"convert.failed:{out_name}")
                data = z.take(next(b["id"] for b in resp_c["blobs"] if b["kind"] == "file"))
                repeat_equal = None
                if src_id == "authored_ifc4" and target == "ifc4x3":
                    req2 = {**req, "to": out_name + ".2"}
                    st_c2, resp_c2 = z.call(req2)
                    data2 = (
                        z.take(next(b["id"] for b in resp_c2["blobs"] if b["kind"] == "file"))
                        if st_c2 == "ok"
                        else b""
                    )
                    repeat_equal = data == data2
                out_path = conv_dir / out_name
                out_path.write_bytes(data)
                obs = inspect_ifc_with_ifcopenshell(out_path)
                errs = check_convert_observation(obs, schema_map[target], exp_ok, exp_fail)
                if repeat_equal is False:
                    errs.append("nondeterministic")
                convert_results.append(
                    {
                        "case": out_name,
                        "source": src_id,
                        "target": target,
                        "schema": obs["schema"],
                        "matched": not errs,
                        "errors": errs,
                        "validationErrors": obs["validationErrors"],
                        "validationWarnings": obs["validationWarnings"],
                        "geomOk": obs["geomOk"],
                        "geomFail": obs["geomFail"],
                        "repeatedEqual": repeat_equal,
                    }
                )
                fc_plan_cases.append(
                    {
                        "id": f"conv_{src_id}_{target}",
                        "group": f"conv_{src_id}",
                        "path": str(out_path),
                        "expand": False,
                    }
                )
    finally:
        z.close()
    if z.child.returncode != 0:
        raise ValueError("cli.exit")

    # 4. FreeCAD 1.1.x 実機照合（指定されたとき）
    freecad_summary = {"executed": False}
    if freecad_exe is not None:
        summary["stage"] = "freecad_check"
        fc_dir = output / "freecad"
        fc_dir.mkdir()
        fc_plan = fc_dir / "plan.json"
        fc_out = fc_dir / "results.json"
        write_json(fc_plan, {"cases": fc_plan_cases})
        fc_env = dict(os.environ)
        fc_env["ZUMEN_FC_RUN"] = "1"
        fc_env["ZUMEN_FC_PLAN"] = str(fc_plan)
        fc_env["ZUMEN_FC_OUT"] = str(fc_out)
        proc = subprocess.run(
            [str(freecad_exe), str(HERE / "freecad_check.py")],
            env=fc_env,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            timeout=240,
            check=False,
        )
        if proc.returncode != 0 or not fc_out.exists():
            raise ValueError("freecad.failed")
        fc_data = json.loads(fc_out.read_bytes())
        if fc_data.get("complete") is not True:
            raise ValueError("freecad.incomplete")

        fc_by_id = {c["id"]: c for c in fc_data["cases"]}
        fc_errors = []
        observe_results = []
        for entry in fc_plan_cases:
            if entry.get("expand"):
                cid = entry["id"]
                errs = check_freecad_author(fc_by_id[cid], entry["stage"])
                if errs:
                    fc_errors.extend(f"{cid}:{e}" for e in errs)
                # FreeCAD 再書き出しを author.py observe で往復照合する
                exp_file = fc_dir / entry["export_to"]
                obs_proc = subprocess.run(
                    [
                        sys.executable,
                        "-I",
                        str(HERE.parent / "author.py"),
                        "observe",
                        str(exe),
                        str(author_kit),
                        entry["ver"],
                        entry["stage"],
                        str(exp_file),
                    ],
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                    timeout=120,
                    check=False,
                )
                observe_ok = obs_proc.returncode == 0
                if not observe_ok:
                    fc_errors.append(f"{cid}:observe_mismatch")
                observe_results.append(
                    {"case": cid, "observePassed": observe_ok, "exportedBytes": fc_by_id[cid].get("exportedBytes")}
                )

        # convert 結果の各グループで、版間の FreeCAD 形状一致を検査
        for src_id, _, targets, _, _ in CONVERT_SPECS:
            group = [fc_by_id[f"conv_{src_id}_{t}"] for t in targets]
            p_errs = check_freecad_convert_parity(group)
            fc_errors.extend(p_errs)

        freecad_summary = {
            "executed": True,
            "freecadVersion": fc_data["freecadVersion"],
            "freecadRevision": fc_data["freecadRevision"],
            "bundledIfcOpenShell": fc_data["bundledIfcOpenShell"],
            "casesChecked": len(fc_data["cases"]),
            "observeRoundtrips": observe_results,
            "matched": not fc_errors,
            "errors": fc_errors,
        }

    summary["authorCases"] = author_results
    summary["convertCases"] = convert_results
    summary["freecad"] = freecad_summary
    summary["matched"] = (
        all(c["matched"] for c in author_results)
        and all(c["matched"] for c in convert_results)
        and (freecad_summary.get("matched", True) if freecad_summary["executed"] else True)
    )
    summary["complete"] = len(author_results) == 9 and len(convert_results) == 10
    summary["stage"] = "complete"
    return 0 if summary["matched"] and summary["complete"] else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--freecad", type=Path, default=None)
    args = parser.parse_args()
    exe = args.cli.resolve(strict=True)
    fc = args.freecad.resolve(strict=True) if args.freecad else None
    output = output_folder(args.out)
    summary = {
        "complete": False,
        "matched": False,
        "python": platform.python_version(),
        "os": platform.system(),
    }
    try:
        code = run(exe, output, fc, summary)
    except Exception as error:
        summary["errorType"] = type(error).__name__
        summary["errorDetail"] = str(error)
        code = 2
    finally:
        write_json(output / "results.json", summary)
    print(
        json.dumps(
            {
                "complete": summary["complete"],
                "matched": summary["matched"],
                "authorCases": len(summary.get("authorCases", [])),
                "convertCases": len(summary.get("convertCases", [])),
                "freecadExecuted": summary.get("freecad", {}).get("executed", False),
                "freecadMatched": summary.get("freecad", {}).get("matched", None),
            }
        )
    )
    return code


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    try:
        raise SystemExit(main())
    except Exception as error:
        print(json.dumps({"complete": False, "errorType": type(error).__name__}))
        raise SystemExit(2) from None
