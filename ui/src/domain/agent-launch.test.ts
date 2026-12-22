import assert from 'node:assert/strict';
import test from 'node:test';
import { agentLaunchSpec } from './agent-launch.ts';
import type { ResolvedConfig } from './config/snapshot.ts';

const config = (profiles: Record<string, unknown>) => ({ agents: { profiles } }) as unknown as ResolvedConfig;

test('プロファイルの command・args・env から起動するエージェントを決め、無いものは null', () => {
  const c = config({ claude: { command: 'npx', args: ['-y', 'x'], env: { A: '1' } }, bare: { command: 'agent' }, nocmd: { args: ['a'] } });
  assert.deepEqual(agentLaunchSpec(c, 'claude'), { program: 'npx', args: ['-y', 'x'], env: { A: '1' } });
  assert.deepEqual(agentLaunchSpec(c, 'bare'), { program: 'agent', args: [], env: {} });
  assert.equal(agentLaunchSpec(c, 'nocmd'), null);
  assert.equal(agentLaunchSpec(c, 'missing'), null);
  assert.equal(agentLaunchSpec(undefined, 'claude'), null);
});
