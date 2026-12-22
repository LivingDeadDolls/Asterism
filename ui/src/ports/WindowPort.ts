import type { Task } from '../domain/task';

/** タスクを別ウィンドウで開く（サイドバーなしで、そのタスクの作業画面だけを出すウィンドウ）。 */
export interface WindowPort {
  /** このウィンドウが 1 つのタスク専用なら、そのタスク ID。メインのウィンドウなら null */
  currentTask(): string | null;
  /** そのタスクのウィンドウを開く。すでにあれば前に出す */
  openTask(task: Task): Promise<void>;
  /** そのタスクのウィンドウがあれば前に出して true を返す */
  focusTask(taskId: string): Promise<boolean>;
  /** タスクのウィンドウが閉じたら呼ぶ。戻り値で購読をやめる */
  onClosed(listener: (taskId: string) => void): () => void;
  /** メニューバーのアイコン（トレイ）のメニューで、承認待ちのエージェントを選んだら呼ぶ（そのタスクとタブ）。戻り値で購読をやめる */
  onFocusRequest(listener: (r: { task: string; panel?: string }) => void): () => void;
}
