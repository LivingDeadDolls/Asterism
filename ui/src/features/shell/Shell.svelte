<script lang="ts">
  import SidebarIcon from '../../components/icons/SidebarIcon.svelte';
  import RightPanel from '../rightpanel/RightPanel.svelte';
  import Sidebar from '../sidebar/Sidebar.svelte';
  import Workspace from '../workspace/Workspace.svelte';

  let leftOpen = $state(true);
  let rightOpen = $state(true);

  const toggle = 'rounded p-1 text-muted hover:bg-raised hover:text-fg';
</script>

<div class="flex h-full">
  {#if leftOpen}<Sidebar />{/if}
  <main class="flex min-w-0 flex-1 flex-col">
    <!-- 一番上の行。窓のドラッグ領域。左を閉じたときは信号機ボタンの分だけ空ける -->
    <div data-tauri-drag-region class="flex h-10 shrink-0 items-center border-b border-line bg-bg px-2 {leftOpen ? '' : 'pl-20'}">
      <button class={toggle} aria-label={leftOpen ? 'サイドバーを閉じる' : 'サイドバーを開く'} aria-pressed={leftOpen} onclick={() => (leftOpen = !leftOpen)}>
        <SidebarIcon side="left" />
      </button>
      <button class="{toggle} ml-auto" aria-label={rightOpen ? '右パネルを閉じる' : '右パネルを開く'} aria-pressed={rightOpen} onclick={() => (rightOpen = !rightOpen)}>
        <SidebarIcon side="right" />
      </button>
    </div>
    <div class="min-h-0 flex-1"><Workspace /></div>
  </main>
  {#if rightOpen}<RightPanel />{/if}
</div>
