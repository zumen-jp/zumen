"""verify_inferred.py の AutoCAD なしで検証できる範囲の単体テスト。

使い方:
    python -I -m unittest discover -s xtask/verify/dwg156 -p 'test_verify_inferred.py'
"""

from __future__ import annotations

import math
from pathlib import Path
import sys
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import verify_inferred as v  # noqa: E402


class SeedAndScriptTest(unittest.TestCase):
    def test_seed_dxf_is_valid_ascii_pairs_with_all_10_categories(self) -> None:
        raw = v.build_seed_dxf()
        text = raw.decode("ascii")
        lines = text.splitlines()
        self.assertEqual(len(lines) % 2, 0)
        self.assertEqual(lines[:2], ["0", "SECTION"])
        self.assertEqual(lines[-2:], ["0", "EOF"])
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "seed.dxf"
            p.write_bytes(raw)
            objs = v.parse_dxf_objects(p)
        # 全 10 領域の代表ハンドルが存在することを確かめる
        expected = {
            "201", "202", "203",  # UCS (346 含む)
            "210", "211", "212",  # VPORT (71 bit 8, 345/346)
            "220", "221", "222", "223", "224",  # VIEW (71 bits 1/2/4/16, 345/346)
            "230", "238",  # MLINESTYLE flags
            "250",  # XRECORD (160..169, 1010..1013)
            "23", "24",  # LAYOUT (345/346)
            "301", "302", "303", "304", "305",  # TEXT DataFlags
            "311", "312", "313",  # TRACE
            "321", "322", "323",  # POINT angle 50
            "331", "332", "333",  # VIEWPORT snap/twist 50/51
            "341", "342", "343", "344", "345", "346", "347", "348", "349", "34A", "34B",  # HATCH
            "350", "351", "352", "355", "360", "370",  # 2D POLYLINE & 3D Mesh
        }
        self.assertTrue(expected.issubset(objs.keys()), expected - set(objs.keys()))
        self.assertEqual(v.dxf_values(objs["250"], 160), ["5000000000"])
        self.assertEqual(v.dxf_values(objs["250"], 1010), ["1.25"])
        self.assertEqual(v.dxf_values(objs["346"], 47), ["0.25"])

    def test_script_builder_rejects_empty_and_non_ascii(self) -> None:
        script = v.build_script(["_.AUDIT _N"])
        self.assertTrue(script.isascii())
        self.assertTrue(script.endswith("_.QUIT _Y\r\n"))
        for line in script.split("\r\n")[:-1]:
            self.assertTrue(line.strip())
        with self.assertRaises(ValueError):
            v.build_script([""])
        with self.assertRaises(ValueError):
            v.build_script(['(princ "日本語")'])

    def test_elliptic_polar_to_param_and_area_formulas(self) -> None:
        # 45°..135°, a=20, ratio=0.5 (b=10): t1=atan(2), t2=pi-atan(2), sin(t2-t1)=4/5
        area = v.ellipse_segment_area(20.0, 0.5, 45.0, 135.0)
        expected = 100.0 * (math.pi - 2.0 * math.atan(2.0) - 0.8)
        self.assertAlmostEqual(area, expected, places=12)
        # 全周・負角・折り返しでも連続に換算する
        self.assertAlmostEqual(v.polar_deg_to_param_rad(360.0, 0.5), 2.0 * math.pi, places=12)
        self.assertAlmostEqual(v.polar_deg_to_param_rad(-30.0, 0.5), -v.polar_deg_to_param_rad(30.0, 0.5), places=12)
        self.assertAlmostEqual(
            v.polar_deg_to_param_rad(390.0, 0.5),
            2.0 * math.pi + v.polar_deg_to_param_rad(30.0, 0.5),
            places=12,
        )

    def test_verify_roundtrip_dxf_accepts_expected_and_catches_mismatch(self) -> None:
        area = v.ellipse_segment_area(20.0, 0.5, 45.0, 135.0)
        dxf_bytes = v.encode_dxf([
            (0, "SECTION"), (2, "TABLES"),
            (0, "VPORT"), (5, "210"), (71, 14),
            (0, "VIEW"), (5, "220"), (71, 23),
            (0, "VIEW"), (5, "901"), (2, "V_ADD_NAMED"), (345, "202"),
            (0, "VIEW"), (5, "902"), (2, "V_ADD_BASE"), (346, "201"),
            (0, "ENDSEC"),
            (0, "SECTION"), (2, "ENTITIES"),
            (0, "TEXT"), (5, "301"), (1, "EDITED_TXT"), (30, "9.5"), (41, "1.25"), (50, "45.0"), (51, "20.0"), (71, 6),
            (0, "TRACE"), (5, "312"), (10, "22.0"), (30, "6.5"), (39, "3.5"),
            (0, "POINT"), (5, "321"), (50, "82.5"),
            (0, "VIEWPORT"), (5, "332"), (50, "35.0"), (51, "125.0"),
            (0, "HATCH"), (5, "343"), (50, "45.0"), (51, "135.0"),
            (0, "HATCH"), (5, "346"), (47, "0.5"),
            (0, "VERTEX"), (5, "351"), (40, "2.5"), (41, "2.5"), (42, "0.75"),
            (0, "VERTEX"), (5, "352"), (50, "55.0"),
            (0, "VERTEX"), (5, "365"), (30, "6.5"),
            (0, "ENDSEC"),
            (0, "SECTION"), (2, "OBJECTS"),
            (0, "MLINESTYLE"), (5, "230"), (70, 1635), (51, "60.0"), (52, "120.0"),
            (0, "XRECORD"), (5, "250"), (160, 7777777777), (1010, "11.25"), (1020, "22.5"), (1030, "33.75"),
            (0, "ENDSEC"),
            (0, "EOF"),
        ])
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "rt.dxf"
            p.write_bytes(dxf_bytes)
            v.verify_roundtrip_dxf("r2018", p, area, {"220": "23"})
            # 面積の食い違いを検出すること
            with self.assertRaises(AssertionError):
                v.verify_roundtrip_dxf("r2018", p, area + 1.0, {"220": "23"})
            # R2000 では XRECORD 160 なしでも通ること（1010 は検査する）
            p_r2000 = Path(tmp) / "rt2000.dxf"
            p_r2000.write_bytes(dxf_bytes.replace(b"160\n7777777777\n", b""))
            v.verify_roundtrip_dxf("r2000", p_r2000, area, {"220": "23"})


if __name__ == "__main__":
    unittest.main()
