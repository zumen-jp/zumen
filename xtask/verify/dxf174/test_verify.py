"""xtask/verify/dxf174/verify.py の単体テスト（AutoCAD なしで実行可能）。"""

from __future__ import annotations

import struct
import unittest
import zlib

import verify as v


class TestDxf174Verify(unittest.TestCase):
    def test_builders_produce_valid_png_pdf_and_dxf(self) -> None:
        png = v.make_quadrant_png()
        self.assertTrue(png.startswith(b"\x89PNG\r\n\x1a\n"))
        pdf = v.make_grid_pdf()
        self.assertTrue(pdf.startswith(b"%PDF-1.4\n"))
        self.assertIn(b"/MediaBox [0 0 144 72]", pdf)

        dxf = v.build_image_pdf_dxf(True, True, True, True)
        self.assertIn(b"IMAGE\n", dxf)
        self.assertIn(b"PDFUNDERLAY\n", dxf)
        self.assertIn(b"290\n1\n", dxf)
        self.assertIn(b"280\n19\n", dxf)

        vp = v.build_viewport_dxf()
        self.assertIn(b"17\n100.0\n", vp)
        self.assertIn(b"37\n25.0\n", vp)

    def test_parse_audit_and_pdf_clips(self) -> None:
        sample_log = "\n".join([
            f"{v.MARK} audit-begin",
            "Total errors found 0 fixed 0",
            f"{v.MARK} audit-end",
        ])
        self.assertEqual(v.parse_audit(sample_log), (0, 0))

        # 反転クリップ（外枠 CW + 内側 CCW の 2 サブパス）
        stream = "\n".join([
            "0 0 m 4724 0 l 4724 3307 l 0 3307 l 0 0 l W n",
            "0 0 m 2362 0 l 2362 2362 l 0 2362 l 0 0 l",
            "472 472 m 472 1890 l 1890 1890 l 1890 472 l 472 472 l W n",
            "/Xop2 Do",
        ])
        subs = v.extract_pdf_clip_subpaths(stream)
        self.assertEqual(len(subs), 2)
        self.assertLess(v.signed_area(subs[0]) * v.signed_area(subs[1]), 0.0)

    def test_smask_hole_detector(self) -> None:
        # 12x12 で中央 4x4 が透明 (0)、周囲が不透明 (255)
        inv = bytearray([255] * 144)
        for y in range(4, 8):
            for x in range(4, 8):
                inv[y * 12 + x] = 0
        self.assertTrue(v.smask_has_interior_hole(12, 12, bytes(inv)))
        # 通常クリップ（中央が不透明で周囲が透明）
        norm = bytearray([0] * 144)
        for y in range(3, 9):
            for x in range(3, 9):
                norm[y * 12 + x] = 255
        self.assertFalse(v.smask_has_interior_hole(12, 12, bytes(norm)))

    def test_pdf_colored_segments_parser(self) -> None:
        content = b"1 0 0 RG\n236.220472 472.440945 m\n472.440945 472.440945 l\nS\n"
        comp = zlib.compress(content)
        fake_pdf = b"1 0 obj << /Filter /FlateDecode >> stream\n" + comp + b"\nendstream\nendobj\n"
        segs = v.extract_pdf_colored_segments(fake_pdf)
        self.assertEqual(len(segs), 1)
        rgb, p0, p1 = segs[0]
        self.assertEqual(rgb, (1.0, 0.0, 0.0))
        self.assertAlmostEqual(p0[0], 10.0, places=3)
        self.assertAlmostEqual(p0[1], 20.0, places=3)
        self.assertAlmostEqual(p1[0], 20.0, places=3)

    def test_parse_zmsc_minimal_image_clip(self) -> None:
        # 69 セクションの最小 ZMSC バイナリを組み立てて parse_zmsc を確かめる
        cols = [bytearray() for _ in range(69)]
        cols[v.SEC_STRINGS] = bytearray(b"quad.png")
        cols[v.SEC_IMAGE_NAMES] = bytearray(struct.pack("<2I", 0, 8))
        cols[v.SEC_IMAGE_KINDS] = bytearray([0])
        cols[v.SEC_IMAGE_UNITS] = bytearray(struct.pack("<I", 0))
        cols[v.SEC_UNIT_COLORS] = bytearray(struct.pack("<I", 0))
        cols[v.SEC_UNIT_CLIPS] = bytearray(struct.pack("<I", 0))
        cols[v.SEC_COLOR_RGBA] = bytearray([255, 255, 255, 255])
        cols[v.SEC_CLIP_POLYGONS] = bytearray(struct.pack("<I", 0))
        cols[v.SEC_POLYGON_VERTICES] = bytearray(struct.pack("<I", 0))
        cols[v.SEC_POLYGON_FLAGS] = bytearray([1])
        cols[v.SEC_CLIP_XY] = bytearray(struct.pack("<6d", 1.0, 2.0, 3.0, 4.0, 5.0, 6.0))

        def align(n: int) -> int:
            return (n + 7) // 8 * 8

        head = align(16 + 8 * 69)
        at = head
        out = bytearray(struct.pack("<4sHHII", b"ZMSC", 1, 2, 0, 69))
        for col in cols:
            out.extend(struct.pack("<II", at, len(col)))
            at = align(at + len(col))
        for col in cols:
            out.extend(b"\x00" * (align(len(out)) - len(out)))
            out.extend(col)
        out.extend(b"\x00" * (align(len(out)) - len(out)))

        parsed = v.parse_zmsc(bytes(out))
        self.assertEqual(len(parsed["images"]), 1)
        im = parsed["images"][0]
        self.assertEqual(im["name"], "quad.png")
        self.assertTrue(im["clips"][0]["inverted"])
        self.assertEqual(im["clips"][0]["points"], [(1.0, 2.0), (3.0, 4.0), (5.0, 6.0)])


if __name__ == "__main__":
    unittest.main()
