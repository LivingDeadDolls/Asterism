import { commandName, terminalCommandOf } from '../domain/agent-command-line.ts';
import { chatTranscript, handoffPrompt, isReadOnlyRule, READ_ONLY_RULES, withResearchRules } from '../domain/research.ts';
import { configContextOf, type Task, type TaskLaunch } from '../domain/task.ts';
import { LAUNCHED_PANEL_PREFIX } from '../domain/terminal-saved.ts';
import { baseOf } from '../domain/worktree-status.ts';
import { worktreeNameError, worktreePath } from '../domain/worktree-target.ts';
import { launchAgent } from './agent-launch.ts';
import type { AppContext } from './context';

type App = Pick<AppContext, 'ports' | 'tasks' | 'ui' | 'sessions'>;

/**
 * 調査から始めたタスク（launch.deferred）に、ブランチとワークツリーを作る。
 * 作ったら、タスクをそのワークツリーに結び付け、調査のためのファイル編集の禁止を外し、
 * ワークツリーでエージェントをターミナルで新しく起動して、調査の会話を引き継ぐ:
 * Claude Code はそのセッションを分岐して続きから（--resume --fork-session。同じリポジトリのワークツリーからなら続きにできる）、
 * ほか（Codex・チャット）は会話の文字を最初の指示として渡す。
 * 調査のチャットは止める（リポジトリ本体で動いたまま調査のルールが外れないように。次に送るとワークツリーで動き直す）。
 * ターミナルの調査のエージェントは止めない（plan・read-only で起動しているので、ルールが外れても書き換えない。利用者が閉じる）。
 */
export async function createWorktreeLater(app: App, task: Task, where: Pick<TaskLaunch, 'branch' | 'worktreeName' | 'location'>): Promise<void> {
  const { ports, tasks } = app;
  const before = task.launch;
  if (!before?.deferred) throw new Error(`タスク ${task.title} は、ブランチとワークツリーを後から作成するタスクではありません`);
  const badName = worktreeNameError(where.worktreeName);
  if (badName) throw new Error(badName);
  // 会話は先に取る（ワークツリーに移すと、タスクの作業フォルダが変わるため）
  const research = await researchOf(app, task);
  const launch: TaskLaunch = { ...before, ...where, deferred: false };
  // ワークツリーを持つ形のタスク
  const moved: Task = { ...task, launch };
  const cfg = (await ports.config.snapshot({ repoRoot: task.repo.root, repoName: task.repo.name })).config.worktree;
  // やり直しのとき: このタスクに結び付けたワークツリーが前の試みで残っていれば、それを使う
  // （その場所にあるだけのワークツリーは使わない。別のタスクのものかもしれないので、作ろうとして断られる）
  const record = (await ports.core.run('worktree.get', { task: task.id })) as { path: string; branch: string } | null;
  let path = record?.path ?? worktreePath(launch.location, launch.worktreeName);
  // 前の試みと違う名前・場所を選んだら、使い回さずに止める（覚える場所と実際の場所が食い違わないように）
  // 記録の場所は解いた絶対パスなので、入力（`~/…` のこともある）も同じく解いてから比べる
  if (record && (record.path !== (await ports.worktrees.pathOf(task.repo, launch)) || record.branch !== launch.branch)) {
    throw new Error(`前回の試行で ${record.path}（ブランチ ${record.branch}）にワークツリーを作成済みです。同じブランチ名と場所でやり直してください`);
  }
  // 記録があってもフォルダが消えていれば（手で消した）、作り直す。ブランチが残っていると作れないので、片付け方を伝えて止める
  const status = record ? await ports.worktrees.status(moved) : null;
  if (record && !status?.worktreeExists && status?.branchExists) {
    throw new Error(`前回の試行で作成したワークツリー ${record.path} がありません。ブランチ ${record.branch} が残っているため、git worktree prune で消えたワークツリーの登録を削除してから、git worktree add ${record.path} ${record.branch} で戻すか、git branch -D ${record.branch} で削除してやり直してください`);
  }
  if (!record || !status?.worktreeExists) {
    const made = await ports.worktrees.create(task.repo, launch, { base: cfg.base_ref, setup: cfg.setup });
    if (made.setup.error) console.error(`ワークツリーの準備が失敗しました（${made.path}）: ${made.setup.error}`, made.setup.ran);
    path = made.path;
    try {
      await ports.worktrees.attach(moved, baseOf(made.base));
    } catch (e) {
      // 結び付けを覚えられないと、やり直しで使い回せない（作り直そうとして名前がぶつかる）。手で片付けられるよう、作ったものを伝える
      throw new Error(`ワークツリー ${made.path}（ブランチ ${launch.branch}）は作成しましたが、タスクに関連付けられませんでした。git worktree remove と git branch -D で削除してからやり直してください: ${e instanceof Error ? e.message : String(e)}`);
    }
  }
  // 調査のチャットはリポジトリ本体で動いていて、書き込みを止めているのは調査のルールだけ。ルールを外す前に止める
  // （止めずに外すと、同じチャットから送った指示がリポジトリ本体を書き換えられる）。次に送ると、ワークツリーで動き直す
  // 止めたチャットを次に起こすときは、ワークツリーで起こす。止める前に向け直す（送信の途中の起動が、止めた後にリポジトリ本体で起きないように）
  app.sessions.retarget(moved);
  try {
    await ports.conversations?.stop(task.id);
    // 調査中の印を外してから、調査のために足したルールを外す（逆だと、外す途中で失敗したときに、調査中なのに編集を止めるルールだけが無くなる）
    await tasks.setLaunch(task.id, launch);
  } catch (e) {
    app.sessions.retarget(task);
    throw e;
  }
  const ctx = configContextOf(moved);
  // 調査のために足したルールだけを外す（調査中に利用者が足したルールは残す）。
  // 外せなければ調査中に戻す（調査中の印が無いと、やり直しの口が閉じ、編集を止めるルールだけが残るため）
  try {
    // 1 つずつ番号で消す（配列ごと書き戻すと、読めずに無視されている利用者のルールの原文まで消えるため）。
    // 後ろから消し、毎回読み直した版を添える（その間にほかの窓・CLI がルールを書いていたら、断られる）
    // 回数に上限を付ける（消したはずのルールが残り続けるときに回り続けないように）
    for (let i = 0; i <= READ_ONLY_RULES.length * 2; i++) {
      const snap = await ports.config.snapshot(ctx);
      const last = snap.rules.filter((r) => r.layer === 'task' && isReadOnlyRule(r.rule)).at(-1);
      if (!last) break;
      await ports.config.set('task', ctx, ['approval', 'rules', String(last.index)], null, snap.versions?.task);
    }
  } catch (e) {
    const why = e instanceof Error ? e.message : String(e);
    try {
      const snap = await ports.config.snapshot(ctx);
      const own = snap.rules.filter((r) => r.layer === 'task').map((r) => r.rule);
      await ports.config.set('task', ctx, ['approval', 'rules'], withResearchRules(own), snap.versions?.task);
    } catch {
      throw new Error(`調査用のルールの解除が途中で止まりました。ワークツリーには移動済みです。タスクの設定に残った調査用のルール agent = "**" を削除してください: ${why}`);
    }
    await tasks.setLaunch(task.id, before).catch(() => {});
    app.sessions.retarget({ ...task, launch: before });
    throw new Error(`調査用のルールを解除できなかったため、調査中に戻しました。もう一度作成してください: ${why}`);
  }
  const forkFrom = research.claudeSession;
  const prompt = handoffPrompt({ transcript: forkFrom ? null : research.transcript, resumed: !!forkFrom, branch: launch.branch, path });
  // 調査と同じモデル・エフォートで起動する。起動に失敗しても、ワークツリーへの移行は済んでいる（タブの ⌄ から起動できる）
  try {
    await launchAgent(app, { task: task.id, panel: `${LAUNCHED_PANEL_PREFIX}${Date.now()}-w`, agent: task.agent, prompt, model: launch.model, effort: launch.effort, forkFrom }, moved);
  } catch (e) {
    throw new Error(`ワークツリーは作成しましたが、エージェントを起動できませんでした。タブの ⌄ から起動してください: ${e instanceof Error ? e.message : String(e)}`);
  }
}

