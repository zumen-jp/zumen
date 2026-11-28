// 共有用の画像とアイコンを public/ に作り直す。social-image.html か favicon.svg を変えたときに流し、出力をコミットする。
// 使い方: npx playwright install chromium && node scripts/make-social-images.mjs
import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const template = new URL("social-image.html", import.meta.url);
const out = (name) => fileURLToPath(new URL("../public/" + name, import.meta.url));

const browser = await chromium.launch();
try {
  const page = await browser.newPage({ viewport: { width: 1200, height: 630 }, deviceScaleFactor: 1 });
  await page.goto(template.href, { waitUntil: "networkidle" });
  await page.evaluate(() => document.fonts.ready);
  await page.screenshot({ path: out("og.png") });

  // アイコンは favicon.svg を写す。iOS は透明を黒で埋めるので、apple-touch-icon は角まで主の色で塗る。
  const icon = async (size, bleed) => {
    await page.setViewportSize({ width: size, height: size });
    await page.setContent(
      `<body style="margin:0;background:${bleed ? "#0017c1" : "transparent"}"><img src="../public/favicon.svg" width="${size}" height="${size}" style="display:block" alt="">`,
      { waitUntil: "load" },
    );
    return page.screenshot({ omitBackground: !bleed });
  };
  writeFileSync(out("apple-touch-icon.png"), await icon(180, true));

  // favicon.ico は、PNG を 1 枚だけ入れた ICO にする（6 バイトの見出しと 16 バイトの目次）。
  const png = await icon(48, false);
  const head = Buffer.alloc(22);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(1, 4);
  head.writeUInt8(48, 6);
  head.writeUInt8(48, 7);
  head.writeUInt16LE(1, 10);
  head.writeUInt16LE(32, 12);
  head.writeUInt32LE(png.length, 14);
  head.writeUInt32LE(22, 18);
  writeFileSync(out("favicon.ico"), Buffer.concat([head, png]));
} finally {
  await browser.close();
}
console.log("public/og.png・apple-touch-icon.png・favicon.ico を作り直しました");
