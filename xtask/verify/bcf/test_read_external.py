"""xtask/verify/bcf/read_external.py の正規化・比較器が不一致を検出できることを確かめる。"""

import copy
import importlib.util
from pathlib import Path
import unittest

HERE = Path(__file__).resolve().parent


def load_mod():
    spec = importlib.util.spec_from_file_location("bcf_read_external", HERE / "read_external.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


mod = load_mod()


class ReadExternalTests(unittest.TestCase):
    def _sample(self):
        ext = mod.normalize_external(mod.build_toolkit_spec("3.0"))
        core_review = {
            "topics": [
                {
                    "id": mod.TOPIC1_ID,
                    "title": "壁の干渉と切断面",
                    "description": "切断面・色・文書参照を確認する指摘",
                    "kind": "Clash",
                    "status": "open",
                    "priority": "High",
                    "labels": ["構造", "確認待ち"],
                    "assignee": "assignee-a@example.invalid",
                    "author": "author-a@example.invalid",
                    "modified_by": "editor-a@example.invalid",
                    "related": [mod.TOPIC2_ID],
                    "comments": [
                        {
                            "id": mod.COMM1_ID,
                            "author": "author-a@example.invalid",
                            "text": "切断面と色付けを確認しました。",
                            "location": mod.VIEW1_ID,
                        }
                    ],
                    "locations": [
                        {
                            "id": mod.VIEW1_ID,
                            "camera": {
                                "projection": "perspective",
                                "position": [-5.0, 2.5, 1.5],
                                "direction": [1.0, 0.0, 0.0],
                                "up": [0.0, 0.0, 1.0],
                                "field_of_view": 60.0,
                                "aspect_ratio": 1.5,
                            },
                            "selected": [{"id": mod.WALL_GUID}],
                            "visible": False,
                            "exceptions": [{"id": mod.WALL_GUID}, {"id": mod.OTHER_GUID}],
                            "colored": [
                                {"color": "#40E0D0", "elements": [{"id": mod.WALL_GUID}]},
                                {"color": "#80FF3300", "elements": [{"id": mod.THIRD_GUID}]},
                            ],
                            "clips": [
                                {"point": [0.0, 0.0, 1.2], "normal": [0.0, 0.0, 1.0]},
                                {"point": [2.5, 0.0, 0.0], "normal": [-1.0, 0.0, 0.0]},
                            ],
                        }
                    ],
                },
                {
                    "id": mod.TOPIC2_ID,
                    "title": "平行投影と独自状態",
                    "description": "独自状態ラベルを保持する指摘",
                    "kind": "Comment",
                    "status": "open",
                    "status_label": "InReview",
                    "author": "author-b@example.invalid",
                    "comments": [
                        {
                            "id": mod.COMM2_ID,
                            "author": "author-b@example.invalid",
                            "text": "視点なしコメント",
                        }
                    ],
                    "locations": [
                        {
                            "id": mod.VIEW2_ID,
                            "camera": {
                                "projection": "orthographic",
                                "position": [0.0, 0.0, 10.0],
                                "direction": [0.0, 0.0, -1.0],
                                "up": [0.0, 1.0, 0.0],
                                "width": 22.5,
                                "aspect_ratio": 1.5,
                            },
                            "selected": [],
                            "visible": True,
                            "exceptions": [{"id": mod.OTHER_GUID}],
                            "colored": [],
                            "clips": [{"point": [0.0, 3.0, 0.0], "normal": [0.0, -1.0, 0.0]}],
                        }
                    ],
                },
            ]
        }
        return ext, mod.normalize_core(core_review, "3.0")

    def test_exact_match(self):
        ext, core = self._sample()
        self.assertEqual(mod.compare_normalized(ext, core), [])

    def test_detects_clipping_plane_diff(self):
        ext, core = self._sample()
        mut = copy.deepcopy(core)
        mut["topics"][0]["locations"][0]["clips"][0]["point"][2] = 9.9
        self.assertNotEqual(mod.compare_normalized(ext, mut), [])

    def test_detects_color_diff(self):
        ext, core = self._sample()
        mut = copy.deepcopy(core)
        mut["topics"][0]["locations"][0]["colored"][0]["color"] = "#FFFFFF"
        self.assertNotEqual(mod.compare_normalized(ext, mut), [])

    def test_detects_visibility_exception_diff(self):
        ext, core = self._sample()
        mut = copy.deepcopy(core)
        mut["topics"][0]["locations"][0]["exceptions"].pop()
        self.assertNotEqual(mod.compare_normalized(ext, mut), [])

    def test_detects_custom_status_label_diff(self):
        ext, core = self._sample()
        mut = copy.deepcopy(core)
        mut["topics"][1]["status_raw"] = "Open"
        self.assertNotEqual(mod.compare_normalized(ext, mut), [])

    def test_detects_aspect_ratio_diff(self):
        ext, core = self._sample()
        mut = copy.deepcopy(core)
        mut["topics"][0]["locations"][0]["camera"]["aspect_ratio"] = 2.0
        self.assertNotEqual(mod.compare_normalized(ext, mut), [])


if __name__ == "__main__":
    unittest.main()
