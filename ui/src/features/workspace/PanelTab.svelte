<script lang="ts">
  import Icon from '../../components/icons/Icon.svelte';
  import type { PanelKind } from '../../domain/config/types.gen';
  import { PANEL_TITLES } from '../../domain/panel';
  import { PANEL_ICONS } from './panel-icons';

  let { kind, close }: { kind: PanelKind; close: () => void } = $props();
</script>

<div class="flex h-full items-center gap-1.5 px-2.5 text-xs">
  <Icon name={PANEL_ICONS[kind]} size={14} />
  <span>{PANEL_TITLES[kind]}</span>
  <!-- タブのドラッグや切り替えが反応しないよう、押下はここで止める -->
  <button
    class="ml-0.5 rounded p-0.5 text-muted opacity-60 hover:bg-raised hover:text-fg hover:opacity-100"
    aria-label="{PANEL_TITLES[kind]} を閉じる"
    onpointerdown={(e) => e.stopPropagation()}
    onclick={(e) => {
      e.stopPropagation();
      close();
    }}
  >
    <svg viewBox="0 0 24 24" width="11" height="11" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
  </button>
</div>
