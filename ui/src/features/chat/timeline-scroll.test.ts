// 裏に回した Chat タブを表に戻したとき、スクロールの位置を保つこと。
// dockview は裏のタブの中身を DOM から外し、外れた要素は位置を失う（戻すと一番上）。
import assert from 'node:assert/strict';
import test from 'node:test';
import { TimelineScroll, type ScrollBox } from './timeline-scroll.ts';

const box = (scrollTop: number): ScrollBox => ({ scrollTop, scrollHeight: 1000, clientHeight: 200, isConnected: true });

/** 裏に回す（外れて位置が 0 になり、その間に scroll が来ても）→ 表に戻す */
function hideAndShow(scroll: TimelineScroll, el: ScrollBox, grownTo = el.scrollHeight) {
  Object.assign(el, { isConnected: false, scrollTop: 0, clientHeight: 0 });
  scroll.scrolled(el);
  Object.assign(el, { isConnected: true, scrollHeight: grownTo, clientHeight: 200 });
  scroll.restore(el);
}

test('一番下で読んでいたなら、戻したときも一番下（裏の間に伸びた分も）', () => {
  const scroll = new TimelineScroll();
  const el = box(800);
  scroll.scrolled(el);
  hideAndShow(scroll, el, 1500);
  assert.equal(el.scrollTop, 1500);
});

test('上を読んでいたなら、戻したときもその位置', () => {
  const scroll = new TimelineScroll();
  const el = box(300);
  scroll.scrolled(el);
  hideAndShow(scroll, el);
  assert.equal(el.scrollTop, 300);
  assert.equal(scroll.stick, false);
});

test('外れている間は戻さない', () => {
  const scroll = new TimelineScroll();
  const el = { ...box(0), isConnected: false };
  scroll.restore(el);
  assert.equal(el.scrollTop, 0);
});
