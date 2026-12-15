<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import RepoGroup from './RepoGroup.svelte';

  const { tasks, config, commands, ui } = useApp();

  const groups = $derived(ui.sortRepos([...Map.groupBy(tasks.list, (t) => t.repo.name)]));
  const names = $derived(groups.map(([name]) => name));
  const warnings = $derived(config.snapshot?.warnings.length ?? 0);
  const iconBtn = 'rounded p-1 text-muted hover:bg-raised hover:text-fg';

  let dragging = $state<string | null>(null);
</script>

<nav class="flex w-56 shrink-0 flex-col border-r border-line bg-bg" aria-label="タスク">
  <!-- 一番上の行。macOS の信号機ボタンがこの行の左に重なるので、その分だけ空ける。窓のドラッグ領域 -->
  <div data-tauri-drag-region class="flex h-10 shrink-0 items-center gap-0.5 pr-2 pl-[84px]">
    <span data-tauri-drag-region class="text-xs font-semibold tracking-widest text-muted">ASTERISM</span>
    <button class="{iconBtn} ml-auto" aria-label="設定" title="設定（⌘,）" onclick={() => commands.run('settings.open')}>
      <Icon name="gear" />
    </button>
    <button class={iconBtn} aria-label="サイドバーを閉じる" title="サイドバーを閉じる" onclick={() => (ui.leftOpen = false)}>
      <Icon name="sidebar-left" />
    </button>
  </div>
  <div class="flex-1 overflow-y-auto px-2">
    {#each groups as [name, list] (name)}
      <RepoGroup
        repo={list[0].repo}
        {list}
        dragOver={dragging !== null && dragging !== name}
        onDragStart={() => (dragging = name)}
        onDragEnd={() => (dragging = null)}
        onDrop={() => dragging && ui.moveRepo(names, dragging, name)}
      />
    {/each}
  </div>
  <div class="flex items-center gap-2 border-t border-line p-2 text-xs">
    <button class="flex items-center gap-1.5 rounded px-2 py-1 text-muted hover:bg-raised" onclick={() => commands.run('panel.openBoard')}>
      <Icon name="board" size={14} />Board
    </button>
    {#if warnings}
      <button class="ml-auto flex items-center gap-1 rounded px-2 py-1 text-warn hover:bg-raised" title="無視した設定があります" onclick={() => commands.run('settings.open')}>
        <Icon name="warning" size={14} />{warnings}
      </button>
    {/if}
  </div>
</nav>
