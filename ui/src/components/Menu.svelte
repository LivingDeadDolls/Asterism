<script lang="ts" module>
  import type { IconName } from './icons/Icon.svelte';

  /** メニューの 1 行。submenu があればカーソルを乗せると横に開く。'separator' は区切り線 */
  export type MenuItem =
    | 'separator'
    | {
        label: string;
        icon?: IconName;
        run?: () => void;
        disabled?: boolean;
        submenu?: MenuItem[];
      };
</script>

<script lang="ts">
  import type { Snippet } from 'svelte';
  import MenuList from './MenuList.svelte';

  /**
   * ボタンを押すと開くメニュー（VS Code の「新規作成」のような形）。
   * 位置は fixed で決め、body の直下に出すので、overflow の中（タブ列など）でも切れない。外側のクリックか Esc で閉じる。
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
    pos = { top: r.bottom + 4, left: Math.min(r.left, window.innerWidth - 240) };
    shown = typeof items === 'function' ? items() : items;
    open = !open;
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
  <MenuList items={shown} {pos} onDone={() => (open = false)} />
{/if}
