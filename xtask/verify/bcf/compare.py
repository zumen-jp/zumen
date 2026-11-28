"""BCF の公開 API の観測を、入力のレシピから定めた値と照らす。"""

import base64
import hashlib
import math


def sha(data):
    return hashlib.sha256(data).hexdigest()


def expected(acc, version, mixed_cameras, snapshots):
    topics = []
    # expected_cases は入力の作成に使う定数であり、コアや外部実装の観測ではない。
    for number, item in enumerate(acc.expected_cases(None), 1):
        camera = dict(acc.CAMERA)
        if mixed_cameras and number % 2 == 0:
            camera = {"projection": "orthographic", "position": [-5, 1.5, 1.5], "direction": [1, 0, 0], "up": [0, 0, 1], "width": 12}
        view = acc.guid(number, "view")
        topics.append({"id": item["id"], "title": item["title"], "description": item["description"], "kind": "Issue",
                       "status": item["status"].title(), "author": acc.AUTHOR, "created": acc.DATE,
                       "comments": [{"id": acc.guid(number, "comment"), "author": acc.AUTHOR, "date": acc.DATE, "text": item["comment"], "location": view}],
                       "locations": [{"id": view, "camera": camera, "selected": item["selected"], "visible": [True, []],
                                      "clips": [], "aspectRatio": 1.0 if version == "3.0" else None,
                                      "snapshotSha256": sha(acc.snapshot()) if snapshots else None}]})
    return {"version": version, "topics": topics}


def mm_aspect_specs(acc):
    """mm 単位・16:9 / 4:3 の透視・平行投影カメラと切断面の固定レシピ。"""
    return [
        {
            "number": 11,
            "title": "mm 16:9 透視投影",
            "description": "mm 単位・16:9 の透視投影カメラと 2 枚の切断面",
            "status": "open",
            "comment": "16:9 透視投影の往復確認",
            "selected": [acc.ELEMENT],
            "visible": [True, []],
            "camera_mm": {
                "projection": "perspective",
                "position": [-5000.0, 2500.0, 1500.0],
                "direction": [1.0, 0.0, 0.0],
                "up": [0.0, 0.0, 1.0],
                "field_of_view": 55.0,
                "aspect_ratio": 16.0 / 9.0,
                "unit": "millimeter",
            },
            "camera_m": {
                "projection": "perspective",
                "position": [-5.0, 2.5, 1.5],
                "direction": [1.0, 0.0, 0.0],
                "up": [0.0, 0.0, 1.0],
                "field_of_view": 55.0,
            },
            "aspect": 16.0 / 9.0,
            "clips_mm": [
                {"point": [0.0, 0.0, 1200.0], "normal": [0.0, 0.0, 1.0]},
                {"point": [2500.0, -1000.0, 500.0], "normal": [-1.0, 0.0, 0.0]},
            ],
            "clips_m": [
                {"point": [0.0, 0.0, 1.2], "normal": [0.0, 0.0, 1.0]},
                {"point": [2.5, -1.0, 0.5], "normal": [-1.0, 0.0, 0.0]},
            ],
        },
        {
            "number": 12,
            "title": "mm 4:3 透視投影",
            "description": "mm 単位・4:3 の透視投影カメラと切断面",
            "status": "resolved",
            "comment": "4:3 透視投影の往復確認",
            "selected": [],
            "visible": [True, []],
            "camera_mm": {
                "projection": "perspective",
                "position": [3000.0, -4000.0, 2250.0],
                "direction": [-1.0, 1.0, 0.0],
                "up": [0.0, 0.0, 1.0],
                "field_of_view": 45.0,
                "aspect_ratio": 4.0 / 3.0,
                "unit": "millimeter",
            },
            "camera_m": {
                "projection": "perspective",
                "position": [3.0, -4.0, 2.25],
                "direction": [-1.0, 1.0, 0.0],
                "up": [0.0, 0.0, 1.0],
                "field_of_view": 45.0,
            },
            "aspect": 4.0 / 3.0,
            "clips_mm": [{"point": [1500.0, -1000.0, 500.0], "normal": [0.0, 1.0, 0.0]}],
            "clips_m": [{"point": [1.5, -1.0, 0.5], "normal": [0.0, 1.0, 0.0]}],
        },
        {
            "number": 13,
            "title": "mm 16:9 平行投影",
            "description": "mm 単位・16:9 の平行投影カメラ（幅 16000 mm・縦尺度 9 m）と切断面",
            "status": "closed",
            "comment": "16:9 平行投影の往復確認",
            "selected": [acc.ELEMENT],
            "visible": [False, [acc.ELEMENT]],
            "camera_mm": {
                "projection": "orthographic",
                "position": [0.0, 0.0, 10000.0],
                "direction": [0.0, 0.0, -1.0],
                "up": [0.0, 1.0, 0.0],
                "width": 16000.0,
                "aspect_ratio": 16.0 / 9.0,
                "unit": "millimeter",
            },
            "camera_m": {
                "projection": "orthographic",
                "position": [0.0, 0.0, 10.0],
                "direction": [0.0, 0.0, -1.0],
                "up": [0.0, 1.0, 0.0],
                "width": 9.0,
            },
            "aspect": 16.0 / 9.0,
            "clips_mm": [{"point": [0.0, 3000.0, 0.0], "normal": [0.0, -1.0, 0.0]}],
            "clips_m": [{"point": [0.0, 3.0, 0.0], "normal": [0.0, -1.0, 0.0]}],
        },
        {
            "number": 14,
            "title": "mm 4:3 平行投影",
            "description": "mm 単位・4:3 の平行投影カメラ（幅 12000 mm・縦尺度 9 m）と切断面",
            "status": "open",
            "comment": "4:3 平行投影の往復確認",
            "selected": [acc.ELEMENT],
            "visible": [True, []],
            "camera_mm": {
                "projection": "orthographic",
                "position": [-8000.0, 0.0, 4000.0],
                "direction": [1.0, 0.0, 0.0],
                "up": [0.0, 0.0, 1.0],
                "width": 12000.0,
                "aspect_ratio": 4.0 / 3.0,
                "unit": "millimeter",
            },
            "camera_m": {
                "projection": "orthographic",
                "position": [-8.0, 0.0, 4.0],
                "direction": [1.0, 0.0, 0.0],
                "up": [0.0, 0.0, 1.0],
                "width": 9.0,
            },
            "aspect": 4.0 / 3.0,
            "clips_mm": [{"point": [500.0, 0.0, 2000.0], "normal": [0.0, 0.0, 1.0]}],
            "clips_m": [{"point": [0.5, 0.0, 2.0], "normal": [0.0, 0.0, 1.0]}],
        },
    ]


