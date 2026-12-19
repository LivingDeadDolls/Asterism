import type { FileNode } from '../../domain/files';
import { toFileTree } from '../../domain/file-tree.ts';
import type { Task } from '../../domain/task';
import type { CorePort } from '../../ports/CorePort';
import type { FileTreePort } from '../../ports/FileTreePort';
import type { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';

/**
 * 本物のファイル一覧（core の scm.files → git ls-files）と、作成・名前の変更（scm.create・scm.rename）。
 * ワークツリーを持つタスクと、プロジェクトそのもの（リポジトリ本体）。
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

  async root(task: Task): Promise<string | null> {
    return (await this.worktrees.tree(task))?.path ?? null;
  }

  async create(task: Task, path: string, folder: boolean): Promise<void> {
    await this.core.run('scm.create', { path: await this.need(task), file: path, folder });
  }

  async rename(task: Task, from: string, to: string): Promise<void> {
    await this.core.run('scm.rename', { path: await this.need(task), from, to });
  }

  private async need(task: Task): Promise<string> {
    const root = await this.root(task);
    if (!root) throw new Error('サンプルのタスクのファイルは変更できません');
    return root;
  }
}
