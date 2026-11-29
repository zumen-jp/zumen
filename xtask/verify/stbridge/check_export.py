"""公開・合成の 4 入力を convert し、STBDotNet と任意の公式 XSD・STB-DiffChecker で読み直す。"""

import argparse
import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE.parent))
from make import Zumen  # noqa: E402


def call(session, **request):
    status, reply = session.call(request)
    assert status == "ok", (request["op"], reply)
    return reply


def rows_by_id(rows, key):
    result = {row[key]: row for row in rows}
    assert len(result) == len(rows)
    return result


def compare_reference(reference, output):
    # 軸内の節点列も比較する。部材等の配列は ID、鋼材規格は名前で照合する。
    assert reference["axes"] == output["axes"]
    for field in ("nodes", "stories"):
        assert rows_by_id(reference[field], "id") == rows_by_id(output[field], "id"), field
    for field in ("members", "sections", "steels"):
        key = "name" if field == "steels" else "id"
        group = lambda doc: {kind: rows_by_id(items, key) for kind, items in doc[field].items()}
        assert group(reference) == group(output), field


def run(session, directory, schema, diffchecker):
    dll = HERE / "bin/Release/net10.0/DumpStb.dll"
    subprocess.run(["dotnet", "build", str(HERE), "-c", "Release"], check=True)
    public = ROOT / "samples/stbridge"
    fixtures = ROOT / "crates/zumen-stbridge/tests/fixtures"
    samples = [(public / "hoaryfox-sample-building.stb", 307),
               (public / "stb-diffchecker-mini210-a.stb", 1),
               (fixtures / "frame-2.1.stb", 9), (fixtures / "wall-2.0.stb", 4)]
    def export(doc, count, output):
        settings = dict(doc=doc, to=output.name, format="stbridge")
        preview = call(session, op="convert_estimate", limit=3, **settings)
        converted = call(session, op="convert", **settings)
        assert preview["blobs"] == []
        assert preview["result"]["estimate"]["hash"] == converted["result"]["hash"]
        assert preview["result"]["estimate"]["elements"] == converted["result"]["elements"] == count
        output.write_bytes(session.take(converted["blobs"][0]["id"]))
        dump = directory / (output.stem + ".json")
        check = ["dotnet", str(dll), str(output), str(dump), str(schema or "-")]
        if diffchecker:
            check.append(str(diffchecker))
        subprocess.run(check, check=True)
        result = json.loads(dump.read_bytes())
        assert result["version"] == "2.0.2"
        assert sum(map(len, result["members"].values())) == count
        return result

    for source, count in samples:
        session.push(source.name, source.read_bytes())
        call(session, op="open", input=source.name)
        result = export(source.name, count, directory / ("new-" + source.name))
        if source == samples[0][0]:
            reference = directory / "source.json"
            subprocess.run(["dotnet", str(dll), str(source), str(reference)], check=True)
            compare_reference(json.loads(reference.read_bytes()), result)
        print(f"{source.name}: {count} 部材")

    # 直線の IFC 柱から、材軸と未定義断面を持つ有効な 2.0.2 を書けることも確かめる。
    call(session, op="convert", doc="frame-2.1.stb", to="frame.ifc", format="ifc", ifc={"version": "ifc4"})
    model = export("frame.ifc", 4, directory / "ifc-frame.stb")
    assert len(model["nodes"]) == 8
    section, = model["sections"]["StbSecUndefined"]
    assert all(c["id_section"] == section["id"] for c in model["members"]["StbColumn"])
    print("IFC4: 4 部材")



def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    parser.add_argument("--schema", type=Path, help="配布元の 2.0.2 の XML Schema")
    parser.add_argument("--diffchecker", type=Path, help="STB-DiffChecker の STBridge202.dll")
    args = parser.parse_args()
    session = Zumen(args.cli.resolve())
    try:
        with TemporaryDirectory() as temp:
            run(session, Path(temp), args.schema, args.diffchecker)
    finally:
        session.close()


if __name__ == "__main__":
    main()
