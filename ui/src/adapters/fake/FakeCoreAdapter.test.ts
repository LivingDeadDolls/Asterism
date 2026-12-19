import assert from 'node:assert/strict';
import test from 'node:test';
import type { CoreEvent } from '../../domain/core-event.ts';
import { FakeCoreAdapter } from './FakeCoreAdapter.ts';

const t = (id: string) => ({ id, project: id.split('/')[0], title: id });

test('Rust が書き出した core のコマンドを、偽の core がすべて実装している', async () => {
  const core = new FakeCoreAdapter();
  await core.run('task.seed', { tasks: [t('p/a'), t('p/b')] });
  // ID の名前順に試すので、閉じるターミナルは先に開き、消すブランチは先に作ってワークツリーだけ外しておく
  await core.run('terminal.open', { task: 'p/a', panel: 'closing', cwd: '/w/a', program: '/bin/sh' });
  await core.run('agent.start', { session: 'p/a', program: '/bin/fake', cwd: '/w/a' });
  await core.run('agent.start', { session: 'p/b', program: '/bin/fake', cwd: '/w/a' });
  await core.run('terminal.open', { task: 'p/a', panel: 'terminal', cwd: '/w/a', program: '/bin/sh' });
  await core.run('worktree.create', { repoRoot: '/r', path: '/w/b', branch: 'asterism/b' });
  await core.run('worktree.remove', { repoRoot: '/r', path: '/w/b' });
  const args: Record<string, Record<string, unknown>> = {
    'project.seed': { projects: [{ name: 'p', root: '/w/p' }] },
    'task.add': { project: 'p', title: 'x' },
    'task.markDone': { task: 'p/a' },
    'task.reopen': { task: 'p/a' },
    'task.move': { task: 'p/a', to: 'p/b' },
    'task.seed': { tasks: [] },
    'task.list': {},
    'project.add': { root: '/w/q' },
    'project.list': {},
    'project.remove': { project: 'q' },
    'layout.list': {},
    'layout.save': { key: 'p/a', layout: { grid: 1 } },
    'layout.forget': { key: 'p/a' },
    'session.append': { session: 'p/a', rows: [{ kind: 'user', entry: { text: 'x' } }] },
    'session.events': { session: 'p/a' },
    'session.list': {},
    'worktree.create': { repoRoot: '/r', path: '/w/a', branch: 'asterism/a' },
    'worktree.attach': { task: 'p/a', repoRoot: '/r', path: '/w/a', branch: 'asterism/a' },
    'worktree.get': { task: 'p/a' },
    'terminal.open': { task: 'p/a', panel: 'terminal', cwd: '/w/a', program: '/bin/sh' },
    'terminal.write': { id: 't2', data: 'echo hi\r' },
    'terminal.read': { id: 't2' },
    'terminal.resize': { id: 't2', cols: 80, rows: 24 },
    'terminal.list': {},
    'terminal.ports': { task: 'web/a' },
    'scm.search': { path: '/w/a', query: 'x' },
    'terminal.which': { commands: ['claude'] },
    'terminal.saved': { task: 'web/a', panel: 'p' },
    'agentHistory.list': { cwd: '/w/a' },
    'agentHistory.transcript': { cwd: '/w/a', agent: 'claude', id: 's' },
    'agentHistory.subagentTranscript': { path: '/w/a/subagents/agent-a1.jsonl' },
    'scm.stage': { path: '/w/a', files: ['a.ts'] },
    'scm.create': { path: '/w/a', file: 'src/new.ts' },
    'scm.rename': { path: '/w/a', from: 'a.ts', to: 'b.ts' },
    'scm.unstage': { path: '/w/a', files: ['a.ts'] },
    'forge.checks': { path: '/w/a' },
    'forge.authStatus': {},
    'forge.issue': { path: '/w/a', ref: '1' },
    'terminal.clearResumable': { id: 't2' },
    'terminal.wait': { id: 't2', timeoutMs: 10 },
    'agent.prompt': { terminal: 't2', text: 'x' },
    'agent.targets': { task: 'web/a' },
    'agent.wait': { terminal: 't2', timeoutMs: 10 },
    'terminal.close': { id: 't1' },
    'terminal.closeTask': { task: 'p/zzz' },
    'terminal.agentReport': { id: 't2', event: 'stop' },
    'task.remove': { task: 'p/b' },
    'task.setMeta': { task: 'p/a', key: 'pr', value: { number: 1, url: 'u', state: 'open' } },
    'task.editMetaList': { task: 'p/a', key: 'reviewNotes', put: { id: 'n1', text: 'x' } },
    'agent.start': { session: 'p/a', program: '/bin/fake', cwd: '/w/a' },
    'agent.send': { session: 'p/a', text: 'hi' },
    'agent.cancel': { session: 'p/a' },
    'agent.pending': {},
    'agent.status': {},
    'agent.stop': { session: 'p/b' },
    'agent.answer': { id: 1, allow: true },
    'worktree.status': { repoRoot: '/r', path: '/w/a', branch: 'asterism/a' },
    'worktree.remove': { repoRoot: '/r', path: '/w/a' },
    'worktree.teardown': { repoRoot: '/r', path: '/w/a', commands: [] },
    'worktree.deleteBranch': { repoRoot: '/r', branch: 'asterism/b' },
    'scm.changes': { path: '/w/a', base: 'main' },
    'scm.diff': { path: '/w/a', file: 'src/a.ts' },
    'scm.status': { path: '/w/a' },
    'scm.commit': { path: '/w/a', message: 'fix' },
    'scm.push': { path: '/w/a' },
    'scm.files': { path: '/w/a' },
    'scm.resolve': { path: '/w/a', file: 'a.ts', take: 'ours' },
    'scm.abort': { path: '/w/a' },
    'scm.commitMessage': { path: '/w/a', command: 'claude -p' },
    'scm.continue': { path: '/w/a' },
    'forge.prStatus': { path: '/w/a' },
    'forge.issues': { path: '/r' },
    'forge.prCreate': { path: '/w/a', title: 'Fix' },
  };
  for (const spec of await core.commands()) {
    assert.ok(args[spec.id], `${spec.id} の試し方をこのテストに足す`);
    // 答えを待つ権限が無いときの agent.answer は、失敗するのが正しい（Rust と同じ）
    if (spec.id === 'agent.answer') await assert.rejects(core.run(spec.id, args[spec.id]), /見つかりません/);
    // 偽の core の作業ツリーには変更が無いので、コミットは失敗するのが正しい（git と同じ）
    else if (spec.id === 'scm.commit' || spec.id === 'scm.commitMessage') await assert.rejects(core.run(spec.id, args[spec.id]), /変更がありません/);
    else if (spec.id === 'forge.prCreate') await assert.rejects(core.run(spec.id, args[spec.id]), /GitHub が無い/);
    // 衝突も途中の操作も無いので、解決・中止・続けるは断るのが正しい（git と同じ）
    else if (spec.id === 'scm.resolve') await assert.rejects(core.run(spec.id, args[spec.id]), /競合していません/);
    else if (spec.id === 'scm.abort' || spec.id === 'scm.continue') await assert.rejects(core.run(spec.id, args[spec.id]), /ありません/);
    else await assert.doesNotReject(core.run(spec.id, args[spec.id]), spec.id);
  }
});

