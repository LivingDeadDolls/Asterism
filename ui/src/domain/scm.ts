export type ChangeKind = 'M' | 'A' | 'D' | 'R' | '?';

export interface FileChange {
  path: string;
  kind: ChangeKind;
  staged: boolean;
}

export interface Commit {
  hash: string;
  subject: string;
}

/** worktree の git の状態。 */
export interface ScmStatus {
  branch: string;
  /** 比べているベース（見つからなければ null。そのときは前後の数を数えない） */
  base: string | null;
  ahead: number;
  behind: number;
  changes: FileChange[];
  commits: Commit[];
}
