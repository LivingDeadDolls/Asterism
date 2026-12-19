<script lang="ts">
  import type { ConfigWarning } from '../../domain/config/snapshot';
  import Icon from '../../components/icons/Icon.svelte';
  import LayerBadge from './LayerBadge.svelte';

  let { warnings }: { warnings: ConfigWarning[] } = $props();
</script>

{#if warnings.length}
  <div class="mb-3 rounded-md border border-warn/60 bg-warn/10 p-2 text-xs" role="status">
    <div class="mb-1 flex items-center gap-1 font-semibold text-warn"><Icon name="warning" size={13} />無効な設定 {warnings.length} 件を無視しました（ほかの設定は有効です）</div>
    {#each warnings as w, i (i)}
      <div class="flex gap-2 py-0.5">
        {#if w.layer}<LayerBadge layer={w.layer} />{/if}
        <code class="shrink-0">{w.path}</code>
        <span class="text-muted">{w.message}</span>
      </div>
    {/each}
  </div>
{/if}
