import type { LayoutStatePort } from '../../ports/LayoutStatePort';

// shortcut: localStorage に置いている。SQLite の adapter ができたら差し替える
const key = (taskId: string) => `asterism.layout.${taskId}`;

export class LocalStorageLayoutAdapter implements LayoutStatePort {
  async init(): Promise<void> {}

  load(taskId: string): unknown | null {
    const raw = localStorage.getItem(key(taskId));
    try {
      return raw ? JSON.parse(raw) : null;
    } catch {
      return null;
    }
  }

  save(taskId: string, layout: unknown): void {
    localStorage.setItem(key(taskId), JSON.stringify(layout));
  }

  forget(taskId: string): void {
    localStorage.removeItem(key(taskId));
  }
}
