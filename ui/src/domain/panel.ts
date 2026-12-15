import type { PanelKind } from './config/types.gen';

export const PANEL_TITLES: Record<PanelKind, string> = {
  chat: 'Chat',
  diff: 'Diff',
  terminal: 'Terminal',
  board: 'Board',
};

export interface PanelParams {
  kind: PanelKind;
  taskId: string;
  /** Terminal: terminal.profiles のキー */
  profile?: string;
  /** Terminal: 起動直後に実行するコマンド */
  command?: string;
}
