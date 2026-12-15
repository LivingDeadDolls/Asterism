<script lang="ts">
  import type { Layer } from '../../domain/config/snapshot';

  let { layer }: { layer: Layer } = $props();

  const tone: Record<Layer, string> = {
    default: 'text-muted border-line',
    global: 'text-info border-info/50',
    repo: 'text-accent border-accent/50',
    task: 'text-warn border-warn/50',
  };
</script>

<span class="rounded border px-1.5 text-[10px] uppercase {tone[layer]}" title="この値を決めた階層">{layer}</span>