test('Rust と同じ動き: seed は何度渡しても並びと対応済みを変えない、並べ替えの規則、slug の重なり', async () => {
  const core = new FakeCoreAdapter();
  await core.run('project.seed', { projects: [{ name: 'p', root: '/w/p' }, { name: 'q', root: '/w/q' }] });
  const events: CoreEvent[] = [];
  core.onEvent((e) => events.push(e));
  await core.run('task.seed', { tasks: [t('p/a'), t('p/b'), t('p/c')] });
  await core.run('task.move', { task: 'p/a', to: 'p/c' });
  await core.run('task.markDone', { task: 'p/b', cleanup: 'worktree' });
  await core.run('task.seed', { tasks: [t('p/a'), t('p/b'), t('p/c')] });
  const list = (await core.run('task.list', {})) as { id: string; done: boolean }[];
  assert.deepEqual(list.map((x) => x.id), ['p/c', 'p/a', 'p/b']);
  assert.deepEqual(list.map((x) => x.done), [false, false, true]);
  assert.deepEqual(events.slice(3), [
    { type: 'taskOrderChanged', order: ['p/b', 'p/c', 'p/a'] },
    { type: 'taskMarkedDone', task: 'p/b', cleanup: 'worktree' },
  ]);
  assert.deepEqual(await core.run('task.add', { project: 'p', title: 'x', slug: 'a' }), { id: 'p/a-2', project: 'p', title: 'x' });
  await assert.rejects(core.run('task.add', { project: 'none', title: 'x' }), /が見つかりません/);
  // ブラウザ版（プロジェクトを偽の core に載せない）では、一覧が空なので確かめない
  assert.deepEqual(await new FakeCoreAdapter().run('task.add', { project: 'web-app', title: 'x' }), { id: 'web-app/x', project: 'web-app', title: 'x' });
  await assert.rejects(core.run('task.reopen', { task: 'p/none' }), /が見つかりません/);
  for (const bad of ['a/b', '@repo', 'API', '']) await assert.rejects(core.run('task.add', { project: 'p', title: 'x', slug: bad }), /slug/, bad);
  // slug を省くとタイトルから作る。Rust と同じく NFKC をかけない（全角英数字は英数字にしない）
  assert.deepEqual(await core.run('task.add', { project: 'q', title: 'ＡＢＣ' }), { id: 'q/task', project: 'q', title: 'ＡＢＣ' });
  assert.deepEqual(await core.run('task.add', { project: 'q', title: 'Fix ログイン 2' }), { id: 'q/fix-2', project: 'q', title: 'Fix ログイン 2' });
});

