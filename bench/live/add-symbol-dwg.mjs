// DWG の名前付き記号定義追加を、同じ入力で修正前後に流す（#963）。
// 時間は core-live の内部計時。入力生成・事前の open/drawing・Session の応答用保存は除く。
// 参照経路の apply 内部で行う保存・再読は計時に含む。
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { arch, cpus, platform, release } from "node:os";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const { values } = parseArgs({
  options: {
    core: { type: "string" },
    generator: { type: "string" },
    before: { type: "string" },
    out: { type: "string", default: "target/bench-add-symbol-dwg" },
    counts: { type: "string", default: "10000,100000,1000000" },
    threads: { type: "string", default: "1,4" },
    runs: { type: "string", default: "3" },
  },
});
if (!values.core || !values.generator) {
  throw new Error("使い方: node bench/live/add-symbol-dwg.mjs --core <core-live> --generator <live> [--before <修正前の core-live>] [--out <記録先>] [--counts 10000,100000,1000000] [--threads 1,4] [--runs 3]");
}
const numbers = (text) => text.split(",").map((part) => {
  const value = Number(part);
  if (!Number.isSafeInteger(value) || value < 1) {
    throw new Error(`正の整数で指定する: ${part}`);
  }
  return value;
});
const counts = numbers(values.counts);
if (counts.some((count) => count > 100_000 && count % 100_000 !== 0)) {
  throw new Error("10 万件を超える規模は、10 万の倍数で指定する");
}
const threads = numbers(values.threads);
const [runs] = numbers(values.runs);
if (values.runs.includes(",")) throw new Error("runs は 1 つの整数で指定する");
const root = fileURLToPath(new URL("../../", import.meta.url));
const out = resolve(values.out);
const core = resolve(values.core);
const generator = resolve(values.generator);
const before = values.before ? resolve(values.before) : null;
mkdirSync(out, { recursive: true });

function run(binary, args, log, input) {
  console.log(`${binary} ${args.join(" ")}`);
  const child = spawnSync(binary, args, {
    cwd: root, encoding: "utf8", maxBuffer: 16 * 1024 * 1024, input,
  });
  writeFileSync(join(out, log), `${child.stdout ?? ""}${child.stderr ?? ""}`);
  if (child.error || child.status !== 0) {
    throw new Error(`${log}: ${child.error?.message ?? `終了コード ${child.status}, signal=${child.signal}`}`);
  }
  return child.stdout;
}

const inputs = ["r2000", "r2004", "r2018"].map((version) => ({
  name: `public-${version}`,
  path: join(root, "samples/dwg", `zumen-layout-${version}.dwg`),
  nominalGridElements: 0,
}));
const seed = inputs.find((input) => input.name === "public-r2018").path;
const grids = new Map();
function grid(count) {
  if (grids.has(count)) return grids.get(count);
  const name = `grid-r2018-${count}`;
  const path = join(out, `${name}.dwg`);
  run(generator, ["grid", seed, path, String(count), "--threads", "1"], `${name}.generate.log`);
  grids.set(count, path);
  return path;
}
for (const count of counts) {
  const name = `grid-r2018-${count}`;
  const gridBaseElements = Math.min(count, 100_000);
  const tiles = count / gridBaseElements;
  const base = grid(gridBaseElements);
  const path = tiles === 1 ? base : join(out, `${name}.dwg`);
  // 試作の grid は追加済みハンドルの走査が二次になるため、大きい入力は grow で作る。
  // grow は元図面の対応する要素も写すので、公称規模と実際の生存行数を分けて記録する。
  if (tiles > 1) {
    run(generator, ["grow", base, path, String(tiles), "--threads", "1"], `${name}.generate.log`);
  }
  inputs.push({ name, path, nominalGridElements: count, gridBaseElements, tiles });
}
for (const input of inputs) {
  const data = readFileSync(input.path);
  input.bytes = data.byteLength;
  input.sha256 = createHash("sha256").update(data).digest("hex");
  const stdout = run(core, ["open", input.path, "--threads", "1", "--decoded-mib", "16384"], `${input.name}.rows.log`, "\n");
  const rows = /^ready\tpid=\d+\trows=(\d+)$/m.exec(stdout);
  if (!rows) throw new Error(`${input.name}: 生存行数を読めない`);
  input.liveRows = Number(rows[1]);
}
const record = {
  date: new Date().toISOString(),
  environment: { platform: platform(), arch: arch(), release: release(), node: process.version, cpu: cpus()[0]?.model },
  commands: { core, generator, before },
  runs, threads, inputs, measurements: [],
};
const save = () => writeFileSync(join(out, "results.json"), `${JSON.stringify(record, null, 2)}\n`);
save();
for (const input of inputs) {
  // 変更前は 1 スレッドで測り、変更後の 1・4 スレッドと同じ入力を使う。
  const variants = [
    ...(before ? [{ label: "before", binary: before, threads: [1] }] : []),
    { label: "after", binary: core, threads },
  ];
  for (const variant of variants) {
    for (const threadCount of variant.threads) {
      const args = ["measure", input.path, "--scenario", "symbol-rereads", "--threads", String(threadCount), "--runs", String(runs), "--decoded-mib", "16384"];
      const log = `${input.name}.${variant.label}.${threadCount}t.log`;
      const stdout = run(variant.binary, args, log);
      const times = {};
      let rereads;
      let rejected;
      let measuredRuns;
      for (const line of stdout.trim().split("\n")) {
        const fields = line.split("\t");
        if (fields[0] === "time") {
          times[fields[1]] = Object.fromEntries(fields.slice(2).map((field) => {
            const [name, value] = field.split("=");
            return [name, Number(value)];
          }));
        }
        if (fields[0] === "rereads" && fields[1] === "symbol.add") {
          rereads = Number(fields[2]);
          measuredRuns = Number(fields[3]?.split("=")[1]);
          rejected = Number(fields[4]?.split("=")[1]);
        }
      }
      const measurement = { input: input.name, variant: variant.label, threads: threadCount, times, rereads, rejected, log };
      record.measurements.push(measurement);
      save();
      if (measuredRuns !== runs || rejected !== 0 || !Number.isSafeInteger(rereads)
          || !["symbol.add.apply", "symbol.add.undo"].every((name) => {
            const timing = times[name];
            return timing?.runs === runs && [timing.median_us, timing.min_us, timing.max_us].every(Number.isFinite);
          })) {
        throw new Error(`${log}: 追加・取り消しの全試行が成功したことを確かめられない`);
      }
      if (variant.label === "after" && rereads !== 0) {
        throw new Error(`${log}: ${rereads}/${runs} 回、全体を読み直した`);
      }
      console.log(JSON.stringify(measurement));
    }
  }
}
console.log(join(out, "results.json"));
