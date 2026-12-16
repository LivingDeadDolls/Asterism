import assert from 'node:assert/strict';
import { test } from 'node:test';
import { placeMenu, submenuOverflow } from './menu-placement.ts';

const main = { left: 200, top: 0, right: 1000, bottom: 800 }; // メイン領域
const size = { width: 220, height: 160 };

test('below-end: ボタンの右端にそろえて左下へ', () => {
  const button = { left: 960, top: 10, right: 980, bottom: 30 };
  assert.deepEqual(placeMenu(button, size, 'below-end', main), { left: 760, top: 34 });
});

test('メイン領域からはみ出すときは内側に押し戻す', () => {
  const button = { left: 990, top: 10, right: 1010, bottom: 30 }; // 右パネルの境目にかかるボタン
  assert.equal(placeMenu(button, size, 'below-end', main).left, 1000 - 220 - 4);
  const low = { left: 500, top: 760, right: 520, bottom: 780 };
  assert.equal(placeMenu(low, size, 'below-start', main).top, 800 - 160 - 4);
});

test('left-start: 親の項目の左に、上端を項目の高さ（枠と余白の分だけ上）にそろえる', () => {
  const item = { left: 760, top: 40, right: 980, bottom: 66 };
  assert.deepEqual(placeMenu(item, size, 'left-start', main), { left: 540, top: 35 });
});

test('submenuOverflow: 右のサブメニューがはみ出す分だけ親を左にずらす（親の左端はメイン領域の内側で止める）', () => {
  const parent = { left: 760, top: 34, right: 980, bottom: 194 };
  assert.equal(submenuOverflow(parent, 220, main), 980 + 220 - 996);
  assert.equal(submenuOverflow({ left: 300, top: 0, right: 500, bottom: 0 }, 220, main), 0, '収まるならずらさない');
  assert.equal(submenuOverflow({ left: 210, top: 0, right: 900, bottom: 0 }, 220, main), 210 - 204, '左端より先へはずらさない');
});
