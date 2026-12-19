<script lang="ts">
  import { useApp } from '../../app/context';
  import type { Subagent } from '../../domain/subagent';

  let { taskId }: { taskId: string } = $props();
  const { ports, tasks } = useApp();

  let list = $state<Subagent[]>([]);
  /** 開いている記録（サブエージェントの ID → 文字。読めなければ null） */
  let opened = $state<Record<string, string | null>>({});
  $effect(() => {
    const task = tasks.byId(taskId);
    if (!task) return;
    // 前のタスクの遅れた答え・知らせが続いたときの古い答えで上書きしない
    let stale = false;
    let asked = 0;
    const load = () => {
      const n = ++asked;
      void ports.subagents.list(task).then((l) => {
        if (!stale && n === asked) list = l;
      });
    };
    load();
    const stop = ports.subagents.watch(task, load);
    return () => {
      stale = true;
      stop();
    };
  });

  async function toggle(a: Subagent) {
    if (a.id in opened) {
      const next = { ...opened };
      delete next[a.id];
      opened = next;
      return;
    }
    opened = { ...opened, [a.id]: await ports.subagents.transcript(a) };
  }

  const time = (ms?: number) => (ms ? new Date(ms).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }) : '');
  const mark = { running: '◌', done: '✓', failed: '✗' } as const;
  const tone = { running: 'text-info', done: 'text-ok', failed: 'text-err' } as const;
</script>

<div class="flex flex-col gap-2 p-2 text-xs">
  {#each list as a (a.id)}
    <article class="rounded-md border border-line bg-panel px-2.5 py-2">
      <div class="flex items-center gap-1.5">
        <span class={tone[a.status]}>{mark[a.status]}</span>
        <span class="font-semibold">{a.name}</span>
        {#if a.started}
          <span class="ml-auto text-muted">{time(a.started)}{a.ended ? ` – ${time(a.ended)}` : ''}</span>
        {/if}
      </div>
      {#if a.task}<div class="mt-1 text-muted">{a.task}</div>{/if}
      {#if a.lastMessage}<div class="mt-1 truncate font-mono text-[11px]" title={a.lastMessage}>{a.lastMessage}</div>{/if}
      {#if a.transcript}
        <button class="mt-1 text-muted hover:text-fg" title={a.transcript} onclick={() => toggle(a)}>
          {a.id in opened ? '履歴を閉じる' : '履歴を表示'}
        </button>
        {#if a.id in opened}
          <pre class="mt-1 max-h-80 overflow-auto whitespace-pre-wrap rounded bg-raised p-1.5 font-mono text-[11px]">{opened[a.id] ?? '履歴を読み込めません'}</pre>
        {/if}
      {/if}
    </article>
  {:else}
    <div class="px-1 py-2 text-muted">このタスクではサブエージェントは実行されていません</div>
  {/each}
</div>
