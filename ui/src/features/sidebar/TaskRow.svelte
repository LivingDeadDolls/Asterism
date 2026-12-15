<script lang="ts">
  import { useApp } from '../../app/context';
  import type { Task } from '../../domain/task';
  import StatusDot from './StatusDot.svelte';

  let { task, index }: { task: Task; index: number } = $props();
  const { tasks, sessions } = useApp();

  const session = $derived(sessions.get(task.id));
  const active = $derived(tasks.activeId === task.id);
</script>

<button
  class="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left {active ? 'bg-raised text-fg' : 'text-muted hover:bg-raised/60'}"
  onclick={() => tasks.focus(task.id)}
>
  <StatusDot status={session?.status ?? 'idle'} />
  <span class="min-w-0 flex-1 truncate">{task.slug}</span>
  {#if session?.pending}
    <span class="rounded-full bg-warn px-1.5 text-[10px] font-semibold text-bg">{session.pending}</span>
  {/if}
  <span class="text-[10px] text-muted">{index <= 9 ? `⌘${index}` : ''}</span>
</button>
