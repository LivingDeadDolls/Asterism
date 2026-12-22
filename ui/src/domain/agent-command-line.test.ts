import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import test from 'node:test';
import { agentCommandLine, agentLaunchLine, canStartReadOnly, CODEX_HOOKS, forkCommand, resumeLine, setCodexHookTrust } from './agent-command-line.ts';
import type { TaskLaunch } from './task.ts';

const launch = (over: Partial<TaskLaunch> = {}): TaskLaunch => ({
  branch: '',
  worktreeName: '',
  location: '',
  model: '',
  effort: '',
  permission: 'normal',
  prompt: '',
  issue: null,
  mode: 'terminal',
  ...over,
});

test('claude: フックの設定と、Asterism の承認モードに合わせた権限のモードを付ける', () => {
  assert.equal(
    agentCommandLine('claude', launch({ model: 'claude-haiku-5-5', prompt: "it's $(x)" }), 'supervised'),
    `claude --settings "\${ASTERISM_HOME:-$HOME/.asterism}/agent-hooks/claude.json" --permission-mode manual --model 'claude-haiku-5-5' 'it'\\''s $(x)'`,
  );
  assert.match(agentCommandLine('claude', launch({ permission: 'full' }), 'supervised'), /--permission-mode bypassPermissions/);
  assert.match(agentCommandLine('/usr/local/bin/claude', launch(), 'auto_accept_edits'), /--permission-mode acceptEdits/);
});

test('codex: 端末の通知（OSC 9）を出させ、モデルとエフォートは codex の書き方', () => {
  const line = agentCommandLine('codex', launch({ model: 'gpt-5', effort: 'high', permission: 'full' }), 'supervised');
  assert.match(line, /^codex -c tui\.notification_method=osc9 /);
  assert.match(line, / -m 'gpt-5' -c 'model_reasoning_effort=high' --dangerously-bypass-approvals-and-sandbox$/);
});

test('codex: セッション ID を受けるフック（SessionStart）を -c で渡し、Codex が出した信頼の印があればそれも渡す', () => {
  // シェルが引用を外した後に Codex が受け取る引数（ASTERISM_HOME はここでは展開せず、フックを動かすときに Codex のシェルが展開する）
  const words = (line: string) => execFileSync('/bin/sh', ['-c', `printf '%s\\n' ${line.replace(/^codex /, '')}`], { encoding: 'utf8' }).split('\n');
  const command = '"${ASTERISM_HOME:-$HOME/.asterism}/agent-hooks/codex-hook" SessionStart';
  const hooks = `hooks.SessionStart=[{hooks=[{type="command",command=${JSON.stringify(command)},timeout=15}]}]`;
  assert.equal(CODEX_HOOKS, hooks, 'Codex に印を出させるときも同じ定義を渡す');
  const lines = () => [agentLaunchLine('codex', 'supervised'), resumeLine('codex', 'u-1', false, 'supervised')!];
  // 出せていない（古い Codex・出す前）なら印は渡さない（利用者が Codex で 1 回確認する）
  for (const line of lines()) {
    assert.ok(words(line).includes(hooks), line);
    assert.doesNotMatch(line, /hooks\.state/);
  }
  const trust = 'hooks.state={"/<session-flags>/config.toml:session_start:0:0"={trusted_hash="sha256:34671d9c219a337c82ca9d092d7ee6bbefd43e2f6f3c52885deedca452db3a1d"}}';
  setCodexHookTrust(trust);
  try {
    for (const line of lines()) assert.ok(words(line).includes(trust), line);
  } finally {
    setCodexHookTrust(null);
  }
  assert.doesNotMatch(agentLaunchLine('claude', 'supervised'), /hooks\./);
});

