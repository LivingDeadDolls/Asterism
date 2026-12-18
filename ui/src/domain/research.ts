import type { ApprovalRule } from './config/types.gen.ts';
import { issuePrompt, type ImportedIssue } from './issue-import.ts';
import type { SessionEvent } from './session-event.ts';

/** 調査（ワークツリーをあとで作る）で起動するときに、エージェントに添える指示 */
export const RESEARCH_NOTE =
  'まず調査だけをしてください。今はリポジトリ本体（main）で動いているので、ファイルを作る・書き換える・消すことはしないでください。実装の方針がまとまったら、その内容を説明してください（ブランチとワークツリーは利用者があとで作ります）。';

/**
 * 調査のあいだの承認ルール（タスクの階層に書き、ワークツリーを作ったら消す）: ファイルの編集・削除・移動を止め、
 * シェルのコマンドと種類の分からないツールは全許可でも毎回人に聞く（チャットのとき。ターミナルの TUI では Asterism は deny だけを返すので、TUI が確認を出さない操作には効かない。コマンドからファイルを書き換えられるので、編集の禁止だけでは止められない）
 */
// agent は「**」（どのエージェントにも一致する点は「*」と同じ）。利用者が足した同じ内容のルール（agent は「*」）と見分け、
// ワークツリーを作ったときに調査のものだけを外すため
export const READ_ONLY_RULES: ApprovalRule[] = [
  ...(['edit', 'delete', 'move'] as const).map((kind): ApprovalRule => ({ agent: '**', kind, action: 'deny' })),
  { agent: '**', kind: 'execute', action: 'ask' },
  // MCP などの種類の分からないツールも書き換えられるので、全許可でも聞く
  { agent: '**', kind: 'other', action: 'ask' },
];

/** 調査のルールを先頭にそろえた一覧（判定は最初に一致したルールを使うので先頭に置く。利用者のほかのルールは順番を変えずに後ろに残す） */
export const withResearchRules = (own: ApprovalRule[]): ApprovalRule[] => [...READ_ONLY_RULES, ...own.filter((r) => !isReadOnlyRule(r))];

/** 調査のために足したルールか（ワークツリーを作ったら、これだけを外す。利用者が足したルールは残す） */
export const isReadOnlyRule = (r: ApprovalRule) =>
  READ_ONLY_RULES.some((x) => x.kind === r.kind && x.action === r.action && r.agent === x.agent && !r.command && !r.paths?.length && !r.locked);

/**
 * エージェントに渡す最初の指示。Issue の URL と本文・利用者の指示・調査の指示をつなぐ
 * （Issue と調査の指示は画面の欄には入れず、起動するときに裏で渡す）
 */
export function launchPrompt(o: { issue: ImportedIssue | null; prompt: string; deferred: boolean; title?: string }): string {
  // 調査だけを渡すと何を調べるかが伝わらないので、Issue も指示も無ければタスク名を添える
  // （調査でなければ空のまま返し、起動する側がタスク名を最初の発言にする）
  const subject = o.deferred && !o.issue && !o.prompt.trim() ? (o.title?.trim() ?? '') : '';
  return [o.issue ? issuePrompt(o.issue) : '', o.prompt.trim(), subject, o.deferred ? RESEARCH_NOTE : ''].filter(Boolean).join('\n\n');
}

/** チャットの会話から、人とエージェントの発言の文字を取り出す（引き継ぎに使う） */
export function chatTranscript(events: SessionEvent[]): string {
  return events
    .flatMap((e) => (e.type === 'user' ? [`[利用者]\n${e.text}`] : e.type === 'message' && e.text.trim() ? [`[エージェント]\n${e.text}`] : []))
    .join('\n');
}

/** 引き継ぎに渡す会話の上限（文字。多ければ終わりの方） */
export const HANDOFF_MAX = 40_000;

/** ワークツリーを作ったあと、新しく起動するエージェントへの最初の指示（調査の会話を引き継ぐ） */
export function handoffPrompt(o: { transcript: string | null; branch: string; path: string; resumed?: boolean }): string {
  const head = `ここまでリポジトリ本体で調査しました。ここからはワークツリー ${o.path}（ブランチ ${o.branch}）で、調査の結果に沿って実装してください。`;
  // セッションを続きから始めたとき（Claude Code）は、会話はもうエージェントが持っている
  if (o.resumed) return `${head}ファイルの編集もできます。`;
  if (!o.transcript?.trim()) return `${head}\n（調査の会話は見つかりませんでした。必要なら利用者に聞いてください）`;
  const t = o.transcript.length > HANDOFF_MAX ? o.transcript.slice(-HANDOFF_MAX) : o.transcript;
  return `${head}\n\n## これまでの調査の会話\n${t}`;
}
