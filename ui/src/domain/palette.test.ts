import assert from 'node:assert/strict';
import test from 'node:test';
import type { CommandInfo } from './command.ts';
import { exactMatch, matchesQuery, paletteEntries } from './palette.ts';

const cmds: CommandInfo[] = [
  { id: 'settings.open', title: '設定を開く', args: { type: 'object', properties: { category: { type: 'string' } } } },
  { id: 'task.seed', title: '載せる', hidden: true },
  { id: 'approval.allow', title: '許可', when: 'approvalPending' },
  { id: 'task.reopen', title: '取り消す', args: { type: 'object', properties: { task: { type: 'string' } }, required: ['task'] } },
  { id: 'layout.apply', title: '配置', args: { type: 'object', properties: { name: { type: 'string' } }, required: ['name'] } },
  {
    id: 'rightPanel.show',
    title: '右パネル',
    args: { type: 'object', properties: { view: { oneOf: [{ const: 'scm', title: 'ソース管理' }, { const: 'explorer', title: 'エクスプローラー' }] } }, required: ['view'] },
  },
];
const bindings = [
  { key: 'cmd+,', command: 'settings.open' },
  { key: 'cmd+k cmd+s', command: 'settings.open', args: { category: 'keybindings' } },
];

test('出す行: hidden と when が成り立たないもの、埋まらない必須の引数を持つものは出さない', () => {
  const rows = paletteEntries(cmds, {}, { hasActiveTask: false, bindings });
  assert.deepEqual(rows.map((r) => r.key).sort(), ['rightPanel.show:explorer', 'rightPanel.show:scm', 'settings.open']);
});

test('task は今のタスクで埋まり、選べる値は値ごとの行になり、割り当てたキーを出す', () => {
  const rows = paletteEntries(cmds, { approvalPending: true }, { hasActiveTask: true, bindings });
  const byKey = Object.fromEntries(rows.map((r) => [r.key, r]));
  assert.ok(byKey['approval.allow'] && byKey['task.reopen']);
  assert.deepEqual(byKey['rightPanel.show:scm'], { key: 'rightPanel.show:scm', id: 'rightPanel.show', title: '右パネル: ソース管理', args: { view: 'scm' }, keys: undefined });
  assert.equal(byKey['settings.open'].keys, 'cmd+,', '引数の違う割り当て（cmd+k cmd+s）は出さない');
});

test('任意の引数で値が決まっているものが 1 つなら、値ごとの行も出す', () => {
  const terminal: CommandInfo = {
    id: 'terminal.new',
    title: '新しいターミナル',
    args: { type: 'object', properties: { profile: { type: 'string' }, direction: { oneOf: [{ const: 'right', title: '右に分割' }, { const: 'below', title: '下に分割' }] } } },
  };
  const rows = paletteEntries([terminal], {}, { hasActiveTask: true, bindings: [] });
  const got = rows.map((r) => JSON.stringify([r.title, r.args])).sort();
  const want = [
    ['新しいターミナル', {}],
    ['新しいターミナル: 下に分割', { direction: 'below' }],
    ['新しいターミナル: 右に分割', { direction: 'right' }],
  ].map((x) => JSON.stringify(x)).sort();
  assert.deepEqual(got, want);
});

test('実行時に決まる選べる値（argChoices）で、必須・任意の引数の行を作る', () => {
  const cmds: CommandInfo[] = [
    {
      id: 'tab.focus',
      title: 'タブに切り替える',
      args: { type: 'object', properties: { panel: { type: 'string' } }, required: ['panel'] },
      argChoices: { panel: () => [{ value: 'chat', title: 'Chat' }, { value: 'terminal-2', title: 'zsh 2' }] },
    },
    {
      id: 'terminal.new',
      title: '新しいターミナル',
      args: { type: 'object', properties: { profile: { type: 'string' } } },
      argChoices: { profile: () => [{ value: 'zsh', title: 'zsh' }] },
    },
  ];
  const rows = paletteEntries(cmds, {}, { hasActiveTask: true, bindings: [] });
  assert.deepEqual(rows.map((r) => [r.key, r.args]).sort(), [
    ['tab.focus:chat', { panel: 'chat' }],
    ['tab.focus:terminal-2', { panel: 'terminal-2' }],
    ['terminal.new', {}],
    ['terminal.new:profile=zsh', { profile: 'zsh' }],
  ]);
});

test('絞り込み: 空白で区切った語がすべて含まれる', () => {
  assert.equal(matchesQuery('右 ソース', '右パネル: ソース管理', 'rightPanel.show'), true);
  assert.equal(matchesQuery('RIGHTPANEL', '右パネル', 'rightPanel.show'), true);
  assert.equal(matchesQuery('右 diff', '右パネル: ソース管理'), false);
  assert.equal(matchesQuery('', 'なんでも'), true);
});

test('名前か ID がそのまま同じものを見分ける（前方一致は同じとしない）', () => {
  assert.equal(exactMatch('settings.open', '設定を開く', 'settings.open'), true);
  assert.equal(exactMatch(' Settings.Open ', 'x', 'settings.open'), true);
  assert.equal(exactMatch('settings.open', '設定ファイル', 'settings.openFile'), false);
  assert.equal(exactMatch('', 'a', undefined), false);
});
