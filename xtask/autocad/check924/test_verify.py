"""xtask/autocad/check924/verify.py の単体テスト。AutoCAD を使わずにパーサー・比較器・エンコーダーを検証する。"""

import math
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import verify  # noqa: E402


class VerifyUnitTests(unittest.TestCase):
    def test_lisp_lines_are_ascii_and_within_limit(self):
        lines = verify.lisp_lines()
        self.assertGreater(len(lines), 10)
        for line in lines:
            self.assertTrue(line.isascii())
            self.assertLessEqual(len(line), 200)

    def test_parse_audit_japanese_and_english(self):
        ja = (
            f"{verify.MARK} audit-begin\n"
            "検出エラー総数 0 修復数 0\n"
            f"{verify.MARK} audit-end\n"
        )
        self.assertEqual(verify.parse_audit(ja), (0, 0))
        en = (
            f"{verify.MARK} audit-begin\n"
            "Total errors found 2 fixed 1\n"
            f"{verify.MARK} audit-end\n"
        )
        self.assertEqual(verify.parse_audit(en), (2, 1))
        bad = (
            f"{verify.MARK} audit-begin\n"
            "Total errors found 1 fixed 3\n"
            f"{verify.MARK} audit-end\n"
        )
        self.assertIsNone(verify.parse_audit(bad))

    def test_parse_dump_and_checkers(self):
        long_a = "a" * 251
        text = (
            "10A\tARC_DIMENSION\t0\t2=*D2\t3=ISO-25\t42=62.831853071796\t1=ARC=<>\t15=10,120\n"
            f"10B\tACAD_TABLE\t0\t2=*T2\t10=-80,150\t11=0,1\t91=2\t92=2\t171=1\t302=更新セル\t171=1\t302=FILLED\t171=1\t303={'a'*250}\t302=a\t171=1\t302=V2\n"
            "10D\tACAD_TABLE\t0\t2=*T3\t10=-80,150\t11=0,1\t91=1\t92=2\t171=1\t1=R04A\t302=\t171=1\t1=R04B\t302=\n"
            "10C\tDIMENSION\t0\t2=*D3\t3=CaseBase\t42=100.125\tX1000=DSTYLE\tX1070=41\tX1040=3.625\tX1070=140\tX1040=4.75\tX1070=271\tX1070=3\n"
            "@BLOCK\t*D2\n"
            "201\tLINE\t0\t10=0,0\t11=10,0\n"
            "202\tARC\t0\t10=0,0\t40=20\n"
            "203\tMTEXT\t0\t1=ARC=62.83\t40=2.5\n"
            "@BLOCK\t*T2\n"
            "301\tLINE\t0\n302\tLINE\t0\n303\tLINE\t0\n304\tMTEXT\t0\t1=更新セル\n"
            "@BLOCK\t*T3\n"
            "311\tLINE\t0\n312\tLINE\t0\n313\tLINE\t0\n314\tMTEXT\t0\t1=R04A\n"
            "@BLOCK\t*D3\n"
            "401\tLINE\t0\n402\tSOLID\t0\n403\tMTEXT\t0\t1=100.125\t40=4.75\n"
            "@END\t18\n"
        )
        dump = verify.parse_dump_bytes(text.encode("utf-8"))
        self.assertTrue(dump.complete)
        self.assertIsNone(
            verify.check_dim("10A", "ARC_DIMENSION", "ISO-25", 20.0 * math.pi, expected_override="ARC=<>", expected_p15=[10, 120])(dump)
        )
        self.assertIsNotNone(
            verify.check_dim("10A", "ARC_DIMENSION", "ISO-25", 99.0)(dump)
        )
        self.assertIsNone(
            verify.check_table("10B", [-80, 150], [0, 1], 2, 2, ["更新セル", "FILLED", long_a, "V2"])(dump)
        )
        self.assertIsNone(
            verify.check_table("10D", [-80, 150], [0, 1], 1, 2, ["R04A", "R04B"])(dump)
        )
        self.assertIsNotNone(
            verify.check_table("10B", [-80, 150], [0, 1], 2, 2, ["WRONG"])(dump)
        )
        self.assertIsNone(verify.check_dstyle("10C", 100.125, "100.125")(dump))
        self.assertIsNotNone(verify.check_dstyle("10C", 100.125, "50")(dump))

    def test_binary_dxf_header(self):
        tags = verify.minimal_autocad_dxf_tags("AC1032")
        raw = verify.encode_binary_dxf(tags)
        self.assertTrue(raw.startswith(b"AutoCAD Binary DXF\r\n\x1a\0"))


if __name__ == "__main__":
    unittest.main()
