import type { McpServerSpec } from './agent-launch.ts';
import { shellQuote, typedShellQuote } from './shell-quote.ts';
import type { TaskLaunch } from './task.ts';

/** Asterism の承認モード（設定 approval.mode）。 */
export type ApprovalModeName = 'supervised' | 'auto_accept_edits' | 'full_access';

/** Claude Code の `--permission-mode` の値（Asterism の承認モードに合わせる。利用者の Claude Code の既定より強い）。 */
const CLAUDE_MODE: Record<ApprovalModeName, string> = { supervised: 'manual', auto_accept_edits: 'acceptEdits', full_access: 'bypassPermissions' };

/** Asterism が起動時に書く、Claude Code のフックの設定（`--settings`）。シェルが ASTERISM_HOME を展開する */
const CLAUDE_SETTINGS = '"${ASTERISM_HOME:-$HOME/.asterism}/agent-hooks/claude.json"';

/**
 * Codex に起動のたびに渡すフック（利用者の Codex の設定ファイルは書き換えない）。SessionStart でセッション ID を受け、
 * 再開・休止・ワークツリーへの引き継ぎに使う（Codex は最初のターンの始まりと、resume・fork・/clear の後に送る）。
 * 入口のスクリプトは Asterism が起動時に書く（src-tauri の codex_hook.rs）。シェルが ASTERISM_HOME を展開する
 */
const CODEX_HOOK = '"${ASTERISM_HOME:-$HOME/.asterism}/agent-hooks/codex-hook" SessionStart';
export const CODEX_HOOKS = `hooks.SessionStart=[{hooks=[{type="command",command=${JSON.stringify(CODEX_HOOK)},timeout=15}]}]`;
/**
 * Codex は確認していないフックを飛ばす。確認済みの印（`-c hooks.state=…`）も一緒に渡す。
 * 印のハッシュは数え方をまねず、Codex 自身に出させたもの（起動時に app/codex-hook-trust.ts が CODEX_HOOKS を渡して受け取る）。
 * 利用者の設定の hooks.state とは混ざり、利用者のフックの印は消えない（codex-cli 0.178.0 で確認）。
 * 出せていなければ渡さない: Codex が「Hooks need review」を出し、利用者が 1 回確認する（確認するまでセッションは記録されず、
 * ワークツリーへの引き継ぎは create-worktree-later.ts の履歴から引く予備に落ちる）
 */
let codexTrust: string | null = null;

/** Codex が出した信頼の印を、これから作るコマンド行に使う（null なら渡さない） */
export function setCodexHookTrust(trust: string | null) {
  codexTrust = trust;
}

/**
 * ターミナルで起動するときのコマンド行（P9: エージェントの TUI）。コマンド名でエージェントを見分け、その CLI の引数を付ける:
 * - claude: MCP サーバー（--mcp-config）、フックの設定（承認ルール・状態の知らせ）、権限のモード（調査なら plan）、モデル、エフォート
 * - codex: MCP サーバー（-c mcp_servers.<名前>）、承認待ちとターンの終わりを端末の通知（OSC 9）で出させる、セッション ID を受けるフック、モデル、エフォート、全許可（調査なら読み取りだけのサンドボックス）
 * - ほか: 最初の指示だけ
 * 最初の指示は、シェルで展開されない 1 語にする。
 * shortcut: エージェントの見分けはコマンド名。プロファイルの設定で選べるようにするときは、agents.profiles に項目を足す
 */
/**
 * ターミナルで起動するコマンド: プロファイルの terminal_command（空白だけなら無いものとする）か、プロファイルの名前。
 * 空なら空文字（呼ぶ側が断る。空のまま最初の指示を付けると、指示そのものをシェルが実行するため）
 */
export const terminalCommandOf = (profile: { terminal_command?: string | null } | undefined, agent: string) =>
  profile?.terminal_command?.trim() || agent.trim();

/** コマンド行の先頭のコマンドの名前（`/usr/local/bin/claude --x` なら claude） */
export const commandName = (command: string) => command.trim().split(/\s+/)[0]?.split('/').pop() ?? '';

/**
 * ターミナルで、読み取りだけ（調査）で起動できるエージェントか（Claude Code の plan、Codex の read-only）。
 * 単純な語の並びとして読めるものに限る（`claude && x` の複合コマンドや `codex # メモ` のコメントでは、読み取りの引数が効かない）
 */
export const canStartReadOnly = (command: string) =>
  ['claude', 'codex'].includes(commandName(command)) &&
  // シェルが特別に読む文字（; & | < > ` $ ( ) 引用符 \ # * ? ~ { } [ ] 改行など）を使っていない、単純な語の並びに限る。
  // 使っていると、後ろに付ける読み取りの引数が別のコマンドに付く・コメントになる・オプションとして読まれない、などで効かなくなる
  // 起動に渡すのは元の文字列なので、trim せずに検査する（前後はスペース・タブだけ許す。改行があると、その前で実行されてしまう）
  /^[ \t]*[\w./@%+=:,-]+(?:[ \t]+[\w./@%+=:,-]+)*[ \t]*$/.test(command) &&
  // オプションの終わり（--）があると、後ろに付ける読み取りの引数がオプションとして読まれない。
  // 権限を外すフラグ（--dangerously-…・--yolo・--full-auto）は、後ろの読み取りの引数とどちらが勝つか確かめていないので断る
  !command
    .trim()
    .split(/\s+/)
    .some((w) => w === '--' || w.includes('dangerously') || w === '--yolo' || w === '--full-auto');

