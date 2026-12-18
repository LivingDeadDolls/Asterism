import type { ResolvedConfig } from './config/snapshot.ts';

/** エージェントに渡す MCP サーバー（stdio）。 */
export interface McpServerSpec {
  name: string;
  command: string;
  args: string[];
  env: Record<string, string>;
}

/** 起動するエージェント（設定 agents.profiles.<名前> の command・args・env と、渡す MCP サーバー）。 */
export interface AgentLaunchSpec {
  program: string;
  args: string[];
  env: Record<string, string>;
  /** 設定 mcp.servers のうち、このエージェントに渡すもの（Rust の `Mcp::for_agent` と同じ規則） */
  mcpServers: McpServerSpec[];
}

/** 設定 agents.profiles.<名前> の command・args・env から、起動するエージェントを決める。command が無ければ null。 */
export function agentLaunchSpec(config: ResolvedConfig | undefined, agent: string): AgentLaunchSpec | null {
  const p = config?.agents.profiles?.[agent];
  if (!p?.command) return null;
  return { program: p.command, args: p.args ?? [], env: p.env ?? {}, mcpServers: mcpServersFor(config, agent) };
}

/** そのエージェントに渡す MCP サーバー（名前の順）。止めたもの・コマンドが空のもの・別のエージェントに限ったものは渡さない。 */
export function mcpServersFor(config: ResolvedConfig | undefined, agent: string): McpServerSpec[] {
  return Object.entries(config?.mcp?.servers ?? {})
    .filter(([, s]) => (s.enabled ?? true) && !!s.command && (!s.agents?.length || s.agents.includes(agent)))
    .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
    .map(([name, s]) => ({ name, command: s.command ?? '', args: s.args ?? [], env: s.env ?? {} }));
}
