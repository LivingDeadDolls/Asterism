import assert from 'node:assert/strict';
import test from 'node:test';
import type { ConversationRow } from '../domain/conversation-rows.ts';
import type { AgentEmission } from '../domain/session-event.ts';
import type { Task } from '../domain/task.ts';
import type { ConversationMessage, ConversationPort } from '../ports/ConversationPort.ts';
import { BackendConversations, type BackendView } from './backend-conversations.ts';

const task: Task = { id: 'web/a', repo: { name: 'web', root: '/r', git: true }, slug: 'a', title: 'A', agent: 'claude' };
const spec = { program: '/bin/fake', args: [], env: {}, mcpServers: [] };

/** バックエンドの代わり: 送ると、行と塊を受け口に流す */
function fakePort(rows: ConversationRow[], pending: number[] = []) {
  let emit: (m: ConversationMessage) => void = () => {};
  const calls: string[] = [];
  let seq = rows.reduce((n, r) => Math.max(n, r.seq ?? 0), 0);
  const port: ConversationPort = {
    attach: async (on) => {
      emit = on;
      return () => calls.push('detach');
    },
    events: async () => rows,
    pending: async () => pending,
    start: async () => {
      calls.push('start');
      return { started: true, skippedEnv: [] };
    },
    send: async (session, text) => {
      calls.push(`send ${text}`);
      emit({ type: 'row', session, seq: ++seq, kind: 'user', entry: { text } });
      emit({ type: 'chunk', session, kind: 'agent', text: '受け' });
      emit({ type: 'chunk', session, kind: 'agent', text: '取り' });
      emit({ type: 'row', session, seq: ++seq, kind: 'agent', entry: { text: '受け取り' } });
      emit({ type: 'row', session, seq: ++seq, kind: 'turn', entry: { stopReason: 'end_turn' } });
    },
    answer: async (id, allow) => void calls.push(`answer ${id} ${allow}`),
    stop: async () => void calls.push('stop'),
    cancel: async (s) => void calls.push(`cancel ${s}`),
  };
  return { port, calls, emit: (m: ConversationMessage) => emit(m) };
}

function fakeView() {
  const out: string[] = [];
  const outcomes = new Map<string, string>();
  const tools = new Set<string>();
  const view: BackendView = {
    user: (t) => out.push(`user ${t}`),
    apply: (e: AgentEmission) => {
      if (e.type === 'permission') outcomes.set(e.requestId, '');
      if (e.type === 'tool_start') tools.add(e.toolId);
      out.push(e.type === 'message_chunk' ? `message ${e.text}` : e.type === 'permission' ? `permission ${e.requestId}` : e.type);
    },
    resolved: (id, allow, by) => {
      outcomes.set(id, `${allow} ${by}`);
      out.push(`resolved ${id} ${allow} ${by}`);
    },
    hasTool: (id) => tools.has(id),
    unresolved: () => [...outcomes].filter(([, v]) => !v).map(([k]) => k),
  };
  return { view, out };
}

test('記録が空なら最初の指示を送り、流れてきた塊を出して、同じ内容の行は重ねない', async () => {
  const { port, calls } = fakePort([]);
  const { view, out } = fakeView();
  const b = new BackendConversations(port, async () => spec);
  await b.open(task, view, 'やって');
  assert.deepEqual(calls, ['start', 'send やって']);
  assert.deepEqual(out, ['user やって', 'message 受け', 'message 取り', 'turn_end']);
});

test('記録があれば送り直さず、エージェントも起こさない。古い承認待ちは取り消しとして見せる', async () => {
  const rows: ConversationRow[] = [
    { seq: 1, kind: 'user', entry: { text: 'やって' } },
    { seq: 2, kind: 'permission', entry: { id: 7, request: { kind: 'execute', rawInput: { command: 'npm test' } } } },
    { seq: 3, kind: 'permission', entry: { id: 8, request: { kind: 'execute', rawInput: { command: 'ls' } } } },
  ];
  const { port, calls } = fakePort(rows, [8]); // 8 はまだ答えを待っている（バックエンドで動いている）
  const { view, out } = fakeView();
  const b = new BackendConversations(port, async () => spec);
  await b.open(task, view, 'やって');
  assert.deepEqual(calls, [], '起動し直しても送らない・起こさない');
  assert.deepEqual(out, ['user やって', 'permission b7', 'permission b8', 'resolved b7 false auto']);
  assert.equal(b.answer('web/a', 'b8', true), true);
  assert.equal(b.answer('web/a', 'p3', true), false, '前の作りの要求は、このクラスでは答えない');
  await new Promise((r) => setTimeout(r, 0));
  assert.deepEqual(calls, ['answer 8 true']);
});

