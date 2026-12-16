import type { AgentProfile } from './config/types.gen';

/**
 * ターミナルの前面のコマンド（`claude`・`codex` など）が、どのエージェントの CLI かを、設定 agents.profiles から探し、
 * そのプロバイダー（ロゴの名前）を返す。照らすのはプロファイルの terminal_command の名前（無ければプロファイルの名前）。見つからなければ null。
 */
export function providerOfCommand(foreground: string | null | undefined, profiles: Record<string, AgentProfile> | undefined): string | null {
  if (!foreground || !profiles) return null;
  const name = foreground.split('/').pop();
  for (const [key, p] of Object.entries(profiles)) {
    const command = (p.terminal_command || key).trim().split(/\s+/)[0]?.split('/').pop();
    if (command === name && p.provider) return p.provider;
  }
  return null;
}
