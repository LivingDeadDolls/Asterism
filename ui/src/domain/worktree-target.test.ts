import assert from 'node:assert/strict';
import test from 'node:test';
import type { Task, TaskLaunch } from './task.ts';
import { worktreeLaunch, worktreeNameError, worktreePath } from './worktree-target.ts';

const launch: TaskLaunch = { branch: 'asterism/x', worktreeName: 'x', location: '~/.asterism/worktrees/web', model: null, effort: null, permission: 'normal', prompt: '', issue: null, mode: 'chat' };
const task = (over: Partial<Task>): Task => ({ id: 'web/x', repo: { name: 'web', root: '/r/web', git: true }, slug: 'x', title: 'x', agent: 'claude', launch, ...over });

test('ワークツリーを持つのは、git のプロジェクトで場所を決めて作ったタスクだけ', () => {
  assert.equal(worktreeLaunch(task({})), launch);
  assert.equal(worktreeLaunch(task({ launch: undefined })), null, 'デモの固定データ');
  assert.equal(worktreeLaunch(task({ kind: 'repo' })), null, 'プロジェクトそのもの');
  assert.equal(worktreeLaunch(task({ repo: { name: 'web', git: false } })), null, 'git なし');
  assert.equal(worktreeLaunch(task({ launch: { ...launch, worktreeName: '' } })), null);
  assert.equal(worktreePath('/w/web/', 'x'), '/w/web/x');
});

test('ワークツリー名は場所の下の 1 つのフォルダだけ（/ や .. で場所の外・下の階層に出さない）', () => {
  for (const bad of ['../x', 'a/b', '..', '.', 'a\\b']) assert.ok(worktreeNameError(bad), bad);
  for (const ok of ['x', 'fix-login', 'a..b', '.hidden', '日本語']) assert.equal(worktreeNameError(ok), null, ok);
});
