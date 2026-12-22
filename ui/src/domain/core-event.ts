/** core のタスクの最小限の情報（Rust の `TaskSummary`）。 */
export interface TaskSummary {
  id: string;
  project: string;
  title: string;
}

/** `task.list` の 1 件。`meta` は画面の付帯情報（core は中身を見ずに保存して返す）。 */
export interface TaskView extends TaskSummary {
  done: boolean;
  meta?: Record<string, unknown>;
}

export type Cleanup = 'none' | 'worktree' | 'worktreeAndBranch';

/** core が配るイベント（Rust の asterism-kernel `Event`）。 */
export type CoreEvent =
  | { type: 'taskAdded'; task: TaskSummary }
  | { type: 'taskMarkedDone'; task: string; cleanup: Cleanup }
  | { type: 'taskReopened'; task: string }
  | { type: 'taskRemoved'; task: string }
  | { type: 'taskOrderChanged'; order: string[] }
  | { type: 'taskMetaChanged'; task: string }
  | { type: 'projectsChanged' }
  | { type: 'worktreeChanged'; task: string };
