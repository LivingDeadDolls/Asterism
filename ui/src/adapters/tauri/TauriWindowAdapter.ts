import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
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

  onClosed(listener: (taskId: string) => void): () => void {
    const off = listen<string>('task-window-closed', (e) => listener(e.payload));
    return () => void off.then((f) => f());
  }

  /** src-tauri/src/tray.rs がメインのウィンドウに送る `tray-focus` */
  onFocusRequest(listener: (r: { task: string; panel?: string }) => void): () => void {
    const off = listen<{ task: string; panel?: string }>('tray-focus', (e) => listener(e.payload));
    return () => void off.then((f) => f());
  }
}
