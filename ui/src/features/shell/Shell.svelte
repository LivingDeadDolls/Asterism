<script lang="ts">
  import { useApp } from '../../app/context';
  import SettingsDialog from '../settings/SettingsDialog.svelte';
  import Sidebar from '../sidebar/Sidebar.svelte';
  import Workspace from '../workspace/Workspace.svelte';
  import PanelToggles from './PanelToggles.svelte';
  import RightPanel from './RightPanel.svelte';

  const { ui } = useApp();
</script>

<div class="flex h-full">
  {#if ui.leftOpen}<Sidebar />{/if}
  <main class="flex min-w-0 flex-1 flex-col">
    <!--
      左右どちらかのパネルを閉じたときだけ出す行。窓のドラッグ領域。
      右を閉じたときはここが窓の右上になるので、開閉アイコンを置く（開いているときは右パネルの上段にある）。
      左を閉じたときは信号機ボタンがここに重なるので、その分だけ空ける。
    -->
    {#if !ui.leftOpen || !ui.rightOpen}
      <div data-tauri-drag-region class="flex h-10 shrink-0 items-center border-b border-line bg-bg px-2 {ui.leftOpen ? '' : 'pl-[84px]'}">
        {#if !ui.rightOpen}<PanelToggles />{/if}
      </div>
    {/if}
    <div class="min-h-0 flex-1"><Workspace /></div>
  </main>
  {#if ui.rightOpen}<RightPanel />{/if}
</div>
{#if ui.settingsOpen}<SettingsDialog onClose={() => (ui.settingsOpen = false)} />{/if}
