import type { TaskInfo } from '../../domain/task-info';
import type { WorktreeStatus } from '../../domain/worktree-status';

/**
 * コマンドが開くダイアログの頼み。画面に 1 か所だけある DialogHost（features/shell）が、kind に応じて出す。
 * ダイアログを部品の中に持つと、その部品がない（サイドバーを閉じている・別ウィンドウ）ときにコマンドから開けないため。
 */
export type DialogRequest =
  | { kind: 'newTask'; project: string }
  | { kind: 'removeProject'; project: string }
  | { kind: 'notGit'; root: string }
  | { kind: 'markDone'; task: string; status: WorktreeStatus; preselect: boolean }
  | { kind: 'cleanup'; task: string; target: 'worktree' | 'branch'; info: TaskInfo; status: WorktreeStatus }
  | { kind: 'closeTab'; title: string; reason: string; confirm: () => void }
  | { kind: 'launchers' }
  | { kind: 'createWorktree'; task: string };
