import assert from 'node:assert/strict';
import test from 'node:test';
import { terminalTitle } from '../../domain/panel.ts';
import type { Task, TaskLaunch } from '../../domain/task.ts';
import type { TerminalMessage } from '../../domain/terminal.ts';
import { FakeCoreAdapter } from '../fake/FakeCoreAdapter.ts';
import { CoreTerminalAdapter } from './CoreTerminalAdapter.ts';
import { CoreWorktreeAdapter } from './CoreWorktreeAdapter.ts';

const resolve = async (p: string) => p.replace('~/.asterism', '/ah');
const launch: TaskLaunch = { branch: 'asterism/fix', worktreeName: 'fix', location: '~/.asterism/worktrees/web', model: null, effort: null, permission: 'normal', prompt: '', issue: null, mode: 'chat' };
const repo = { name: 'web', root: '/repos/web', git: true };
const task: Task = { id: 'web/fix', repo, slug: 'fix', title: 'Fix', agent: 'claude', launch };
const demo: Task = { ...task, id: 'web/demo', launch: undefined };
const bytes = (s: string) => new TextEncoder().encode(s).buffer as ArrayBuffer;

/** 受け口（本物と同じく、同じ ID に何個でも付けられる）。付けると末尾が最初に届き、今の前面のコマンドを返す */
function fakeAttach(front: () => string | null = () => null) {
  const listeners = new Map<string, ((m: TerminalMessage) => void)[]>();
  const send = (id: string, m: TerminalMessage) => (listeners.get(id) ?? []).forEach((l) => l(m));
  const detached: string[] = [];
  const attach = async (id: string, on: (m: TerminalMessage) => void) => {
    listeners.set(id, [...(listeners.get(id) ?? []), on]);
    on(bytes('前の出力'));
    return { foreground: front(), detach: () => detached.push(id) };
  };
  return { attach, send, detached };
}

const opts = (run?: string) => ({ panel: 'terminal-2', program: '/bin/zsh', args: ['-f'], cols: 80, rows: 24, ...(run ? { run } : {}) });
const collect = () => {
  const got: (string | Uint8Array)[] = [];
  const titles: (string | null)[] = [];
  return { got, titles, sink: { data: (c: string | Uint8Array) => got.push(c), status: (f: string | null) => titles.push(f), exit: () => {} } };
};

test('開き直しても run は流さず、末尾と出力はバイトのまま、前面のコマンドで busy、キーで閉じる', async () => {
  const core = new FakeCoreAdapter();
  const { attach, send, detached } = fakeAttach();
  const t = new CoreTerminalAdapter(core, new CoreWorktreeAdapter(core, resolve), attach);
  const { got, sink } = collect();

  const s = await t.open(demo, opts('make deploy'), sink);
  assert.equal(new TextDecoder().decode(got[0] as Uint8Array), '前の出力', '付ける前までの末尾が最初に届く');
  const again = await t.open(demo, opts('make deploy'), sink); // タスクの切り替えで部品が作り直された
  assert.equal(await core.run('terminal.read', { id: 't1' }), 'make deploy\r\n', 'run は 1 回だけ');

  // 日本語の文字の途中で割れた塊も、そのままのバイトで渡す（xterm.js がつなぐ）
  const jp = new TextEncoder().encode('日本');
  send('t1', jp.slice(0, 4).buffer as ArrayBuffer);
  send('t1', jp.slice(4).buffer as ArrayBuffer);
  const last4 = got.slice(-4) as Uint8Array[]; // 付けた 2 つに同じ塊が届く
  assert.equal(new TextDecoder().decode(new Uint8Array([...last4[0], ...last4[2]])), '日本');

  assert.equal(s.busy(), false);
  send('t1', { kind: 'status', foreground: 'sleep' });
  assert.equal(s.busy(), true);
  send('t1', { kind: 'status', foreground: null });
  assert.equal(s.busy(), false);

  s.write('ls\r');
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(await core.run('terminal.read', { id: 't1' }), 'make deploy\r\nls\r');
  s.detach();
  again.detach();
  assert.deepEqual(detached, ['t1', 't1'], '外すだけ');
  assert.equal(((await core.run('terminal.list', {})) as unknown[]).length, 1, '外してもシェルは残る');

  await t.close(demo, 'terminal-2');
  assert.deepEqual(await core.run('terminal.list', {}), []);
  await t.close(demo, 'terminal-2'); // もう無くても失敗しない
});

test('動いている途中のまま開き直すと、最初から busy（閉じる前の確認を失わない）', async () => {
  const core = new FakeCoreAdapter();
  const t = new CoreTerminalAdapter(core, new CoreWorktreeAdapter(core, resolve), fakeAttach(() => 'pnpm').attach);
  const { titles, sink } = collect();
  const s = await t.open(demo, opts(), sink);
  assert.equal(s.busy(), true);
  assert.deepEqual(titles, ['pnpm'], 'タブ名の追従にも今の前面のコマンドを渡す');
  await t.closeTask(demo);
  assert.deepEqual(await core.run('terminal.list', {}), []);
});

