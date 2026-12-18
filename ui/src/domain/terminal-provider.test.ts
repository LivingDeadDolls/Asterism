import assert from 'node:assert/strict';
import test from 'node:test';
import type { AgentProfile } from './config/types.gen';
import { profileKeyOfCommand, providerOfCommand } from './terminal-provider.ts';

const profiles = {
  claude: { terminal_command: 'claude', provider: 'anthropic' },
  codex: { terminal_command: '/opt/bin/codex --foo', provider: 'openai' },
  gemini: { provider: 'google' },
  mine: { terminal_command: 'my-agent' },
} as unknown as Record<string, AgentProfile>;

test('providerOfCommand: 前面のコマンドがエージェントの CLI ならプロバイダー', () => {
  assert.equal(providerOfCommand('claude', profiles), 'anthropic');
  assert.equal(providerOfCommand('codex', profiles), 'openai', 'terminal_command のパスと引数は見ない');
  assert.equal(providerOfCommand('gemini', profiles), 'google', 'terminal_command が無ければプロファイルの名前');
  assert.equal(providerOfCommand('my-agent', profiles), null, 'プロバイダーの無いプロファイル');
  assert.equal(providerOfCommand('vim', profiles), null);
  assert.equal(providerOfCommand(null, profiles), null);
});

test('コマンドからプロファイルのキー: 同じ名前のキー、無ければ terminal_command の名前が合うもの、それも無ければコマンドの名前', () => {
  const profiles = { work: { terminal_command: 'claude --x' }, codex: {} } as never;
  assert.equal(profileKeyOfCommand('claude', profiles), 'work');
  assert.equal(profileKeyOfCommand('/usr/local/bin/codex', profiles), 'codex');
  assert.equal(profileKeyOfCommand('gemini', profiles), 'gemini');
});
