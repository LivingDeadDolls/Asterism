import assert from 'node:assert/strict';
import { test } from 'node:test';
import { moveItem } from './reorder.ts';

test('moveItem', () => {
  assert.deepEqual(moveItem(['a', 'b', 'c'], 'a', 'c'), ['b', 'c', 'a']);
  assert.deepEqual(moveItem(['a', 'b', 'c'], 'c', 'a'), ['c', 'a', 'b']);
  assert.deepEqual(moveItem(['a', 'b', 'c'], 'b', 'c'), ['a', 'c', 'b']);
  assert.deepEqual(moveItem(['a', 'b', 'c'], 'b', 'b'), ['a', 'b', 'c']);
  assert.deepEqual(moveItem(['a', 'b'], 'x', 'a'), ['a', 'b']);
});
