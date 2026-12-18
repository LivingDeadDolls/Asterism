import assert from 'node:assert/strict';
import test from 'node:test';
import { ciSummary, type CiCheck } from './scm.ts';

const c = (state: CiCheck['state']): CiCheck => ({ name: state, state, url: '' });
test('CI のまとめ: 実行中 > 失敗 > 成功、CI が無ければ null', () => {
  assert.equal(ciSummary([c('success'), c('pending'), c('failure')]), 'pending');
  assert.equal(ciSummary([c('success'), c('failure')]), 'failure');
  assert.equal(ciSummary([c('success'), c('neutral')]), 'success');
  assert.equal(ciSummary([c('neutral')]), null);
  assert.equal(ciSummary([]), null);
});
