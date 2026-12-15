import { slugify, uniqueSlug } from '../../domain/slug';
import type { Task, TaskLaunch } from '../../domain/task';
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

  /** プロジェクトにタスクを足して開く。slug は指定（Issue なら issue-N）か、タスク名の英数字から作る。 */
  // shortcut: 一覧に足すだけ。worktree を作る処理ができたら TaskPort 経由にする
  add(repo: Task['repo'], title: string, agent: string, launch?: TaskLaunch, preferredSlug?: string): Task {
    const taken = this.list.filter((t) => t.repo.name === repo.name).map((t) => t.slug);
    const slug = uniqueSlug(preferredSlug || slugify(title) || 'task', taken);
    const task: Task = { id: `${repo.name}/${slug}`, repo, slug, title, agent, launch };
    this.list.push(task);
    this.activeId = task.id;
    return task;
  }

  byId(id: string) {
    return this.list.find((t) => t.id === id);
  }
}
