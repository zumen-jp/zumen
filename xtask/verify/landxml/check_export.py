"""公開 KoTIN の値・SciPy と xmllint を使い、J-LandXML の新規変換を照合する。"""
import argparse
import math
from pathlib import Path
import subprocess
import tempfile
import xml.etree.ElementTree as ET

from check_full import NS, eval_horizontal_xml, eval_at_distance, make

ROOT = Path(__file__).resolve().parents[3]
SETTINGS = {"project": "検査 & 確認", "project_phase": "詳細設計", "date": "2026-11-29", "time": "01:02:03Z"}


def call(session, op, **values):
    status, reply = session.call({"op": op, **values})
    assert status == "ok", reply
    return reply["result"]


def export(session, name, data, xmllint, schema):
    session.push(name, data)
    call(session, "open", input=name)
    options = {"doc": name, "format": "landxml", "to": "out-" + name, "landxml": SETTINGS}
    estimate = call(session, "convert_estimate", **options)["estimate"]
    result = call(session, "convert", **options)
    assert (result["hash"], result["elements"]) == (estimate["hash"], estimate["elements"])
    output = session.take(0)
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "out.xml"
        path.write_bytes(output)
        subprocess.run([xmllint, "--nonet", "--noout", path], check=True)
    if schema is not None:
        from lxml import etree
        schema.assertValid(etree.fromstring(output))
    root = ET.fromstring(output)
    assert root.find("lx:Units/lx:Metric", NS).get("pressureUnit") == "HPA"
    assert all(p.get("code") for p in root.findall(".//lx:CrossSectPnt", NS))
    assert root.find("lx:Project", NS).get("name") == SETTINGS["project"]
    assert root.find("lx:Project/lx:Feature/lx:Property[@label='projectPhase']", NS).get("value") == SETTINGS["project_phase"]
    return root, output


def values(element):
    return tuple(map(float, element.text.split()))


class Kotin:
    """KoTIN 1.0.0 の配布版に含まれる JVM の読み手を実行する。"""
    def __init__(self, home):
        import jpype as j
        lib = next(p for p in (home / "runtime").rglob("*") if p.name in ("jvm.dll", "libjvm.so", "libjvm.dylib"))
        j.startJVM(str(lib), "--enable-native-access=ALL-UNNAMED", classpath=[str(home / "app" / "*")])
        self.reader = j.JClass("dev.iskandern.kotin.landxml.LandXmlReader")
        self.source = j.JClass("dev.iskandern.kotin.io.ByteArrayInput")
        self.notation = j.JClass("dev.iskandern.kotin.landxml.StationNotation")()
        self.progress = j.JProxy("kotlin.jvm.functions.Function1", dict(invoke=lambda _: j.JClass("kotlin.Unit").INSTANCE))

    def read(self, data):
        reader = self.reader(self.source(data, 0), None, self.notation)
        return reader.read(self.progress)


