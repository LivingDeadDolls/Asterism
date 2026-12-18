import assert from 'node:assert/strict';
import test from 'node:test';
import { backdropImage, backgroundMime, translucencyVars, type Translucency } from './translucency.ts';

const on: Translucency = { enabled: true, opacity: 0.7, image: 'a1.gif', image_opacity: 0.5, image_blur: 8 };

test('半透明がオフなら CSS 変数を当てない（今の不透明の見た目のまま）', () => {
  assert.equal(translucencyVars({ ...on, enabled: false }), null);
});

test('濃さを color-mix の割合にし、画像の濃さとぼかしを渡す', () => {
  assert.deepEqual(translucencyVars(on), { '--a-glass': '70%', '--a-backdrop-opacity': '0.5', '--a-backdrop-blur': '8px' });
});

test('範囲の外の値は端に丸める', () => {
  assert.deepEqual(translucencyVars({ ...on, opacity: 1.5, image_opacity: -1, image_blur: 200 }), {
    '--a-glass': '100%',
    '--a-backdrop-opacity': '0',
    '--a-backdrop-blur': '40px',
  });
});

test('背景画像は半透明がオンで名前があるときだけ使う（空の名前は外した印）', () => {
  assert.equal(backdropImage(on), 'a1.gif');
  assert.equal(backdropImage({ ...on, enabled: false }), null);
  assert.equal(backdropImage({ ...on, image: null }), null);
  assert.equal(backdropImage({ ...on, image: '' }), null);
});

test('背景画像の MIME は拡張子から決める', () => {
  assert.equal(backgroundMime('x.JPG'), 'image/jpeg');
  assert.equal(backgroundMime('x.webp'), 'image/webp');
  assert.equal(backgroundMime('x.svg'), '');
});
