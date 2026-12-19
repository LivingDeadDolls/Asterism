import assert from 'node:assert/strict';
import test from 'node:test';
import { applyRow, askToRequest, type ConversationRow, type ConversationTarget } from './conversation-rows.ts';
import type { AgentEmission } from './session-event.ts';

/** 当てたものを文字で並べる的。 */
function recorder() {
  const out: string[] = [];
  const tools = new Set<string>();
  const target: ConversationTarget = {
    user: (t) => out.push(`user ${t}`),
    apply: (e: AgentEmission) => {
      if (e.type === 'tool_start') tools.add(e.toolId);
      out.push(
        e.type === 'message_chunk' || e.type === 'thought_chunk'
          ? `${e.type} ${e.text}`
          : e.type === 'permission'
            ? `permission ${e.requestId} ${e.request.command ?? '-'}`
            : e.type === 'tool_start'
              ? `tool_start ${e.toolId} ${e.kind}`
              : e.type === 'tool_end'
                ? `tool_end ${e.toolId} ${e.ok}`
                : e.type,
      );
    },
    resolved: (id, allow, by) => out.push(`resolved ${id} ${allow} ${by}`),
    hasTool: (id) => tools.has(id),
  };
  return { out, target };
}

const ask = (command: string) => ({ title: `${command} を実行`, kind: 'execute', rawInput: { command }, paths: ['/w/src/a.ts'], options: [] });

test('バックエンドの行を、記録した順にタイムラインへ当てる', () => {
  const rows: ConversationRow[] = [
    { seq: 1, kind: 'acp', entry: { agentSession: 's-1', loaded: false } },
    { seq: 2, kind: 'user', entry: { text: 'hello' } },
    { seq: 3, kind: 'thought', entry: { text: '考え中' } },
    { seq: 4, kind: 'agent', entry: { text: '受け取りました: hello' } },
    { seq: 5, kind: 'tool', entry: { id: 'call-1', kind: 'execute', title: 'ls を実行', status: 'pending' } },
    { seq: 6, kind: 'resolve', entry: { id: null, request: ask('rm -rf build'), allow: false, by: 'auto' } },
    { seq: 7, kind: 'permission', entry: { id: 3, request: ask('npm test') } },
    { seq: 8, kind: 'resolve', entry: { id: 3, request: ask('npm test'), allow: true, by: 'user' } },
    { seq: 9, kind: 'tool', entry: { id: 'call-1', kind: null, title: null, status: 'completed' } },
    { seq: 10, kind: 'turn', entry: { stopReason: 'end_turn' } },
    { seq: 11, kind: 'error', entry: { message: 'エージェントを起動できませんでした' } },
  ];
  const { out, target } = recorder();
  rows.forEach((r) => applyRow(r, target, 'claude'));
  assert.deepEqual(out, [
    'user hello',
    'thought_chunk 考え中',
    'message_chunk 受け取りました: hello',
    'tool_start call-1 execute',
    'permission auto6 rm -rf build',
    'resolved auto6 false auto',
    'permission b3 npm test',
    'resolved b3 true user',
    'tool_end call-1 true',
    'turn_end',
    'error',
  ]);
});

test('前の作り（画面が書いた emit・requestId つきの resolve）の行が混ざっていても落ちない', () => {
  const rows: ConversationRow[] = [
    { seq: 1, kind: 'emit', entry: { type: 'message_chunk', text: '台本' } },
    { seq: 2, kind: 'emit', entry: { type: 'permission', requestId: 'p3', request: { agent: 'claude', kind: 'edit', paths: [] } } },
    { seq: 3, kind: 'resolve', entry: { requestId: 'p3', allow: true, by: 'user' } },
    { seq: 4, kind: 'user', entry: { text: 'つづき' } },
    { seq: 5, kind: 'agent', entry: { text: '本物' } },
    { seq: 6, kind: 'unknown', entry: { x: 1 } },
    { seq: 7, kind: 'agent', entry: 'not-an-object' },
  ];
  const { out, target } = recorder();
  rows.forEach((r) => applyRow(r, target, 'claude'));
  assert.deepEqual(out, ['message_chunk 台本', 'permission p3 -', 'resolved p3 true user', 'user つづき', 'message_chunk 本物']);
});

test('権限の要求: コマンドは rawInput の command（文字列か配列）か cmd、パスは文字列だけ', () => {
  assert.deepEqual(askToRequest({ kind: 'execute', rawInput: { command: ['npm', 'test'] }, paths: ['a', 1] }, 'codex'), {
    agent: 'codex',
    kind: 'execute',
    command: 'npm test',
    paths: ['a'],
  });
  assert.deepEqual(askToRequest(null, 'claude'), { agent: 'claude', kind: 'other', paths: [] });
});

test('お知らせ（選んだモデルを当てられなかったなど）は notice。前の版が error で書いた同じ文も notice として読む', () => {
  const rows: ConversationRow[] = [
    { seq: 1, kind: 'notice', entry: { message: 'このエージェントでは推論の強さに xhigh を選べません（選べるもの: low, high）。low のまま動きます' } },
    { seq: 2, kind: 'error', entry: { message: 'このエージェントではモデルに big を選べません（選べるもの: small）。small のまま動きます' } },
    { seq: 3, kind: 'error', entry: { message: 'このエージェントはモデルを選べません。big ではなく、エージェントの既定で動きます' } },
    { seq: 4, kind: 'error', entry: { message: '推論の強さを high にできませんでした: timeout' } },
    { seq: 5, kind: 'error', entry: { message: 'エージェントを起動できません' } },
  ];
  const { out, target } = recorder();
  rows.forEach((r) => applyRow(r, target, 'claude'));
  assert.deepEqual(out, ['notice', 'notice', 'notice', 'notice', 'error']);
});
