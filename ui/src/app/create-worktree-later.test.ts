import assert from 'node:assert/strict';
import test from 'node:test';
import { codexSessionOf } from './create-worktree-later.ts';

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
