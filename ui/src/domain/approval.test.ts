import assert from 'node:assert/strict';
import test from 'node:test';
import { describeReason } from './approval.ts';

test('判定の理由は、設定画面と同じ名前で書き、内部の値を出さない', () => {
  assert.equal(describeReason({ type: 'mode', mode: 'supervised' }), '承認の方法「すべて確認する」');
  assert.equal(describeReason({ type: 'rule', layer: 'repo', index: 1 }), 'プロジェクトのルール #2');
  assert.equal(describeReason({ type: 'locked', index: 0 }), 'グローバルの固定ルール #1');
  // 知らない値はそのまま出す（core が新しいモードを足したときに空にしない）
  assert.equal(describeReason({ type: 'mode', mode: 'new_mode' }), '承認の方法「new_mode」');
});
