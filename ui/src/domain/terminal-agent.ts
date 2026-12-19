import type { TaskStatus } from './task.ts';

/** ターミナルで動くエージェントの TUI の状態（Rust の asterism-terminal の `AgentState` と同じ形）。 */
export type TerminalAgentState = { state: 'working' } | { state: 'waiting'; message?: string } | { state: 'idle' };

/** あるターミナルの状態。`state` が null なら、エージェントはいない（終わった・閉じた）。 */
export interface TerminalAgent {
  terminal: string;
  task: string;
  state: TerminalAgentState | null;
}

/** タスクのカードの状態: どれかが承認待ちなら待ち、作業中なら実行中、入力待ちだけなら完了。エージェントがいなければ null。 */
export function statusFromAgents(states: TerminalAgentState[]): TaskStatus | null {
  if (states.some((s) => s.state === 'waiting')) return 'waiting';
  if (states.some((s) => s.state === 'working')) return 'running';
  return states.length ? 'done' : null;
}
