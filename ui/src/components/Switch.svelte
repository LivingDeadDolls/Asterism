<script lang="ts">
  /** オンとオフを切り替えるスイッチ（チェックボックスの代わり。読み上げでは switch） */
  let { checked, disabled = false, label, onchange }: { checked: boolean; disabled?: boolean; label: string; onchange: (v: boolean) => void } = $props();
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  {disabled}
  class="relative h-5 w-9 shrink-0 rounded-full transition-colors focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50 {checked ? 'bg-accent' : 'bg-line'}"
  onclick={() => onchange(!checked)}
>
  <span class="absolute top-0.5 left-0.5 size-4 rounded-full bg-white shadow transition-transform {checked ? 'translate-x-4' : ''}"></span>
</button>
