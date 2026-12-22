import assert from 'node:assert/strict';
import test from 'node:test';
import type { Schedule } from './config/types.gen';
import { RUN_GRACE_MS, latestOccurrence, scheduleDecision, scheduleLabel, scheduleProblem, scheduleSlug } from './schedule-due.ts';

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

test('黙って動かない理由: 時刻も間隔も無い・プロジェクトが無い・id の重複', () => {
  const s = { ...base, time: '09:30' };
  assert.equal(scheduleProblem(s, ['p'], ['s']), null);
  assert.match(scheduleProblem(base, ['p'], ['s']) ?? '', /interval_minutes/);
  assert.match(scheduleProblem(s, ['web-app'], ['s']) ?? '', /プロジェクト「p」が見つかりません（フォルダ名: web-app）/);
  assert.match(scheduleProblem(s, ['p'], ['s', 's']) ?? '', /重複/);
  assert.equal(scheduleProblem({ ...base, interval_minutes: 30 }, ['p'], ['s']), null);
  assert.match(scheduleProblem({ ...base, interval_minutes: 1 }, ['p'], ['s']) ?? '', /5 分以上/);
  assert.match(scheduleProblem({ ...s, id: '朝のチェック' }, ['p'], ['朝のチェック']) ?? '', /英数字/);
});

test('ありえない時刻と、時刻と間隔の同時指定は動かない（Rust の schedule_check.rs と同じ判定）', () => {
  for (const time of ['09:60', '24:00', '9:30']) {
    assert.match(scheduleProblem({ ...base, time }, ['p'], ['s']) ?? '', /00:00〜23:59/, time);
    assert.equal(latestOccurrence({ ...base, time }, at(16, 12, 0), at(15, 12, 0)), null, time);
  }
  assert.equal(scheduleProblem({ ...base, time: '23:59' }, ['p'], ['s']), null);
  assert.match(scheduleProblem({ ...base, time: '08:00', interval_minutes: 30 }, ['p'], ['s']) ?? '', /どちらか一方/);
  assert.equal(scheduleProblem({ ...base, time: '', interval_minutes: 30 }, ['p'], ['s']), null, '空の時刻は書いていないのと同じ');
});

test('見張りが続いていれば、タイマーが遅れても実行する（間が大きく開いたら実行しなかった）', () => {
  const s = { ...base, time: '09:30' };
  assert.equal(scheduleDecision(s, at(16, 9, 35), at(15, 12, 0), at(16, 9, 29)), 'run', '隠したウィンドウで 6 分おきになった');
  assert.equal(scheduleDecision(s, at(16, 12, 0), at(15, 12, 0), at(16, 8, 0)), 'missed', '眠っていた');
  assert.equal(scheduleDecision(s, at(16, 9, 35), at(15, 12, 0), null), 'missed', '起動したのが時刻の後');
});

test('scheduleSlug は長い ID でも日時を残す（毎回同じ名前にならない）', () => {
  const now = new Date(2026, 11, 16, 9, 5);
  assert.equal(scheduleSlug('daily-check', now), 'daily-check-20261216-0905');
  const long = scheduleSlug('x'.repeat(80), now);
  assert.ok(long.endsWith('-20261216-0905') && long.length <= 53, long);
  assert.match(scheduleSlug('___', now), /^schedule-[0-9a-z]{4}-20261216-0905$/);
  assert.notEqual(scheduleSlug('daily_check', now), scheduleSlug('daily-check', now), '変えると同じになる ID もぶつからない');
  assert.notEqual(scheduleSlug(`${'x'.repeat(40)}a`, now), scheduleSlug(`${'x'.repeat(40)}b`, now), '切り詰めて同じになる ID も');
});
