import type { AgentEmission } from '../domain/session-event';
import type { Task } from '../domain/task';

/** ACP エージェントとのセッション。権限要求には respond で答えるまで止まる。 */
export interface AgentSession {
  send(text: string): void;
  respond(requestId: string, allow: boolean): void;
  stop(): void;
}

export interface AgentPort {
  start(task: Task, onEmit: (e: AgentEmission) => void): AgentSession;
}
