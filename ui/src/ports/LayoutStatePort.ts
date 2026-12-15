/** タスクごとのレイアウトの保存先（アプリの状態。設定ではない）。読み書きは同期（タスクを切り替えた瞬間に配置を出すため）。 */
export interface LayoutStatePort {
  /** 起動時に 1 回、保存先から読み込む（終わるまで load は空を返す） */
  init(): Promise<void>;
  load(taskId: string): unknown | null;
  save(taskId: string, layout: unknown): void;
  forget(taskId: string): void;
}
