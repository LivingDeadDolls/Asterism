import type { Effort } from './task.ts';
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

/** CLI の agent.launch が画面に頼む起動（src-tauri の agent_launch）。panel は core が決めた、画面が作らない ID */
export interface LaunchRequest {
  task: string;
  panel: string;
  /** agents.profiles のキー */
  agent: string;
  prompt: string;
  /** モデルとエフォート（省略するとエージェントの既定） */
  model?: string | null;
  effort?: Effort | null;
  /** Claude Code のセッション ID。そのセッションを分岐して続きから始める（ほかのエージェントでは使わない） */
  forkFrom?: string;
}

/** CLI から起動したエージェントのタブ（panel の ID の頭） */
export const LAUNCHED_PANEL_PREFIX = 'agent-';

/** 「再開」を出すもの（asterism-terminal の `Resumable`）: 新しく起動したターミナルに、前に動いていたエージェント */
export interface Resumable {
  agent: AgentSession;
  hibernated: boolean;
}
