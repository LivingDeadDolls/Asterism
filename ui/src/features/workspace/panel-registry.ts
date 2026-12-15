import type { Component } from 'svelte';
import type { PanelKind } from '../../domain/config/types.gen';
import type { PanelParams } from '../../domain/panel';
import BoardPanel from '../board/BoardPanel.svelte';
import ChatPanel from '../chat/ChatPanel.svelte';
import DiffPanel from '../diff/DiffPanel.svelte';
import SettingsPanel from '../settings/SettingsPanel.svelte';
import TerminalPanel from '../terminal/TerminalPanel.svelte';

/** タブの種類 → 中身のコンポーネント。 */
export const PANELS: Record<PanelKind, Component<PanelParams>> = {
  chat: ChatPanel,
  diff: DiffPanel,
  terminal: TerminalPanel,
  board: BoardPanel,
  settings: SettingsPanel,
};
