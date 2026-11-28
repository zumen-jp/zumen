"""外部実装（Smino.Bcf.Toolkit 3.2.0）で生成した BCF 2.1/3.0 と公開 Apache-2.0 BCF サンプルの読み取りを照合する。

切断面・色・可視性例外・文書参照・未知 XML・文字コード変種（UTF-8 BOM / UTF-16LE / UTF-16BE / Shift_JIS）と
編集保存時の非マッピング要素・未知 XML 保持、非 UTF-8 編集拒否（bcf.encoding.unsupported）を確かめる。
"""

import argparse
import base64
import copy
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import platform
import subprocess
import sys
import threading
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent

PUBLIC_SAMPLES = [
    ("public-super21", "2.1", "bcf/bcf-toolkit-super21.bcfzip"),
    ("public-super30", "3.0", "bcf/bcf-toolkit-super30.bcfzip"),
]

# 既定の文字コード変種（UTF-8 BOM・UTF-16LE BOM・UTF-16BE BOM・Shift_JIS）
ENCODING_VARIANTS = [
    ("utf8-bom", "utf-8", b"\xef\xbb\xbf", "UTF-8", True),
    ("utf16le-bom", "utf-16-le", b"\xff\xfe", "UTF-16", False),
    ("utf16be-bom", "utf-16-be", b"\xfe\xff", "UTF-16", False),
    ("shift-jis", "cp932", b"", "Shift_JIS", False),
]

TOPIC1_ID = "11111111-2222-4333-8444-555555555501"
TOPIC2_ID = "11111111-2222-4333-8444-555555555502"
VIEW1_ID = "aaaaaaaa-2222-4333-8444-555555555501"
VIEW2_ID = "aaaaaaaa-2222-4333-8444-555555555502"
COMM1_ID = "bbbbbbbb-2222-4333-8444-555555555501"
COMM2_ID = "bbbbbbbb-2222-4333-8444-555555555502"
DOCREF_ID = "cccccccc-2222-4333-8444-555555555501"
DOC_GUID = "dddddddd-2222-4333-8444-555555555501"
WALL_GUID = "13v5x2IG0HxwZGA6irHSbP"
OTHER_GUID = "23v5x2IG0HxwZGA6irHSbQ"
THIRD_GUID = "33v5x2IG0HxwZGA6irHSbR"
TS = "2026-11-28T09:30:00Z"


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


prepare = load("bcf_prepare", HERE / "prepare.py")
check_mod = load("bcf_check", HERE / "check.py")
acc = load("bcf_acc", ROOT / "xtask/verify/acc/make.py")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def json_bytes(value):
    return (
        json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True, allow_nan=False) + "\n"
    ).encode("utf-8")


def write_json(path, value):
    path.write_bytes(json_bytes(value))


def vec(point):
    return [float(point["X"]), float(point["Y"]), float(point["Z"])]


def p3(x, y, z):
    return {"X": x, "Y": y, "Z": z}


def comp(ifc_guid=None, tool_id="Tool-1"):
    obj = {"OriginatingSystem": "VerifyCAD", "AuthoringToolId": tool_id}
    if ifc_guid is not None:
        obj["IfcGuid"] = ifc_guid
    return obj


