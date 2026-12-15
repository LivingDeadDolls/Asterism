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

export function describeReason(r: DecisionReason): string {
  switch (r.type) {
    case 'locked':
      return `グローバルの locked ルール #${r.index + 1}`;
    case 'rule':
      return `${r.layer} のルール #${r.index + 1}`;
    case 'mode':
      return `承認モード（${r.mode}）`;
  }
}
