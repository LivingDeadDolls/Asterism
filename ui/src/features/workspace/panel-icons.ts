import type { IconName } from '../../components/icons/Icon.svelte';
import type { PanelKind } from '../../domain/config/types.gen';

export const PANEL_ICONS: Record<PanelKind, IconName> = {
  chat: 'chat',
  diff: 'diff',
  terminal: 'terminal',
  preview: 'eye',
};
