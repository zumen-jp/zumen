"""JSON の Session で通常の全体保存と遅延編集を同じ DXF で比べる。"""

import argparse
import json
import statistics
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "bindings" / "python"))
from zumen import ZumenError, load

BUDGET = {kind: "unlimited" for kind in (
    "input_bytes", "decoded_bytes", "model_bytes", "records", "elements", "segments", "work"
)}


def lines(count):
    # 全線に異なるハンドルを与える。計測のたびに同じ入力バイト列になる。
    header = b"0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n"
    entities = (
        f"0\nLINE\n5\n{index + 256:X}\n8\n0\n10\n{index}\n20\n0\n11\n{index + 1}\n21\n1\n".encode()
        for index in range(count)
    )
    return header + b"".join(entities) + b"0\nENDSEC\n0\nEOF\n"


def measure(core, data, count, mode, runs):
    with core.open() as session:
        session.push("input.dxf", data)
        session.call(dict(v=1, op="open", input="input.dxf", doc="d", budget=BUDGET))

        def request(op, **fields):
            return session.call(dict(v=1, op=op, doc="d", budget=BUDGET, **fields))["result"]

        picked = request("entities", offset=count - 1, limit=1, fields=["hash"])["items"][0]
        element_hash = picked["hash"]
        document_hash = request("drawing")["hash"]
        result = []
        for run in range(runs + 1):
            edit = dict(kind="transform", id=picked["id"], hash=element_hash, matrix=[1, 0, 1.25, 0, 1, -0.75])
            start = time.perf_counter_ns()
            changed = request(mode, hash=document_hash, edits=[edit])
            if mode == "apply":
                session.take(0)
            edit_end = time.perf_counter_ns()
            element_hash = changed["applied"][0]["hash"]
            request("entities", fields=["hash"], limit=1000)
            read_end = time.perf_counter_ns()
            request("entities", fields=["hash"], limit=1000)
            warm_end = time.perf_counter_ns()
            if mode == "apply_deferred":
                saved = request("save_deferred")
                session.take(saved["blob"])
            else:
                saved = changed
            save_end = time.perf_counter_ns()
            document_hash = saved["hash"]
            if run:
                points = [start, edit_end, read_end, warm_end, save_end]
                result.append([(b - a) / 1_000_000 for a, b in zip(points, points[1:])])
        return [round(statistics.median(stage), 3) for stage in zip(*result)], document_hash


def accepts_budget(core, data, count, mode, phase, kind, limit):
    with core.open() as session:
        session.push("input.dxf", data)
        session.call(dict(v=1, op="open", input="input.dxf", doc="d", budget=BUDGET))

        def request(op, **fields):
            body = dict(v=1, op=op, doc="d", budget=BUDGET)
            body.update(fields)
            return session.call(body)["result"]

        # 直前の文書とキャッシュ状態をそろえ、最後の線を動かす。
        summary = request("apply", edits=[])
        picked = request("entities", offset=count - 1, limit=1, fields=["hash"])["items"][0]
        edit = dict(kind="transform", id=picked["id"], hash=picked["hash"], matrix=[1, 0, 1.25, 0, 1, -0.75])
        try:
            limited = dict(BUDGET, **{kind: limit})
            if phase == "edit":
                request(mode, edits=[edit], hash=summary["hash"], budget=limited)
            else:
                request(mode, edits=[edit], hash=summary["hash"])
                request("entities", fields=["hash"], limit=1000, budget=limited)
        except ZumenError as error:
            response = error.response
            if any(item["code"].startswith("budget.") for item in response["diagnostics"]):
                return False
            raise
        return True


def minimum_budget(core, data, count, mode, phase, kind):
    if accepts_budget(core, data, count, mode, phase, kind, 0):
        return 0
    low, high = 0, 1_000_000
    while not accepts_budget(core, data, count, mode, phase, kind, high):
        low, high = high, 2 * high
    while high - low > 1:
        test = (low + high) // 2
        if accepts_budget(core, data, count, mode, phase, kind, test):
            high = test
        else:
            low = test
    return high


def work_limits(core, count):
    data = lines(count)
    for mode in ("apply", "apply_deferred"):
        for phase in ("edit", "entities"):
            for kind in ("work", "decoded_bytes"):
                limit = minimum_budget(core, data, count, mode, phase, kind)
                print(json.dumps(dict(elements=count, op=mode, phase=phase, kind=kind, minimum=limit)), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", type=Path, required=True)
    parser.add_argument("--elements", type=int, nargs="+", default=[1000, 10000, 100000])
    parser.add_argument("--runs", type=int, default=5)
    parser.add_argument("--budget-elements", type=int, default=0)
    args = parser.parse_args()
    if min(args.elements) < 1 or args.runs < 1 or args.budget_elements < 0:
        parser.error("要素数と繰り返しは正の整数です")
    core = load(args.library)
    if args.budget_elements:
        work_limits(core, args.budget_elements)
    for n in args.elements:
        data = lines(n)
        expected = None
        for mode in ("apply", "apply_deferred"):
            stages, digest = measure(core, data, n, mode, args.runs)
            if expected is not None and expected != digest:
                raise ValueError("全体の保存と遅延編集で最終ハッシュが食い違いました")
            expected = digest
            phases = dict(zip(("edit", "entities", "entities_again", "save"), stages))
            if mode == "apply":
                del phases["save"]
            print(json.dumps(dict(elements=n, bytes=len(data), op=mode, median_ms=phases)), flush=True)


if __name__ == "__main__":
    main()
