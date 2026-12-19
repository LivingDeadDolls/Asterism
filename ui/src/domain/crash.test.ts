import assert from 'node:assert/strict';
import test from 'node:test';
import { crashOf, freshCrashes } from './crash.ts';

test('Error と、Error でない reject の理由を記録し、error の無い知らせは記録しない', () => {
  const e = new TypeError('x is undefined');
  assert.deepEqual(crashOf(e), { message: 'TypeError: x is undefined', stack: e.stack });
  assert.deepEqual(crashOf('だめ'), { message: 'だめ', stack: '' });
  assert.equal(crashOf(null), null);
  assert.equal(crashOf(undefined), null);
});

test('前に知らせた名前より新しいものだけを返す', () => {
  const names = ['2026-12-01T00-00-00Z-rust.txt', '2026-12-02T00-00-00Z-ui.txt', '2026-12-02T00-00-00Z_2-ui.txt'];
  assert.deepEqual(freshCrashes(names, ''), names, '初めては全部');
  assert.deepEqual(freshCrashes(names, '2026-12-01T00-00-00Z-rust.txt'), names.slice(1));
  assert.deepEqual(freshCrashes(names, '2026-12-02T00-00-00Z-ui.txt'), ['2026-12-02T00-00-00Z_2-ui.txt']);
});
