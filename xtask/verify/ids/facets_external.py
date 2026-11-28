"""別に入れた IfcTester の公開 API だけを使い、全 facet・3 版の照合結果を記録する。

外部実装のソースや XSD は読まない。例外の本文・スタックも出力しない。
"""

import importlib.metadata
import json
from pathlib import Path
import sys


def write_json(path, value):
    path.write_text(
        json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
        newline="\n",
    )


def run(output):
    versions = {}
    for line in Path(__file__).with_name("requirements.txt").read_text(encoding="utf-8").splitlines():
        name, wanted = line.split("==")
        versions[name] = importlib.metadata.version(name)
        if versions[name] != wanted:
            raise ValueError("tool.version")

    # 公開 API だけを使う（報告書・BCF モジュールは呼ばない）。
    # https://docs.ifcopenshell.org/ifctester.html
    # https://docs.ifcopenshell.org/autoapi/ifctester/ids/index.html
    import ifcopenshell
    from ifctester import ids

    plan = json.loads((output / "plan.json").read_bytes())
    results = {}
    for case in plan["cases"]:
        case_id = case["id"]
        ifc_path = output / case["ifc"]
        ids_path = output / case["ids"]
        ifc_bytes = ifc_path.read_bytes()
        # IfcOpenShell 0.9.0 は FILE_SCHEMA(('IFC4X3')) ではなく IFC4X3_ADD2 として開く必要がある場合がある。
        if b"FILE_SCHEMA(('IFC4X3'))" in ifc_bytes:
            text = ifc_bytes.replace(
                b"FILE_SCHEMA(('IFC4X3'))",
                b"FILE_SCHEMA(('IFC4X3_ADD2'))",
            ).decode("utf-8", "replace")
            model = ifcopenshell.file.from_string(text)
        else:
            model = ifcopenshell.open(str(ifc_path))
        document = ids.open(str(ids_path))
        document.validate(model)
        specs = []
        for item in document.specifications:
            if type(item.status) is not bool:
                raise ValueError("ids.status")
            specs.append(
                {
                    "name": item.name,
                    "status": "passed" if item.status else "failed",
                    "applicable": sorted(e.GlobalId for e in item.applicable_entities),
                    "failed": sorted(e.GlobalId for e in item.failed_entities),
                }
            )
        results[case_id] = {"schema": model.schema, "specifications": specs}

    write_json(output / "external-results.json", results)
    write_json(output / "external-tools.json", {"versions": versions, "complete": True})


if __name__ == "__main__":
    output = Path(sys.argv[1]).resolve(strict=True)
    try:
        run(output)
    except Exception as error:
        write_json(
            output / "external-error.json",
            {"errorType": type(error).__name__, "complete": False},
        )
        raise SystemExit(2) from None
