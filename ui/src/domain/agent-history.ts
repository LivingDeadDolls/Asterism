/** エージェントの過去のセッションの一覧の 1 行（asterism-agent-history の `SessionSummary`）。 */
export interface AgentSessionSummary {
  /** コマンド名（claude・codex） */
  agent: string;
  id: string;
  /** 名前（付けた名前が無ければ最初の発言） */
  title: string;
  /** 最後に書かれた時刻（UNIX 時刻のミリ秒） */
  updated: number;
  /** 発言の数 */
  messages: number;
}

/** 「3 分前」「2 時間前」「5 日前」のような、今からの経過 */
export function ago(ms: number, now = Date.now()): string {
  const s = Math.max(0, Math.round((now - ms) / 1000));
  if (s < 60) return 'たった今';
  if (s < 3600) return `${Math.floor(s / 60)} 分前`;
  if (s < 86400) return `${Math.floor(s / 3600)} 時間前`;
  return `${Math.floor(s / 86400)} 日前`;
}

/** エージェントのコマンド名から、表示名とロゴ（プロバイダー） */
export const AGENT_LABEL: Record<string, { label: string; provider: string }> = {
  claude: { label: 'Claude Code', provider: 'anthropic' },
  codex: { label: 'Codex', provider: 'openai' },
};
