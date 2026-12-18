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

/**
 * コマンド（`claude`・`/usr/local/bin/codex --x` など）を起動するプロファイルのキー（設定の上書きと MCP サーバーの `agents` はキーで書く）。
 * 同じ名前のキーを先に、無ければ terminal_command の名前が合う最初のプロファイル、それも無ければコマンドの名前
 */
export function profileKeyOfCommand(command: string, profiles: Record<string, AgentProfile> | undefined): string {
  const name = command.trim().split(/\s+/)[0]?.split('/').pop() ?? '';
  if (!profiles || name in profiles) return name;
  const found = Object.entries(profiles).find(([key, p]) => (p.terminal_command || key).trim().split(/\s+/)[0]?.split('/').pop() === name);
  return found?.[0] ?? name;
}
