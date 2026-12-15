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