def mm_aspect_review(acc, reference):
    """mm 単位・16:9 / 4:3 の入力 Review 文書を組み立てる。"""
    topics = []
    for spec in mm_aspect_specs(acc):
        num = spec["number"]
        view = acc.guid(num, "view")
        topics.append({
            "id": acc.guid(num, "topic"),
            "title": spec["title"],
            "description": spec["description"],
            "kind": "Issue",
            "status": spec["status"],
            "author": acc.AUTHOR,
            "created": acc.DATE,
            "comments": [{
                "id": acc.guid(num, "comment"),
                "author": acc.AUTHOR,
                "date": acc.DATE,
                "text": spec["comment"],
                "location": view,
            }],
            "locations": [{
                "id": view,
                "target": acc.TARGET,
                "kind": "3d",
                "camera": dict(spec["camera_mm"]),
                "selected": [{"id": elem} for elem in spec["selected"]],
                "visible": spec["visible"][0],
                "exceptions": [{"id": elem} for elem in spec["visible"][1]],
                "clips": [dict(c) for c in spec["clips_mm"]],
            }],
        })
    return {**reference, "topics": topics}


def expected_mm_aspect(acc, version):
    """mm 単位・16:9 / 4:3 の外部実装（BCF メートル）向け期待値。"""
    topics = []
    for spec in mm_aspect_specs(acc):
        num = spec["number"]
        view = acc.guid(num, "view")
        topics.append({
            "id": acc.guid(num, "topic"),
            "title": spec["title"],
            "description": spec["description"],
            "kind": "Issue",
            "status": spec["status"].title(),
            "author": acc.AUTHOR,
            "created": acc.DATE,
            "comments": [{
                "id": acc.guid(num, "comment"),
                "author": acc.AUTHOR,
                "date": acc.DATE,
                "text": spec["comment"],
                "location": view,
            }],
            "locations": [{
                "id": view,
                "camera": dict(spec["camera_m"]),
                "selected": sorted(spec["selected"]),
                "visible": [spec["visible"][0], sorted(spec["visible"][1])],
                "clips": [dict(c) for c in spec["clips_m"]],
                "aspectRatio": spec["aspect"] if version == "3.0" else None,
                "snapshotSha256": None,
            }],
        })
    return {"version": version, "topics": sorted(topics, key=lambda item: item["id"])}


