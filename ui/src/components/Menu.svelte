<script lang="ts" module>
  export interface MenuItem {
    label: string;
    run: () => void;
    disabled?: boolean;
  }
</script>

<script lang="ts">
  import type { Snippet } from 'svelte';

  /**
   * ボタンを押すと開くメニュー。位置は fixed で決めるので、overflow の中（タブ列など）でも切れない。
   * 外側のクリックか Esc で閉じる。
   */
  let {
    label,
    items,
    button,
    class: cls = '',
  }: { label: string; items: MenuItem[] | (() => MenuItem[]); button: Snippet; class?: string } = $props();

  let open = $state(false);
  let trigger: HTMLButtonElement;
  let pos = $state({ top: 0, left: 0 });
  /** 開いた時点の項目（関数で渡されたときは、開くたびに作る） */
  let shown = $state<MenuItem[]>([]);

  function toggle(e: MouseEvent) {
    e.stopPropagation();
    const r = trigger.getBoundingClientRect();
    pos = { top: r.bottom + 4, left: Math.min(r.left, window.innerWidth - 220) };
    shown = typeof items === 'function' ? items() : items;
    open = !open;
  }

  /** 親に transform や overflow があっても切れないよう、メニューは body の直下に出す */
  function portal(node: HTMLElement) {
    document.body.appendChild(node);
    return { destroy: () => node.remove() };
  }

  $effect(() => {
    if (!open) return;
    const close = () => (open = false);
    const onKey = (e: KeyboardEvent) => e.key === 'Escape' && close();
    window.addEventListener('click', close);
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('click', close);
      window.removeEventListener('keydown', onKey);
    };
  });
</script>

<button bind:this={trigger} class={cls} aria-label={label} title={label} aria-haspopup="menu" aria-expanded={open} onclick={toggle}>
  {@render button()}
</button>
{#if open}
  <div use:portal role="menu" class="fixed z-50 min-w-48 rounded-md border border-line bg-panel py-1 text-xs shadow-xl" style:top="{pos.top}px" style:left="{pos.left}px">
    {#each shown as item (item.label)}
      <button
        role="menuitem"
        class="block w-full px-3 py-1.5 text-left hover:bg-raised disabled:opacity-50"
        disabled={item.disabled}
        onclick={() => {
          open = false;
          item.run();
        }}
      >
        {item.label}
      </button>
    {/each}
  </div>
{/if}
