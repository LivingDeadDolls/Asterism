import type { PanelKind } from './config/types.gen';

export const PANEL_TITLES: Record<PanelKind, string> = {
  chat: '💬 Chat',
  diff: '± Diff',
  terminal: '$ Terminal',
  board: '▦ Board',
  settings: '⚙ Settings',
};

/** タスクに属さないパネル（どのタスクを開いていても同じ中身）。 */
export const GLOBAL_PANELS: PanelKind[] = ['board', 'settings'];

export interface PanelParams {
  kind: PanelKind;
  taskId: string;
}
