import type { FileNode } from '../../domain/files';
import { toFileTree } from '../../domain/file-tree.ts';
import type { Task } from '../../domain/task';
import type { CorePort } from '../../ports/CorePort';
import type { FileTreePort } from '../../ports/FileTreePort';

/** 本物のファイル一覧（core の scm.files → git ls-files）。タスクが動くフォルダ（ワークツリーかリポジトリ本体）を読む */
export class CoreFileTreeAdapter implements FileTreePort {
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;
  private readonly cwd: (task: Task) => Promise<string>;

  constructor(core: CorePort, cwd: (task: Task) => Promise<string>) {
    this.core = core;
    this.cwd = cwd;
  }

  async tree(task: Task): Promise<FileNode[]> {
    return toFileTree((await this.core.run('scm.files', { path: await this.cwd(task) })) as string[]);
  }
}
