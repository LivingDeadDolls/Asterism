<script lang="ts">
  import type { DockviewApi } from 'dockview-core';
  import { useApp } from '../../app/context';
  import PanelToggles from '../shell/PanelToggles.svelte';
  import TabActionButtons from './TabActionButtons.svelte';

  /**
   * タブを全部閉じたときの表示（dockview の watermark）。グループごと消えてタブ列もなくなるので、
   * タブ列と同じ高さの行を出し、右端に + と ⌄（右パネルを閉じていれば開閉アイコンも）を置く。
   */
  let { dock }: { dock: DockviewApi } = $props();
  const { ui } = useApp();
</script>

<div class="flex h-full flex-col">
  <div data-tauri-drag-region class="a-glass flex h-[35px] shrink-0 items-center bg-bg pr-1 {ui.leftOpen ? 'pl-2' : 'pl-[84px]'}">
    <div data-tauri-drag-region class="flex-1 self-stretch"></div>
    <TabActionButtons {dock} />
    {#if !ui.rightOpen}<div class="ml-1 border-l border-line pl-1"><PanelToggles /></div>{/if}
  </div>
  <div class="a-glass-panel grid flex-1 place-items-center bg-panel text-xs text-muted">
    <p>タブがありません。+ で Terminal を開くか、⌄ から種類を選択してください</p>
  </div>
</div>
