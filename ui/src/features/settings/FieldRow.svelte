<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Layer } from '../../domain/config/snapshot';
  import LayerBadge from './LayerBadge.svelte';

  let {
    label,
    description,
    from,
    canReset,
    onReset,
    children,
  }: {
    label: string;
    description?: string;
    from?: Layer;
    canReset: boolean;
    onReset: () => void;
    children: Snippet;
  } = $props();
</script>

<div class="grid grid-cols-[minmax(160px,220px)_1fr] items-start gap-3 border-b border-line/60 py-2">
  <div>
    <div class="flex items-center gap-1.5">
      <span class="font-mono text-xs">{label}</span>
      {#if from}<LayerBadge layer={from} />{/if}
      {#if canReset}
        <button class="text-[10px] text-muted hover:text-err" title="この階層の値を消して下の階層に戻す" onclick={onReset}>↺</button>
      {/if}
    </div>
    {#if description}<div class="mt-0.5 text-[11px] leading-snug text-muted">{description}</div>{/if}
  </div>
  <div class="min-w-0">{@render children()}</div>
</div>
