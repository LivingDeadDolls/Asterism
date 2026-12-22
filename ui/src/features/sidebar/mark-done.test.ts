import assert from 'node:assert/strict';
import { test } from 'node:test';
import { markDoneAndAdvance, nextOpenTask } from './mark-done.ts';

test('次の未対応のタスクは、後ろ → 前（近い順）の順に探し、無ければ null', () => {
  const open = (id: string) => id !== 'done';
  assert.equal(nextOpenTask(['a', 'b', 'c'], 'b', open), 'c');
  assert.equal(nextOpenTask(['a', 'b', 'done'], 'b', open), 'a');
  assert.equal(nextOpenTask(['a', 'x', 'b', 'done'], 'b', open), 'x', '前は近いものから');
  assert.equal(nextOpenTask(['b', 'done'], 'b', open), null);
  assert.equal(nextOpenTask(['a'], 'gone', open), null);
});

/**
 * サイドバーは、プロジェクトを ui.sortRepos の順に並べ、その中にタスクを並べる。core のタスクの並び（list）とは別の順になる。
 * setDone は対応済みにする core のコマンド（during で、終わる前に起きることを差し込む）
 */
function setup(opts: { active?: string | null; taskWindow?: boolean; detached?: string[]; done?: string[]; during?: (s: typeof tasks) => void } = {}) {
  const list = [
    { id: 'web/a', repo: 'web' },
    { id: 'api/b', repo: 'api' },
    { id: 'web/c', repo: 'web' },
    { id: 'api/d', repo: 'api' },
  ];
  const doneIds = [...(opts.done ?? [])];
  const tasks = {
    activeId: opts.active === undefined ? 'web/c' : opts.active,
    repos: [{ name: 'web' }, { name: 'api' }],
    tasksOf: (repo: string) => list.filter((t) => t.repo === repo),
    byId: (id: string) => list.find((t) => t.id === id),
    isDone: (id: string) => doneIds.includes(id),
    setDone: async (id: string) => {
      opts.during?.(tasks);
      doneIds.push(id);
    },
  };
  // プロジェクトの並びは api → web（サイドバーの順は api/b, api/d, web/a, web/c）
  const ui = { taskWindow: !!opts.taskWindow, sortRepos: <T>(g: [string, T][]) => [...g].sort((x, y) => Number(x[0] !== 'api') - Number(y[0] !== 'api')) };
  const windows = { isDetached: (id: string) => (opts.detached ?? []).includes(id) };
  return { app: { tasks, ui, windows } as unknown as Parameters<typeof markDoneAndAdvance>[0], tasks };
}

test('開いているタスクを対応済みにしたら、サイドバーの順で次の未対応のタスクへ移る', async () => {
  const s = setup({ active: 'api/b' });
  await markDoneAndAdvance(s.app, 'api/b');
  assert.equal(s.tasks.activeId, 'api/d', 'core の並び（web/c）ではなく、サイドバーの次');
});

test('次が無ければ前の未対応のタスク、それも無ければ何も開かない', async () => {
  const last = setup({ active: 'web/c' });
  await markDoneAndAdvance(last.app, 'web/c');
  assert.equal(last.tasks.activeId, 'web/a');
  const only = setup({ active: 'web/c', done: ['api/b', 'api/d', 'web/a'] });
  await markDoneAndAdvance(only.app, 'web/c');
  assert.equal(only.tasks.activeId, null);
});

test('対応済みのタスクと、別ウィンドウに出しているタスクには移らない', async () => {
  const s = setup({ active: 'api/b', done: ['api/d'], detached: ['web/a'] });
  await markDoneAndAdvance(s.app, 'api/b');
  assert.equal(s.tasks.activeId, 'web/c');
});

test('開いていないタスクを対応済みにしても、開いているタスクは変えない', async () => {
  const s = setup({ active: 'web/a' });
  await markDoneAndAdvance(s.app, 'api/b');
  assert.equal(s.tasks.activeId, 'web/a');
});

test('対応済みにする処理を待つ間に利用者がほかのタスクへ移ったら、その操作を優先する', async () => {
  const s = setup({ active: 'api/b', during: (t) => (t.activeId = 'web/a') });
  await markDoneAndAdvance(s.app, 'api/b');
  assert.equal(s.tasks.activeId, 'web/a');
});

test('タスク専用のウィンドウでは移らない', async () => {
  const s = setup({ active: 'api/b', taskWindow: true });
  await markDoneAndAdvance(s.app, 'api/b');
  assert.equal(s.tasks.activeId, 'api/b');
});
