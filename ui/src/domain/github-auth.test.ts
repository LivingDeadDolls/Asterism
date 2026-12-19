import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ghStep, ghUnavailable, missingScopes, type GhAccount, type GhAuthStatus } from './github-auth.ts';

const account: GhAccount = { host: 'github.com', login: 'octocat', active: true, state: 'success', scopes: 'gist, read:org, repo', gitProtocol: 'https', tokenSource: 'keyring' };
const status = (accounts: GhAccount[], installed = true): GhAuthStatus => ({ installed, path: null, version: null, accounts });

test('gh が無い → 入れる、アカウントが無い → ログイン、失敗か権限不足 → ログインし直す', () => {
  assert.equal(ghStep(status([], false)), 'missing');
  assert.equal(ghStep(status([])), 'login');
  assert.equal(ghStep(status([{ ...account, active: false }])), 'login', '使っていないアカウントだけ');
  assert.equal(ghStep(status([account])), 'ok');
  assert.equal(ghStep(status([{ ...account, state: 'error' }])), 'relogin');
  assert.equal(ghStep(status([{ ...account, scopes: 'gist' }])), 'relogin');
});

test('missingScopes は足りない権限を返し、scopes が分からないトークンは足りているとみなす', () => {
  assert.deepEqual(missingScopes({ ...account, scopes: 'gist, repo' }), ['read:org']);
  assert.deepEqual(missingScopes({ ...account, scopes: '' }), []);
});

test('ghUnavailable: 入っていない・ログインしていないときだけ理由を返す', () => {
  assert.match(ghUnavailable(status([], false)) ?? '', /インストールされていません/);
  assert.match(ghUnavailable(status([{ ...account, state: 'error' }])) ?? '', /ログインしていません/);
  assert.equal(ghUnavailable(status([{ ...account, scopes: 'gist' }])), null, '権限が足りなくても読めることがある');
});
