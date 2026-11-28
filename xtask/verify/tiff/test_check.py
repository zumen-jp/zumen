"""xtask/verify/tiff/check_samples.py の比較器が画素・座標の食い違いを見逃さないことを確かめる。"""

from __future__ import annotations

import pathlib
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import numpy as np  # noqa: E402

import check_samples  # noqa: E402


class CheckSamplesTest(unittest.TestCase):
    def test_compare_bounds_accepts_within_tol_and_rejects_shift(self) -> None:
        self.assertLessEqual(
            check_samples.compare_bounds((0.0, -1.28, 1.28, 0.0), (0.0, -1.28, 1.28, 0.0)),
            1e-12,
        )
        with self.assertRaises(AssertionError):
            check_samples.compare_bounds((0.0, -1.28, 1.28, 0.0), (0.5, -1.28, 1.28, 0.0))

    def test_compare_rgba_rejects_single_pixel_diff(self) -> None:
        a = np.zeros((4, 4, 4), dtype=np.uint8)
        a[:, :, 3] = 255
        b = a.copy()
        check_samples.compare_rgba(a, b, "same")
        b[2, 3, 1] = 1
        with self.assertRaises(AssertionError):
            check_samples.compare_rgba(a, b, "shifted")

    def test_expected_rgba_handles_u16_and_dem_nodata(self) -> None:
        u16 = np.array([[[0, 65535]]], dtype=np.uint16)
        rgba = check_samples.expected_rgba_from_array(u16, None)
        self.assertEqual(rgba[0, 0].tolist(), [0, 0, 0, 255])
        self.assertEqual(rgba[0, 1].tolist(), [255, 255, 255, 255])

        dem = np.array([[[-9999.0, 10.0, 20.0]]], dtype=np.float32)
        dem_rgba = check_samples.expected_rgba_from_array(dem, -9999.0)
        self.assertEqual(dem_rgba[0, 0].tolist(), [0, 0, 0, 0])
        self.assertEqual(dem_rgba[0, 1].tolist(), [0, 0, 0, 255])
        self.assertEqual(dem_rgba[0, 2].tolist(), [255, 255, 255, 255])


if __name__ == "__main__":
    unittest.main()
