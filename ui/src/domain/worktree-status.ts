/** ワークツリーやブランチを消す前に知らせる、失われるかもしれない変更。 */
export interface WorktreeStatus {
  /** まだコミットしていない変更（追跡していないファイルを含む）の数 */
  uncommitted: number;
  /** このブランチにしかない（push していない）コミットの数 */
  unpushed: number;
  /** サブモジュールにしか無いコミットの数（ブランチには残らず、ワークツリーと一緒に消える） */
  submoduleUnpushed: number;
  /** そのコミットがあるかを数えられなかったサブモジュールの数 */
  submoduleUnknown: number;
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
    isWorktree && status.submoduleUnpushed
      ? `サブモジュールに、リモートにあると確認できないコミットが ${status.submoduleUnpushed} 件あります。手元にしか無いコミットは、ワークツリーを削除すると失われます。`
      : null,
    isWorktree && status.submoduleUnknown
      ? 'どのリモートにも無いコミットがあるかを確かめられないサブモジュールがあります。ワークツリーを削除すると、そのコミットは失われます。'
      : null,
  ].filter((w): w is string => !!w);
}

/** ワークツリーの削除で、知らせた（lossWarnings）ものだけを消してよいとして渡す（知らせていないものは core が断る）。 */
export function removeOptions(status: WorktreeStatus): { force: boolean; dropSubmoduleCommits: boolean } {
  return { force: status.uncommitted > 0, dropSubmoduleCommits: status.submoduleUnpushed > 0 || status.submoduleUnknown > 0 };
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
