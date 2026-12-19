<script lang="ts">
  import type { SearchAddon } from '@xterm/addon-search';
  import { onMount } from 'svelte';
  import Icon from '../../components/icons/Icon.svelte';

  /** ターミナルの出力の検索（⌘F で開く）。Enter で次、⇧Enter で前、Esc で閉じる。一致した数を出す。 */
  let { search, onClose }: { search: SearchAddon; onClose: () => void } = $props();
  let query = $state('');
  let input: HTMLInputElement;
  let count = $state<{ index: number; total: number } | null>(null);
  // 一致したところの色（WebGL の描画でも見えるように、背景の色で出す）
  const decorations = { matchBackground: '#a3792a', activeMatchBackground: '#e0a030', matchOverviewRuler: '#a3792a', activeMatchColorOverviewRuler: '#e0a030' };

  onMount(() => {
    input.focus();
    const sub = search.onDidChangeResults((r) => (count = r.resultCount ? { index: r.resultIndex + 1, total: r.resultCount } : null));
    return () => {
      sub.dispose();
      search.clearDecorations();
    };
  });

  const find = (back = false) => {
    if (!query) return search.clearDecorations();
    const opts = { decorations, incremental: !back };
    if (back) search.findPrevious(query, opts);
    else search.findNext(query, opts);
  };
</script>

<div class="absolute top-1 right-3 z-10 flex items-center gap-1 rounded-md border border-line bg-raised px-1.5 py-1 text-xs shadow-lg" role="search">
  <input
    bind:this={input}
    bind:value={query}
    oninput={() => find()}
    onkeydown={(e) => {
      if (e.key === 'Enter') find(e.shiftKey);
      else if (e.key === 'Escape') onClose();
      else return;
      e.preventDefault();
    }}
    class="w-44 rounded border border-line bg-bg px-1.5 py-0.5 outline-none focus:border-accent"
    placeholder="ターミナルを検索"
    aria-label="ターミナルを検索"
  />
  <span class="w-12 text-center text-muted tabular-nums">{query ? (count ? `${count.index}/${count.total}` : '0 件') : ''}</span>
  <button class="rounded p-0.5 text-muted hover:bg-panel hover:text-fg" aria-label="前の一致項目（⇧Enter）" title="前の一致項目（⇧Enter）" onclick={() => find(true)}>
    <span class="inline-block rotate-180"><Icon name="chevron-down" size={13} /></span>
  </button>
  <button class="rounded p-0.5 text-muted hover:bg-panel hover:text-fg" aria-label="次の一致項目（Enter）" title="次の一致項目（Enter）" onclick={() => find()}>
    <Icon name="chevron-down" size={13} />
  </button>
  <button class="rounded p-0.5 text-muted hover:bg-panel hover:text-fg" aria-label="検索を閉じる（Esc）" title="閉じる（Esc）" onclick={onClose}>
    <Icon name="close" size={12} />
  </button>
</div>
