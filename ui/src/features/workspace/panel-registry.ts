import type { Component } from 'svelte';
import type { PanelKind } from '../../domain/config/types.gen';
import type { PanelParams } from '../../domain/panel';
import ChatPanel from '../chat/ChatPanel.svelte';
import DiffPanel from '../diff/DiffPanel.svelte';
import PreviewPanel from '../preview/PreviewPanel.svelte';
import TerminalPanelHost from '../terminal/TerminalPanelHost.svelte';

/** タブの種類 → 中身のコンポーネント。 */
export const PANELS: Record<PanelKind, Component<PanelParams>> = {
  chat: ChatPanel,
  diff: DiffPanel,
  terminal: TerminalPanelHost,
  preview: PreviewPanel,
};
