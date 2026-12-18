import assert from 'node:assert/strict';
import { test } from 'node:test';
import { groupMatches } from './search.ts';

test('groupMatches は見つかった順のまま、ファイルごとにまとめる', () => {
  const m = (path: string, line: number) => ({ path, line, text: 'x' });
  assert.deepEqual(groupMatches([m('b.ts', 3), m('a.ts', 1), m('b.ts', 9)]), [
    { path: 'b.ts', matches: [m('b.ts', 3), m('b.ts', 9)] },
    { path: 'a.ts', matches: [m('a.ts', 1)] },
  ]);
});
