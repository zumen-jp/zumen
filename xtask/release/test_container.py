"""CLI コンテナー定義の検査、ビルドコンテキスト準備、HTTP 疎通確認を確かめる。"""

import http.server
import json
import tempfile
import threading
import unittest
from pathlib import Path
from unittest.mock import patch

import container
import licenses
import package
import sbom
from test_linux_abi import elf_fixture
from test_package import notice


def make_cli_archive(root, rid, *, versions=("GLIBC_2.34",)):
    target = package.target_for(rid)
    machine = 62 if rid == "linux-x64" else 183
    binary = elf_fixture(versions, machine, executable=True)
    notice_dir = root / "licenses" / "native" / rid / "cli"
    info, cli_notice = notice(notice_dir, "cli", target["target"])
    ref = sbom.bom_ref("local", "zumen-cli", package.VERSION)
    bom = sbom.bind(notice_dir, info, "zumen", binary)
    stem = f"zumen-{package.VERSION}-{rid}"
    files = {
        f"{stem}/zumen": binary,
        f"{stem}/zumen.cdx.json": bom,
        f"{stem}/THIRD_PARTY_LICENSES": cli_notice,
        f"{stem}/README.md": (licenses.ROOT / "README.md").read_bytes(),
        f"{stem}/LICENSE-MIT": (licenses.ROOT / "LICENSE-MIT").read_bytes(),
        f"{stem}/LICENSE-APACHE": (licenses.ROOT / "LICENSE-APACHE").read_bytes(),
    }
    archive = root / "artifacts" / f"{stem}.tar.gz"
    archive.parent.mkdir(parents=True, exist_ok=True)
    package.write_archive(archive, files, f"{stem}/zumen")
    return archive, binary, bom, ref


