"""#902 の部分図と画層を独立に変えた自作 P2Z の編集前後を作る。"""

import argparse
import io
import sys
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fixtures  # noqa: E402

sys.path.insert(0, str(HERE.parent))
from make import Zumen, read  # noqa: E402


def original(part, layer, condition=""):
    # 配置だけを変えた旧サンプルのバイト列を再生成する。
    source = fixtures.p21("", split_components=False).decode("ascii")
    records = []
    sheet_item = "#48"
    if part:
        # 数学座標の部分図。作図グループの配置だけを部分図に含め、原点に等倍で置く。
        records += [
            "#201=DRAUGHTING_SUBFIGURE_REPRESENTATION('$$SXF_FM_Part',(#48,#15),#12);",
            "#202=SYMBOL_REPRESENTATION_MAP(#15,#201);",
            "#203=(ANNOTATION_SYMBOL() GEOMETRIC_REPRESENTATION_ITEM() MAPPED_ITEM(#202,#46) REPRESENTATION_ITEM(' '));",
            "#204=(ANNOTATION_OCCURRENCE() ANNOTATION_SUBFIGURE_OCCURRENCE() ANNOTATION_SYMBOL_OCCURRENCE() DRAUGHTING_ANNOTATION_OCCURRENCE() GEOMETRIC_REPRESENTATION_ITEM() REPRESENTATION_ITEM('$$SXF_FM_Part') STYLED_ITEM((#7),#203));",
        ]
        sheet_item = "#204"
    source = source.replace("(#48,#27,#122)", f"({sheet_item},#27,#122)")
    assignment = ["#23", "#27"]
    if layer:
        records += ["#205=PRESENTATION_LAYER_ASSIGNMENT('PLACEMENT',' ',(#48));",
                    "#206=PRESENTATION_LAYER_USAGE(#205,#121);"]
    else:
        assignment.append("#48")
    if part:
        assignment.append("#204")
    source = source.replace("(#23,#27,#48)", "(" + ",".join(assignment) + ")")
    source = source.replace("#124=DRAWING_DEFINITION", "\n".join(records) + "\n#124=DRAWING_DEFINITION")
    # 公開原本の単線に使われる表記を 1 条件ずつ試す。線分・SAF は同じ自作データ。
    if condition in ("name", "all"):
        source = source.replace("$$ATRF$$10$$'", "$$ATRF$$10'")
    if condition in ("reserved", "all"):
        source = source.replace("'PLACEMENT'", "'$$SXF_dummy_layer_for_subfigure'")
    if condition in ("coordinates", "all"):
        source = source.replace("$$SXF_FM_Part", "$$SXF_FG_Part")
    output = io.BytesIO()
    with zipfile.ZipFile(output, "w") as z:
        for name, data in [("DRAWING.P21", source.encode("ascii")), ("DRAWING.SAF", fixtures.saf("DRAWING.P21"))]:
            entry = zipfile.ZipInfo(name)
            z.writestr(entry, data)
    return output.getvalue()


def run(cli, out, controls):
    session = Zumen(cli)
    try:
        cases = [(label, part, layer, "") for label, part, layer in [
            ("hierarchy", True, False), ("layer", False, True), ("both", True, True)]]
        if controls:
            cases += [(key, True, True, key) for key in ("name", "reserved", "coordinates", "all")]
        for label, part, layer, condition in cases:
            before = original(part, layer, condition)
            name = label + ".p2z"
            (out / name).write_bytes(before)
            unpacked = out / label
            unpacked.mkdir()
            with zipfile.ZipFile(io.BytesIO(before)) as archive:
                for member in ("DRAWING.P21", "DRAWING.SAF"):
                    (unpacked / member).write_bytes(archive.read(member))
            session.push(name, before)
            status, response = session.call({"op": "open", "input": name})
            assert status == "ok", response
            entities = read(session, name)["entities"]
            circle, = [e for e in entities if e["kind"] == "circle"]
            status, response = session.call({"op": "apply", "doc": name, "edits": [
                {"kind": "transform", "id": circle["id"], "hash": circle["hash"], "matrix": [1, 0, 5, 0, 1, -3]}]})
            assert status == "ok", response
            (out / (label + "-edited.p2z")).write_bytes(session.take(response["blobs"][0]["id"]))
    finally:
        session.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--controls", action="store_true", help="公開原本と異なる 3 つの表記の対照も作る")
    args = parser.parse_args()
    if args.out.resolve().is_relative_to(HERE.parents[2]) or args.out.exists():
        parser.error("リポジトリの外の新しいディレクトリを指定してください")
    args.out.mkdir(parents=True)
    run(args.cli.resolve(), args.out, args.controls)
