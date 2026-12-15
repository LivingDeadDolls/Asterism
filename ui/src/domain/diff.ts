import type { ChangeKind } from './scm';

export interface DiffLine {
  type: 'add' | 'del' | 'ctx';
  text: string;
}

export interface Hunk {
  header: string;
  lines: DiffLine[];
}

export interface FileDiff {
  path: string;
  /** バイナリのファイル（行の差分は無い） */
  binary?: boolean;
  /** 比べた先のコミット（外部の diff ツールでベースの側を出すのに使う）。コミットの無いブランチ・偽の差分は無い */
  from?: string | null;
  hunks: Hunk[];
}

/** 差分の出し方（設定 `diff.context_lines`・`diff.ignore_whitespace`）。 */
export interface DiffOptions {
  context: number;
  ignoreWhitespace: boolean;
}

/** ベースからの変更があるファイル（差分の中身は、表示するときに 1 ファイルずつ読む。DESIGN §7）。 */
export interface ChangedFile {
  path: string;
  kind: ChangeKind;
  /** 名前を変えたときの前の名前 */
  oldPath?: string;
}

/** 差分の見出し（`@@ -0,0`）から、足したファイルかどうかを見分ける（偽の差分の種類を決めるのに使う）。 */
export const isAddedFile = (diff: FileDiff) => diff.hunks[0]?.header.startsWith('@@ -0,0') ?? false;

export function countChanges(diff: FileDiff): { add: number; del: number } {
  const lines = diff.hunks.flatMap((h) => h.lines);
  return { add: lines.filter((l) => l.type === 'add').length, del: lines.filter((l) => l.type === 'del').length };
}
