import assert from 'node:assert/strict';
import test from 'node:test';
import { laneOf } from './core-lane.ts';

test('git・gh を呼ぶものは待ち行列の外、ターミナルは別の列、そのほかは 1 本の列', () => {
  assert.equal(laneOf('worktree.create'), 'slow');
  assert.equal(laneOf('scm.diff'), 'slow');
  assert.equal(laneOf('forge.prStatus'), 'slow');
  assert.equal(laneOf('terminal.write'), 'terminal');
  assert.equal(laneOf('terminal.closeTask'), 'terminal');
  assert.equal(laneOf('terminal.which'), 'slow', 'ログインシェルを起こすので、打った文字を待たせない');
  assert.equal(laneOf('terminal.wait'), 'slow', '待つものはターミナルの列に並べない');
  assert.equal(laneOf('agent.wait'), 'slow');
  assert.equal(laneOf('agentHistory.list'), 'slow');
  assert.equal(laneOf('task.markDone'), 'main');
  assert.equal(laneOf('agent.answer'), 'main');
  assert.equal(laneOf('terminals.x'), 'main', '前置きは区切りの . まで見る');
});
