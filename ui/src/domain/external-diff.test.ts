import assert from 'node:assert/strict';
import test from 'node:test';
import { externalDiffCommand } from './external-diff.ts';
import { shellQuote } from './shell-quote.ts';

test('ベースの側はコミットの中身をプロセス置換で、作業ツリーの側はパスを引用して渡す', () => {
  const t = 'difft {left} {right}';
  assert.equal(externalDiffCommand(t, { path: 'src/a b.ts', kind: 'M' }, 'abc'), `difft <(git show 'abc:src/a b.ts') 'src/a b.ts'`);
  assert.equal(externalDiffCommand(t, { path: 'new.ts', kind: 'R', oldPath: 'old.ts' }, 'abc'), `difft <(git show 'abc:old.ts') 'new.ts'`, '名前の変更は前の名前');
  assert.equal(externalDiffCommand(t, { path: 'x.ts', kind: '?' }, 'abc'), `difft /dev/null 'x.ts'`);
  assert.equal(externalDiffCommand(t, { path: 'x.ts', kind: 'M' }, null), `difft /dev/null 'x.ts'`, 'コミットの無いブランチ');
  assert.equal(externalDiffCommand(t, { path: 'gone.ts', kind: 'D' }, 'abc'), `difft <(git show 'abc:gone.ts') /dev/null`);
});

test('パスの中の {right} や $ は置き換えない（引用が外れてコマンドが動かない）', () => {
  const t = 'difft {left} {right}';
  assert.equal(
    externalDiffCommand(t, { path: 'x{right};touch P;', kind: 'M' }, 'abc'),
    `difft <(git show 'abc:x{right};touch P;') 'x{right};touch P;'`,
  );
  assert.equal(externalDiffCommand(t, { path: 'a$&b$`', kind: 'A' }, 'abc'), "difft /dev/null 'a$&b$`'");
});

test("引用の中の ' は閉じて逃がす（パスに書かれたものがコマンドとして動かない）", () => {
  assert.equal(shellQuote(`it's; rm -rf ~`), `'it'\\''s; rm -rf ~'`);
});
