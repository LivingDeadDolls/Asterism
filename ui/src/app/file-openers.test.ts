import assert from 'node:assert/strict';
import test from 'node:test';
import { FileOpeners, type FileTarget } from './file-openers.ts';

test('file.open の開く先を差し替えられる', async () => {
  const openers = new FileOpeners();
  assert.equal(await openers.open({ path: 'a.ts' }), false, '開く先がなければ開かない');
  const seen: string[] = [];
  openers.register('diff', (t: FileTarget) => void seen.push(`diff:${t.path}`));
  const off = openers.register('editor', (t: FileTarget) => void seen.push(`editor:${t.path}:${t.line}`));
  await openers.open({ path: 'a.ts' });
  openers.use('editor');
  await openers.open({ path: 'b.ts', line: 3 });
  off();
  await openers.open({ path: 'c.ts' });
  assert.deepEqual(seen, ['diff:a.ts', 'editor:b.ts:3', 'diff:c.ts']);
});
