import assert from 'node:assert/strict';
import test from 'node:test';
import { elapsed, sortRunning, type RunningAgent } from './terminal-agent.ts';

const row = (terminal: string, state: RunningAgent['state'], since: number): RunningAgent => ({ terminal, task: 'web-app/a', state, since });

test('エージェントの一覧は承認待ち → 作業中 → 入力待ち、同じ状態は古いものから', () => {
  const list = [row('idle', { state: 'idle' }, 1), row('new', { state: 'working' }, 20), row('wait', { state: 'waiting' }, 30), row('old', { state: 'working' }, 10)];
  assert.deepEqual(
    sortRunning(list).map((a) => a.terminal),
    ['wait', 'old', 'new', 'idle'],
  );
});

test('経過時間は秒・分・時間で出す', () => {
  assert.equal(elapsed(0, 45_000), '45 秒');
  assert.equal(elapsed(0, 12 * 60_000 + 5_000), '12 分');
  assert.equal(elapsed(0, 3 * 3_600_000), '3 時間');
  assert.equal(elapsed(0, 3 * 3_600_000 + 5 * 60_000), '3 時間 5 分');
  assert.equal(elapsed(10_000, 0), '0 秒', '時計がずれても負にしない');
});
