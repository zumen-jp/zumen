"""IDS 全 6 facet・各種制限・3 版（IFC2X3/IFC4/IFC4X3_ADD2）と公開 IDS サンプルを IfcTester と照合する。"""

import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import platform
import subprocess
import sys
import threading
import tomllib
import urllib.request

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent

PUBLIC_CASES = [
    (
        "public-wall-fire-rating-model9",
        "ifc/gni/model_9.ifc",
        "ids/ifc-ids-mcp-wall-fire-rating.ids",
        "IFC4",
    ),
    (
        "public-wall-fire-rating-model125",
        "ifc/gni/model_125.ifc",
        "ids/ifc-ids-mcp-wall-fire-rating.ids",
        "IFC4",
    ),
    (
        "public-bsdd-fruitvegs-wood-office",
        "ifc/rinya/wood-office-architecture.ifc",
        "ids/bsdd-fruitvegs.ids",
        "IFC4X3_ADD2",
    ),
    (
        "public-audit-partof-model9",
        "ifc/gni/model_9.ifc",
        "ids/ids-audit-partof-voids-fills.ids",
        "IFC4",
    ),
]

W100 = "0000000000000000000100"
W101 = "0000000000000000000101"
W102 = "0000000000000000000102"
D111 = "0000000000000000000111"

# 仕様上の解釈差（IDS 1.0 仕様準拠の zumen と IfcTester 0.9.0 の実装差）および
# 建物モデルの未保持項目による保守的 unknown を、要素単位で明示して照合する。
KNOWN_DIFFS = {
    # IDS 1.0 units.md は属性の寸法も SI（m）比較。zumen は 2100 mm → 2.1 m に換算して合格、
    # IfcTester 0.9.0 はプロジェクト単位の生値（2100.0）と比較するため不一致になる。
    "attr-door-height-mm-si": {
        "kind": "spec_vs_ifctester_attr_unit",
        "core_status": "passed",
        "core_failed": [],
        "core_unknown": [],
        "external_status": "failed",
        "external_failed": [D111],
    },
    # IDS 1.0 units.md の IFCMASSMEASURE は kg。zumen は W100 の KILO GRAM 500 → 500 kg で合格、
    # IfcTester 0.9.0 は g 基準に 1000 倍する実装のため 500000 と比べて W100 も不合格になる。
    "prop-qto-weight-kg": {
        "kind": "spec_vs_ifctester_mass_unit",
        "core_status": "failed",
        "core_failed": [W101, W102],
        "core_unknown": [],
        "external_status": "failed",
        "external_failed": [W100, W101, W102],
    },
    # IDS 1.0 attribute-facet.md は optional 属性が未設定（$）でも合格。
    # IfcTester 0.9.0 は None に対して不合格にする。
    "attr-optional-jp-length": {
        "kind": "spec_vs_ifctester_optional_attr",
        "core_status": "passed",
        "core_failed": [],
        "core_unknown": [],
        "external_status": "failed",
        "external_failed": [W101, W102],
    },
    # maxOccurs="0"（禁止）で該当要素が存在するとき、双方が status=failed・同一の applicable 集合。
    # IfcTester は failed_entities=[] にする一方、zumen は ids.applicability.exists を各要素へ返す。
    "spec-prohibited-present": {
        "kind": "prohibited_failed_list_convention",
        "core_status": "failed",
        "core_failed": [D111],
        "core_unknown": [],
        "external_status": "failed",
        "external_failed": [],
    },
    # 建物モデルは親 IfcClassificationReference 階層を保持しないため、体系一致＋コード不一致は保守的に unknown。
    "cls-system-and-code": {
        "kind": "conservative_classification_parent_unknown",
        "core_status": "failed",
        "core_failed": [W102],
        "core_unknown": [W101],
        "external_status": "failed",
        "external_failed": [W101, W102],
    },
    "cls-parent-code": {
        "kind": "conservative_classification_parent_unknown",
        "core_status": "failed",
        "core_failed": [W102],
        "core_unknown": [W100, W101],
        "external_status": "failed",
        "external_failed": [W101, W102],
    },
    # LayerSetName / Material.Category があるファイルでは、未保持名に一致する可能性があるため保守的に unknown。
    "mat-layerset-name-meta": {
        "kind": "conservative_material_meta_unknown",
        "core_status": "failed",
        "core_failed": [W102],
        "core_unknown": [W100, W101],
        "external_status": "failed",
        "external_failed": [W101, W102],
    },
    "mat-category-meta": {
        "kind": "conservative_material_meta_unknown",
        "core_status": "failed",
        "core_failed": [W102],
        "core_unknown": [W100, W101],
        "external_status": "failed",
        "external_failed": [W101, W102],
    },
}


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


def load_express_schemas(express_dir):
    ex = load("verify_express", ROOT / "xtask/verify/express/check.py")
    schemas = {}
    for name, rel, size, digest in ex.SOURCES:
        if express_dir is not None:
            cached = express_dir / f"{name}.exp"
            if cached.exists():
                data = cached.read_bytes()
                if len(data) != size or ex.sha(data) != digest:
                    raise ValueError(f"express.hash_mismatch:{name}")
                schemas[name] = data
                continue
        with urllib.request.urlopen(ex.BASE + rel, timeout=30) as response:
            data = response.read(size + 1)
        if len(data) != size or ex.sha(data) != digest:
            raise ValueError(f"express.hash_mismatch:{name}")
        if express_dir is not None:
            express_dir.mkdir(parents=True, exist_ok=True)
            (express_dir / f"{name}.exp").write_bytes(data)
        schemas[name] = data
    return schemas


