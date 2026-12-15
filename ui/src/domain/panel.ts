import type { PanelKind } from './config/types.gen';

export const PANEL_TITLES: Record<PanelKind, string> = {
  chat: '💬 Chat',
  diff: '± Diff',
  terminal: '$ Terminal',
  board: '▦ Board',
  settings: '⚙ Settings',
};

export interface PanelParams {
  kind: PanelKind;
  taskId: string;
}
