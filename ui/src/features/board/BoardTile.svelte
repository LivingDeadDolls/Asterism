<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import type { Task, TaskStatus } from '../../domain/task';

  let { task }: { task: Task } = $props();
  const { sessions, tasks } = useApp();

  const session = $derived(sessions.get(task.id));
  const status: TaskStatus = $derived(session?.status ?? 'idle');
  const pending = $derived(session?.events.find((e) => e.type === 'permission' && !e.outcome));
  // 最新のメッセージか思考の末尾だけ見せる
  const tail = $derived.by(() => {
    const last = session?.events.findLast((e) => e.type === 'message' || e.type === 'thought' || e.type === 'error');
    return last && 'text' in last ? last.text.slice(-220) : '';
  });
  const border: Record<TaskStatus, string> = {
    idle: 'border-line',
    running: 'border-line',
    waiting: 'border-warn',
    done: 'border-ok/50',
    error: 'border-err/60',
  };
</script>

<article class="flex min-h-0 flex-col rounded-lg border bg-panel {border[status]}">
  <header class="flex items-center gap-2 border-b border-line px-3 py-2">
    <button class="truncate font-semibold hover:underline" onclick={() => tasks.focus(task.id)}>{task.repo.name}/{task.slug}</button>
    <span class="ml-auto text-xs text-muted">{task.agent} · {status}</span>
  </header>
  <div class="min-h-0 flex-1 overflow-hidden px-3 py-2 text-xs leading-relaxed text-muted">{tail}</div>
  {#if pending?.type === 'permission'}
    <div class="flex items-center gap-2 border-t border-line px-3 py-2 text-xs">
      <span class="text-warn"><Icon name="warning" size={13} /></span>
      <code class="min-w-0 flex-1 truncate">{pending.request.command ?? pending.request.paths.join(', ')}</code>
      <button class="rounded bg-accent px-2 py-0.5 font-semibold text-bg" onclick={() => sessions.resolve(task.id, pending.id, true)}>許可</button>
      <button class="rounded border border-line px-2 py-0.5" onclick={() => sessions.resolve(task.id, pending.id, false)}>拒否</button>
    </div>
  {/if}
</article>
