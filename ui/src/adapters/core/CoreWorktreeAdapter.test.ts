import assert from 'node:assert/strict';
import test from 'node:test';
import type { Task, TaskLaunch } from '../../domain/task.ts';
import { baseOf } from '../../domain/worktree-status.ts';
import { FakeCoreAdapter } from '../fake/FakeCoreAdapter.ts';
import { CoreTaskInfoAdapter } from './CoreTaskInfoAdapter.ts';
import type { RepoGitPort } from '../../ports/RepoGitPort.ts';

// 今のブランチを聞かれたら develop と答える git（起動した直後でプロジェクトのブランチをまだ読んでいないとき用）
const git: RepoGitPort = { isGit: async () => true, branch: async () => 'develop', available: async () => true, init: async () => {} };
import { CoreWorktreeAdapter, NO_WORKTREE } from './CoreWorktreeAdapter.ts';

// ~/.asterism を ASTERISM_HOME（ここでは /ah）に読み替える、src-tauri の path_resolve の代わり。相対パスは断る
const resolve = async (p: string) => {
  if (p.startsWith('~/.asterism')) return p.replace('~/.asterism', '/ah');
  if (p.startsWith('/')) return p;
  throw new Error(`${p} を絶対パスにできません`);
};
const launch: TaskLaunch = { branch: 'asterism/fix', worktreeName: 'fix', location: '~/.asterism/worktrees/web', model: null, effort: null, permission: 'normal', prompt: '', issue: null, mode: 'chat' };
const repo = { name: 'web', root: '/repos/web', git: true };
const task = (over: Partial<Task> = {}): Task => ({ id: 'web/fix', repo, slug: 'fix', title: 'Fix', agent: 'claude', launch, ...over });

test('作る → 結び付ける → 状態 → ワークツリーを消す → ブランチを消す、が core のコマンドに正しい引数で届く', async () => {
  const core = new FakeCoreAdapter();
  const w = new CoreWorktreeAdapter(core, resolve);
  const info = new CoreTaskInfoAdapter(w, git);

  const made = await w.create(repo, launch, { base: 'origin/HEAD', setup: {} });
  assert.equal(made.path, '/ah/worktrees/web/fix', '~/.asterism を読み替えた絶対パス');
  await assert.rejects(w.create(repo, launch, { base: 'origin/HEAD', setup: {} }), /はすでに存在します/, 'core のエラーの文がそのまま届く');

  await w.attach(task(), baseOf(made.base));
  assert.deepEqual(await core.run('worktree.get', { task: 'web/fix' }), { repoRoot: '/repos/web', path: '/ah/worktrees/web/fix', branch: 'asterism/fix', base: '0000000' }, '分岐元のコミットも覚える');
  assert.deepEqual(await w.status(task()), { ...NO_WORKTREE, worktreeExists: true, branchExists: true });
  assert.deepEqual(await info.info(task()), { branch: 'asterism/fix', worktree: 'fix', location: '/ah/worktrees/web/fix', machine: { name: 'この Mac', kind: 'local' } });

  await w.removeWorktree(task(), false);
  assert.equal((await info.info(task())).worktree, 'fix（削除済み）');
  await w.deleteBranch(task(), true, true);
  assert.deepEqual(await w.status(task()), NO_WORKTREE);
  assert.equal((await info.info(task())).branch, 'asterism/fix（削除済み）');
});

test('CLI で別のワークツリーを結び付け直したタスクは、状態・後片付け・削除・ブランチの削除も、情報の欄と同じ結び付けた場所に届く', async () => {
  const core = new FakeCoreAdapter();
  const w = new CoreWorktreeAdapter(core, resolve);
  const other = { ...launch, branch: 'asterism/other', worktreeName: 'other' };
  await w.create(repo, launch, { base: 'origin/HEAD', setup: {} });
  await w.create(repo, other, { base: 'origin/HEAD', setup: {} });
  await core.run('worktree.attach', { task: 'web/fix', repoRoot: '/repos/web', path: '/ah/worktrees/web/other', branch: 'asterism/other' });
  assert.equal((await new CoreTaskInfoAdapter(w, git).info(task())).location, '/ah/worktrees/web/other');
  const seen: [string, unknown][] = [];
  const run = core.run.bind(core);
  core.run = async (id: string, args: unknown) => {
    seen.push([id, args]);
    return run(id, args);
  };
  await w.status(task());
  await w.teardown(task(), ['make clean']);
  await w.removeWorktree(task(), true);
  await w.deleteBranch(task(), true, false);
  const at = seen.filter(([id]) => id !== 'worktree.get').map(([id, a]) => [id, (a as { path?: string }).path, (a as { branch: string }).branch]);
  assert.deepEqual(at, [
    ['worktree.status', '/ah/worktrees/web/other', 'asterism/other'],
    ['worktree.teardown', '/ah/worktrees/web/other', 'asterism/other'],
    ['worktree.remove', '/ah/worktrees/web/other', 'asterism/other'],
    ['worktree.deleteBranch', undefined, 'asterism/other'],
  ]);
});

