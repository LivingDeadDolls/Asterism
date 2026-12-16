import assert from 'node:assert/strict';
import test from 'node:test';
import { formatEnv, launcherName, parseEnv, programOf } from './launcher-form.ts';

test('環境変数: 名前=値 を 1 行ずつ読み、空行と # の行は読まず、読めない行は行番号で返す', () => {
  const { env, errors } = parseEnv('A=1\n\n# メモ\nB = x=y \n=no\n1X=2\nC');
  assert.deepEqual(env, { A: '1', B: 'x=y' });
  assert.deepEqual(errors, [5, 6, 7]);
  assert.equal(formatEnv(env), 'A=1\nB=x=y');
});

test('名前: 表示名から作り、重なれば番号を付ける', () => {
  const taken = ['my-agent'];
  assert.equal(launcherName('My Agent', []), 'my-agent');
  assert.equal(launcherName('My Agent', taken), 'my-agent-2');
  assert.equal(launcherName('日本語', []).length > 0, true);
});

test('コマンド行の最初の語', () => {
  assert.equal(programOf('  claude --model x '), 'claude');
  assert.equal(programOf(''), '');
});
