import { listen } from '@tauri-apps/api/event';
import type { LaunchRequest } from '../../domain/terminal-saved';

/** src-tauri の agent_launch が配る `agent-launch`（CLI の agent.launch。画面にエージェントの起動を頼む）を受ける。 */
export const listenAgentLaunch = (on: (r: LaunchRequest) => void): (() => void) => {
  const unlisten = listen<LaunchRequest>('agent-launch', (e) => on(e.payload));
  return () => void unlisten.then((f) => f());
};