test('作業フォルダ: ワークツリーを持つタスクはそのワークツリー（無ければエラー）、ほかはリポジトリのフォルダ', async () => {
  const core = new FakeCoreAdapter();
  const worktrees = new CoreWorktreeAdapter(core, resolve);
  const t = new CoreTerminalAdapter(core, worktrees, fakeAttach().attach);
  await assert.rejects(t.cwd(task), /ワークツリーがありません/, 'リポジトリ本体で動かさない');
  await worktrees.create(repo, launch, { base: 'HEAD', setup: {} });
  assert.equal(await t.cwd(task), '/ah/worktrees/web/fix');
  assert.equal(await t.cwd(demo), '/repos/web');
  await assert.rejects(t.cwd({ ...demo, repo: { name: 'x', git: true } }), /フォルダが見つかりません/);
});

test('タブ名: 前面でコマンドが動いていればテンプレートにその名前、無ければ元の名前', () => {
  assert.equal(terminalTitle('zsh 2', null, '{command}', 'zsh'), 'zsh 2');
  assert.equal(terminalTitle('zsh 2', 'vim', '{command}', 'zsh'), 'vim');
  assert.equal(terminalTitle('zsh 2', 'vim', '{profile}: {command}', 'zsh'), 'zsh: vim');
  assert.equal(terminalTitle('zsh 2', 'vim', '{nope}', 'zsh'), 'zsh 2');
});

test('何も動いていないシェルに付け直しても、タブ名を戻すために前面のコマンド（なし）を知らせる', async () => {
  const core = new FakeCoreAdapter();
  const t = new CoreTerminalAdapter(core, new CoreWorktreeAdapter(core, resolve), fakeAttach(() => null).attach);
  const { titles, sink } = collect();
  await t.open(demo, opts(), sink);
  assert.deepEqual(titles, [null]);
});

test('ユーザーコマンドの環境変数を足す。ASTERISM_ で始まるものは Asterism の値が勝つ', async () => {
  const core = new FakeCoreAdapter();
  const sent: Record<string, unknown>[] = [];
  const run = core.run.bind(core);
  core.run = async (id: string, args: Record<string, unknown> = {}) => (id === 'terminal.open' && sent.push(args), run(id, args));
  const t = new CoreTerminalAdapter(core, new CoreWorktreeAdapter(core, resolve), fakeAttach().attach);
  await t.open(demo, { ...opts(), env: { CLAUDE_CONFIG_DIR: '/c', ASTERISM_TASK: 'x', ASTERISM_AGENT: 'x' } }, collect().sink);
  const env = sent[0].env as Record<string, string>;
  assert.equal(env.CLAUDE_CONFIG_DIR, '/c');
  assert.equal(env.ASTERISM_TASK, 'web/demo');
  assert.equal(env.ASTERISM_AGENT, undefined, 'エージェントを起動しないタブには付けない');
  await t.open(demo, { ...opts(), panel: 'p2', agent: 'haiku' }, collect().sink);
  assert.equal((sent[1].env as Record<string, string>).ASTERISM_AGENT, 'haiku', '起動したプロファイルのキーをフックに渡す');
  assert.equal((sent[1].context as { agent?: string }).agent, 'haiku', 'フックと通知の規則は、タスクのエージェントではなく起動したプロファイルで判定する');
  assert.equal((sent[0].context as { agent?: string }).agent, 'claude', '起動しないタブはタスクのエージェント');
  assert.equal(sent[0].agent, undefined);
  await t.open(demo, { ...opts('/opt/bin/claude --model x'), panel: 'p3', agent: 'haiku' }, collect().sink);
  assert.equal(sent[2].agent, 'claude', 'agent.prompt が前面と比べる名前は、プロファイルのキーではなく起動したコマンドの名前');
});

test('作業フォルダを調べている間に閉じたタブは開かない（遅れて空のシェルがパネルを取らない）', async () => {
  const core = new FakeCoreAdapter();
  const sent: string[] = [];
  const run = core.run.bind(core);
  core.run = async (id: string, args: Record<string, unknown> = {}) => (sent.push(id), run(id, args));
  const t = new CoreTerminalAdapter(core, new CoreWorktreeAdapter(core, resolve), fakeAttach().attach);
  const opening = t.open(demo, opts(), collect().sink);
  await t.close(demo, 'terminal-2');
  await assert.rejects(opening, /閉じられた/);
  assert.ok(!sent.includes('terminal.open'));
  await t.open(demo, opts('claude'), collect().sink);
  assert.ok(sent.includes('terminal.open'), '閉じた後に開き直したものは開く');
});