def make_synthetic_ifc(schema, *, length_unit="MILLI", material_metadata=False):
    """全 6 facet・3 版を網羅する最小の合成 IFC（ミリメートル / メートル切替可）。"""
    is2x3 = schema == "IFC2X3"
    oh = "#2" if is2x3 else "$"
    len_prefix = ".MILLI." if length_unit == "MILLI" else "$"
    door_h = "2100." if length_unit == "MILLI" else "2.1"
    door_w = "900." if length_unit == "MILLI" else "0.9"
    qto_len = "3500." if length_unit == "MILLI" else "3.5"
    layer_t1 = "150." if length_unit == "MILLI" else "0.15"
    layer_t2 = "50." if length_unit == "MILLI" else "0.05"
    layer_off = "-100." if length_unit == "MILLI" else "-0.1"

    mat_cat_concrete = "'Structural'" if (not is2x3 and material_metadata) else "$"
    mat_cat_insul = "'Thermal'" if (not is2x3 and material_metadata) else "$"
    mat_cat_wood = "'Timber'" if (not is2x3 and material_metadata) else "$"
    layerset_name = "'WallLayers'" if material_metadata else "$"

    recs = [
        f"#1=IFCPROJECT('0000000000000000000001',{oh},'Proj',$,$,'LongProj',$,(#8),#7);",
        "#2=IFCOWNERHISTORY(#3,#4,$,.ADDED.,$,$,$,0);",
        "#3=IFCPERSONANDORGANIZATION(#5,#6,$);",
        "#4=IFCAPPLICATION(#6,'1','Test','Test');",
        "#5=IFCPERSON($,'Test',$,$,$,$,$,$);",
        "#6=IFCORGANIZATION($,'Test',$,$,$);",
        "#7=IFCUNITASSIGNMENT((#11,#12,#13));",
        "#8=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,0.001,#9,$);",
        "#9=IFCAXIS2PLACEMENT3D(#10,$,$);",
        "#10=IFCCARTESIANPOINT((0.,0.,0.));",
        f"#11=IFCSIUNIT(*,.LENGTHUNIT.,{len_prefix},.METRE.);",
        "#12=IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.);",
        "#13=IFCSIUNIT(*,.MASSUNIT.,.KILO.,.GRAM.);",
        "#20=IFCLOCALPLACEMENT($,#9);",
        f"#21=IFCSITE('0000000000000000000021',{oh},'Site',$,$,#20,$,$,.ELEMENT.,$,$,$,$,$);",
        f"#22=IFCBUILDING('0000000000000000000022',{oh},'Bldg',$,$,#20,$,$,.ELEMENT.,$,$,$);",
        f"#23=IFCBUILDINGSTOREY('0000000000000000000023',{oh},'1F',$,$,#20,$,'FirstFloor',.ELEMENT.,0.);",
        f"#24=IFCRELAGGREGATES('0000000000000000000024',{oh},$,$,#1,(#21));",
        f"#25=IFCRELAGGREGATES('0000000000000000000025',{oh},$,$,#21,(#22));",
        f"#26=IFCRELAGGREGATES('0000000000000000000026',{oh},$,$,#22,(#23));",
        # 型: USERDEFINED + ElementType（#30）と NOTDEFINED（#35、要素側へフォールバック）
        f"#30=IFCWALLTYPE('0000000000000000000030',{oh},'WT-UD',$,$,(#31),$,'UD','MyWallType',.USERDEFINED.);",
        f"#31=IFCPROPERTYSET('0000000000000000000031',{oh},'Pset_WallCommon',$,(#32,#33));",
        "#32=IFCPROPERTYSINGLEVALUE('LoadBearing',$,IFCBOOLEAN(.T.),$);",
        "#33=IFCPROPERTYSINGLEVALUE('IsExternal',$,IFCBOOLEAN(.F.),$);",
        f"#35=IFCWALLTYPE('0000000000000000000035',{oh},'WT-ND',$,$,$,$,'ND',$,.NOTDEFINED.);",
        # 壁 3 体（100: 型 USERDEFINED/MyWallType + 日本語 Description、101: 型 NOTDEFINED + 要素 PARTITIONING、102: 型なし）
        f"#100=IFCWALL('0000000000000000000100',{oh},'W-01','\\X2\\58C14E00\\X0\\','MyWallType',#20,$,'T-01'{'' if is2x3 else ',.SOLIDWALL.'});",
        f"#101=IFCWALL('0000000000000000000101',{oh},'W-02',$,'Partition',#20,$,'T-02'{'' if is2x3 else ',.PARTITIONING.'});",
        f"#102=IFCWALL('0000000000000000000102',{oh},'AB',$,$,#20,$,${'' if is2x3 else ',.SOLIDWALL.'});",
        # 壁の部分要素（IfcRelAggregates）
        f"#105=IFCBUILDINGELEMENTPROXY('0000000000000000000105',{oh},'SubPart',$,$,#20,$,'SUB'{'' if is2x3 else ',.ELEMENT.'});",
        f"#106=IFCRELAGGREGATES('0000000000000000000106',{oh},$,$,#100,(#105));",
        # 開口と扉（IfcRelVoidsElement + IfcRelFillsElement）
        f"#110=IFCOPENINGELEMENT('0000000000000000000110',{oh},'Op1',$,$,#20,$,'OP-1'{'' if is2x3 else ',.OPENING.'});",
        f"#111=IFCDOOR('0000000000000000000111',{oh},'D-01','Main Door',$,#20,$,'D-TAG',{door_h},{door_w}{'' if is2x3 else ',.DOOR.,.SINGLE_SWING_LEFT.,$'});",
        f"#112=IFCRELVOIDSELEMENT('0000000000000000000112',{oh},$,$,#100,#110);",
        f"#113=IFCRELFILLSELEMENT('0000000000000000000113',{oh},$,$,#110,#111);",
        # 空間包含・型・グループ
        f"#120=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000120',{oh},$,$,(#100,#101,#102,#111),#23);",
        f"#121=IFCRELDEFINESBYTYPE('0000000000000000000121',{oh},$,$,(#100),#30);",
        f"#124=IFCRELDEFINESBYTYPE('0000000000000000000124',{oh},$,$,(#101),#35);",
        f"#122=IFCGROUP('0000000000000000000122',{oh},'ZoneA',$,$);",
        f"#123=IFCRELASSIGNSTOGROUP('0000000000000000000123',{oh},$,$,(#100),$,#122);",
        # プロパティ（単一・List・Enumerated・Logical・空文字列・型の上書き）
        "#129=IFCPROPERTYENUMERATION('EnumGrades',(IFCLABEL('A'),IFCLABEL('B')),$);",
        f"#130=IFCPROPERTYSET('0000000000000000000130',{oh},'Pset_WallCommon',$,(#131,#132,#133,#134,#135,#137,#138,#147));",
        "#131=IFCPROPERTYSINGLEVALUE('IsExternal',$,IFCBOOLEAN(.T.),$);",
        "#132=IFCPROPERTYSINGLEVALUE('FireRating',$,IFCLABEL('REI60'),$);",
        "#133=IFCPROPERTYSINGLEVALUE('ThermalTransmittance',$,IFCREAL(0.25),$);",
        "#134=IFCPROPERTYSINGLEVALUE('CountVal',$,IFCINTEGER(5),$);",
        "#135=IFCPROPERTYLISTVALUE('TagsList',$,(IFCLABEL('Alpha'),IFCLABEL('Beta')),$);",
        "#137=IFCPROPERTYSINGLEVALUE('LogicalU',$,IFCLOGICAL(.U.),$);",
        "#138=IFCPROPERTYSINGLEVALUE('EmptyLabel',$,IFCLABEL(''),$);",
        "#147=IFCPROPERTYENUMERATEDVALUE('Grade',$,(IFCLABEL('A')),#129);",
        f"#136=IFCRELDEFINESBYPROPERTIES('0000000000000000000136',{oh},$,$,(#100),#130);",
        f"#139=IFCPROPERTYSET('0000000000000000000139',{oh},'Pset_WallCommon',$,(#144));",
        "#144=IFCPROPERTYSINGLEVALUE('FireRating',$,IFCLABEL('REI30'),$);",
        f"#145=IFCRELDEFINESBYPROPERTIES('0000000000000000000145',{oh},$,$,(#101),#139);",
        # 数量（Qto）
        f"#140=IFCELEMENTQUANTITY('0000000000000000000140',{oh},'Qto_WallBaseQuantities',$,$,(#141,#142,#146));",
        f"#141=IFCQUANTITYLENGTH('Length',$,$,{qto_len}{'' if is2x3 else ',$'});",
        f"#142=IFCQUANTITYAREA('NetSideArea',$,$,12.5{'' if is2x3 else ',$'});",
        f"#146=IFCQUANTITYWEIGHT('GrossWeight',$,$,500.{'' if is2x3 else ',$'});",
        f"#143=IFCRELDEFINESBYPROPERTIES('0000000000000000000143',{oh},$,$,(#100),#140);",
        # 材料（LayerSetUsage on W-01, Single on W-02, none on W-03）
        "#150=IFCMATERIAL('Concrete'" + ("" if is2x3 else f",$,{mat_cat_concrete}") + ");",
        "#151=IFCMATERIAL('Insulation'" + ("" if is2x3 else f",$,{mat_cat_insul}") + ");",
        f"#152=IFCMATERIALLAYER(#150,{layer_t1},$" + ("" if is2x3 else ",'Core',$,$,$") + ");",
        f"#153=IFCMATERIALLAYER(#151,{layer_t2},$" + ("" if is2x3 else ",'Finish',$,$,$") + ");",
        f"#154=IFCMATERIALLAYERSET((#152,#153),{layerset_name}" + ("" if is2x3 else ",$") + ");",
        f"#155=IFCMATERIALLAYERSETUSAGE(#154,.AXIS2.,.POSITIVE.,{layer_off}" + ("" if is2x3 else ",$") + ");",
        f"#156=IFCRELASSOCIATESMATERIAL('0000000000000000000156',{oh},$,$,(#100),#155);",
        "#157=IFCMATERIAL('Wood'" + ("" if is2x3 else f",$,{mat_cat_wood}") + ");",
        f"#158=IFCRELASSOCIATESMATERIAL('0000000000000000000158',{oh},$,$,(#101),#157);",
        # 分類（IFC4/4.3 では親 IfcClassificationReference あり）
        (
            "#160=IFCCLASSIFICATION('bSI','2015',$,'Uniclass2015');"
            if is2x3
            else "#160=IFCCLASSIFICATION('bSI','2015',$,'Uniclass2015',$,$,$);"
        ),
        (
            "#161=IFCCLASSIFICATIONREFERENCE($,'EF_25','WallsGroup',#160);"
            if is2x3
            else "#161=IFCCLASSIFICATIONREFERENCE($,'EF_25','WallsGroup',#160,$,$);"
        ),
        (
            "#162=IFCCLASSIFICATIONREFERENCE($,'EF_25_10','Walls',#160);"
            if is2x3
            else "#162=IFCCLASSIFICATIONREFERENCE($,'EF_25_10','Walls',#161,$,$);"
        ),
        (
            "#165=IFCCLASSIFICATIONREFERENCE($,'EF_25_20','Partitions',#160);"
            if is2x3
            else "#165=IFCCLASSIFICATIONREFERENCE($,'EF_25_20','Partitions',#160,$,$);"
        ),
        f"#163=IFCRELASSOCIATESCLASSIFICATION('0000000000000000000163',{oh},$,$,(#100),#162);",
        f"#164=IFCRELASSOCIATESCLASSIFICATION('0000000000000000000164',{oh},$,$,(#101),#165);",
    ]
    if not is2x3:
        # IFC4/4.3: IfcRelNests + IfcMaterialConstituentSet
        recs.extend(
            [
                f"#170=IFCDISCRETEACCESSORY('0000000000000000000170',{oh},'Clip',$,$,#20,$,'CLIP',.ANCHORPLATE.);",
                f"#171=IFCRELNESTS('0000000000000000000171',{oh},$,$,#100,(#170));",
                "#172=IFCMATERIALCONSTITUENT('Frame',$,#157,$,$);",
                "#173=IFCMATERIALCONSTITUENTSET($,$,(#172));",
                f"#174=IFCRELASSOCIATESMATERIAL('0000000000000000000174',{oh},$,$,(#111),#173);",
            ]
        )
    return (
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('Synthetic'),'2;1');\n"
        "FILE_NAME('','',(''),(''),'','','');\n"
        f"FILE_SCHEMA(('{schema}'));\nENDSEC;\nDATA;\n"
        + "\n".join(recs)
        + "\nENDSEC;\nEND-ISO-10303-21;\n"
    )


