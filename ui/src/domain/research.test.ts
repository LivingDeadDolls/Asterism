import assert from 'node:assert/strict';
import { test } from 'node:test';
import { chatTranscript, handoffPrompt, HANDOFF_MAX, isReadOnlyRule, launchPrompt, READ_ONLY_RULES, RESEARCH_NOTE } from './research.ts';

const issue = { number: 1, title: 't', body: '本文', state: 'open', url: 'https://github.com/o/r/issues/1', repo: 'o/r', projectRepo: 'o/r' };

test('launchPrompt は Issue・利用者の指示・調査の指示を、あるものだけつなぐ', () => {
  assert.equal(launchPrompt({ issue: null, prompt: ' ', deferred: false }), '');
  assert.equal(launchPrompt({ issue, prompt: '急いで', deferred: false }), 'https://github.com/o/r/issues/1\n\n本文\n\n急いで');
  assert.equal(launchPrompt({ issue: null, prompt: '', deferred: true }), RESEARCH_NOTE);
  assert.equal(launchPrompt({ issue: null, prompt: '', deferred: true, title: 'ログインが遅い' }), `ログインが遅い\n\n${RESEARCH_NOTE}`, '調査でタスク名だけなら、それを調べる対象にする');
  assert.equal(launchPrompt({ issue: null, prompt: '', deferred: false, title: 'ログインが遅い' }), '', '調査でなければタスク名は起動する側が使う');
});

test('chatTranscript は人とエージェントの発言だけを並べる', () => {
  const t = chatTranscript([
    { type: 'user', id: '1', text: '調べて' },
    { type: 'thought', id: '2', text: '考え中' },
    { type: 'message', id: '3', text: 'ここが原因' },
    { type: 'turn_end', id: '4' },
  ]);
  assert.equal(t, '[利用者]\n調べて\n[エージェント]\nここが原因');
});

test('handoffPrompt は場所とブランチを伝え、長い会話は終わりの方だけ渡す', () => {
  const p = handoffPrompt({ transcript: 'x'.repeat(HANDOFF_MAX + 10) + 'END', branch: 'b', path: '/w' });
  assert.match(p, /ワークツリー \/w（ブランチ b）/);
  assert.ok(p.endsWith('END') && !p.includes('x'.repeat(HANDOFF_MAX + 1)));
  assert.match(handoffPrompt({ transcript: null, branch: 'b', path: '/w' }), /見つかりませんでした/);
  assert.doesNotMatch(handoffPrompt({ transcript: null, branch: 'b', path: '/w', resumed: true }), /見つかりませんでした|## これまで/, '続きから始めたときは会話を渡さない');
});

test('isReadOnlyRule は調査のために足したルールだけを見分ける（利用者のルールは違う）', () => {
  assert.ok(READ_ONLY_RULES.every(isReadOnlyRule));
  assert.equal(isReadOnlyRule({ agent: '*', kind: 'edit', action: 'deny', paths: ['**/.env*'] }), false);
  assert.equal(isReadOnlyRule({ agent: '*', kind: 'execute', action: 'deny', command: 'rm *' }), false);
  assert.equal(isReadOnlyRule({ agent: 'claude', kind: 'edit', action: 'deny' }), false);
});

test('調査のルールだけを見分ける（利用者が足した同じ内容のルールは残す）', () => {
  assert.ok(READ_ONLY_RULES.every(isReadOnlyRule));
  assert.equal(isReadOnlyRule({ agent: '*', kind: 'execute', action: 'ask' }), false);
  assert.equal(isReadOnlyRule({ agent: '*', kind: 'edit', action: 'deny' }), false);
});
