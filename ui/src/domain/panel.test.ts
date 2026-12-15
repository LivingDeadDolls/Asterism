import assert from 'node:assert/strict';
import { test } from 'node:test';
import { panelTitle } from './panel.ts';

test('panelTitle', () => {
  assert.equal(panelTitle({ kind: 'chat' }, []), 'Chat');
  assert.equal(panelTitle({ kind: 'terminal' }, []), 'Terminal', 'プロファイルもコマンドも無いとき');
  assert.equal(panelTitle({ kind: 'terminal', profile: 'zsh' }, []), 'zsh');
  assert.equal(panelTitle({ kind: 'terminal', profile: 'zsh', command: '/usr/local/bin/claude --model x' }, []), 'claude', 'コマンドを優先し、名前だけ');
  assert.equal(panelTitle({ kind: 'terminal', profile: 'zsh' }, ['zsh', 'zsh 2']), 'zsh 3', '重なったら番号');
  assert.equal(panelTitle({ kind: 'diff' }, ['zsh']), 'Diff');
});
