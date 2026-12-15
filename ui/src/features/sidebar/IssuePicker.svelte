<script lang="ts">
  import { useApp } from '../../app/context';
  import Icon from '../../components/icons/Icon.svelte';
  import type { Issue } from '../../domain/issue';
  import type { RepoRef } from '../../domain/task';

  /** リポジトリの開いている Issue から 1 つ選ぶ */
  let { repo, selected, onPick }: { repo: RepoRef; selected: Issue | null; onPick: (issue: Issue) => void } = $props();
  const { ports } = useApp();

  let issues = $state<Issue[] | null>(null);
  let error = $state<string | null>(null);
  let query = $state('');
  $effect(() => {
    error = null;
    ports.issues.list(repo).then(
      (list) => (issues = list),
      (e) => (error = e instanceof Error ? e.message : String(e)),
    );
  });
  const shown = $derived(
    (issues ?? []).filter((i) => !query.trim() || `#${i.number} ${i.title}`.toLowerCase().includes(query.trim().toLowerCase())),
  );
</script>

<div class="flex flex-col gap-1.5">
  <input
    type="search"
    class="rounded-md border border-line bg-bg px-3 py-1.5 text-xs outline-none focus:border-accent"
    placeholder="Issue を検索（番号・タイトル）"
    aria-label="Issue を検索"
    bind:value={query}
  />
  <div class="max-h-40 overflow-y-auto rounded-md border border-line" role="listbox" aria-label="Issue">
    {#if error}
      <div class="px-3 py-2 text-xs whitespace-pre-wrap text-err">Issue を読めません: {error}</div>
    {:else if issues === null}
      <div class="px-3 py-2 text-xs text-muted">読み込み中…</div>
    {:else}
      {#each shown as issue (issue.number)}
        <button
          type="button"
          role="option"
          aria-selected={selected?.number === issue.number}
          class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs hover:bg-raised {selected?.number === issue.number ? 'bg-raised' : ''}"
          onclick={() => onPick(issue)}
        >
          <span class="text-ok"><Icon name="issue" size={14} /></span>
          <span class="font-mono text-muted">#{issue.number}</span>
          <span class="min-w-0 flex-1 truncate">{issue.title}</span>
          {#each issue.labels as l (l)}<span class="rounded-full border border-line px-1.5 text-[10px] text-muted">{l}</span>{/each}
        </button>
      {:else}
        <div class="px-3 py-2 text-xs text-muted">開いている Issue はありません</div>
      {/each}
    {/if}
  </div>
</div>
