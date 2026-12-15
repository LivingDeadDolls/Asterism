import assert from 'node:assert/strict';
import { test } from 'node:test';
import { slugify, uniqueSlug } from './slug.ts';

test('slugify', () => {
  assert.equal(slugify('Fix login redirect!'), 'fix-login-redirect');
  assert.equal(slugify('  CSV エクスポート v2 '), 'csv-v2');
  assert.equal(slugify('ログインを直す'), '');
  assert.equal(slugify('ＡＢＣ１２３'), 'abc123', '全角英数字も半角にする');
});

test('uniqueSlug', () => {
  assert.equal(uniqueSlug('task', []), 'task');
  assert.equal(uniqueSlug('task', ['task', 'task-2']), 'task-3');
});
