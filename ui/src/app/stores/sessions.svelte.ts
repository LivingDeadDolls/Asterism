import { SvelteMap } from 'svelte/reactivity';
import { configContextOf, type Task } from '../../domain/task';
import type { Ports } from '../../ports';
import type { AgentEmission } from '../../domain/session-event';
import type { AgentSession } from '../../ports/AgentPort';
import type { AgentLaunchSpec } from '../../ports/ConversationPort';
import { BackendConversations } from '../backend-conversations';
import { type LogRow, SessionRecorder } from '../session-recorder';
import { fromFirstUser, replay } from '../session-replay';
import { Session } from './session.svelte';

export const sideKey = (taskId: string) => `side:${taskId}`;

/**
 * タスクごとのエージェントセッション。権限要求はまず承認ルール（ApprovalPort）で判定し、
 * ask のときだけ人に回す。
 */
export class SessionStore {
  readonly byTask = new SvelteMap<string, Session>();
  private agents = new Map<string, AgentSession>();
  private readonly recorder: SessionRecorder;

  /** 本物のエージェントとの会話（アプリで、タスク作成で作ったチャットのタスクだけ）。記録も承認の判定もバックエンドがする */
  private readonly backend: BackendConversations | null;

  constructor(
    private readonly ports: Pick<Ports, 'agent' | 'approval' | 'core' | 'conversations'>,
    private readonly limit: () => number,
    agentSpec: (task: Task) => Promise<AgentLaunchSpec | null> = async () => null,
  ) {
    this.recorder = new SessionRecorder(ports.core);
    this.backend = ports.conversations ? new BackendConversations(ports.conversations, agentSpec) : null;
  }

  /** 開いている会話のタスクを最新にする（起動の条件が変わったとき。次に起こすときの作業フォルダに使う） */
  retarget(task: Task) {
    this.backend?.retarget(task);
  }

  start(task: Task) {
    // タスク作成で「最初の指示」があればそれを、なければタスク名を最初の発言にする
    const prompt = task.launch?.prompt?.trim() || task.title;
    // launch の無いタスク（見本の fixture）は、今までどおり偽のエージェントで動かす
    if (this.backend && task.launch?.mode === 'chat') this.openBackend(this.backend, task, prompt);
    else this.open(task.id, task, task, prompt);
  }

