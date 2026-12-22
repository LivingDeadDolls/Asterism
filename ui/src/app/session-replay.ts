import type { AgentEmission } from '../domain/session-event';
import type { LogRow } from './session-recorder';

/** 記録を当て直す先（Session）。 */
export interface ReplayTarget {
  user(text: string): void;
  apply(e: AgentEmission): void;
  resolved(requestId: string, allow: boolean, by: 'user' | 'auto'): void;
}

/**
 * 保存した会話の記録を、記録したときと同じ順に当て直してタイムラインを作り直す（ACP の `session/load` に当たる）。
 * 知らない種類の行は飛ばす。
 */
export function replay(rows: LogRow[], target: ReplayTarget) {
  for (const row of rows) {
    const e = row.entry as Record<string, unknown>;
    if (row.kind === 'user' && typeof e?.text === 'string') target.user(e.text);
    else if (row.kind === 'emit' && e && typeof e.type === 'string') target.apply(e as unknown as AgentEmission);
    else if (row.kind === 'resolve' && typeof e?.requestId === 'string')
      target.resolved(e.requestId, e.allow === true, e.by === 'auto' ? 'auto' : 'user');
  }
}
