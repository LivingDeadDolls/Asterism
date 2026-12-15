<script lang="ts">
  import { EDITABLE_LAYERS, type EditableLayer } from '../../domain/config/snapshot';

  let { layer = $bindable(), labels }: { layer: EditableLayer; labels: Record<EditableLayer, string> } = $props();
</script>

<div class="inline-flex rounded-md border border-line p-0.5" role="radiogroup" aria-label="書き込む階層">
  {#each EDITABLE_LAYERS as l (l)}
    <button
      role="radio"
      aria-checked={layer === l}
      class="rounded px-3 py-1 text-xs {layer === l ? 'bg-raised text-fg' : 'text-muted'}"
      onclick={() => (layer = l)}
    >
      {labels[l]}
    </button>
  {/each}
</div>
