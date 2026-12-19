<script lang="ts">
  import { useApp } from '../../app/context';
  import { groupMatches, type SearchResult } from '../../domain/search';

  /**
   * 右パネルの「検索」: このタスクの作業フォルダのファイルの中身から文字列を探す（大文字小文字を区別しない。.gitignore のものとバイナリは除く）。
   * 行を押すと file.open でその行を開く。
   */
  let { taskId }: { taskId: string } = $props();
  const { ports, tasks, commands } = useApp();

  let query = $state('');
  let result = $state<SearchResult | null>(null);
  let error = $state<string | null>(null);

  $effect(() => {
    const task = tasks.byId(taskId);
    const q = query.trim();
    // 1 文字だと大きなリポジトリで行が多すぎる（git grep の出力を全部読む）ので、2 文字から探す
    if (!task || q.length < 2) {
      result = null;
      error = null;
      return;
    }
    let stale = false;
    // 打っている途中では探さない
    const timer = setTimeout(async () => {
      try {
        const path = (await ports.taskInfo.info(task)).location;
        const r = (await ports.core.run('scm.search', { path, query: q })) as SearchResult;
        if (stale) return;
        result = r;
        error = null;
      } catch (e) {
        if (!stale) error = e instanceof Error ? e.message : String(e);
      }
    }, 250);
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  });

  const groups = $derived(result ? groupMatches(result.matches) : []);
</script>

<div class="p-2 text-xs">
  <!-- svelte-ignore a11y_autofocus -->
  <input class="w-full rounded border border-line bg-bg px-2 py-1" placeholder="ファイルの中身を検索" aria-label="ファイルの中身を検索" bind:value={query} autofocus autocomplete="off" spellcheck="false" />
  {#if error}
    <div class="mt-2 text-err">{error}</div>
  {:else if result}
    <div class="mt-2 mb-1 text-[11px] text-muted">
      {result.matches.length} 行 · {groups.length} ファイル{result.truncated ? '（多いため一部のみ表示）' : ''}
    </div>
    {#each groups as g (g.path)}
      <div class="mt-1.5 truncate font-semibold" title={g.path}>{g.path}</div>
      {#each g.matches as m (m.line)}
        <button class="flex w-full gap-2 rounded px-1 py-0.5 text-left hover:bg-raised" onclick={() => commands.run('file.open', { path: m.path, line: m.line })}>
          <span class="w-8 shrink-0 text-right text-muted tabular-nums">{m.line}</span>
          <span class="truncate font-mono">{m.text.trim()}</span>
        </button>
      {/each}
    {/each}
  {/if}
</div>
