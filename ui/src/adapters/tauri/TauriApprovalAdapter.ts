import { invoke } from '@tauri-apps/api/core';
import type { Decision, PermissionRequest } from '../../domain/approval';
import type { ConfigContext } from '../../domain/config/snapshot';
import type { ApprovalPort } from '../../ports/ApprovalPort';

export class TauriApprovalAdapter implements ApprovalPort {
  decide(ctx: ConfigContext, request: PermissionRequest): Promise<Decision> {
    return invoke('approval_decide', { ctx, request });
  }
}
