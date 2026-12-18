import assert from 'node:assert/strict';
import test from 'node:test';
import type { CommandArgs } from '../domain/command.ts';
import { SessionRecorder, type LogRow } from './session-recorder.ts';
import { replay } from './session-replay.ts';

test('記録はセッションごとにまとめて送り、その時点の写しを送る', async () => {
  const sent: CommandArgs[] = [];
  const core = { commands: async () => [], onEvent: () => () => {}, run: async (_id: string, args: CommandArgs) => void sent.push(args) };
  const rec = new SessionRecorder(core);
  const chunk = { type: 'message_chunk', text: 'は' };
  rec.record('web-app/a', 'emit', chunk);
  chunk.text = '書き換え';
  rec.record('web-app/a', 'resolve', { requestId: 'r1', allow: true, by: 'user' });
  rec.record('side:web-app/a', 'user', { text: 'やあ' });
  await rec.flush();
  assert.equal(sent.length, 2, 'セッションごとに 1 回');
  assert.deepEqual(sent[0], {
    session: 'web-app/a',
    rows: [
      { kind: 'emit', entry: { type: 'message_chunk', text: 'は' } },
      { kind: 'resolve', entry: { requestId: 'r1', allow: true, by: 'user' } },
    ],
  });
});

test('記録を同じ順に当て直す。知らない行は飛ばす', () => {
  const calls: string[] = [];
  const rows: LogRow[] = [
    { kind: 'user', entry: { text: '直して' } },
    { kind: 'emit', entry: { type: 'message_chunk', text: 'はい' } },
    { kind: 'resolve', entry: { requestId: 'r1', allow: false, by: 'auto' } },
    { kind: 'emit', entry: null },
    { kind: 'future' as LogRow['kind'], entry: {} },
  ];
  replay(rows, {
    user: (t) => calls.push(`user:${t}`),
    apply: (e) => calls.push(`emit:${e.type}`),
    resolved: (id, allow, by) => calls.push(`resolve:${id}:${allow}:${by}`),
  });
  assert.deepEqual(calls, ['user:直して', 'emit:message_chunk', 'resolve:r1:false:auto']);
});
