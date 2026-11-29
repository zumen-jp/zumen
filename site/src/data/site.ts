// サイトの中で使い回す文と表。お知らせ・対応形式は、ここを直す。

export const repo = 'https://github.com/zumen-jp/zumen';
export const webEditor = 'https://editor.zumen.dev/';
export const releaseVersion = '0.5.0';
export const editorCoreVersion = '0.4.0';
export const editorVersion = '0.2.0';
export const editorBytes = '408,286,673';
export const editorSha256 = '4c9fec9bc4bce3b42af3550b587d765b15f58174e12c19e37f129c46132b367d';
export const editorReleaseUrl = `https://github.com/zumen-jp/zumen-editor-releases/releases/tag/v${editorVersion}`;
export const editorLicenseUrl = `https://github.com/zumen-jp/zumen-editor-releases/blob/v${editorVersion}/LICENSE`;
export const editorDownload = `https://github.com/zumen-jp/zumen-editor-releases/releases/download/v${editorVersion}/zumen-editor-${editorVersion}-windows-x64.msi`;
export const drawingOutputs = [
  { format: 'dxf', extension: 'dxf', label: 'DXF' },
  { format: 'sxf', extension: 'p21', label: 'SXF（P21）' },
  { format: 'jww', extension: 'jww', label: 'JWW' },
];
export const releaseUrl = `${repo}/releases/tag/v${releaseVersion}`;
export const releasedSource = (file: string) => `${repo}/blob/v${releaseVersion}/${file}`;

// ナビの並び。ヘッダー・フッター・下層ページの「ほかのページ」で共有する。
export const nav = [
  { href: webEditor, label: '図面を試す' },
  { href: '/editor/', label: 'zumen-editor' },
  { href: '/plugins/', label: 'AI プラグイン' },
  { href: '/features/', label: '特長' },
  { href: '/formats/', label: '対応形式' },
  { href: '/platforms/', label: '対応環境' },
  { href: '/news/', label: 'お知らせ' },
  { href: '/faq/', label: 'よくある質問' },
] as const;

export interface PageInfo {
  // 見出しの上に添える英語の肩書き
  en: string;
  // 見出しの下と、ほかのページの終わりの案内に出す説明
  lead: string;
}

// ナビの各ページの肩書きと説明。下層のページの見出しと、ページの終わりの「ほかのページ」に使う。
export const pages: Record<(typeof nav)[number]['href'], PageInfo> = {
  [webEditor]: { en: 'Web Editor', lead: 'サンプルや手元の図面を、ブラウザーの中だけで表示・照合・AI 編集できます。' },
  '/editor/': {
    en: 'Desktop Editor',
    lead: `CAD 図面・PDF（zmpdf）・BIM を手元で扱い、AI と対話編集できる Windows 11 向け先行版（v${editorVersion}）です。`,
  },
  '/plugins/': { en: 'AI Plugins', lead: 'Codex や Claude Code に zumen を追加し、手元の図面を開いて編集する手順です。' },
  '/features/': { en: 'Features', lead: 'zumen が何をするライブラリ群か、どのように作っているかを説明します。' },
  '/formats/': { en: 'Formats', lead: '形式ごとの、読む・書くの状況と、書かない形式の理由・PDF の扱い方・対象外の形式です。' },
  '/platforms/': { en: 'Platforms', lead: '言語ごとの約束、OS とブラウザーの下限、公開済みのパッケージです。' },
  '/news/': { en: 'News', lead: 'リリースと、開発の大きな節目を知らせます。' },
  '/faq/': { en: 'FAQ', lead: 'zumen について、よくいただく質問と答えです。' },
};

// お知らせは、リリースと大きな節目だけを書く。日々の変更は GitHub の PR とリリースノートに任せる。
export type Tag = 'リリース' | 'お知らせ';

export interface News {
  date: string;
  tag: Tag;
  // 本文は HTML。リンクを含めてよい。
  html: string;
}

