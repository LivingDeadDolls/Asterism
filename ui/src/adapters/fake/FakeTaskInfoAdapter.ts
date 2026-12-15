import type { Task } from '../../domain/task';
import type { TaskInfo } from '../../domain/task-info';
import type { TaskInfoPort } from '../../ports/TaskInfoPort';

/** worktree の既定の置き場所と命名（設定の既定値と同じ）から作った、それらしい値。 */
export class FakeTaskInfoAdapter implements TaskInfoPort {
  async info(task: Task): Promise<TaskInfo> {
    return {
      branch: `asterism/${task.slug}`,
      worktree: `~/.asterism/worktrees/${task.repo.name}/${task.slug}`,
      machine: { name: 'この Mac', kind: 'local' },
    };
  }
}
