<script lang="ts" module>
  export interface QuickPickItem {
    key: string;
    label: string;
    /** 右に小さく出す補足（ID・プロジェクト名など） */
    detail?: string;
    /** 右端に出すキー（例: ⌘⇧P） */
    hint?: string;
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import { exactMatch, matchesQuery } from '../domain/palette';

  /**
   * VS Code のクイックピックのような、上に出る絞り込みつきの一覧。上下で選び、Enter で決める、Escape で閉じる。
   * 見た目と操作だけを持ち、何を出すか・選んだら何をするかは呼び出し側が決める。
   */
  let { items, placeholder, onPick, onClose }: { items: QuickPickItem[]; placeholder: string; onPick: (key: string) => void; onClose: () => void } =
    $props();

  let dialog: HTMLDialogElement;
  let input: HTMLInputElement;
  let list: HTMLUListElement;
  let query = $state('');
  let index = $state(0);
  // 名前か ID がそのまま同じものを先頭に（ほかは元の順のまま。sort は安定）
  const shown = $derived(
    items
      .filter((i) => matchesQuery(query, i.label, i.detail))
      .sort((a, b) => Number(exactMatch(query, b.label, b.detail)) - Number(exactMatch(query, a.label, a.detail)))
      // 大きなリポジトリのファイル一覧（Quick Open）でも重くならないよう、出すのは先頭だけ
      .slice(0, 300),
  );

  onMount(() => {
    dialog.showModal();
    input.focus();
  });

  $effect(() => {
    void query;
    index = 0;
  });

  function move(d: number) {
    if (!shown.length) return;
    index = (index + d + shown.length) % shown.length;
    list?.children[index]?.scrollIntoView({ block: 'nearest' });
  }

  function onKey(e: KeyboardEvent) {
    // IME の変換確定の Enter では決めない（WebKit は確定のキーで keyCode 229 を送ることがある）
    if (e.isComposing || e.keyCode === 229) return;
    if (e.key === 'ArrowDown') move(1);
    else if (e.key === 'ArrowUp') move(-1);
    else if (e.key === 'Enter' && shown[index]) onPick(shown[index].key);
    else return;
    e.preventDefault();
  }
</script>

<dialog
  bind:this={dialog}
  onclose={onClose}
  onclick={(e) => e.target === dialog && dialog.close()}
  aria-label={placeholder}
  data-focus-area="palette"
  class="mx-auto mt-[12vh] w-[min(560px,92vw)] rounded-xl border border-line bg-panel p-0 text-fg shadow-2xl backdrop:bg-black/30"
>
  <input
    bind:this={input}
    bind:value={query}
    onkeydown={onKey}
    {placeholder}
    aria-label={placeholder}
    autocomplete="off"
    spellcheck="false"
    writingsuggestions="false"
    aria-controls="quickpick-list"
    aria-activedescendant={shown[index] ? `quickpick-${index}` : undefined}
    class="w-full border-b border-line bg-transparent px-3 py-2.5 text-sm outline-none"
  />
  <ul bind:this={list} id="quickpick-list" role="listbox" class="max-h-[50vh] overflow-y-auto py-1 text-xs">
    {#each shown as item, i (item.key)}
      <li
        id="quickpick-{i}"
        role="option"
        aria-selected={i === index}
        class="flex cursor-pointer items-center gap-2 px-3 py-1.5 {i === index ? 'bg-raised text-fg' : 'text-fg/85'}"
        onmousemove={() => (index = i)}
        onclick={() => onPick(item.key)}
        onkeydown={() => {}}
      >
        <span class="min-w-0 flex-1 truncate">{item.label}</span>
        {#if item.detail}<span class="shrink-0 truncate font-mono text-[10px] text-muted">{item.detail}</span>{/if}
        {#if item.hint}<kbd class="shrink-0 rounded border border-line px-1 font-mono text-[10px] text-muted">{item.hint}</kbd>{/if}
      </li>
    {:else}
      <li class="px-3 py-2 text-muted">一致するものはありません</li>
    {/each}
  </ul>
</dialog>