export const news: News[] = [
  {
    date: '2026-11-29',
    tag: 'リリース',
    html: `v0.5.0 を公開しました。2 つの図面の変更点を調べ、建物・地形・点群を 3D Tiles、GLB、OBJ、STL に書き出せます。C・C++ 用アーカイブと Android AAR も配布しています。<a href="/platforms/#packages">配布先</a>・<a href="${repo}/blob/v0.5.0/docs/releases/0.5.0.md">リリースノート</a>`,
  },
  {
    date: '2026-11-22',
    tag: 'リリース',
    html: `v0.4.0 を公開しました。ST-Bridge の読み取りと、ブラウザー向けの WebGPU 表示部品を配布します。Java・Swift・Go・Dart・VBA の導入先は<a href="/platforms/#packages">配布先と使い方</a>に、対応環境と API の変更は<a href="${repo}/blob/v0.4.0/docs/releases/0.4.0.md">リリースノート</a>にまとめています。`,
  },
  {
    date: '2026-11-17',
    tag: 'リリース',
    html: `v0.3.0 を公開しました。GeoJSON・SIMA の読み書き、TIFF・GeoTIFF の読み取り、SXF・JWW への変換、LAZ の展開を足し、GNU Linux の配布物を glibc 2.28 で動くように作りました。<a href="/platforms/#packages">配布先と導入手順</a>、<a href="${repo}/releases/tag/v0.3.0">リリースの内容</a>をご覧ください。`,
  },
  {
    date: '2026-11-10',
    tag: 'リリース',
    html: `v0.2.0 を公開しました。図面・BIM の読み書き、土木・地理・点群の読み取りを、Rust・JavaScript・Python・.NET・C・C++・CLI から使えます。<a href="/platforms/#packages">配布先と導入手順</a>、<a href="${repo}/releases/tag/v0.2.0">リリースの内容</a>をご覧ください。`,
  },
  {
    date: '2026-10-24',
    tag: 'お知らせ',
    html: `新しい zumen の開発を、GitHub の <a href="${repo}">zumen-jp/zumen</a> で始めました。`,
  },
];

// ○ 使える・△ 開発中（未公開）・― 予定（link で担当 issue を示す）・※ コア外・別手段で対応・× 扱わない（読める形式の書きなら link で理由を示す）
export type Mark = '○' | '△' | '―' | '※' | '×';

export interface Format {
  // 公開タグの形式台帳でこの行が指すキー。
  ids: string[];
  name: string;
  about: string;
  read: Mark;
  write: Mark;
  // 内容欄の末尾に添える案内リンク
  link?: { href: string; label: string };
  // トップの早見表に出す
  top?: boolean;
}

// 読めるが書かない形式の理由（/formats/ の節）
const noWrite = { href: '/formats/#no-write', label: '書かない理由' };

export const formats: Format[] = [
  { ids: ['sxf'], name: 'SXF', about: '電子納品の CAD データ（SFC・P21・SFZ・P2Z）', read: '○', write: '○', top: true },
  { ids: ['jww'], name: 'JWW', about: 'Jw_cad for Windows の図面', read: '○', write: '○', top: true },
  { ids: ['jwc', 'jws'], name: 'JWC・JWS', about: 'Jw_cad for DOS の図面、Jw_cad の図形', read: '×', write: '×' },
  { ids: ['dxf'], name: 'DXF', about: 'AutoCAD の交換形式', read: '○', write: '○', top: true },
  { ids: ['dwg'], name: 'DWG', about: 'AutoCAD の図面', read: '○', write: '○', top: true },
  {
    ids: ['pdf'],
    name: 'PDF',
    about: '図面の PDF（zmpdf を搭載した zumen-editor や、@zumen-jp/view2d と外部レンダラーの連携で対応）',
    read: '※',
    write: '※',
    link: { href: '/formats/#pdf', label: 'PDF の扱い方' },
  },
  { ids: ['ifc'], name: 'IFC', about: 'BIM・土木のモデル（IFC-SPF・ifcZIP）', read: '○', write: '○', top: true },
  { ids: ['landxml'], name: 'LandXML', about: '線形・地表面などの土木のデータ', read: '○', write: '△', link: { href: `${repo}/blob/main/docs/formats/landxml.md`, label: '書ける線形・縦断・横断・TIN' } },
  { ids: ['citygml'], name: 'CityGML', about: '都市の 3D モデル', read: '○', write: '×', link: noWrite },
  { ids: ['fgd'], name: '基盤地図情報', about: '国土地理院の地理のデータ（GML）', read: '○', write: '×', link: noWrite },
  { ids: ['geojson'], name: 'GeoJSON', about: '地理のデータ（RFC 7946）', read: '○', write: '○' },
  { ids: ['sima'], name: 'SIMA', about: '測量データ共通フォーマット', read: '○', write: '○' },
  { ids: ['tiff'], name: 'TIFF・GeoTIFF', about: '画像と地理参照付きの画像', read: '○', write: '△', link: { href: `${repo}/blob/main/docs/formats/tiff.md`, label: 'TIFF と GeoTIFF の範囲' } },
  { ids: ['extdm'], name: '拡張 DM', about: '測量成果の地理のデータ', read: '○', write: '×', link: noWrite },
  { ids: ['las'], name: 'LAS・LAZ', about: '点群のデータ（書くのは非圧縮の LAS 1.4）', read: '○', write: '△', link: { href: `${repo}/blob/main/docs/formats/las.md`, label: '書ける範囲' } },
  { ids: ['xyz'], name: 'XYZ', about: '点群のテキスト', read: '○', write: '△', link: { href: `${repo}/blob/main/docs/formats/xyz.md`, label: '書ける範囲' } },
  { ids: ['ply'], name: 'PLY', about: '点群・面のデータ', read: '○', write: '×', link: noWrite },
  { ids: ['e57'], name: 'E57', about: '3D スキャナーの点群', read: '○', write: '×', link: noWrite },
  { ids: ['stbridge'], name: 'ST-Bridge', about: '構造のモデル', read: '○', write: '△', link: { href: `${repo}/blob/main/docs/formats/stbridge.md`, label: '2.0.2 に書ける範囲' } },
  {
    ids: ['bebridge', 'cedxm', 'stem'], name: 'BE-Bridge・CEDXM・Stem',
    about: '設備の CAD データ・機器のデータ',
    read: '×',
    write: '×',
  },
];

