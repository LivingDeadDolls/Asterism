import type { Task } from '../domain/task';
import type { WorktreeStatus } from '../domain/worktree-status';

/** タスクのワークツリーとローカルブランチの片付け。リモートのブランチには触らない。 */
export interface WorktreePort {
  status(task: Task): Promise<WorktreeStatus>;
  /** ワークツリーのフォルダを消す（git worktree remove）。force はコミットしていない変更があっても消す */
  removeWorktree(task: Task, force: boolean): Promise<void>;
  /** ローカルブランチを消す（git branch -d / force なら -D） */
  deleteBranch(task: Task, force: boolean): Promise<void>;
}