def build_toolkit_spec(version):
    """Smino.Bcf.Toolkit 3.2.0 に BCF 2.1 / 3.0 を新規生成させる JSON 仕様。"""
    snap_b64 = base64.b64encode(acc.snapshot()).decode("ascii")
    if version == "2.1":
        return {
            "Version": {"VersionId": "2.1", "DetailedVersion": "2.1"},
            "ProjectExtension": {
                "Project": {"ProjectId": "eeeeeeee-2222-4333-8444-555555555501", "Name": "照合案件21"}
            },
            "Markups": [
                {
                    "Header": [
                        {
                            "Filename": "model.ifc",
                            "Date": TS,
                            "DateValue": TS,
                            "DateValueSpecified": True,
                            "Reference": "https://example.invalid/model.ifc",
                            "IfcProject": acc.PROJECT,
                            "IsExternal": True,
                        }
                    ],
                    "HeaderSpecified": True,
                    "Topic": {
                        "Guid": TOPIC1_ID,
                        "TopicType": "Clash",
                        "TopicStatus": "Open",
                        "Title": "壁の干渉と切断面",
                        "Description": "切断面・色・文書参照を確認する指摘",
                        "Priority": "High",
                        "Index": 1,
                        "IndexValue": 1,
                        "IndexValueSpecified": True,
                        "Labels": ["構造", "確認待ち"],
                        "LabelsSpecified": True,
                        "CreationDate": TS,
                        "CreationAuthor": "author-a@example.invalid",
                        "ModifiedDate": TS,
                        "ModifiedDateValue": TS,
                        "ModifiedDateValueSpecified": True,
                        "ModifiedAuthor": "editor-a@example.invalid",
                        "DueDate": "2026-12-15T00:00:00Z",
                        "DueDateValue": "2026-12-15T00:00:00Z",
                        "DueDateValueSpecified": True,
                        "AssignedTo": "assignee-a@example.invalid",
                        "Stage": "基本設計",
                        "ReferenceLink": ["https://example.invalid/ref/1"],
                        "ReferenceLinkSpecified": True,
                        "BimSnippet": {
                            "SnippetType": "JSON",
                            "IsExternal": True,
                            "Reference": "https://example.invalid/snippet.json",
                            "ReferenceSchema": "https://example.invalid/schema.json",
                        },
                        "DocumentReference": [
                            {
                                "Guid": DOCREF_ID,
                                "IsExternal": True,
                                "ReferencedDocument": "https://example.invalid/spec.pdf",
                                "Description": "仕様書参照",
                            }
                        ],
                        "DocumentReferenceSpecified": True,
                        "RelatedTopic": [{"Guid": TOPIC2_ID}],
                        "RelatedTopicSpecified": True,
                    },
                    "Comment": [
                        {
                            "Guid": COMM1_ID,
                            "Date": TS,
                            "Author": "author-a@example.invalid",
                            "CommentProperty": "切断面と色付けを確認しました。",
                            "Viewpoint": {"Guid": VIEW1_ID},
                        }
                    ],
                    "CommentSpecified": True,
                    "Viewpoints": [
                        {
                            "Guid": VIEW1_ID,
                            "Viewpoint": "viewpoint1.bcfv",
                            "Snapshot": "snapshot1.png",
                            "snapshot_data": {"Mime": "data:image/png;base64", "Data": snap_b64},
                            "VisualizationInfo": {
                                "Guid": VIEW1_ID,
                                "Components": {
                                    "Selection": [comp(WALL_GUID, "W-1"), comp(None, "NO-GUID")],
                                    "SelectionSpecified": True,
                                    "Visibility": {
                                        "DefaultVisibility": False,
                                        "DefaultVisibilityValue": False,
                                        "DefaultVisibilityValueSpecified": True,
                                        "Exceptions": [comp(WALL_GUID, "W-1"), comp(OTHER_GUID, "W-2")],
                                        "ExceptionsSpecified": True,
                                    },
                                    "Coloring": [
                                        {"Color": "40E0D0", "Component": [comp(WALL_GUID, "W-1")]},
                                        {"Color": "80FF3300", "Component": [comp(THIRD_GUID, "W-3")]},
                                    ],
                                    "ColoringSpecified": True,
                                },
                                "PerspectiveCamera": {
                                    "CameraViewPoint": p3(-5.0, 2.5, 1.5),
                                    "CameraDirection": p3(1.0, 0.0, 0.0),
                                    "CameraUpVector": p3(0.0, 0.0, 1.0),
                                    "FieldOfView": 60.0,
                                },
                                "ClippingPlanes": [
                                    {"Location": p3(0.0, 0.0, 1.2), "Direction": p3(0.0, 0.0, 1.0)},
                                    {"Location": p3(2.5, 0.0, 0.0), "Direction": p3(-1.0, 0.0, 0.0)},
                                ],
                                "ClippingPlanesSpecified": True,
                            },
                        }
                    ],
                    "ViewpointsSpecified": True,
                },
                {
                    "Topic": {
                        "Guid": TOPIC2_ID,
                        "TopicType": "Comment",
                        "TopicStatus": "InReview",
                        "Title": "平行投影と独自状態",
                        "Description": "独自状態ラベルを保持する指摘",
                        "CreationDate": TS,
                        "CreationAuthor": "author-b@example.invalid",
                    },
                    "Comment": [
                        {
                            "Guid": COMM2_ID,
                            "Date": TS,
                            "Author": "author-b@example.invalid",
                            "CommentProperty": "視点なしコメント",
                        }
                    ],
                    "CommentSpecified": True,
                    "Viewpoints": [
                        {
                            "Guid": VIEW2_ID,
                            "Viewpoint": "viewpoint2.bcfv",
                            "VisualizationInfo": {
                                "Guid": VIEW2_ID,
                                "Components": {
                                    "Visibility": {
                                        "DefaultVisibility": True,
                                        "DefaultVisibilityValue": True,
                                        "DefaultVisibilityValueSpecified": True,
                                        "Exceptions": [comp(OTHER_GUID, "W-2")],
                                        "ExceptionsSpecified": True,
                                    }
                                },
                                "OrthogonalCamera": {
                                    "CameraViewPoint": p3(0.0, 0.0, 10.0),
                                    "CameraDirection": p3(0.0, 0.0, -1.0),
                                    "CameraUpVector": p3(0.0, 1.0, 0.0),
                                    "ViewToWorldScale": 15.0,
                                },
                                "ClippingPlanes": [
                                    {"Location": p3(0.0, 3.0, 0.0), "Direction": p3(0.0, -1.0, 0.0)}
                                ],
                                "ClippingPlanesSpecified": True,
                            },
                        }
                    ],
                    "ViewpointsSpecified": True,
                },
            ],
        }
    return {
        "Version": {"VersionId": "3.0"},
        "Project": {"Project": {"ProjectId": "eeeeeeee-2222-4333-8444-555555555502", "Name": "照合案件30"}},
        "Extensions": {
            "TopicTypes": ["Clash", "Comment"],
            "TopicTypesSpecified": True,
            "TopicStatuses": ["Open", "Closed", "InReview"],
            "TopicStatusesSpecified": True,
            "Priorities": ["High"],
            "PrioritiesSpecified": True,
            "TopicLabels": ["構造", "確認待ち"],
            "TopicLabelsSpecified": True,
            "Users": ["author-a@example.invalid", "assignee-a@example.invalid"],
            "UsersSpecified": True,
            "SnippetTypes": ["JSON"],
            "SnippetTypesSpecified": True,
            "Stages": ["基本設計"],
            "StagesSpecified": True,
        },
        "Documents": {"Documents": [], "DocumentsSpecified": False},
        "Markups": [
            {
                "Header": {
                    "Files": [
                        {
                            "Filename": "model.ifc",
                            "Date": TS,
                            "DateValue": TS,
                            "DateValueSpecified": True,
                            "Reference": "https://example.invalid/model.ifc",
                            "IfcProject": acc.PROJECT,
                            "IsExternal": True,
                        }
                    ],
                    "FilesSpecified": True,
                },
                "Topic": {
                    "Guid": TOPIC1_ID,
                    "TopicType": "Clash",
                    "TopicStatus": "Open",
                    "Title": "壁の干渉と切断面",
                    "Description": "切断面・色・文書参照を確認する指摘",
                    "Priority": "High",
                    "Index": 1,
                    "IndexValue": 1,
                    "IndexValueSpecified": True,
                    "Labels": ["構造", "確認待ち"],
                    "LabelsSpecified": True,
                    "CreationDate": TS,
                    "CreationAuthor": "author-a@example.invalid",
                    "ModifiedDate": TS,
                    "ModifiedDateValue": TS,
                    "ModifiedDateValueSpecified": True,
                    "ModifiedAuthor": "editor-a@example.invalid",
                    "DueDate": "2026-12-15T00:00:00Z",
                    "DueDateValue": "2026-12-15T00:00:00Z",
                    "DueDateValueSpecified": True,
                    "AssignedTo": "assignee-a@example.invalid",
                    "Stage": "基本設計",
                    "ReferenceLinks": ["https://example.invalid/ref/1"],
                    "ReferenceLinksSpecified": True,
                    "BimSnippet": {
                        "SnippetType": "JSON",
                        "IsExternal": True,
                        "Reference": "https://example.invalid/snippet.json",
                        "ReferenceSchema": "https://example.invalid/schema.json",
                    },
                    "DocumentReferences": [
                        {
                            "Guid": DOCREF_ID,
                            "DocumentGuid": DOC_GUID,
                            "Url": "https://example.invalid/spec.pdf",
                            "Description": "仕様書参照",
                        }
                    ],
                    "DocumentReferencesSpecified": True,
                    "RelatedTopics": [{"Guid": TOPIC2_ID}],
                    "RelatedTopicsSpecified": True,
                    "Comments": [
                        {
                            "Guid": COMM1_ID,
                            "Date": TS,
                            "Author": "author-a@example.invalid",
                            "CommentProperty": "切断面と色付けを確認しました。",
                            "Viewpoint": {"Guid": VIEW1_ID},
                        }
                    ],
                    "CommentsSpecified": True,
                    "Viewpoints": [
                        {
                            "Guid": VIEW1_ID,
                            "Viewpoint": "viewpoint1.bcfv",
                            "Snapshot": "snapshot1.png",
                            "snapshot_data": {"Mime": "data:image/png;base64", "Data": snap_b64},
                            "VisualizationInfo": {
                                "Guid": VIEW1_ID,
                                "Components": {
                                    "Selection": [comp(WALL_GUID, "W-1"), comp(None, "NO-GUID")],
                                    "SelectionSpecified": True,
                                    "Visibility": {
                                        "DefaultVisibility": False,
                                        "Exceptions": [comp(WALL_GUID, "W-1"), comp(OTHER_GUID, "W-2")],
                                        "ExceptionsSpecified": True,
                                    },
                                    "Coloring": [
                                        {"Color": "40E0D0", "Components": [comp(WALL_GUID, "W-1")]},
                                        {"Color": "80FF3300", "Components": [comp(THIRD_GUID, "W-3")]},
                                    ],
                                    "ColoringSpecified": True,
                                },
                                "PerspectiveCamera": {
                                    "CameraViewPoint": p3(-5.0, 2.5, 1.5),
                                    "CameraDirection": p3(1.0, 0.0, 0.0),
                                    "CameraUpVector": p3(0.0, 0.0, 1.0),
                                    "FieldOfView": 60.0,
                                    "AspectRatio": 1.5,
                                },
                                "ClippingPlanes": [
                                    {"Location": p3(0.0, 0.0, 1.2), "Direction": p3(0.0, 0.0, 1.0)},
                                    {"Location": p3(2.5, 0.0, 0.0), "Direction": p3(-1.0, 0.0, 0.0)},
                                ],
                                "ClippingPlanesSpecified": True,
                            },
                        }
                    ],
                    "ViewpointsSpecified": True,
                },
            },
            {
                "Topic": {
                    "Guid": TOPIC2_ID,
                    "TopicType": "Comment",
                    "TopicStatus": "InReview",
                    "Title": "平行投影と独自状態",
                    "Description": "独自状態ラベルを保持する指摘",
                    "CreationDate": TS,
                    "CreationAuthor": "author-b@example.invalid",
                    "Comments": [
                        {
                            "Guid": COMM2_ID,
                            "Date": TS,
                            "Author": "author-b@example.invalid",
                            "CommentProperty": "視点なしコメント",
                        }
                    ],
                    "CommentsSpecified": True,
                    "Viewpoints": [
                        {
                            "Guid": VIEW2_ID,
                            "Viewpoint": "viewpoint2.bcfv",
                            "VisualizationInfo": {
                                "Guid": VIEW2_ID,
                                "Components": {
                                    "Visibility": {
                                        "DefaultVisibility": True,
                                        "Exceptions": [comp(OTHER_GUID, "W-2")],
                                        "ExceptionsSpecified": True,
                                    }
                                },
                                "OrthogonalCamera": {
                                    "CameraViewPoint": p3(0.0, 0.0, 10.0),
                                    "CameraDirection": p3(0.0, 0.0, -1.0),
                                    "CameraUpVector": p3(0.0, 1.0, 0.0),
                                    "ViewToWorldScale": 15.0,
                                    "AspectRatio": 1.5,
                                },
                                "ClippingPlanes": [
                                    {"Location": p3(0.0, 3.0, 0.0), "Direction": p3(0.0, -1.0, 0.0)}
                                ],
                                "ClippingPlanesSpecified": True,
                            },
                        }
                    ],
                    "ViewpointsSpecified": True,
                },
            },
        ],
    }


