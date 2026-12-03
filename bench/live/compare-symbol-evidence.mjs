// AddSymbol のネイティブ・WASI 試験が出す保存ハッシュ・予算境界・履歴の記録を照合する。
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const paths = process.argv.slice(2);
if (paths.length !== 2) {
  throw new Error("使い方: node bench/live/compare-symbol-evidence.mjs <ネイティブのログ> <WASI のログ>");
}
const records = paths.map((path) => {
  const content = readFileSync(path, "utf8");
  const passed = content.match(/test result: ok\. (\d+) passed; 0 failed;/);
  assert.ok(passed && Number(passed[1]) > 0, `${path}: 試験の成功を確かめられない`);
  const evidence = [...content.matchAll(/live-edit-budget[^\r\n]+/g)].map(([line]) => line).sort();
  assert.ok(evidence.length > 0, `${path}: 比較する記録がない`);
  return { passed: Number(passed[1]), evidence };
});
assert.deepEqual(records[0], records[1]);
console.log(`${records[0].passed} 試験ずつ成功。保存ハッシュ・予算・履歴・境界結果 ${records[0].evidence.length} 件が一致。`);
