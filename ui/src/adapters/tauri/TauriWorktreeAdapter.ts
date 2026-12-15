import { invoke } from '@tauri-apps/api/core';
import type { Setup } from '../../domain/config/types.gen';
import type { RepoRef, Task, TaskLaunch } from '../../domain/task';
import type { WorktreeCreated, WorktreeStatus } from '../../domain/worktree-status';
import { worktreeLaunch, worktreePath } from '../../domain/worktree-target';
import type { WorktreePort } from '../../ports/WorktreePort';

const NONE: WorktreeStatus = { uncommitted: 0, unpushed: 0, worktreeExists: false, branchExists: false };

/**
 * 本物のワークツリー（core の worktree.* → asterism-adapter-git）。場所は `~/.asterism/...` などのまま設定に書くので、
 * 呼ぶ前に絶対パスにする（`path_resolve`。`~/.asterism` は ASTERISM_HOME）。
 */
export class TauriWorktreeAdapter implements WorktreePort {
  private run<T>(id: string, args: Record<string, unknown>): Promise<T> {
    // core のエラー（{ code, message }）は、画面にそのまま出せる文にする
    return invoke<T>('core_run', { id, args }).catch((e: { message?: string }) => Promise.reject(new Error(e?.message ?? String(e))));
  }

  private async where(repo: RepoRef, launch: TaskLaunch): Promise<{ repoRoot: string; path: string; branch: string }> {
    if (!repo.root) throw new Error(`プロジェクト ${repo.name} のフォルダが分かりません`);
    const location = await invoke<string>('path_resolve', { path: launch.location });
    return { repoRoot: repo.root, path: worktreePath(location, launch.worktreeName), branch: launch.branch };
  }

  async create(repo: RepoRef, launch: TaskLaunch, opts: { base: string; setup: Setup }): Promise<WorktreeCreated> {
    const where = await this.where(repo, launch);
    const out = await this.run<Omit<WorktreeCreated, 'path'>>('worktree.create', { ...where, base: opts.base, setup: opts.setup });
    return { ...out, path: where.path };
  }

  async attach(task: Task): Promise<void> {
    const l = worktreeLaunch(task);
    if (l) await this.run('worktree.attach', { task: task.id, ...(await this.where(task.repo, l)) });
  }

  async status(task: Task): Promise<WorktreeStatus> {
    const l = worktreeLaunch(task);
    return l ? this.run('worktree.status', await this.where(task.repo, l)) : NONE;
  }

  async removeWorktree(task: Task, force: boolean): Promise<void> {
    const l = worktreeLaunch(task);
    if (!l) return;
    const { repoRoot, path } = await this.where(task.repo, l);
    await this.run('worktree.remove', { repoRoot, path, force });
  }

  async deleteBranch(task: Task, force: boolean, blockIfUnpushed: boolean): Promise<void> {
    const l = worktreeLaunch(task);
    if (!l) return;
    const { repoRoot, branch } = await this.where(task.repo, l);
    await this.run('worktree.deleteBranch', { repoRoot, branch, force, blockIfUnpushed });
  }
}
