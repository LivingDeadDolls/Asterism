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
      set: async () => void (cleared = true),
    },
    ports: {
      core: {
        run: async (id: string, args: unknown) => {
          if (id === 'terminal.list') return [{ id: 'term', task: 't1', foreground: 'claude', agent: { state: 'waiting' } }];
          writes.push(args);
        },
      },
    },
    sessions: { get: () => undefined },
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
      set: async () => void (state.cleared = true),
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
    sessions: { get: () => undefined },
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
