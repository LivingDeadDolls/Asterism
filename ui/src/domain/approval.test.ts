import assert from 'node:assert/strict';
import test from 'node:test';
import { describeReason, followSettingsMode, insideView } from './approval.ts';

test('判定の理由は、設定画面と同じ名前で書き、内部の値を出さない', () => {
  assert.equal(describeReason({ type: 'mode', mode: 'supervised' }), '承認の方法「すべて確認する」');
  assert.equal(describeReason({ type: 'rule', layer: 'repo', index: 1 }), 'プロジェクトのルール #2');
  assert.equal(describeReason({ type: 'locked', index: 0 }), 'グローバルの固定ルール #1');
  // 知らない値はそのまま出す（core が新しいモードを足したときに空にしない）
  assert.equal(describeReason({ type: 'mode', mode: 'new_mode' }), '承認の方法「new_mode」');
});

test('承認のカードは、全体がスクロール領域の見える範囲に入っているときだけ見えているとみなす', () => {
  const view = { top: 100, bottom: 500, left: 0, right: 400 };
  const card = (top: number, height = 60) => ({ top, bottom: top + height, left: 16, right: 384 });
  assert.equal(insideView(card(200), view), true);
  // 小数の座標の端数（1px まで）は入っているとみなす
  assert.equal(insideView(card(99.5), view), true);
  // スクロールで上・下に外れている、または一部だけ見えている（ボタンが隠れている）
  assert.equal(insideView(card(0), view), false);
  assert.equal(insideView(card(600), view), false);
  assert.equal(insideView(card(470), view), false);
  // Chat が裏のタブにある（display: none で矩形がすべて 0）
  const none = { top: 0, bottom: 0, left: 0, right: 0 };
  assert.equal(insideView(none, none), false);
});

test('新しいタスクの「設定に従う」は、設定の「すべて自動で許可する」だけを「すべて確認する」に下げる', () => {
  assert.equal(followSettingsMode('full_access'), 'supervised');
  assert.equal(followSettingsMode('auto_accept_edits'), 'auto_accept_edits');
  assert.equal(followSettingsMode('supervised'), 'supervised');
  assert.equal(followSettingsMode(undefined), 'supervised');
});
