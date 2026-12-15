import type { Task } from '../../domain/task';
import type { TaskInfo } from '../../domain/task-info';
import type { TaskInfoPort } from '../../ports/TaskInfoPort';

/** タスク作成で決めた値があればそれを、なければ設定の既定値と同じ形の、それらしい値を返す。 */
export class FakeTaskInfoAdapter implements TaskInfoPort {
  async info(task: Task): Promise<TaskInfo> {
    const l = task.launch;
    return {
      branch: l ? l.branch || 'なし（git なし）' : `asterism/${task.slug}`,
      worktree: l ? (l.worktreeName ? `${l.location}/${l.worktreeName}` : 'なし（git なし）') : `~/.asterism/worktrees/${task.repo.name}/${task.slug}`,
      machine: { name: 'この Mac', kind: 'local' },
    };
  }
}
