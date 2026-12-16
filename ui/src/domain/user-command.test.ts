import assert from 'node:assert/strict';
import test from 'node:test';
import { userCommandSpecs } from './user-command.ts';

test('user.<名前> の ID、title が無ければ名前、when は開いているタスクがあることと合わせる', () => {
  assert.deepEqual(
    userCommandSpecs({
      test: { command: 'pnpm test', title: 'テスト', when: 'agent == claude || taskDone' },
      build: { command: 'make', profile: 'bash' },
      empty: { command: '  ' },
    }),
    [
      { id: 'user.test', name: 'test', title: 'ユーザーコマンド: テスト', when: 'activeTask && (agent == claude || taskDone)', line: 'pnpm test' },
      { id: 'user.build', name: 'build', title: 'ユーザーコマンド: build', when: 'activeTask', line: 'make', profile: 'bash' },
    ],
  );
  assert.deepEqual(userCommandSpecs(undefined), []);
});
