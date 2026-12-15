import type { Task } from '../../domain/task';
import type { AttachTerminal } from '../../domain/terminal';
import type { CorePort } from '../../ports/CorePort';
import type { TerminalOpen, TerminalPort, TerminalSession, TerminalSink } from '../../ports/TerminalPort';
import type { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';
import { worktreeLaunch } from '../../domain/worktree-target.ts';

/**
 * 本物のシェル（core の terminal.* → asterism-adapter-pty）。アプリ（Tauri）で使う。
 * 作業フォルダは、タスクのワークツリーがあればそこ、なければリポジトリのフォルダ。
 */
export class CoreTerminalAdapter implements TerminalPort {
  // node --test の型除去で読めるよう、コンストラクタの引数プロパティは使わない
  private readonly core: CorePort;
  private readonly worktrees: CoreWorktreeAdapter;
  private readonly attach: AttachTerminal;
  /** `<タスク>\n<パネル>` → core のターミナルの ID */
  private readonly ids = new Map<string, string>();

  constructor(core: CorePort, worktrees: CoreWorktreeAdapter, attach: AttachTerminal) {
    this.core = core;
    this.worktrees = worktrees;
    this.attach = attach;
  }

  /** 作業フォルダ。 */
  async cwd(task: Task): Promise<string> {
    const l = worktreeLaunch(task);
    if (l && (await this.worktrees.status(task)).worktreeExists) return (await this.worktrees.where(task.repo, l)).path;
    if (task.repo.root) return task.repo.root;
    throw new Error(`プロジェクト ${task.repo.name} のフォルダが分かりません`);
  }

  async open(task: Task, opts: TerminalOpen, sink: TerminalSink): Promise<TerminalSession> {
    const { panel, program, args, run, cols, rows } = opts;
    const cwd = await this.cwd(task);
    const { id } = (await this.core.run('terminal.open', { task: task.id, panel, cwd, program, args, cols, rows, ...(run ? { run } : {}) })) as { id: string };
    this.ids.set(`${task.id}\n${panel}`, id);
    let foreground: string | null = null;
    const { tail, detach } = await this.attach(id, (m) => {
      if (m.kind === 'data') sink.data(Uint8Array.from(m.bytes));
      else if (m.kind === 'status') sink.status((foreground = m.foreground));
      else sink.exit();
    });
    if (tail.length) sink.data(Uint8Array.from(tail));
    const run_ = (cmd: string, a: Record<string, unknown>) => void this.core.run(cmd, { id, ...a }).catch((e) => console.error(`ターミナル ${id}`, e));
    return {
      write: (data) => run_('terminal.write', { data }),
      resize: (c, r) => run_('terminal.resize', { cols: c, rows: r }),
      detach,
      busy: () => foreground !== null,
    };
  }

  async close(task: Task, panel: string): Promise<void> {
    const key = `${task.id}\n${panel}`;
    const id = this.ids.get(key);
    this.ids.delete(key);
    if (id) await this.core.run('terminal.close', { id }).catch(() => {}); // もう止まっていれば何もしない
  }
}
