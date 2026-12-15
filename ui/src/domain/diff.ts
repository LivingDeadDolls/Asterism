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
  hunks: Hunk[];
}

export function countChanges(diff: FileDiff): { add: number; del: number } {
  const lines = diff.hunks.flatMap((h) => h.lines);
  return { add: lines.filter((l) => l.type === 'add').length, del: lines.filter((l) => l.type === 'del').length };
}
