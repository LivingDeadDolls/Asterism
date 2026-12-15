import assert from 'node:assert/strict';
import { test } from 'node:test';
import { dateStamp, expandTemplate } from './template.ts';

test('expandTemplate', () => {
  assert.equal(expandTemplate('asterism/{slug}', { slug: 'fix-login' }), 'asterism/fix-login');
  assert.equal(expandTemplate('~/.asterism/worktrees/{repo}', { repo: 'web-app' }), '~/.asterism/worktrees/web-app');
  assert.equal(expandTemplate('{issue}-{slug}', { slug: 'a' }), 'a', '空の変数と続く区切りは消す');
  assert.equal(expandTemplate('feat/{issue}-{slug}', { issue: '12', slug: 'a' }), 'feat/12-a');
  assert.equal(expandTemplate('{unknown}/{slug}', { slug: 'a' }), 'a');
  assert.equal(expandTemplate('/Volumes/work/{repo}', { repo: 'x' }), '/Volumes/work/x', '絶対パスの先頭の / は残す');
});

test('dateStamp', () => {
  assert.equal(dateStamp(new Date(2026, 11, 5)), '20261205');
});
