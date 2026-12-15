import type { Task } from '../../domain/task';
import type { WindowPort } from '../../ports/WindowPort';
import type { TaskStore } from './tasks.svelte';

/**
 * どのタスクを別ウィンドウに出しているか。タスクを選ぶ操作（カードのクリック・⌘1〜⌘9）はここを通し、
 * 別ウィンドウにあるタスクはこのウィンドウでは開かずに、そのウィンドウを前に出す。
 */
export class WindowStore {
  /** 別ウィンドウで開いているタスクの ID */
  detached = $state<string[]>([]);

  constructor(
    private readonly port: WindowPort,
    private readonly tasks: TaskStore,
  ) {}

  /** ウィンドウが閉じたら一覧から外す。戻り値で購読をやめる */
  watch(): () => void {
    return this.port.onClosed((id) => (this.detached = this.detached.filter((d) => d !== id)));
  }

  isDetached(taskId: string) {
    return this.detached.includes(taskId);
  }

  async select(taskId: string) {
    // 別ウィンドウにあるはずでも見つからなければ（閉じた知らせを取りこぼしたとき）、このウィンドウで開く
    if (this.isDetached(taskId) && (await this.port.focusTask(taskId))) return;
    this.detached = this.detached.filter((d) => d !== taskId);
    this.tasks.focus(taskId);
  }

  /** 別ウィンドウに出す。このウィンドウで開いていたら、まだ別ウィンドウに出していないタスクに切り替える */
  async open(task: Task) {
    await this.port.openTask(task);
    if (!this.isDetached(task.id)) this.detached = [...this.detached, task.id];
    if (this.tasks.activeId === task.id) this.tasks.activeId = this.tasks.openTasks.find((t) => !this.isDetached(t.id))?.id ?? null;
  }
}
