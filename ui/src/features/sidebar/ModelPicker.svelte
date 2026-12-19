<script lang="ts">
  /** 検索欄付きのモデルの一覧。先頭の「既定」（null）はエージェント側の既定に任せる */
  let { value = $bindable(), models }: { value: string | null; models: string[] } = $props();

  let query = $state('');
  const shown = $derived(models.filter((m) => !query.trim() || m.toLowerCase().includes(query.trim().toLowerCase())));
  const row = 'flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs hover:bg-raised';
</script>

<div class="flex flex-col gap-1.5">
  <!-- 検索欄の Enter で外のフォーム（タスク作成）を送らない -->
  <input
    type="search"
    class="rounded-md border border-line bg-bg px-3 py-1.5 text-xs outline-none focus:border-accent"
    placeholder="モデルを検索"
    aria-label="モデルを検索"
    bind:value={query}
    onkeydown={(e) => e.key === 'Enter' && e.preventDefault()}
  />
  <div class="max-h-32 overflow-y-auto rounded-md border border-line" role="listbox" aria-label="モデル">
    {#if !query.trim()}
      <button type="button" role="option" aria-selected={value === null} class="{row} {value === null ? 'bg-raised' : ''}" onclick={() => (value = null)}>
        <span class="w-3 text-accent">{value === null ? '✓' : ''}</span>既定<span class="ml-1.5 text-muted">エージェントの設定に従う</span>
      </button>
    {/if}
    {#each shown as m (m)}
      <button type="button" role="option" aria-selected={value === m} class="{row} {value === m ? 'bg-raised' : ''}" onclick={() => (value = m)}>
        <span class="w-3 text-accent">{value === m ? '✓' : ''}</span><span class="font-mono">{m}</span>
      </button>
    {:else}
      {#if query.trim()}<div class="px-3 py-2 text-xs text-muted">一致するモデルはありません</div>{/if}
    {/each}
  </div>
</div>
