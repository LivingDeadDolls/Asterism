import type { ChangedFile, DiffOptions, FileDiff } from '../domain/diff';
import type { Task } from '../domain/task';

/** worktree のベースに対する差分。一覧は安く、中身は表示するファイルの分だけ読む（DESIGN §7）。 */
export interface DiffPort {
  /** ベースからの変更があるファイル（まだ git に追加していないものを含む） */
  files(task: Task): Promise<ChangedFile[]>;
  /** 1 ファイルの差分 */
  file(task: Task, file: ChangedFile, opts: DiffOptions): Promise<FileDiff>;
}
