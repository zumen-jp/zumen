"""CLI コンテナー（bindings/cli/Containerfile）の検査、ビルドコンテキスト準備、HTTP 疎通確認を行う。"""

import argparse
import hashlib
import http.client
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path
from urllib.parse import urlparse

import sbom
from build import read_receipt
from c_package import parse_version
from licenses import ROOT, read_info
from linux_abi import verify_linux
from package import OWN_LICENSES, VERSION, read_archive, require, target_for, write_archive

CONTAINERFILE = ROOT / "bindings/cli/Containerfile"
ARCH_TO_RID = {"amd64": "linux-x64", "arm64": "linux-arm64"}
DEFAULT_IMAGE = "ghcr.io/zumen-jp/zumen"
DIGEST_REF = re.compile(r"^[^@\s]+@sha256:[0-9a-f]{64}\Z")
REQUIRED_LABELS = (
    "org.opencontainers.image.title",
    "org.opencontainers.image.description",
    "org.opencontainers.image.url",
    "org.opencontainers.image.source",
    "org.opencontainers.image.version",
    "org.opencontainers.image.revision",
    "org.opencontainers.image.created",
    "org.opencontainers.image.licenses",
)
REQUIRED_COPIES = (
    ("zumen", "/usr/local/bin/zumen", "0755"),
    ("zumen.cdx.json", "/usr/share/licenses/zumen/zumen.cdx.json", "0644"),
    ("THIRD_PARTY_LICENSES", "/usr/share/licenses/zumen/THIRD_PARTY_LICENSES", "0644"),
    ("LICENSE-MIT", "/usr/share/licenses/zumen/LICENSE-MIT", "0644"),
    ("LICENSE-APACHE", "/usr/share/licenses/zumen/LICENSE-APACHE", "0644"),
)


def parse_instructions(text):
    """継続行（\\）を結合し、コメントと空行を除いた命令列 (KEYWORD, value) を返す。"""
    instructions = []
    buffer = []
    for raw in text.splitlines():
        stripped = raw.strip()
        if not buffer and (not stripped or stripped.startswith("#")):
            continue
        if stripped.startswith("#"):
            continue
        if stripped.endswith("\\"):
            buffer.append(stripped[:-1].rstrip())
            continue
        buffer.append(stripped)
        full = " ".join(part for part in buffer if part)
        buffer.clear()
        parts = full.split(None, 1)
        require(len(parts) == 2, f"Containerfile の行が解釈できない: {full}")
        instructions.append((parts[0].upper(), parts[1]))
    require(not buffer, "Containerfile の継続行が閉じていない")
    return instructions


