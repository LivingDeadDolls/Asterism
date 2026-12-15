import { invoke } from '@tauri-apps/api/core';
import type { Task } from '../../domain/task';
import type { WindowPort } from '../../ports/WindowPort';

declare global {
  interface Window {
    /** src-tauri/src/commands/task_window.rs が、ページを読み込む前に入れる */
    __ASTERISM_WINDOW__?: { task?: string };
  }
}

/** src-tauri/src/commands/task_window.rs */
export class TauriWindowAdapter implements WindowPort {
  currentTask(): string | null {
    return window.__ASTERISM_WINDOW__?.task ?? null;
  }

  openTask(task: Task): Promise<void> {
    return invoke('task_window_open', { taskId: task.id, title: task.title });
  }

  focusTask(taskId: string): Promise<boolean> {
    return invoke('task_window_focus', { taskId });
  }
}
