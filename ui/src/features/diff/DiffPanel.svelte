<script lang="ts">
  import { tick } from 'svelte';
  import { useApp } from '../../app/context';
  import type { FileDiff } from '../../domain/diff';
  import type { PanelParams } from '../../domain/panel';
  import FileDiffView from './FileDiffView.svelte';

  let { taskId }: PanelParams = $props();
  const { ports, tasks, config, ui } = useApp();

  let diffs = $state<FileDiff[] | null>(null);
  let box: HTMLDivElement;
  /** file.open で頼まれたが、差分のないファイル */
  let missing = $state<string | null>(null);
  $effect(() => {
    const task = tasks.byId(taskId);
    if (task) void ports.diff.diff(task).then((d) => (diffs = d));
  });
  const opts = $derived(config.snapshot?.config.diff);

  // file.open（既定の開く先が Diff タブ）: そのファイルの差分の位置へ動かす
  $effect(() => {
    const reveal = ui.revealFile;
    if (!reveal || !diffs || tasks.activeId !== taskId) return;
    missing = diffs.some((d) => d.path === reveal.path) ? null : reveal.path;
    void tick().then(() => box?.querySelector(`[data-diff-path="${CSS.escape(reveal.path)}"]`)?.scrollIntoView({ block: 'start' }));
  });
</script>

<div bind:this={box} class="h-full overflow-auto bg-panel p-3">
  {#if missing}
    <div class="mb-2 rounded border border-line px-2 py-1 text-xs text-muted">{missing} にはベースとの差分がありません（エディタはまだないので、ここでは開けません）</div>
  {/if}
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