def normalize_external(document):
    """Smino.Bcf.Toolkit の JSON 観測を zumen の Review と比較できる正規化形式に変換する。"""
    version = document["Version"]["VersionId"]
    topics = []
    for markup in document["Markups"]:
        topic = markup["Topic"]
        views = markup.get("Viewpoints") or [] if version == "2.1" else topic.get("Viewpoints") or []
        comments = markup.get("Comment") or [] if version == "2.1" else topic.get("Comments") or []
        related_raw = (
            topic.get("RelatedTopic") or [] if version == "2.1" else topic.get("RelatedTopics") or []
        )
        locations = []
        for view in views:
            vis = view["VisualizationInfo"]
            # zumen-bcf は PerspectiveCamera と OrthogonalCamera が両方あるとき PerspectiveCamera を優先する。
            perspective = vis.get("PerspectiveCamera")
            orthographic = vis.get("OrthogonalCamera")
            camera = None
            if perspective:
                camera = {
                    "projection": "perspective",
                    "position": vec(perspective["CameraViewPoint"]),
                    "direction": vec(perspective["CameraDirection"]),
                    "up": vec(perspective["CameraUpVector"]),
                    "field_of_view": float(perspective["FieldOfView"]),
                }
                if version == "3.0":
                    ar = perspective.get("AspectRatio")
                    if ar is not None and float(ar) > 0.0:
                        camera["aspect_ratio"] = float(ar)
            elif orthographic:
                ar_val = None
                if version == "3.0":
                    ar = orthographic.get("AspectRatio")
                    if ar is not None and float(ar) > 0.0:
                        ar_val = float(ar)
                scale = float(orthographic["ViewToWorldScale"])
                camera = {
                    "projection": "orthographic",
                    "position": vec(orthographic["CameraViewPoint"]),
                    "direction": vec(orthographic["CameraDirection"]),
                    "up": vec(orthographic["CameraUpVector"]),
                    "width": scale * ar_val if ar_val is not None else scale,
                }
                if ar_val is not None:
                    camera["aspect_ratio"] = ar_val
            comps = vis.get("Components") or {}
            selected = [
                c["IfcGuid"] for c in (comps.get("Selection") or []) if c.get("IfcGuid")
            ]
            vis_obj = comps.get("Visibility")
            visible = bool(vis_obj["DefaultVisibility"]) if vis_obj is not None else None
            exceptions = (
                [c["IfcGuid"] for c in (vis_obj.get("Exceptions") or []) if c.get("IfcGuid")]
                if vis_obj is not None
                else []
            )
            colored = []
            for item in comps.get("Coloring") or []:
                c_list = item.get("Component") if version == "2.1" else item.get("Components")
                colored.append(
                    {
                        "color": "#" + item["Color"].lstrip("#").upper(),
                        "elements": [c["IfcGuid"] for c in (c_list or []) if c.get("IfcGuid")],
                    }
                )
            clips = [
                {"point": vec(p["Location"]), "normal": vec(p["Direction"])}
                for p in (vis.get("ClippingPlanes") or [])
            ]
            locations.append(
                {
                    "id": view["Guid"].lower(),
                    "camera": camera,
                    "selected": selected,
                    "visible": visible,
                    "exceptions": exceptions,
                    "colored": colored,
                    "clips": clips,
                }
            )
        norm_comments = []
        for item in comments:
            vp = item.get("Viewpoint")
            norm_comments.append(
                {
                    "id": item["Guid"].lower(),
                    "author": item.get("Author"),
                    "text": item.get("CommentProperty") or "",
                    "location": vp["Guid"].lower() if vp and vp.get("Guid") else None,
                }
            )
        topics.append(
            {
                "id": topic["Guid"].lower(),
                "title": topic["Title"],
                "description": topic.get("Description"),
                "kind": topic.get("TopicType") or None,
                "status_raw": topic.get("TopicStatus") or "",
                "priority": topic.get("Priority"),
                "labels": [x for x in (topic.get("Labels") or []) if x],
                "assignee": topic.get("AssignedTo"),
                "author": topic.get("CreationAuthor"),
                "modified_by": topic.get("ModifiedAuthor"),
                "related": [r["Guid"].lower() for r in related_raw if r.get("Guid")],
                "comments": sorted(norm_comments, key=lambda c: c["id"]),
                "locations": sorted(locations, key=lambda loc: loc["id"]),
            }
        )
    return {"version": version, "topics": sorted(topics, key=lambda t: t["id"])}


