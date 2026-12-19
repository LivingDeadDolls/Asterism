import assert from 'node:assert/strict';
import { test } from 'node:test';
import { initialAgent } from './initial-agent.ts';

test('既定のエージェントを止めてあれば、起動できる最初のエージェントを選ぶ', () => {
  assert.equal(initialAgent({ claude: { enabled: false }, codex: { enabled: true } }, 'claude'), 'codex');
});

test('既定のエージェントが起動できればそれを選ぶ', () => {
  assert.equal(initialAgent({ codex: { enabled: true }, claude: { enabled: true } }, 'claude'), 'claude');
});

test('既定が無い名前・どれも起動できないときは、起動できるもの・null', () => {
  assert.equal(initialAgent({ codex: { enabled: true } }, 'gemini'), 'codex');
  assert.equal(initialAgent({ claude: { enabled: false } }, 'claude'), null);
});
