// node --test で実行する（Node の型除去で TS のまま動かす）
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { eventToKey, evalWhen, resolveCommand } from './keybinding.ts';

const ev = (key: string, mods: Partial<Record<'metaKey' | 'ctrlKey' | 'altKey' | 'shiftKey', boolean>> = {}) => ({
  key,
  metaKey: false,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  ...mods,
});

test('eventToKey', () => {
  assert.equal(eventToKey(ev('T', { metaKey: true, shiftKey: true })), 'cmd+shift+t');
  assert.equal(eventToKey(ev('Enter', { metaKey: true })), 'cmd+enter');
});

test('evalWhen', () => {
  assert.equal(evalWhen(undefined, {}), true);
  assert.equal(evalWhen('a && !b', { a: true, b: false }), true);
  assert.equal(evalWhen('a && !b', { a: true, b: true }), false);
  assert.equal(evalWhen('x || a && b', { a: true, b: true }), true);
});

test('resolveCommand: 後の割り当てが勝ち、- で外せる', () => {
  const bindings = [
    { key: 'cmd+b', command: 'panel.openBoard' },
    { key: 'cmd+enter', command: 'approval.allow', when: 'approvalPending' },
    { key: 'cmd+b', command: 'panel.openChat' },
    { key: 'cmd+k', command: 'panel.openDiff' },
    { key: 'cmd+k', command: '-' },
  ];
  assert.equal(resolveCommand(bindings, 'cmd+b', {}), 'panel.openChat');
  assert.equal(resolveCommand(bindings, 'cmd+enter', {}), undefined);
  assert.equal(resolveCommand(bindings, 'cmd+enter', { approvalPending: true }), 'approval.allow');
  assert.equal(resolveCommand(bindings, 'cmd+k', {}), undefined);
});
