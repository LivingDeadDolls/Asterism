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
  /** 直前のコミットを直せるか（core が決める。無ければ commits があるかで決める） */
  amendable?: boolean;
}

/** CI の結果（asterism-forge の `Check`。今のコミットの、ワークフローごとの最後の実行）。 */
export interface CiCheck {
  name: string;
  state: 'pending' | 'success' | 'failure' | 'neutral';
  url: string;
}

/** まとめた結果: 1 つでも実行中なら実行中、1 つでも失敗なら失敗、それ以外で成功があれば成功。CI が無ければ null */
export function ciSummary(checks: CiCheck[]): 'pending' | 'success' | 'failure' | null {
  if (checks.some((c) => c.state === 'pending')) return 'pending';
  if (checks.some((c) => c.state === 'failure')) return 'failure';
  return checks.some((c) => c.state === 'success') ? 'success' : null;
}
