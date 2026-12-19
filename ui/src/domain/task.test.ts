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
  assert.deepEqual(readTaskMeta({ agent: 'codex', launch, issues: [] }), { agent: 'codex', launch, issues: [] });
  // CLI で prompt のない launch を渡されても、起動のときに落ちないように捨てる
  assert.deepEqual(readTaskMeta({ agent: 'codex', launch: { model: 'o9', mode: 'chat' } }), { agent: 'codex', launch: undefined, issues: undefined });
  assert.deepEqual(readTaskMeta({ agent: 1, issues: 'x' }), { agent: undefined, launch: undefined, issues: undefined });
  assert.deepEqual(readTaskMeta(null), {});
  assert.deepEqual(readTaskMeta([1]), {});
});
