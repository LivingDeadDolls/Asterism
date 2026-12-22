import assert from 'node:assert/strict';
import test from 'node:test';
import { agentLaunchSpec } from './agent-launch.ts';
import type { ResolvedConfig } from './config/snapshot.ts';

const config = (profiles: Record<string, unknown>, servers: Record<string, unknown> = {}) =>
  ({ agents: { profiles }, mcp: { servers } }) as unknown as ResolvedConfig;

test('プロファイルの command・args・env から起動するエージェントを決め、無いものは null', () => {
  const c = config({ claude: { command: 'npx', args: ['-y', 'x'], env: { A: '1' } }, bare: { command: 'agent' }, nocmd: { args: ['a'] } });
  assert.deepEqual(agentLaunchSpec(c, 'claude'), { program: 'npx', args: ['-y', 'x'], env: { A: '1' }, mcpServers: [] });
  assert.deepEqual(agentLaunchSpec(c, 'bare'), { program: 'agent', args: [], env: {}, mcpServers: [] });
  assert.equal(agentLaunchSpec(c, 'nocmd'), null);
  assert.equal(agentLaunchSpec(c, 'missing'), null);
  assert.equal(agentLaunchSpec(undefined, 'claude'), null);
});

test('MCP サーバーは全部のエージェントに渡す（エージェントを限ったもの・止めたもの・コマンドの無いものは除く）', () => {
  const c = config(
    { claude: { command: 'a' }, codex: { command: 'b' } },
    {
      web: { command: 'npx', args: ['-y', 'pw'], env: { K: 'v' } },
      'codex-only': { command: 'x', agents: ['codex'] },
      off: { command: 'y', enabled: false },
      empty: { command: '' },
    },
  );
  assert.deepEqual(agentLaunchSpec(c, 'claude')?.mcpServers, [{ name: 'web', command: 'npx', args: ['-y', 'pw'], env: { K: 'v' } }]);
  assert.deepEqual(
    agentLaunchSpec(c, 'codex')?.mcpServers.map((s) => s.name),
    ['codex-only', 'web'],
  );
});
