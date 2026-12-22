import type { FileNode } from '../../domain/files';
import { toFileTree } from '../../domain/file-tree.ts';
import type { Task } from '../../domain/task';
import type { CorePort } from '../../ports/CorePort';
import type { FileTreePort } from '../../ports/FileTreePort';
import type { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';

/**
 * 本物のファイル一覧（core の scm.files → git ls-files）。ワークツリーを持つタスクと、プロジェクトそのもの（リポジトリ本体）。
 * それ以外（見本のタスク）は `fallback` に任せる（差分・ソース管理と同じ。見本の差分と食い違わないように）。
 */
export class CoreFileTreeAdapter implements FileTreePort {
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;
  private readonly worktrees: CoreWorktreeAdapter;
  private readonly fallback: FileTreePort;

  constructor(core: CorePort, worktrees: CoreWorktreeAdapter, fallback: FileTreePort) {
    this.core = core;
    this.worktrees = worktrees;
    this.fallback = fallback;
  }

  async tree(task: Task): Promise<FileNode[]> {
    const tree = await this.worktrees.tree(task);
    if (!tree) return this.fallback.tree(task);
    return toFileTree((await this.core.run('scm.files', { path: tree.path })) as string[]);
  }
}
