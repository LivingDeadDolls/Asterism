import type { ChangedFile, DiffOptions, FileDiff } from '../../domain/diff';
import type { Task } from '../../domain/task';
import type { CorePort } from '../../ports/CorePort';
import type { DiffPort } from '../../ports/DiffPort';
import type { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';

/**
 * 本物の差分（core の scm.changes・scm.diff → git）。ワークツリーを持つタスクはそのワークツリー、それ以外はリポジトリ本体（CoreWorktreeAdapter.tree）。
 */
export class CoreDiffAdapter implements DiffPort {
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;
  private readonly worktrees: CoreWorktreeAdapter;

  constructor(core: CorePort, worktrees: CoreWorktreeAdapter) {
    this.core = core;
    this.worktrees = worktrees;
  }

  async files(task: Task): Promise<ChangedFile[]> {
    const tree = await this.worktrees.tree(task);
    return (await this.core.run('scm.changes', { path: tree.path, ...(tree.base ? { base: tree.base } : {}) })) as ChangedFile[];
  }

  async file(task: Task, file: ChangedFile, opts: DiffOptions): Promise<FileDiff> {
    const tree = await this.worktrees.tree(task);
    const args = {
      path: tree.path,
      file: file.path,
      untracked: file.kind === '?',
      context: opts.context,
      ignoreWhitespace: opts.ignoreWhitespace,
      // 名前を変えたものは前の名前も渡す（新しい名前だけだと全行が足したことになる）
      ...(file.oldPath ? { oldFile: file.oldPath } : {}),
      ...(tree.base ? { base: tree.base } : {}),
    };
    return (await this.core.run('scm.diff', args)) as FileDiff;
  }
}
