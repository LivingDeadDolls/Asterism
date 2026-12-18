/** メインのエージェントが起動したサブエージェント。 */
export interface Subagent {
  id: string;
  /** 種類（Claude Code の agent_type。general-purpose など） */
  name: string;
  /** failed は、終わりの知らせが来ないまま親のエージェントが終わったもの */
  status: 'running' | 'done' | 'failed';
  /** 任せた仕事の説明 */
  task: string;
  lastMessage: string;
  /** 始まった・終わった時刻（UNIX 時刻のミリ秒） */
  started?: number;
  ended?: number;
  /** 発言の記録のファイル（あれば port の transcript で読める） */
  transcript?: string;
}
