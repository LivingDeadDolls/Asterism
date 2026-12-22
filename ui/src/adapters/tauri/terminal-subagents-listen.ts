import { listen } from '@tauri-apps/api/event';

/** src-tauri の terminal_agents が配る `terminal-subagents`（そのタスクのターミナルのサブエージェントの一覧が変わった）を受ける。 */
export const listenTerminalSubagents = (on: (task: string) => void): (() => void) => {
  const unlisten = listen<{ terminal: string; task: string }>('terminal-subagents', (e) => on(e.payload.task));
  return () => void unlisten.then((f) => f());
};
