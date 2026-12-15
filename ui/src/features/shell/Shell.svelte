<script lang="ts">
  import SidebarIcon from '../../components/icons/SidebarIcon.svelte';
  import Sidebar from '../sidebar/Sidebar.svelte';
  import Workspace from '../workspace/Workspace.svelte';

  let sidebarOpen = $state(true);
</script>

<div class="flex h-full">
  {#if sidebarOpen}<Sidebar />{/if}
  <main class="flex min-w-0 flex-1 flex-col">
    <!-- 一番上の行。窓のドラッグ領域。サイドバーを閉じたときは信号機ボタンの分だけ空ける -->
    <div data-tauri-drag-region class="flex h-10 shrink-0 items-center border-b border-line bg-bg pr-2 {sidebarOpen ? 'pl-2' : 'pl-20'}">
      <button
        class="rounded p-1 text-muted hover:bg-raised hover:text-fg"
        aria-label={sidebarOpen ? 'サイドバーを閉じる' : 'サイドバーを開く'}
        aria-pressed={sidebarOpen}
        onclick={() => (sidebarOpen = !sidebarOpen)}
      >
        <SidebarIcon />
      </button>
    </div>
    <div class="min-h-0 flex-1"><Workspace /></div>
  </main>
</div>
