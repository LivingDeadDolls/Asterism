/** エクスプローラーのアイコンの種類（VS Code のファイルアイコンテーマのような色分け）。 */
export type FileKind = 'git' | 'image' | 'code' | 'data' | 'markdown' | 'lock' | 'document';

export interface FileLook {
  kind: FileKind;
  /** アイコンの色（CSS の色） */
  color: string;
}

const GRAY = '#8b98a5';

/** ファイル名で決めるもの（拡張子より先に見る）。 */
const BY_NAME: Record<string, FileLook> = {
  '.gitignore': { kind: 'git', color: '#f05033' },
  '.gitattributes': { kind: 'git', color: '#f05033' },
  '.gitmodules': { kind: 'git', color: '#f05033' },
  '.gitkeep': { kind: 'git', color: '#f05033' },
  'package-lock.json': { kind: 'lock', color: GRAY },
  'pnpm-lock.yaml': { kind: 'lock', color: GRAY },
  'Cargo.lock': { kind: 'lock', color: GRAY },
  'yarn.lock': { kind: 'lock', color: GRAY },
};

const BY_EXT: Record<string, FileLook> = {
  png: { kind: 'image', color: '#e879a6' },
  jpg: { kind: 'image', color: '#e879a6' },
  jpeg: { kind: 'image', color: '#e879a6' },
  gif: { kind: 'image', color: '#e879a6' },
  webp: { kind: 'image', color: '#e879a6' },
  svg: { kind: 'image', color: '#e879a6' },
  ico: { kind: 'image', color: '#e879a6' },
  icns: { kind: 'image', color: '#e879a6' },
  ts: { kind: 'code', color: '#3178c6' },
  tsx: { kind: 'code', color: '#3178c6' },
  js: { kind: 'code', color: '#e5c07b' },
  jsx: { kind: 'code', color: '#e5c07b' },
  mjs: { kind: 'code', color: '#e5c07b' },
  cjs: { kind: 'code', color: '#e5c07b' },
  rs: { kind: 'code', color: '#dea584' },
  svelte: { kind: 'code', color: '#ff3e00' },
  py: { kind: 'code', color: '#4b8bbe' },
  go: { kind: 'code', color: '#00add8' },
  css: { kind: 'code', color: '#7c6cf2' },
  html: { kind: 'code', color: '#e44d26' },
  sh: { kind: 'code', color: '#89e051' },
  json: { kind: 'data', color: '#e5c07b' },
  toml: { kind: 'data', color: '#9c4221' },
  yaml: { kind: 'data', color: '#cb171e' },
  yml: { kind: 'data', color: '#cb171e' },
  md: { kind: 'markdown', color: '#519aba' },
  mdx: { kind: 'markdown', color: '#519aba' },
};

/** ファイル名からアイコンの種類と色を決める。知らない種類はグレーの紙。 */
export function fileLook(name: string): FileLook {
  if (BY_NAME[name]) return BY_NAME[name];
  if (name.startsWith('.git')) return BY_NAME['.gitignore'];
  const dot = name.lastIndexOf('.');
  const ext = dot > 0 ? name.slice(dot + 1).toLowerCase() : '';
  return BY_EXT[ext] ?? { kind: 'document', color: GRAY };
}
