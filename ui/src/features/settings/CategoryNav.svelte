<script lang="ts">
  import { SvelteSet } from 'svelte/reactivity';
  import Icon from '../../components/icons/Icon.svelte';
  import Menu from '../../components/Menu.svelte';
  import type { Layer } from '../../domain/config/snapshot';
  import type { RepoRef } from '../../domain/task';
  import { CATEGORY_GROUPS, CATEGORY_ICONS, UI_CATEGORIES } from './category-groups';
  import { titleOf, type Schema } from './schema';
  import { categoryHasMatch, parseSettingsQuery } from './settings-query';

  /**
   * 設定の左列。検索欄、グループごとに開閉できる分類の一覧、いちばん下にプロジェクトの設定。
   * 検索は項目の名前・説明のほか、`@modified`（既定から変えたもの）と `@layer:global|repo|task`（その階層で決めたもの）で絞れる。
   * `/` を押すと検索欄へ移る（入力欄の中では効かない）。プロジェクトの設定を開いているときは、そこに並ぶ項目のある分類だけを出す
   */
  let {
    category = $bindable(),
    query = $bindable(''),
    root,
    provenance,
    ready,
    project,
    projects,
    onPickProject,
  }: {
    category: string;
    query?: string;
    root: Schema | null;
    provenance: Record<string, Layer>;
    /** provenance が今の画面（グローバル・プロジェクト）のものか。違う間は分類を付け替えない */
    ready: boolean;
    /** 開いているプロジェクトの設定（グローバルの画面なら null） */
    project: RepoRef | null;
    /** 設定を開けるプロジェクト */
    projects: RepoRef[];
    onPickProject: (repo: RepoRef) => void;
  } = $props();
  const parsed = $derived(parseSettingsQuery(query));
  const closed = new SvelteSet<string>();
  let search: HTMLInputElement;
  const nameOf = (c: string) => UI_CATEGORIES[c] ?? (root ? titleOf(root.properties?.[c], root, c) : c);
  // 画面だけの分類は、検索欄が空か、名前に打った文字があるときに出す（プロジェクトの設定には出さない）
  const uiMatch = (c: string) => !project && (!query.trim() || `${c} ${UI_CATEGORIES[c]}`.toLowerCase().includes(query.trim().toLowerCase()));
  const groups = $derived(
    CATEGORY_GROUPS.map((g) => ({
      ...g,
      // 「プロジェクト」の分類はリポジトリごとの値なので、プロジェクトの設定にだけ出す（グローバルに書くと全プロジェクトに効く）
      categories: (root ? g.categories.filter((c) => (c in UI_CATEGORIES ? uiMatch(c) : categoryHasMatch(root, c, parsed, provenance, !!project))) : g.categories).filter(
        (c) => c !== 'project' || !!project,
      ),
    })).filter((g) => g.categories.length > 0),
  );
  const visible = $derived(groups.flatMap((g) => g.categories));

  // 検索で今の分類が一覧から消えたら、残った先頭を開く
  $effect(() => {
    if (ready && visible.length && !visible.includes(category)) category = visible[0];
  });

  const toggle = (title: string) => (closed.has(title) ? closed.delete(title) : closed.add(title));

  function focusSearch(e: KeyboardEvent) {
    if (e.key !== '/' || e.metaKey || e.ctrlKey || e.altKey || e.isComposing) return;
    const t = e.target as HTMLElement | null;
    if (t?.closest('input, textarea, select, [contenteditable], [data-keycapture]')) return;
    e.preventDefault();
    search.focus();
  }
</script>

<svelte:window onkeydown={focusSearch} />

<nav class="flex h-full flex-col bg-bg" aria-label="設定のカテゴリ">
  <div class="p-3">
    <label class="flex items-center gap-2 rounded-md border border-line bg-panel px-2.5 py-1.5 text-muted focus-within:border-accent">
      <Icon name="search" size={14} />
      <input type="search" class="min-w-0 flex-1 bg-transparent text-xs text-fg outline-none placeholder:text-muted" placeholder="検索" aria-label="設定を検索" bind:this={search} bind:value={query} />
      <kbd class="rounded border border-line px-1 font-sans text-[10px] leading-4">/</kbd>
    </label>
  </div>
  <div class="min-h-0 flex-1 overflow-y-auto px-2 pb-2">
    {#each groups as g (g.title)}
      <!-- 検索中は閉じたグループも開いて見せる -->
      {@const open = !closed.has(g.title) || !!query.trim()}
      <button class="flex w-full items-center gap-1 px-2 pt-3 pb-1 text-[11px] text-muted hover:text-fg" aria-expanded={open} onclick={() => toggle(g.title)}>
        {g.title}<span class="transition-transform {open ? 'rotate-90' : ''}"><Icon name="chevron-right" size={10} /></span>
      </button>
      {#if open}
        {#each g.categories as c (c)}
          <button
            class="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-[13px] {category === c ? 'bg-raised text-fg' : 'text-muted hover:bg-raised/50 hover:text-fg'}"
            aria-current={category === c ? 'page' : undefined}
            onclick={() => (category = c)}
          >
            <Icon name={CATEGORY_ICONS[c] ?? 'gear'} size={15} />{nameOf(c)}
          </button>
        {/each}
      {/if}
    {:else}
      <div class="px-2 text-xs text-muted">一致する設定はありません</div>
    {/each}
  </div>
  <div class="border-t border-line p-2">
    <Menu label="プロジェクトの設定" placement="right-start" items={projects.length ? projects.map((r) => ({ label: r.name, checked: r.name === project?.name, run: () => onPickProject(r) })) : [{ label: 'プロジェクトがありません', disabled: true }]}
      class="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-[13px] {project ? 'bg-raised text-fg' : 'text-muted hover:bg-raised/50 hover:text-fg'}">
      {#snippet button()}
        <Icon name="folder" size={15} /><span class="min-w-0 flex-1 truncate">{project ? `プロジェクトの設定: ${project.name}` : 'プロジェクトの設定'}</span>
        <span class="text-[11px] text-muted tabular-nums">{projects.length}</span>
      {/snippet}
    </Menu>
  </div>
</nav>
