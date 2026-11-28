"""SIMA 独立パーサーの単体テスト。"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check  # noqa: E402


class TestSimaIndependentParser(unittest.TestCase):
    def test_parses_shift_jis_with_g99(self) -> None:
        src = (
            "G00,01,試験地区,\r\n"
            "A00,\r\n"
            "A01,1,P1,100.0,200.0,10.5,\r\n"
            "A01,2,P2,110.0,200.0,,\r\n"
            "A01,3,P3,110.0,220.0,11.0,\r\n"
            "A99,\r\n"
            "D00,1,1号地,1,\r\n"
            "B01,1,P1,\r\n"
            "B01,2,P2,\r\n"
            "B01,3,P3,\r\n"
            "D99,\r\n"
            "G99,\r\n"
        ).encode("cp932")
        parsed = check.parse_sim_independent(src)
        self.assertEqual(parsed["encoding"], "shift_jis")
        self.assertTrue(parsed["has_g99"])
        self.assertEqual(len(parsed["points"]), 3)
        self.assertIsNone(parsed["points"][1]["altitude"])
        self.assertEqual(len(parsed["parcels"]), 1)
        self.assertEqual(parsed["parcels"][0]["name"], "1号地")


if __name__ == "__main__":
    unittest.main()