def make_synthetic_ids(schema, *, length_unit="MILLI", material_metadata=False):
    is2x3 = schema == "IFC2X3"
    specs = []

    def add(name, app, req, min_o="0", max_o="unbounded"):
        req_xml = f"<requirements>{req}</requirements>" if req else ""
        specs.append(
            f'<specification name="{name}" ifcVersion="{schema}">'
            f'<applicability minOccurs="{min_o}" maxOccurs="{max_o}">{app}</applicability>'
            f"{req_xml}</specification>"
        )

    wall = "<entity><name><simpleValue>IFCWALL</simpleValue></name></entity>"
    door = "<entity><name><simpleValue>IFCDOOR</simpleValue></name></entity>"

    # 1. Entity facet (predefinedType, USERDEFINED, ElementType, type NOTDEFINED fallback)
    add(
        "entity-type-userdefined-name",
        "<entity><name><simpleValue>IFCWALL</simpleValue></name><predefinedType><simpleValue>MyWallType</simpleValue></predefinedType></entity>",
        "<attribute><name><simpleValue>Name</simpleValue></name><value><simpleValue>W-01</simpleValue></value></attribute>",
    )
    add(
        "entity-type-userdefined-literal",
        "<entity><name><simpleValue>IFCWALL</simpleValue></name><predefinedType><simpleValue>USERDEFINED</simpleValue></predefinedType></entity>",
        "<attribute><name><simpleValue>Name</simpleValue></name><value><simpleValue>W-01</simpleValue></value></attribute>",
    )
    if not is2x3:
        add(
            "entity-type-notdefined-fallback",
            "<entity><name><simpleValue>IFCWALL</simpleValue></name><predefinedType><simpleValue>PARTITIONING</simpleValue></predefinedType></entity>",
            "<attribute><name><simpleValue>Name</simpleValue></name><value><simpleValue>W-02</simpleValue></value></attribute>",
        )

    # 2. Attribute facet (non-Name EXPRESS attributes, pattern, length, min/maxLength, bounds, prohibited, optional)
    add(
        "attr-pattern-and-length",
        wall,
        '<attribute><name><simpleValue>Name</simpleValue></name><value><xs:restriction base="xs:string"><xs:pattern value="W-[0-9]{2}"/><xs:length value="4"/></xs:restriction></value></attribute>',
    )
    add(
        "attr-tag-required",
        wall,
        "<attribute><name><simpleValue>Tag</simpleValue></name></attribute>",
    )
    add(
        "attr-prohibited-value",
        wall,
        '<attribute cardinality="prohibited"><name><simpleValue>Name</simpleValue></name><value><simpleValue>AB</simpleValue></value></attribute>',
    )
    door_spec_name = "attr-door-height-mm-si" if length_unit == "MILLI" else "attr-door-height-metre"
    add(
        door_spec_name,
        door,
        '<attribute><name><simpleValue>OverallHeight</simpleValue></name><value><xs:restriction base="xs:double"><xs:minInclusive value="2.0"/><xs:maxExclusive value="2.2"/></xs:restriction></value></attribute>'
        "<attribute><name><simpleValue>OverallWidth</simpleValue></name><value><simpleValue>0.9</simpleValue></value></attribute>",
    )
    add(
        "attr-optional-jp-length",
        wall,
        '<attribute cardinality="optional"><name><simpleValue>Description</simpleValue></name><value><xs:restriction base="xs:string"><xs:minLength value="2"/><xs:maxLength value="2"/></xs:restriction></value></attribute>',
    )

    # 3. Property facet (Pset, Qto, type inheritance & override, list, enumerated, logical, empty, bounds, enumeration, optional, prohibited)
    add(
        "prop-bool-inherited",
        wall,
        '<property dataType="IFCBOOLEAN"><propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet><baseName><simpleValue>LoadBearing</simpleValue></baseName><value><simpleValue>true</simpleValue></value></property>',
    )
    add(
        "prop-bool-override",
        wall,
        '<property dataType="IFCBOOLEAN"><propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet><baseName><simpleValue>IsExternal</simpleValue></baseName><value><simpleValue>true</simpleValue></value></property>',
    )
    add(
        "prop-label-enum",
        wall,
        '<property dataType="IFCLABEL"><propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet><baseName><simpleValue>FireRating</simpleValue></baseName><value><xs:restriction base="xs:string"><xs:enumeration value="REI60"/><xs:enumeration value="REI90"/></xs:restriction></value></property>',
    )
    add(
        "prop-real-bounds",
        wall,
        '<property dataType="IFCREAL"><propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet><baseName><simpleValue>ThermalTransmittance</simpleValue></baseName><value><xs:restriction base="xs:double"><xs:minInclusive value="0.2"/><xs:maxInclusive value="0.3"/></xs:restriction></value></property>',
    )
    add(
        "prop-int-bounds",
        wall,
        '<property dataType="IFCINTEGER"><propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet><baseName><simpleValue>CountVal</simpleValue></baseName><value><xs:restriction base="xs:integer"><xs:minInclusive value="5"/><xs:maxInclusive value="5"/></xs:restriction></value></property>',
    )
    add(
        "prop-list-value",
        wall,
        '<property dataType="IFCLABEL"><propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet><baseName><simpleValue>TagsList</simpleValue></baseName><value><xs:restriction base="xs:string"><xs:enumeration value="Beta"/><xs:enumeration value="Gamma"/></xs:restriction></value></property>',
    )
    add(
        "prop-enumerated-value",
        wall,
        '<property dataType="IFCLABEL"><propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet><baseName><simpleValue>Grade</simpleValue></baseName><value><simpleValue>A</simpleValue></value></property>',
    )
    add(
        "prop-logical-unknown",
        wall,
        '<property dataType="IFCLOGICAL"><propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet><baseName><simpleValue>LogicalU</simpleValue></baseName></property>',
    )
    add(
        "prop-empty-label",
        wall,
        '<property dataType="IFCLABEL"><propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet><baseName><simpleValue>EmptyLabel</simpleValue></baseName></property>',
    )
    add(
        "prop-qto-length-si",
        wall,
        '<property dataType="IFCLENGTHMEASURE"><propertySet><simpleValue>Qto_WallBaseQuantities</simpleValue></propertySet><baseName><simpleValue>Length</simpleValue></baseName><value><xs:restriction base="xs:double"><xs:minExclusive value="3.0"/><xs:maxInclusive value="4.0"/></xs:restriction></value></property>',
    )
    add(
        "prop-qto-area",
        wall,
        '<property dataType="IFCAREAMEASURE"><propertySet><simpleValue>Qto_WallBaseQuantities</simpleValue></propertySet><baseName><simpleValue>NetSideArea</simpleValue></baseName><value><simpleValue>12.5</simpleValue></value></property>',
    )
    add(
        "prop-qto-weight-kg",
        wall,
        '<property dataType="IFCMASSMEASURE"><propertySet><simpleValue>Qto_WallBaseQuantities</simpleValue></propertySet><baseName><simpleValue>GrossWeight</simpleValue></baseName><value><simpleValue>500</simpleValue></value></property>',
    )
    add(
        "prop-optional-absent",
        wall,
        '<property cardinality="optional" dataType="IFCLABEL"><propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet><baseName><simpleValue>AcousticRating</simpleValue></baseName><value><simpleValue>Rw50</simpleValue></value></property>',
    )
    add(
        "prop-prohibited-value",
        wall,
        '<property cardinality="prohibited" dataType="IFCLABEL"><propertySet><simpleValue>Pset_WallCommon</simpleValue></propertySet><baseName><simpleValue>FireRating</simpleValue></baseName><value><simpleValue>REI30</simpleValue></value></property>',
    )

    # 4. Classification facet
    add(
        "cls-system-only",
        wall,
        "<classification><system><simpleValue>Uniclass2015</simpleValue></system></classification>",
    )
    add(
        "cls-system-and-code",
        wall,
        "<classification><value><simpleValue>EF_25_10</simpleValue></value><system><simpleValue>Uniclass2015</simpleValue></system></classification>",
    )
    if not is2x3:
        add(
            "cls-parent-code",
            wall,
            "<classification><value><simpleValue>EF_25</simpleValue></value><system><simpleValue>Uniclass2015</simpleValue></system></classification>",
        )

    # 5. Material facet
    add("mat-present", wall, "<material/>")
    if material_metadata:
        add(
            "mat-layerset-name-meta",
            wall,
            "<material><value><simpleValue>WallLayers</simpleValue></value></material>",
        )
        if not is2x3:
            add(
                "mat-category-meta",
                wall,
                "<material><value><simpleValue>Structural</simpleValue></value></material>",
            )
    else:
        add(
            "mat-concrete",
            wall,
            "<material><value><simpleValue>Concrete</simpleValue></value></material>",
        )
        if not is2x3:
            add(
                "mat-layer-name",
                wall,
                "<material><value><simpleValue>Core</simpleValue></value></material>",
            )
            add(
                "mat-constituent-name",
                door,
                "<material><value><simpleValue>Frame</simpleValue></value></material>",
            )

    # 6. PartOf facet
    add(
        "partof-contained-storey",
        wall,
        '<partOf relation="IFCRELCONTAINEDINSPATIALSTRUCTURE"><entity><name><simpleValue>IFCBUILDINGSTOREY</simpleValue></name></entity></partOf>',
    )
    add(
        "partof-contained-building-any",
        wall,
        "<partOf><entity><name><simpleValue>IFCBUILDING</simpleValue></name></entity></partOf>",
    )
    add(
        "partof-contained-building-direct-only",
        wall,
        '<partOf relation="IFCRELCONTAINEDINSPATIALSTRUCTURE"><entity><name><simpleValue>IFCBUILDING</simpleValue></name></entity></partOf>',
    )
    add(
        "partof-aggregates",
        "<entity><name><simpleValue>IFCBUILDINGELEMENTPROXY</simpleValue></name></entity>",
        '<partOf relation="IFCRELAGGREGATES"><entity><name><simpleValue>IFCWALL</simpleValue></name></entity></partOf>',
    )
    add(
        "partof-group",
        wall,
        '<partOf relation="IFCRELASSIGNSTOGROUP"><entity><name><simpleValue>IFCGROUP</simpleValue></name></entity></partOf>',
    )
    add(
        "partof-voids-fills",
        door,
        '<partOf relation="IFCRELVOIDSELEMENT IFCRELFILLSELEMENT"><entity><name><simpleValue>IFCWALL</simpleValue></name></entity></partOf>',
    )
    if not is2x3:
        add(
            "partof-nests",
            "<entity><name><simpleValue>IFCDISCRETEACCESSORY</simpleValue></name></entity>",
            '<partOf relation="IFCRELNESTS"><entity><name><simpleValue>IFCWALL</simpleValue></name></entity></partOf>',
        )

    # 7. Specification occurs (required missing, prohibited present, prohibited absent, optional empty)
    add(
        "spec-required-missing",
        "<entity><name><simpleValue>IFCROOF</simpleValue></name></entity>",
        "<attribute><name><simpleValue>Name</simpleValue></name></attribute>",
        "1",
        "unbounded",
    )
    add("spec-prohibited-present", door, "", "0", "0")
    add(
        "spec-prohibited-absent",
        "<entity><name><simpleValue>IFCROOF</simpleValue></name></entity>",
        "",
        "0",
        "0",
    )
    add(
        "spec-optional-empty",
        "<entity><name><simpleValue>IFCROOF</simpleValue></name></entity>",
        "<attribute><name><simpleValue>Name</simpleValue></name></attribute>",
        "0",
        "unbounded",
    )

    return (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<ids xmlns="http://standards.buildingsmart.org/IDS"'
        ' xmlns:xs="http://www.w3.org/2001/XMLSchema"'
        ' xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"'
        ' xsi:schemaLocation="http://standards.buildingsmart.org/IDS http://standards.buildingsmart.org/IDS/1.0/ids.xsd">\n'
        f"  <info><title>Full Facet Matrix {schema}</title></info>\n"
        "  <specifications>\n    "
        + "\n    ".join(specs)
        + "\n  </specifications>\n</ids>\n"
    )


