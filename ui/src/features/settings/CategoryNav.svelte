<script lang="ts">
  import { SvelteSet } from 'svelte/reactivity';
  import Icon from '../../components/icons/Icon.svelte';
  import type { Layer } from '../../domain/config/snapshot';
  import { CATEGORY_GROUPS, UI_CATEGORIES } from './category-groups';
  import { deref, type Schema } from './schema';
  import { categoryHasMatch, parseSettingsQuery } from './settings-query';

  /**
   * 設定の左列。検索欄と、グループごとに開閉できる分類の一覧。
   * 検索は項目の名前・説明のほか、`@modified`（既定から変えたもの）と `@layer:global|repo|task`（その階層で決めたもの）で絞れる
   */
  let {
    category = $bindable(),
    query = $bindable(''),
    root,
    provenance,
  }: { category: string; query?: string; root: Schema | null; provenance: Record<string, Layer> } = $props();
  const parsed = $derived(parseSettingsQuery(query));
  const closed = new SvelteSet<string>();
  // 画面だけの分類は、検索欄が空か、名前・説明に打った文字があるときに出す
  const uiMatch = (c: string) => !query.trim() || `${c} ${UI_CATEGORIES[c]}`.toLowerCase().includes(query.trim().toLowerCase());
  const groups = $derived(
    CATEGORY_GROUPS.map((g) => ({ ...g, categories: root ? g.categories.filter((c) => (c in UI_CATEGORIES ? uiMatch(c) : categoryHasMatch(root, c, parsed, provenance))) : g.categories })).filter(
      (g) => g.categories.length > 0,
    ),
  );
  const visible = $derived(groups.flatMap((g) => g.categories));

  // 検索で今の分類が一覧から消えたら、残った先頭を開く
  $effect(() => {
    if (visible.length && !visible.includes(category)) category = visible[0];
  });

  const toggle = (title: string) => (closed.has(title) ? closed.delete(title) : closed.add(title));
</script>

<nav class="flex h-full flex-col bg-bg" aria-label="設定の分類">
  <div class="p-3">
    <input
      type="search"
      class="w-full rounded-md border border-line bg-panel px-2.5 py-1.5 text-xs outline-none focus:border-accent"
      placeholder="設定を検索（@modified・@layer:repo）"
      aria-label="設定を検索"
      bind:value={query}
    />
  </div>
  <div class="min-h-0 flex-1 overflow-y-auto pb-2">
    {#each groups as g (g.title)}
      <!-- 検索中は閉じたグループも開いて見せる -->
      {@const open = !closed.has(g.title) || !!query.trim()}
      <button class="flex w-full items-center gap-1 px-3 pt-2 pb-1 text-[11px] font-semibold tracking-wide text-muted hover:text-fg" aria-expanded={open} onclick={() => toggle(g.title)}>
        <span class="transition-transform {open ? 'rotate-90' : ''}"><Icon name="chevron-right" size={12} /></span>{g.title}
      </button>
      {#if open}
        {#each g.categories as c (c)}
          <button
            class="block w-full py-1.5 pr-3 pl-7 text-left text-xs {category === c ? 'bg-raised text-fg' : 'text-muted hover:text-fg'}"
            aria-current={category === c ? 'page' : undefined}
            onclick={() => (category = c)}
          >
            {c}
            <span class="block text-[10px] text-muted">{UI_CATEGORIES[c] ?? (root ? deref(root.properties?.[c], root).description : '')}</span>
          </button>
        {/each}
      {/if}
    {:else}
      <div class="px-3 text-xs text-muted">一致する項目はありません</div>
    {/each}
  </div>
</nav>
