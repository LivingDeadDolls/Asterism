import type { Decision } from '../../domain/approval';
import type { ApprovalPort } from '../../ports/ApprovalPort';

/** ブラウザ版はルールを評価できないので、すべて確認に回す。 */
export class AskAlwaysApprovalAdapter implements ApprovalPort {
  async decide(): Promise<Decision> {
    return { action: 'ask', reason: { type: 'mode', mode: 'supervised' } };
  }
}
