import type { Task } from '../../domain/task';
import type { TaskInfo } from '../../domain/task-info';
import type { TaskInfoPort } from '../../ports/TaskInfoPort';

/** タスク作成で決めた値があればそれを、なければ設定の既定値と同じ形の、それらしい値を返す。 */
export class FakeTaskInfoAdapter implements TaskInfoPort {
  async info(task: Task): Promise<TaskInfo> {
    const l = task.launch;
    return {
      branch: l?.branch ?? `asterism/${task.slug}`,
      worktree: l ? `${l.location}/${l.worktreeName}` : `~/.asterism/worktrees/${task.repo.name}/${task.slug}`,
      machine: { name: 'この Mac', kind: 'local' },
    };
  }
}