export function agentCommandLine(command: string, launch: TaskLaunch, mode: ApprovalModeName, mcp: McpServerSpec[] = []): string {
  const name = commandName(command);
  const full = launch.permission === 'full' ? 'full_access' : mode;
  const parts = [command];
  if (name === 'claude') {
    // --mcp-config は後ろの語を続けて設定として読むので、ほかのオプションの前に置く（最初の指示を食わないように）
    if (mcp.length) parts.push('--mcp-config', shellQuote(claudeMcpConfig(mcp)));
    // 調査（ワークツリーをあとで作る）では、ファイルを書き換えない plan モードで起動する
    parts.push('--settings', CLAUDE_SETTINGS, '--permission-mode', launch.deferred ? 'plan' : CLAUDE_MODE[full]);
    if (launch.model) parts.push('--model', shellQuote(launch.model));
    if (launch.effort) parts.push('--effort', shellQuote(launch.effort));
  } else if (name === 'codex') {
    for (const s of mcp) if (CODEX_KEY.test(s.name)) parts.push('-c', shellQuote(codexMcpServer(s)));
    parts.push('-c', 'tui.notification_method=osc9', '-c', shellQuote('tui.notifications=["agent-turn-complete","approval-requested"]'), '-c', 'tui.notification_condition=always');
    parts.push('-c', shellQuote(CODEX_HOOKS), ...(codexTrust ? ['-c', shellQuote(codexTrust)] : []));
    if (launch.model) parts.push('-m', shellQuote(launch.model));
    if (launch.effort) parts.push('-c', shellQuote(`model_reasoning_effort=${launch.effort}`));
    if (launch.deferred) parts.push('--sandbox', 'read-only');
    else if (full === 'full_access') parts.push('--dangerously-bypass-approvals-and-sandbox');
  }
  const prompt = launch.prompt.trim();
  // `-` で始まる指示は、CLI にオプションとして読まれないよう `--` の後ろに置く
  // 打ち込んで渡すので、タブ・改行などは $'…' の \t \n で書く（引用符の中でもタブは補完として読まれて消える）
  if (prompt) parts.push(...(prompt.startsWith('-') ? ['--'] : []), typedShellQuote(prompt));
  return parts.join(' ');
}

/** 最初の指示もモデルの指定も無く、エージェントの CLI を起動するときのコマンド行（タブ列の ⌄ の列から。フックと通知の引数だけ足す） */
export function agentLaunchLine(command: string, mode: ApprovalModeName, deferred = false, mcp: McpServerSpec[] = []): string {
  // 調査中のタスク（ワークツリーをあとで作る）なら、どの口から起動しても読み取りだけにする
  const bare: TaskLaunch = { branch: '', worktreeName: '', location: '', model: null, effort: null, permission: 'normal', prompt: '', issue: null, mode: 'terminal', deferred };
  return agentCommandLine(command, bare, mode, mcp);
}

/** Claude Code の `--mcp-config` に渡す JSON（`{"mcpServers": {名前: {command, args, env}}}`） */
const claudeMcpConfig = (mcp: McpServerSpec[]) =>
  JSON.stringify({ mcpServers: Object.fromEntries(mcp.map((s) => [s.name, { command: s.command, args: s.args, env: s.env }])) });

/** Codex の `-c` のキーにそのまま書ける名前（ほかの名前のサーバーは Codex には渡さない） */
const CODEX_KEY = /^[A-Za-z0-9_-]+$/;

/** Codex の `-c mcp_servers.<名前>={…}`（値は TOML のインラインテーブル。JSON の文字列は TOML の基本文字列としても読める） */
function codexMcpServer(s: McpServerSpec): string {
  const q = (v: string) => JSON.stringify(v);
  const env = Object.entries(s.env).map(([k, v]) => `${q(k)}=${q(v)}`);
  // Codex はサーバーに決まった環境変数しか渡さないので、secret-exec の場所を決める ASTERISM_HOME も渡させる
  return `mcp_servers.${s.name}={command=${q(s.command)}, args=[${s.args.map(q).join(', ')}], env={${env.join(', ')}}, env_vars=["ASTERISM_HOME"]}`;
}

/** Claude Code なら、セッションを分岐して続きから始めるコマンド（--resume --fork-session）。ほかのエージェントは null */
export function forkCommand(command: string, sessionId: string): string | null {
  return commandName(command) === 'claude' ? `${command} --resume ${shellQuote(sessionId)} --fork-session` : null;
}

/**
 * エージェントのセッションの続きから（fork なら分岐した別のセッションとして）起動するコマンド行。フックと通知の引数も足す。
 * Codex でセッション ID が分からないときは、このフォルダの最後のセッション（`codex resume --last`。作業フォルダで絞られる）。
 * 再開の仕方を知らないエージェントは null
 */
export function resumeLine(agent: string, id: string | undefined, fork: boolean, mode: ApprovalModeName, deferred = false, mcp: McpServerSpec[] = []): string | null {
  if (agent === 'claude' && id) return agentLaunchLine(`claude --resume ${shellQuote(id)}${fork ? ' --fork-session' : ''}`, mode, deferred, mcp);
  if (agent === 'codex') return agentLaunchLine(`codex ${fork ? 'fork' : 'resume'} ${id ? shellQuote(id) : '--last'}`, mode, deferred, mcp);
  return null;
}
