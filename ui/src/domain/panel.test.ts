import assert from 'node:assert/strict';
import { test } from 'node:test';
import { panelTitle, uniqueTitle } from './panel.ts';

test('panelTitle', () => {
  assert.equal(panelTitle({ kind: 'chat' }, []), 'Chat');
  assert.equal(panelTitle({ kind: 'terminal' }, []), 'Terminal', 'プロファイルもコマンドも無いとき');
  assert.equal(panelTitle({ kind: 'terminal', profile: 'zsh' }, []), 'zsh');
  assert.equal(panelTitle({ kind: 'terminal', profile: 'zsh', command: '/usr/local/bin/claude --model x' }, []), 'claude', 'コマンドを優先し、名前だけ');
  assert.equal(panelTitle({ kind: 'terminal', profile: 'zsh' }, ['zsh', 'zsh 2']), 'zsh 3', '重なったら番号');
  assert.equal(panelTitle({ kind: 'diff' }, ['zsh']), 'Diff');
  assert.equal(panelTitle({ kind: 'terminal', profile: 'zsh', command: 'claude' }, [], '{profile}: {command}'), 'zsh: claude', 'テンプレート');
  assert.equal(panelTitle({ kind: 'terminal' }, [], '{profile}'), 'Terminal', '空になったら種類の名前');
  assert.equal(panelTitle({ kind: 'chat' }, [], '{profile}'), 'Chat', 'テンプレートは Terminal だけ');
});

test('uniqueTitle: 前面のコマンドに追従して付け直すときも、ほかのタブと同じ名前にしない', () => {
  assert.equal(uniqueTitle('claude', ['Chat', 'zsh']), 'claude');
  assert.equal(uniqueTitle('claude', ['claude']), 'claude 2');
  assert.equal(uniqueTitle('claude', ['claude', 'claude 2']), 'claude 3');
});
