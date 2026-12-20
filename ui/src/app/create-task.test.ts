import assert from 'node:assert/strict';
import test from 'node:test';
import type { RepoRef, Task, TaskLaunch } from '../domain/task.ts';
import { launchableProfile } from './agent-launch.ts';
import { createTask, TaskNotStartedError } from './create-task.ts';
import { createWorktreeLater } from './create-worktree-later.ts';

const repo: RepoRef = { name: 'web-app', root: '/r/web-app', git: true };
const launch: TaskLaunch = { branch: 'b', worktreeName: 'w', location: '/wt', model: null, effort: null, permission: 'normal', prompt: '', issue: null, mode: 'terminal' };
const created = { path: '/wt/w', base: { kind: 'ref', name: 'main' }, setup: { copied: [], linked: [], ran: [], error: null } };

/** 呼ばれた口を記録する、ports と tasks の代わり */
function fakeApp(over: { add?: () => Promise<Task>; set?: () => Promise<void>; record?: unknown; exists?: boolean; branch?: boolean } = {}) {
  const calls: string[] = [];
  const config = { worktree: { base_ref: 'main', setup: {} }, agents: { profiles: {} }, approval: {}, terminal: { profiles: {}, default_profile: 'zsh' } };
  const app = {
    ports: {
      config: {
        snapshot: async () => ({ config, rules: [] }),
        set: over.set ?? (async () => void calls.push('config.set')),
      },
      worktrees: {
        create: async () => (calls.push('create'), created),
        pathOf: async () => '/wt/w',
        attach: async () => void calls.push('attach'),
        status: async () => ({ uncommitted: 0, unpushed: 0, submoduleUnpushed: 0, submoduleUnknown: 0, worktreeExists: over.exists ?? true, branchExists: over.branch ?? false }),
        removeWorktree: async () => void calls.push('removeWorktree'),
        deleteBranch: async () => void calls.push('deleteBranch'),
      },
      core: { run: async (id: string) => (id === 'worktree.get' ? (over.record ?? null) : []) },
      conversations: { stop: async () => void calls.push('stop') },
    },
    tasks: {
      add: over.add ?? (async () => ({ id: 'web-app/a', repo, slug: 'a', title: 'A', agent: 'claude', launch }) as Task),
      setLaunch: async () => void calls.push('setLaunch'),
    },
    sessions: { retarget: () => void calls.push('retarget') },
    ui: { launchedPanels: 0 },
  };
  return { app: app as never, calls };
}

test('タスクを足せなかったら、作ったワークツリーとブランチを消して、元の理由で失敗する', async () => {
  const { app, calls } = fakeApp({ add: async () => Promise.reject(new Error('足せない')) });
  await assert.rejects(createTask(app, repo, 'A', 'claude', launch, 'a'), /^Error: 足せない$/);
  assert.deepEqual(calls, ['create', 'removeWorktree', 'deleteBranch']);
});

test('ワークツリー名に / や .. があれば、ワークツリーもタスクも作らない（ダイアログを通らない定期実行・後から作成でも）', async () => {
  const { app, calls } = fakeApp();
  await assert.rejects(createTask(app, repo, 'A', 'claude', { ...launch, worktreeName: '../x' }, 'a'), /ワークツリー名に \/ は使えません/);
  const task = { id: 'web-app/a', repo, slug: 'a', title: 'A', agent: 'claude', launch: { ...launch, deferred: true } } as Task;
  await assert.rejects(createWorktreeLater(app, task, { branch: 'b', worktreeName: '..', location: '/wt' }), /ワークツリー名に \. や \.\. は使えません/);
  assert.deepEqual(calls, []);
});

test('定期実行で雛形を展開した名前が空なら（{issue} だけの雛形）、ワークツリーもタスクも作らない', async () => {
  const { app, calls } = fakeApp();
  for (const blank of [{ worktreeName: '' }, { worktreeName: ' ' }, { branch: '' }, { location: '' }]) {
    await assert.rejects(createTask(app, repo, 'A', 'claude', { ...launch, ...blank }, 'a'), /空にできません/);
  }
  assert.deepEqual(calls, []);
});

test('調査のルールを書けなくても、タスクはできているので「作りました」と伝える', async () => {
  const { app } = fakeApp({ set: async () => Promise.reject(new Error('書けない')) });
  await assert.rejects(createTask(app, repo, 'A', 'claude', { ...launch, deferred: true }, 'a'), (e) => {
    // ダイアログはこの型を見て「作成できませんでした」を付けず、作り直しも止める
    assert.ok(e instanceof TaskNotStartedError);
    assert.match(e.message, /^タスクは作成しましたが.*書けない/);
    return true;
  });
});

test('前の試みのワークツリーの記録があっても、フォルダが消えていれば作り直す', async () => {
  const { app, calls } = fakeApp({ record: { path: '/wt/w', branch: 'b' }, exists: false });
  const task = { id: 'web-app/a', repo, slug: 'a', title: 'A', agent: 'claude', launch: { ...launch, deferred: true } } as Task;
  // エージェントの設定が無いので起動では断られるが、ワークツリーへの移行までは済む
  await assert.rejects(createWorktreeLater(app, task, { branch: 'b', worktreeName: 'w', location: '/wt' }), /エージェントを起動できませんでした/);
  // 調査のチャットは、止める前にワークツリーへ向け直す（送信の途中の起動がリポジトリ本体で起きないように）
  assert.deepEqual(calls.slice(0, 5), ['create', 'attach', 'retarget', 'stop', 'setLaunch']);
  // ブランチが残っていると作り直せないので、片付け方を伝えて、何も変えずに止める
  const left = fakeApp({ record: { path: '/wt/w', branch: 'b' }, exists: false, branch: true });
  await assert.rejects(createWorktreeLater(left.app, task, { branch: 'b', worktreeName: 'w', location: '/wt' }), /git branch -D b/);
  assert.deepEqual(left.calls, []);
});

test('起動できるのは、プロファイルにあって止めていないエージェントだけ', () => {
  const profiles = { claude: { enabled: true }, off: { enabled: false } };
  assert.equal(launchableProfile(profiles, 'claude'), profiles.claude);
  for (const name of ['off', 'missing', 'constructor']) assert.throws(() => launchableProfile(profiles, name), /agents\.profiles に無いか/, name);
});
