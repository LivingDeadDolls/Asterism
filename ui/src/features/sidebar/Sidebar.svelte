<script lang="ts">
  import { useApp } from '../../app/context';
  import GearIcon from '../../components/icons/GearIcon.svelte';
  import TaskRow from './TaskRow.svelte';

  const { tasks, config, commands } = useApp();

  const groups = $derived(Map.groupBy(tasks.list, (t) => t.repo.name));
  const warnings = $derived(config.snapshot?.warnings.length ?? 0);
</script>

<nav class="flex w-56 shrink-0 flex-col border-r border-line bg-bg" aria-label="タスク">
  <!-- 一番上の行。macOS の信号機ボタンがこの行の左に重なるので、その分だけ空ける。窓のドラッグ領域 -->
  <div data-tauri-drag-region class="flex h-10 shrink-0 items-center gap-2 pr-2 pl-20">
    <span data-tauri-drag-region class="text-xs font-semibold tracking-widest text-muted">✦ ASTERISM</span>
    <button class="ml-auto rounded p-1 text-muted hover:bg-raised hover:text-fg" aria-label="設定" title="設定（⌘,）" onclick={() => commands.run('panel.openSettings')}>
      <GearIcon />
    </button>
  </div>
  <div class="flex-1 overflow-y-auto px-2">
    {#each groups as [repo, list] (repo)}
      <div class="mt-3 mb-1 px-2 text-xs font-semibold text-muted">{repo}</div>
      {#each list as task (task.id)}
        <TaskRow {task} index={tasks.list.indexOf(task) + 1} />
      {/each}
    {/each}
  </div>
  <div class="flex items-center gap-2 border-t border-line p-2 text-xs">
    <button class="rounded px-2 py-1 text-muted hover:bg-raised" onclick={() => commands.run('panel.openBoard')}>▦ Board</button>
    {#if warnings}
      <button class="ml-auto rounded px-2 py-1 text-warn hover:bg-raised" onclick={() => commands.run('panel.openSettings')}>⚠ {warnings}</button>
    {/if}
  </div>
</nav>