def make_skylight_roof_ifc4():
    """公開サンプル ids-audit-partof-voids-fills.ids の該当・合格例を確かめる最小 IFC4。"""
    recs = [
        "#1=IFCPROJECT('0000000000000000000001',$,'Proj',$,$,$,$,(#8),#7);",
        "#7=IFCUNITASSIGNMENT((#11));",
        "#8=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,0.001,#9,$);",
        "#9=IFCAXIS2PLACEMENT3D(#10,$,$);",
        "#10=IFCCARTESIANPOINT((0.,0.,0.));",
        "#11=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);",
        "#20=IFCLOCALPLACEMENT($,#9);",
        "#30=IFCROOF('0000000000000000000030',$,'Roof1',$,$,#20,$,$,.HIPPED_GABLE_ROOF.);",
        "#31=IFCOPENINGELEMENT('0000000000000000000031',$,'Op1',$,$,#20,$,$,.OPENING.);",
        "#32=IFCWINDOWSTANDARDCASE('0000000000000000000032',$,'Sky1',$,$,#20,$,$,1.,1.,.SKYLIGHT.,.SINGLE_PANEL.,$);",
        "#33=IFCWINDOWSTANDARDCASE('0000000000000000000033',$,'Sky2',$,$,#20,$,$,1.,1.,.SKYLIGHT.,.SINGLE_PANEL.,$);",
        "#34=IFCRELVOIDSELEMENT('0000000000000000000034',$,$,$,#30,#31);",
        "#35=IFCRELFILLSELEMENT('0000000000000000000035',$,$,$,#31,#32);",
    ]
    return (
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('Synthetic'),'2;1');\n"
        "FILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n"
        + "\n".join(recs)
        + "\nENDSEC;\nEND-ISO-10303-21;\n"
    )


