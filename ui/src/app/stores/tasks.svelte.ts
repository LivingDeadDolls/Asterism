import type { Task } from '../../domain/task';
import type { TaskPort } from '../../ports/TaskPort';

export class TaskStore {
  list = $state<Task[]>([]);
  activeId = $state<string | null>(null);
  active = $derived(this.list.find((t) => t.id === this.activeId));

  constructor(private readonly port: TaskPort) {}

  async init() {
    this.list = await this.port.list();
    this.activeId ??= this.list[0]?.id ?? null;
  }

  focus(id: string) {
    if (this.list.some((t) => t.id === id)) this.activeId = id;
  }

  /** 1 始まりの番号でタスクを開く（`task.focus.N`）。 */
  focusNth(n: number) {
    const t = this.list[n - 1];
    if (t) this.activeId = t.id;
  }

  /** プロジェクトにタスクを足して開く。 */
  // shortcut: 名前だけの空のタスク。worktree を作る処理ができたら TaskPort 経由にする
  add(repo: Task['repo']): Task {
    const n = this.list.filter((t) => t.repo.name === repo.name && t.slug.startsWith('new-task')).length + 1;
    const task: Task = { id: `${repo.name}/new-task-${n}`, repo, slug: `new-task-${n}`, title: '新しいタスク', agent: 'claude' };
    this.list.push(task);
    this.activeId = task.id;
    return task;
  }

  byId(id: string) {
    return this.list.find((t) => t.id === id);
  }
}
