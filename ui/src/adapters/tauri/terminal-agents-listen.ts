import { listen } from '@tauri-apps/api/event';
import type { TerminalAgent, TerminalAgentState } from '../../domain/terminal-agent';

/** src-tauri の terminal_agents が配る `terminal-agent`（ターミナルで動くエージェントの TUI の状態の変化）を受ける。 */
export const listenTerminalAgents = (on: (a: TerminalAgent) => void): (() => void) => {
  const unlisten = listen<{ terminal: string; task: string; panel: string; state: TerminalAgentState | null }>('terminal-agent', (e) =>
    on({ terminal: e.payload.terminal, task: e.payload.task, state: e.payload.state, panel: e.payload.panel }),
  );
  return () => void unlisten.then((f) => f());
};
