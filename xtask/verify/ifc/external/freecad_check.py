"""FreeCAD 1.1.x の Native IFC 公開 API だけで IFC を開き、階層・配置・OCCT 形状と再保存を観測する。

FreeCAD のソースコードは読まず、公開 API（FreeCAD / nativeifc.ifc_import / nativeifc.ifc_tools）のみを呼ぶ。
"""

import json
import os
from pathlib import Path
import sys


def write_json(path, value):
    path.write_text(
        json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
        newline="\n",
    )


def observe_file(ifc_import, ifc_tools, FreeCAD, entry, out_dir):
    ifc_path = Path(entry["path"])
    case_id = entry["id"]
    expand = bool(entry.get("expand", False))
    export_to = entry.get("export_to")

    # strategy=0: プロジェクト全体の OCCT 立体数・総体積・外形寸法（扉・窓の重複合算を避ける）
    doc0 = ifc_import.insert(
        str(ifc_path), f"s0_{case_id}", strategy=0, shapemode=0, switchwb=False, silent=True
    )
    try:
        proj0 = doc0.Objects[0]
        sh0 = proj0.Shape
        has_shape = sh0 is not None and not sh0.isNull()
        total_solids = len(sh0.Solids) if has_shape else 0
        total_faces = len(sh0.Faces) if has_shape else 0
        total_vol_m3 = round(float(sh0.Volume) / 1e9, 4) if has_shape else 0.0
        bb0 = sh0.BoundBox if has_shape else None
        dims_mm = (
            [round(float(bb0.XLength), 1), round(float(bb0.YLength), 1), round(float(bb0.ZLength), 1)]
            if bb0 is not None
            else None
        )
    finally:
        FreeCAD.closeDocument(doc0.Name)

    record = {
        "id": case_id,
        "totalSolids": total_solids,
        "totalFaces": total_faces,
        "totalVolumeM3": total_vol_m3,
        "dimsMm": dims_mm,
    }

    if expand:
        doc2 = ifc_import.insert(
            str(ifc_path), f"s2_{case_id}", strategy=2, shapemode=0, switchwb=False, silent=True
        )
        try:
            classes = {}
            named = {}
            for obj in doc2.Objects:
                cls = getattr(obj, "Class", "") or obj.TypeId
                classes[cls] = classes.get(cls, 0) + 1
                if obj.Label in ("W2000", "W3000", "S2010", "C2011", "B2012", "D2021", "WIN3021"):
                    sh = getattr(obj, "Shape", None)
                    bb = sh.BoundBox if sh is not None and not sh.isNull() else None
                    named[obj.Label] = {
                        "class": cls,
                        "globalId": getattr(obj, "GlobalId", None),
                        "zMm": [round(float(bb.ZMin), 1), round(float(bb.ZMax), 1)] if bb else None,
                        "xyMm": [round(float(bb.XLength), 1), round(float(bb.YLength), 1)] if bb else None,
                    }
                elif obj.Label in ("1F", "2F"):
                    named[obj.Label] = {
                        "class": cls,
                        "globalId": getattr(obj, "GlobalId", None),
                    }
            record["expandedObjects"] = len(doc2.Objects)
            record["classes"] = classes
            record["named"] = named
            if export_to:
                exp_path = out_dir / export_to
                ifc_tools.save_ifc(doc2.Objects[0], str(exp_path))
                record["exportedBytes"] = exp_path.stat().st_size if exp_path.exists() else 0
        finally:
            FreeCAD.closeDocument(doc2.Name)

    return record


def main():
    plan_path = Path(os.environ["ZUMEN_FC_PLAN"]).resolve(strict=True)
    out_path = Path(os.environ["ZUMEN_FC_OUT"]).resolve()
    plan = json.loads(plan_path.read_bytes())

    import FreeCAD
    import ifcopenshell
    import nativeifc.ifc_import as ifc_import
    import nativeifc.ifc_tools as ifc_tools

    out_dir = out_path.parent
    cases = [
        observe_file(ifc_import, ifc_tools, FreeCAD, entry, out_dir)
        for entry in plan["cases"]
    ]
    write_json(
        out_path,
        {
            "complete": True,
            "freecadVersion": ".".join(FreeCAD.Version()[:3]),
            "freecadRevision": FreeCAD.Version()[3],
            "bundledIfcOpenShell": ifcopenshell.version,
            "cases": cases,
        },
    )


# FreeCADCmd はスクリプトをモジュール名（__main__ 以外）で実行するため、明示フラグでも起動する。
if __name__ == "__main__" or os.environ.get("ZUMEN_FC_RUN") == "1":
    try:
        main()
    except Exception as error:
        out_env = os.environ.get("ZUMEN_FC_OUT")
        if out_env:
            write_json(
                Path(out_env).resolve(),
                {"complete": False, "errorType": type(error).__name__},
            )
        raise SystemExit(2) from None
