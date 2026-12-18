import assert from 'node:assert/strict';
import test from 'node:test';
import { takeWarning } from './scm.ts';

test('片方の版を選ぶ確かめの文は、消える側を言い、rebase では ours と theirs の呼び名を入れ替える', () => {
  const both = { path: 'a.ts', ours: true, theirs: true };
  assert.equal(takeWarning(both, 'ours', 'merge'), 'a.ts をこちら（ours）の版にします。あちら（theirs）の変更は消えます');
  assert.equal(
    takeWarning(both, 'theirs', 'rebase'),
    'a.ts を自分のコミット（theirs）の版にします。取り込み先（ours）の変更は消えます',
  );
  // その側で消されたファイルは、選ぶとファイルを消す
  assert.match(takeWarning({ path: 'b.ts', ours: true, theirs: false }, 'theirs', null), /ファイルを消します/);
});
