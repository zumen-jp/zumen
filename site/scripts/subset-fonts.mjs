// ビルドのときに、サイトから配るフォントを src/ に出てくる文字だけに絞る。astro.config.mjs から呼ぶ。
// fontsource は字を unicode-range で分けたファイルで配る（Noto Sans JP は 120 個ほど）。
// ファイルごとに使う字だけを残し、使わないファイルは @font-face ごと落とす。
import { copyFileSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import subsetFont from "subset-font";

const site = fileURLToPath(new URL("../", import.meta.url));
const outDir = resolve(site, "node_modules/.cache/site-fonts");
// 絞るフォント。css は Base.astro が読み込む名前で、ビルドではここで作る CSS に差し替える。
export const fonts = [
  { name: "noto-sans-jp", css: "@fontsource-variable/noto-sans-jp/wght.css", family: "Noto Sans JP Variable" },
  { name: "noto-sans-mono", css: "@fontsource/noto-sans-mono/400.css", family: "Noto Sans Mono" },
];
// 残す OpenType の機能。global.css が使う詰め（palt）と等幅の数字（tnum）、既定で効くものに限る。
// 縦書き・ルビ・異体字などを残すと、その字形も付いてきて、かなのファイルが倍近くになる。
const keepFeatures = ["kern", "palt", "tnum", "ccmp", "locl", "mark", "mkmk", "liga", "calt"];

// 「U+3042,U+4e00-4e0f」を、両端を含む範囲の並びにする。
function parseRanges(text) {
  return text.split(",").map((token) => {
    const match = /^U\+([0-9a-f?]+)(?:-([0-9a-f]+))?$/i.exec(token.trim());
    if (!match) throw new Error(`unicode-range を読めません: ${token}`);
    // CSS の圧縮は「U+3040-304f」を「U+304?」と書くことがある。
    const start = parseInt(match[1].replaceAll("?", "0"), 16);
    return [start, parseInt(match[2] ?? match[1].replaceAll("?", "f"), 16)];
  });
}

// 符号位置の昇順の並びを、連続をまとめた unicode-range にする。
function formatRanges(points) {
  const parts = [];
  for (let i = 0; i < points.length; ) {
    let j = i;
    while (j + 1 < points.length && points[j + 1] === points[j] + 1) j++;
    const hex = (point) => point.toString(16);
    parts.push(i === j ? `U+${hex(points[i])}` : `U+${hex(points[i])}-${hex(points[j])}`);
    i = j + 1;
  }
  return parts.join(",");
}

// CSS の中の、その書体の @font-face ごとの、フォントのファイル（woff2）と受け持つ字。
export function fontFaces(css, family) {
  return [...css.matchAll(/@font-face\s*\{([^}]*)\}/g)]
    .map((match) => match[1])
    .filter((body) => new RegExp(`font-family:\\s*['"]?${family}['"]?\\s*;`).test(body + ";"))
    .map((body) => ({
      body,
      url: /url\(["']?([^)"']+\.woff2)["']?\)/.exec(body)?.[1],
      ranges: parseRanges(/unicode-range:\s*([^;}]+)/.exec(body)?.[1] ?? ""),
    }));
}

const sourceCss = (font) => resolve(site, "node_modules", font.css);
// 絞る前のフォントが持つ字。ビルドの出力の検査でも使う。
export const sourceFaces = (font) => fontFaces(readFileSync(sourceCss(font), "utf8"), font.family);
// フォントのライセンスの本文。サイトの出力に置く名前と、fontsource のパッケージの中の場所。
export const fontLicenses = fonts.map((font) => ({
  name: `licenses/${font.name}.txt`,
  source: resolve(sourceCss(font), "../LICENSE"),
}));
// ライセンスの本文を、サイトの出力のフォルダー（URL）に置く。
export function copyFontLicenses(dir) {
  mkdirSync(new URL("licenses/", dir), { recursive: true });
  for (const { name, source } of fontLicenses) copyFileSync(source, new URL(name, dir));
}

function sourceChars(folder, points) {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const path = resolve(folder, entry.name);
    if (entry.isDirectory()) sourceChars(path, points);
    else if (/\.(astro|ts|css|mjs|js|json|md|svg|html)$/.test(entry.name)) {
      for (const char of readFileSync(path, "utf8")) points.add(char.codePointAt(0));
    }
  }
  return points;
}

// 絞ったフォントと、それを指す CSS を作る。読み込む名前から作った CSS への差し替え（Vite の alias）を返す。
export async function subsetFonts() {
  // 英数字と記号は、src/ に出てこなくても入れる（版の番号やリンクの文字に備える）。
  const used = new Set(Array.from({ length: 0x7f - 0x20 }, (_, i) => 0x20 + i));
  sourceChars(resolve(site, "src"), used);

  rmSync(outDir, { recursive: true, force: true });
  mkdirSync(outDir, { recursive: true });
  const alias = [];
  for (const font of fonts) {
    const blocks = [];
    let before = 0;
    let after = 0;
    const kept = new Set();
    // 英数字と記号は、latin のほかのファイルも受け持つ。重なる字をブラウザーは後ろの @font-face から取る。
    // fontsource 6 では latin が日本語のファイルより前にあるので、並びのままでは 14 個の日本語のファイルに分かれて入る。
    // latin から順に、まだどのファイルにも入れていない字だけを入れ、英数字と記号を latin にまとめて重複をなくす。
    const isLatin = (face) => /-latin-(?!ext-)/.test(face.url);
    const faces = sourceFaces(font).reverse();
    for (const face of [...faces.filter(isLatin), ...faces.filter((face) => !isLatin(face))]) {
      const points = [...used]
        .filter((point) => !kept.has(point) && face.ranges.some(([start, end]) => start <= point && point <= end))
        .sort((a, b) => a - b);
      if (points.length === 0) continue;
      const source = readFileSync(resolve(sourceCss(font), "..", face.url));
      // 名前の表は、既定で残る著作権の表示（0）に加えて、あればライセンスの文（13）とその URL（14）を残す。
      // fontsource 6 のファイルには 13 と 14 がないので、本文を licenses/ に置く（copyFontLicenses）。
      const subset = await subsetFont(source, String.fromCodePoint(...points), {
        targetFormat: "woff2",
        keepFeatures,
        preserveNameIds: [13, 14],
      });
      const name = basename(face.url);
      writeFileSync(resolve(outDir, name), subset);
      before += source.length;
      after += subset.length;
      for (const point of points) kept.add(point);
      const format = /format\([^)]+\)/.exec(face.body)[0];
      blocks.push(
        "@font-face {" +
          face.body
            .replace(/src:[^;]+/, `src: url(./${name}) ${format}`)
            .replace(/unicode-range:[^;}]+/, `unicode-range: ${formatRanges(points)}`) +
          "}\n",
      );
    }
    const css = resolve(outDir, font.name + ".css");
    writeFileSync(css, blocks.join("\n"));
    alias.push({ find: font.css, replacement: css.replaceAll("\\", "/") });
    const kb = (bytes) => Math.round(bytes / 1024);
    console.log(`フォント: ${font.family} を ${kept.size} 字に絞る（${blocks.length} ファイル、${kb(before)} KB → ${kb(after)} KB）`);
  }
  return alias;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await subsetFonts();
