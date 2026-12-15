<script lang="ts">
  import { useApp } from '../../app/context';
  import type { ChangeKind, ScmStatus } from '../../domain/scm';

  let { taskId }: { taskId: string } = $props();
  const { ports, tasks } = useApp();

  let status = $state<ScmStatus | null>(null);
  $effect(() => {
    const task = tasks.byId(taskId);
    if (task) void ports.scm.status(task).then((s) => (status = s));
  });

  const tone: Record<ChangeKind, string> = { M: 'text-warn', A: 'text-ok', D: 'text-err', R: 'text-info', '?': 'text-muted' };
  const staged = $derived(status?.changes.filter((c) => c.staged) ?? []);
  const unstaged = $derived(status?.changes.filter((c) => !c.staged) ?? []);
</script>

{#snippet changes(title: string, list: ScmStatus['changes'])}
  <div class="mt-3 mb-1 px-3 text-[11px] font-semibold text-muted">{title}（{list.length}）</div>
  {#each list as c (c.path)}
    <div class="flex items-center gap-2 px-3 py-0.5">
      <span class="min-w-0 flex-1 truncate">{c.path}</span>
      <span class="font-mono {tone[c.kind]}">{c.kind}</span>
    </div>
  {:else}
    <div class="px-3 text-muted">なし</div>
  {/each}
{/snippet}

{#if status}
  <div class="text-xs">
    <div class="border-b border-line px-3 py-2">
      <div class="font-mono">⎇ {status.branch}</div>
      <div class="mt-0.5 text-[11px] text-muted">{status.base ? `${status.base} より ↑${status.ahead} ↓${status.behind}` : 'ベースなし'}</div>
    </div>
    {@render changes('ステージ済み', staged)}
    {@render changes('変更', unstaged)}
    <div class="mt-3 mb-1 px-3 text-[11px] font-semibold text-muted">コミット</div>
    {#each status.commits as c (c.hash)}
      <div class="flex gap-2 px-3 py-0.5"><span class="font-mono text-muted">{c.hash}</span><span class="truncate">{c.subject}</span></div>
    {:else}
      <div class="px-3 text-muted">まだありません</div>
    {/each}
  </div>
{/if}
