import assert from 'node:assert/strict';
import test from 'node:test';
import { inboxFromAgent, pushInbox, type InboxItem } from './inbox.ts';

test('承認待ちになったとき・作業から入力待ちになったときだけ入れる', () => {
  assert.deepEqual(inboxFromAgent({ state: 'working' }, { state: 'waiting', message: 'Bash: rm' }), { kind: 'approval', detail: 'Bash: rm' });
  assert.equal(inboxFromAgent({ state: 'waiting' }, { state: 'waiting', message: 'x' }), null, '待ちのままなら入れない');
  assert.deepEqual(inboxFromAgent({ state: 'working' }, { state: 'idle' }), { kind: 'done', detail: '' });
  assert.equal(inboxFromAgent(null, { state: 'idle' }), null, '起動しただけは完了ではない');
  assert.equal(inboxFromAgent({ state: 'working' }, null), null);
});

test('新しいものが先頭、上限を超えた古いものは捨てる', () => {
  const item = (id: string): InboxItem => ({ id, kind: 'done', task: 't', detail: '', at: 0, read: false });
  assert.deepEqual(
    pushInbox([item('a'), item('b')], item('c'), 2).map((i) => i.id),
    ['c', 'a'],
  );
});
