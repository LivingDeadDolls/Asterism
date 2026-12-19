<script lang="ts">
  import { countChanges } from '../../domain/diff';
  import { useApp } from '../../app/context';
  import type { SessionEvent } from '../../domain/session-event';
  import { toolKindLabel } from '../../domain/tool-kind';

  let { event, detailed }: { event: Extract<SessionEvent, { type: 'tool' }>; detailed: boolean } = $props();

  const changes = $derived(event.diff ? countChanges(event.diff) : null);
  const { commands } = useApp();
  // ファイルを扱うツールは、名前を押すとそのファイルを開く（file.open）
  const path = $derived(event.diff?.path ?? (['read', 'edit', 'delete', 'move'].includes(event.kind) ? event.title : null));
  const icon = { running: '◌', done: '✓', failed: '✗' } as const;
  // ツールカードの差分は先頭だけ（全体は Diff タブで見る）
  const MAX_LINES = 12;
</script>

<div class="rounded-md border border-line bg-bg/50 font-mono text-xs">
  <div class="flex items-center gap-2 px-3 py-1.5">
    <span class={event.status === 'failed' ? 'text-err' : event.status === 'done' ? 'text-ok' : 'text-info'}>{icon[event.status]}</span>
    <span class="text-muted">{toolKindLabel(event.kind)}</span>
    {#if path}
      <button class="min-w-0 flex-1 truncate text-left hover:underline" title="{path} を開く" onclick={() => commands.run('file.open', { path })}>{event.title}</button>
    {:else}
      <span class="min-w-0 flex-1 truncate">{event.title}</span>
    {/if}
    {#if changes}<span class="text-ok">+{changes.add}</span><span class="text-err">−{changes.del}</span>{/if}
  </div>
  {#if detailed && event.diff}
    <pre class="overflow-x-auto border-t border-line px-3 py-1.5">{#each event.diff.hunks.flatMap((h) => h.lines).slice(0, MAX_LINES) as l, i (i)}<span class={l.type === 'add' ? 'text-ok' : l.type === 'del' ? 'text-err' : 'text-muted'}>{l.type === 'add' ? '+' : l.type === 'del' ? '-' : ' '} {l.text}
</span>{/each}</pre>
  {/if}
</div>
