import { Channel, invoke } from '@tauri-apps/api/core';
import type { AttachTerminal, TerminalMessage } from '../../domain/terminal';

/** ターミナルの出力の受け口を付ける（src-tauri の terminal_attach。出力は Channel でこのウィンドウにだけ届く）。 */
export const attachTerminal: AttachTerminal = async (id, onMessage) => {
  const channel = new Channel<TerminalMessage>();
  channel.onmessage = onMessage;
  const r = await invoke<{ listener: number; tail: number[] }>('terminal_attach', { id, channel });
  return { tail: r.tail, detach: () => void invoke('terminal_detach', { id, listener: r.listener }).catch(() => {}) };
};
