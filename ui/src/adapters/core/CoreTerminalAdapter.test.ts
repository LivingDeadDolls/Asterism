import assert from 'node:assert/strict';
import test from 'node:test';
import type { Task, TaskLaunch } from '../../domain/task.ts';
import type { TerminalMessage } from '../../domain/terminal.ts';
import { FakeCoreAdapter } from '../fake/FakeCoreAdapter.ts';
import { CoreTerminalAdapter } from './CoreTerminalAdapter.ts';
import { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';

const resolve = async (p: string) => p.replace('~/.asterism', '/ah');
const launch: TaskLaunch = { branch: 'asterism/fix', worktreeName: 'fix', location: '~/.asterism/worktrees/web', model: null, effort: null, permission: 'normal', prompt: '', issue: null, mode: 'chat' };
const repo = { name: 'web', root: '/repos/web', git: true };
const task: Task = { id: 'web/fix', repo, slug: 'fix', title: 'Fix', agent: 'claude', launch };

/** 受け口: 付けた ID ごとに、付けたもの全部に届ける関数を覚える（本物と同じく、同じ ID に何個でも付けられる） */
function fakeAttach() {
  const listeners = new Map<string, ((m: TerminalMessage) => void)[]>();
  const sinks = { get: (id: string) => (m: TerminalMessage) => (listeners.get(id) ?? []).forEach((l) => l(m)) };
  const detached: string[] = [];
  const attach = async (id: string, on: (m: TerminalMessage) => void) => {
    listeners.set(id, [...(listeners.get(id) ?? []), on]);
    return { tail: [...new TextEncoder().encode('前の出力')], detach: () => detached.push(id) };
  };
  return { attach, sinks, detached };
}

const opts = (run?: string) => ({ panel: 'terminal-2', program: '/bin/zsh', args: ['-f'], cols: 80, rows: 24, ...(run ? { run } : {}) });

test('開き直しても run は流さず、末尾と出力はバイトのまま、前面のコマンドで busy、閉じると止める', async () => {
  const core = new FakeCoreAdapter();
  const worktrees = new CoreWorktreeAdapter(core, resolve);
  const { attach, sinks, detached } = fakeAttach();
  const t = new CoreTerminalAdapter(core, worktrees, attach);
  const got: (string | Uint8Array)[] = [];
  const sink = { data: (c: string | Uint8Array) => got.push(c), status: () => {}, exit: () => {} };

  const s = await t.open(task, opts('make deploy'), sink);
  assert.equal(new TextDecoder().decode(got[0] as Uint8Array), '前の出力', '付ける前までの末尾');
  const open2 = await t.open(task, opts('make deploy'), sink); // タスクの切り替えで部品が作り直された
  assert.equal(await core.run('terminal.read', { id: 't1' }), 'make deploy\r\n', 'run は 1 回だけ');
  assert.deepEqual((await core.run('terminal.list', {})) as unknown[], [
    { id: 't1', task: 'web/fix', panel: 'terminal-2', pid: null, foreground: null, busy: false, exited: false },
  ]);

  // 日本語の文字の途中で割れた塊も、そのままのバイトで渡す（xterm.js がつなぐ）
  const bytes = [...new TextEncoder().encode('日本')];
  sinks.get('t1')!({ kind: 'data', bytes: bytes.slice(0, 4) });
  sinks.get('t1')!({ kind: 'data', bytes: bytes.slice(4) });
  // 付けた 2 つ（s と open2）に同じ塊が届くので、最後の 4 つは「前半・前半・後半・後半」
  const tail4 = got.slice(-4) as Uint8Array[];
  const joined = new Uint8Array([...tail4[0], ...tail4[2]]);
  assert.equal(new TextDecoder().decode(joined), '日本');

  assert.equal(s.busy(), false);
  sinks.get('t1')!({ kind: 'status', foreground: 'sleep' });
  assert.equal(s.busy(), true);
  sinks.get('t1')!({ kind: 'status', foreground: null });
  assert.equal(s.busy(), false);

  s.write('ls\r');
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(await core.run('terminal.read', { id: 't1' }), 'make deploy\r\nls\r');
  s.detach();
  open2.detach();
  assert.deepEqual(detached, ['t1', 't1'], '外すだけ');
  assert.equal(((await core.run('terminal.list', {})) as unknown[]).length, 1, '外してもシェルは残る');

  await t.close(task, 'terminal-2');
  assert.deepEqual(await core.run('terminal.list', {}), []);
});

test('作業フォルダは、ワークツリーがあればそこ、なければリポジトリのフォルダ', async () => {
  const core = new FakeCoreAdapter();
  const worktrees = new CoreWorktreeAdapter(core, resolve);
  const t = new CoreTerminalAdapter(core, worktrees, fakeAttach().attach);
  assert.equal(await t.cwd(task), '/repos/web', 'まだワークツリーが無い');
  await worktrees.create(repo, launch, { base: 'HEAD', setup: {} });
  assert.equal(await t.cwd(task), '/ah/worktrees/web/fix');
  await assert.rejects(t.cwd({ ...task, launch: undefined, repo: { name: 'x', git: true } }), /フォルダが分かりません/);
});
