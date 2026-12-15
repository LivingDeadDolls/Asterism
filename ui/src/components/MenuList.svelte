<script lang="ts">
  import Icon from './icons/Icon.svelte';
  import type { MenuItem } from './Menu.svelte';
  import MenuList from './MenuList.svelte';
  import { placeMenu, type Box, type Placement } from './menu-placement';

  /**
   * メニューの一覧（サブメニューも同じ部品を再帰で使う）。body の直下に fixed で出す。
   * 自分の大きさを測ってから、anchor と placement で位置を決め、boundary の内側に収める。
   */
  let {
    items,
    anchor,
    placement,
    subPlacement,
    boundary,
    onDone,
  }: { items: MenuItem[]; anchor: Box; placement: Placement; subPlacement: Placement; boundary: Box; onDone: () => void } = $props();

  let el: HTMLDivElement;
  let pos = $state<{ left: number; top: number } | null>(null);
  let sub = $state<{ index: number; anchor: Box } | null>(null);

  $effect(() => {
    pos = placeMenu(anchor, { width: el.offsetWidth, height: el.offsetHeight }, placement, boundary);
  });

  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return { destroy: () => node.remove() };
  }

  function enter(index: number, target: HTMLElement) {
    const item = items[index];
    if (item === 'separator' || !item.submenu) return (sub = null);
    // サブメニューの基準は、親の項目の高さと親メニューの左右の端
    const r = target.getBoundingClientRect();
    const m = el.getBoundingClientRect();
    sub = { index, anchor: { left: m.left, right: m.right, top: r.top, bottom: r.bottom } };
  }
</script>

<div
  use:portal
  bind:this={el}
  role="menu"
  tabindex="-1"
  class="fixed z-50 min-w-56 rounded-md border border-line bg-panel py-1 text-xs shadow-xl"
  style:top="{pos?.top ?? 0}px"
  style:left="{pos?.left ?? 0}px"
  style:visibility={pos ? 'visible' : 'hidden'}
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
    {#key sub.index}
      <MenuList items={parent.submenu} anchor={sub.anchor} placement={subPlacement} {subPlacement} {boundary} {onDone} />
    {/key}
  {/if}
{/if}