def core_spec_summary(core_response):
    """zumen の ids_check 応答を仕様名ごとの比較構造に整理する。"""
    result = core_response["result"]
    by_spec_failed = {}
    by_spec_unknown = {}
    for finding in result.get("findings", []):
        name = finding["specification"]
        code = finding["diagnostic"]["code"]
        ids = [
            place["id"]
            for place in finding["diagnostic"].get("at", [])
            if isinstance(place, dict) and "id" in place
        ]
        if code in ("ids.requirement.invalid", "ids.applicability.exists"):
            by_spec_failed.setdefault(name, set()).update(ids)
        elif code in ("ids.requirement.unsupported", "ids.applicability.unsupported"):
            by_spec_unknown.setdefault(name, set()).update(ids)

    specs = []
    for item in result["specifications"]:
        name = item["name"]
        specs.append(
            {
                "name": name,
                "status": item["status"],
                "applicableCount": item["applicable"],
                "failedCount": item["failed"],
                "unsupportedCount": item["unsupported"],
                "failedIds": sorted(by_spec_failed.get(name, set())),
                "unknownIds": sorted(by_spec_unknown.get(name, set())),
            }
        )
    return specs


def compare_case(case_id, external_case, core_response, known_diffs=KNOWN_DIFFS):
    """IfcTester の結果と zumen の結果を照合し、一致・既知差・不一致を返す。"""
    ext_specs = external_case["specifications"]
    core_specs = core_spec_summary(core_response)
    errors = []
    exact_matches = 0
    documented_diffs = []

    if len(ext_specs) != len(core_specs):
        errors.append(f"{case_id}:specification_count")
        return {
            "case": case_id,
            "matched": False,
            "exactMatches": 0,
            "documentedDiffs": [],
            "errors": errors,
        }

    for ext, core in zip(ext_specs, core_specs):
        if ext["name"] != core["name"]:
            errors.append(f"{case_id}:{ext['name']}!=core:{core['name']}")
            continue
        name = ext["name"]
        app_ok = len(ext["applicable"]) == core["applicableCount"]
        if not app_ok:
            errors.append(f"{case_id}/{name}:applicable_count")
            continue

        if name in known_diffs:
            rule = known_diffs[name]
            ok = (
                core["status"] == rule["core_status"]
                and core["failedIds"] == rule["core_failed"]
                and core["unknownIds"] == rule["core_unknown"]
                and core["unsupportedCount"] == len(rule["core_unknown"])
                and ext["status"] == rule["external_status"]
                and ext["failed"] == rule["external_failed"]
            )
            if not ok:
                errors.append(f"{case_id}/{name}:documented_diff_changed")
                continue
            documented_diffs.append({"specification": name, "kind": rule["kind"]})
            continue

        if ext["status"] != core["status"]:
            errors.append(f"{case_id}/{name}:status")
        if ext["failed"] != core["failedIds"]:
            errors.append(f"{case_id}/{name}:failed_ids")
        if core["unsupportedCount"] != 0:
            errors.append(f"{case_id}/{name}:unexpected_unsupported")
        if not (
            ext["status"] != core["status"]
            or ext["failed"] != core["failedIds"]
            or core["unsupportedCount"] != 0
        ):
            exact_matches += 1

    return {
        "case": case_id,
        "matched": not errors,
        "specifications": len(ext_specs),
        "exactMatches": exact_matches,
        "documentedDiffs": documented_diffs,
        "errors": errors,
    }


