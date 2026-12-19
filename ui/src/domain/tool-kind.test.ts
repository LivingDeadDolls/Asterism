import assert from 'node:assert/strict';
import { test } from 'node:test';
import { RULE_TOOL_KINDS, toolKindLabel } from './tool-kind.ts';

test('ツールの種類は日本語の名前で出し、知らない種類と Object の名前はそのまま出す', () => {
  assert.equal(toolKindLabel('execute'), '実行');
  assert.equal(toolKindLabel('future_kind'), 'future_kind');
  assert.equal(toolKindLabel('toString'), 'toString');
});

test('承認ルールで選べる種類は、設定に書く値と画面の名前の組で、モードの切り替えを含まない', () => {
  assert.deepEqual(RULE_TOOL_KINDS[0], ['read', '読み取り']);
  assert.ok(RULE_TOOL_KINDS.every(([k, name]) => name && k !== 'switch_mode'));
});
