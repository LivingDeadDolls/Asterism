import assert from 'node:assert/strict';
import test from 'node:test';
import { readTaskMeta } from './task.ts';

const launch = {
  branch: 'asterism/a',
  worktreeName: 'a',
  location: '~/.asterism/worktrees/web-app',
  model: null,
  effort: 'high',
  permission: 'normal',
  prompt: '直して',
  issue: null,
  mode: 'chat',
};

test('付帯情報: そろった launch は使い、欠けた launch や形の違うものは捨てる', () => {
  assert.deepEqual(readTaskMeta({ agent: 'codex', launch, issues: [] }), { agent: 'codex', launch, issues: [], pr: undefined, reviewNotes: undefined });
  // CLI で prompt のない launch を渡されても、起動のときに落ちないように捨てる
  assert.deepEqual(readTaskMeta({ agent: 'codex', launch: { model: 'o9', mode: 'chat' } }), { agent: 'codex', launch: undefined, issues: undefined, pr: undefined, reviewNotes: undefined });
  assert.deepEqual(readTaskMeta({ agent: 1, issues: 'x' }), { agent: undefined, launch: undefined, issues: undefined, pr: undefined, reviewNotes: undefined });
  // issues の要素も確かめる（null や番号の無いものは捨てる）
  const issue = { number: 3, title: 't', labels: [], author: '' };
  assert.deepEqual(readTaskMeta({ issues: [null, 1, { title: 'x' }, issue, { number: 4 }] }).issues, [issue, { number: 4 }]);
  assert.deepEqual(readTaskMeta(null), {});
  assert.deepEqual(readTaskMeta([1]), {});
});

test('付帯情報の pr: 形の合う PR だけ読む（K63）', () => {
  const pr = { number: 3, url: 'https://example.com/pull/3', state: 'open' };
  assert.deepEqual(readTaskMeta({ pr }).pr, pr);
  assert.equal(readTaskMeta({ pr: { number: '3', url: 'u', state: 'open' } }).pr, undefined);
  assert.equal(readTaskMeta({ pr: { number: 3, url: 'u', state: 'weird' } }).pr, undefined);
  assert.equal(readTaskMeta({ pr: null }).pr, undefined);
});

test('付帯情報: 形の合うメモだけを読む', () => {
  const note = { id: 'n', path: 'a.ts', side: 'new', line: 3, excerpt: 'x', text: 'メモ' };
  assert.deepEqual(readTaskMeta({ reviewNotes: [note, { id: 'bad' }, 'x'] }).reviewNotes, [note]);
});