  private openBackend(backend: BackendConversations, task: Task, prompt: string) {
    // もう開いていれば、タスクだけ最新にする（App が一覧の変化のたびに呼ぶ。ワークツリーに移した後も、古い作業フォルダで起こさない）
    if (this.byTask.has(task.id)) return backend.retarget(task);
    const session = new Session(this.limit);
    this.byTask.set(task.id, session);
    const view = {
      user: (text: string) => session.user(text),
      apply: (e: AgentEmission) => void session.apply(e),
      resolved: (id: string, allow: boolean, by: 'user' | 'auto') => {
        const ev = session.events.find((x) => x.type === 'permission' && x.id === id);
        if (ev?.type === 'permission') Object.assign(ev, { outcome: allow ? 'allowed' : 'denied', by });
      },
      hasTool: (id: string) => session.events.some((x) => x.type === 'tool' && x.id === id),
      unresolved: () => session.events.filter((x) => x.type === 'permission' && !x.outcome).map((x) => x.id),
    };
    void backend.open(task, view, prompt).then(
      (restored) => {
        // 記録から戻した会話でターンの途中なら、エージェントはもう動いていないので、ひと区切りついたものとして見せる
        // （別のウィンドウが送ってまだ動いているなら、動いているまま見せる）
        if (restored && !session.finished && !backend.running(task.id)) session.finished = 'done';
      },
      (e) => void session.apply({ type: 'error', text: `会話の履歴を読み込めません: ${e instanceof Error ? e.message : String(e)}` }),
    );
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

  /**
   * セッションを開く。core に会話の記録があれば、それを当て直してタイムラインを作り直し、エージェントは続きとして始める
   * （最初の指示への返事は流し直さず、送った発言にだけ答える。ACP の `session/load` に当たる。本物は P5）。
   * 記録がなければエージェントを最初から動かす。どちらも、出力・発言・承認への答えを記録していく。
   */
  private open(key: string, task: Task, agentTask: Task, prompt: string | null) {
    if (this.byTask.has(key)) return;
    const session = new Session(this.limit);
    this.byTask.set(key, session);
    void this.ports.core
      .run('session.events', { session: key })
      .then((rows) => {
        // サイドチャットは、送った発言からを出す（前の版が記録した説明文を出さない）
        const log = key.startsWith('side:') ? fromFirstUser(rows as LogRow[]) : (rows as LogRow[]);
        if (log.length) {
          this.restore(session, log);
          this.begin(key, session, task, agentTask, null, true);
        } else this.begin(key, session, task, agentTask, prompt);
      })
      // 記録を読めなくても、会話は始める（記録できないだけ）
      .catch(() => this.begin(key, session, task, agentTask, prompt));
  }

  private restore(session: Session, rows: LogRow[]) {
    replay(rows, {
      user: (text) => session.user(text),
      apply: (e) => void session.apply(e),
      resolved: (id, allow, by) => {
        const ev = session.events.find((x) => x.type === 'permission' && x.id === id);
        if (ev?.type === 'permission') Object.assign(ev, { outcome: allow ? 'allowed' : 'denied', by });
      },
    });
    // 記録の途中で止まった会話（台本の途中でアプリを閉じた）は、続きの台本は流れないので、ひと区切りついたものとして見せる
    if (!session.finished) session.finished = 'done';
  }

  private begin(key: string, session: Session, task: Task, agentTask: Task, prompt: string | null, resume = false) {
    if (prompt) {
      session.user(prompt);
      this.recorder.record(key, 'user', { text: prompt });
    }
    const agent = this.ports.agent.start(agentTask, (emission) => {
      this.recorder.record(key, 'emit', emission);
      const ev = session.apply(emission);
      if (ev?.type !== 'permission') return;
      void this.ports.approval.decide(configContextOf(task), ev.request).then(
        (decision) => {
          ev.decision = decision;
          if (decision.action !== 'ask') this.resolve(key, ev.id, decision.action === 'allow', 'auto');
        },
        // 判定できなければ自動では答えず、人に回したままにする
        (e) => console.error('承認ルールで判定できないので、人に聞きます', e),
      );
    }, { resume });
    this.agents.set(key, agent);
  }

  get(taskId: string) {
    return this.byTask.get(taskId);
  }

  resolve(taskId: string, requestId: string, allow: boolean, by: 'user' | 'auto' = 'user') {
    const ev = this.get(taskId)?.events.find((e) => e.type === 'permission' && e.id === requestId);
    if (ev?.type !== 'permission' || ev.outcome) return;
    // バックエンドの会話は、答えだけ渡す（記録はバックエンドが書き、受け口から届く）
    if (this.backend?.answer(taskId, requestId, allow)) return;
    ev.outcome = allow ? 'allowed' : 'denied';
    ev.by = by;
    // 承認の履歴として、要求・判定・答えをまとめて残す（`session.events` の kind = resolve で読める）
    this.recorder.record(taskId, 'resolve', { requestId, allow, by, request: ev.request, decision: ev.decision });
    this.agents.get(taskId)?.respond(requestId, allow);
  }

  /** いちばん古い承認待ちに答える（キーバインド approval.allow / deny）。 */
  resolveOldest(taskId: string, allow: boolean) {
    const ev = this.get(taskId)?.events.find((e) => e.type === 'permission' && !e.outcome);
    if (ev) this.resolve(taskId, ev.id, allow);
  }

  /** 今のターンを止められるか（本物のエージェントとの会話で、応答中か承認待ちのとき。偽のエージェントの台本は止めない） */
  canCancel(taskId: string): boolean {
    const status = this.get(taskId)?.status;
    return this.isReal(taskId) && (status === 'running' || status === 'waiting');
  }

  /** 本物のエージェントとの会話か（launch の無いタスクは偽のエージェントの台本で動き、送っても誰にも届かない） */
  isReal(taskId: string): boolean {
    return !!this.backend?.has(taskId);
  }

  /** 今のターンを止める（ACP の session/cancel。止まると、エージェントがターンの終わりを返す） */
  cancel(taskId: string) {
    this.backend?.cancel(taskId);
  }

  /** 送る。送れたら true（バックエンドの会話は、エージェントを起こして渡せたか。失敗はタイムラインにも出る） */
  async send(taskId: string, text: string): Promise<boolean> {
    // バックエンドの会話は、発言の行もバックエンドが書き、受け口から届く
    if (this.backend?.has(taskId)) return this.backend.send(taskId, text);
    this.get(taskId)?.user(text);
    this.recorder.record(taskId, 'user', { text });
    const agent = this.agents.get(taskId);
    agent?.send(text);
    return !!agent;
  }
}
