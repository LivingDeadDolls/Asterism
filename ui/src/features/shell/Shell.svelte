<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import SettingsDialog from '../settings/SettingsDialog.svelte';
  import Sidebar from '../sidebar/Sidebar.svelte';
  import Workspace from '../workspace/Workspace.svelte';
  import RightPanel from './RightPanel.svelte';

  const { ui } = useApp();
  const toggle = 'rounded p-1 text-muted hover:bg-raised hover:text-fg';
</script>

<div class="flex h-full">
  {#if ui.leftOpen}<Sidebar />{/if}
  <main class="flex min-w-0 flex-1 flex-col">
    <!--
      左右どちらかのパネルを閉じたときだけ出す行。その側の開閉アイコンを置く（開いているときは各パネルの上段にある）。
      左を閉じたときは信号機ボタンがここに重なるので、その分だけ空ける。窓のドラッグ領域
    -->
    {#if !ui.leftOpen || !ui.rightOpen}
      <div data-tauri-drag-region class="flex h-10 shrink-0 items-center border-b border-line bg-bg px-2 {ui.leftOpen ? '' : 'pl-[84px]'}">
        {#if !ui.leftOpen}
          <button class={toggle} aria-label="サイドバーを開く" title="サイドバーを開く" onclick={() => (ui.leftOpen = true)}>
            <Icon name="sidebar-left" />
          </button>
        {/if}
        {#if !ui.rightOpen}
          <button class="{toggle} ml-auto" aria-label="右パネルを開く" title="右パネルを開く" onclick={() => (ui.rightOpen = true)}>
            <Icon name="sidebar-right" />
          </button>
        {/if}
      </div>
    {/if}
    <div class="min-h-0 flex-1"><Workspace /></div>
  </main>
  {#if ui.rightOpen}<RightPanel />{/if}
</div>
{#if ui.settingsOpen}<SettingsDialog onClose={() => (ui.settingsOpen = false)} />{/if}
