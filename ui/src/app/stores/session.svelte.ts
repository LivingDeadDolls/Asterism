import type { AgentEmission, SessionEvent } from '../../domain/session-event';
import type { TaskStatus } from '../../domain/task';

let nextId = 0;
const newId = () => `e${++nextId}`;

/**
 * 1 タスク分のタイムライン。同じ種類のチャンクは直前のイベントに連結し、
 * 保持数が上限を超えたら古いものから捨てる（本番では SQLite から読み直す）。
 */
export class Session {
  events = $state<SessionEvent[]>([]);
  /** 上限で捨てた件数 */
  trimmed = $state(0);
  finished = $state<'done' | 'error' | null>(null);
  pending = $derived(this.events.filter((e) => e.type === 'permission' && !e.outcome).length);
  status: TaskStatus = $derived(this.pending ? 'waiting' : (this.finished ?? 'running'));

  private readonly limit: () => number;

  constructor(limit: () => number) {
    this.limit = limit;
  }

  push(e: SessionEvent) {
    this.events.push(e);
    const over = this.events.length - Math.max(50, this.limit());
    if (over > 0) {
      this.events.splice(0, over);
      this.trimmed += over;
    }
  }

  apply(e: AgentEmission): SessionEvent | undefined {
    const last = this.events.at(-1);
    switch (e.type) {
      case 'message_chunk':
      case 'thought_chunk': {
        const type = e.type === 'message_chunk' ? 'message' : 'thought';
        if (last?.type === type) last.text += e.text;
        else this.push({ type, id: newId(), text: e.text });
        return;
      }
      case 'tool_start':
        this.push({ type: 'tool', id: e.toolId, kind: e.kind, title: e.title, status: 'running', diff: e.diff });
        return;
      case 'tool_end': {
        const tool = this.events.find((x) => x.type === 'tool' && x.id === e.toolId);
        if (tool?.type === 'tool') tool.status = e.ok ? 'done' : 'failed';
        return;
      }
      case 'permission': {
        const ev: SessionEvent = { type: 'permission', id: e.requestId, request: e.request };
        this.push(ev);
        return this.events.at(-1);
      }
      case 'turn_end':
        this.push({ type: 'turn_end', id: newId() });
        this.finished = 'done';
        return;
      case 'error':
        this.push({ type: 'error', id: newId(), text: e.text });
        this.finished = 'error';
        return;
      case 'notice':
        this.push({ type: 'notice', id: newId(), text: e.text });
        return;
    }
  }

  user(text: string) {
    this.finished = null;
    this.push({ type: 'user', id: newId(), text });
  }
}
