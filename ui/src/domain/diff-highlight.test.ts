import assert from 'node:assert/strict';
import test from 'node:test';
import { HIGHLIGHT_MAX_LINES, highlightHunks, languageOf, splitHighlightedLines } from './diff-highlight.ts';

test('行をまたぐ span は、行の終わりで閉じて次の行の頭で開き直す', () => {
  const html = '<span class="hljs-comment">/* a\n<span class="hljs-doctag">@x</span>\nb */</span> y\nz';
  assert.deepEqual(splitHighlightedLines(html), [
    '<span class="hljs-comment">/* a</span>',
    '<span class="hljs-comment"><span class="hljs-doctag">@x</span></span>',
    '<span class="hljs-comment">b */</span> y',
    'z',
  ]);
  assert.deepEqual(splitHighlightedLines(''), ['']);
});

test('変更前と変更後の側をそれぞれまとめて色を付け、行の並びに割り戻す（変わらない行は変更後の側）', () => {
  const calls: string[] = [];
  // 渡された文を、側ごとの印を付けて返す偽の色付け
  const hl = (code: string) => (calls.push(code), code.split('\n').map((l) => `[${l}]`).join('\n'));
  const hunk = {
    header: '@@ -1,3 +1,3 @@',
    lines: [
      { type: 'ctx' as const, text: 'keep' },
      { type: 'del' as const, text: 'old' },
      { type: 'add' as const, text: 'new' },
    ],
  };
  assert.deepEqual(highlightHunks([hunk], hl), [['[keep]', '[old]', '[new]']]);
  assert.deepEqual(calls, ['keep\nold', 'keep\nnew'], '1 つの側を 1 回でまとめて');
  const many = { header: '@@', lines: Array.from({ length: HIGHLIGHT_MAX_LINES + 1 }, () => ({ type: 'add' as const, text: 'x' })) };
  assert.equal(highlightHunks([many], hl), null, '大きすぎる差分は色を付けない');
  assert.equal(highlightHunks([{ header: '@@', lines: [{ type: 'add', text: 'x'.repeat(5000) }] }], hl), null, '長すぎる行も');
});

test('言語は拡張子とファイル名から決め、分からなければ null', () => {
  assert.equal(languageOf('src/App.svelte'), 'xml');
  assert.equal(languageOf('crates/a/src/lib.rs'), 'rust');
  assert.equal(languageOf('a/b.test.TS'), 'typescript');
  assert.equal(languageOf('docker/Dockerfile'), 'dockerfile');
  assert.equal(languageOf('Cargo.toml'), 'ini');
  assert.equal(languageOf('LICENSE'), null);
  assert.equal(languageOf('img.png'), null);
});