def lint_containerfile(path=CONTAINERFILE):
    text = Path(path).read_text(encoding="utf-8")
    instructions = parse_instructions(text)
    args = {}
    froms = []
    users = []
    exposes = []
    copies = []
    labels = ""
    entrypoint = None
    cmd = None

    for keyword, value in instructions:
        require(keyword != "RUN", "最小コンテナーではシェルに依存する RUN を使わない")
        if keyword == "ARG":
            name, sep, default = value.partition("=")
            args[name.strip()] = default.strip() if sep else None
        elif keyword == "FROM":
            froms.append(value.strip())
        elif keyword == "USER":
            users.append(value.strip())
        elif keyword == "EXPOSE":
            exposes.append(value.strip())
        elif keyword == "COPY":
            copies.append(value.strip())
        elif keyword == "LABEL":
            labels += " " + value
        elif keyword == "ENTRYPOINT":
            entrypoint = value.strip()
        elif keyword == "CMD":
            cmd = value.strip()

    base = args.get("BASE_IMAGE")
    require(base is not None and DIGEST_REF.fullmatch(base) is not None,
            "BASE_IMAGE は sha256 digest で固定する")
    require("nonroot" in base, "BASE_IMAGE には非 root の最小イメージを指定する")
    require(froms == ["${BASE_IMAGE}"], "FROM は固定した BASE_IMAGE のみにする")
    require(len(users) == 1, "USER は 1 回だけ明示する")
    uid_gid = re.fullmatch(r"([0-9]+):([0-9]+)", users[0])
    require(uid_gid is not None and int(uid_gid[1]) > 0 and int(uid_gid[2]) > 0,
            "USER は root（0）以外の数値 UID:GID にする")
    require(exposes == ["24180"], "EXPOSE は 24180 にする")
    require(entrypoint == '["/usr/local/bin/zumen"]', "ENTRYPOINT は /usr/local/bin/zumen にする")
    require(cmd == '["serve", "--http", "--listen", "0.0.0.0:24180"]',
            "既定の CMD は serve --http --listen 0.0.0.0:24180 にする")
    for key in REQUIRED_LABELS:
        require(f"{key}=" in labels, f"OCI ラベル {key} が不足している")
    require('org.opencontainers.image.licenses="MIT OR Apache-2.0"' in labels,
            "OCI ライセンスラベルが違う")

    for filename, dest, mode in REQUIRED_COPIES:
        expected = f"--chown=0:0 --chmod={mode} linux/${{TARGETARCH}}/{filename} {dest}"
        require(expected in copies, f"COPY 定義が不足している: {expected}")
    return {"base_image": base, "user": users[0], "copies": len(copies)}


def stage_context(artifacts, output, *, arches=("amd64", "arm64"), version=VERSION,
                  containerfile=CONTAINERFILE, source_root=ROOT):
    lint_containerfile(containerfile)
    require(arches and all(arch in ARCH_TO_RID for arch in arches), "対応していないコンテナーアーキテクチャがある")
    own = {name: (source_root / name).read_bytes() for name in OWN_LICENSES}
    output.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(containerfile, output / "Containerfile")
    os.utime(output / "Containerfile", (0, 0))

    summary = {}
    for arch in arches:
        rid = ARCH_TO_RID[arch]
        target = target_for(rid)
        stem = f"zumen-{version}-{rid}"
        archive = artifacts / f"{stem}.tar.gz"
        require(archive.is_file(), f"CLI アーカイブがない: {archive.name}")
        entries = read_archive(archive)
        binary = entries[f"{stem}/zumen"]
        bom = entries[f"{stem}/zumen.cdx.json"]
        notice = entries[f"{stem}/THIRD_PARTY_LICENSES"]
        for name, expected in own.items():
            require(entries[f"{stem}/{name}"] == expected, f"{rid} の {name} がリポジトリの原本と違う")
        verify_linux(binary, target)
        sbom.verify(binary, bom, bom)

        dest = output / "linux" / arch
        dest.mkdir(parents=True, exist_ok=True)
        staged = {
            "zumen": (binary, 0o755),
            "zumen.cdx.json": (bom, 0o644),
            "THIRD_PARTY_LICENSES": (notice, 0o644),
            **{name: (content, 0o644) for name, content in own.items()},
        }
        for filename, (content, mode) in staged.items():
            file_path = dest / filename
            file_path.write_bytes(content)
            if os.name != "nt":
                file_path.chmod(mode)
            os.utime(file_path, (0, 0))
        summary[arch] = {
            "rid": rid,
            "binary_sha256": hashlib.sha256(binary).hexdigest(),
            "sbom_sha256": hashlib.sha256(bom).hexdigest(),
        }
    return summary


def image_tags(tag, *, image=DEFAULT_IMAGE):
    """リリースタグ（vX.Y.Z）から GHCR へ付与する OCI タグ一覧を決定的に返す。"""
    require(tag.startswith("v"), f"コンテナーのタグは v で始める: {tag}")
    version = tag[1:]
    major, minor, _ = parse_version(version)
    tags = [f"{image}:{version}", f"{image}:v{version}"]
    if "-" not in version and "+" not in version:
        tags.extend([f"{image}:{major}.{minor}", f"{image}:latest"])
    return tags


