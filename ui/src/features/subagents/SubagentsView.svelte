<script lang="ts">
  import { useApp } from '../../app/context';
  import type { Subagent } from '../../domain/subagent';

  let { taskId }: { taskId: string } = $props();
  const { ports, tasks } = useApp();

  let list = $state<Subagent[]>([]);
  $effect(() => {
    const task = tasks.byId(taskId);
    if (!task) return;
    // 前のタスクの遅れた答えで上書きしない
    let stale = false;
    void ports.subagents.list(task).then((l) => {
      if (!stale) list = l;
    });
    return () => {
      stale = true;
    };
  });

  const mark = { running: '◌', done: '✓', failed: '✗' } as const;
  const tone = { running: 'text-info', done: 'text-ok', failed: 'text-err' } as const;
</script>

<div class="flex flex-col gap-2 p-2 text-xs">
  {#each list as a (a.id)}
    <article class="rounded-md border border-line bg-panel px-2.5 py-2">
      <div class="flex items-center gap-1.5">
        <span class={tone[a.status]}>{mark[a.status]}</span>
        <span class="font-semibold">{a.name}</span>
      </div>
      <div class="mt-1 text-muted">{a.task}</div>
      <div class="mt-1 truncate font-mono text-[11px]">{a.lastMessage}</div>
    </article>
  {:else}
    <div class="px-1 py-2 text-muted">このタスクではサブエージェントは動いていません</div>
  {/each}
</div>
