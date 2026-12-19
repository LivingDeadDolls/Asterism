import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { MenuAction } from '../../components/Menu.svelte';
import { doneTasksMenu } from './done-tasks-menu.ts';

test('対応済みは新しい順（一覧の逆）に並び、押すと開き、右端で未対応に戻してから作り直す', async () => {
  const calls: string[] = [];
  const item = doneTasksMenu(
    [
      { id: 'p/old', title: '古い' },
      { id: 'p/new', title: '新しい' },
    ],
    (id) => calls.push(`open ${id}`),
    async (id) => void calls.push(`reopen ${id}`),
  );
  assert.equal(item.label, '対応済み (2)');
  assert.equal(item.disabled, false);
  const rows = item.submenu as MenuAction[];
  assert.deepEqual(rows.map((r) => r.label), ['新しい', '古い']);
  assert.ok(rows.every((r) => r.trailing?.always), '「未対応に戻す」はマウスを乗せなくても出す');
  rows[0].run?.();
  await new Promise<void>((done) => rows[1].trailing?.run(() => (calls.push('refresh'), done())));
  assert.deepEqual(calls, ['open p/new', 'reopen p/old', 'refresh']);
});

test('0 件なら押せない形で出し、横に開かない', () => {
  const item = doneTasksMenu([], () => {}, async () => {});
  assert.equal(item.label, '対応済み (0)');
  assert.equal(item.disabled, true);
  assert.equal(item.submenu, undefined);
});

test('開いている対応済みのタスクの行に印を付ける', () => {
  const item = doneTasksMenu(
    [
      { id: 'p/a', title: 'A' },
      { id: 'p/b', title: 'B' },
    ],
    () => {},
    async () => {},
    'p/a',
  );
  assert.deepEqual((item.submenu as MenuAction[]).map((r) => [r.label, r.checked]), [
    ['B', false],
    ['A', true],
  ]);
});
