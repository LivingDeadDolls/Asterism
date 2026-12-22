<script lang="ts">
  import type { DockviewApi } from 'dockview-core';
  import { useApp } from '../../app/context';
  import PanelToggles from '../shell/PanelToggles.svelte';
  import TabActionButtons from './TabActionButtons.svelte';
  import TrafficLightSpacer from './TrafficLightSpacer.svelte';

  /**
   * タブを全部閉じたときの表示（dockview の watermark）。グループごと消えてタブ列もなくなるので、
   * タブ列と同じ高さの行を出し、左端に + と ⌄（サイドバーを閉じていれば、信号機ボタン分を空けた右）、
   * 右パネルを閉じていれば右端に開閉アイコンを置く。
   */
  let { dock }: { dock: DockviewApi } = $props();
  const { ui, tasks } = useApp();
</script>

<div class="flex h-full flex-col">
  <div data-tauri-drag-region class="a-glass flex h-[35px] shrink-0 items-center bg-bg pr-1 {ui.sidebarOpen ? 'pl-1' : ''}">
    {#if !ui.sidebarOpen}<TrafficLightSpacer />{/if}
    <TabActionButtons {dock} />
    <div data-tauri-drag-region class="flex-1 self-stretch"></div>
    {#if !ui.rightPanelOpen}<div class="ml-1 border-l border-line pl-1"><PanelToggles /></div>{/if}
  </div>
  <div class="a-glass-panel grid flex-1 place-items-center bg-panel text-xs text-muted">
    {#if tasks.activeId}
      <p>タブがありません。+ で Terminal を開くか、⌄ から種類を選択してください</p>
    {:else}
      <!-- タスクを開いていないと、+ も ⌄ のタブも押せない -->
      <p>タスクを開いていません。サイドバーでタスクかプロジェクトを選択してください</p>
    {/if}
  </div>
</div>
