/** ワークツリーやブランチを消す前に知らせる、失われるかもしれない変更。 */
export interface WorktreeStatus {
  /** まだコミットしていない変更（追跡していないファイルを含む）の数 */
  uncommitted: number;
  /** push していない（リモートにない）コミットの数 */
  unpushed: number;
  /** ワークツリーのフォルダがまだあるか */
  worktreeExists: boolean;
  /** ローカルブランチがまだあるか */
  branchExists: boolean;
}

/** 消す前に知らせる、失われるかもしれない変更の説明。 */
export function lossWarnings(status: WorktreeStatus, target: 'worktree' | 'branch'): string[] {
  const isWorktree = target === 'worktree';
  return [
    isWorktree && status.uncommitted ? `まだコミットしていない変更が ${status.uncommitted} 件あります。消すと失われます。` : null,
    status.unpushed
      ? isWorktree
        ? `push していないコミットが ${status.unpushed} 件あります。ワークツリーを消してもブランチには残ります。`
        : `push していないコミットが ${status.unpushed} 件あります。このブランチにしかないコミットは失われます。`
      : null,
  ].filter((w): w is string => !!w);
}
