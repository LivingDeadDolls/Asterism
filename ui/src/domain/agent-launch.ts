import type { ResolvedConfig } from './config/snapshot.ts';

/** 起動するエージェント（設定 agents.profiles.<名前> の command・args・env）。 */
export interface AgentLaunchSpec {
  program: string;
  args: string[];
  env: Record<string, string>;
}

/** 設定 agents.profiles.<名前> の command・args・env から、起動するエージェントを決める。command が無ければ null。 */
export function agentLaunchSpec(config: ResolvedConfig | undefined, agent: string): AgentLaunchSpec | null {
  const p = config?.agents.profiles?.[agent];
  if (!p?.command) return null;
  return { program: p.command, args: p.args ?? [], env: p.env ?? {} };
}
