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

/**
 * 環境変数の `keychain:<名前>` をキーチェーンから読んで起動する入口（アプリが起動時に書く。src-tauri/src/secret_exec.rs）。
 * 起動する側のシェルが ASTERISM_HOME を展開する。値はコマンド行にもファイルにも書かない
 */
const SECRET_EXEC = 'exec "${ASTERISM_HOME:-$HOME/.asterism}/agent-hooks/secret-exec" "$@"';

/** 環境変数に `keychain:<名前>` があれば、起動を secret-exec で包む（無ければそのまま）。 */
export function withSecrets(command: string, args: string[], env: Record<string, string>): { command: string; args: string[] } {
  return Object.values(env).some((v) => v.startsWith('keychain:'))
    ? { command: '/bin/sh', args: ['-c', SECRET_EXEC, 'secret-exec', command, ...args] }
    : { command, args };
}

/** 設定 agents.profiles.<名前> の command・args・env から、起動するエージェントを決める。command が無ければ null。 */
export function agentLaunchSpec(config: ResolvedConfig | undefined, agent: string): AgentLaunchSpec | null {
  const p = config?.agents.profiles?.[agent];
  if (!p?.command) return null;
  const env = p.env ?? {};
  const { command: program, args } = withSecrets(p.command, p.args ?? [], env);
  return { program, args, env, mcpServers: mcpServersFor(config, agent) };
}

/**
 * そのエージェントに渡す MCP サーバー（名前の順）。止めたもの・コマンドが空のもの・別のエージェントに限ったものは渡さない。
 * 環境変数に `keychain:<名前>` があるサーバーは、起動するときにキーチェーンから読むよう包む
 */
export function mcpServersFor(config: ResolvedConfig | undefined, agent: string): McpServerSpec[] {
  return Object.entries(config?.mcp?.servers ?? {})
    .filter(([, s]) => (s.enabled ?? true) && !!s.command && (!s.agents?.length || s.agents.includes(agent)))
    .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
    .map(([name, s]) => {
      const env = s.env ?? {};
      return { name, ...withSecrets(s.command ?? '', s.args ?? [], env), env };
    });
}
