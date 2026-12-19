import assert from 'node:assert/strict';
import test from 'node:test';
import { lossWarnings, removeOptions, type WorktreeStatus } from './worktree-status.ts';

const clean: WorktreeStatus = { uncommitted: 0, unpushed: 0, submoduleUnpushed: 0, submoduleUnknown: 0, worktreeExists: true, branchExists: true };

test('サブモジュールにしか無いコミットは、ブランチに残るとは言わず、ワークツリーと一緒に失われると知らせる', () => {
  // サブモジュールの中でコミットし、親で gitlink をコミットしていない（親の status は ` M lib`）
  const status = { ...clean, uncommitted: 1, submoduleUnpushed: 2 };
  const warnings = lossWarnings(status, 'worktree');
  assert.ok(warnings.some((w) => w.includes('サブモジュール') && w.includes('2 件') && w.includes('失われます')), warnings.join('\n'));
  assert.ok(!warnings.some((w) => w.includes('ブランチには残ります')), warnings.join('\n'));
  // ブランチを消しても、サブモジュールのコミットは関わらない（同じ文を 2 度出さない）
  assert.deepEqual(lossWarnings(status, 'branch'), []);
});

test('数えられないサブモジュールがあれば、そのことも知らせる', () => {
  const warnings = lossWarnings({ ...clean, submoduleUnknown: 1 }, 'worktree');
  assert.ok(warnings.some((w) => w.includes('確かめられないサブモジュール')), warnings.join('\n'));
});

test('force とサブモジュールのコミットを消すことは、それぞれ知らせたときだけ渡す', () => {
  assert.deepEqual(removeOptions(clean), { force: false, dropSubmoduleCommits: false });
  // コミットしていない変更だけを知らせたときは、サブモジュールのコミットまでは消させない
  assert.deepEqual(removeOptions({ ...clean, uncommitted: 3 }), { force: true, dropSubmoduleCommits: false });
  assert.deepEqual(removeOptions({ ...clean, submoduleUnpushed: 1 }), { force: false, dropSubmoduleCommits: true });
  assert.deepEqual(removeOptions({ ...clean, submoduleUnknown: 1 }), { force: false, dropSubmoduleCommits: true });
});
