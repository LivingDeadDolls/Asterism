import type { ConfigContext } from './config/snapshot';

export interface RepoRef {
  name: string;
  /** 設定のリポジトリ階層（`<root>/.asterism.toml`）を読むためのパス */
  root?: string;
}

export type TaskStatus = 'idle' | 'running' | 'waiting' | 'done' | 'error';

export interface Task {
  id: string;
  repo: RepoRef;
  slug: string;
  title: string;
  agent: string;
}

export function configContextOf(task: Task | undefined): ConfigContext {
  if (!task) return {};
  return { repoRoot: task.repo.root, repoName: task.repo.name, task: task.slug };
}
