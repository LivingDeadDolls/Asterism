import type { ConfigContext } from './config/snapshot';

export interface RepoRef {
  name: string;
  /** 設定のリポジトリ階層（`<root>/.asterism.toml`）を読むためのパス */
  root?: string;
  /** git で管理されているか。調べていない・調べられないときは undefined */
  git?: boolean;
}

export type TaskStatus = 'idle' | 'running' | 'waiting' | 'done' | 'error';

export const EFFORTS = ['low', 'medium', 'high', 'xhigh', 'max'] as const;
export type Effort = (typeof EFFORTS)[number];

/** タスク作成で決めた起動の条件。null は「既定」（エージェント側に任せる） */
export interface TaskLaunch {
  branch: string;
  worktreeName: string;
  /** ワークツリーを置くディレクトリ */
  location: string;
  model: string | null;
  effort: Effort | null;
  /** normal は確認あり（承認モードは設定に従う）、full は全許可 */
  permission: 'normal' | 'full';
  prompt: string;
  issue: number | null;
  /** chat はチャットで、terminal はエージェントの CLI をターミナルで動かす */
  mode: 'chat' | 'terminal';
}

export interface Task {
  id: string;
  repo: RepoRef;
  slug: string;
  title: string;
  agent: string;
  /** タスク作成のポップアップで作ったときだけある */
  launch?: TaskLaunch;
}

export function configContextOf(task: Task | undefined): ConfigContext {
  if (!task) return {};
  return { repoRoot: task.repo.root, repoName: task.repo.name, task: task.slug };
}

/** ターミナルで起動するときのコマンド行（例: `claude --model x`）。 */
export function terminalCommandLine(command: string, launch: TaskLaunch): string {
  const parts = [command];
  if (launch.model) parts.push('--model', launch.model);
  if (launch.effort) parts.push('--effort', launch.effort);
  if (launch.permission === 'full') parts.push('--dangerously-skip-permissions');
  if (launch.prompt.trim()) parts.push(JSON.stringify(launch.prompt.trim()));
  return parts.join(' ');
}
