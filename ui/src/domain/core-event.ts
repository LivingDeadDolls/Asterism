/** core のタスクの最小限の情報（Rust の `TaskSummary`）。 */
export interface TaskSummary {
  id: string;
  project: string;
  title: string;
}

/** `task.list` の 1 件。 */
export interface TaskView extends TaskSummary {
  done: boolean;
}

export type Cleanup = 'none' | 'worktree' | 'worktreeAndBranch';

/** core が配るイベント（Rust の asterism-kernel `Event`）。 */
export type CoreEvent =
  | { type: 'taskAdded'; task: TaskSummary }
  | { type: 'taskMarkedDone'; task: string; cleanup: Cleanup }
  | { type: 'taskReopened'; task: string }
  | { type: 'taskOrderChanged'; order: string[] };
