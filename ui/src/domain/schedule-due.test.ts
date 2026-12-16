import assert from 'node:assert/strict';
import test from 'node:test';
import type { Schedule } from './config/types.gen';
import { RUN_GRACE_MS, scheduleDecision, scheduleLabel } from './schedule-due.ts';

const base: Schedule = { id: 's', name: 'n', project: 'p', agent: 'claude', prompt: 'x', enabled: true };
const at = (d: number, h: number, m: number) => new Date(2026, 11, d, h, m).getTime(); // 2026-12-<d>（16 日は水曜）

test('毎日の時刻: 過ぎた直後は実行、大きく遅れたら実行しなかった、一度やったら次の日まで何もしない', () => {
  const s = { ...base, time: '09:30' };
  assert.equal(scheduleDecision(s, at(16, 9, 31), at(15, 12, 0)), 'run');
  assert.equal(scheduleDecision(s, at(16, 9, 29), at(15, 12, 0)), null, 'まだ時刻前（前日の分はやった）');
  assert.equal(scheduleDecision(s, at(16, 12, 0), at(15, 12, 0)), 'missed', 'アプリを閉じていた');
  assert.equal(scheduleDecision(s, at(16, 9, 31), at(16, 9, 30) + 1), null, '今日の分はやった');
  assert.equal(scheduleDecision({ ...s, enabled: false }, at(16, 9, 31), at(15, 12, 0)), null);
});

test('曜日つき: その曜日だけ', () => {
  const s = { ...base, time: '09:30', days: ['thu' as const] };
  assert.equal(scheduleDecision(s, at(16, 9, 31), at(15, 12, 0)), null, '水曜はやらない');
  assert.equal(scheduleDecision(s, at(17, 9, 30) + RUN_GRACE_MS - 1, at(16, 12, 0)), 'run');
});

test('間隔: 前回から間隔がたったら実行、ずっと前なら実行しなかった', () => {
  const s = { ...base, interval_minutes: 30 };
  assert.equal(scheduleDecision(s, at(16, 10, 0), at(16, 9, 30)), 'run');
  assert.equal(scheduleDecision(s, at(16, 9, 59), at(16, 9, 30)), null);
  assert.equal(scheduleDecision(s, at(16, 15, 0), at(16, 9, 30)), 'missed');
});

test('予定の説明', () => {
  assert.equal(scheduleLabel({ ...base, time: '18:00', days: ['mon', 'wed'] }), '月・水 18:00');
  assert.equal(scheduleLabel({ ...base, time: '09:30' }), '毎日 09:30');
  assert.equal(scheduleLabel({ ...base, interval_minutes: 30 }), '30 分ごと');
});
