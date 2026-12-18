import assert from 'node:assert/strict';
import test from 'node:test';
import type { Terminal } from '@xterm/xterm';
import { evenCellWidth } from './even-cell-width.ts';

const fakeTerm = (width: number | undefined, letterSpacing?: number) =>
  ({ _core: { _charSizeService: { width } }, options: { letterSpacing } }) as unknown as Terminal;

test('画素のます目の幅が奇数なら字間を 1 足す', () => {
  const term = fakeTerm(7.83); // 7.83 × 2 = 15.66 → 15
  evenCellWidth(term, 2);
  assert.equal(term.options.letterSpacing, 1);
});

test('偶数・幅が取れない・利用者が字間を決めているときは変えない', () => {
  const even = fakeTerm(8.2); // 16
  evenCellWidth(even, 2);
  assert.equal(even.options.letterSpacing, undefined);
  const unknown = fakeTerm(undefined);
  evenCellWidth(unknown, 2);
  assert.equal(unknown.options.letterSpacing, undefined);
  const set = fakeTerm(7.83, 2);
  evenCellWidth(set, 2);
  assert.equal(set.options.letterSpacing, 2);
});
