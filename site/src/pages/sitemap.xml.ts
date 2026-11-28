// 検索エンジンに渡すページの一覧。src/pages の .astro から作るので、ページを足せば載る。404 は載せない。
import type { APIRoute } from 'astro';

const paths = Object.keys(import.meta.glob('./*.astro'))
  .map((file) => file.replace(/^\.\/(.+)\.astro$/, '$1'))
  .filter((name) => name !== '404')
  .map((name) => (name === 'index' ? '/' : `/${name}/`))
  .sort();

export const GET: APIRoute = ({ site }) => {
  const urls = paths.map((path) => `  <url><loc>${new URL(path, site)}</loc></url>`).join('\n');
  return new Response(
    `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls}\n</urlset>\n`,
    { headers: { 'Content-Type': 'application/xml; charset=utf-8' } },
  );
};
