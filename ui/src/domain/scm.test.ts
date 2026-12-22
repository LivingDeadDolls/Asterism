import assert from 'node:assert/strict';
import test from 'node:test';
import { messageExcludes, takeWarning } from './scm.ts';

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
