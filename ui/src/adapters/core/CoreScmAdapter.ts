import type { NewPullRequest, PullRequest } from '../../domain/pr';
import type { CiCheck, ConflictTake, ScmStatus } from '../../domain/scm';
import type { Task } from '../../domain/task';
import type { CorePort } from '../../ports/CorePort';
import type { ScmPort } from '../../ports/ScmPort';
import type { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';

/**
 * 本物のソース管理（core の scm.* → git）。ワークツリーを持つタスクはそのワークツリー、それ以外はリポジトリ本体（CoreWorktreeAdapter.tree）。
 */
export class CoreScmAdapter implements ScmPort {
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;
  private readonly worktrees: CoreWorktreeAdapter;
  /** タスクごとに、最後に状態を読んだ場所（変える操作の前に、今の場所と比べる） */
  private readonly seen = new Map<string, string>();

  constructor(core: CorePort, worktrees: CoreWorktreeAdapter) {
    this.core = core;
    this.worktrees = worktrees;
  }

  /**
   * 変える操作（コミット・ステージ・競合の解決・途中の操作・push・PR の作成）の場所。状態を読んだあとに CLI の worktree.attach などで
   * タスクの場所が替わっていたら断る（古い表示のまま、別のワークツリー・ブランチをコミット・push しない）。読み直せば通る
   */
  private async changing(task: Task): Promise<{ path: string }> {
    const tree = await this.worktrees.tree(task);
    const was = this.seen.get(task.id);
    if (was !== undefined && was !== tree.path) {
      throw new Error('タスクの作業場所が表示と異なります。最新の状態を確認してから、もう一度操作してください');
    }
    return tree;
  }

  async status(task: Task): Promise<ScmStatus> {
    const tree = await this.worktrees.tree(task);
    const s = (await this.core.run('scm.status', { path: tree.path, ...(tree.base ? { base: tree.base } : {}) })) as Omit<ScmStatus, 'branch'> & {
      branch: string | null;
    };
    // 読めたときだけ覚える（読めなかったら画面は前の場所の表示のままなので、新しい場所への操作は断る）
    this.seen.set(task.id, tree.path);
    return { ...s, branch: s.branch ?? '（ブランチなし）' };
  }

  async commit(task: Task, message: string, opts: { all?: boolean; amend?: boolean; stagedId?: string } = {}): Promise<string> {
    const tree = await this.changing(task);
    const args = { path: tree.path, message, all: opts.all ?? true, amend: opts.amend ?? false, ...(opts.stagedId ? { stagedId: opts.stagedId } : {}) };
    return ((await this.core.run('scm.commit', args)) as { hash: string }).hash;
  }

  async stage(task: Task, files: string[], stage: boolean): Promise<void> {
    const tree = await this.changing(task);
    await this.core.run(stage ? 'scm.stage' : 'scm.unstage', { path: tree.path, files });
  }

  async commitMessage(task: Task, opts: { command: string; exclude: string[] }): Promise<string> {
    // 変える操作ではないが、表示していない場所の差分を外部のコマンドに渡さない
    const tree = await this.changing(task);
    return ((await this.core.run('scm.commitMessage', { path: tree.path, ...opts })) as { message: string }).message;
  }

  /** operationId（scm.status の印）を渡すと、読んだあとに別の操作に替わっていれば core が断る（finishOperation も同じ） */
  async resolve(task: Task, file: string, take: ConflictTake, operationId?: string): Promise<void> {
    const tree = await this.changing(task);
    await this.core.run('scm.resolve', { path: tree.path, file, take, ...(operationId ? { operationId } : {}) });
  }

  async finishOperation(task: Task, abort: boolean, operationId?: string): Promise<void> {
    const tree = await this.changing(task);
    await this.core.run(abort ? 'scm.abort' : 'scm.continue', { path: tree.path, ...(operationId ? { operationId } : {}) });
  }

  async checks(task: Task): Promise<CiCheck[]> {
    const tree = await this.worktrees.tree(task);
    return (await this.core.run('forge.checks', { path: tree.path })) as CiCheck[];
  }

  async push(task: Task, branch?: string): Promise<void> {
    const tree = await this.changing(task);
    await this.core.run('scm.push', { path: tree.path, ...(branch ? { branch } : {}) });
  }

  async pr(task: Task): Promise<PullRequest | null> {
    const tree = await this.worktrees.tree(task);
    return (await this.core.run('forge.prStatus', { path: tree.path })) as PullRequest | null;
  }

  async createPr(task: Task, pr: NewPullRequest, branch?: string): Promise<PullRequest> {
    const tree = await this.changing(task);
    return (await this.core.run('forge.prCreate', { path: tree.path, ...pr, ...(branch ? { branch } : {}) })) as PullRequest;
  }
}
