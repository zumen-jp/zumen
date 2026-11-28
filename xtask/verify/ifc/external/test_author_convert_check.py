"""author_convert_check.py の比較関数が、検証エラー・体積・高さ・FreeCAD 形状差を検出することを確かめる。"""

import copy
import importlib.util
from pathlib import Path
import unittest

HERE = Path(__file__).resolve().parent


def load_mod():
    spec = importlib.util.spec_from_file_location("author_convert_check", HERE / "author_convert_check.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


mod = load_mod()


class AuthorConvertCheckTests(unittest.TestCase):
    def _sample_obs(self, stage="changed"):
        exp = mod.EXPECTED_AUTHOR[stage]
        return {
            "schema": "IFC4X3",
            "validationErrors": 0,
            "validationWarnings": 0,
            "geomOk": exp["geom_ok"],
            "geomFail": 0,
            "vols": dict(exp["vols"]),
            "zMm": dict(exp["z_mm"]),
            "materials": ["Concrete", "Insulation", "Steel"],
            "psets": {
                "W2000": {
                    "Pset_WallCommon": {"IsExternal": True},
                    "Zumen_Verify": {"Code": "W-01"},
                    "Qto_WallBaseQuantities": {"Length": 6500.0},
                }
            },
        }

    def test_author_passes_valid_observation(self):
        obs = self._sample_obs("changed")
        self.assertEqual(mod.check_author_observation(obs, "changed", require_extra_props=True), [])

    def test_author_catches_volume_and_z_and_validation_errors(self):
        obs = self._sample_obs("changed")
        obs["validationErrors"] = 1
        obs["vols"]["W2000"] = 9.999
        obs["zMm"]["0000000000000000001002"] = 3000.0
        errs = mod.check_author_observation(obs, "changed", require_extra_props=True)
        self.assertIn("validation_errors", errs)
        self.assertIn("vol:W2000", errs)
        self.assertIn("z:0000000000000000001002", errs)

    def test_author_catches_missing_property_and_quantity(self):
        obs = self._sample_obs("changed")
        obs["psets"]["W2000"]["Qto_WallBaseQuantities"]["Length"] = 1234.0
        obs["psets"]["W2000"]["Pset_WallCommon"]["IsExternal"] = False
        errs = mod.check_author_observation(obs, "changed", require_extra_props=True)
        self.assertIn("qto:Length", errs)
        self.assertIn("prop:IsExternal", errs)

    def test_freecad_author_catches_dimension_and_volume_drift(self):
        fc_case = {
            "totalSolids": 16,
            "totalVolumeM3": 36.3383,
            "expandedObjects": 22,
            "exportedBytes": 20000,
            "named": copy.deepcopy(mod.EXPECTED_AUTHOR["changed"]["fc_named"]),
        }
        self.assertEqual(mod.check_freecad_author(fc_case, "changed"), [])
        fc_bad = copy.deepcopy(fc_case)
        fc_bad["named"]["W2000"]["xyMm"] = [6000.0, 200.0]
        fc_bad["totalVolumeM3"] = 34.5565
        errs = mod.check_freecad_author(fc_bad, "changed")
        self.assertIn("fc_total_volume", errs)
        self.assertIn("fc_named:W2000", errs)

    def test_freecad_convert_parity_catches_cross_schema_drift(self):
        a = {"id": "conv_gni_ifc2x3", "totalSolids": 6, "totalFaces": 7237, "totalVolumeM3": 387.9383, "dimsMm": [19087.5, 39060.0, 13400.0]}
        b = {**a, "id": "conv_gni_ifc4x3"}
        self.assertEqual(mod.check_freecad_convert_parity([a, b]), [])
        b_bad = {**b, "totalFaces": 7200}
        self.assertIn("fc_parity:conv_gni_ifc4x3:totalFaces", mod.check_freecad_convert_parity([a, b_bad]))


if __name__ == "__main__":
    unittest.main()
