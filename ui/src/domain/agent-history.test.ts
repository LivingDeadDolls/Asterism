import assert from 'node:assert/strict';
import test from 'node:test';
import { ago } from './agent-history.ts';

test('経過の言い方', () => {
  const now = 10_000_000_000;
  assert.equal(ago(now - 30_000, now), 'たった今');
  assert.equal(ago(now - 5 * 60_000, now), '5 分前');
  assert.equal(ago(now - 3 * 3_600_000, now), '3 時間前');
  assert.equal(ago(now - 2 * 86_400_000, now), '2 日前');
  assert.equal(ago(now + 5000, now), 'たった今', '未来は今として扱う');
});
