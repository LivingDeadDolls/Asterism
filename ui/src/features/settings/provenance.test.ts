import assert from 'node:assert/strict';
import { test } from 'node:test';
import { overridingRepos, type RepoProvenance } from './provenance.ts';

const web = { name: 'web-app', root: '/work/web-app' };
const api = { name: 'api', root: '/work/api' };
const all: RepoProvenance[] = [
  { repo: web, provenance: { 'approval.mode': 'repo', 'terminal.font_size': 'global', 'approval.rules[0]': 'repo' } },
  { repo: api, provenance: { 'approval.mode': 'repo', 'worktree.setup.commands': 'repo' } },
];

test('上書き中の札: その項目（と下の項目）をリポジトリの階層で決めているプロジェクトだけ', () => {
  assert.deepEqual(overridingRepos(all, 'approval.mode'), [web, api]);
  assert.deepEqual(overridingRepos(all, 'approval.rules'), [web], '配列の要素も数える');
  assert.deepEqual(overridingRepos(all, 'worktree.setup'), [api], '下の項目の上書きも数える');
  assert.deepEqual(overridingRepos(all, 'terminal.font_size'), [], 'グローバルで決めたものは数えない');
  assert.deepEqual(overridingRepos(all, 'approval.mode_x'), [], '名前の頭が同じだけの項目は数えない');
});