export const hostApps = [
  'Revit',
  'AutoCAD',
  'Civil 3D',
  'Dynamo',
  'pyRevit',
  'Rhino・Grasshopper',
  'Excel',
  'QGIS',
  'ArcGIS Pro',
  'Blender',
  'FreeCAD',
  'SketchUp',
  'Unity',
];

export interface Faq {
  q: string;
  // 答えは HTML。リンクを含めてよい。
  a: string;
  top?: boolean;
}

export const faqs: Faq[] = [
  {
    q: '今すぐ使えますか。',
    a: `v${releaseVersion} を公開しています。<a href="/platforms/#packages">言語ごとの配布先と導入手順</a>をご覧ください。ブラウザーでは <a href="${webEditor}">zumen-editor-web</a> で試せます。対応する形式と操作は<a href="/formats/">対応形式</a>で案内しています。`,
    top: true,
  },
  {
    q: '費用はかかりますか。会社の業務で使えますか。',
    a: 'MIT License または Apache License 2.0 で公開しており、費用はかかりません。社内のシステムや製品に組み込んで使えます。',
    top: true,
  },
  {
    q: '図面を外部のサーバーに送りますか。',
    a: '送りません。図面は、利用者のパソコン・ブラウザー・社内のサーバーの中で読みます。',
    top: true,
  },
  {
    q: 'PDF の図面は扱えますか。',
    a: 'オープンソースの zumen コア本体には含めていませんが、2 つの方法で対応できます。デスクトップ版の <a href="/editor/">zumen-editor</a> は純 Rust 製 PDF エンジン zmpdf を搭載しており、PDF 図面の閲覧・文字抽出・実寸計測・OSNAP・改訂差分・原本保持赤入れ・DXF 取り込み・ベクター PDF 出図を行えます。ライブラリとして組み込む場合は、<code>@zumen-jp/view2d</code> と pdf.js などの連携で図面内の PDF 下絵（PDFUNDERLAY）を表示できます。詳しくは<a href="/formats/#pdf">対応形式の「PDF の扱い方」</a>をご覧ください。',
    top: true,
  },
  {
    q: '電子納品の SXF や Jw_cad の図面を読めますか。',
    a: '公開版で SXF（SFC・P21・SFZ・P2Z）と JWW を読めます。対応する図形と書き戻しの範囲は<a href="/formats/">対応形式</a>をご覧ください。',
  },
  {
    q: 'どの言語・ソフトから使えますか。',
    a: 'Rust、TypeScript・JavaScript、Python、.NET、C・C++、Java、Swift、Go、Dart、VBA から利用できます。コマンドラインや MCP から使う CLI も配布しています。<a href="/platforms/#packages">言語ごとの配布先と導入手順</a>をご覧ください。',
  },
  {
    q: '読めなかった図形はどうなりますか。',
    a: '黙って捨てず、読めなかったものの種類・件数・場所を診断として返します。',
  },
  {
    q: '不具合の報告や、開発への参加はできますか。',
    a: `できます。<a href="${repo}/issues">GitHub の issue</a> で受け付けます。参加の手順は <a href="${repo}/blob/main/CONTRIBUTING.md">CONTRIBUTING.md</a> にあります。脆弱性は <a href="${repo}/blob/main/SECURITY.md">SECURITY.md</a> の手順で知らせてください。`,
  },
];
