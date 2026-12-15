<script lang="ts">
  import { useApp } from '../../app/context';
  import type { FileDiff } from '../../domain/diff';
  import type { PanelParams } from '../../domain/panel';
  import FileDiffView from './FileDiffView.svelte';

  let { taskId }: PanelParams = $props();
  const { ports, tasks, config } = useApp();

  let diffs = $state<FileDiff[] | null>(null);
  $effect(() => {
    const task = tasks.byId(taskId);
    if (task) void ports.diff.diff(task).then((d) => (diffs = d));
  });
  const opts = $derived(config.snapshot?.config.diff);
</script>

<div class="h-full overflow-auto bg-panel p-3">
  {#if diffs === null}
    <div class="text-muted">読み込み中…</div>
  {:else if diffs.length === 0}
    <div class="text-muted">ベースとの差分はありません</div>
  {:else}
    <div class="mb-2 text-xs text-muted">ベースとの差分 · {diffs.length} ファイル · {opts?.style}</div>
    {#each diffs as d (d.path)}
      <FileDiffView diff={d} split={opts?.style === 'split'} wrap={opts?.wrap ?? false} />
    {/each}
  {/if}
</div>