def normalize_core(review, version):
    """zumen bcf_read の Review JSON を比較用の正規化形式に変換する。"""
    topics = []
    for topic in review["topics"]:
        locations = []
        for loc in topic.get("locations", []):
            cam = loc.get("camera")
            norm_cam = None
            if cam is not None:
                norm_cam = {
                    "projection": cam["projection"],
                    "position": [float(v) for v in cam["position"]],
                    "direction": [float(v) for v in cam["direction"]],
                    "up": [float(v) for v in cam["up"]],
                }
                if cam["projection"] == "perspective":
                    norm_cam["field_of_view"] = float(cam["field_of_view"])
                else:
                    norm_cam["width"] = float(cam["width"])
                if "aspect_ratio" in cam:
                    norm_cam["aspect_ratio"] = float(cam["aspect_ratio"])
            locations.append(
                {
                    "id": loc["id"].lower(),
                    "camera": norm_cam,
                    "selected": [r["id"] for r in loc.get("selected", [])],
                    "visible": loc.get("visible"),
                    "exceptions": [r["id"] for r in loc.get("exceptions", [])],
                    "colored": [
                        {
                            "color": c["color"].upper(),
                            "elements": [r["id"] for r in c.get("elements", [])],
                        }
                        for c in loc.get("colored", [])
                    ],
                    "clips": [
                        {
                            "point": [float(v) for v in cl["point"]],
                            "normal": [float(v) for v in cl["normal"]],
                        }
                        for cl in loc.get("clips", [])
                    ],
                }
            )
        norm_comments = [
            {
                "id": c["id"].lower(),
                "author": c.get("author"),
                "text": c.get("text", ""),
                "location": c.get("location").lower() if c.get("location") else None,
            }
            for c in topic.get("comments", [])
        ]
        status_raw = topic.get("status_label") or topic["status"].title()
        topics.append(
            {
                "id": topic["id"].lower(),
                "title": topic["title"],
                "description": topic.get("description"),
                "kind": topic.get("kind"),
                "status_raw": status_raw,
                "priority": topic.get("priority"),
                "labels": topic.get("labels", []),
                "assignee": topic.get("assignee"),
                "author": topic.get("author"),
                "modified_by": topic.get("modified_by"),
                "related": [r.lower() for r in topic.get("related", [])],
                "comments": sorted(norm_comments, key=lambda c: c["id"]),
                "locations": sorted(locations, key=lambda loc: loc["id"]),
            }
        )
    return {"version": version, "topics": sorted(topics, key=lambda t: t["id"])}


