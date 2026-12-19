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

/**
 * 承認のコマンド（approval.allow / deny）の when。開いているタスクの承認待ちのカードが見えているときだけ答える。
 * 入力欄（コミットのメッセージ・Chat の入力欄・ターミナル）やダイアログの ⌘⏎、Chat が裏のタブにあるときに、見ていない承認まで通らないように。
 * 既定のキー割り当て（crates/asterism-config/src/model/keybindings.rs）も同じ式にする。
 */
export const APPROVAL_WHEN = 'approvalPending && approvalVisible && !inputFocus && !dialogOpen';
