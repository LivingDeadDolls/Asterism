// node --test で実行する（Node の型除去で TS のまま動かす）
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { eventToKey, isModifierOnly, resolveKey } from './keybinding.ts';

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

test('resolveKey: 後の割り当てが勝ち、- で外せる。args を渡す', () => {
  const bindings = [
    { key: 'cmd+b', command: 'panel.openDiff' },
    { key: 'cmd+enter', command: 'approval.allow', when: 'approvalPending' },
    { key: 'cmd+b', command: 'panel.openChat' },
    { key: 'cmd+j', command: 'panel.openDiff' },
    { key: 'cmd+j', command: '-' },
    { key: 'cmd+1', command: 'task.focus', args: { index: 1 } },
  ];
  assert.deepEqual(resolveKey(bindings, [], 'cmd+b', {}), { kind: 'run', command: 'panel.openChat', args: {} });
  assert.deepEqual(resolveKey(bindings, [], 'cmd+enter', {}), { kind: 'none' });
  assert.deepEqual(resolveKey(bindings, [], 'cmd+enter', { approvalPending: true }), { kind: 'run', command: 'approval.allow', args: {} });
  assert.deepEqual(resolveKey(bindings, [], 'cmd+j', {}), { kind: 'none' });
  assert.deepEqual(resolveKey(bindings, [], 'cmd+1', {}), { kind: 'run', command: 'task.focus', args: { index: 1 } });
});

test('resolveKey: 2 段のキー', () => {
  const bindings = [
    { key: 'cmd+k', command: 'panel.openDiff' },
    { key: 'cmd+k  cmd+s', command: 'settings.open', args: { category: 'keybindings' } },
    { key: 'cmd+k cmd+t', command: 'panel.openTerminal', when: 'never' },
  ];
  // 単独の cmd+k より、続きを待つほうを優先する
  assert.deepEqual(resolveKey(bindings, [], 'cmd+k', {}), { kind: 'wait', pending: ['cmd+k'] });
  assert.deepEqual(resolveKey(bindings, ['cmd+k'], 'cmd+s', {}), { kind: 'run', command: 'settings.open', args: { category: 'keybindings' } });
  // when が成り立たない 2 打目、知らない 2 打目は何もしない（呼び出し側が待ちを解く）
  assert.deepEqual(resolveKey(bindings, ['cmd+k'], 'cmd+t', {}), { kind: 'none' });
  assert.deepEqual(resolveKey(bindings, ['cmd+k'], 'escape', {}), { kind: 'none' });
  // 2 段目が全部外れたら、単独の cmd+k が効く
  assert.deepEqual(resolveKey([...bindings, { key: 'cmd+k cmd+s', command: '-' }], [], 'cmd+k', {}), {
    kind: 'run',
    command: 'panel.openDiff',
    args: {},
  });
});

test('修飾キーだけの押下は待ちを切らない', () => {
  assert.equal(isModifierOnly('Meta'), true);
  assert.equal(isModifierOnly('s'), false);
});

test('keyLabel', async () => {
  const { keyLabel } = await import('./keybinding.ts');
  assert.equal(keyLabel('cmd+shift+p'), '⌘⇧P');
  assert.equal(keyLabel('cmd+k cmd+s'), '⌘K ⌘S');
  assert.equal(keyLabel('cmd+enter'), '⌘⏎');
});