def compare_normalized(expected, observed, path=""):
    if type(expected) is not type(observed):
        return [path + ":type"]
    if isinstance(expected, dict):
        errs = [path + ":keys"] if expected.keys() != observed.keys() else []
        for k in sorted(expected.keys() & observed.keys()):
            errs.extend(compare_normalized(expected[k], observed[k], f"{path}/{k}"))
        return errs
    if isinstance(expected, list):
        errs = [path + ":length"] if len(expected) != len(observed) else []
        for idx, (a, b) in enumerate(zip(expected, observed)):
            errs.extend(compare_normalized(a, b, f"{path}/{idx}"))
        return errs
    return [] if expected == observed else [path + ":value"]


def inject_unknown_xml(bcf_bytes):
    """外部生成 BCF の markup.bcf と .bcfv に未知の要素・属性を足したアーカイブを作る。"""
    buf = io.BytesIO()
    with zipfile.ZipFile(io.BytesIO(bcf_bytes), "r") as zin, zipfile.ZipFile(
        buf, "w", zipfile.ZIP_DEFLATED
    ) as zout:
        for info in zin.infolist():
            data = zin.read(info.filename)
            if info.filename.endswith("/markup.bcf"):
                text = data.decode("utf-8")
                text = text.replace(
                    f'<Topic Guid="{TOPIC1_ID}"',
                    f'<Topic Guid="{TOPIC1_ID}" CustomAttr="keep-attr"',
                    1,
                )
                text = text.replace(
                    "</Topic>",
                    "<VendorExtra>keep-topic-extra</VendorExtra></Topic>",
                    1,
                )
                text = text.replace(
                    "</Markup>",
                    "<MarkupExtra code=\"42\">keep-markup-extra</MarkupExtra></Markup>",
                    1,
                )
                data = text.encode("utf-8")
            elif info.filename.endswith(".bcfv"):
                text = data.decode("utf-8")
                text = text.replace(
                    "</VisualizationInfo>",
                    "<ViewExtra>keep-view-extra</ViewExtra></VisualizationInfo>",
                    1,
                )
                data = text.encode("utf-8")
            zout.writestr(info, data)
    return buf.getvalue()


