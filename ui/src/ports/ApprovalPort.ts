import type { Decision, PermissionRequest } from '../domain/approval';
import type { ConfigContext } from '../domain/config/snapshot';

/** 承認ルールでの判定。評価そのものは Rust（asterism-approval）が持つ。 */
export interface ApprovalPort {
  decide(ctx: ConfigContext, request: PermissionRequest): Promise<Decision>;
}
