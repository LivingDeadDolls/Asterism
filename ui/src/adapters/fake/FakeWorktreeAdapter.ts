import type { RepoRef, Task, TaskLaunch } from '../../domain/task';
import type { WorktreeCreated, WorktreeStatus } from '../../domain/worktree-status';
import type { WorktreePort } from '../../ports/WorktreePort';
import { DIFFS_BY_SLUG } from './diffs';
import { removedBranches, removedWorktrees } from './fake-worktree-state';

/**
 * モックのタスクにはワークツリーの実物がないので、消したことを覚えるだけ。
 * 確認のポップアップを試せるよう、Diff の固定データがあるタスクは「コミットしていない変更」と「push していないコミット」を持つことにする。
 * shortcut: git worktree remove / git branch -d の adapter ができたら差し替える
 */
export class FakeWorktreeAdapter implements WorktreePort {
  /** 何も作らない（ブラウザ版）。作ったことにして場所を返す */
  async create(_repo: RepoRef, launch: TaskLaunch): Promise<WorktreeCreated> {
    return { path: `${launch.location}/${launch.worktreeName}`, base: { kind: 'head', commit: '0000000' }, setup: { copied: [], linked: [], ran: [], error: null } };
  }

  async pathOf(_repo: RepoRef, launch: TaskLaunch): Promise<string> {
    return `${launch.location}/${launch.worktreeName}`;
  }

  async attach(): Promise<void> {}

  async teardown(): Promise<void> {}

  async status(task: Task): Promise<WorktreeStatus> {
    const changed = (DIFFS_BY_SLUG[task.slug] ?? []).length;
    return {
      uncommitted: removedWorktrees.has(task.id) ? 0 : changed,
      unpushed: changed ? 1 : 0,
      submoduleUnpushed: 0,
      submoduleUnknown: 0,
      worktreeExists: !removedWorktrees.has(task.id),
      branchExists: !removedBranches.has(task.id),
    };
  }

  async removeWorktree(task: Task, force: boolean): Promise<void> {
    const s = await this.status(task);
    if (s.uncommitted && !force) throw new Error('コミットしていない変更があるため削除できません');
    removedWorktrees.add(task.id);
  }

  async deleteBranch(task: Task, force: boolean, blockIfUnpushed: boolean): Promise<void> {
    const s = await this.status(task);
    if (s.worktreeExists) throw new Error('ワークツリーで使用中のブランチは削除できません。先にワークツリーを削除してください');
    if (s.unpushed && (!force || blockIfUnpushed)) throw new Error('push していないコミットがあるため削除できません');
    removedBranches.add(task.id);
  }
}
