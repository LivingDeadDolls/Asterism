import type { Task } from '../../domain/task';
import type { WindowPort } from '../../ports/WindowPort';

/** ブラウザ版: 別のタブ（`?task=<ID>`）で開く。開いているか・閉じたかは分からないので、前に出すことはしない。 */
export class BrowserWindowAdapter implements WindowPort {
  currentTask(): string | null {
    return new URLSearchParams(location.search).get('task');
  }

  async openTask(task: Task): Promise<void> {
    // 名前を付けて開くと、同じタスクなら同じタブを使い回す
    window.open(`${location.pathname}?task=${encodeURIComponent(task.id)}`, `asterism-task-${task.id}`);
  }

  async focusTask(): Promise<boolean> {
    return false;
  }

  onClosed(): () => void {
    return () => {};
  }

  // ブラウザ版にはメニューバーのアイコンが無い
  onFocusRequest(): () => void {
    return () => {};
  }
}
