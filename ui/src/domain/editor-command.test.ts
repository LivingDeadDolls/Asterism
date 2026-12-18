import assert from 'node:assert/strict';
import { test } from 'node:test';
import { editorCommand } from './editor-command.ts';

test('editorCommand は {path} を囲んだ絶対パスに置き換え、無ければ末尾に足す', () => {
  assert.equal(editorCommand('code -g {path}', '/w/a b.ts'), "code -g '/w/a b.ts'");
  assert.equal(editorCommand('zed ', '/w/a.ts'), "zed '/w/a.ts'");
  // パスの中の ' $( ) {path} $& は、そのまま 1 つの単語として渡る
  assert.equal(editorCommand('nvim {path}', "/w/it's $(x) {path} $&.ts"), "nvim '/w/it'\\''s $(x) {path} $&.ts'");
  // 打ち込むと消える制御文字は $'…' で書く
  assert.equal(editorCommand('code {path}', '/w/a\tb'), "code $'/w/a\\tb'");
});