/**
 * 調査の会話。ターミナルの Claude Code ならそのセッション ID（分岐して続きから始める）、
 * チャットならその会話の文字、ほかのターミナルのエージェント（Codex）はセッションの記録の文字
 * （Codex は別のフォルダへの fork を断る: Cannot verify saved permissions when forking into another directory。codex-cli 0.178.0）
 */
export async function researchOf(app: App, task: Task): Promise<{ claudeSession?: string; transcript: string | null }> {
  if (task.launch?.mode === 'chat') {
    const events = app.sessions.get(task.id)?.events ?? [];
    return { transcript: events.length ? chatTranscript(events) : null };
  }
  const terminals = (await app.ports.core.run('terminal.list', {})) as { task: string; agentSession?: { agent?: string; id?: string } }[];
  const profile = (await app.ports.config.snapshot(configContextOf(task))).config.agents.profiles[task.agent];
  const agent = commandName(terminalCommandOf(profile, task.agent));
  // shortcut: 調査のエージェントを閉じていたら会話は取れない。タスクの付帯情報にセッションを残すようにすれば閉じた後でも取れる
  const s = terminals.filter((t) => t.task === task.id && t.agentSession?.agent === agent && t.agentSession.id).at(-1)?.agentSession;
  const cwd = task.repo.root;
  if (!cwd) return { transcript: null };
  if (s?.id && s.agent === 'claude') return { claudeSession: s.id, transcript: null };
  // Codex のセッション ID は、起動の引数で渡したフック（SessionStart）がターミナルに記録する。
  // 記録が無いとき（Codex が古い・フックを切っている・信頼の印の数え方が変わった・再開した後にまだ送っていない）だけ、
  // リポジトリのフォルダの履歴から、調査の最初の指示で始めたものが 1 つだけなら引く
  // shortcut: 予備は、指示なしで起動した・同じ指示の調査が複数あると引けず、同じ指示の古いセッションだけが残っていればそれを引く
  const id = s?.id ?? (agent === 'codex' ? codexSessionOf((await app.ports.core.run('agentHistory.list', { cwd })) as HistorySession[], task.launch?.prompt ?? '') : undefined);
  if (!id) return { transcript: null };
  return { transcript: (await app.ports.core.run('agentHistory.transcript', { cwd, agent: s?.agent ?? agent, id })) as string | null };
}

type HistorySession = { agent: string; id: string; title: string };

/** 一覧の名前の上限（文字。asterism-adapter-agent-history の TITLE_MAX） */
const TITLE_MAX = 120;

/**
 * 最初の指示が `prompt` の Codex のセッション（一覧の名前は最初の発言の空白を詰めて 120 文字で切ったもの）。
 * 1 つに決まらなければ undefined（別の調査の会話を引き継がないように）
 */
export function codexSessionOf(sessions: HistorySession[], prompt: string): string | undefined {
  const title = Array.from(prompt.split(/\s+/).filter(Boolean).join(' ')).slice(0, TITLE_MAX).join('');
  const hits = title ? sessions.filter((x) => x.agent === 'codex' && x.title === title) : [];
  return hits.length === 1 ? hits[0].id : undefined;
}
