import { SvelteMap } from 'svelte/reactivity';
import { configContextOf, type Task } from '../../domain/task';
import type { Ports } from '../../ports';
import type { AgentSession } from '../../ports/AgentPort';
import { Session } from './session.svelte';

export const sideKey = (taskId: string) => `side:${taskId}`;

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
    // タスク作成で「最初の指示」があればそれを、なければタスク名を最初の発言にする
    this.open(task.id, task, task, task.launch?.prompt.trim() || task.title);
  }

  /** プロジェクトそのものの作業場所のチャット。最初の発言はなく、エージェントの挨拶から始める。 */
  startRepo(workspace: Task) {
    this.open(workspace.id, workspace, { ...workspace, slug: 'repo-chat' }, null);
  }

  /** 本筋とは別のサイドチャット。同じ worktree・同じ設定の文脈で、別のセッションとして動く。 */
  startSide(task: Task): string {
    const key = sideKey(task.id);
    this.open(key, task, { ...task, slug: 'side-chat' }, null);
    return key;
  }

  private open(key: string, task: Task, agentTask: Task, prompt: string | null) {
    if (this.byTask.has(key)) return;
    const session = new Session(this.limit);
    this.byTask.set(key, session);
    if (prompt) session.user(prompt);
    const agent = this.ports.agent.start(agentTask, (emission) => {
      const ev = session.apply(emission);
      if (ev?.type !== 'permission') return;
      void this.ports.approval.decide(configContextOf(task), ev.request).then((decision) => {
        ev.decision = decision;
        if (decision.action !== 'ask') this.resolve(key, ev.id, decision.action === 'allow', 'auto');
      });
    });
    this.agents.set(key, agent);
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
