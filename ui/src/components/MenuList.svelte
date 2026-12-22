<script lang="ts">
  import Icon from './icons/Icon.svelte';
  import ProviderLogo from './icons/ProviderLogo.svelte';
  import type { MenuItem } from './Menu.svelte';
  import MenuList from './MenuList.svelte';
  import { placeMenu, submenuOverflow, type Box, type Placement } from './menu-placement';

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
    onRefresh = () => {},
    onOverflow,
  }: {
    items: MenuItem[];
    anchor: Box;
    placement: Placement;
    subPlacement: Placement;
    boundary: Box;
    onDone: () => void;
    /** 行の右端の操作のあとに項目を作り直す（閉じたタブを一覧から消すなど） */
    onRefresh?: () => void;
    /** サブメニューのとき: 右に開くと boundary からはみ出す分を親に知らせる（親がその分だけ左にずれる） */
    onOverflow?: (dx: number) => void;
  } = $props();

  /** 見出しの下に並べるサブメニュー（inline）を広げた行 */
  type Row = MenuItem | { heading: string };
  const rows = $derived<Row[]>(
    items.flatMap((item): Row[] => (item !== 'separator' && 'submenu' in item && item.inline && item.submenu ? [{ heading: item.label }, ...item.submenu] : [item])),
  );

  let el: HTMLDivElement;
  let pos = $state<{ left: number; top: number } | null>(null);
  let sub = $state<{ index: number; anchor: Box } | null>(null);
  /** 右に開いたサブメニューを収めるために、自分を左にずらした分（サブメニューを開いたときだけ） */
  let shift = $state(0);

  $effect(() => {
    const over = placement === 'right-start' && onOverflow ? submenuOverflow(anchor, el.offsetWidth, boundary) : 0;
    if (over > 0) return onOverflow?.(over);
    const p = placeMenu(anchor, { width: el.offsetWidth, height: el.offsetHeight }, placement, boundary);
    pos = { left: p.left - shift, top: p.top };
  });

  /** 横に開くメニューの項目（区切り線とアイコンの行には無い） */
  const submenuOf = (item: Row) => (item !== 'separator' && 'submenu' in item ? item.submenu : undefined);

  function moveLeft(dx: number) {
    shift += dx;
    if (sub) sub = { ...sub, anchor: { ...sub.anchor, left: sub.anchor.left - dx, right: sub.anchor.right - dx } };
  }

  function portal(node: HTMLElement) {
    // モーダルのダイアログ（タスク作成など）が開いていれば、その中に出す（外は押せなくなるため）
    (document.querySelector('dialog:modal') ?? document.body).appendChild(node);
    return { destroy: () => node.remove() };
  }

  function enter(index: number, target: HTMLElement) {
    const item = rows[index];
    if (!submenuOf(item)) return (sub = null);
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
  class="fixed z-50 min-w-56 overflow-y-auto rounded-md border border-line bg-panel py-1 text-xs shadow-xl"
  style:max-height="{boundary.bottom - boundary.top - 8}px"
  style:top="{pos?.top ?? 0}px"
  style:left="{pos?.left ?? 0}px"
  style:visibility={pos ? 'visible' : 'hidden'}
  onclick={(e) => e.stopPropagation()}
  onkeydown={() => {}}
>
  {#each rows as item, i (i)}
    {#if item === 'separator'}
      <div role="separator" class="my-1 border-t border-line"></div>
    {:else if 'heading' in item}
      <div role="presentation" class="px-3 pt-1.5 pb-1 text-[11px] text-muted">{item.heading}</div>
    {:else if 'row' in item}
      <!-- アイコンを横 1 列に並べた行（Orca の「+」メニューの一番上の行と同じ形）。名前とキーはツールチップで出す -->
      <div class="flex flex-wrap gap-0.5 px-1.5 py-1" role="group">
        {#each item.row as b (b.label)}
          <button
            role="menuitem"
            class="grid h-7 w-8 place-items-center rounded text-muted outline-none hover:bg-fg/[0.08] hover:text-fg focus-visible:bg-fg/[0.08]"
            aria-label={b.label}
            title={b.hint ? `${b.label}（${b.hint}）` : b.label}
            onmouseenter={() => (sub = null)}
            onclick={() => {
              onDone();
              b.run();
            }}
          >
            {#if b.provider}<ProviderLogo provider={b.provider} size={16} />{:else if b.icon}<Icon name={b.icon} size={16} />{/if}
          </button>
        {/each}
      </div>
    {:else}
      <!-- 行の右端の操作（× など）は、マウスを乗せた行だけに出す（always ならいつも） -->
      <div title={item.title} class="group/item relative {item.checked ? 'bg-fg/[0.08]' : 'hover:bg-fg/[0.05]'}">
        <button
          role="menuitem"
          aria-haspopup={item.submenu ? 'menu' : undefined}
          aria-expanded={item.submenu ? sub?.index === i : undefined}
          aria-current={item.checked ? 'true' : undefined}
          class="flex w-full items-center gap-2 px-3 py-1.5 text-left outline-none focus-visible:bg-fg/[0.05] disabled:pointer-events-none disabled:opacity-50 {sub?.index === i ? 'bg-fg/[0.05]' : ''} {item.trailing ? 'pr-9' : ''}"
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
          <span class="flex-1">{item.label}{#if item.disabled && item.title}<span class="block max-w-56 text-[10px] text-muted">{item.title}</span>{/if}</span>
          {#if item.detail}<span class="text-[11px] text-muted">{item.detail}</span>{/if}
          {#if item.checked}<span class="text-accent {item.trailing?.always ? '' : 'group-hover/item:invisible'}"><Icon name={item.checkedIcon ?? 'check'} size={13} /></span>{/if}
          {#if item.submenu}<span class="text-muted"><Icon name="chevron-right" size={12} /></span>{/if}
        </button>
        {#if item.trailing}
          {@const t = item.trailing}
          <button
            class="absolute top-1/2 right-2 grid size-5 -translate-y-1/2 place-items-center rounded text-muted outline-none hover:bg-fg/[0.08] hover:text-fg focus-visible:text-fg {t.always ? '' : 'opacity-0 group-focus-within/item:opacity-100 group-hover/item:opacity-100'}"
            aria-label="{item.label} を{t.label}"
            title={t.label}
            onclick={() => t.run(onRefresh)}
          >
            <Icon name={t.icon} size={12} />
          </button>
        {/if}
      </div>
    {/if}
  {/each}
</div>
{#if sub}
  {@const children = submenuOf(rows[sub.index])}
  {#if children}
    {#key sub.index}
      <MenuList items={children} anchor={sub.anchor} placement={subPlacement} {subPlacement} {boundary} {onDone} {onRefresh} onOverflow={moveLeft} />
    {/key}
  {/if}
{/if}
