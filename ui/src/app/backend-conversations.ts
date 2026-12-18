import { applyRow, type ConversationTarget } from '../domain/conversation-rows.ts';
import type { Task } from '../domain/task.ts';
import type { AgentLaunchSpec, ConversationMessage, ConversationPort } from '../ports/ConversationPort.ts';

/** 写す先（Session のうち使うところ）。 */
export interface BackendView extends ConversationTarget {
  /** 答えの付いていない承認待ちの番号 */
  unresolved(): string[];
}

interface Entry {
  task: Task;
  view: BackendView;
  /** 当てた行の seq の最大（受け口と `session.events` で重ならないように） */
  seen: number;
  /** 流れてきた塊を表示中の種類（後から来る同じ内容の行は当てない） */
  live: Set<string>;
  /** 記録を読み終わるまでにためた受け口のもの */
  queue: ConversationMessage[] | null;
}

/**
 * バックエンドの会話を画面のタイムラインに写す（記録の書き手はバックエンドだけ。画面は判定も記録もしない）。
 * - 開くとき: 受け口を付けてから記録を読み、読み終わってからためたものを当てる（読む間に書かれた行を落とさない）
 * - 記録が空のときだけ、最初の指示を送る（起動し直したら送り直さない。エージェントは次の送信のときに起こす）
 * - 答えの付いていない古い承認待ち（エージェントを止めた・起動し直した後）は、取り消しとして見せる
 */
export class BackendConversations {
  private readonly port: ConversationPort;
  private readonly agentSpec: (task: Task) => Promise<AgentLaunchSpec | null>;
  private readonly entries = new Map<string, Entry>();
  private attached: Promise<() => void> | null = null;
  /** 受け口に届いた会話ごとの「ターンの途中か」（開く前の会話の分も覚える。付けたときに全部の会話の分が届く） */
  private readonly runningBySession = new Map<string, boolean>();

  constructor(port: ConversationPort, agentSpec: (task: Task) => Promise<AgentLaunchSpec | null>) {
    this.port = port;
    this.agentSpec = agentSpec;
  }

  /** 開いている会話のタスクを差し替える（起動の条件が変わったとき。次に起こすときは、この新しいタスクの作業フォルダで起こす） */
  retarget(task: Task) {
    const entry = this.entries.get(task.id);
    if (entry) entry.task = task;
  }

  has(session: string): boolean {
    return this.entries.has(session);
  }

  /** 記録から戻したら true */
  async open(task: Task, view: BackendView, prompt: string | null): Promise<boolean> {
    const entry: Entry = { task, view, seen: 0, live: new Set(), queue: [] };
    this.entries.set(task.id, entry);
    let rows: Awaited<ReturnType<ConversationPort['events']>>;
    try {
      // 付けられなかったら次に開くときに付け直す（失敗を覚えると、どの会話も開けなくなる）
      this.attached ??= this.port.attach((m) => this.route(m)).catch((e) => {
        this.attached = null;
        throw e;
      });
      await this.attached;
      const [read, pending] = await Promise.all([this.port.events(task.id), this.port.pending(task.id).catch(() => [] as number[])]);
      rows = read;
      for (const row of rows) {
        applyRow(row, view, task.agent);
        entry.seen = Math.max(entry.seen, row.seq ?? 0);
      }
      for (const id of view.unresolved()) {
        if (id.startsWith('b') && !pending.includes(Number(id.slice(1)))) view.resolved(id, false, 'auto');
      }
    } finally {
      // 記録を読めなくても、ためたものを当てて受け口からの行を写し始める（ためたままだと、この後の会話が何も写らない）
      const queued = entry.queue ?? [];
      entry.queue = null;
      queued.forEach((m) => this.route(m));
    }
    if (!rows.length && prompt) await this.send(task.id, prompt);
    return rows.length > 0;
  }

  /** バックエンドでエージェントがターンの途中か（別のウィンドウが送った会話を開いたときに、止めるボタンを出すため） */
  running(session: string): boolean {
    return this.runningBySession.get(session) ?? false;
  }

  private route(m: ConversationMessage) {
    if (m.type === 'status') this.runningBySession.set(m.session, m.running);
    const entry = this.entries.get(m.session);
    if (!entry) return;
    if (entry.queue) return void entry.queue.push(m);
    if (m.type === 'row') {
      if (m.seq <= entry.seen) return;
      entry.seen = m.seq;
      if ((m.kind === 'agent' || m.kind === 'thought') && entry.live.delete(m.kind)) return;
      applyRow(m, entry.view, entry.task.agent);
    } else if (m.type === 'chunk') {
      entry.view.apply({ type: m.kind === 'agent' ? 'message_chunk' : 'thought_chunk', text: m.text });
      entry.live.add(m.kind);
    }
  }

  /** 送る（動いていなければエージェントを起こしてから）。発言の行はバックエンドが書き、受け口から届く。送れたら true（失敗はタイムラインにも出す） */
  async send(session: string, text: string): Promise<boolean> {
    const entry = this.entries.get(session);
    if (!entry) return false;
    try {
      let task = entry.task;
      let spec = await this.agentSpec(task);
      // 設定を読む間にタスクが移った（ワークツリーを作った）なら、移った先の設定で読み直す（古い作業フォルダで起こさない）
      while (entry.task !== task) spec = await this.agentSpec((task = entry.task));
      if (!spec) {
        entry.view.apply({ type: 'error', text: `エージェント ${task.agent} の設定（agents.profiles）がありません` });
        return false;
      }
      const { skippedEnv } = await this.port.start(task, spec);
      if (skippedEnv.length) console.warn(`キーチェーンの値は渡していません: ${skippedEnv.join(', ')}`);
      await this.port.send(session, text);
      return true;
    } catch (e) {
      entry.view.apply({ type: 'error', text: e instanceof Error ? e.message : String(e) });
      return false;
    }
  }

  /** 今のターンを止める。このクラスの会話でなければ false（失敗はタイムラインに出す） */
  cancel(session: string): boolean {
    const entry = this.entries.get(session);
    if (!entry) return false;
    void this.port.cancel(session).catch((e) => entry.view.apply({ type: 'error', text: e instanceof Error ? e.message : String(e) }));
    return true;
  }

  /** 人が答える。このクラスの会話の要求（番号が b で始まる）でなければ false */
  answer(session: string, requestId: string, allow: boolean): boolean {
    const entry = this.entries.get(session);
    if (!entry || !requestId.startsWith('b')) return false;
    void this.port.answer(Number(requestId.slice(1)), allow).catch((e) => entry.view.apply({ type: 'error', text: String(e) }));
    return true;
  }

  async dispose(): Promise<void> {
    (await this.attached)?.();
  }
}
