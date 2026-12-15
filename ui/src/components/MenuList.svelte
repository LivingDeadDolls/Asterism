<script lang="ts">
  import Icon from './icons/Icon.svelte';
  import type { MenuItem } from './Menu.svelte';
  import MenuList from './MenuList.svelte';

  /** メニューの一覧（サブメニューも同じ部品を再帰で使う）。body の直下に fixed で出す */
  let { items, pos, onDone }: { items: MenuItem[]; pos: { top: number; left: number }; onDone: () => void } = $props();

  let sub = $state<{ index: number; pos: { top: number; left: number } } | null>(null);

  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return { destroy: () => node.remove() };
  }

  function enter(index: number, el: HTMLElement) {
    const item = items[index];
    if (item === 'separator' || !item.submenu) return (sub = null);
    const r = el.getBoundingClientRect();
    // 右に入りきらなければ左に出す
    const left = r.right + 220 > window.innerWidth ? r.left - 222 : r.right + 2;
    sub = { index, pos: { top: r.top - 5, left } };
  }
</script>

<div
  use:portal
  role="menu"
  tabindex="-1"
  class="fixed z-50 min-w-56 rounded-md border border-line bg-panel py-1 text-xs shadow-xl"
  style:top="{pos.top}px"
  style:left="{pos.left}px"
  onclick={(e) => e.stopPropagation()}
  onkeydown={() => {}}
>
  {#each items as item, i (i)}
    {#if item === 'separator'}
      <div role="separator" class="my-1 border-t border-line"></div>
    {:else}
      <button
        role="menuitem"
        aria-haspopup={item.submenu ? 'menu' : undefined}
        aria-expanded={item.submenu ? sub?.index === i : undefined}
        class="flex w-full items-center gap-2 px-3 py-1.5 text-left hover:bg-raised disabled:opacity-50 {sub?.index === i ? 'bg-raised' : ''}"
        disabled={item.disabled}
        onmouseenter={(e) => enter(i, e.currentTarget)}
        onfocus={(e) => enter(i, e.currentTarget)}
        onclick={(e) => {
          if (item.submenu) return enter(i, e.currentTarget);
          onDone();
          item.run?.();
        }}
      >
        <span class="w-4 text-muted">{#if item.icon}<Icon name={item.icon} size={14} />{/if}</span>
        <span class="flex-1">{item.label}</span>
        {#if item.submenu}<span class="text-muted"><Icon name="chevron-right" size={12} /></span>{/if}
      </button>
    {/if}
  {/each}
</div>
{#if sub}
  {@const parent = items[sub.index]}
  {#if parent !== 'separator' && parent.submenu}
    <MenuList items={parent.submenu} pos={sub.pos} {onDone} />
  {/if}
{/if}
