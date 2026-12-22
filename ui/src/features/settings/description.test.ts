import assert from 'node:assert/strict';
import { test } from 'node:test';
import { pieces, splitDescription } from './description.ts';

test('`…` の部分を等幅の片にし、対になっていない ` は文字のまま残す', () => {
  assert.deepEqual(pieces('名前は `user.<名前>` です'), [
    { text: '名前は ', code: false },
    { text: 'user.<名前>', code: true },
    { text: ' です', code: false },
  ]);
  assert.deepEqual(pieces('`a` と ` の片方'), [
    { text: 'a', code: true },
    { text: ' と ` の片方', code: false },
  ]);
  assert.deepEqual(pieces('記号なし'), [{ text: '記号なし', code: false }]);
});

test('説明の 1 行目をいつも出し、2 行目以降は「詳しく」で開く', () => {
  assert.deepEqual(splitDescription('1 行目です。\n2 行目です。\n3 行目です。'), { summary: '1 行目です。', details: '2 行目です。\n3 行目です。' });
  assert.deepEqual(splitDescription('1 行だけです。'), { summary: '1 行だけです。', details: '' });
});