def build_args(version=VERSION, revision="unknown", epoch=0):
    created = datetime.fromtimestamp(int(epoch), timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    return [
        "--build-arg", f"ZUMEN_VERSION={version}",
        "--build-arg", f"ZUMEN_REVISION={revision}",
        "--build-arg", f"ZUMEN_CREATED={created}",
        "--build-arg", f"SOURCE_DATE_EPOCH={int(epoch)}",
    ]


def http_request(base_url, method, path, body=b"", headers=None):
    parsed = urlparse(base_url)
    require(parsed.scheme == "http" and parsed.hostname is not None, f"http:// の URL を指定する: {base_url}")
    conn = http.client.HTTPConnection(parsed.hostname, parsed.port or 80, timeout=15)
    try:
        conn.request(method, path, body=body, headers=headers or {})
        resp = conn.getresponse()
        return resp.status, dict(resp.getheaders()), resp.read()
    finally:
        conn.close()


def check_http_endpoint(base_url):
    """zumen serve --http のセッション作成・図面読み込み・シーン取得・Origin 拒否を確認する。"""
    def rpc(method, params):
        payload = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).encode("utf-8")
        status, _, body = http_request(base_url, "POST", "/", payload, {"Content-Type": "application/json"})
        require(status == 200, f"JSON-RPC {method} が HTTP {status} を返した")
        data = json.loads(body.decode("utf-8"))
        require("result" in data, f"JSON-RPC {method} がエラーを返した: {data}")
        return data["result"]

    # セキュリティ検査: ブラウザー由来の Origin は拒否し、GET / は 405 を返す
    origin_status, _, _ = http_request(
        base_url, "POST", "/", b"{}",
        {"Content-Type": "application/json", "Origin": "https://example.com"},
    )
    require(origin_status == 403, f"Origin 付き要求の拒否が {origin_status}（期待は 403）")
    get_status, _, _ = http_request(base_url, "GET", "/")
    require(get_status == 405, f"GET / の応答が {get_status}（期待は 405）")

    created = rpc("session_new", {})
    require(created.get("status") == "ok" and created.get("session"), f"session_new に失敗した: {created}")
    session = created["session"]
    try:
        caps = rpc("call", {"session": session, "request": {"v": 1, "op": "capabilities"}})
        require(caps.get("status") == "ok", f"capabilities に失敗した: {caps}")
        caps_body = json.loads(caps["response"])
        require(caps_body["result"]["abi"] == 1, "capabilities の ABI バージョンが違う")

        dxf = (
            b"0\nSECTION\n2\nENTITIES\n0\nLINE\n8\n0\n"
            b"10\n0\n20\n0\n11\n1\n21\n1\n0\nENDSEC\n0\nEOF\n"
        )
        push_status, _, push_body = http_request(
            base_url, "POST", f"/sessions/{session}/inputs/line.dxf", dxf,
            {"Content-Type": "application/octet-stream"},
        )
        require(push_status == 200 and json.loads(push_body)["status"] == "ok", "HTTP push に失敗した")

        opened = rpc("call", {"session": session, "request": {"v": 1, "op": "open", "input": "line.dxf"}})
        require(opened.get("status") == "ok", f"open に失敗した: {opened}")
        doc = json.loads(opened["response"])["result"]["doc"]

        scene = rpc("call", {"session": session, "request": {"v": 1, "op": "scene", "doc": doc, "from": "space/0"}})
        require(scene.get("status") == "ok", f"scene に失敗した: {scene}")
        blob_status, _, blob = http_request(base_url, "GET", f"/sessions/{session}/blobs/0")
        require(blob_status == 200 and blob[:4] == b"ZMSC", "scene の blob 取得に失敗した")
    finally:
        rpc("session_close", {"session": session})


