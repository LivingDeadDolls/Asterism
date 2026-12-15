<script lang="ts">
  import { useApp } from '../../app/context';
  import { sideKey } from '../../app/stores/sessions.svelte';
  import Composer from './Composer.svelte';
  import Timeline from './Timeline.svelte';

  /** 右パネルのサイドチャット。タスクごとに 1 つ、初めて開いたときに始める。 */
  let { taskId }: { taskId: string } = $props();
  const { sessions, tasks } = useApp();

  const task = $derived(tasks.byId(taskId));
  const key = $derived(sideKey(taskId));
  const session = $derived(sessions.get(key));

  $effect(() => {
    if (task) sessions.startSide(task);
  });
</script>

<div class="flex h-full flex-col">
  {#if session && task}
    <Timeline {session} taskId={key} />
    <Composer {task} onSend={(text) => sessions.send(key, text)} />
  {/if}
</div>
