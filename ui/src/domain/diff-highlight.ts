import type { Hunk } from './diff';

/** 色を付ける差分の大きさの上限（超えたら色なしで出す。大きな差分で重くしない） */
export const HIGHLIGHT_MAX_LINES = 4000;
/** 1 行の長さの上限（圧縮した JS などは色なし） */
export const HIGHLIGHT_MAX_LINE = 1000;

/** 拡張子・ファイル名から highlight.js の言語（`features/diff/hljs.ts` で読み込むもの）。分からなければ null */
export function languageOf(path: string): string | null {
  const name = path.slice(path.lastIndexOf('/') + 1);
  if (name === 'Dockerfile') return 'dockerfile';
  if (name === 'Makefile') return 'makefile';
  const ext = name.includes('.') ? name.slice(name.lastIndexOf('.') + 1).toLowerCase() : '';
  return LANGUAGE_BY_EXT[ext] ?? null;
}

const LANGUAGE_BY_EXT: Record<string, string> = {
  ...Object.fromEntries(['ts', 'tsx', 'mts', 'cts'].map((e) => [e, 'typescript'])),
  ...Object.fromEntries(['js', 'jsx', 'mjs', 'cjs'].map((e) => [e, 'javascript'])),
  ...Object.fromEntries(['svelte', 'vue', 'html', 'htm', 'xml', 'svg', 'plist'].map((e) => [e, 'xml'])),
  ...Object.fromEntries(['sh', 'bash', 'zsh'].map((e) => [e, 'bash'])),
  ...Object.fromEntries(['c', 'h'].map((e) => [e, 'c'])),
  ...Object.fromEntries(['cpp', 'cc', 'cxx', 'hpp', 'hh', 'm', 'mm'].map((e) => [e, 'cpp'])),
  ...Object.fromEntries(['toml', 'ini', 'cfg'].map((e) => [e, 'ini'])),
  rs: 'rust',
  json: 'json',
  jsonc: 'json',
  css: 'css',
  scss: 'scss',
  md: 'markdown',
  markdown: 'markdown',
  py: 'python',
  go: 'go',
  yml: 'yaml',
  yaml: 'yaml',
  sql: 'sql',
  swift: 'swift',
  kt: 'kotlin',
  kts: 'kotlin',
  java: 'java',
  rb: 'ruby',
  php: 'php',
};

/**
 * hunk ごとに、変更前の側（削除と変わらない行）と変更後の側（追加と変わらない行）をそれぞれまとめて色を付け、行に割り戻す
 * （行ごとに付けると、複数行のコメントや文字列が途中から崩れる）。変わらない行は変更後の側の色。
 * 大きすぎる差分は null（色なしで出す）。`highlight` は 1 つの文の HTML（エスケープ済み）を返すもの
 */
export function highlightHunks(hunks: Hunk[], highlight: (code: string) => string): string[][] | null {
  const lines = hunks.flatMap((h) => h.lines);
  if (lines.length > HIGHLIGHT_MAX_LINES || lines.some((l) => l.text.length > HIGHLIGHT_MAX_LINE)) return null;
  return hunks.map((h) => {
    const out: string[] = new Array(h.lines.length).fill('');
    for (const skip of ['add', 'del'] as const) {
      const index = h.lines.flatMap((l, i) => (l.type === skip ? [] : [i]));
      if (!index.length) continue;
      const html = splitHighlightedLines(highlight(index.map((i) => h.lines[i].text).join('\n')));
      index.forEach((i, k) => (out[i] = html[k] ?? ''));
    }
    return out;
  });
}

/**
 * 色を付けた HTML（highlight.js の `<span class="…">` とエスケープ済みの文字だけ）を行に分ける。
 * 行をまたぐ span は、行の終わりで閉じて次の行の頭で開き直す（行ごとに置いても形が崩れないように）
 */
export function splitHighlightedLines(html: string): string[] {
  const lines: string[] = [];
  const open: string[] = [];
  let cur = '';
  for (const tok of html.match(/<span[^>]*>|<\/span>|[^<]+/g) ?? []) {
    if (tok.startsWith('<span')) {
      open.push(tok);
      cur += tok;
    } else if (tok === '</span>') {
      open.pop();
      cur += tok;
    } else {
      tok.split('\n').forEach((part, i) => {
        if (i > 0) {
          lines.push(cur + '</span>'.repeat(open.length));
          cur = open.join('');
        }
        cur += part;
      });
    }
  }
  lines.push(cur);
  return lines;
}
