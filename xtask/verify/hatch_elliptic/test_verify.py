"""xtask/verify/hatch_elliptic/verify.py の単体テスト（AutoCAD なしで実行可能）。"""

from __future__ import annotations

import math
import struct
import unittest
import zlib

import verify as v


class TestHatchEllipticVerify(unittest.TestCase):
    def test_polar_to_param_and_expected_areas(self) -> None:
        # 90 度倍数は厳密に不変
        for deg in (-360.0, -90.0, 0.0, 90.0, 180.0, 270.0, 360.0):
            self.assertEqual(v.polar_deg_to_param_deg(deg, 0.4), deg)
            self.assertEqual(v.polar_deg_to_param_deg(deg, 1.0), deg)

        # AutoCAD 2027 実測値（a=20, ratio=0.4）と理論面積が 1e-8 以内で一致する
        self.assertAlmostEqual(v.expected_segment_area("elliptic", 20.0, 0.4, 30.0, 150.0, True), 22.0430846329, places=8)
        self.assertAlmostEqual(v.expected_segment_area("elliptic", 20.0, 0.4, 300.0, 60.0, True), 179.9341296138, places=8)
        self.assertAlmostEqual(v.expected_segment_area("elliptic", 20.0, 0.4, 300.0, 420.0, True), 179.9341296138, places=8)
        self.assertAlmostEqual(v.expected_segment_area("elliptic", 20.0, 0.4, 20.0, 110.0, False), 11.8576066667, places=8)
        self.assertAlmostEqual(v.expected_segment_area("elliptic", 20.0, 0.4, 300.0, 60.0, False), 179.9341296138, places=8)
        self.assertAlmostEqual(v.expected_segment_area("elliptic", 20.0, 0.4, 110.0, 20.0, False), 490.7972179077, places=8)
        self.assertAlmostEqual(v.expected_segment_area("elliptic", 20.0, 0.4, -30.0, 60.0, False), 125.5109767634, places=8)
        self.assertAlmostEqual(v.expected_segment_area("elliptic", 20.0, 0.4, 0.0, 360.0, True), 502.6548245744, places=8)
        self.assertAlmostEqual(v.expected_segment_area("elliptic", 20.0, 0.4, 0.0, 360.0, False), 502.6548245744, places=8)
        self.assertAlmostEqual(v.expected_segment_area("arc", 15.0, 1.0, 20.0, 110.0, False), 64.2145867644, places=8)

    def test_seed_dxf_contains_all_ten_handles(self) -> None:
        dxf = v.build_seed_dxf().decode("ascii")
        for sp in v.case_specs():
            self.assertIn(f"5\n{sp['handle']}\n", dxf)
        self.assertIn("72\n3\n", dxf)
        self.assertIn("72\n2\n", dxf)
        self.assertIn("73\n0\n", dxf)
        self.assertIn("73\n1\n", dxf)

    def test_parse_audit_and_pdf_fills(self) -> None:
        sample_log = "\n".join([
            f"{v.MARK} audit-begin",
            "Total errors found 0 fixed 0",
            f"{v.MARK} audit-end",
        ])
        self.assertEqual(v.parse_audit(sample_log), (0, 0))

        # 600 DPI (= 23.622047244 / mm) の三角形パス（h b）を復元できる
        s = v.PDF_DPI_PER_MM
        stream = f"{10*s:.4f} {20*s:.4f} m\n{30*s:.4f} {20*s:.4f} l\n{20*s:.4f} {40*s:.4f} l\nh\nb\n".encode("ascii")
        comp = zlib.compress(stream)
        fake_pdf = b"1 0 obj << /Filter /FlateDecode >> stream\n" + comp + b"\nendstream\nendobj\n"
        polys = v.parse_pdf_filled_polys(fake_pdf)
        self.assertEqual(len(polys), 1)
        self.assertAlmostEqual(v.poly_area(polys[0]), 200.0, places=3)

    def test_parse_zmsc_faces_minimal(self) -> None:
        cols = [bytearray() for _ in range(69)]
        cols[v.SEC_STRINGS] = bytearray(b"space/0/h301")
        cols[v.SEC_ENTITY_IDS] = bytearray(struct.pack("<2I", 0, 12))
        cols[v.SEC_UNIT_ENTITIES] = bytearray(struct.pack("<I", 0))
        cols[v.SEC_CHUNK_ORIGINS] = bytearray(struct.pack("<2d", 10.0, 20.0))
        cols[v.SEC_CHUNK_FACES] = bytearray(struct.pack("<I", 0))
        cols[v.SEC_FACE_RINGS] = bytearray(struct.pack("<I", 0))
        cols[v.SEC_FACE_UNITS] = bytearray(struct.pack("<I", 0))
        cols[v.SEC_RING_VERTICES] = bytearray(struct.pack("<I", 0))
        cols[v.SEC_FACE_XY] = bytearray(struct.pack("<6f", 0.0, 0.0, 4.0, 0.0, 0.0, 3.0))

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

        faces = v.parse_zmsc_faces(bytes(out))
        self.assertIn("space/0/h301", faces)
        ring = faces["space/0/h301"][0]
        self.assertAlmostEqual(v.poly_area(ring), 6.0, places=5)
        self.assertTrue(v.point_in_ring((11.0, 21.0), ring))
        self.assertFalse(v.point_in_ring((20.0, 30.0), ring))
        self.assertAlmostEqual(v.point_to_ring_dist((12.0, 19.0), ring), 1.0, places=5)
        self.assertTrue(math.isclose(v.bbox_max_diff(v.bbox_of(ring), (10.0, 20.0, 14.0, 23.0)), 0.0, abs_tol=1e-5))


if __name__ == "__main__":
    unittest.main()
