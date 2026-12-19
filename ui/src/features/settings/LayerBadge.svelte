<script lang="ts">
  import type { Layer } from '../../domain/config/snapshot';

  let { layer }: { layer: Layer } = $props();

  const tone: Record<Layer, string> = {
    default: 'text-muted border-line',
    global: 'text-info border-info/50',
    repo: 'text-accent border-accent/50',
    task: 'text-warn border-warn/50',
  };
  const name: Record<Layer, string> = { default: '既定', global: 'グローバル', repo: 'プロジェクト', task: 'タスク' };
</script>

<span class="rounded border px-1.5 text-[10px] whitespace-nowrap {tone[layer]}" title="この値を設定している階層">{name[layer]}</span>
