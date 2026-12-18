import { SvelteMap } from 'svelte/reactivity';
import type { TaskStatus } from '../../domain/task';
import { sortRunning, statusFromAgents, type RunningAgent, type TerminalAgent, type TerminalAgentState } from '../../domain/terminal-agent.ts';
import type { TerminalPort } from '../../ports/TerminalPort';

/** ターミナルで動くエージェントの TUI の状態の写し（持ち主は core）。カードの状態・エージェントの一覧に使う。 */
export class TerminalAgentStore {
  private readonly byTerminal = new SvelteMap<string, RunningAgent>();
  private readonly port: TerminalPort;
  /** 状態が変わったら呼ぶ（受信箱に入れるため）。before は前の状態（いなければ null） */
  onChange: ((a: TerminalAgent, before: TerminalAgentState | null) => void) | null = null;

  constructor(port: TerminalPort) {
    this.port = port;
  }

  /** 今の状態を読み、変化を受け始める。戻り値で受けるのをやめる */
  init(): () => void {
    const off = this.port.watchAgents((a) => this.apply(a));
    void this.refresh();
    return off;
  }

  /** core の一覧を読み直す（変化の知らせに無いエージェントの名前を埋める） */
  async refresh() {
    (await this.port.agents()).forEach((a) => this.apply(a));
  }

  apply(a: TerminalAgent, now = Date.now()) {
    const prev = this.byTerminal.get(a.terminal);
    const before = prev?.state ?? null;
    this.onChange?.(a, before);
    if (!a.state) return void this.byTerminal.delete(a.terminal);
    // 経過時間は状態が変わった時から数える（起動前から動いていたものは、読んだ時から）
    const since = prev && prev.state.state === a.state.state ? prev.since : now;
    this.byTerminal.set(a.terminal, { ...a, state: a.state, since, panel: a.panel ?? prev?.panel, agent: a.agent ?? prev?.agent });
  }

  /** 動いているエージェントの全部（承認待ち → 作業中 → 入力待ち） */
  get running(): RunningAgent[] {
    return sortRunning([...this.byTerminal.values()]);
  }

  /** そのタスクのカードの状態（エージェントが動いていなければ null） */
  status(taskId: string): TaskStatus | null {
    return statusFromAgents([...this.byTerminal.values()].filter((a) => a.task === taskId).map((a) => a.state));
  }
}
