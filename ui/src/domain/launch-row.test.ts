import assert from 'node:assert/strict';
import test from 'node:test';
import { arrangeRow, programOf, reorderRow, toggleHidden, visibleRow } from './launch-row.ts';

const all = ['terminal.new', 'panel.openDiff', 'user.claude', 'user.codex'];

test('設定の並びの後ろに、並びに無い項目が既定の順で続く（知らない ID・重なりは捨てる）', () => {
  assert.deepEqual(arrangeRow(all, { order: ['user.codex', 'gone', 'user.codex', 'terminal.new'], hidden: [] }), [
    'user.codex',
    'terminal.new',
    'panel.openDiff',
    'user.claude',
  ]);
  assert.deepEqual(arrangeRow(all, undefined), all);
});

test('非表示にした項目は列に出さない', () => {
  assert.deepEqual(visibleRow(all, { order: [], hidden: ['panel.openDiff'] }), ['terminal.new', 'user.claude', 'user.codex']);
});

test('並べ替え: 前にも後ろにも動かせ、今は並べられない項目の位置は残す', () => {
  const row = { order: ['gone'], hidden: [] };
  assert.deepEqual(reorderRow(all, row, 'user.codex', 'terminal.new'), ['user.codex', 'terminal.new', 'panel.openDiff', 'user.claude', 'gone']);
  assert.deepEqual(reorderRow(all, row, 'terminal.new', 'user.claude'), ['panel.openDiff', 'user.claude', 'terminal.new', 'user.codex', 'gone']);
});

test('表示と非表示の切り替え', () => {
  assert.deepEqual(toggleHidden({ order: [], hidden: ['a'] }, 'a'), []);
  assert.deepEqual(toggleHidden(undefined, 'a'), ['a']);
});

test('コマンド行の最初の語', () => {
  assert.equal(programOf('  claude --model x '), 'claude');
  assert.equal(programOf(''), '');
});