test('Rust と同じ動き: task.add の meta を保存して task.list で返す（ないタスクには出さない）', async () => {
  const core = new FakeCoreAdapter();
  await core.run('project.seed', { projects: [{ name: 'p', root: '/w/p' }, { name: 'q', root: '/w/q' }] });
  const meta = { agent: 'codex', issues: [{ number: 1 }] };
  await core.run('task.add', { project: 'p', title: 'a', meta });
  await core.run('task.add', { project: 'p', title: 'b' });
  const list = (await core.run('task.list', {})) as { meta?: unknown }[];
  assert.deepEqual(list[0].meta, meta);
  assert.equal('meta' in list[1], false);
  await assert.rejects(core.run('task.add', { project: 'p', title: 'c', meta: [1] }), /meta/);
});

test('Rust と同じ動き: task.editMetaList は 1 件ずつ足し・置き換え、中身まで等しいものだけ消す', async () => {
  const core = new FakeCoreAdapter();
  await core.run('project.seed', { projects: [{ name: 'p', root: '/w/p' }] });
  await core.run('task.add', { project: 'p', title: 'a', meta: { agent: 'codex' } });
  const edit = (a: Record<string, unknown>) => core.run('task.editMetaList', { task: 'p/a', key: 'notes', ...a });
  const n1 = { id: 'n1', text: '直す' };
  const n1b = { text: '直す（追記）', id: 'n1' };
  await edit({ put: n1 });
  await edit({ put: { id: 'n2', text: 'x' } });
  assert.deepEqual(await edit({ put: n1b }), [n1b, { id: 'n2', text: 'x' }]);
  assert.deepEqual(await edit({ remove: [n1, { text: 'x', id: 'n2' }] }), [n1b], 'キーの順は見ない。書き換えた n1 は残る');
  await edit({ remove: [n1b] });
  assert.deepEqual(((await core.run('task.list', {})) as { meta?: unknown }[])[0].meta, { agent: 'codex' });
  await assert.rejects(edit({ put: { text: 'id なし' } }), /id/);
});

test('Rust と同じ動き: プロジェクトの seed・add・remove（外したものは seed で戻らず、足し直すと戻る）', async () => {
  const core = new FakeCoreAdapter();
  const demo = { projects: [{ name: 'web-app', root: '/d/web-app' }, { name: 'cli-tool', root: '/d/cli-tool' }] };
  await core.run('project.seed', demo);
  assert.deepEqual(await core.run('project.add', { root: '/other/web-app/' }), { name: 'web-app-2', root: '/other/web-app' });
  await core.run('project.remove', { project: 'cli-tool' });
  await core.run('project.seed', demo);
  assert.deepEqual(((await core.run('project.list', {})) as { name: string }[]).map((p) => p.name), ['web-app', 'web-app-2']);
  assert.deepEqual(await core.run('project.add', { root: '/d/cli-tool' }), { name: 'cli-tool', root: '/d/cli-tool' });
  await assert.rejects(core.run('project.remove', { project: 'nope' }), /が見つかりません/);
  await assert.rejects(core.run('project.add', { root: 'relative' }), /絶対パス/);
  await assert.rejects(core.run('project.seed', { projects: [{ name: 'a/b', root: '/x' }] }), /使えません/);
});

test('Rust と同じ動き: プロジェクトの一覧が変わったときだけ projectsChanged を出す', async () => {
  const core = new FakeCoreAdapter();
  const seen: string[] = [];
  core.onEvent((e) => seen.push(e.type));
  const demo = { projects: [{ name: 'web-app', root: '/d/web-app' }] };
  await core.run('project.seed', demo);
  await core.run('project.seed', demo);
  await core.run('project.list', {});
  await core.run('project.remove', { project: 'web-app' });
  assert.deepEqual(seen, ['projectsChanged', 'projectsChanged']);
});

test('Rust と同じ動き: worktree.attach は worktreeChanged を出す（画面が情報の欄とソース管理を読み直す）', async () => {
  const core = new FakeCoreAdapter();
  const seen: CoreEvent[] = [];
  core.onEvent((e) => seen.push(e));
  await core.run('worktree.attach', { task: 'p/a', repoRoot: '/r', path: '/w/a', branch: 'asterism/a' });
  assert.deepEqual(seen, [{ type: 'worktreeChanged', task: 'p/a' }]);
});

test('Rust と同じ動き: ファイルの作成・名前の変更は、作業ツリーの外と .git を断る', async () => {
  const core = new FakeCoreAdapter();
  for (const file of ['../x', '/etc/x', 'a/../../x', '', '.git/hooks/pre-commit', 'sub/.GIT']) {
    await assert.rejects(core.run('scm.create', { path: '/w', file }), /相対パス/);
    await assert.rejects(core.run('scm.rename', { path: '/w', from: 'a.ts', to: file }), /相対パス/);
  }
  assert.equal(await core.run('scm.create', { path: '/w', file: 'src/.gitignore' }), null);
});
