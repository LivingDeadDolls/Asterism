import assert from 'node:assert/strict';
import test from 'node:test';
import type { Task, TaskLaunch } from '../../domain/task.ts';
import type { CorePort } from '../../ports/CorePort.ts';
import { FakeCoreAdapter } from '../fake/FakeCoreAdapter.ts';
import { CoreConversationAdapter } from './CoreConversationAdapter.ts';

const task: Task = { id: 'web/fix', repo: { name: 'web', root: '/repos/web', git: true }, slug: 'fix', title: 'Fix', agent: 'claude' };
const spec = { program: '/bin/fake', args: ['--acp'], env: { A: '1' }, mcpServers: [{ name: 'web', command: 'npx', args: [], env: {} }] };
const noAttach = async () => () => {};

test('始めるときは、タスクのワークツリーと承認の文脈を core の agent.start に渡す。2 回目は起こさない', async () => {
  const fake = new FakeCoreAdapter();
  const seen: Record<string, unknown>[] = [];
  const core: CorePort = { ...fake, run: (id, args) => (id === 'agent.start' && seen.push(args as Record<string, unknown>), fake.run(id, args)) } as CorePort;
  const c = new CoreConversationAdapter(core, async () => '/wt/fix', noAttach);
  assert.deepEqual(await c.start(task, spec), { started: true });
  assert.deepEqual(await c.start(task, spec), { started: false });
  assert.equal(seen[0].cwd, '/wt/fix');
  assert.equal(seen[0].program, '/bin/fake');
  assert.deepEqual(seen[0].mcpServers, [{ name: 'web', command: 'npx', args: [], env: {} }], 'MCP サーバーも渡す');
  assert.deepEqual(seen[0].context, { repoRoot: '/repos/web', repoName: 'web', task: 'fix', agent: 'claude' });
  assert.deepEqual([seen[0].model, seen[0].effort], [null, null], '選んでいなければエージェントの既定');
  await c.send('web/fix', 'やって');
  assert.deepEqual(await c.pending(), []);
  await assert.rejects(c.answer(9, true), /9/);
});

test('タスクを作るときに選んだモデルと推論の強さを agent.start に渡す', async () => {
  const fake = new FakeCoreAdapter();
  const seen: Record<string, unknown>[] = [];
  const core: CorePort = { ...fake, run: (id, args) => (id === 'agent.start' && seen.push(args as Record<string, unknown>), fake.run(id, args)) } as CorePort;
  const launch: TaskLaunch = { branch: '', worktreeName: '', location: '', model: 'opus', effort: 'high', permission: 'normal', prompt: '', issue: null, mode: 'chat' };
  await new CoreConversationAdapter(core, async () => '/wt/fix', noAttach).start({ ...task, launch }, spec);
  assert.deepEqual([seen[0].model, seen[0].effort], ['opus', 'high']);
});

test('作業フォルダが決まらないタスクは、エージェントを起こさない', async () => {
  const fake = new FakeCoreAdapter();
  const c = new CoreConversationAdapter(fake, async () => Promise.reject(new Error('ワークツリーがありません')), noAttach);
  await assert.rejects(c.start(task, spec), /ワークツリー/);
  assert.deepEqual(await fake.run('agent.status', {}), []);
});

test('答えを待っている権限は、その会話のものだけ（番号は会話の中でだけ一意なので、別の会話の同じ番号を拾わない）', async () => {
  const core = { run: async () => [{ id: 2, session: 'web/other' }, { id: 3, session: 'web/fix' }] } as unknown as CorePort;
  const c = new CoreConversationAdapter(core, async () => '/w', noAttach);
  assert.deepEqual(await c.pending('web/fix'), [3]);
  assert.deepEqual(await c.pending('web/none'), []);
});

test('止めるのは動いている会話だけ（動いていなければ何もしないで成功する）', async () => {
  const fake = new FakeCoreAdapter();
  const c = new CoreConversationAdapter(fake, async () => '/wt/fix', noAttach);
  await c.stop('web/fix');
  await c.start(task, spec);
  await c.stop('web/fix');
  assert.deepEqual(await fake.run('agent.status', {}), []);
});
