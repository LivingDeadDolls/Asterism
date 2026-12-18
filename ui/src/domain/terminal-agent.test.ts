import assert from 'node:assert/strict';
import test from 'node:test';
import { statusFromAgents } from './terminal-agent.ts';

test('statusFromAgents: 承認待ち > 作業中 > 入力待ち。いなければ null', () => {
  assert.equal(statusFromAgents([]), null);
  assert.equal(statusFromAgents([{ state: 'idle' }]), 'done');
  assert.equal(statusFromAgents([{ state: 'idle' }, { state: 'working' }]), 'running');
  assert.equal(statusFromAgents([{ state: 'working' }, { state: 'waiting', message: 'Edit' }]), 'waiting');
});
