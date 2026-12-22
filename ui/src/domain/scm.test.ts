import assert from 'node:assert/strict';
import test from 'node:test';
import { canCommit, messageExcludes, takeWarning, type ScmStatus } from './scm.ts';

test('片方の版を選ぶ確かめの文は、消える側を言い、rebase では ours と theirs の呼び名を入れ替える', () => {
  const both = { path: 'a.ts', ours: true, theirs: true };
  assert.equal(takeWarning(both, 'ours', 'merge'), 'a.ts を現在（ours）の内容にします。入力側（theirs）の変更は失われます');
  assert.equal(
    takeWarning(both, 'theirs', 'rebase'),
    'a.ts を自分のコミット（theirs）の内容にします。取り込み先（ours）の変更は失われます',
  );
  // その側で消されたファイルは、選ぶとファイルを消す
  assert.match(takeWarning({ path: 'b.ts', ours: true, theirs: false }, 'theirs', null), /ファイルを削除します/);
});

test('メッセージを作るときに渡さないファイルは、deny のルールの作業フォルダからの相対パスだけ', () => {
  const rules = [
    { action: 'deny' as const, paths: ['secret/**', '/etc/**', '~/.ssh/**', 'secret/**'] },
    { action: 'allow' as const, paths: ['src/**'] },
    { action: 'deny' as const },
  ];
  assert.deepEqual(messageExcludes(rules), ['secret/**']);
  // git の pathspec は {a,b} を読まないので開いて渡す
  assert.deepEqual(messageExcludes([{ action: 'deny', paths: ['keys/*.{pem,key}'] }]), ['keys/*.pem', 'keys/*.key']);
});

test('最新の git の状態を取れていない（取り直し中・失敗した）ときは、コミットしない', () => {
  // 取り直す前の状態: ステージ済みが無いので「すべてコミット」（git add -A）に見える
  const old: ScmStatus = {
    branch: 'main',
    base: null,
    ahead: 0,
    behind: 0,
    commits: [],
    changes: [
      { path: 'a.ts', kind: 'M', staged: false },
      { path: 'b.ts', kind: 'M', staged: false },
    ],
  };
  const base = { status: old, busy: false, amend: false, message: 'fix' };
  assert.equal(canCommit({ ...base, fresh: true }), true);
  assert.equal(canCommit({ ...base, fresh: false }), false);
  assert.equal(canCommit({ ...base, amend: true, fresh: false }), false);
  assert.equal(canCommit({ ...base, status: null, amend: true, fresh: true }), false);
  // 衝突が残っている間の全部コミットは止める。ステージ済みだけなら通す
  const conflicted: ScmStatus = { ...old, conflicts: [{ path: 'c.ts', ours: true, theirs: true }] };
  assert.equal(canCommit({ ...base, status: conflicted, fresh: true }), false);
  const staged: ScmStatus = { ...conflicted, changes: [{ path: 'a.ts', kind: 'M', staged: true }] };
  assert.equal(canCommit({ ...base, status: staged, fresh: true }), true);
  assert.equal(canCommit({ ...base, message: '  ', fresh: true }), false);
  assert.equal(canCommit({ ...base, busy: true, fresh: true }), false);
  // 読み直して直せなくなった（分岐元だけ）のに amend が選ばれたままなら止める
  assert.equal(canCommit({ ...base, status: { ...old, amendable: false }, amend: true, fresh: true }), false);
  assert.equal(canCommit({ ...base, status: { ...old, amendable: true }, amend: true, fresh: true }), true);
});
