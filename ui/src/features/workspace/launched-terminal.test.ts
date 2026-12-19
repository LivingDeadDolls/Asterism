import assert from 'node:assert/strict';
import { test } from 'node:test';
import { terminalAppears } from './launched-terminal.ts';

test('頼まれたターミナルが core にできるまで見直し、できたら true', async () => {
  let calls = 0;
  const list = async () => (++calls < 3 ? [] : [{ task: 'web-app/t', panel: 'agent-1-0', exited: false }]);
  assert.equal(await terminalAppears(list, 'web-app/t', 'agent-1-0', 5, 1), true);
  assert.equal(calls, 3);
});

test('上限まで見直してもできなければ false（別のタスク・終わったターミナルは数えない）', async () => {
  const list = async () => [
    { task: 'web-app/other', panel: 'agent-1-0', exited: false },
    { task: 'web-app/t', panel: 'agent-1-0', exited: true },
  ];
  assert.equal(await terminalAppears(list, 'web-app/t', 'agent-1-0', 3, 1), false);
});
