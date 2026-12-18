import assert from 'node:assert/strict';
import test from 'node:test';
import type { Task, TaskLaunch } from '../../domain/task.ts';
import type { CorePort } from '../../ports/CorePort.ts';
import { FakeCoreAdapter } from '../fake/FakeCoreAdapter.ts';
import { FakeDiffAdapter } from '../fake/FakeDiffAdapter.ts';
import { FakeScmAdapter } from '../fake/FakeScmAdapter.ts';
import { CoreDiffAdapter } from './CoreDiffAdapter.ts';
import { CoreScmAdapter } from './CoreScmAdapter.ts';
import { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';

const resolve = async (p: string) => p.replace('~/.asterism', '/ah');
const launch: TaskLaunch = { branch: 'asterism/fix', worktreeName: 'fix', location: '~/.asterism/worktrees/web', model: null, effort: null, permission: 'normal', prompt: '', issue: null, mode: 'chat' };
const repo = { name: 'web', root: '/repos/web', git: true };
const task: Task = { id: 'web/fix', repo, slug: 'fix', title: 'Fix', agent: 'claude', launch };
const demo: Task = { ...task, id: 'web/fix-login', slug: 'fix-login', launch: undefined };

/** core に届いた scm.* の引数を覚える。 */
function spy() {
  const fake = new FakeCoreAdapter();
  const seen: [string, unknown][] = [];
  const core = { ...fake, run: (id: string, args: unknown) => (/^(scm|forge)\./.test(id) && seen.push([id, args]), fake.run(id, args)) } as unknown as CorePort;
  return { core, fake, seen };
}

test('ワークツリーを持つタスクは、記録の分岐元と比べる（記録が無ければ分岐元なしで、場所は付帯情報から）', async () => {
  const { core, fake, seen } = spy();
  const w = new CoreWorktreeAdapter(core, resolve);
  const d = new CoreDiffAdapter(core, w, new FakeDiffAdapter());
  await d.files(task);
  await fake.run('worktree.attach', { task: 'web/fix', repoRoot: '/repos/web', path: '/ah/worktrees/web/fix', branch: 'asterism/fix', base: 'abc123' });
  await d.files(task);
  await d.file(task, { path: 'new.ts', kind: '?' }, { context: 5, ignoreWhitespace: true });
  await new CoreScmAdapter(core, w, new FakeScmAdapter()).status(task);
  assert.deepEqual(seen, [
    ['scm.changes', { path: '/ah/worktrees/web/fix' }],
    ['scm.changes', { path: '/ah/worktrees/web/fix', base: 'abc123' }],
    ['scm.diff', { path: '/ah/worktrees/web/fix', file: 'new.ts', untracked: true, context: 5, ignoreWhitespace: true, base: 'abc123' }],
    ['scm.status', { path: '/ah/worktrees/web/fix', base: 'abc123' }],
  ]);
});

test('ワークツリーを持たないタスク（見本）は、偽の差分と状態のまま。core には聞かない', async () => {
  const { core, seen } = spy();
  const w = new CoreWorktreeAdapter(core, resolve);
  const files = await new CoreDiffAdapter(core, w, new FakeDiffAdapter()).files(demo);
  assert.deepEqual(files, [{ path: 'src/auth/callback.ts', kind: 'M' }]);
  const status = await new CoreScmAdapter(core, w, new FakeScmAdapter()).status(demo);
  assert.equal(status.branch, 'asterism/fix-login');
  assert.deepEqual(seen, []);
});

test('ブランチに居ない作業ツリーは、ブランチの名前の代わりにそう書く', async () => {
  const { core } = spy();
  const status = await new CoreScmAdapter(core, new CoreWorktreeAdapter(core, resolve), new FakeScmAdapter()).status(task);
  assert.equal(status.branch, '（ブランチなし）');
  assert.equal(status.base, null);
});

test('コミットと push は、ワークツリーのフォルダで core に頼む（見本のタスクは理由を付けて断る）', async () => {
  const { core, seen } = spy();
  const w = new CoreWorktreeAdapter(core, resolve);
  const scm = new CoreScmAdapter(core, w, new FakeScmAdapter());
  await assert.rejects(scm.commit(task, 'fix'), /変更がありません/);
  await scm.push(task);
  assert.deepEqual(seen, [['scm.commit', { path: '/ah/worktrees/web/fix', message: 'fix', all: true, amend: false }], ['scm.push', { path: '/ah/worktrees/web/fix' }]]);
  await assert.rejects(scm.commit(demo, 'x'), /ワークツリーが無い/);
});

test('PR の状態と作成は、ワークツリーのフォルダで core に頼む', async () => {
  const { core, seen } = spy();
  const scm = new CoreScmAdapter(core, new CoreWorktreeAdapter(core, resolve), new FakeScmAdapter());
  assert.equal(await scm.pr(task), null);
  await assert.rejects(scm.createPr(task, { title: 'Fix', body: 'b', draft: false }), /GitHub がない/);
  assert.equal(await scm.pr(demo), null, "見本のタスクは GitHub に聞かない");
  assert.deepEqual(seen, [
    ['forge.prStatus', { path: '/ah/worktrees/web/fix' }],
    ['forge.prCreate', { path: '/ah/worktrees/web/fix', title: 'Fix', body: 'b', draft: false }],
  ]);
});