def reencode_bcf_xml(bcf_bytes, codec, bom, xml_decl):
    """外部生成 BCF 内の全 XML ファイル（markup.bcf / .bcfv / bcf.version）を指定文字コードへ変換する。"""
    buf = io.BytesIO()
    with zipfile.ZipFile(io.BytesIO(bcf_bytes), "r") as zin, zipfile.ZipFile(
        buf, "w", zipfile.ZIP_DEFLATED
    ) as zout:
        for info in zin.infolist():
            data = zin.read(info.filename)
            if info.filename.endswith((".bcf", ".bcfv", ".version")):
                text = data.decode("utf-8-sig")
                if text.startswith("<?xml"):
                    end = text.index("?>") + 2
                    text = f'<?xml version="1.0" encoding="{xml_decl}"?>' + text[end:]
                else:
                    text = f'<?xml version="1.0" encoding="{xml_decl}"?>\n' + text
                data = bom + text.encode(codec)
            zout.writestr(info, data)
    return buf.getvalue()


def run_toolkit(tools, output, args):
    cmd = ["dotnet", str(tools / "bin/ReadBcf.dll"), *args]
    completed = subprocess.run(
        cmd,
        cwd=output,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        timeout=120,
        check=False,
    )
    status = json.loads(completed.stdout)
    if completed.returncode != 0 or status.get("complete") is not True:
        raise ValueError(f"toolkit.failed:{args[0]}:{status.get('stage')}:{status.get('errorType')}")
    return status


