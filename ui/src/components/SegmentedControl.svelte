<script lang="ts" generics="T extends string | null">
  /** 横に並んだ選択肢から 1 つを選ぶ（ラジオボタンの見た目違い） */
  let { value = $bindable(), options, label }: { value: T; options: { value: T; label: string }[]; label: string } = $props();
</script>

<div class="inline-flex flex-wrap rounded-md border border-line p-0.5" role="radiogroup" aria-label={label}>
  {#each options as o (o.value ?? '')}
    <button
      type="button"
      role="radio"
      aria-checked={value === o.value}
      class="rounded px-2.5 py-1 text-xs {value === o.value ? 'bg-raised text-fg' : 'text-muted hover:text-fg'}"
      onclick={() => (value = o.value)}
    >
      {o.label}
    </button>
  {/each}
</div>
