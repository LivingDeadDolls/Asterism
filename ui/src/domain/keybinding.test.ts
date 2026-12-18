// node --test で実行する（Node の型除去で TS のまま動かす）
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { bindingFileIndex, eventToKey, isModifierOnly, keyOverlaps, resolveKey } from './keybinding.ts';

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

test('keyOverlaps: 同じキーと when は後が勝ち、when が違えば知らせるだけ、2 段のキーの 1 打目は効かない', () => {
  const o = keyOverlaps([
    { key: 'cmd+t', command: 'panel.openChat' }, // 0: 3 に負ける
    { key: 'cmd+t', command: 'panel.openDiff', when: 'terminalFocus' }, // 1: 0 と 3 とは when が違う
    { key: 'cmd+k', command: 'settings.open' }, // 2: 4 の 1 打目
    { key: 'cmd+t', command: 'panel.openTerminal' }, // 3
    { key: 'cmd+k  cmd+s', command: 'settings.open' }, // 4
    { key: 'cmd+e', command: 'a' }, // 5: 6 の - で外される
    { key: 'cmd+e', command: '-' }, // 6
  ]);
  assert.deepEqual(o[0], { shadowedBy: 3, sameKey: [1], prefixOf: [] });
  assert.deepEqual(o[1], { sameKey: [3], prefixOf: [] }, '負けている 0 は数えない');
  assert.deepEqual(o[2], { sameKey: [], prefixOf: [4] });
  assert.deepEqual(o[3], { sameKey: [1], prefixOf: [] });
  assert.deepEqual(o[4], { sameKey: [], prefixOf: [] });
  assert.deepEqual(o[5], { shadowedBy: 6, sameKey: [], prefixOf: [] });
  assert.deepEqual(o[6], { sameKey: [], prefixOf: [] });
});

test('bindingFileIndex: その階層のファイルの中の位置を数える（ほかの階層の行は数えない）', () => {
  const bindings = [{ key: 'cmd+a', command: 'x' }, { key: 'cmd+b', command: 'user.claude', args: { a: 1 } }, { key: 'cmd+c', command: 'user.claude' }];
  const provenance = { 'keybindings.bindings[1]': 'global', 'keybindings.bindings[2]': 'global' };
  assert.equal(bindingFileIndex(bindings, provenance, 'global', 'user.claude'), 1);
  assert.equal(bindingFileIndex(bindings, provenance, 'global', 'x'), null, '既定の階層の行は書き換えられない');
});
