import assert from 'node:assert/strict';
import test from 'node:test';
import type { CommandInfo } from './command.ts';
import { menuRows } from './menu.ts';

const cmds: CommandInfo[] = [
  { id: 'task.reopen', title: '取り消す', when: 'taskDone', args: { type: 'object', properties: { task: { type: 'string' } } } },
  { id: 'task.confirmDone', title: '対応済み', when: '!taskDone', args: { type: 'object', properties: { task: { type: 'string' } } } },
  { id: 'settings.open', title: '設定', args: { type: 'object', properties: { category: { type: 'string' } } } },
  {
    id: 'terminal.new',
    title: 'ターミナル',
    args: { type: 'object', properties: { group: { type: 'string' }, profile: { type: 'string' } } },
    argChoices: { profile: () => [{ value: 'zsh', title: 'zsh', detail: '既定' }, { value: 'tmux', title: 'tmux' }] },
  },
];
const find = (id: string) => cmds.find((c) => c.id === id);

test('行の when で出すかを、コマンドの when で押せるかを決める', () => {
  const rows = menuRows(
    [
      { command: 'task.confirmDone', when: '!taskDone' },
      { command: 'task.reopen', when: 'taskDone' },
      { command: 'task.reopen', label: 'いつも出す' },
    ],
    find,
    { taskDone: false },
    { task: 't1' },
  );
  assert.deepEqual(rows, [
    { label: '対応済み', icon: undefined, id: 'task.confirmDone', args: { task: 't1' }, disabled: false },
    { label: 'いつも出す', icon: undefined, id: 'task.reopen', args: { task: 't1' }, disabled: true },
  ]);
});

test('fill はその引数を持つコマンドにだけ入り、行の args が勝つ', () => {
  const rows = menuRows([{ command: 'settings.open', args: { category: 'terminal' } }, { command: 'terminal.new', args: { group: 'g2' } }], find, {}, { task: 't1', group: 'g1' });
  assert.deepEqual(
    rows.map((r) => r !== 'separator' && r.args),
    [{ category: 'terminal' }, { group: 'g2' }],
  );
});

test('expand は選べる値ごとの行（行のアイコンと値の補足付き）になり、値が無ければ行ごと出さない', () => {
  const [row] = menuRows([{ command: 'terminal.new', icon: 'terminal', expand: 'profile' }, { command: 'settings.open', expand: 'category' }], find, {}, { group: 'g1' });
  assert.ok(row !== 'separator' && row.submenu);
  assert.deepEqual(
    row.submenu.map((r) => r !== 'separator' && r.args),
    [
      { group: 'g1', profile: 'zsh' },
      { group: 'g1', profile: 'tmux' },
    ],
  );
  assert.deepEqual(
    row.submenu.map((r) => r !== 'separator' && [r.icon, r.detail]),
    [
      ['terminal', '既定'],
      ['terminal', undefined],
    ],
  );
  assert.equal(menuRows([{ command: 'settings.open', expand: 'category' }], find, {}).length, 0);
});

test('知らないコマンドは押せない形で出し、余分な区切り線は落とす', () => {
  const rows = menuRows([{ command: '-' }, { command: 'nope.cmd' }, { command: '-' }, { command: '-' }, { command: 'settings.open' }, { command: '-' }], find, {});
  assert.deepEqual(
    rows.map((r) => (r === 'separator' ? '-' : `${r.label}:${r.disabled}`)),
    ['nope.cmd:true', '-', '設定:false'],
  );
});
