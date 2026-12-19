import { configContextOf, type Task } from '../../domain/task.ts';
import type { LaunchRequest, Resumable, SavedTerminal } from '../../domain/terminal-saved';
import type { TerminalAgent, TerminalAgentState } from '../../domain/terminal-agent';
import type { AttachTerminal } from '../../domain/terminal';
import type { CorePort } from '../../ports/CorePort';
import type { TerminalOpen, TerminalPort, TerminalSession, TerminalSink } from '../../ports/TerminalPort';
import type { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';
import { worktreeLaunch } from '../../domain/worktree-target.ts';
import { commandName } from '../../domain/agent-command-line.ts';

/**
 * 本物のシェル（core の terminal.* → asterism-adapter-pty）。アプリ（Tauri）で使う。
 * 作業フォルダは、タスクのワークツリーがあればそこ、なければリポジトリのフォルダ。
 */
export class CoreTerminalAdapter implements TerminalPort {
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;
  private readonly worktrees: CoreWorktreeAdapter;
  private readonly attach: AttachTerminal;
  private readonly listenAgents: (on: (a: TerminalAgent) => void) => () => void;
  private readonly listenLaunch: (on: (r: LaunchRequest) => void) => () => void;
  /** タスクとパネルごとの、閉じた回数（作業フォルダを調べている間に閉じられた open を、送らずにやめるため） */
  private readonly closes = new Map<string, number>();

  constructor(
    core: CorePort,
    worktrees: CoreWorktreeAdapter,
    attach: AttachTerminal,
    listenAgents: (on: (a: TerminalAgent) => void) => () => void = () => () => {},
    listenLaunch: (on: (r: LaunchRequest) => void) => () => void = () => () => {},
  ) {
    this.core = core;
    this.worktrees = worktrees;
    this.attach = attach;
    this.listenAgents = listenAgents;
    this.listenLaunch = listenLaunch;
  }

  onLaunchRequest(on: (r: LaunchRequest) => void): () => void {
    return this.listenLaunch(on);
  }

  async agents(): Promise<TerminalAgent[]> {
    const list = (await this.core.run('terminal.list', {})) as {
      id: string;
      task: string;
      panel: string;
      foreground?: string | null;
      agent?: TerminalAgentState;
      agentSession?: { agent: string };
    }[];
    return list
      .filter((t) => t.agent)
      .map((t) => ({ terminal: t.id, task: t.task, state: t.agent ?? null, panel: t.panel, agent: t.agentSession?.agent ?? t.foreground ?? undefined }));
  }

  watchAgents(on: (a: TerminalAgent) => void): () => void {
    return this.listenAgents(on);
  }

  /**
   * 作業フォルダ。ワークツリーを持つタスクはそのワークツリー（消えていたらエラー。リポジトリ本体で動かすと隔離が破れるため）、
   * それ以外（プロジェクトそのもの・git なし・デモの固定データ）はリポジトリのフォルダ。
   */
  async cwd(task: Task): Promise<string> {
    const l = worktreeLaunch(task);
    if (l) {
      if (!(await this.worktrees.status(task)).worktreeExists) throw new Error('このタスクのワークツリーがありません（削除されたか、まだ作成されていません）');
      return (await this.worktrees.where(task.repo, l)).path;
    }
    if (task.repo.root) return task.repo.root;
    throw new Error(`プロジェクト ${task.repo.name} のフォルダが見つかりません`);
  }

  async open(task: Task, opts: TerminalOpen, sink: TerminalSink): Promise<TerminalSession> {
    const { panel, program, args, run, cols, rows } = opts;
    const extra = Object.fromEntries(Object.entries(opts.env ?? {}).filter(([k]) => !k.startsWith('ASTERISM_')));
    const key = `${task.id}
${panel}`;
    const closes = this.closes.get(key) ?? 0;
    const cwd = await this.cwd(task);
    // 調べている間に閉じられた（タブを置き換えた）なら開かない。遅れて開くと、空のシェルが同じパネルを取り、
    // 後から開いた側の起動コマンドが流れない
    if ((this.closes.get(key) ?? 0) !== closes) throw new Error('開き終わる前にタブが閉じられたため、ターミナルを開きませんでした');
    // 設定の文脈は、エージェントのフック（ASTERISM_CONTEXT）と、状態の知らせ（フック・通知の規則）に使う。
    // エージェントは起動したプロファイル（タスクのエージェントと違うことがある）。作業フォルダは core が起動したときのものを足す
    const context = { ...configContextOf(task), ...(opts.agent ? { agent: opts.agent } : {}) };
    // ターミナルの中のエージェントや CLI が、どのタスクの中かを知れるように（起動元のアプリの変数は Rust の側で消す）
    const env = { ...extra, ASTERISM_PROJECT: task.repo.name, ASTERISM_TASK: task.id, ASTERISM_WORKTREE: cwd, ...(opts.agent ? { ASTERISM_AGENT: opts.agent } : {}) };
    // エージェントとして起動するなら、前面に出るコマンド名を渡す（agent.prompt は、前面がそれのときだけ送る）。
    // shortcut: コマンド行の先頭の語で見る。`FOO=1 claude` やラッパーのコマンドでは前面の名前と合わない（claude・codex は名前でも通る）
    const launched = opts.agent && run ? { agent: commandName(run) } : {};
    const { id, resumable } = (await this.core.run('terminal.open', { task: task.id, panel, cwd, program, args, cols, rows, context, env, ...(run ? { run } : {}), ...launched })) as {
      id: string;
      resumable?: Resumable | null;
    };
    sink.resumable?.(resumable ?? null);
    // 付けると最初に今までの出力（前に残した出力を含む）が届く。それは写し直しとして渡す
    let first = true;
    let foreground: string | null = null;
    const attached = await this.attach(id, (m) => {
      if (m instanceof ArrayBuffer) {
        sink.data(new Uint8Array(m), first);
        first = false;
      }
      else if (m.kind === 'status') sink.status((foreground = m.foreground));
      else sink.exit();
    });
    // 付け直したときは、今の前面のコマンドから始める（動いている途中のものを閉じるときの確認を失わない）。
    // 何も動いていなくても知らせる（前に動いていたコマンドの名前のまま保存されたタブ名を戻すため）
    foreground = attached.foreground;
    sink.status(foreground);
    const { detach } = attached;
    const run_ = (cmd: string, a: Record<string, unknown>) => void this.core.run(cmd, { id, ...a }).catch((e) => console.error(`ターミナル ${id}`, e));
    return {
      write: (data) => run_('terminal.write', { data }),
      clearResumable: () => run_('terminal.clearResumable', {}),
      resize: (c, r) => run_('terminal.resize', { cols: c, rows: r }),
      detach,
      busy: () => foreground !== null,
    };
  }

  /** タスクとパネルで止める（開き終わる前に閉じられても止まるように、ID ではなくキーで）。 */
  async close(task: Task, panel: string): Promise<void> {
    const key = `${task.id}
${panel}`;
    this.closes.set(key, (this.closes.get(key) ?? 0) + 1);
    await this.core.run('terminal.close', { task: task.id, panel });
  }

  async saved(task: Task, panel: string): Promise<SavedTerminal | null> {
    return ((await this.core.run('terminal.saved', { task: task.id, panel })) as SavedTerminal | null) ?? null;
  }

  async closeTask(task: Task): Promise<void> {
    await this.core.run('terminal.closeTask', { task: task.id });
  }
}
