import type { ApprovalModeName } from './agent-command-line';
import type { Layer } from './config/snapshot';
import type { RuleAction } from './config/types.gen';

/** ACP の session/request_permission から取り出した判定用の値。 */
export interface PermissionRequest {
  agent: string;
  kind: string;
  command?: string;
  paths: string[];
}

export type DecisionReason =
  | { type: 'locked'; index: number }
  | { type: 'rule'; layer: Layer; index: number }
  | { type: 'mode'; mode: string };

export interface Decision {
  action: RuleAction;
  reason: DecisionReason;
}

/** 設定画面の「承認の方法」の選択肢と同じ名前（crates/asterism-config の approval.rs） */
export const APPROVAL_MODE_LABELS: Record<ApprovalModeName, string> = {
  supervised: 'すべて確認する',
  auto_accept_edits: 'ファイル編集だけ自動で許可する',
  full_access: 'すべて自動で許可する',
};

/** 「ルールを試す」と同じ名前 */
export const ACTION_LABELS: Record<RuleAction, string> = { allow: '許可', deny: '拒否', ask: '確認' };

/** 設定の階層の画面の名前（階層の札・判定の理由で共通） */
export const LAYER_LABELS: Record<Layer, string> = { default: '既定', global: 'グローバル', repo: 'プロジェクト', task: 'タスク' };

export function describeReason(r: DecisionReason): string {
  switch (r.type) {
    case 'locked':
      return `グローバルの固定ルール #${r.index + 1}`;
    case 'rule':
      return `${LAYER_LABELS[r.layer] ?? r.layer}のルール #${r.index + 1}`;
    case 'mode':
      return `承認の方法「${APPROVAL_MODE_LABELS[r.mode as ApprovalModeName] ?? r.mode}」`;
  }
}

/** 新しいタスクの「設定に従う」で実際に起動するモード。設定が全許可でも、安全のため「すべて確認する」で起動する */
export function followSettingsMode(mode: ApprovalModeName | undefined): ApprovalModeName {
  return !mode || mode === 'full_access' ? 'supervised' : mode;
}

type Box = { top: number; bottom: number; left: number; right: number };

/** カードの全体が、スクロール領域の見える範囲に入っているか（一部だけでは、隠れたボタンを ⌘⏎ で押せてしまう）。大きさ 0 は裏のタブ */
export function insideView(card: Box, view: Box): boolean {
  const slack = 1; // 小数の座標の端数
  return (
    card.bottom > card.top &&
    card.top >= view.top - slack &&
    card.bottom <= view.bottom + slack &&
    card.left >= view.left - slack &&
    card.right <= view.right + slack
  );
}

/**
 * 承認のコマンド（approval.allow / deny）の when。開いているタスクの承認待ちのカードが見えていて、
 * フォーカスがそのカードのある Chat パネルの中にあるときだけ答える。サイドバー・ソース管理・ターミナル・ダイアログでの ⌘⏎、
 * Chat が裏のタブにある・スクロールで外れているときに、見ていない承認まで通らないように。
 * 入力欄は、カードと同じ Chat パネルの入力欄（Composer）が空のときだけ例外にする（カードの「許可 ⌘⏎」を、入力欄にいても使えるように）。
 * 入力欄に文字があれば ⌘⏎ は送信だけになる（Composer は空のとき送らないので、送信と承認は両方は走らない）。
 * - `approvalPending`: 開いているタスクに承認待ちがある
 * - `approvalVisible`: そのタスクの ⌘⏎ で答える承認待ちのカード（いちばん古いもの）が画面に見えている（app/approval-visible.ts）
 * - `approvalChatFocus`: フォーカスが、そのタスクの見えている承認待ちのカードと同じ Chat パネルの中にある（body は数えない）
 * - `inputFocus`: フォーカスが入力欄・ターミナルにある / `dialogOpen`: 開いているダイアログがある
 * - `approvalComposerFocus`: フォーカスが、そのタスクの見えている承認待ちのカードと同じ Chat パネルの、空の入力欄にある
 * 既定のキー割り当て（crates/asterism-config/src/model/keybindings.rs）も同じ式にする。
 */
export const APPROVAL_WHEN = 'approvalPending && approvalChatFocus && !dialogOpen && (!inputFocus || approvalComposerFocus)';