def package_cli_archive(rid, built, licenses_dir, output, *, version=VERSION, source_root=ROOT):
    """単一対象（linux-x64 など）の CLI バイナリ・ライセンス・SBOM を検証して CLI アーカイブを作る。"""
    target = target_for(rid)
    notice_root = Path(licenses_dir) / "licenses" / "native" / rid / "cli"
    cli_info, cli_notice = read_info(notice_root, "zumen-cli", target["target"])
    executable = (Path(built) / target["exe"]).read_bytes()
    verify_linux(executable, target)
    read_receipt(Path(built), notice_root, cli_info, target["exe"], executable)
    cli_name = target["exe"] + ".cdx.json"
    cli_bom = sbom.bind(notice_root, cli_info, target["exe"], executable)
    own = {name: (source_root / name).read_bytes() for name in OWN_LICENSES}
    stem = f"zumen-{version}-{rid}"
    files = {f"{stem}/{filename}": content for filename, content in {
        **own,
        "README.md": (source_root / "README.md").read_bytes(),
        target["exe"]: executable,
        "THIRD_PARTY_LICENSES": cli_notice,
        cli_name: cli_bom,
    }.items()}
    output = Path(output)
    output.mkdir(parents=True, exist_ok=True)
    archive = output / (stem + (".zip" if rid.startswith("win-") else ".tar.gz"))
    write_archive(archive, files, f"{stem}/{target['exe']}")
    packed = read_archive(archive)
    require(packed == files, "CLI のアーカイブの中身が元のファイルと違う")
    sbom.verify(packed[f"{stem}/{target['exe']}"], packed[f"{stem}/{cli_name}"], cli_bom)
    return archive


def run_http_conformance(base_url, *, node=None, source_root=ROOT):
    """起動済みの HTTP サーバーに対し bindings/conformance/cli.mjs http を流して全ハッシュを照合する。"""
    parsed = urlparse(base_url)
    require(parsed.scheme == "http" and parsed.hostname is not None, f"http:// の URL を指定する: {base_url}")
    require(os.name != "nt", "起動済みコンテナーへの HTTP 適合テスト中継は POSIX 環境で実行する")
    node_exe = node or shutil.which("node")
    require(node_exe is not None, "node が見つからない")
    cli_mjs = Path(source_root) / "bindings/conformance/cli.mjs"
    require(cli_mjs.is_file(), f"適合テストのスクリプトが見つからない: {cli_mjs}")
    with tempfile.TemporaryDirectory(prefix="zumen-http-conformance-") as temporary:
        shim = Path(temporary) / "zumen-http-shim.sh"
        py_cmd = shlex.quote(sys.executable)
        url_arg = shlex.quote(base_url)
        shim.write_text(
            "#!/bin/sh\n"
            f"exec {py_cmd} -c 'import sys, time; print(sys.argv[1], flush=True); time.sleep(3600)' {url_arg}\n",
            encoding="utf-8",
        )
        shim.chmod(0o755)
        subprocess.run([node_exe, str(cli_mjs), "http", str(shim)], cwd=source_root, check=True)


