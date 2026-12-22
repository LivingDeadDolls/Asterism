import { SvelteMap } from 'svelte/reactivity';
import type { TaskStatus } from '../../domain/task';
import { statusFromAgents, type TerminalAgent } from '../../domain/terminal-agent.ts';
import type { TerminalPort } from '../../ports/TerminalPort';

/** ターミナルで動くエージェントの TUI の状態の写し（持ち主は core）。カードの状態に使う。 */
export class TerminalAgentStore {
  private readonly byTerminal = new SvelteMap<string, TerminalAgent>();
  private readonly port: TerminalPort;

  constructor(port: TerminalPort) {
    this.port = port;
  }

  /** 今の状態を読み、変化を受け始める。戻り値で受けるのをやめる */
  init(): () => void {
    const off = this.port.watchAgents((a) => this.apply(a));
    void this.port.agents().then((list) => list.forEach((a) => this.apply(a)));
    return off;
  }

  apply(a: TerminalAgent) {
    if (a.state) this.byTerminal.set(a.terminal, a);
    else this.byTerminal.delete(a.terminal);
  }

  /** そのタスクのカードの状態（エージェントが動いていなければ null） */
  status(taskId: string): TaskStatus | null {
    return statusFromAgents([...this.byTerminal.values()].filter((a) => a.task === taskId && a.state).map((a) => a.state!));
  }
}
