// @ts-check
import { copyFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { defineConfig } from 'astro/config';
import { fontLicenses, subsetFonts } from './scripts/subset-fonts.mjs';

// ビルドでは、fontsource のフォントを、サイトで使う文字だけに絞ったものへ差し替え、ライセンスの本文を一緒に置く。
// 開発サーバーでは絞らず、書き足した字もそのまま出す。
/** @type {import('astro').AstroIntegration} */
const siteFonts = {
  name: 'zumen-site-fonts',
  hooks: {
    'astro:config:setup': async ({ command, updateConfig }) => {
      if (command !== 'build') return;
      updateConfig({
        vite: {
          // 小さいフォントを CSS に埋め込ませない。埋め込むと、その字を使わないページも読むことになる。
          build: { assetsInlineLimit: 0 },
          resolve: { alias: await subsetFonts() },
        },
      });
    },
    'astro:build:done': ({ dir }) => {
      mkdirSync(new URL('licenses/', dir), { recursive: true });
      for (const { name, source } of fontLicenses) copyFileSync(source, fileURLToPath(new URL(name, dir)));
    },
  },
};

export default defineConfig({
  site: 'https://zumen.dev',
  trailingSlash: 'always',
  integrations: [siteFonts],
});
