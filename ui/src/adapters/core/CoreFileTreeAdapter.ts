import type { FileNode } from '../../domain/files';
import { toFileTree } from '../../domain/file-tree.ts';
import type { Task } from '../../domain/task';
import type { CorePort } from '../../ports/CorePort';
import type { FileTreePort } from '../../ports/FileTreePort';
import type { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';

/**
 * 本物のファイル一覧（core の scm.files → git ls-files）と、作成・名前の変更（scm.create・scm.rename）。
 * ワークツリーを持つタスクはそのワークツリー、それ以外はリポジトリ本体（CoreWorktreeAdapter.tree）。
 */
export class CoreFileTreeAdapter implements FileTreePort {
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;
  private readonly worktrees: CoreWorktreeAdapter;

  constructor(core: CorePort, worktrees: CoreWorktreeAdapter) {
    this.core = core;
    this.worktrees = worktrees;
  }

  async tree(task: Task): Promise<FileNode[]> {
    return toFileTree((await this.core.run('scm.files', { path: await this.root(task) })) as string[]);
  }

  async root(task: Task): Promise<string> {
    return (await this.worktrees.tree(task)).path;
  }

  async create(task: Task, path: string, folder: boolean): Promise<void> {
    await this.core.run('scm.create', { path: await this.root(task), file: path, folder });
  }

  async rename(task: Task, from: string, to: string): Promise<void> {
    await this.core.run('scm.rename', { path: await this.root(task), from, to });
  }
}
