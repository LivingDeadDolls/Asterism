import assert from 'node:assert/strict';
import { test } from 'node:test';
import { filePaths, toFileTree } from './file-tree.ts';

test('toFileTree はフォルダを入れ子にし、フォルダを先に名前順で並べる', () => {
  const tree = toFileTree(['README.md', 'src/b.ts', 'src/api/client.ts', 'src/A.ts', '.gitignore', 'docs/日本語 メモ.md']);
  const names = (nodes: typeof tree): unknown[] => nodes.map((n) => (n.children ? [n.name, names(n.children)] : n.name));
  assert.deepEqual(names(tree), [['docs', ['日本語 メモ.md']], ['src', [['api', ['client.ts']], 'A.ts', 'b.ts']], '.gitignore', 'README.md']);
  assert.equal(tree[1].children![0].children![0].path, 'src/api/client.ts', 'path は作業ツリーからの相対パスのまま');
  assert.equal(tree[1].children![0].path, 'src/api');
  assert.deepEqual(toFileTree([]), []);
});

test('filePaths は入れ子からファイルのパスだけを並びのまま取り出す', () => {
  assert.deepEqual(filePaths(toFileTree(['README.md', 'src/b.ts', 'src/api/c.ts'])), ['src/api/c.ts', 'src/b.ts', 'README.md']);
});