class ContainerTests(unittest.TestCase):
    def test_repository_containerfile_passes_lint(self):
        info = container.lint_containerfile()
        self.assertEqual(info["user"], "65532:65532")
        self.assertIn("@sha256:", info["base_image"])

    def test_lint_rejects_root_unpinned_and_shell_run(self):
        base = container.CONTAINERFILE.read_text(encoding="utf-8")
        cases = (
            (base.replace("USER 65532:65532", "USER root"), "数値"),
            (base.replace("USER 65532:65532", "USER 0:0"), "数値"),
            (base.replace("@sha256:", ":latest # "), "sha256"),
            (base + "\nRUN true\n", "RUN"),
            (base.replace("EXPOSE 24180", "EXPOSE 8080"), "24180"),
        )
        for content, pattern in cases:
            with self.subTest(pattern=pattern), tempfile.TemporaryDirectory() as temporary:
                path = Path(temporary) / "Containerfile"
                path.write_text(content, encoding="utf-8")
                with self.assertRaisesRegex(ValueError, pattern):
                    container.lint_containerfile(path)

    def test_stage_context_verifies_both_linux_arches_and_rejects_newer_glibc(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            _, _, _, ref = make_cli_archive(root, "linux-x64")
            make_cli_archive(root, "linux-arm64")
            context = root / "context"
            with patch("sbom.extracted_graph", return_value=(ref, {ref: ("runtime", set())})):
                summary = container.stage_context(root / "artifacts", context)
            self.assertEqual(set(summary), {"amd64", "arm64"})
            for arch in ("amd64", "arm64"):
                for name in ("zumen", "zumen.cdx.json", "THIRD_PARTY_LICENSES", "LICENSE-MIT", "LICENSE-APACHE"):
                    self.assertTrue((context / "linux" / arch / name).is_file())
            self.assertTrue((context / "Containerfile").is_file())

        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            make_cli_archive(root, "linux-x64", versions=("GLIBC_2.38",))
            with self.assertRaisesRegex(ValueError, "GLIBC_2.38"):
                container.stage_context(root / "artifacts", root / "ctx", arches=("amd64",))

    def test_image_tags_distinguish_stable_and_prerelease_tags(self):
        self.assertEqual(
            container.image_tags("v0.4.0"),
            [
                "ghcr.io/zumen-jp/zumen:0.4.0",
                "ghcr.io/zumen-jp/zumen:v0.4.0",
                "ghcr.io/zumen-jp/zumen:0.4",
                "ghcr.io/zumen-jp/zumen:latest",
            ],
        )
        self.assertEqual(
            container.image_tags("v1.0.0-rc.1"),
            [
                "ghcr.io/zumen-jp/zumen:1.0.0-rc.1",
                "ghcr.io/zumen-jp/zumen:v1.0.0-rc.1",
            ],
        )
        with self.assertRaisesRegex(ValueError, "v で始める"):
            container.image_tags("1.0.0")

    def test_build_args_format_source_date_epoch_deterministically(self):
        args = container.build_args("0.4.0", "abc123", 1700000000)
        self.assertEqual(
            args,
            [
                "--build-arg", "ZUMEN_VERSION=0.4.0",
                "--build-arg", "ZUMEN_REVISION=abc123",
                "--build-arg", "ZUMEN_CREATED=2023-11-14T22:13:20Z",
                "--build-arg", "SOURCE_DATE_EPOCH=1700000000",
            ],
        )

    def test_check_http_endpoint_exercises_rpc_blob_and_origin_guard(self):
        class FakeZumenHttp(http.server.BaseHTTPRequestHandler):
            def log_message(self, format_, *args):
                return

            def do_GET(self):
                if self.path == "/sessions/s1/blobs/0":
                    self.send_response(200)
                    self.send_header("Content-Type", "application/octet-stream")
                    self.end_headers()
                    self.wfile.write(b"ZMSC\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00")
                    return
                self.send_response(405)
                self.end_headers()

            def do_POST(self):
                length = int(self.headers.get("Content-Length", "0"))
                body = self.rfile.read(length)
                if self.headers.get("Origin"):
                    self.send_response(403)
                    self.end_headers()
                    return
                if self.path == "/sessions/s1/inputs/line.dxf":
                    self.send_response(200)
                    self.end_headers()
                    self.wfile.write(b'{"status":"ok"}')
                    return
                req = json.loads(body)
                method = req["method"]
                if method == "session_new":
                    result = {"status": "ok", "session": "s1"}
                elif method == "session_close":
                    result = {"status": "ok"}
                elif method == "call":
                    op = req["params"]["request"]["op"]
                    if op == "capabilities":
                        resp = json.dumps({"v": 1, "result": {"abi": 1}})
                    elif op == "open":
                        resp = json.dumps({"v": 1, "result": {"doc": "d1"}})
                    else:
                        resp = json.dumps({"v": 1, "result": {"blob": 0}})
                    result = {"status": "ok", "response": resp}
                else:
                    raise AssertionError(method)
                self.send_response(200)
                self.send_header("Content-Type", "application/json")
                self.end_headers()
                self.wfile.write(json.dumps({"jsonrpc": "2.0", "id": req["id"], "result": result}).encode())

        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), FakeZumenHttp)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            port = server.server_address[1]
            container.check_http_endpoint(f"http://127.0.0.1:{port}")
        finally:
            server.shutdown()
            server.server_close()


    def test_package_cli_archive_produces_stageable_linux_archive(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            target = package.target_for("linux-x64")
            binary = elf_fixture(("GLIBC_2.34",), 62, executable=True)
            built = root / "built"
            built.mkdir()
            (built / target["exe"]).write_bytes(binary)
            notice_dir = root / "licenses" / "native" / "linux-x64" / "cli"
            notice(notice_dir, "cli", target["target"])
            ref = sbom.bom_ref("local", "zumen-cli", package.VERSION)
            receipt = {
                "package": "zumen-cli",
                "target": target["target"],
                "features": "default",
                "artifact": target["exe"],
                "sha256": sbom.digest(binary),
                "commit": "fixture",
                "lock": "fixture",
                "compiled": [ref],
                "root": ref,
                "tree": {ref: ["runtime", []]},
            }
            (built / (target["exe"] + ".build.json")).write_bytes(sbom.encode(receipt))
            with patch("sbom.extracted_graph", return_value=(ref, {ref: ("runtime", set())})):
                archive = container.package_cli_archive("linux-x64", built, root, root / "artifacts")
                self.assertEqual(archive.name, f"zumen-{package.VERSION}-linux-x64.tar.gz")
                summary = container.stage_context(root / "artifacts", root / "context", arches=("amd64",))
            self.assertEqual(set(summary), {"amd64"})
            self.assertTrue((root / "context" / "linux" / "amd64" / "zumen").is_file())

    def test_verify_image_runs_conformance_when_requested_and_cleans_up(self):
        calls = []

        def fake_check_output(cmd, **kwargs):
            calls.append(cmd)
            if "inspect" in cmd:
                return "65532:65532\n"
            if "run" in cmd:
                return "cid-123\n"
            raise AssertionError(cmd)

        def fake_run(cmd, **kwargs):
            calls.append(cmd)
            return None

        with patch("shutil.which", return_value="/usr/bin/docker"), \
                patch("subprocess.check_output", side_effect=fake_check_output), \
                patch("subprocess.run", side_effect=fake_run), \
                patch("container.check_http_endpoint") as mock_http, \
                patch("container.run_http_conformance") as mock_conf:
            container.verify_image("zumen-ci:local", port=24190, conformance=True)

        mock_http.assert_called_once_with("http://127.0.0.1:24190")
        mock_conf.assert_called_once_with("http://127.0.0.1:24190", node=None, source_root=licenses.ROOT)
        self.assertTrue(any(cmd[-2:] == ["-f", "cid-123"] for cmd in calls))


if __name__ == "__main__":
    unittest.main()
