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
    isWorktree && status.uncommitted ? `コミットしていない変更が ${status.uncommitted} 件あります。削除すると失われます。` : null,
    status.unpushed
      ? isWorktree
        ? `push していないコミットが ${status.unpushed} 件あります。ワークツリーを削除してもブランチには残ります。`
        : `push していないコミットが ${status.unpushed} 件あります。このブランチにしかないコミットは失われます。`
      : null,
  ].filter((w): w is string => !!w);
}

/** 差分を取るときのベースとして覚える値（ref の名前か、作ったときの HEAD のコミット。空のブランチは null）。 */
export function baseOf(base: WorktreeCreated['base']): string | null {
  return base.kind === 'ref' ? base.name : base.kind === 'head' ? base.commit : null;
}

/** ワークツリーを作った結果（core の worktree.create）。 */
export interface WorktreeCreated {
  /** 作ったフォルダ（絶対パス） */
  path: string;
  /** 分岐元: 指定の ref／今の HEAD（ref が無いとき）／空のブランチ（コミットが無いとき） */
  base: { kind: 'ref'; name: string } | { kind: 'head'; commit: string } | { kind: 'orphan' };
  /** 準備（worktree.setup）の結果。失敗してもワークツリーは残る */
  setup: { copied: string[]; linked: string[]; ran: { command: string; ok: boolean; output: string }[]; error: string | null };
}
