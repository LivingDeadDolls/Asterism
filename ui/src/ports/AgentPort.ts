import type { AgentEmission } from '../domain/session-event';
import type { Task } from '../domain/task';

/** ACP エージェントとのセッション。権限要求には respond で答えるまで止まる。 */
export interface AgentSession {
  send(text: string): void;
  respond(requestId: string, allow: boolean): void;
  stop(): void;
}

export interface AgentPort {
  /**
   * セッションを始める。`resume` なら、記録を当て直したセッションの続きとして始める
   * （ACP の `session/load` に当たる。最初の指示はもう処理済みなので、送られた発言にだけ答える）。
   */
  start(task: Task, onEmit: (e: AgentEmission) => void, opts?: { resume?: boolean }): AgentSession;
}