test('状態を読めないときと、ワークツリーを持たないタスクは「無い」を返し、失敗させない', async () => {
  const w = new CoreWorktreeAdapter(new FakeCoreAdapter(), resolve);
  const quiet = console.error;
  console.error = () => {};
  try {
    assert.deepEqual(await w.status(task({ launch: { ...launch, location: 'relative/dir' } })), NO_WORKTREE, '場所が相対パス');
    assert.deepEqual(await w.status(task({ repo: { name: 'web', git: true } })), NO_WORKTREE, 'プロジェクトのフォルダが分からない');
    const rel = await new CoreTaskInfoAdapter(w, git).info(task({ launch: { ...launch, location: 'relative/dir' } }));
    assert.deepEqual([rel.worktree, rel.location], ['fix（削除済み）', 'relative/dir/fix'], '情報の欄は書いたままの場所で出す');
  } finally {
    console.error = quiet;
  }
  assert.deepEqual(await w.status(task({ launch: undefined })), NO_WORKTREE, 'デモの固定データ');
  await w.removeWorktree(task({ launch: undefined }), true); // 何もしない
  const info = await new CoreTaskInfoAdapter(w, git).info(task({ launch: undefined, repo: { ...repo, branch: 'main' } }));
  assert.deepEqual([info.branch, info.worktree, info.location], ['main', 'main', '/repos/web'], 'git のプロジェクトに「git なし」と出さない。本体（main のワークツリー）で動く');
  const fresh = await new CoreTaskInfoAdapter(w, git).info(task({ launch: undefined }));
  assert.equal(fresh.branch, 'develop', 'プロジェクトのブランチをまだ読んでいなければ、その場で git に聞く');
});

test('tree: ワークツリーのタスクはワークツリー、それ以外はリポジトリ本体（HEAD と比べる）。git でない・フォルダの分からないプロジェクトは断る', async () => {
  const w = new CoreWorktreeAdapter(new FakeCoreAdapter(), resolve);
  await assert.rejects(w.tree(task()), /ワークツリーがありません/, '付帯情報の場所にワークツリーが無い');
  await w.create(repo, launch, { base: 'HEAD', setup: {} });
  assert.deepEqual(await w.tree(task()), { path: '/ah/worktrees/web/fix', base: null });
  assert.deepEqual(await w.tree(task({ kind: 'repo', launch: undefined })), { path: '/repos/web', base: null });
  // CLI の task.add で付帯情報なしに足したタスク: ターミナルの作業フォルダと同じリポジトリ本体（見本の表示にしない）
  assert.deepEqual(await w.tree(task({ launch: undefined })), { path: '/repos/web', base: null });
  assert.deepEqual(await w.tree(task({ launch: undefined, repo: { name: 'web', root: '/repos/web' } })), { path: '/repos/web', base: null }, 'git か調べていないプロジェクト');
  await assert.rejects(w.tree(task({ repo: { ...repo, git: false } })), /git で管理されていません/);
  await assert.rejects(w.tree(task({ kind: 'repo', launch: undefined, repo: { ...repo, git: false } })), /git で管理されていません/);
  await assert.rejects(w.tree(task({ launch: undefined, repo: { name: 'web', git: true } })), /フォルダが見つかりません/);
});

test('後片付けはワークツリーのパスとコマンドを core に渡し、コマンドが無ければ呼ばない', async () => {
  const core = new FakeCoreAdapter();
  const sent: unknown[] = [];
  const run = core.run.bind(core);
  core.run = async (id: string, args: Record<string, unknown> = {}) => (id === 'worktree.teardown' && sent.push(args), run(id, args));
  const w = new CoreWorktreeAdapter(core, resolve);
  await w.create(repo, launch, { base: 'origin/HEAD', setup: {} });
  await w.teardown(task(), []);
  await w.teardown(task(), ['make stop']);
  // ブランチとタスクも渡す（同じ場所を別のタスクが使い直していたら、そちらで流さない）
  assert.deepEqual(sent, [{ repoRoot: '/repos/web', path: '/ah/worktrees/web/fix', branch: 'asterism/fix', task: 'web/fix', commands: ['make stop'] }]);
});

test('状態・削除・ブランチの削除・記録の無いタスクの場所は、タスクの ID を付けて core に聞く（別のタスクのワークツリーを自分のものとして扱わない）', async () => {
  const core = new FakeCoreAdapter();
  const sent: [string, unknown][] = [];
  const run = core.run.bind(core);
  core.run = async (id: string, args: Record<string, unknown> = {}) => (id.startsWith('worktree.') && sent.push([id, args.task]), run(id, args));
  const w = new CoreWorktreeAdapter(core, resolve);
  await w.create(repo, launch, { base: 'origin/HEAD', setup: {} });
  await w.tree(task());
  await w.status(task());
  await w.removeWorktree(task(), false);
  await w.deleteBranch(task(), true, true);
  assert.deepEqual(
    sent.filter(([id]) => !['worktree.create', 'worktree.get'].includes(id)),
    [['worktree.status', 'web/fix'], ['worktree.status', 'web/fix'], ['worktree.remove', 'web/fix'], ['worktree.deleteBranch', 'web/fix']],
  );
});
