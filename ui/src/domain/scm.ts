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
  base: string;
  ahead: number;
  behind: number;
  changes: FileChange[];
  commits: Commit[];
}
