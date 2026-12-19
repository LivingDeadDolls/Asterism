import { chatTranscript, handoffPrompt } from '../domain/research';
import { configContextOf, type Task, type TaskLaunch } from '../domain/task';
import { LAUNCHED_PANEL_PREFIX } from '../domain/terminal-saved';
import { baseOf } from '../domain/worktree-status';
import { launchAgent } from './agent-launch';
import type { AppContext } from './context';

type App = Pick<AppContext, 'ports' | 'tasks' | 'ui' | 'sessions'>;

/**
 * 調査から始めたタスク（launch.deferred）に、ブランチとワークツリーを作る。
 * 作ったら、タスクをそのワークツリーに結び付け、調査のためのファイル編集の禁止を外し、
 * ワークツリーでエージェントをターミナルで新しく起動して、調査の会話を引き継ぐ:
 * Claude Code はそのセッションを分岐して続きから（--resume --fork-session。同じリポジトリのワークツリーからなら続きにできる）、
 * ほか（Codex・チャット）は会話の文字を最初の指示として渡す。
 * 調査で動いていたエージェント（リポジトリ本体）は止めない（利用者が閉じる）。
 */
export async function createWorktreeLater(app: App, task: Task, where: Pick<TaskLaunch, 'branch' | 'worktreeName' | 'location'>): Promise<void> {
  const { ports, tasks } = app;
  const before = task.launch;
  if (!before?.deferred) throw new Error(`タスク ${task.title} は、ブランチとワークツリーをあとで作るタスクではありません`);
  // 会話は先に取る（ワークツリーに移すと、タスクの作業フォルダが変わるため）
  const research = await researchOf(app, task);
  const launch: TaskLaunch = { ...before, ...where, deferred: false };
  const target = (await ports.config.snapshot({ repoRoot: task.repo.root, repoName: task.repo.name })).config.worktree;
  const made = await ports.worktrees.create(task.repo, launch, { base: target.base_ref, setup: target.setup });
  if (made.setup.error) console.error(`ワークツリーの準備が失敗しました（${made.path}）: ${made.setup.error}`, made.setup.ran);
  await tasks.setLaunch(task.id, launch);
  const moved = tasks.byId(task.id) ?? { ...task, launch };
  await ports.worktrees.attach(moved, baseOf(made.base));
  await ports.config.set('task', configContextOf(moved), ['approval', 'rules'], null);
  const forkFrom = research.claudeSession;
  const prompt = handoffPrompt({ transcript: forkFrom ? null : research.transcript, resumed: !!forkFrom, branch: launch.branch, path: made.path });
  // 調査と同じモデル・エフォートで起動する
  await launchAgent(app, { task: task.id, panel: `${LAUNCHED_PANEL_PREFIX}${Date.now()}-w`, agent: task.agent, prompt, model: launch.model, effort: launch.effort, forkFrom });
}

/**
 * 調査の会話。ターミナルの Claude Code ならそのセッション ID（分岐して続きから始める）、
 * チャットならその会話の文字、ほかのターミナルのエージェント（Codex）はセッションの記録の文字
 */
async function researchOf(app: App, task: Task): Promise<{ claudeSession?: string; transcript: string | null }> {
  if (task.launch?.mode === 'chat') {
    const events = app.sessions.get(task.id)?.events ?? [];
    return { transcript: events.length ? chatTranscript(events) : null };
  }
  const terminals = (await app.ports.core.run('terminal.list', {})) as { task: string; agentSession?: { agent?: string; id?: string } }[];
  // shortcut: 調査のエージェントを閉じていたら会話は取れない。タスクの付帯情報にセッションを残すようにすれば閉じた後でも取れる
  const s = terminals.filter((t) => t.task === task.id && t.agentSession?.agent && t.agentSession.id).at(-1)?.agentSession;
  if (!s?.id || !task.repo.root) return { transcript: null };
  if (s.agent === 'claude') return { claudeSession: s.id, transcript: null };
  return { transcript: (await app.ports.core.run('agentHistory.transcript', { cwd: task.repo.root, agent: s.agent, id: s.id })) as string | null };
}
