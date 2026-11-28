// 案内サイトの出力に JavaScript を混ぜず、公開に要る CSP・ヘッダー・リダイレクトをビルドのたびに確かめる。
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const dist = fileURLToPath(new URL("../dist/", import.meta.url));
function files(folder) {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const path = resolve(folder, entry.name);
    return entry.isDirectory() ? files(path) : [path];
  });
}
const output = files(dist);
const origin = "https://zumen.dev";
assert.equal(existsSync(resolve(dist, "viewer")), false, "廃止した簡易ビューアー（dist/viewer）が残っている");

for (const path of output.filter((entry) => entry.endsWith(".html"))) {
  const html = readFileSync(path, "utf8");
  assert.doesNotMatch(html, /<script\b/i, `案内ページに script がある: ${path}`);
  // CSP3 §3.3。先に現れた link や script の読み込みは meta CSP では止められない。
  assert.match(
    html,
    /<head>\s*<meta charset="utf-8">\s*(?:<!--[\s\S]*?-->\s*)?<meta http-equiv="Content-Security-Policy" content="script-src 'none'; connect-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'">/i,
    `案内ページの先頭にスクリプトを拒否する CSP がない: ${path}`,
  );
  assert.doesNotMatch(html, /href="\/viewer\//, `廃止した /viewer/ へのリンクが残っている: ${path}`);
}

// 検索と共有に渡す情報。sitemap は正規の URL を書いたページと過不足なく合わせる。
const canonicals = output
  .filter((entry) => entry.endsWith(".html"))
  .flatMap((path) => {
    const html = readFileSync(path, "utf8");
    const canonical = /<link rel="canonical" href="([^"]+)">/.exec(html)?.[1];
    if (!canonical) return [];
    assert.ok(html.includes(`<meta property="og:image" content="${origin}/og.png">`), `共有用の画像の指定がない: ${path}`);
    assert.ok(html.includes('<meta name="twitter:card" content="summary_large_image">'), `共有用のカードの指定がない: ${path}`);
    return [canonical];
  })
  .sort();
assert.ok(canonicals.length > 0 && canonicals.every((url) => url.startsWith(origin + "/")));
const sitemap = [...readFileSync(resolve(dist, "sitemap.xml"), "utf8").matchAll(/<loc>([^<]+)<\/loc>/g)].map((m) => m[1]).sort();
assert.deepEqual(sitemap, canonicals, "sitemap.xml が、正規の URL を書いたページと合わない");
assert.match(readFileSync(resolve(dist, "robots.txt"), "utf8"), /^Sitemap: https:\/\/zumen\.dev\/sitemap\.xml$/m);
// PNG は先頭の 8 バイトに続く IHDR に、幅と高さを 4 バイトずつ持つ。
const og = readFileSync(resolve(dist, "og.png"));
assert.deepEqual([og.readUInt32BE(16), og.readUInt32BE(20)], [1200, 630], "共有用の画像が 1200×630 でない");
for (const name of ["favicon.ico", "favicon.svg", "apple-touch-icon.png"]) {
  assert.ok(existsSync(resolve(dist, name)), `アイコンがない: ${name}`);
}

const indexHtml = readFileSync(resolve(dist, "index.html"), "utf8");
assert.match(indexHtml, /href="https:\/\/editor\.zumen\.dev\/"/, "トップページに editor.zumen.dev へのリンクがない");

const headers = readFileSync(resolve(dist, "_headers"), "utf8");
assert.match(headers, /^\/\*\r?\n\s+Cache-Control: public, max-age=0, must-revalidate, no-transform/m);
assert.match(headers, /Referrer-Policy: no-referrer/);
assert.match(headers, /X-Content-Type-Options: nosniff/);
// no-transform は配信側の圧縮も止める。名前に中身のハッシュが入る資産は、外して長く持たせる。
assert.match(headers, /^\/_astro\/\*\r?\n\s+! Cache-Control\r?\n\s+Cache-Control: public, max-age=31536000, immutable$/m);
assert.ok(
  output.some((entry) => /[\\/]_astro[\\/][^\\/]+\.css$/.test(entry)),
  "CSS が /_astro/ の外に出ている。_headers の圧縮とキャッシュの指定が効かない",
);

const redirects = readFileSync(resolve(dist, "_redirects"), "utf8");
assert.match(redirects, /^\/viewer https:\/\/editor\.zumen\.dev\/ 301$/m);
assert.match(redirects, /^\/viewer\/\* https:\/\/editor\.zumen\.dev\/ 301$/m);

console.log("サイトの出力: 全ページの script なし・先頭の CSP・editor.zumen.dev リンク・sitemap と共有用の画像・/viewer/ 転送・ヘッダーを確認");
