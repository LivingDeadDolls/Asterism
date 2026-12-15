<script lang="ts">
  import { useApp } from '../../app/context';
  import type { PanelParams } from '../../domain/panel';
  import BoardTile from './BoardTile.svelte';

  let { kind }: PanelParams = $props();
  const { tasks } = useApp();
</script>

<div data-panel={kind} class="grid h-full auto-rows-[minmax(160px,1fr)] grid-cols-[repeat(auto-fill,minmax(280px,1fr))] gap-3 overflow-auto bg-bg p-3">
  {#each tasks.list as task (task.id)}
    <BoardTile {task} />
  {/each}
</div>
