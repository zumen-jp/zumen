"""xtask/verify/ids/facets.py の比較器が、各不一致を落とさず検出することを確かめる。"""

import copy
import importlib.util
from pathlib import Path
import unittest

HERE = Path(__file__).resolve().parent


def load_facets():
    spec = importlib.util.spec_from_file_location("ids_facets", HERE / "facets.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


facets = load_facets()


def sample_pair():
    external = {
        "schema": "IFC4",
        "specifications": [
            {
                "name": "prop-label-enum",
                "status": "failed",
                "applicable": ["0000000000000000000100", "0000000000000000000101"],
                "failed": ["0000000000000000000101"],
            },
            {
                "name": "attr-door-height-mm-si",
                "status": "failed",
                "applicable": ["0000000000000000000111"],
                "failed": ["0000000000000000000111"],
            },
        ],
    }
    core = {
        "result": {
            "specifications": [
                {
                    "name": "prop-label-enum",
                    "status": "failed",
                    "applicable": 2,
                    "failed": 1,
                    "unsupported": 0,
                },
                {
                    "name": "attr-door-height-mm-si",
                    "status": "passed",
                    "applicable": 1,
                    "failed": 0,
                    "unsupported": 0,
                },
            ],
            "findings": [
                {
                    "specification": "prop-label-enum",
                    "diagnostic": {
                        "code": "ids.requirement.invalid",
                        "at": [{"id": "0000000000000000000101"}],
                    },
                }
            ],
        }
    }
    return external, core


class CompareCaseTests(unittest.TestCase):
    def test_exact_and_documented_diff_match(self):
        ext, core = sample_pair()
        res = facets.compare_case("c1", ext, core)
        self.assertTrue(res["matched"])
        self.assertEqual(res["exactMatches"], 1)
        self.assertEqual(len(res["documentedDiffs"]), 1)

    def test_detects_status_mismatch(self):
        ext, core = sample_pair()
        core["result"]["specifications"][0]["status"] = "passed"
        res = facets.compare_case("c1", ext, core)
        self.assertFalse(res["matched"])
        self.assertIn("c1/prop-label-enum:status", res["errors"])

    def test_detects_failed_id_mismatch(self):
        ext, core = sample_pair()
        core["result"]["findings"][0]["diagnostic"]["at"] = [{"id": "0000000000000000000100"}]
        res = facets.compare_case("c1", ext, core)
        self.assertFalse(res["matched"])
        self.assertIn("c1/prop-label-enum:failed_ids", res["errors"])

    def test_detects_unexpected_unsupported(self):
        ext, core = sample_pair()
        core["result"]["specifications"][0]["unsupported"] = 1
        res = facets.compare_case("c1", ext, core)
        self.assertFalse(res["matched"])
        self.assertIn("c1/prop-label-enum:unexpected_unsupported", res["errors"])

    def test_detects_applicable_count_mismatch(self):
        ext, core = sample_pair()
        core["result"]["specifications"][0]["applicable"] = 3
        res = facets.compare_case("c1", ext, core)
        self.assertFalse(res["matched"])
        self.assertIn("c1/prop-label-enum:applicable_count", res["errors"])

    def test_detects_documented_diff_drift(self):
        ext, core = sample_pair()
        ext_changed = copy.deepcopy(ext)
        ext_changed["specifications"][1]["status"] = "passed"
        res = facets.compare_case("c1", ext_changed, core)
        self.assertFalse(res["matched"])
        self.assertIn("c1/attr-door-height-mm-si:documented_diff_changed", res["errors"])


if __name__ == "__main__":
    unittest.main()
