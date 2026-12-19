import assert from 'node:assert/strict';
import { test } from 'node:test';
import { inScreenOrder } from './screen-order.ts';

test('グループを作った順ではなく、画面の左から右、同じ列なら上から下に並べる', () => {
  // 作った順: 右のグループ → ドラッグで左に分けたグループ → 右の列を下に分けたグループ
  const groups = [
    { id: 'right-top', left: 600, top: 0 },
    { id: 'left', left: 0, top: 0 },
    { id: 'right-bottom', left: 600.4, top: 400 },
  ];
  assert.deepEqual(
    inScreenOrder(groups, (g) => g).map((g) => g.id),
    ['left', 'right-top', 'right-bottom'],
  );
});
