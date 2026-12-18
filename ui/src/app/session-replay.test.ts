import assert from 'node:assert/strict';
import test from 'node:test';
import { fromFirstUser } from './session-replay.ts';

test('最初の発言より前の記録は落とし、発言が無ければ空', () => {
  const say = { kind: 'emit' as const, entry: { type: 'message_chunk', text: '説明' } };
  const user = { kind: 'user' as const, entry: { text: 'やあ' } };
  assert.deepEqual(fromFirstUser([say, user, say]), [user, say]);
  assert.deepEqual(fromFirstUser([say]), []);
});