test('記録を読む間に届いた行は、読み終わってから当て、記録と重なるものは落とす', async () => {
  const rows: ConversationRow[] = [{ seq: 1, kind: 'user', entry: { text: 'a' } }];
  const { port, emit } = fakePort(rows);
  const slowEvents = port.events;
  port.events = async (s) => {
    // 読んでいる途中に、記録に入っている行（seq 1）と新しい行（seq 2）が届く
    emit({ type: 'row', session: s, seq: 1, kind: 'user', entry: { text: 'a' } });
    emit({ type: 'row', session: s, seq: 2, kind: 'agent', entry: { text: 'b' } });
    return slowEvents(s);
  };
  const { view, out } = fakeView();
  await new BackendConversations(port, async () => spec).open(task, view, null);
  assert.deepEqual(out, ['user a', 'message b']);
});

test('エージェントの設定が無い・送れないときは、タイムラインにエラーを出す', async () => {
  const { port } = fakePort([]);
  port.send = async () => {
    throw new Error('会話 web/a はターンの途中です');
  };
  const { view, out } = fakeView();
  const b = new BackendConversations(port, async () => null);
  await b.open(task, view, 'やって');
  assert.deepEqual(out, ['error']);
  const b2 = new BackendConversations(port, async () => spec);
  const v2 = fakeView();
  await b2.open(task, v2.view, 'やって');
  assert.deepEqual(v2.out, ['error']);
});

test('起動するエージェントの設定は、送るタスクごとに読む（開いているタスクの設定ではない）', async () => {
  const { port } = fakePort([]);
  const asked: string[] = [];
  const b = new BackendConversations(port, async (t) => (asked.push(t.id), spec));
  await b.open(task, fakeView().view, 'やって');
  assert.deepEqual(asked, ['web/a']);
});

test('タスクを差し替えたら、次に起こすときは新しいタスク（ワークツリーに移した後）で起こす', async () => {
  const { port } = fakePort([{ seq: 1, kind: 'user', entry: { text: 'a' } }]);
  const used: (boolean | undefined)[] = [];
  const b = new BackendConversations(port, async (t) => (used.push(t.launch?.deferred), spec));
  const researching = { ...task, launch: { ...task.launch!, deferred: true } };
  await b.open(researching, fakeView().view, null);
  b.retarget({ ...task, launch: { ...task.launch!, deferred: false } });
  await b.send('web/a', '続けて');
  assert.deepEqual(used, [false]);
});

test('止めるのは、このクラスで開いた会話だけ', async () => {
  const { port, calls } = fakePort([{ seq: 1, kind: 'user', entry: { text: 'a' } }]);
  const b = new BackendConversations(port, async () => spec);
  assert.equal(b.cancel('web/a'), false, '開く前');
  await b.open(task, fakeView().view, null);
  assert.equal(b.cancel('web/a'), true);
  await new Promise((r) => setTimeout(r, 0));
  assert.deepEqual(calls, ['cancel web/a']);
});

test('付けたときに届いた「ターンの途中」を覚え、開く前の会話の分も答える', async () => {
  const { port } = fakePort([{ seq: 1, kind: 'user', entry: { text: 'a' } }]);
  const attach = port.attach;
  port.attach = async (on) => {
    on({ type: 'status', session: 'web/a', running: true, exited: false });
    on({ type: 'status', session: 'web/b', running: false, exited: false });
    return attach(on);
  };
  const b = new BackendConversations(port, async () => spec);
  assert.equal(b.running('web/a'), false, '付ける前');
  await b.open(task, fakeView().view, null);
  assert.equal(b.running('web/a'), true);
  assert.equal(b.running('web/b'), false);
  assert.equal(b.running('web/c'), false, '知らない会話');
});

test('記録を読めなくても、この後に受け口から届いた行は写す', async () => {
  const { port, emit } = fakePort([]);
  port.events = async () => Promise.reject(new Error('読めない'));
  const { view, out } = fakeView();
  const b = new BackendConversations(port, async () => spec);
  await assert.rejects(b.open(task, view, 'やって'), /読めない/);
  emit({ type: 'row', session: 'web/a', seq: 1, kind: 'user', entry: { text: '別の窓から' } });
  assert.deepEqual(out, ['user 別の窓から']);
});

test('設定を読む間にタスクが移ったら、移った先のタスクで起こす', async () => {
  const { port } = fakePort([]);
  const started: string[] = [];
  port.start = async (t) => (started.push(t.repo.root), { started: true, skippedEnv: [] });
  const moved: Task = { ...task, repo: { ...task.repo, root: '/wt/a' } };
  let b: BackendConversations | null = null;
  b = new BackendConversations(port, async () => (b?.retarget(moved), spec));
  await b.open(task, fakeView().view, null);
  assert.equal(await b.send('web/a', 'やって'), true);
  assert.deepEqual(started, ['/wt/a']);
});