def expected_mm_aspect_core(acc, version):
    """mm 単位・16:9 / 4:3 を bcf_read(unit=millimeter) で読み戻した期待値。"""
    topics = []
    for spec in mm_aspect_specs(acc):
        num = spec["number"]
        view = acc.guid(num, "view")
        cam = dict(spec["camera_mm"])
        if version == "2.1":
            cam.pop("aspect_ratio", None)
            if cam["projection"] == "orthographic":
                # BCF 2.1 は AspectRatio を持たないため縦の尺度（mm）が戻る
                cam["width"] = spec["camera_m"]["width"] * 1000.0
        topics.append({
            "id": acc.guid(num, "topic"),
            "title": spec["title"],
            "description": spec["description"],
            "kind": "Issue",
            "status": spec["status"].title(),
            "author": acc.AUTHOR,
            "created": acc.DATE,
            "comments": [{
                "id": acc.guid(num, "comment"),
                "author": acc.AUTHOR,
                "date": acc.DATE,
                "text": spec["comment"],
                "location": view,
            }],
            "locations": [{
                "id": view,
                "target": acc.TARGET,
                "camera": cam,
                "selected": sorted(spec["selected"]),
                "visible": [spec["visible"][0], sorted(spec["visible"][1])],
                "clips": [dict(c) for c in spec["clips_mm"]],
            }],
        })
    return {"version": version, "topics": sorted(topics, key=lambda item: item["id"])}


def vector(point):
    return [point[key] for key in ("X", "Y", "Z")]


def external_values(document):
    version = document["Version"]["VersionId"]
    if version not in ("2.1", "3.0"):
        raise ValueError("version")
    topics = []
    for markup in document["Markups"]:
        topic = markup["Topic"]
        views = markup.get("Viewpoints", []) if version == "2.1" else topic.get("Viewpoints", [])
        comments = markup.get("Comment", []) if version == "2.1" else topic.get("Comments", [])
        locations = []
        for view in views:
            data = view["VisualizationInfo"]
            perspective, orthographic = data.get("PerspectiveCamera"), data.get("OrthogonalCamera")
            if bool(perspective) == bool(orthographic):
                raise ValueError("camera")
            camera = perspective or orthographic
            shape = {"projection": "perspective" if perspective else "orthographic", "position": vector(camera["CameraViewPoint"]),
                     "direction": vector(camera["CameraDirection"]), "up": vector(camera["CameraUpVector"])}
            shape["field_of_view" if perspective else "width"] = camera["FieldOfView" if perspective else "ViewToWorldScale"]
            components = data["Components"]
            visibility = components["Visibility"]
            image = view.get("snapshot_data")
            clips = [{"point": vector(plane["Location"]), "normal": vector(plane["Direction"])}
                     for plane in (data.get("ClippingPlanes") or [])]
            locations.append({"id": view["Guid"], "visualizationId": data["Guid"], "camera": shape,
                              "selected": sorted(item["IfcGuid"] for item in components.get("Selection", [])),
                              "visible": [visibility["DefaultVisibility"], sorted(item["IfcGuid"] for item in visibility.get("Exceptions", []))],
                              "clips": clips,
                              "aspectRatio": camera.get("AspectRatio"), "snapshotSha256": sha(base64.b64decode(image["Data"], validate=True)) if image else None})
        for location in locations:
            if location.pop("visualizationId") != location["id"]:
                raise ValueError("viewpoint.reference")
        topics.append({"id": topic["Guid"], "title": topic["Title"], "description": topic["Description"], "kind": topic["TopicType"],
                       "status": topic["TopicStatus"], "author": topic["CreationAuthor"], "created": topic["CreationDate"],
                       "comments": sorted([{"id": item["Guid"], "author": item["Author"], "date": item["Date"],
                                            "text": item["CommentProperty"], "location": item["Viewpoint"]["Guid"]} for item in comments], key=lambda item: item["id"]),
                       "locations": sorted(locations, key=lambda item: item["id"])})
    return {"version": version, "topics": sorted(topics, key=lambda item: item["id"])}


