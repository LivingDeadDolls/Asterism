<script lang="ts">
  import { onMount } from 'svelte';
  import { useApp } from '../../app/context';
  import SettingsDialog from '../settings/SettingsDialog.svelte';
  import Sidebar from '../sidebar/Sidebar.svelte';
  import SidebarRail from '../sidebar/SidebarRail.svelte';
  import { registerSidebarCommands } from '../sidebar/sidebar-commands';
  import { registerTaskInfoCommands } from '../taskinfo/taskinfo-commands';
  import Workspace from '../workspace/Workspace.svelte';
  import Palette from '../palette/Palette.svelte';
  import DialogHost from './DialogHost.svelte';
  import RightPanel from './RightPanel.svelte';
  import { registerShellCommands } from './shell-commands';
  import Toast from './Toast.svelte';
  import { registerReviewCommands } from '../diff/review-commands';
  import { registerExplorerCommands } from '../explorer/explorer-commands';

  const app = useApp();
  const { ui } = app;

  // サイドバー・右パネルの部品は閉じると消えるので、その操作のコマンドは常にある Shell から登録する
  onMount(() => {
    const offs = [registerShellCommands(app), registerSidebarCommands(app), registerTaskInfoCommands(app), registerReviewCommands(app), registerExplorerCommands(app)];
    return () => offs.forEach((off) => off());
  });
</script>

<!--
  メイン領域の上には帯を置かない。パネルを閉じたときの開閉アイコンと信号機ボタン分の空きは、
  タブ列の右上・左上のグループに出す（workspace/CornerToggles、TrafficLightSpacer）
-->
<div class="flex h-full">
  <!-- 縦のアイコンの列はサイドバーの開閉にかかわらず窓の左端に出し、サイドバーはその右に開く -->
  {#if !ui.taskWindow}<SidebarRail />{#if ui.leftOpen}<Sidebar />{/if}{/if}
  <main class="min-w-0 flex-1"><Workspace /></main>
  {#if ui.rightOpen}<RightPanel />{/if}
</div>
{#if ui.settingsOpen}<SettingsDialog onClose={() => (ui.settingsOpen = false)} />{/if}
<DialogHost />
<!-- コマンドとタスクを切り替えたら作り直す（一覧は開いた瞬間に作るため） -->
{#if ui.palette}{#key ui.palette}<Palette mode={ui.palette} />{/key}{/if}
<Toast />
