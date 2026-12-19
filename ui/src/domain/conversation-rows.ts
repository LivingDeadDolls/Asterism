import type { PermissionRequest } from './approval.ts';
import type { AgentEmission } from './session-event.ts';

/** バックエンドの会話の記録の行（core の `session.events`、受け口の `row`）。 */
export interface ConversationRow {
  seq?: number;
  kind: string;
  entry: unknown;
}

/** 行を当てる先（Session）。 */
export interface ConversationTarget {
  user(text: string): void;
  apply(e: AgentEmission): void;
  resolved(requestId: string, allow: boolean, by: 'user' | 'auto'): void;
  /** そのツール呼び出しはもうタイムラインにあるか */
  hasTool(id: string): boolean;
}

type Obj = Record<string, unknown>;
const obj = (v: unknown): Obj | null => (v && typeof v === 'object' && !Array.isArray(v) ? (v as Obj) : null);
const str = (v: unknown) => (typeof v === 'string' ? v : undefined);

/** バックエンドの権限の要求（asterism-session の PermissionAsk）を、画面の承認の要求の形にする。コマンドは `rawInput` の command / cmd。 */
export function askToRequest(ask: unknown, agent: string): PermissionRequest {
  const a = obj(ask) ?? {};
  const raw = obj(a.rawInput);
  const cmd = raw?.command ?? raw?.cmd;
  const command = typeof cmd === 'string' ? cmd : Array.isArray(cmd) && cmd.every((c) => typeof c === 'string') ? cmd.join(' ') : undefined;
  return { agent, kind: str(a.kind) ?? 'other', ...(command ? { command } : {}), paths: Array.isArray(a.paths) ? a.paths.filter((p): p is string => typeof p === 'string') : [] };
}

/** 前の版が error の行で書いた、選んだモデル・推論の強さを当てられなかった知らせの文 */
const OLD_NOTICE = /^(このエージェントは(モデル|推論の強さ)を選べません|このエージェントでは(モデル|推論の強さ)に .+ を選べません|(モデル|推論の強さ)を .+ にできませんでした: )/;

/**
 * 記録の行を 1 つ当てる。バックエンドの行（user・agent・thought・tool・permission・resolve・turn・error・notice）と、
 * 前の作り（画面が書いていた emit・requestId つきの resolve）の行の両方を読む（同じキーに両方が混ざっていても落ちない）。知らない行は飛ばす。
 */
export function applyRow(row: ConversationRow, target: ConversationTarget, agent: string) {
  const e = obj(row.entry);
  if (!e) return;
  switch (row.kind) {
    case 'user':
      if (str(e.text) !== undefined) target.user(e.text as string);
      return;
    case 'agent':
      if (str(e.text)) target.apply({ type: 'message_chunk', text: e.text as string });
      return;
    case 'thought':
      if (str(e.text)) target.apply({ type: 'thought_chunk', text: e.text as string });
      return;
    case 'tool': {
      const id = str(e.id);
      if (!id) return;
      const status = str(e.status);
      if (!target.hasTool(id)) target.apply({ type: 'tool_start', toolId: id, kind: str(e.kind) ?? 'other', title: str(e.title) ?? id });
      if (status === 'completed' || status === 'failed') target.apply({ type: 'tool_end', toolId: id, ok: status === 'completed' });
      return;
    }
    case 'permission':
      if (e.id !== undefined) target.apply({ type: 'permission', requestId: `b${String(e.id)}`, request: askToRequest(e.request, agent) });
      return;
    case 'resolve': {
      const by = e.by === 'auto' ? 'auto' : 'user';
      // 前の作りの行（画面が書いた。requestId は画面の番号）
      if (str(e.requestId)) return target.resolved(e.requestId as string, e.allow === true, by);
      if (typeof e.allow !== 'boolean') return;
      // 人に聞いたもの（permission の行がある）は、その要求に答えを付ける。ルールで決めたものは、要求ごと足す
      if (e.id !== null && e.id !== undefined) return target.resolved(`b${String(e.id)}`, e.allow, by);
      const requestId = `auto${row.seq ?? ''}`;
      target.apply({ type: 'permission', requestId, request: askToRequest(e.request, agent) });
      target.resolved(requestId, e.allow, by);
      return;
    }
    case 'turn':
      target.apply({ type: 'turn_end' });
      return;
    case 'error': {
      const text = str(e.message) ?? '失敗しました';
      // 前の版はお知らせも error の行で書いていた（asterism-adapter-acp の config.rs の文）。その行でタスクを「エラー」にしない
      target.apply({ type: OLD_NOTICE.test(text) ? 'notice' : 'error', text });
      return;
    }
    case 'notice':
      if (str(e.message)) target.apply({ type: 'notice', text: e.message as string });
      return;
    case 'emit':
      if (str(e.type)) target.apply(e as unknown as AgentEmission);
      return;
  }
}
