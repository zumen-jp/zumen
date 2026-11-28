"""基盤地図情報 DEM 独立計算の単体テスト。"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check  # noqa: E402


class TestFgdDemParser(unittest.TestCase):
    def test_parses_dem_grid_and_triangles(self) -> None:
        ref = check.parse_fgd_dem_independent(check.SYNTH_DEM_XML.encode("utf-8"))
        self.assertEqual((ref["nx"], ref["ny"]), (3, 2))
        self.assertEqual(ref["valid_points"], 5)
        self.assertEqual(len(ref["triangles"]), 3)
        self.assertEqual(ref["kind_counts"], {"データなし": 1, "地表面": 4, "海水面": 1})


if __name__ == "__main__":
    unittest.main()
