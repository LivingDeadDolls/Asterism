<script lang="ts" module>
  import type { IconName } from './icons/Icon.svelte';

  /** 横 1 列に並べるアイコンのボタン（row の 1 つ）。provider があればプロバイダーのロゴ、無ければ icon */
  export interface MenuRowButton {
    label: string;
    icon?: IconName;
    provider?: string;
    /** ツールチップに添えるキー（例: ⌘⇧C） */
    hint?: string;
    run: () => void;
  }

  /** メニューの 1 行。submenu があればカーソルを乗せると横に開く。'separator' は区切り線。row はアイコンを横に並べた行 */
  export type MenuItem =
    | 'separator'
    | { row: MenuRowButton[] }
    | MenuAction;

  /** 名前で並ぶふつうの行 */
  export interface MenuAction {
    label: string;
    icon?: IconName;
    run?: () => void;
    disabled?: boolean;
    /** マウスを乗せたときの説明（押せないときは理由。行の下にも小さく出す） */
    title?: string;
    submenu?: MenuItem[];
    /** submenu を横に開かず、名前を小さい灰色の見出しにして、その下に並べる */
    inline?: boolean;
    /** 右端に薄く出す補足（例: 既定） */
    detail?: string;
    /** 今選ばれているもの。右端にチェックマークを出し、行を少し明るくする */
    checked?: boolean;
    /** 選ばれているときに右端に出すアイコン（既定はチェックマーク） */
    checkedIcon?: IconName;
    /** 行の右端の操作（既定はマウスを乗せた行だけ、always ならいつも出す）。押してもメニューは閉じない。refresh で項目を作り直す */
    trailing?: { label: string; icon: IconName; always?: boolean; run: (refresh: () => void) => void };
  }
</script>

<script lang="ts">
  import type { Snippet } from 'svelte';
  import MenuList from './MenuList.svelte';
  import type { Box, Placement } from './menu-placement';

  /**
   * ボタンを押すと開くメニュー（VS Code の「新規作成」のような形）。
   * body の直下に fixed で出すので、overflow の中（タブ列など）でも切れない。外側のクリックか Esc で閉じる。
   * 祖先に data-menu-boundary を付けた要素があれば、その内側に収める（なければ窓の内側）。
   */
  let {
    label,
    items,
    button,
    class: cls = '',
    placement = 'below-start',
    subPlacement = 'right-start',
  }: {
    label: string;
    items: MenuItem[] | (() => MenuItem[]);
    button: Snippet;
    class?: string;
    placement?: Placement;
    subPlacement?: Placement;
  } = $props();

  let open = $state(false);
  let trigger: HTMLButtonElement;
  let anchor = $state<Box>({ left: 0, top: 0, right: 0, bottom: 0 });
  let boundary = $state<Box>({ left: 0, top: 0, right: 0, bottom: 0 });
  /** 開いた時点の項目（関数で渡されたときは、開くたびに作る） */
  let shown = $state<MenuItem[]>([]);

  function toggle(e: MouseEvent) {
    e.stopPropagation();
    anchor = trigger.getBoundingClientRect();
    boundary = trigger.closest('[data-menu-boundary]')?.getBoundingClientRect() ?? { left: 0, top: 0, right: window.innerWidth, bottom: window.innerHeight };
    shown = typeof items === 'function' ? items() : items;
    open = !open;
  }

  /** 項目を作り直す。空になったら閉じる */
  function refresh() {
    shown = typeof items === 'function' ? items() : items;
    if (!shown.length) open = false;
  }

  $effect(() => {
    if (!open) return;
    const close = () => (open = false);
    const onKey = (e: KeyboardEvent) => e.key === 'Escape' && close();
    window.addEventListener('click', close);
    // 別の場所での右クリック（タブのメニューなど）でも閉じる
    window.addEventListener('contextmenu', close);
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('click', close);
      window.removeEventListener('contextmenu', close);
      window.removeEventListener('keydown', onKey);
    };
  });
</script>

<button type="button" bind:this={trigger} class={cls} aria-label={label} title={label} aria-haspopup="menu" aria-expanded={open} onclick={toggle}>
  {@render button()}
</button>
{#if open}
  <MenuList items={shown} {anchor} {placement} {subPlacement} {boundary} onDone={() => (open = false)} onRefresh={refresh} />
{/if}