def verify_image(image, *, runtime="docker", port=24189, conformance=False, node=None, source_root=ROOT):
    exe = shutil.which(runtime)
    require(exe is not None, f"コンテナーランタイムが見つからない: {runtime}")
    user = subprocess.check_output(
        [exe, "image", "inspect", "--format", "{{.Config.User}}", image], text=True
    ).strip()
    uid_gid = re.fullmatch(r"([0-9]+):([0-9]+)", user)
    require(uid_gid is not None and int(uid_gid[1]) > 0 and int(uid_gid[2]) > 0,
            f"イメージの USER が非 root の数値 UID:GID でない: {user!r}")
    container_id = subprocess.check_output(
        [exe, "run", "-d", "--rm", "--read-only", "--cap-drop=ALL",
         "--security-opt=no-new-privileges", "-p", f"127.0.0.1:{port}:24180", image],
        text=True,
    ).strip()
    try:
        base_url = f"http://127.0.0.1:{port}"
        deadline = time.monotonic() + 15.0
        last_error = None
        ready = False
        while time.monotonic() < deadline:
            try:
                check_http_endpoint(base_url)
                ready = True
                break
            except Exception as exc:
                last_error = exc
                time.sleep(0.25)
        if not ready:
            logs = subprocess.run([exe, "logs", container_id], capture_output=True, text=True, check=False)
            detail = (logs.stdout + logs.stderr).strip()
            suffix = f"\nコンテナーログ:\n{detail}" if detail else ""
            raise ValueError(f"コンテナーの HTTP 疎通確認に失敗した: {last_error}{suffix}")
        if conformance:
            run_http_conformance(base_url, node=node, source_root=source_root)
    finally:
        subprocess.run([exe, "rm", "-f", container_id], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    lint_cmd = commands.add_parser("lint")
    lint_cmd.add_argument("--containerfile", type=Path, default=CONTAINERFILE)

    pack_cli_cmd = commands.add_parser("package-cli")
    pack_cli_cmd.add_argument("--rid", choices=tuple(ARCH_TO_RID.values()), required=True)
    pack_cli_cmd.add_argument("--built", type=Path, required=True)
    pack_cli_cmd.add_argument("--licenses", type=Path, required=True)
    pack_cli_cmd.add_argument("--out", type=Path, required=True)
    pack_cli_cmd.add_argument("--version", default=VERSION)

    stage_cmd = commands.add_parser("stage")
    stage_cmd.add_argument("--artifacts", type=Path, required=True)
    stage_cmd.add_argument("--out", type=Path, required=True)
    stage_cmd.add_argument("--arch", action="append", choices=tuple(ARCH_TO_RID))
    stage_cmd.add_argument("--version", default=VERSION)

    http_cmd = commands.add_parser("check-http")
    http_cmd.add_argument("url")

    img_cmd = commands.add_parser("verify-image")
    img_cmd.add_argument("image")
    img_cmd.add_argument("--runtime", default="docker")
    img_cmd.add_argument("--port", type=int, default=24189)
    img_cmd.add_argument("--conformance", action="store_true",
                         help="起動中のコンテナーに対し bindings/conformance/cli.mjs http も流す")
    img_cmd.add_argument("--node")

    tags_cmd = commands.add_parser("tags")
    tags_cmd.add_argument("--tag", required=True)
    tags_cmd.add_argument("--image", default=DEFAULT_IMAGE)

    args = parser.parse_args()
    if args.command == "lint":
        info = lint_containerfile(args.containerfile)
        print(f"Containerfile を確認した（USER {info['user']}、COPY {info['copies']} 件）")
    elif args.command == "package-cli":
        archive = package_cli_archive(
            args.rid, args.built.resolve(), args.licenses.resolve(), args.out.resolve(), version=args.version
        )
        print(f"{args.rid}: {archive.name} を梱包・検証した")
    elif args.command == "stage":
        arches = tuple(args.arch) if args.arch else tuple(ARCH_TO_RID)
        summary = stage_context(args.artifacts.resolve(), args.out.resolve(), arches=arches, version=args.version)
        print(json.dumps(summary, sort_keys=True))
    elif args.command == "check-http":
        check_http_endpoint(args.url)
        print(f"{args.url}: HTTP JSON-RPC の疎通と Origin 拒否を確認した")
    elif args.command == "tags":
        for item in image_tags(args.tag, image=args.image):
            print(item)
    else:
        verify_image(args.image, runtime=args.runtime, port=args.port,
                     conformance=args.conformance, node=args.node)
        suffix = "・HTTP 適合テスト" if args.conformance else ""
        print(f"{args.image}: 非 root 実行・read-only ルート・HTTP 疎通{suffix}を確認した")


if __name__ == "__main__":
    main()
