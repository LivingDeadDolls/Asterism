import type { Task } from '../../domain/task';
import type { TaskInfo } from '../../domain/task-info';
import type { TaskInfoPort } from '../../ports/TaskInfoPort';
import { removedBranches, removedWorktrees } from './fake-worktree-state';

const NO_GIT = 'なし（git なし）';

/**
 * プロジェクトそのものなら、今のブランチ・リポジトリ本体（main ワークツリー）・リポジトリのフォルダ。
 * タスクなら、タスク作成で決めた値か、設定の既定値と同じ形のそれらしい値を返す。
 */
export class FakeTaskInfoAdapter implements TaskInfoPort {
  async info(task: Task): Promise<TaskInfo> {
    const machine = { name: 'この Mac', kind: 'local' } as const;
    const repo = task.repo;
    if (task.kind === 'repo') {
      const git = repo.git !== false;
      return {
        branch: git ? (repo.branch ?? '（不明）') : NO_GIT,
        worktree: git ? 'main（リポジトリ本体）' : NO_GIT,
        location: repo.root ?? '（不明）',
        machine,
      };
    }
    const l = task.launch;
    const location = l?.location ?? `~/.asterism/worktrees/${repo.name}`;
    const branch = l ? l.branch || NO_GIT : `asterism/${task.slug}`;
    const worktree = l ? l.worktreeName || NO_GIT : task.slug;
    return {
      branch: removedBranches.has(task.id) ? `${branch}（削除済み）` : branch,
      worktree: removedWorktrees.has(task.id) ? `${worktree}（削除済み）` : worktree,
      location: l && !l.worktreeName ? (repo.root ?? location) : `${location}/${l?.worktreeName ?? task.slug}`,
      machine,
    };
  }
}
