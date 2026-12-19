import type { Task } from '../../domain/task';
import type { TaskInfo } from '../../domain/task-info';
import { worktreeLaunch } from '../../domain/worktree-target.ts';
import type { TaskInfoPort } from '../../ports/TaskInfoPort';
import type { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';

const NO_GIT = 'なし（git なし）';
const machine = { name: 'この Mac', kind: 'local' } as const;

/**
 * タスクがどこで動いているか（アプリのとき）。ワークツリーを持つタスクは場所を絶対パスにし、
 * 消えているワークツリー・ブランチには「（削除済み）」を付ける（状態は core の worktree.status = git から読む）。
 */
export class CoreTaskInfoAdapter implements TaskInfoPort {
  private readonly worktrees: CoreWorktreeAdapter;

  constructor(worktrees: CoreWorktreeAdapter) {
    this.worktrees = worktrees;
  }

  async info(task: Task): Promise<TaskInfo> {
    const repo = task.repo;
    const git = repo.git !== false;
    if (task.kind === 'repo') {
      return { branch: git ? (repo.branch ?? '（不明）') : NO_GIT, worktree: git ? 'main（リポジトリ本体）' : NO_GIT, location: repo.root ?? '（不明）', machine };
    }
    const l = worktreeLaunch(task);
    if (!l || !repo.root) {
      // ワークツリーを作らずに動くタスク（git なしのプロジェクト・場所を決めずに作ったデモのタスク）は、リポジトリのフォルダで動く
      return {
        branch: git ? (repo.branch ?? '（不明）') : NO_GIT,
        worktree: git ? 'なし（リポジトリ本体で動く）' : NO_GIT,
        location: repo.root ?? '（不明）',
        machine,
      };
    }
    const [{ path }, status] = await Promise.all([this.worktrees.where(repo, l).catch(() => ({ path: l.location })), this.worktrees.status(task)]);
    const gone = (exists: boolean) => (exists ? '' : '（削除済み）');
    return { branch: `${l.branch}${gone(status.branchExists)}`, worktree: `${l.worktreeName}${gone(status.worktreeExists)}`, location: path, machine };
  }
}
