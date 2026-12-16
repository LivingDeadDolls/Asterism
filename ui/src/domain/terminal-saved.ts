/** ターミナルで動いていたエージェントの TUI と、そのセッション（asterism-terminal の `AgentSession`）。 */
export interface AgentSession {
  /** コマンド名（claude・codex） */
  agent: string;
  /** セッション ID（分からなければ無し） */
  id?: string;
}

/** アプリを閉じたとき・休止したときに残した、ターミナルの出力とエージェント（asterism-terminal の `Saved`）。 */
export interface SavedTerminal {
  /** 出力の末尾（端末の制御文字を含むまま） */
  text: string;
  agent?: AgentSession;
  /** しばらく使っていないので止めた（アプリを閉じたのではない） */
  hibernated: boolean;
}

/** 「再開」を出すもの（asterism-terminal の `Resumable`）: 新しく起動したターミナルに、前に動いていたエージェント */
export interface Resumable {
  agent: AgentSession;
  hibernated: boolean;
}
