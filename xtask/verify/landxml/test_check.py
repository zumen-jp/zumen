"""check_full.py の独立数値計算（緩和曲線・縦断放物線）の単体テスト。"""

from __future__ import annotations

import math
import sys
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check_full  # noqa: E402


class TestLandXmlMath(unittest.TestCase):
    def test_clothoid_integral_matches_kotin_reference(self) -> None:
        # Line 100 m (0,0)->(0,100) の後、L=100, R: INF->300 ccw の終点
        n, e, _ = check_full.integrate_spiral(
            0.0, 100.0, math.pi / 2.0, 100.0, None, -300.0, "clothoid", 100.0
        )
        self.assertAlmostEqual(n, 5.544542, places=5)
        self.assertAlmostEqual(e, 199.722579, places=5)

    def test_paracurve_elevation_and_gradient(self) -> None:
        xml = """
        <ProfAlign xmlns="http://www.landxml.org/schema/LandXML-1.2">
          <PVI>0 100</PVI>
          <ParaCurve length="200">250 150</ParaCurve>
          <PVI>500 125</PVI>
        </ProfAlign>
        """
        fn = check_full.eval_vertical_xml(ET.fromstring(xml), 0.0)
        assert fn is not None
        # BVC=150 (h=130, g=+0.2), EVC=350 (h=140, g=-0.1), PVI=250: h = 130 + 0.2*100 - 0.3/(2*200)*100^2 = 142.5, g = +0.05
        h, g = fn(250.0)
        self.assertAlmostEqual(h, 142.5, places=12)
        self.assertAlmostEqual(g, 0.05, places=12)


if __name__ == "__main__":
    unittest.main()
