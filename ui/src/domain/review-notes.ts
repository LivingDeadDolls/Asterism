import type { DiffLine, Hunk } from './diff.ts';

/** 差分の行に書いたメモ（レビューのコメント）。まとめてそのタスクのエージェントに送る。 */
export interface ReviewNote {
  id: string;
  /** ワークツリーからの相対パス */
  path: string;
  /** new は変更後の行（追加・前後）、old は変更前の行（削除） */
  side: 'new' | 'old';
  /** 1 から数えた行 */
  line: number;
  /** その行の中身（送るときに添える） */
  excerpt: string;
  text: string;
}

/** 行番号つきの行（追加の行には変更前の番号が、削除の行には変更後の番号が無い） */
export interface NumberedLine extends DiffLine {
  oldNo?: number;
  newNo?: number;
}

/** hunk の見出し（`@@ -12,3 +12,4 @@`）から始まりの番号を読み、行に番号を振る。読めなければ番号なし */
export function numberLines(hunk: Hunk): NumberedLine[] {
  const m = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/.exec(hunk.header);
  if (!m) return hunk.lines.map((l) => ({ ...l }));
  let [o, n] = [Number(m[1]), Number(m[2])];
  return hunk.lines.map((l) => {
    if (l.type === 'add') return { ...l, newNo: n++ };
    if (l.type === 'del') return { ...l, oldNo: o++ };
    return { ...l, oldNo: o++, newNo: n++ };
  });
}

/** メモを付けるときの場所（削除の行は変更前の番号、ほかは変更後の番号） */
export function anchorOf(l: NumberedLine): { side: 'new' | 'old'; line: number } | null {
  if (l.type === 'del') return l.oldNo ? { side: 'old', line: l.oldNo } : null;
  return l.newNo ? { side: 'new', line: l.newNo } : null;
}

/** エージェントに送る文。ファイルと行の順に並べ、行の中身を引用して、メモを続ける */
export function formatNotes(notes: ReviewNote[]): string {
  const sorted = [...notes].sort((a, b) => a.path.localeCompare(b.path) || a.line - b.line);
  const items = sorted.map((n) => {
    const where = `${n.path}:${n.line}${n.side === 'old' ? '（変更前の行）' : ''}`;
    const quote = n.excerpt.trim() ? `\n  > ${n.excerpt.trim()}` : '';
    const body = n.text.trim().split('\n').join('\n  ');
    return `- ${where}${quote}\n  ${body}`;
  });
  return `差分にレビューのメモを付けました。それぞれ対応してください。\n\n${items.join('\n\n')}`;
}
