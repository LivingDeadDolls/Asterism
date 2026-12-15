/** タスクがどこで動いているか。 */
export interface TaskInfo {
  branch: string;
  /** worktree のパス */
  worktree: string;
  machine: { name: string; kind: 'local' | 'remote' };
}
