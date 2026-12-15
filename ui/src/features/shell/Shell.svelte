<script lang="ts">
  import { useApp } from '../../app/context';
  import SettingsDialog from '../settings/SettingsDialog.svelte';
  import Sidebar from '../sidebar/Sidebar.svelte';
  import Workspace from '../workspace/Workspace.svelte';
  import RightPanel from './RightPanel.svelte';

  const { ui } = useApp();
</script>

<!--
  メイン領域の上には帯を置かない。パネルを閉じたときの開閉アイコンと信号機ボタン分の空きは、
  タブ列の右上・左上のグループに出す（workspace/TabActions、TrafficLightSpacer）
-->
<div class="flex h-full">
  {#if ui.leftOpen && !ui.taskWindow}<Sidebar />{/if}
  <main class="min-w-0 flex-1"><Workspace /></main>
  {#if ui.rightOpen}<RightPanel />{/if}
</div>
{#if ui.settingsOpen}<SettingsDialog onClose={() => (ui.settingsOpen = false)} />{/if}
