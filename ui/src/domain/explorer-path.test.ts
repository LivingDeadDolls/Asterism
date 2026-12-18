import assert from 'node:assert/strict';
import { test } from 'node:test';
import { absolutePath, baseName, childPath, nameProblem, parentOf } from './explorer-path.ts';

test('相対パスの親・名前・子・絶対パス（一番上は空の文字）', () => {
  assert.equal(parentOf('src/api/a.ts'), 'src/api');
  assert.equal(parentOf('a.ts'), '');
  assert.equal(baseName('src/api/a.ts'), 'a.ts');
  assert.equal(childPath('', 'a.ts'), 'a.ts');
  assert.equal(childPath('src', 'a.ts'), 'src/a.ts');
  assert.equal(absolutePath('/w/web-app', 'src/a.ts'), '/w/web-app/src/a.ts');
  assert.equal(absolutePath('/w/web-app/', ''), '/w/web-app/');
});

test('nameProblem は 1 つの名前だけを通す', () => {
  for (const bad of ['', 'a/b', '.', '..', '.git', '.GIT']) assert.ok(nameProblem(bad), bad);
  for (const ok of ['a.ts', '.gitignore', '日本語 メモ.md', '..a']) assert.equal(nameProblem(ok), null, ok);
});
