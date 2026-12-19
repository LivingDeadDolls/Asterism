import assert from 'node:assert/strict';
import test from 'node:test';
import type { Task } from '../domain/task.ts';
import { codexSessionOf, researchOf } from './create-worktree-later.ts';

const s = (id: string, title: string, agent = 'codex') => ({ agent, id, title, updated: 0, messages: 2 });

test('Codex の調査のセッションは、最初の指示で始まったものが 1 つだけのときに引き継ぐ', () => {
  const prompt = '  ログインの\n不具合を調べて ';
  assert.equal(codexSessionOf([s('a', '別の作業'), s('b', 'ログインの 不具合を調べて')], prompt), 'b', '空白の違いは比べない（一覧の名前は空白を詰める）');
  assert.equal(codexSessionOf([s('b', 'ログインの 不具合を調べて'), s('c', 'ログインの 不具合を調べて')], prompt), undefined, '同じ指示のセッションが複数あれば、取り違えないよう引き継がない');
  assert.equal(codexSessionOf([s('d', 'ログインの 不具合を調べて', 'claude')], prompt), undefined, 'Codex のものだけ');
  assert.equal(codexSessionOf([s('e', '')], ''), undefined, '指示なしで起動した調査は引けない');
  const long = 'あ'.repeat(200);
  assert.equal(codexSessionOf([s('f', 'あ'.repeat(120))], long), 'f', '一覧の名前は 120 文字で切ってある');
});

test('調査の Codex の会話は、フックがターミナルに記録したセッション ID で引く（同じ指示の古いセッションがあっても取り違えない）', async () => {
  const prompt = 'ログインの不具合を調べて';
  const calls: string[] = [];
  const run = async (id: string, a: { id?: string }) => {
    calls.push(id);
    if (id === 'terminal.list') return [{ task: 'web-app/t', agentSession: { agent: 'codex', id: 'new' } }];
    if (id === 'agentHistory.list') return [s('old', prompt)];
    if (id === 'agentHistory.transcript') return `会話 ${a.id}`;
  };
  const app = { ports: { core: { run }, config: { snapshot: async () => ({ config: { agents: { profiles: { codex: {} } } } }) } } } as unknown as Parameters<typeof researchOf>[0];
  const task = { id: 'web-app/t', slug: 't', kind: 'task', agent: 'codex', repo: { root: '/w/web-app', name: 'web-app' }, launch: { mode: 'terminal', prompt, deferred: true } } as unknown as Task;
  assert.deepEqual(await researchOf(app, task), { transcript: '会話 new' });
  assert.ok(!calls.includes('agentHistory.list'), '記録した ID があれば、履歴の題名では探さない');
});
