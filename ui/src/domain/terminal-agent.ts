import type { TaskStatus } from './task.ts';

/** ターミナルで動くエージェントの TUI の状態（Rust の asterism-terminal の `AgentState` と同じ形）。 */
export type TerminalAgentState = { state: 'working' } | { state: 'waiting'; message?: string } | { state: 'idle' };

/** あるターミナルの状態。`state` が null なら、エージェントはいない（終わった・閉じた）。 */
export interface TerminalAgent {
  terminal: string;
  task: string;
  state: TerminalAgentState | null;
  /** そのターミナルのタブ（パネルの ID）。押してそのタブへ移るのに使う */
  panel?: string;
  /** エージェントのコマンド名（claude・codex など。terminal.list でだけ分かる） */
  agent?: string;
}

/** エージェントの一覧の 1 行: 今の状態と、その状態になった時刻（UNIX 時刻のミリ秒） */
export type RunningAgent = TerminalAgent & { state: TerminalAgentState; since: number };

const ORDER: Record<TerminalAgentState['state'], number> = { waiting: 0, working: 1, idle: 2 };

/** エージェントの一覧の並び: 承認待ち → 作業中 → 入力待ち。同じ状態の中では長く続いているものから */
export function sortRunning(list: RunningAgent[]): RunningAgent[] {
  return [...list].sort((a, b) => ORDER[a.state.state] - ORDER[b.state.state] || a.since - b.since);
}

/** 経過時間の短い表示（45 秒・12 分・3 時間 5 分） */
export function elapsed(since: number, now: number): string {
  const s = Math.max(0, Math.floor((now - since) / 1000));
  if (s < 60) return `${s} 秒`;
  if (s < 3600) return `${Math.floor(s / 60)} 分`;
  const m = Math.floor(s / 60) % 60;
  return `${Math.floor(s / 3600)} 時間${m ? ` ${m} 分` : ''}`;
}

/** タスクのカードの状態: どれかが承認待ちなら待ち、作業中なら実行中、入力待ちだけなら完了。エージェントがいなければ null。 */
export function statusFromAgents(states: TerminalAgentState[]): TaskStatus | null {
  if (states.some((s) => s.state === 'waiting')) return 'waiting';
  if (states.some((s) => s.state === 'working')) return 'running';
  return states.length ? 'done' : null;
}