def compare(cli, xmllint, schema, kotin_home):
    kotin = Kotin(kotin_home) if kotin_home else None
    session = make.Zumen(cli)
    try:
        folder = ROOT / "samples" / "landxml"
        comparisons = 0
        for kind in ["spirals", "profile", "crosssects"]:
            filename = f"kotin-{kind}.xml"
            data = (folder / filename).read_bytes()
            original = ET.fromstring(data)
            result, output = export(session, filename, data, xmllint, schema)
            if kotin:
                assert kotin.read(output).getObjects().size() > 0
            inputs = {al.get("name"): al for al in original.findall(".//lx:Alignment", NS)}
            for alignment in result.findall(".//lx:Alignment", NS):
                source = inputs[alignment.get("name")]
                if kind == "spirals" and alignment.get("name") != "Кубическая парабола":
                    segments = eval_horizontal_xml(source)
                    ends = alignment.findall("lx:CoordGeom/*/lx:End", NS)
                    assert len(segments) == len(ends)
                    for seg, end in zip(segments, ends):
                        xy = values(end)
                        assert math.dist(xy, seg["xml_end"]) < 1e-5
                        en = eval_at_distance(segments, seg["s1"])
                        assert math.dist(xy, en[:2]) < 1e-5
                        comparisons += 1
                if kind == "profile":
                    for profile in alignment.findall("lx:Profile/lx:ProfAlign", NS):
                        ref = source.find("lx:Profile/lx:ProfAlign", NS)
                        expected = [(p.tag, values(p), float(p.get("length", 0))) for p in ref]
                        actual = [(p.tag, values(p), float(p.get("length", 0))) for p in profile]
                        assert actual == expected
                        comparisons += len(actual)
                if kind == "crosssects":
                    sections = alignment.findall("lx:CrossSects/lx:CrossSect", NS)
                    for section in sections:
                        src = source.find(f".//lx:CrossSect[@sta='{section.get('sta')}']", NS)
                        assert src is not None
                        for path in ["lx:CrossSectSurf/lx:PntList2D", "lx:DesignCrossSectSurf/lx:CrossSectPnt"]:
                            parent, tag = path.split("/")
                            originals = []
                            for line in src.findall(parent, NS):
                                points = line.findall(tag, NS)
                                if all(p.get("dataFormat", "Offset Elevation") in ("Offset Elevation", "OffsetElevation") for p in points):
                                    originals.extend(values(p) for p in points)
                            actual = [values(p) for p in section.findall(path, NS)]
                            assert actual == originals, (section.attrib, path, actual, originals)
                            comparisons += len(actual)
        tin = b'<LandXML xmlns="http://www.landxml.org/schema/LandXML-1.2"><Surfaces><Surface name="T"><Definition surfType="TIN"><Pnts><P id="5">1 2 3</P><P id="18">4 5 6</P><P id="2">7 9 11</P></Pnts><Faces><F>2 5 18</F></Faces></Definition></Surface></Surfaces></LandXML>'
        out, output = export(session, "tin.xml", tin, xmllint, schema)
        vertices = {int(p.get("id")): values(p) for p in out.findall(".//lx:P", NS)}
        face = [vertices[int(i)] for i in out.find(".//lx:F", NS).text.split()]
        assert face == [(7,9,11),(1,2,3),(4,5,6)]
        if kotin:
            mesh = kotin.read(output).getMeshes().get(0)
            assert (mesh.getVertexCount(), mesh.getTriangleCount()) == (3, 1)
            xyz = list(mesh.getCoords())
            # KoTIN の表示座標は東・北・高さ、面の向きは法線が上を向くようそろえる。
            observed = {(xyz[3*i+1], xyz[3*i], xyz[3*i+2]) for i in mesh.getTriangles()}
            assert observed == set(face)
        from scipy.interpolate import LinearNDInterpolator
        xy = [(n, e) for n, e, h in face]
        interp = LinearNDInterpolator(xy, [h for n, e, h in face])
        assert math.isclose(float(interp([[4, 16/3]])[0]), 20/3)
        assert comparisons > 20
        print(f"KoTIN・SciPy 照合 {comparisons} 項目、TIN 1 面、xmllint 4 文書")
    finally:
        session.close()


def official_schema():
    """OCF の交換標準 1.8 付録をメモリで読み、ページ番号を除いた XSD を検査に使う。"""
    from io import BytesIO
    import re
    from urllib.request import urlopen
    from pypdf import PdfReader

    url = "https://ocf.or.jp/wp/wp-content/uploads/2026/07/J-LandXML_schema_v18.pdf"
    with urlopen(url) as response:
        pdf = PdfReader(BytesIO(response.read()))
    pages = [re.sub(r"(?m)^\s*\d+\s*$", "", page.extract_text()) for page in pdf.pages[116:]]
    text = "\n".join(pages)
    return text[text.index("<?xml"):text.index("</xs:schema>") + len("</xs:schema>")].encode()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", required=True)
    parser.add_argument("--xmllint", required=True)
    sources = parser.add_mutually_exclusive_group()
    sources.add_argument("--schema", type=Path, help="利用者が入手した 1.8 のサブセット XSD")
    sources.add_argument("--official-schema", action="store_true", help="OCF の PDF に掲載された 1.8 の XSD で検査する")
    parser.add_argument("--kotin", type=Path, help="KoTIN 1.0.0 の app と runtime を含む配布ディレクトリ")
    args = parser.parse_args()
    schema = official_schema() if args.official_schema else args.schema.read_bytes() if args.schema else None
    if schema is not None:
        from lxml import etree
        schema = etree.XMLSchema(etree.fromstring(schema))
    compare(args.cli, args.xmllint, schema, args.kotin)
