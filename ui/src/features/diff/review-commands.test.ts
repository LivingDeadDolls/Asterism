import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { AppContext } from '../../app/context';
import { registerReviewCommands } from './review-commands.ts';

test('ターミナルのエージェントが承認を待っていれば、メモを送らずに残す', async () => {
  let run: ((a: Record<string, unknown>) => Promise<void>) | undefined;
  const writes: unknown[] = [];
  let cleared = false;
  const ui = { notice: '' };
  const app = {
    commands: { register: (c: { run: typeof run }) => ((run = c.run), () => {}) },
    tasks: { activeId: 't1' },
    reviewNotes: {
      list: () => [{ id: 'n1', path: 'a.ts', side: 'new', line: 1, excerpt: 'x', text: '直す' }],
      remove: async () => void (cleared = true),
    },
    ports: {
      core: {
        run: async (id: string, args: unknown) => {
          if (id === 'terminal.list') return [{ id: 'term', task: 't1', foreground: 'claude', agent: { state: 'waiting' } }];
          writes.push(args);
        },
      },
    },
    sessions: { get: () => undefined, isReal: () => false },
    ui,
  } as unknown as AppContext;
  registerReviewCommands(app);
  await run!({});
  assert.deepEqual(writes, [], '貼り付けも Enter も送らない');
  assert.ok(!cleared, 'メモは消さない');
  assert.match(ui.notice, /承認を待っている/);
});

const appWith = (agentPrompt: (args: unknown) => unknown) => {
  let run: ((a: Record<string, unknown>) => Promise<void>) | undefined;
  const calls: [string, unknown][] = [];
  const state = { cleared: false };
  const ui = { notice: '' };
  const app = {
    commands: { register: (c: { run: typeof run }) => ((run = c.run), () => {}) },
    tasks: { activeId: 't1' },
    reviewNotes: {
      list: () => [{ id: 'n1', path: 'a.ts', side: 'new', line: 1, excerpt: 'x', text: '直す' }],
      remove: async () => void (state.cleared = true),
    },
    ports: {
      core: {
        run: async (id: string, args: unknown) => {
          if (id === 'terminal.list') return [{ id: 'term', task: 't1', foreground: 'claude', agent: { state: 'idle' } }];
          calls.push([id, args]);
          if (id === 'agent.prompt') return agentPrompt(args);
        },
      },
    },
    sessions: { get: () => undefined, isReal: () => false },
    ui,
  } as unknown as AppContext;
  registerReviewCommands(app);
  return { send: () => run!({}), calls, state, ui };
};

test('ターミナルのエージェントへは、前面を確かめる agent.prompt で送る（terminal.write で直接打ち込まない）', async () => {
  const { send, calls, state } = appWith(() => ({ turn: 0 }));
  await send();
  assert.deepEqual(calls.map(([id]) => id), ['agent.prompt']);
  assert.equal((calls[0][1] as { terminal: string }).terminal, 'term');
  assert.ok(state.cleared);
});

test('agent.prompt に断られたら（前面がエージェントでない）、メモを残して理由を出す', async () => {
  const { send, state, ui } = appWith(() => {
    throw new Error('ターミナル term の前面ではエージェントではなく vim が動いています。送信していません');
  });
  await send();
  assert.ok(!state.cleared, 'メモは消さない');
  assert.match(ui.notice, /vim が動いています/);
  assert.match(ui.notice, /メモは残っています/);
});

/** ターミナルの一覧とチャットを選べる app。send で review.sendNotes を流す */
const appOf = (terminals: unknown[], chat: { real: boolean }) => {
  let run: ((a: Record<string, unknown>) => Promise<void>) | undefined;
  const calls: [string, unknown][] = [];
  const state = { removed: null as string[] | null, chatSent: 0 };
  const ui = { notice: '' };
  const app = {
    commands: { register: (c: { run: typeof run }) => ((run = c.run), () => {}) },
    tasks: { activeId: 't1' },
    reviewNotes: {
      list: () => [{ id: 'n1', path: 'a.ts', side: 'new', line: 1, excerpt: 'x', text: '直す' }],
      remove: async (_task: string, ids: string[]) => void (state.removed = ids),
    },
    ports: {
      core: {
        run: async (id: string, args: unknown) => {
          if (id === 'terminal.list') return terminals;
          calls.push([id, args]);
        },
      },
    },
    // 偽のエージェントのセッションも get では返り、送れば true になる
    sessions: { get: () => ({}), isReal: () => chat.real, send: async () => (state.chatSent++, true) },
    ui,
  } as unknown as AppContext;
  registerReviewCommands(app);
  return { send: () => run!({}), calls, state, ui };
};

test('ターミナルのエージェントが複数（調査のエージェントと実装のエージェント）なら、どちらにも送らずメモを残す', async () => {
  const { send, calls, state, ui } = appOf(
    [
      { id: 't10', task: 't1', panel: 'terminal', foreground: 'claude', agent: { state: 'idle' } },
      { id: 't2', task: 't1', panel: 'agent-1-w', foreground: 'claude', agent: { state: 'idle' } },
    ],
    { real: false },
  );
  await send();
  assert.deepEqual(calls, [], '先に見つかった調査のエージェントに送らない');
  assert.equal(state.removed, null, 'メモは消さない');
  assert.match(ui.notice, /送り先を決められない/);
});

test('終わったターミナルは送り先の候補に数えない', async () => {
  const { send, calls, state } = appOf(
    [
      { id: 't2', task: 't1', panel: 'terminal', foreground: 'claude', exited: true, agent: { state: 'idle' } },
      { id: 't3', task: 't1', panel: 'agent-1-w', foreground: 'claude', agent: { state: 'idle' } },
    ],
    { real: false },
  );
  await send();
  assert.deepEqual(calls.map(([id, a]) => [id, (a as { terminal: string }).terminal]), [['agent.prompt', 't3']]);
  assert.deepEqual(state.removed, ['n1']);
});

test('本物のエージェントがいない（偽のエージェントのチャットしかない）なら、チャットに送らずクリップボードに写し、メモを残す', async () => {
  const copied: string[] = [];
  Object.defineProperty(globalThis, 'navigator', { value: { clipboard: { writeText: async (t: string) => void copied.push(t) } }, configurable: true });
  const { send, state, ui } = appOf([], { real: false });
  await send();
  assert.equal(state.chatSent, 0, '偽のエージェントに送って成功扱いにしない');
  assert.equal(state.removed, null, 'メモは消さない');
  assert.equal(copied.length, 1);
  assert.match(ui.notice, /クリップボード/);
});

test('本物のエージェントとのチャットには送り、送った分のメモだけを消す', async () => {
  const { send, state } = appOf([], { real: true });
  await send();
  assert.equal(state.chatSent, 1);
  assert.deepEqual(state.removed, ['n1']);
});
