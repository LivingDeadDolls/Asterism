import { SvelteMap } from 'svelte/reactivity';
import { configContextOf, type Task } from '../../domain/task';
import type { Ports } from '../../ports';
import type { AgentSession } from '../../ports/AgentPort';
import { Session } from './session.svelte';

/**
 * タスクごとのエージェントセッション。権限要求はまず承認ルール（ApprovalPort）で判定し、
 * ask のときだけ人に回す。
 */
export class SessionStore {
  readonly byTask = new SvelteMap<string, Session>();
  private agents = new Map<string, AgentSession>();

  constructor(
    private readonly ports: Pick<Ports, 'agent' | 'approval'>,
    private readonly limit: () => number,
  ) {}

  start(task: Task) {
    if (this.byTask.has(task.id)) return;
    const session = new Session(this.limit);
    this.byTask.set(task.id, session);
    session.user(task.title);
    const agent = this.ports.agent.start(task, (emission) => {
      const ev = session.apply(emission);
      if (ev?.type !== 'permission') return;
      void this.ports.approval.decide(configContextOf(task), ev.request).then((decision) => {
        ev.decision = decision;
        if (decision.action !== 'ask') this.resolve(task.id, ev.id, decision.action === 'allow', 'auto');
      });
    });
    this.agents.set(task.id, agent);
  }

  get(taskId: string) {
    return this.byTask.get(taskId);
  }

  resolve(taskId: string, requestId: string, allow: boolean, by: 'user' | 'auto' = 'user') {
    const ev = this.get(taskId)?.events.find((e) => e.type === 'permission' && e.id === requestId);
    if (ev?.type !== 'permission' || ev.outcome) return;
    ev.outcome = allow ? 'allowed' : 'denied';
    ev.by = by;
    this.agents.get(taskId)?.respond(requestId, allow);
  }

  /** いちばん古い承認待ちに答える（キーバインド approval.allow / deny）。 */
  resolveOldest(taskId: string, allow: boolean) {
    const ev = this.get(taskId)?.events.find((e) => e.type === 'permission' && !e.outcome);
    if (ev) this.resolve(taskId, ev.id, allow);
  }

  send(taskId: string, text: string) {
    this.get(taskId)?.user(text);
    this.agents.get(taskId)?.send(text);
  }
}