def run(exe, output, express_dir, summary):
    summary["stage"] = "inputs"
    ledger = tomllib.loads((ROOT / "samples/ledger.toml").read_text(encoding="utf-8"))
    by_path = {item["path"]: item for item in ledger["samples"]}
    express_schemas = load_express_schemas(express_dir)

    plan_cases = []
    # 1. 合成全 facet 行列（IFC2X3 / IFC4 / IFC4X3_ADD2 × ミリメートル + メートル IFC4 + 材料メタ付き IFC4）
    for schema in ("IFC2X3", "IFC4", "IFC4X3_ADD2"):
        cid = f"synthetic-{schema.lower()}-mm"
        ifc_name = f"{cid}.ifc"
        ids_name = f"{cid}.ids"
        (output / ifc_name).write_text(
            make_synthetic_ifc(schema, length_unit="MILLI", material_metadata=False),
            encoding="utf-8",
            newline="\n",
        )
        (output / ids_name).write_text(
            make_synthetic_ids(schema, length_unit="MILLI", material_metadata=False),
            encoding="utf-8",
            newline="\n",
        )
        plan_cases.append({"id": cid, "ifc": ifc_name, "ids": ids_name, "schema": schema})

    for cid, length_unit, mat_meta in (
        ("synthetic-ifc4-metre", "METRE", False),
        ("synthetic-ifc4-material-meta", "MILLI", True),
    ):
        ifc_name = f"{cid}.ifc"
        ids_name = f"{cid}.ids"
        (output / ifc_name).write_text(
            make_synthetic_ifc("IFC4", length_unit=length_unit, material_metadata=mat_meta),
            encoding="utf-8",
            newline="\n",
        )
        (output / ids_name).write_text(
            make_synthetic_ids("IFC4", length_unit=length_unit, material_metadata=mat_meta),
            encoding="utf-8",
            newline="\n",
        )
        plan_cases.append({"id": cid, "ifc": ifc_name, "ids": ids_name, "schema": "IFC4"})

    # 2. 公開第三者 MIT IDS サンプル × 公開 IFC サンプル（ハッシュ照合）
    public_hashes = {}
    for cid, ifc_rel, ids_rel, schema in PUBLIC_CASES:
        for rel in (ifc_rel, ids_rel):
            entry = by_path[rel]
            raw = (ROOT / "samples" / rel).read_bytes()
            if len(raw) != entry["bytes"] or sha(raw) != entry["sha256"]:
                raise ValueError(f"sample.hash_mismatch:{rel}")
            public_hashes[rel] = entry["sha256"]
        ifc_name = f"{cid}.ifc"
        ids_name = f"{cid}.ids"
        (output / ifc_name).write_bytes((ROOT / "samples" / ifc_rel).read_bytes())
        (output / ids_name).write_bytes((ROOT / "samples" / ids_rel).read_bytes())
        plan_cases.append({"id": cid, "ifc": ifc_name, "ids": ids_name, "schema": schema})

    # 3. 公開 MIT IDS (ids-audit-partof-voids-fills.ids) × 該当・合格のある合成 IFC4
    cid = "public-audit-partof-skylight-match"
    (output / f"{cid}.ifc").write_text(make_skylight_roof_ifc4(), encoding="utf-8", newline="\n")
    (output / f"{cid}.ids").write_bytes(
        (ROOT / "samples/ids/ids-audit-partof-voids-fills.ids").read_bytes()
    )
    plan_cases.append(
        {"id": cid, "ifc": f"{cid}.ifc", "ids": f"{cid}.ids", "schema": "IFC4"}
    )

    write_json(output / "plan.json", {"cases": plan_cases})
    summary["publicSampleSha256"] = public_hashes

    summary["stage"] = "external"
    ext_proc = subprocess.run(
        [sys.executable, "-I", str(HERE / "facets_external.py"), str(output)],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        timeout=180,
        check=False,
    )
    if ext_proc.returncode != 0:
        raise ValueError("external.failed")
    tool_record = json.loads((output / "external-tools.json").read_bytes())
    if tool_record.get("complete") is not True:
        raise ValueError("external.incomplete")
    summary["externalTools"] = tool_record["versions"]
    external_results = json.loads((output / "external-results.json").read_bytes())

    summary["stage"] = "core"
    transport = load("ids_transport", ROOT / "xtask/verify/make.py")
    z = transport.Zumen(exe)
    timeout = threading.Timer(180, z.child.kill)
    timeout.start()
    comparisons = []
    try:
        for schema_name, exp_bytes in express_schemas.items():
            z.push(f"{schema_name}.exp", exp_bytes)
        for case in plan_cases:
            cid = case["id"]
            ifc_name = case["ifc"]
            ids_name = case["ids"]
            z.push(ifc_name, (output / ifc_name).read_bytes())
            z.push(ids_name, (output / ids_name).read_bytes())
            st, opened = z.call({"op": "open", "input": ifc_name})
            if st != "ok":
                raise ValueError(f"core.open_failed:{cid}")
            req = {
                "op": "ids_check",
                "doc": ifc_name,
                "ids": ids_name,
                "express": f"{case['schema']}.exp",
                "limit": 2000,
            }
            st, core = z.call(req)
            if st != "ok":
                raise ValueError(f"core.ids_check_failed:{cid}")
            st2, repeated = z.call(req)
            if st2 != "ok" or json_bytes(core) != json_bytes(repeated):
                raise ValueError(f"core.nondeterministic:{cid}")
            write_json(output / f"core-{cid}.json", core)
            comp = compare_case(cid, external_results[cid], core)
            comp["schema"] = case["schema"]
            comp["openDiagnosticCodes"] = [d["code"] for d in opened.get("diagnostics", [])]
            comparisons.append(comp)
    finally:
        try:
            z.close()
        finally:
            timeout.cancel()
    if z.child.returncode != 0:
        raise ValueError("cli.exit")

    summary["cases"] = comparisons
    summary["matched"] = all(item["matched"] for item in comparisons)
    summary["complete"] = len(comparisons) == len(plan_cases)
    summary["totalSpecs"] = sum(item.get("specifications", 0) for item in comparisons)
    summary["totalExactMatches"] = sum(item.get("exactMatches", 0) for item in comparisons)
    summary["totalDocumentedDiffs"] = sum(
        len(item.get("documentedDiffs", [])) for item in comparisons
    )
    summary["stage"] = "complete"
    return 0 if summary["matched"] and summary["complete"] else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--express-dir", type=Path, default=None)
    args = parser.parse_args()
    exe = args.cli.resolve(strict=True)
    output = output_folder(args.out)
    summary = {
        "complete": False,
        "matched": False,
        "python": platform.python_version(),
        "os": platform.system(),
        "externalSourceRead": False,
        "schemaPublished": False,
    }
    try:
        code = run(exe, output, args.express_dir, summary)
    except Exception as error:
        summary["errorType"] = type(error).__name__
        code = 2
    finally:
        write_json(output / "results.json", summary)
    print(
        json.dumps(
            {
                "complete": summary["complete"],
                "matched": summary["matched"],
                "cases": len(summary.get("cases", [])),
                "totalSpecs": summary.get("totalSpecs", 0),
                "totalExactMatches": summary.get("totalExactMatches", 0),
                "totalDocumentedDiffs": summary.get("totalDocumentedDiffs", 0),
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
