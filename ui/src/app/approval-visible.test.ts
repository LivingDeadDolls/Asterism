// node --test で実行する。DOM が無いので、要素は矩形・親・overflow だけを持つ偽物にする
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { visibleApproval } from './approval-visible.ts';

type Box = { top: number; bottom: number; left: number; right: number };
type Fake = { box: Box; overflow?: string; parentElement: Fake | null; dataset: Record<string, string>; getBoundingClientRect: () => Box };

const g = globalThis as unknown as Record<string, unknown>;
g.innerWidth = 1000;
g.innerHeight = 800;
g.getComputedStyle = (el: Fake) => ({ overflow: el.overflow ?? 'visible' });

const el = (box: Box, parentElement: Fake | null, more: Partial<Fake> = {}): Fake => ({ box, parentElement, dataset: {}, getBoundingClientRect: () => box, ...more });
const rootOf = (cards: Fake[]) => ({ querySelectorAll: () => cards }) as unknown as ParentNode;
const card = (top: number, parent: Fake, request = 'req-1', task = 'web/fix') =>
  el({ top, bottom: top + 80, left: 20, right: 380 }, parent, { dataset: { approval: task, request } });

// ウィンドウいっぱいの dockview のグループ（overflow: hidden）の中の、Chat のスクロール領域（上 100〜下 500）
const group = el({ top: 0, bottom: 800, left: 0, right: 1000 }, null, { overflow: 'hidden' });
const scroll = el({ top: 100, bottom: 500, left: 0, right: 400 }, group, { overflow: 'auto' });
const inner = el({ top: -2000, bottom: 3000, left: 0, right: 400 }, scroll); // スクロールで伸びた中身（overflow: visible）

test('見えている承認のカードの ID を返す', () => {
  assert.equal(visibleApproval(rootOf([card(200, inner)]), 'web/fix'), 'req-1');
});

test('Chat のスクロール領域で切られているカード（履歴をさかのぼっている）は見えていない', () => {
  assert.equal(visibleApproval(rootOf([card(600, inner)]), 'web/fix'), null, '下に外れている（ウィンドウの中だが、スクロール領域の外）');
  assert.equal(visibleApproval(rootOf([card(460, inner)]), 'web/fix'), null, 'ボタンのある下の端が切れている');
  assert.equal(visibleApproval(rootOf([card(-300, inner)]), 'web/fix'), null, '上に外れている');
});

test('スクロール領域がウィンドウからはみ出していて、カードがウィンドウの外にあるときは見えていない', () => {
  const tall = el({ top: 0, bottom: 2000, left: 0, right: 400 }, null, { overflow: 'auto' });
  assert.equal(visibleApproval(rootOf([card(900, tall)]), 'web/fix'), null);
  assert.equal(visibleApproval(rootOf([card(300, tall)]), 'web/fix'), 'req-1');
});

test('裏のタブ（大きさ 0）・DOM に無い・ほかのタスクのカードは見えていない', () => {
  const hidden = el({ top: 0, bottom: 0, left: 0, right: 0 }, inner, { dataset: { approval: 'web/fix', request: 'req-1' } });
  assert.equal(visibleApproval(rootOf([hidden]), 'web/fix'), null);
  assert.equal(visibleApproval(rootOf([]), 'web/fix'), null);
  assert.equal(visibleApproval(null, 'web/fix'), null);
  assert.equal(visibleApproval(rootOf([card(200, inner, 'req-9', 'web/other')]), 'web/fix'), null);
});
