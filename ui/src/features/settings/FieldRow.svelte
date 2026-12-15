<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Layer } from '../../domain/config/snapshot';
  import { useInspector, type InspectedField } from './inspector.svelte';
  import LayerBadge from './LayerBadge.svelte';

  /** 設定項目の 1 行。マウスを乗せる・選ぶと、右の説明欄にこの項目を出す（info があるとき） */
  let {
    label,
    description,
    from,
    canReset,
    onReset,
    info,
    children,
  }: {
    label: string;
    description?: string;
    from?: Layer;
    canReset: boolean;
    onReset: () => void;
    info?: InspectedField;
    children: Snippet;
  } = $props();

  const inspector = useInspector();
  const selected = $derived(!!info && inspector?.selected?.path === info.path);
</script>

<div
  role="group"
  aria-label={label}
  class="grid grid-cols-[minmax(140px,200px)_1fr] items-start gap-3 border-b border-line/60 px-2 py-2 {selected ? 'bg-raised/60' : ''}"
  onmouseenter={() => { if (info && inspector) inspector.hovered = info; }}
  onmouseleave={() => { if (inspector) inspector.hovered = null; }}
  onfocusin={() => { if (info && inspector) inspector.selected = info; }}
  onpointerdown={() => { if (info && inspector) inspector.selected = info; }}
>
  <div>
    <div class="flex items-center gap-1.5">
      <span class="font-mono text-xs">{label}</span>
      {#if from}<LayerBadge layer={from} />{/if}
      {#if canReset}
        <button class="text-[10px] text-muted hover:text-err" title="この階層の値を消して下の階層に戻す" onclick={onReset}>↺</button>
      {/if}
    </div>
    {#if description}<div class="mt-0.5 line-clamp-2 text-[11px] leading-snug text-muted">{description}</div>{/if}
  </div>
  <div class="min-w-0">{@render children()}</div>
</div>
