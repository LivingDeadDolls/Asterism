<script lang="ts">
  /** パネルがある側。left は左が、right は右がパネルになった四角 */
  let { side = 'left' }: { side?: 'left' | 'right' } = $props();
</script>

<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" aria-hidden="true">
  <rect x="3" y="4.5" width="18" height="15" rx="2.5" />
  <path d={side === 'left' ? 'M9 4.5v15' : 'M15 4.5v15'} />
</svg>