def core_values(review, version):
    topics = []
    for topic in review["topics"]:
        locations = []
        for location in topic["locations"]:
            if location["kind"] != "3d":
                raise ValueError("location.kind")
            locations.append({"id": location["id"], "target": location["target"], "camera": location["camera"],
                              "selected": sorted(item["id"] for item in location.get("selected", [])),
                              "visible": [location["visible"], sorted(item["id"] for item in location.get("exceptions", []))],
                              "clips": [{"point": cl["point"], "normal": cl["normal"]} for cl in location.get("clips", [])]})
        topics.append({"id": topic["id"], "title": topic["title"], "description": topic["description"], "kind": topic["kind"],
                       "status": topic.get("status_label", topic["status"].title()), "author": topic["author"], "created": topic["created"],
                       "comments": sorted([{key: item[key] for key in ("id", "author", "date", "text", "location")} for item in topic["comments"]], key=lambda item: item["id"]),
                       "locations": sorted(locations, key=lambda item: item["id"])})
    return {"version": version, "topics": sorted(topics, key=lambda item: item["id"])}


def differences(wanted, observed, path=""):
    # 座標は整数と実数の同じ値を許す。真偽値を数値として扱わない。
    if type(wanted) in (int, float) and type(observed) in (int, float):
        return [] if math.isfinite(observed) and math.isclose(wanted, observed, rel_tol=1e-12, abs_tol=1e-12) else [path + ":value"]
    if type(wanted) is not type(observed):
        return [path + ":type"]
    if isinstance(wanted, dict):
        errors = [path + ":keys"] if wanted.keys() != observed.keys() else []
        for key in sorted(wanted.keys() & observed.keys()):
            errors.extend(differences(wanted[key], observed[key], path + "/" + key))
        return errors
    if isinstance(wanted, list):
        errors = [path + ":length"] if len(wanted) != len(observed) else []
        for index, (left, right) in enumerate(zip(wanted, observed)):
            errors.extend(differences(left, right, path + "/" + str(index)))
        return errors
    return [] if wanted == observed else [path + ":value"]


def compare_external(wanted, document):
    try:
        observed = external_values(document)
        errors = differences(wanted, observed)
        return {"matched": not errors, "differences": errors, "observed": observed}
    except (KeyError, TypeError, ValueError) as error:
        return {"matched": False, "differences": ["observation:" + type(error).__name__]}


def compare_core(wanted, response, review, reference, core_expected=None):
    expected_response = {"v": 1, "result": {"version": wanted["version"], "topics": len(wanted["topics"])}, "diagnostics": []}
    actual_response = {key: value for key, value in response.items() if key != "blobs"}
    errors = differences(expected_response, actual_response, "response")
    errors.extend(differences(reference, {key: value for key, value in review.items() if key != "topics"}, "reference"))
    # 画像は Review に持たないため外部観測で確かめる。3.0 の縦横比は Review の camera.aspect_ratio で確かめる。
    if core_expected is None:
        topics = []
        for topic in wanted["topics"]:
            locs = []
            for location in topic["locations"]:
                camera = dict(location["camera"])
                if location.get("aspectRatio") is not None:
                    camera["aspect_ratio"] = location["aspectRatio"]
                locs.append({
                    "target": "model",
                    **{key: value for key, value in location.items() if key not in ("aspectRatio", "snapshotSha256")},
                    "camera": camera,
                })
            topics.append({**topic, "locations": locs})
        core_expected = {"version": wanted["version"], "topics": topics}
    try:
        observed = core_values(review, wanted["version"])
        errors.extend(differences(core_expected, observed, "review"))
        return {"matched": not errors, "differences": errors, "observed": observed}
    except (KeyError, TypeError, ValueError) as error:
        return {"matched": False, "differences": [*errors, "review:" + type(error).__name__]}
