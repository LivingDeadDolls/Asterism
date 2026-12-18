<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '../../components/icons/Icon.svelte';

  /** 見出しと、項目を区切り線で並べる角丸の枠。collapsible なら見出しを押して開く（初めは閉じておく） */
  let { title, collapsible = false, children }: { title?: string; collapsible?: boolean; children: Snippet } = $props();
  const heading = 'px-1 text-xs font-semibold text-muted';
  const box = 'divide-y divide-line overflow-hidden rounded-lg border border-line bg-bg/40';
</script>

{#if collapsible}
  <details class="group mb-6">
    <summary class="{heading} mb-2 flex cursor-pointer list-none items-center gap-1 hover:text-fg [&::-webkit-details-marker]:hidden">
      <span class="transition-transform group-open:rotate-90"><Icon name="chevron-right" size={12} /></span>{title}
    </summary>
    <div class={box}>{@render children()}</div>
  </details>
{:else}
  <section class="mb-6" aria-label={title}>
    {#if title}<h3 class="{heading} mb-2">{title}</h3>{/if}
    <div class={box}>{@render children()}</div>
  </section>
{/if}
