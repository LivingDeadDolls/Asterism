import type { PanelKind } from './config/types.gen';

export const PANEL_TITLES: Record<PanelKind, string> = {
  chat: 'Chat',
  diff: 'Diff',
  terminal: 'Terminal',
};

export interface PanelParams {
  kind: PanelKind;
  taskId: string;
  /** Terminal: terminal.profiles のキー */
  profile?: string;
  /** Terminal: 起動直後に実行するコマンド */
  command?: string;
  /** dockview のパネルの ID（中身を描くときに渡す。保存はしない） */
  panelId?: string;
}
