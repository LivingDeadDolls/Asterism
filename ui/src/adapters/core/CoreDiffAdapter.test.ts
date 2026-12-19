import assert from 'node:assert/strict';
import test from 'node:test';
import type { Task, TaskLaunch } from '../../domain/task.ts';
import type { CorePort } from '../../ports/CorePort.ts';
import { FakeCoreAdapter } from '../fake/FakeCoreAdapter.ts';
import { CoreDiffAdapter } from './CoreDiffAdapter.ts';
import { CoreFileTreeAdapter } from './CoreFileTreeAdapter.ts';
import { CoreScmAdapter } from './CoreScmAdapter.ts';
import { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';

const resolve = async (p: string) => p.replace('~/.asterism', '/ah');
const launch: TaskLaunch = { branch: 'asterism/fix', worktreeName: 'fix', location: '~/.asterism/worktrees/web', model: null, effort: null, permission: 'normal', prompt: '', issue: null, mode: 'chat' };
const repo = { name: 'web', root: '/repos/web', git: true };
const task: Task = { id: 'web/fix', repo, slug: 'fix', title: 'Fix', agent: 'claude', launch };
// CLI の task.add で付帯情報なしに足したタスク（ワークツリーを持たない）
const bare: Task = { ...task, id: 'web/fix-login', slug: 'fix-login', launch: undefined };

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
  const d = new CoreDiffAdapter(core, w);
  await d.files(task);
  await fake.run('worktree.attach', { task: 'web/fix', repoRoot: '/repos/web', path: '/ah/worktrees/web/fix', branch: 'asterism/fix', base: 'abc123' });
  await d.files(task);
  await d.file(task, { path: 'new.ts', kind: '?' }, { context: 5, ignoreWhitespace: true });
  await new CoreScmAdapter(core, w).status(task);
  assert.deepEqual(seen, [
    ['scm.changes', { path: '/ah/worktrees/web/fix' }],
    ['scm.changes', { path: '/ah/worktrees/web/fix', base: 'abc123' }],
    ['scm.diff', { path: '/ah/worktrees/web/fix', file: 'new.ts', untracked: true, context: 5, ignoreWhitespace: true, base: 'abc123' }],
    ['scm.status', { path: '/ah/worktrees/web/fix', base: 'abc123' }],
  ]);
});

test('ワークツリーを持たないタスクは、リポジトリ本体で core に聞く（見本の差分・状態・ファイル一覧にしない）。ステージ・コミット・push も本体に届く', async () => {
  const { core, seen } = spy();
  const w = new CoreWorktreeAdapter(core, resolve);
  const scm = new CoreScmAdapter(core, w);
  const files = new CoreFileTreeAdapter(core, w);
  await new CoreDiffAdapter(core, w).files(bare);
  await scm.status(bare);
  await scm.stage(bare, ['README.md'], true);
  await assert.rejects(scm.commit(bare, 'docs'), /変更がありません/);
  await scm.push(bare);
  await assert.rejects(scm.resolve(bare, 'a.ts', 'ours'), /競合していません/);
  await assert.rejects(scm.finishOperation(bare, true), /途中の/);
  await files.tree(bare);
  await files.create(bare, 'notes.md', false);
  await files.rename(bare, 'notes.md', 'docs/notes.md');
  assert.equal(await files.root(bare), '/repos/web');
  const root = { path: '/repos/web' };
  assert.deepEqual(seen, [
    ['scm.changes', root],
    ['scm.status', root],
    ['scm.stage', { ...root, files: ['README.md'] }],
    ['scm.commit', { ...root, message: 'docs', all: true, amend: false }],
    ['scm.push', root],
    ['scm.resolve', { ...root, file: 'a.ts', take: 'ours' }],
    ['scm.abort', root],
    ['scm.files', root],
    ['scm.create', { ...root, file: 'notes.md', folder: false }],
    ['scm.rename', { ...root, from: 'notes.md', to: 'docs/notes.md' }],
  ]);
});

test('git でないプロジェクトのタスクは、差分・ソース管理・ファイル一覧を断り、core にも偽物にも頼まない', async () => {
  const { core, seen } = spy();
  const w = new CoreWorktreeAdapter(core, resolve);
  const plain: Task = { ...bare, repo: { ...repo, git: false } };
  await assert.rejects(new CoreDiffAdapter(core, w).files(plain), /git で管理されていません/);
  await assert.rejects(new CoreScmAdapter(core, w).status(plain), /git で管理されていません/);
  await assert.rejects(new CoreScmAdapter(core, w).commit(plain, 'x'), /git で管理されていません/);
  await assert.rejects(new CoreFileTreeAdapter(core, w).tree(plain), /git で管理されていません/);
  assert.deepEqual(seen, []);
});

test('ブランチに居ない作業ツリーは、ブランチの名前の代わりにそう書く', async () => {
  const { core } = spy();
  const status = await new CoreScmAdapter(core, new CoreWorktreeAdapter(core, resolve)).status(task);
  assert.equal(status.branch, '（ブランチなし）');
  assert.equal(status.base, null);
});

test('コミットと push は、ワークツリーのフォルダで core に頼む', async () => {
  const { core, seen } = spy();
  const w = new CoreWorktreeAdapter(core, resolve);
  const scm = new CoreScmAdapter(core, w);
  await assert.rejects(scm.commit(task, 'fix'), /変更がありません/);
  await scm.push(task);
  assert.deepEqual(seen, [['scm.commit', { path: '/ah/worktrees/web/fix', message: 'fix', all: true, amend: false }], ['scm.push', { path: '/ah/worktrees/web/fix' }]]);
});

test('コミットは、画面が見ていたステージ済みを core に渡す（ターミナルで変わっていたら core が断る）', async () => {
  const { core, seen } = spy();
  const scm = new CoreScmAdapter(core, new CoreWorktreeAdapter(core, resolve), new FakeScmAdapter());
  await assert.rejects(scm.commit(task, 'fix', { all: true, staged: [] }), /変更がありません/);
  await assert.rejects(scm.commit(task, 'fix', { all: false, staged: ['a.ts'] }), /ステージ済みのファイルが表示と異なります/);
  assert.deepEqual(
    seen.map(([, a]) => (a as { staged?: string[] }).staged),
    [[], ['a.ts']],
  );
});

test('PR の状態と作成は、ワークツリーのフォルダで core に頼む', async () => {
  const { core, seen } = spy();
  const scm = new CoreScmAdapter(core, new CoreWorktreeAdapter(core, resolve));
  assert.equal(await scm.pr(task), null);
  await assert.rejects(scm.createPr(task, { title: 'Fix', body: 'b', draft: false }), /GitHub が無い/);
  assert.deepEqual(seen, [
    ['forge.prStatus', { path: '/ah/worktrees/web/fix' }],
    ['forge.prCreate', { path: '/ah/worktrees/web/fix', title: 'Fix', body: 'b', draft: false }],
  ]);
});
