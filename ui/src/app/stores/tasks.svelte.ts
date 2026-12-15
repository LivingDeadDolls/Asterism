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

  byId(id: string) {
    return this.list.find((t) => t.id === id);
  }
}
