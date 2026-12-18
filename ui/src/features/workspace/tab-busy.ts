import type { IDockviewPanel } from 'dockview-core';
import type { AppContext } from '../../app/context';
import type { PanelParams } from '../../domain/panel';

/** タブを閉じる前に確認が要る理由（動いている途中なら）。それ以外は null。 */
export function busyReason(app: Pick<AppContext, 'sessions' | 'ui'>, panel: IDockviewPanel): string | null {
  const params = panel.params as PanelParams | undefined;
  if (params?.kind === 'terminal' && app.ui.terminalBusy.get(panel.id)?.()) {
    return 'このターミナルでは何かが動いている途中です。閉じると止まります。';
  }
  const status = params?.kind === 'chat' ? app.sessions.get(params.taskId)?.status : undefined;
  if (status === 'running' || status === 'waiting') {
    return 'エージェントが作業している途中です。タブを閉じても作業は止まりませんが、画面からは見えなくなります。';
  }
  return null;
}
