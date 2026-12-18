/** ターミナルの 1 行から見つけたファイルのパス（列は 0 から、end は含まない）。 */
export interface PathLink {
  start: number;
  end: number;
  path: string;
  line?: number;
}

// `src/app.ts:12:3`・`./a/b.rs`・`/abs/x.md:4` のような、スラッシュを 1 つ以上含むパス（行・列は省略可）か、
// `README.md:3` のような行つきのファイル名（スラッシュが無いものは、行が無いと文と見分けにくいので数えない）。URL（`://` の後ろ）は数えない
const PATH = /(?<![\w./:-])((?:\.{1,2}\/|\/)?[\w.@-]+(?:\/[\w.@-]+)+|[\w@-][\w.@-]*\.[A-Za-z0-9]+(?=:\d))(?::(\d+)(?::\d+)?)?/g;

/** 1 行の中のファイルのパス。拡張子かフォルダ区切りのある語だけ（`a/b` のような単語の並びは、拡張子が無ければ数えない） */
export function findPathLinks(text: string): PathLink[] {
  const out: PathLink[] = [];
  for (const m of text.matchAll(PATH)) {
    const path = m[1];
    const before = text.slice(0, m.index);
    if (/[a-z][\w+.-]*:\/\/\S*$/i.test(before)) continue; // URL の中
    if (!/\.[A-Za-z0-9]+$/.test(path) && !path.startsWith('./') && !path.startsWith('/')) continue;
    out.push({ start: m.index, end: m.index + m[0].length, path, ...(m[2] ? { line: Number(m[2]) } : {}) });
  }
  return out;
}

/**
 * 見つけたパスを、ワークツリーからの相対パスにする（`file.open` の形）。ワークツリーの外の絶対パスは null（開けない）。
 * `./`・`../` はワークツリーの直下から見たものとして扱う（シェルで cd した先は分からないため）。
 */
export function toWorktreePath(path: string, worktree: string | null): string | null {
  let rel = path;
  if (path.startsWith('/')) {
    if (!worktree || !path.startsWith(`${worktree.replace(/\/$/, '')}/`)) return null;
    rel = path.slice(worktree.replace(/\/$/, '').length + 1);
  }
  // `.`・`..` を畳む。途中の `..` でワークツリーの外へ出るものは開かない
  const out: string[] = [];
  for (const seg of rel.split('/')) {
    if (seg === '..') {
      if (!out.length) return null;
      out.pop();
    } else if (seg !== '.' && seg !== '') out.push(seg);
  }
  return out.join('/') || null;
}