test('MCP サーバーを、claude は --mcp-config の JSON で（ほかのオプションの前に）、codex は -c で渡す。ほかのコマンドには渡さない', () => {
  const mcp = [
    { name: 'gh', command: '/bin/sh', args: ['-c', 'exec "$x" "$@"'], env: { TOKEN: 'keychain:github' } },
    { name: 'my.web', command: "it's", args: [], env: {} },
  ];
  const claude = agentCommandLine('claude --resume a', launch({ prompt: '-x' }), 'supervised', mcp);
  const json = `{"mcpServers":{"gh":{"command":"/bin/sh","args":["-c","exec \\"$x\\" \\"$@\\""],"env":{"TOKEN":"keychain:github"}},"my.web":{"command":"it'\\''s","args":[],"env":{}}}}`;
  assert.ok(claude.startsWith(`claude --resume a --mcp-config '${json}' --settings `), claude);
  assert.ok(claude.endsWith(" -- '-x'"), '最初の指示は --mcp-config に食われない');
  const codex = agentLaunchLine('codex', 'supervised', false, mcp);
  assert.ok(codex.startsWith(`codex -c 'mcp_servers.gh={command="/bin/sh", args=["-c", "exec \\"$x\\" \\"$@\\""], env={"TOKEN"="keychain:github"}, env_vars=["ASTERISM_HOME"]}' -c tui.`), codex);
  assert.ok(!codex.includes('my.web'), 'キーにそのまま書けない名前は Codex には渡さない');
  assert.equal(agentLaunchLine('gemini', 'supervised', false, mcp), 'gemini');
  assert.match(resumeLine('codex', 'u-1', false, 'supervised', false, mcp)!, /^codex resume 'u-1' -c 'mcp_servers\.gh=/);
  assert.doesNotMatch(agentLaunchLine('claude', 'supervised', false, []), /mcp-config/, '無ければ付けない');
});

test('調査（ワークツリーをあとで作る）は、ファイルを書き換えない形で起動する（全許可より強い）', () => {
  assert.match(agentCommandLine('claude', launch({ deferred: true, permission: 'full' }), 'full_access'), /--permission-mode plan/);
  const codex = agentCommandLine('codex', launch({ deferred: true, permission: 'full' }), 'supervised');
  assert.match(codex, /--sandbox read-only/);
  assert.doesNotMatch(codex, /dangerously/);
});

test('forkCommand は Claude Code だけ、セッションを分岐して続きから始める', () => {
  assert.equal(forkCommand('claude', 'abc'), "claude --resume 'abc' --fork-session");
  assert.equal(forkCommand('codex', 'abc'), null);
  // フック・権限のモード・最初の指示は、そのあとに付く
  assert.match(agentCommandLine(forkCommand('claude', 'abc')!, launch({ prompt: 'go' }), 'supervised'), /^claude --resume 'abc' --fork-session --settings .* --permission-mode manual 'go'$/);
});

test('ほかのコマンド: 最初の指示だけ', () => {
  assert.equal(agentCommandLine('gemini', launch({ model: 'x', prompt: 'hi' }), 'supervised'), "gemini 'hi'");
});

test('`-` で始まる指示は `--` の後ろに置く（オプションとして読ませない）', () => {
  assert.equal(agentCommandLine('gemini', launch({ prompt: '--help を説明して' }), 'supervised'), "gemini -- '--help を説明して'");
  assert.match(agentCommandLine('claude', launch({ prompt: '-v' }), 'supervised'), / -- '-v'$/);
});

test('列から起動するときは、フックと通知の引数だけ足す（ほかのコマンドはそのまま）', () => {
  assert.equal(agentLaunchLine('claude', 'supervised'), 'claude --settings "${ASTERISM_HOME:-$HOME/.asterism}/agent-hooks/claude.json" --permission-mode manual');
  assert.match(agentLaunchLine('codex', 'supervised'), /^codex -c tui.notification_method=osc9 /);
  assert.equal(agentLaunchLine('gemini --yolo', 'supervised'), 'gemini --yolo');
});

test('セッションの続きから・分岐して起動する', () => {
  assert.match(resumeLine('claude', 'abc', false, 'supervised')!, /^claude --resume 'abc' --settings /);
  assert.match(resumeLine('claude', 'abc', true, 'supervised')!, /^claude --resume 'abc' --fork-session --settings /);
  assert.equal(resumeLine('claude', undefined, false, 'supervised'), null, 'ID が無いと続きを選べない');
  assert.match(resumeLine('codex', 'u-1', true, 'supervised')!, /^codex fork 'u-1' -c tui/);
  assert.match(resumeLine('codex', undefined, false, 'supervised')!, /^codex resume --last /);
  assert.equal(resumeLine('gemini', 'x', false, 'supervised'), null);
});

test('読み取りだけで起動できるのは claude・codex の 1 つのコマンドだけ（複合コマンドは断る）', () => {
  assert.equal(canStartReadOnly('claude'), true);
  assert.equal(canStartReadOnly('/usr/local/bin/codex --x'), true);
  assert.equal(canStartReadOnly('claude && echo done'), false);
  assert.equal(canStartReadOnly('claude --dangerously-skip-permissions'), false, '権限を外すフラグ');
  assert.equal(canStartReadOnly('codex --dangerously-bypass-approvals-and-sandbox'), false);
  assert.equal(canStartReadOnly('codex --yolo'), false);
  assert.equal(canStartReadOnly('claude; rm -rf x'), false);
  assert.equal(canStartReadOnly('gemini'), false);
  assert.equal(canStartReadOnly('claude --'), false, 'オプションの終わりがあると読み取りの引数が効かない');
  assert.equal(canStartReadOnly('claude "--"'), false, '引用符で囲んでも同じ');
  assert.equal(canStartReadOnly("codex '--'"), false);
  assert.equal(canStartReadOnly('codex # 作業用'), false, 'コメントで後ろの引数が消える');
  assert.equal(canStartReadOnly('codex\n'), false, '末尾の改行で、読み取りの引数の前に実行される');
  assert.equal(canStartReadOnly(' claude '), true, '前後のスペースはよい');
  assert.equal(canStartReadOnly('claude --model opus-4'), true, '単純な引数は使える');
});

test('タブ・改行を含む指示は ANSI-C の引用で、文字として渡す（打ち込むとタブが補完として消えるため）', () => {
  // ' は \x27 で書く（\' の後ろの ! を bash 3.2 が履歴展開して失敗するため）
  assert.equal(agentCommandLine('gemini', launch({ prompt: "a\tb\nc'd!e" }), 'supervised'), "gemini $'a\\tb\\nc\\x27d!e'");
  assert.equal(agentCommandLine('gemini', launch({ prompt: 'plain' }), 'supervised'), "gemini 'plain'");
});
