import type { NewPullRequest, PullRequest } from '../../domain/pr';
import type { CiCheck, ConflictTake, ScmStatus } from '../../domain/scm';
import type { Task } from '../../domain/task';
import type { CorePort } from '../../ports/CorePort';
import type { ScmPort } from '../../ports/ScmPort';
import type { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';

/**
 * 本物のソース管理（core の scm.* → git）。ワークツリーを持つタスクと、プロジェクトそのもの（リポジトリ本体）。
 * それ以外（見本のタスク）は `fallback`（偽の状態）に任せる。
 */
export class CoreScmAdapter implements ScmPort {
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;
  private readonly worktrees: CoreWorktreeAdapter;
  private readonly fallback: ScmPort;

  constructor(core: CorePort, worktrees: CoreWorktreeAdapter, fallback: ScmPort) {
    this.core = core;
    this.worktrees = worktrees;
    this.fallback = fallback;
  }

  async status(task: Task): Promise<ScmStatus> {
    const tree = await this.worktrees.tree(task);
    if (!tree) return this.fallback.status(task);
    const s = (await this.core.run('scm.status', { path: tree.path, ...(tree.base ? { base: tree.base } : {}) })) as Omit<ScmStatus, 'branch'> & {
      branch: string | null;
    };
    return { ...s, branch: s.branch ?? '（ブランチなし）' };
  }

  async commit(task: Task, message: string, opts: { all?: boolean; amend?: boolean } = {}): Promise<string> {
    const tree = await this.worktrees.tree(task);
    if (!tree) return this.fallback.commit(task, message, opts);
    const args = { path: tree.path, message, all: opts.all ?? true, amend: opts.amend ?? false };
    return ((await this.core.run('scm.commit', args)) as { hash: string }).hash;
  }

  async stage(task: Task, files: string[], stage: boolean): Promise<void> {
    const tree = await this.worktrees.tree(task);
    if (!tree) return this.fallback.stage(task, files, stage);
    await this.core.run(stage ? 'scm.stage' : 'scm.unstage', { path: tree.path, files });
  }

  async commitMessage(task: Task, opts: { command: string; exclude: string[] }): Promise<string> {
    const tree = await this.worktrees.tree(task);
    if (!tree) return this.fallback.commitMessage(task, opts);
    return ((await this.core.run('scm.commitMessage', { path: tree.path, ...opts })) as { message: string }).message;
  }

  async resolve(task: Task, file: string, take: ConflictTake): Promise<void> {
    const tree = await this.worktrees.tree(task);
    if (!tree) return this.fallback.resolve(task, file, take);
    await this.core.run('scm.resolve', { path: tree.path, file, take });
  }

  async finishOperation(task: Task, abort: boolean): Promise<void> {
    const tree = await this.worktrees.tree(task);
    if (!tree) return this.fallback.finishOperation(task, abort);
    await this.core.run(abort ? 'scm.abort' : 'scm.continue', { path: tree.path });
  }

  async checks(task: Task): Promise<CiCheck[]> {
    const tree = await this.worktrees.tree(task);
    if (!tree) return this.fallback.checks(task);
    return (await this.core.run('forge.checks', { path: tree.path })) as CiCheck[];
  }

  async push(task: Task): Promise<void> {
    const tree = await this.worktrees.tree(task);
    if (!tree) return this.fallback.push(task);
    await this.core.run('scm.push', { path: tree.path });
  }

  async pr(task: Task): Promise<PullRequest | null> {
    const tree = await this.worktrees.tree(task);
    if (!tree) return this.fallback.pr(task);
    return (await this.core.run('forge.prStatus', { path: tree.path })) as PullRequest | null;
  }

  async createPr(task: Task, pr: NewPullRequest): Promise<PullRequest> {
    const tree = await this.worktrees.tree(task);
    if (!tree) return this.fallback.createPr(task, pr);
    return (await this.core.run('forge.prCreate', { path: tree.path, ...pr })) as PullRequest;
  }
}
