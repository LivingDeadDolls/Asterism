import assert from 'node:assert/strict';
import test from 'node:test';
import { anchorOf, formatNotes, numberLines, type ReviewNote } from './review-notes.ts';

test('hunk の見出しから行番号を振る（追加は変更後、削除は変更前だけ）', () => {
  const lines = numberLines({
    header: '@@ -10,3 +12,4 @@ fn x',
    lines: [
      { type: 'ctx', text: 'a' },
      { type: 'del', text: 'b' },
      { type: 'add', text: 'c' },
      { type: 'add', text: 'd' },
      { type: 'ctx', text: 'e' },
    ],
  });
  assert.deepEqual(
    lines.map((l) => [l.oldNo, l.newNo]),
    [[10, 12], [11, undefined], [undefined, 13], [undefined, 14], [12, 15]],
  );
  assert.deepEqual(anchorOf(lines[1]), { side: 'old', line: 11 });
  assert.deepEqual(anchorOf(lines[2]), { side: 'new', line: 13 });
  assert.deepEqual(numberLines({ header: 'broken', lines: [{ type: 'ctx', text: 'x' }] }), [{ type: 'ctx', text: 'x' }]);
});

test('送る文は、ファイルと行の順に引用とメモを並べる', () => {
  const n = (path: string, line: number, text: string, side: 'new' | 'old' = 'new'): ReviewNote => ({ id: `${path}${line}`, path, side, line, excerpt: `code ${line}`, text });
  const msg = formatNotes([n('b.ts', 3, 'ここも'), n('a.ts', 9, '名前を変えて\n短く'), n('a.ts', 2, '消さないで', 'old')]);
  assert.equal(
    msg,
    '差分にレビューのメモを付けました。それぞれ対応してください。\n\n' +
      '- a.ts:2（変更前の行）\n  > code 2\n  消さないで\n\n' +
      '- a.ts:9\n  > code 9\n  名前を変えて\n  短く\n\n' +
      '- b.ts:3\n  > code 3\n  ここも',
  );
});
