/** 全文検索（core の scm.search）で見つかった 1 行。 */
export interface SearchMatch {
  /** 作業ツリーからの相対パス */
  path: string;
  /** 1 から数えた行 */
  line: number;
  text: string;
}

export interface SearchResult {
  matches: SearchMatch[];
  /** 多すぎて途中で打ち切ったか */
  truncated: boolean;
}

/** 見つかった行をファイルごとにまとめる（ファイルの順は見つかった順のまま）。 */
export function groupMatches(matches: SearchMatch[]): { path: string; matches: SearchMatch[] }[] {
  const byPath = new Map<string, SearchMatch[]>();
  for (const m of matches) byPath.set(m.path, [...(byPath.get(m.path) ?? []), m]);
  return [...byPath].map(([path, ms]) => ({ path, matches: ms }));
}
