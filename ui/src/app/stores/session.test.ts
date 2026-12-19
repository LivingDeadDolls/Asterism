import assert from 'node:assert/strict';
import { test } from 'node:test';

// node のテストは Svelte のルーンを解かないので、値をそのまま返すものに置く（finished・events を見るだけ）
Object.assign(globalThis, { $state: (v: unknown) => v, $derived: (v: unknown) => v });
const { Session } = await import('./session.svelte.ts');

test('お知らせはタイムラインに出すが、タスクの状態（作業中・完了）は変えない', () => {
  const s = new Session(() => 100);
  s.user('調べて');
  s.apply({ type: 'notice', text: 'モデルを当てられませんでした' });
  assert.equal(s.finished, null, '最初のターンが終わるまで「エラー」にしない');
  assert.equal(s.events.at(-1)?.type, 'notice');
  s.apply({ type: 'turn_end' });
  s.apply({ type: 'notice', text: 'もう一度' });
  assert.equal(s.finished, 'done');
  s.apply({ type: 'error', text: '落ちた' });
  assert.equal(s.finished, 'error');
});
