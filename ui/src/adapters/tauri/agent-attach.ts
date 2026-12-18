import { Channel, invoke } from '@tauri-apps/api/core';
import type { ConversationMessage } from '../../ports/ConversationPort';

/** このウィンドウの、エージェントとの会話の受け口を付ける（src-tauri の agent_attach。全セッション分が JSON で届く）。 */
export const attachConversations = async (onMessage: (m: ConversationMessage) => void): Promise<() => void> => {
  const channel = new Channel<ConversationMessage>();
  channel.onmessage = onMessage;
  const listener = await invoke<number>('agent_attach', { channel });
  return () => void invoke('agent_detach', { listener }).catch(() => {});
};
