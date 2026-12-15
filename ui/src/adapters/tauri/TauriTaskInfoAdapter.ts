import { invoke } from '@tauri-apps/api/core';
import type { Task } from '../../domain/task';
import type { TaskInfo } from '../../domain/task-info';
import type { WorktreeStatus } from '../../domain/worktree-status';
import { worktreeLaunch, worktreePath } from '../../domain/worktree-target';
import type { TaskInfoPort } from '../../ports/TaskInfoPort';

const NO_GIT = 'なし（git なし）';
const machine = { name: 'この Mac', kind: 'local' } as const;

/**
 * タスクがどこで動いているか（アプリのとき）。ワークツリーを持つタスクは、場所を絶対パスにして、
 * 消えているワークツリー・ブランチには「（削除済み）」を付ける（状態は core の worktree.status = git から読む）。
 */
export class TauriTaskInfoAdapter implements TaskInfoPort {
  async info(task: Task): Promise<TaskInfo> {
    const repo = task.repo;
    if (task.kind === 'repo') {
      const git = repo.git !== false;
      return { branch: git ? (repo.branch ?? '（不明）') : NO_GIT, worktree: git ? 'main（リポジトリ本体）' : NO_GIT, location: repo.root ?? '（不明）', machine };
    }
    const l = worktreeLaunch(task);
    if (!l || !repo.root) {
      // ワークツリーを作らずに動くタスク（git なしのプロジェクト・デモの固定データ）は、リポジトリのフォルダで動く
      return { branch: repo.git === false ? NO_GIT : (task.launch?.branch || '（なし）'), worktree: NO_GIT, location: repo.root ?? '（不明）', machine };
    }
    const path = worktreePath(await invoke<string>('path_resolve', { path: l.location }), l.worktreeName);
    const status = await invoke<WorktreeStatus>('core_run', { id: 'worktree.status', args: { repoRoot: repo.root, path, branch: l.branch } }).catch(
      () => null,
    );
    const gone = (exists: boolean | undefined) => (status && !exists ? '（削除済み）' : '');
    return { branch: `${l.branch}${gone(status?.branchExists)}`, worktree: `${l.worktreeName}${gone(status?.worktreeExists)}`, location: path, machine };
  }
}
