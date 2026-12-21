import assert from 'node:assert/strict';
import test from 'node:test';
import type { Task, TaskLaunch } from '../../domain/task.ts';
import type { CorePort } from '../../ports/CorePort.ts';
import { FakeCoreAdapter } from '../fake/FakeCoreAdapter.ts';
import { CoreDiffAdapter } from './CoreDiffAdapter.ts';
import { CoreFileTreeAdapter } from './CoreFileTreeAdapter.ts';
import { CoreScmAdapter } from './CoreScmAdapter.ts';
import { CoreTaskInfoAdapter } from './CoreTaskInfoAdapter.ts';
import { CoreTerminalAdapter } from './CoreTerminalAdapter.ts';
import { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';
import type { RepoGitPort } from '../../ports/RepoGitPort.ts';

const resolve = async (p: string) => p.replace('~/.asterism', '/ah');
const git: RepoGitPort = { isGit: async () => true, branch: async () => 'main', available: async () => true, init: async () => {} };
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

/** task の付帯情報の場所に、ワークツリーを作っておく（無い場所は tree が断る） */
async function made(fake: FakeCoreAdapter) {
  await fake.run('worktree.create', { repoRoot: '/repos/web', path: '/ah/worktrees/web/fix', branch: 'asterism/fix', base: 'HEAD', setup: {} });
}

test('ワークツリーを持つタスクは、記録の分岐元と比べる（記録が無ければ分岐元なしで、場所は付帯情報から）', async () => {
  const { core, fake, seen } = spy();
  await made(fake);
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
  const { core, fake } = spy();
  await made(fake);
  const status = await new CoreScmAdapter(core, new CoreWorktreeAdapter(core, resolve)).status(task);
  assert.equal(status.branch, '（ブランチなし）');
  assert.equal(status.base, null);
});

test('コミットと push は、ワークツリーのフォルダで core に頼む', async () => {
  const { core, fake, seen } = spy();
  await made(fake);
  const w = new CoreWorktreeAdapter(core, resolve);
  const scm = new CoreScmAdapter(core, w);
  await assert.rejects(scm.commit(task, 'fix'), /変更がありません/);
  await scm.push(task);
  // 表示していたブランチを渡すと、core が今のブランチと照合する（ターミナルで git switch したあとに、表示と違うブランチを push しない）
  await scm.push(task, 'asterism/fix');
  assert.deepEqual(seen, [
    ['scm.commit', { path: '/ah/worktrees/web/fix', message: 'fix', all: true, amend: false }],
    ['scm.push', { path: '/ah/worktrees/web/fix' }],
    ['scm.push', { path: '/ah/worktrees/web/fix', branch: 'asterism/fix' }],
  ]);
});

test('コミットは、画面が読んだステージ済みの印を core に渡す（ターミナルで変わっていたら core が断る）', async () => {
  const { core, fake, seen } = spy();
  await made(fake);
  const scm = new CoreScmAdapter(core, new CoreWorktreeAdapter(core, resolve));
  const { stagedId } = await scm.status(task);
  assert.ok(stagedId);
  await assert.rejects(scm.commit(task, 'fix', { all: true, stagedId }), /変更がありません/);
  await assert.rejects(scm.commit(task, 'fix', { all: false, stagedId: 'old' }), /ステージ済みのファイルが表示と異なります/);
  assert.deepEqual(
    seen.filter(([id]) => id === 'scm.commit').map(([, a]) => (a as { stagedId?: string }).stagedId),
    [stagedId, 'old'],
  );
});

test('PR の状態と作成は、ワークツリーのフォルダで core に頼む', async () => {
  const { core, fake, seen } = spy();
  await made(fake);
  const scm = new CoreScmAdapter(core, new CoreWorktreeAdapter(core, resolve));
  assert.equal(await scm.pr(task), null);
  await assert.rejects(scm.createPr(task, { title: 'Fix', body: 'b', draft: false }), /GitHub が無い/);
  assert.deepEqual(seen, [
    ['forge.prStatus', { path: '/ah/worktrees/web/fix' }],
    ['forge.prCreate', { path: '/ah/worktrees/web/fix', title: 'Fix', body: 'b', draft: false }],
  ]);
});

test('付帯情報なしで CLI から worktree.attach したタスクは、差分・ソース管理・ファイル一覧・ターミナル・情報の欄で、関連付けたワークツリーを使う', async () => {
  const { core, fake, seen } = spy();
  const w = new CoreWorktreeAdapter(core, resolve);
  const where = { repoRoot: '/repos/web', path: '/ah/worktrees/web/fix-login', branch: 'asterism/fix-login' };
  await fake.run('worktree.create', { ...where, base: 'HEAD', setup: {} });
  await fake.run('worktree.attach', { task: bare.id, ...where, base: 'abc123' });
  await new CoreDiffAdapter(core, w).files(bare);
  await new CoreScmAdapter(core, w).commit(bare, 'm').catch(() => {}); // 偽の作業ツリーには変更が無いので断られる。届いた場所だけ見る
  await new CoreFileTreeAdapter(core, w).tree(bare);
  assert.deepEqual(seen, [
    ['scm.changes', { path: where.path, base: 'abc123' }],
    ['scm.commit', { path: where.path, message: 'm', all: true, amend: false }],
    ['scm.files', { path: where.path }],
  ]);
  const terminal = new CoreTerminalAdapter(core, w, async () => ({ foreground: null, detach: () => {} }));
  assert.equal(await terminal.cwd(bare), where.path);
  const info = await new CoreTaskInfoAdapter(w, git).info(bare);
  assert.deepEqual([info.branch, info.worktree, info.location], ['asterism/fix-login', 'fix-login', where.path]);
  // 調査中のタスクは、記録が残っていても（ワークツリーに移す途中で失敗した）リポジトリ本体で動く
  const deferred: Task = { ...bare, launch: { ...launch, branch: '', worktreeName: '', location: '', deferred: true } };
  assert.equal((await w.tree(deferred)).path, '/repos/web');
  assert.equal(await terminal.cwd(deferred), '/repos/web');
  // ワークツリーが消えていたら、リポジトリ本体で動かさずに断る
  await fake.run('worktree.remove', { ...where, force: true });
  await assert.rejects(terminal.cwd(bare), /ワークツリーがありません/);
  assert.equal((await new CoreTaskInfoAdapter(w, git).info(bare)).worktree, 'fix-login（削除済み）');
});

test('状態を読んだあとに CLI で別のワークツリーを結び付け直したら、push・ステージ・コミットは断り、読み直せば新しい場所に届く', async () => {
  const { core, fake, seen } = spy();
  const w = new CoreWorktreeAdapter(core, resolve);
  const scm = new CoreScmAdapter(core, w);
  await scm.status(bare); // リポジトリ本体を表示している
  const where = { repoRoot: '/repos/web', path: '/ah/worktrees/web/other', branch: 'asterism/other' };
  await fake.run('worktree.create', { ...where, base: 'HEAD', setup: {} });
  await fake.run('worktree.attach', { task: bare.id, ...where });
  seen.length = 0;
  await assert.rejects(scm.push(bare), /作業場所が表示と異なります/);
  await assert.rejects(scm.stage(bare, ['a.ts'], true), /作業場所が表示と異なります/);
  await assert.rejects(scm.commit(bare, 'm'), /作業場所が表示と異なります/);
  assert.deepEqual(seen, [], '変える操作は core に届かない');
  await scm.status(bare);
  await scm.push(bare).catch(() => {});
  assert.deepEqual(seen.at(-1), ['scm.push', { path: where.path }]);
});

test('結び付け直した先の状態を読めなかったら、前の場所の表示のままなので、新しい場所への push は断る', async () => {
  const { core, fake, seen } = spy();
  const w = new CoreWorktreeAdapter(core, resolve);
  let fail = false;
  const failing = { ...core, run: (id: string, a: unknown) => (fail && id === 'scm.status' ? Promise.reject(new Error('読めない')) : core.run(id, a)) } as unknown as CorePort;
  const scm = new CoreScmAdapter(failing, w);
  await scm.status(bare); // リポジトリ本体を表示している
  fail = true;
  const where = { repoRoot: '/repos/web', path: '/ah/worktrees/web/other', branch: 'asterism/other' };
  await fake.run('worktree.create', { ...where, base: 'HEAD', setup: {} });
  await fake.run('worktree.attach', { task: bare.id, ...where });
  await assert.rejects(scm.status(bare), /読めない/);
  seen.length = 0;
  await assert.rejects(scm.push(bare), /作業場所が表示と異なります/);
  await assert.rejects(scm.commitMessage(bare, { command: 'gen', exclude: [] }), /作業場所が表示と異なります/);
  assert.deepEqual(seen, []);
});

test('調査中のタスクは、記録が残っていても状態・削除の対象にしない（情報の欄・確認画面と同じくリポジトリ本体）。ID の無いタスク（作成の巻き戻し）は記録を引かずに付帯情報の場所を消す', async () => {
  const { core, fake } = spy();
  const w = new CoreWorktreeAdapter(core, resolve);
  const where = { repoRoot: '/repos/web', path: '/ah/worktrees/web/fix', branch: 'asterism/fix' };
  await fake.run('worktree.create', { ...where, base: 'HEAD', setup: {} });
  const deferred: Task = { ...task, launch: { ...launch, deferred: true } };
  await fake.run('worktree.attach', { task: deferred.id, ...where });
  assert.equal((await w.status(deferred)).worktreeExists, false);
  await w.removeWorktree(deferred, true);
  assert.equal((await fake.run('worktree.status', { ...where, task: deferred.id }) as { worktreeExists: boolean }).worktreeExists, true, '消さない');
  const runs: string[] = [];
  const watched = { ...core, run: (id: string, a: unknown) => (runs.push(id), core.run(id, a)) } as unknown as CorePort;
  await new CoreWorktreeAdapter(watched, resolve).removeWorktree({ repo, launch } as Task, true, true);
  assert.deepEqual(runs, ['worktree.remove']);
});

test('同じ場所を 2 つのタスクが記録していたら（旧版の記録）、どちらのタスクも、その場所もリポジトリ本体も使わずに断る', async () => {
  const { core, fake, seen } = spy();
  const w = new CoreWorktreeAdapter(core, resolve);
  const where = { repoRoot: '/repos/web', path: '/ah/worktrees/web/fix', branch: 'asterism/fix' };
  await fake.run('worktree.create', { ...where, base: 'HEAD', setup: {} });
  await fake.run('worktree.attach', { task: task.id, ...where });
  await fake.run('worktree.attach', { task: bare.id, ...where, branch: 'asterism/other' });
  const terminal = new CoreTerminalAdapter(core, w, async () => ({ foreground: null, detach: () => {} }));
  for (const t of [task, bare]) {
    await assert.rejects(new CoreScmAdapter(core, w).status(t), /別のタスクも関連付けている/);
    await assert.rejects(new CoreFileTreeAdapter(core, w).tree(t), /別のタスクも関連付けている/);
    await assert.rejects(terminal.cwd(t), /別のタスクも関連付けている/);
  }
  assert.deepEqual(seen, [], 'scm.* を呼ばない');
});

test('記録の場所が消えた・別のリポジトリが置き直した（worktree.get の exists が false）なら、その場所を読み書きしない', async () => {
  const { core, fake } = spy();
  const where = { repoRoot: '/repos/web', path: '/ah/worktrees/web/fix', branch: 'asterism/fix' };
  await fake.run('worktree.create', { ...where, base: 'HEAD', setup: {} });
  await fake.run('worktree.attach', { task: bare.id, ...where });
  const foreign = { ...core, run: async (id: string, a: unknown) => (id === 'worktree.get' ? { ...((await core.run(id, a)) as object), exists: false } : core.run(id, a)) } as unknown as CorePort;
  await assert.rejects(new CoreWorktreeAdapter(foreign, resolve).tree(bare), /ワークツリーがありません/);
  assert.equal((await new CoreWorktreeAdapter(core, resolve).tree(bare)).path, where.path);
});

test('記録の無い付帯情報の場所が、ワークツリーでない（消えた・別のリポジトリが置いた）なら、その場所を読み書きしない', async () => {
  const { core, fake, seen } = spy();
  const w = new CoreWorktreeAdapter(core, resolve);
  await assert.rejects(w.tree(task), /ワークツリーがありません/);
  await assert.rejects(new CoreScmAdapter(core, w).stage(task, ['a.ts'], true), /ワークツリーがありません/);
  assert.deepEqual(seen, [], 'scm.* を呼ばない');
  await made(fake);
  assert.deepEqual(await w.tree(task), { path: '/ah/worktrees/web/fix', base: null });
});
