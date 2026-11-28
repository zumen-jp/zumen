"""xtask/verify/geojson/check.py の比較器が座標・向き・Z 値の食い違いを見逃さないことを確かめる。"""

from __future__ import annotations

import pathlib
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import shapely  # noqa: E402

import check  # noqa: E402


class GeoJsonCheckTest(unittest.TestCase):
    def test_right_hand_rule_checks_exterior_and_hole(self) -> None:
        ccw_outer = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0)]
        cw_hole = [(2.0, 2.0), (2.0, 8.0), (8.0, 8.0), (8.0, 2.0), (2.0, 2.0)]
        good = shapely.Polygon(ccw_outer, [cw_hole])
        check.check_right_hand_rule(good, "good")

        bad_outer = shapely.Polygon(list(reversed(ccw_outer)), [cw_hole])
        with self.assertRaises(AssertionError):
            check.check_right_hand_rule(bad_outer, "bad_outer")

        bad_hole = shapely.Polygon(ccw_outer, [list(reversed(cw_hole))])
        with self.assertRaises(AssertionError):
            check.check_right_hand_rule(bad_hole, "bad_hole")

    def test_compare_geometries_catches_2d_and_3d_z_drift(self) -> None:
        p1 = shapely.Point(100.0, 0.0, 15.0)
        p2 = shapely.Point(100.0, 0.0, 15.0)
        self.assertEqual(check.compare_geometries(p1, p2, "3d_same"), 0.0)

        p_bad_z = shapely.Point(100.0, 0.0, 15.1)
        with self.assertRaises(AssertionError):
            check.compare_geometries(p1, p_bad_z, "3d_z_diff")

        p_bad_xy = shapely.Point(100.1, 0.0, 15.0)
        with self.assertRaises(AssertionError):
            check.compare_geometries(p1, p_bad_xy, "3d_xy_diff")


if __name__ == "__main__":
    unittest.main()
