import assert from 'node:assert/strict';
import test from 'node:test';
import { legacyCommand, missingArgs } from './command.ts';

test('旧い ID を ID と引数に読み替える', () => {
  assert.deepEqual(legacyCommand('task.focus.3'), { id: 'task.focus', args: { index: 3 } });
  assert.deepEqual(legacyCommand('layout.apply.review'), { id: 'layout.apply', args: { name: 'review' } });
  assert.equal(legacyCommand('task.focus'), null);
  assert.equal(legacyCommand('panel.openChat'), null);
});

test('渡していない必須の引数', () => {
  const info = { id: 'task.move', title: '', args: { type: 'object', required: ['task', 'to'] } };
  assert.deepEqual(missingArgs(info, { task: 'a' }), ['to']);
  assert.deepEqual(missingArgs({ id: 'x.y', title: '' }, {}), []);
});
