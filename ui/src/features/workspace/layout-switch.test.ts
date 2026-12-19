import assert from 'node:assert/strict';
import { test } from 'node:test';
import { layoutStep } from './layout-switch.ts';

test('切り替え先のタスクの設定を読み終えるまでは、新しいタスクの配置を出さず、前のタスクの配置を外す', () => {
  assert.equal(layoutStep('web-app/b', 'web-app/a', false), 'hide');
  assert.equal(layoutStep('web-app/b', null, false), null);
});

test('設定を読み終えたら新しいタスクの配置を出す。同じタスクなら何もしない', () => {
  assert.equal(layoutStep('web-app/b', null, true), 'show');
  assert.equal(layoutStep('web-app/b', 'web-app/a', true), 'show');
  assert.equal(layoutStep('web-app/a', 'web-app/a', false), null);
});

test('タスクを選んでいない（別ウィンドウに出した直後など）ときは、前のタスクの配置を外す', () => {
  assert.equal(layoutStep(null, 'web-app/a', true), 'hide');
});