def run(exe, tools, output, summary):
    summary["stage"] = "inputs"
    tool_record = check_mod.check_tools(tools)
    summary["tools"] = {
        "sdk": tool_record["sdk"],
        "runtime": tool_record["runtime"]["runtime"],
        "toolkit": tool_record["runtime"]["toolkit"],
    }
    ledger = tomllib.loads((ROOT / "samples/ledger.toml").read_text(encoding="utf-8"))
    by_path = {item["path"]: item for item in ledger["samples"]}
    model_bytes = (ROOT / "samples" / acc.SOURCE).read_bytes()

    z = acc.client(exe)
    timeout = threading.Timer(180, z.child.kill)
    timeout.start()
    records = []
    cases = []

    def bcf_read_review(name):
        st, resp = z.call({"op": "bcf_read", "doc": acc.MODEL, "input": name, "target": acc.TARGET})
        records.append({"op": "bcf_read", "input": name, "status": st})
        if st != "ok":
            raise ValueError(f"core.bcf_read_failed:{name}")
        review = json.loads(acc.blob(z, resp))
        return resp, review

    try:
        acc.open_model(z, model_bytes, records)

        # 1. 公開 Apache-2.0 第三者 BCF 2.1・3.0 サンプルの読み取り照合＋編集保持確認
        summary["stage"] = "public_samples"
        for cid, version, rel in PUBLIC_SAMPLES:
            entry = by_path[rel]
            raw = (ROOT / "samples" / rel).read_bytes()
            if len(raw) != entry["bytes"] or sha(raw) != entry["sha256"]:
                raise ValueError(f"sample.hash_mismatch:{rel}")
            in_path = output / f"{cid}.bcfzip"
            in_path.write_bytes(raw)
            obs_path = output / f"{cid}-ext.json"
            run_toolkit(tools, output, [version, str(in_path), str(obs_path)])
            ext_norm = normalize_external(json.loads(obs_path.read_bytes()))

            z.push(in_path.name, raw)
            resp, review = bcf_read_review(in_path.name)
            core_norm = normalize_core(review, version)
            errs = compare_normalized(ext_norm, core_norm, cid)
            diags = resp.get("diagnostics") or []
            if cid == "public-super30":
                # 公開サンプル super30 の PerspectiveCamera は <AspectRatio>0</AspectRatio> を含むため
                # 推測せず bcf.aspect-ratio.dropped (non-positive) で報告することを確かめる。
                expected_diag = (
                    len(diags) == 1
                    and diags[0].get("code") == "bcf.aspect-ratio.dropped"
                    and diags[0].get("params", {}).get("reason") == "non-positive"
                )
                if not expected_diag:
                    errs.append(f"{cid}:expected_non_positive_aspect_ratio_diag:{diags}")
            elif diags:
                errs.append(f"{cid}:diagnostics")

            # 公開サンプルの Comment/Viewpoint や RelatedTopic に存在しない GUID があるときは
            # review.reference.missing で弾かれ、参照を整合させたうえで題を編集して bcf_write すると
            # DocumentReference/extensions/documents を保持して外部再読できる。
            edited = copy.deepcopy(review)
            edited["topics"][0]["title"] = f"{edited['topics'][0]['title']} (edited)"
            valid_topic_ids = {t["id"] for t in edited["topics"]}
            valid_loc_ids = {loc["id"] for loc in edited["topics"][0].get("locations", [])}
            has_dangling = any(
                c.get("location") and c["location"] not in valid_loc_ids
                for c in edited["topics"][0].get("comments", [])
            ) or any(
                r not in valid_topic_ids for r in edited["topics"][0].get("related", [])
            )
            if has_dangling:
                dangling_name = f"{cid}-dangling-review.json"
                z.push(dangling_name, json_bytes(edited))
                st_d, resp_d = z.call(
                    {
                        "op": "bcf_write",
                        "review": dangling_name,
                        "original": in_path.name,
                        "target": acc.TARGET,
                        "version": version,
                    }
                )
                d_codes = [d["code"] for d in resp_d.get("diagnostics", [])]
                if st_d == "ok" or "review.reference.missing" not in d_codes:
                    errs.append(f"{cid}:expected_dangling_ref_error")
                for c in edited["topics"][0].get("comments", []):
                    if c.get("location") and c["location"] not in valid_loc_ids:
                        c["location"] = next(iter(sorted(valid_loc_ids)))
                if "related" in edited["topics"][0]:
                    edited["topics"][0]["related"] = [
                        r for r in edited["topics"][0]["related"] if r in valid_topic_ids
                    ]
            edit_name = f"{cid}-edited-review.json"
            z.push(edit_name, json_bytes(edited))
            st_w, resp_w = z.call(
                {
                    "op": "bcf_write",
                    "review": edit_name,
                    "original": in_path.name,
                    "target": acc.TARGET,
                    "version": version,
                }
            )
            if st_w != "ok" or resp_w.get("diagnostics"):
                errs.append(f"{cid}:rewrite_failed")
            else:
                rewritten_bytes = acc.blob(z, resp_w)
                rw_path = output / f"{cid}-rewritten.bcfzip"
                rw_path.write_bytes(rewritten_bytes)
                with zipfile.ZipFile(io.BytesIO(rewritten_bytes), "r") as zf:
                    names = set(zf.namelist())
                    markup_text = zf.read(f"{edited['topics'][0]['id']}/markup.bcf").decode("utf-8")
                if version == "2.1":
                    for needle in ("DocumentReference", "BimSnippet", "ReferenceLink"):
                        if needle not in markup_text:
                            errs.append(f"{cid}:lost_{needle}")
                    if "documents/ref_document.png" not in names or "project.bcfp" not in names:
                        errs.append(f"{cid}:lost_archive_files")
                else:
                    for needle in ("DocumentReferences", "BimSnippet", "ReferenceLinks"):
                        if needle not in markup_text:
                            errs.append(f"{cid}:lost_{needle}")
                    for req_file in ("documents.xml", "extensions.xml", "project.bcfp"):
                        if req_file not in names:
                            errs.append(f"{cid}:lost_{req_file}")
                rw_obs = output / f"{cid}-rewritten-ext.json"
                run_toolkit(tools, output, [version, str(rw_path), str(rw_obs)])
                rw_ext = normalize_external(json.loads(rw_obs.read_bytes()))
                if rw_ext["topics"][0]["title"] != edited["topics"][0]["title"]:
                    errs.append(f"{cid}:rewritten_title_mismatch")

            cases.append(
                {
                    "case": cid,
                    "version": version,
                    "kind": "public_sample",
                    "matched": not errs,
                    "errors": errs,
                    "sha256": entry["sha256"],
                }
            )

        # 2. Smino.Bcf.Toolkit 3.2.0 で新規生成した BCF 2.1 / 3.0 + 未知 XML + 文字コード変種
        summary["stage"] = "external_generated"
        for version in ("2.1", "3.0"):
            tag = version.replace(".", "")
            spec_path = output / f"gen-{tag}-spec.json"
            gen_path = output / f"gen-{tag}.bcf"
            write_json(spec_path, build_toolkit_spec(version))
            run_toolkit(tools, output, ["generate", version, str(spec_path), str(gen_path)])
            gen_bytes = gen_path.read_bytes()

            # 外部ツール自身の再読を基準にする
            obs_path = output / f"gen-{tag}-ext.json"
            run_toolkit(tools, output, [version, str(gen_path), str(obs_path)])
            ext_norm = normalize_external(json.loads(obs_path.read_bytes()))

            # 2a. 外部生成 UTF-8 の読み取り照合
            z.push(gen_path.name, gen_bytes)
            resp, review = bcf_read_review(gen_path.name)
            core_norm = normalize_core(review, version)
            errs = compare_normalized(ext_norm, core_norm, f"gen-{tag}")
            if resp.get("diagnostics"):
                errs.append(f"gen-{tag}:diagnostics")
            cases.append(
                {
                    "case": f"external-generated-{version}",
                    "version": version,
                    "kind": "external_generated",
                    "topics": len(core_norm["topics"]),
                    "matched": not errs,
                    "errors": errs,
                }
            )

            # 2b. 未知 XML 注入（読み取り + タイトル編集後の保持 + 外部ツール再読）
            unk_bytes = inject_unknown_xml(gen_bytes)
            unk_name = f"gen-{tag}-unknown.bcf"
            (output / unk_name).write_bytes(unk_bytes)
            z.push(unk_name, unk_bytes)
            resp_u, review_u = bcf_read_review(unk_name)
            errs_u = compare_normalized(ext_norm, normalize_core(review_u, version), f"unk-{tag}")
            if resp_u.get("diagnostics"):
                errs_u.append(f"unk-{tag}:diagnostics")

            edited_u = copy.deepcopy(review_u)
            for t in edited_u["topics"]:
                if t["id"] == TOPIC1_ID:
                    t["title"] = "未知XML保持の確認"
            edit_u_name = f"gen-{tag}-unknown-edited.json"
            z.push(edit_u_name, json_bytes(edited_u))
            st_uw, resp_uw = z.call(
                {
                    "op": "bcf_write",
                    "review": edit_u_name,
                    "original": unk_name,
                    "target": acc.TARGET,
                    "version": version,
                }
            )
            if st_uw != "ok" or resp_uw.get("diagnostics"):
                errs_u.append(f"unk-{tag}:rewrite_failed")
            else:
                rw_u_bytes = acc.blob(z, resp_uw)
                rw_u_path = output / f"gen-{tag}-unknown-rewritten.bcf"
                rw_u_path.write_bytes(rw_u_bytes)
                with zipfile.ZipFile(io.BytesIO(rw_u_bytes), "r") as zf:
                    m_text = zf.read(f"{TOPIC1_ID}/markup.bcf").decode("utf-8")
                    v_text = zf.read(f"{TOPIC1_ID}/viewpoint1.bcfv").decode("utf-8")
                for needle in (
                    'CustomAttr="keep-attr"',
                    "<VendorExtra>keep-topic-extra</VendorExtra>",
                    '<MarkupExtra code="42">keep-markup-extra</MarkupExtra>',
                    "DocumentReference" if version == "2.1" else "DocumentReferences",
                    "BimSnippet",
                    "Stage",
                ):
                    if needle not in m_text:
                        errs_u.append(f"unk-{tag}:lost_markup_{needle}")
                if "<ViewExtra>keep-view-extra</ViewExtra>" not in v_text:
                    errs_u.append(f"unk-{tag}:lost_view_extra")
                # 外部ツールでの再読も通ること
                rw_u_obs = output / f"gen-{tag}-unknown-rewritten-ext.json"
                run_toolkit(tools, output, [version, str(rw_u_path), str(rw_u_obs)])
            cases.append(
                {
                    "case": f"unknown-xml-{version}",
                    "version": version,
                    "kind": "unknown_xml",
                    "matched": not errs_u,
                    "errors": errs_u,
                }
            )

            # 2c. 文字コード変種（UTF-8 BOM / UTF-16LE / UTF-16BE / Shift_JIS）
            for enc_label, codec, bom, decl, editable in ENCODING_VARIANTS:
                enc_bytes = reencode_bcf_xml(gen_bytes, codec, bom, decl)
                enc_name = f"gen-{tag}-{enc_label}.bcf"
                (output / enc_name).write_bytes(enc_bytes)
                z.push(enc_name, enc_bytes)
                resp_e, review_e = bcf_read_review(enc_name)
                errs_e = compare_normalized(
                    ext_norm, normalize_core(review_e, version), f"enc-{tag}-{enc_label}"
                )
                if resp_e.get("diagnostics"):
                    errs_e.append(f"enc-{tag}-{enc_label}:read_diagnostics")

                # 未編集のまま bcf_write すれば全文字コードで原本バイト列を保持して成功する
                keep_name = f"gen-{tag}-{enc_label}-keep.json"
                z.push(keep_name, json_bytes(review_e))
                st_k, resp_k = z.call(
                    {
                        "op": "bcf_write",
                        "review": keep_name,
                        "original": enc_name,
                        "target": acc.TARGET,
                        "version": version,
                    }
                )
                if st_k != "ok" or resp_k.get("diagnostics"):
                    errs_e.append(f"enc-{tag}-{enc_label}:unchanged_write_failed")

                # タイトルを変更して bcf_write: UTF-8 BOM は成功、UTF-16 / Shift_JIS は bcf.encoding.unsupported で拒否
                edited_e = copy.deepcopy(review_e)
                edited_e["topics"][0]["title"] = "編集テスト"
                ed_name = f"gen-{tag}-{enc_label}-edit.json"
                z.push(ed_name, json_bytes(edited_e))
                st_ed, resp_ed = z.call(
                    {
                        "op": "bcf_write",
                        "review": ed_name,
                        "original": enc_name,
                        "target": acc.TARGET,
                        "version": version,
                    }
                )
                diag_codes = [d["code"] for d in resp_ed.get("diagnostics", [])]
                if editable:
                    if st_ed != "ok" or diag_codes:
                        errs_e.append(f"enc-{tag}-{enc_label}:expected_editable")
                else:
                    if st_ed == "ok" or "bcf.encoding.unsupported" not in diag_codes:
                        errs_e.append(f"enc-{tag}-{enc_label}:expected_encoding_unsupported")
                cases.append(
                    {
                        "case": f"encoding-{enc_label}-{version}",
                        "version": version,
                        "kind": "encoding",
                        "encoding": enc_label,
                        "matched": not errs_e,
                        "errors": errs_e,
                    }
                )
    finally:
        try:
            z.close()
        finally:
            timeout.cancel()

    if z.child.returncode != 0:
        raise ValueError("cli.exit")
    summary["cases"] = cases
    summary["matched"] = all(c["matched"] for c in cases)
    summary["complete"] = len(cases) == 14
    summary["stage"] = "complete"
    return 0 if summary["matched"] and summary["complete"] else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", required=True, type=Path)
    parser.add_argument("--tools", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    exe = args.cli.resolve(strict=True)
    tools = args.tools.resolve(strict=True)
    output = prepare.new_folder(args.out)
    summary = {
        "complete": False,
        "matched": False,
        "python": platform.python_version(),
        "os": platform.system(),
    }
    try:
        code = run(exe, tools, output, summary)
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
                "cases": len(summary.get("cases", [])),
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
