import type { FileDiff } from '../domain/diff';
import type { Task } from '../domain/task';

/** worktree のベースに対する差分。 */
export interface DiffPort {
  diff(task: Task): Promise<FileDiff[]>;
}
