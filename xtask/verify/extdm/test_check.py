"""拡張 DM 独立パーサーの単体テスト。"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import check  # noqa: E402


class TestExtDmParser(unittest.TestCase):
    def test_parses_rich_shift_jis_and_fractional_utf8(self) -> None:
        sjis = check.build_rich_dm("cp932", fractional_origin=False)
        parsed = check.parse_dm_independent(sjis)
        self.assertEqual(parsed["encoding"], "cp932")
        self.assertEqual(parsed["zone"], 9)
        self.assertEqual(parsed["origin_ne"], (-40000.0, -20000.0))
        self.assertEqual(len(parsed["elements"]), 10)
        e7 = [e for e in parsed["elements"] if e["kind"] == "extdm:E7"][0]
        self.assertEqual(e7["text"], "基準点網")

        utf8_frac = check.build_rich_dm("utf-8", fractional_origin=True)
        parsed2 = check.parse_dm_independent(utf8_frac)
        self.assertEqual(parsed2["encoding"], "utf-8")
        self.assertEqual(parsed2["origin_ne"], (-40000.25, -20000.25))


if __name__ == "__main__":
    unittest.main()
