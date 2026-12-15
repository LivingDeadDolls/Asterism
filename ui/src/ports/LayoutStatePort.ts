/** タスクごとのレイアウトの保存先（アプリの状態。設定ではない）。 */
export interface LayoutStatePort {
  load(taskId: string): unknown | null;
  save(taskId: string, layout: unknown): void;
  forget(taskId: string): void;
}
