import assert from 'node:assert/strict';
import { test } from 'node:test';
import type { CommandInfo } from '../../domain/command.ts';
import { bindingChoices, bindingTitle } from './binding-command.ts';

const commands: CommandInfo[] = [
  { id: 'panel.openChat', title: 'Chat を開く' },
  { id: 'task.markDone', title: 'タスクを対応済みにする', hidden: true },
  {
    id: 'right.show',
    title: '右パネルのビューを表示',
    args: { type: 'object', properties: { view: { type: 'string', enum: ['scm'] } } },
    argChoices: { view: () => [{ value: 'scm', title: 'ソース管理' }] },
  },
];
const get = (id: string) => commands.find((c) => c.id === id);

test('割り当ての行には、ID ではなくコマンドの名前を出す', () => {
  assert.equal(bindingTitle('panel.openChat', undefined, get), 'Chat を開く');
  assert.equal(bindingTitle('right.show', { view: 'scm' }, get), '右パネルのビューを表示: ソース管理');
  assert.equal(bindingTitle('right.show', { view: 'other' }, get), '右パネルのビューを表示');
  assert.equal(bindingTitle('-', undefined, get), '割り当てを解除');
  assert.equal(bindingTitle('user.test', undefined, get), 'user.test');
});

test('追加で選べるのはパレットに出るコマンドだけで、上書きで写したコマンドは残す', () => {
  assert.deepEqual(
    bindingChoices(commands, 'panel.openChat').map((c) => c.id),
    ['panel.openChat', 'right.show'],
  );
  assert.ok(bindingChoices(commands, 'task.markDone').some((c) => c.id === 'task.markDone'), 'hidden のコマンド');
  assert.ok(bindingChoices(commands, 'user.gone').some((c) => c.id === 'user.gone'), '登録されていないコマンド');
});
