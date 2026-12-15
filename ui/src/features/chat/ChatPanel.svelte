<script lang="ts">
  import { useApp } from '../../app/context';
  import type { PanelParams } from '../../domain/panel';
  import Composer from './Composer.svelte';
  import Timeline from './Timeline.svelte';

  let { taskId }: PanelParams = $props();
  const { sessions, tasks } = useApp();

  const session = $derived(sessions.get(taskId));
  const task = $derived(tasks.byId(taskId));
</script>

<div class="flex h-full flex-col bg-panel">
  {#if session && task}
    <Timeline {session} {taskId} />
    <Composer {task} onSend={(text) => sessions.send(taskId, text)} onCancel={sessions.canCancel(taskId) ? () => sessions.cancel(taskId) : null} />
  {:else}
    <div class="p-4 text-muted">セッションがありません</div>
  {/if}
</div>
