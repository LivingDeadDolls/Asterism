import type { FileNode } from '../../domain/files';
import type { Task } from '../../domain/task';
import type { FileTreePort } from '../../ports/FileTreePort';

const dir = (path: string, children: FileNode[]): FileNode => ({ name: path.split('/').pop()!, path, children });
const file = (path: string): FileNode => ({ name: path.split('/').pop()!, path });

const WEB: FileNode[] = [
  dir('public', [file('public/favicon.svg'), file('public/hero.png')]),
  dir('src', [
    dir('src/api', [file('src/api/client.ts')]),
    dir('src/auth', [file('src/auth/callback.ts'), file('src/auth/session.ts')]),
    dir('src/export', [file('src/export/csv.ts')]),
    dir('src/pages', [file('src/pages/list.tsx'), file('src/pages/login.tsx')]),
    file('src/index.ts'),
  ]),
  file('.asterism.toml'),
  file('.gitignore'),
  file('LICENSE'),
  file('pnpm-lock.yaml'),
  file('package.json'),
  file('README.md'),
];

const CLI: FileNode[] = [
  dir('src', [file('src/main.rs'), file('src/args.rs')]),
  file('Cargo.toml'),
  file('README.md'),
];

/** 見本のファイル一覧。本物のフォルダが無いので、作成・名前の変更はできない（メニューでは押せなくする） */
export class FakeFileTreeAdapter implements FileTreePort {
  async tree(task: Task): Promise<FileNode[]> {
    return task.repo.name === 'web-app' ? WEB : CLI;
  }

  async root(): Promise<string | null> {
    return null;
  }

  async create(): Promise<void> {
    throw new Error('サンプルのタスクのファイルは変更できません');
  }

  async rename(): Promise<void> {
    throw new Error('サンプルのタスクのファイルは変更できません');
  }
}
