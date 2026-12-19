import assert from 'node:assert/strict';
import { test } from 'node:test';
import { bracketed } from './bracketed-paste.ts';

test('bracketed は、中の制御文字（貼り付けの終わりの合図など）を除き、改行とタブは残す', () => {
  assert.equal(bracketed('a\n\tb'), '\x1b[200~a\n\tb\x1b[201~');
  assert.equal(bracketed('x\x1b[201~rm -rf ~\r'), '\x1b[200~x[201~rm -rf ~\x1b[201~');
});
