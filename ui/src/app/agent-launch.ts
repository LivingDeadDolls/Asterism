import { mcpServersFor } from '../domain/agent-launch.ts';
import { agentCommandLine, canStartReadOnly, forkCommand, terminalCommandOf } from '../domain/agent-command-line.ts';
import { configContextOf, type Task, type TaskLaunch } from '../domain/task.ts';
import type { LaunchRequest } from '../domain/terminal-saved';
import type { AppContext } from './context';

/**
 * CLI の agent.launch の頼み（エージェントがほかのエージェントに仕事を割り振る）を受けて、そのタスクのターミナルで起動する。
 * コマンド行はタスク作成と同じ（フック・そのタスクの承認モード・最初の指示）。タブは無くても動く（core がターミナルを持つ）。
 * そのタスクを開いていればタブを足し、開いていなければ、次に開いたときに足す（Workspace）。
 */
export async function launchAgent(app: Pick<AppContext, 'ports' | 'tasks' | 'ui'>, r: LaunchRequest, known?: Task): Promise<void> {
  // 作ったばかりのタスクは、一覧の取り直しが追い越されてまだ載っていないことがあるので、呼ぶ側が持っていればそれを使う
  const task = known ?? app.tasks.byId(r.task);
  if (!task) throw new Error(`タスク ${r.task} が見つからないため、エージェントを起動できません`);
  // 起動するエージェント（タスクのエージェントと違うことがある）の上書き（agents.profiles.<名前>.overrides）で読む
  const cfg = (await app.ports.config.snapshot({ ...configContextOf(task), agent: r.agent })).config;
  const profile = launchableProfile(cfg.agents.profiles, r.agent);
  const launch: TaskLaunch = { branch: '', worktreeName: '', location: '', model: r.model ?? null, effort: r.effort ?? null, permission: 'normal', prompt: r.prompt, issue: null, mode: 'terminal', deferred: !!task.launch?.deferred };
  const command = terminalCommandOf(profile, r.agent);
  // コマンドが空だと、最初の指示そのものをシェルが実行してしまう
  if (!command.trim()) throw new Error('起動するエージェントのコマンドが空です。agents.profiles か定期実行の agent を確認してください');
  // 調査中（リポジトリ本体）は、読み取りだけで起動できるエージェント（Claude Code・Codex）に限る
  if (task.launch?.deferred && !canStartReadOnly(command)) {
    throw new Error(`調査中のタスクでは、ファイルの書き換えを禁止できないため ${r.agent} をターミナルで起動できません`);
  }
  const line = agentCommandLine((r.forkFrom && forkCommand(command, r.forkFrom)) || command, launch, cfg.approval.mode ?? 'supervised', mcpServersFor(cfg, r.agent));
  const shell = cfg.terminal.profiles[cfg.terminal.default_profile];
  const sink = { data: () => {}, status: () => {}, exit: () => {} };
  const s = await app.ports.terminal.open(
    task,
    { panel: r.panel, profile: cfg.terminal.default_profile, program: shell?.command ?? '/bin/zsh', args: shell?.args ?? ['-l'], run: line, agent: r.agent, cols: 120, rows: 36 },
    sink,
  );
  s.detach();
  app.ui.launchedPanels++;
}

/**
 * 起動してよいエージェントのプロファイル。無い名前・止めたもの（enabled = false）は断る
 * （名前をそのままコマンドにすると、打ち間違えた名前をシェルが実行するため。タスク作成も止めたものは出さない）
 */
export function launchableProfile<P extends { enabled?: boolean }>(profiles: Record<string, P>, agent: string): P {
  const profile = Object.hasOwn(profiles, agent) ? profiles[agent] : undefined;
  if (!profile?.enabled) throw new Error(`エージェント ${agent} は agents.profiles に無いか、無効になっています（enabled = false）`);
  return profile;
}
