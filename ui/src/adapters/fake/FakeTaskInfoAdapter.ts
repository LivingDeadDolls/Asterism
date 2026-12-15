import type { Task } from '../../domain/task';
import type { TaskInfo } from '../../domain/task-info';
import type { TaskInfoPort } from '../../ports/TaskInfoPort';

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
    return {
      branch: l ? l.branch || NO_GIT : `asterism/${task.slug}`,
      worktree: l ? l.worktreeName || NO_GIT : task.slug,
      location: l && !l.worktreeName ? (repo.root ?? location) : `${location}/${l?.worktreeName ?? task.slug}`,
      machine,
    };
  }
}
