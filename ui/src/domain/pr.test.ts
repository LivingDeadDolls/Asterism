import assert from 'node:assert/strict';
import test from 'node:test';
import { defaultPrBody } from './pr.ts';

test('PR の本文の既定は、最初の指示と、紐付いた Issue を閉じる書き方', () => {
  assert.equal(defaultPrBody(' ログインを直す ', [142, 7]), 'ログインを直す\n\nCloses #142\nCloses #7');
  assert.equal(defaultPrBody('', [3]), 'Closes #3');
  assert.equal(defaultPrBody('', []), '');
});
